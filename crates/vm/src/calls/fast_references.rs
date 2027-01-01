//! Locals that hold a PHP reference, in the interpreter loop.
//!
//! ```php
//! function add(array &$list, $value) {
//!     $list[] = $value;             // AppendLocal through the reference
//!     return count($list);          // BuiltinUnary of what it holds
//! }
//! array_pop($rows);                 // leaves `$rows` a reference
//! foreach ($rows as &$row) { ... }  // a reference to each element
//! ```
//!
//! A by-reference call or loop leaves a reference in the variable it was
//! given. Once nothing else holds that reference the variable is a plain
//! one again to PHP code, and [`Machine::dissolve_operands`] makes it one,
//! so the loop's own steps work on it. While it is shared, reads and writes
//! go through it here.
//!
//! None of this runs PHP code. A value that a typed property's reference
//! has to check, and everything that warns or throws, answers
//! [`Step::Slow`] with nothing changed, and the VM does the whole of it.

use phera_value::Shared;
use std::cell::RefCell;

use phera_bytecode::{BuiltinUnary, Instruction, IterId, PathBase, PathId, Reg, Target};
use phera_value::{LiveRound, LiveWalk, Value};

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::{Frame, IteratorState, Walked};
use crate::fast::{ScalarStep, duplicate, scalar_step, store};
use crate::fast_values::value_step_on_window;
use crate::typed_references::{dissolve, is_sole, release_property_reference};

impl Machine<'_> {
    /// Turns the references nothing else holds in the registers that
    /// `instruction` reads or assigns back into plain values. Whether there
    /// was one: the instruction, which changed nothing, is then tried again.
    ///
    /// Only for instructions that take a reference as the value it holds;
    /// one that wants the reference itself must find it.
    #[cold]
    #[inline(never)]
    pub(super) fn dissolve_operands(&mut self, instruction: &Instruction, frame: Frame) -> bool {
        use Instruction as I;
        let registers = match *instruction {
            I::Assign { local, src }
            | I::AssignTake { local, src }
            | I::AssignOp { local, src, .. }
            | I::AssignOpTake { local, src, .. }
            | I::AppendLocal { local, src } => [Some(local), Some(src)],
            I::AssignConst { local, .. }
            | I::IncDecLocal { local, .. }
            | I::IncLocalJump { local, .. } => [Some(local), None],
            I::BuiltinUnary { src, .. }
            | I::NamespacedBuiltin { src, .. }
            | I::Unary { src, .. }
            | I::Cast { src, .. }
            | I::IterStart { src, .. } => [Some(src), None],
            I::Binary { lhs, rhs, .. }
            | I::BinaryBranch { lhs, rhs, .. }
            | I::BinaryBranchIf { lhs, rhs, .. } => [Some(lhs), Some(rhs)],
            I::BinaryInt { lhs, .. }
            | I::BinaryIntBranch { lhs, .. }
            | I::BinaryIntBranchIf { lhs, .. } => [Some(lhs), None],
            I::FetchIndex { base, index, .. } => [Some(base), Some(index)],
            I::JumpIf { condition, .. } | I::JumpIfNot { condition, .. } => [Some(condition), None],
            _ => return false,
        };
        let mut dissolved = false;
        for register in registers.into_iter().flatten() {
            if let Some(Some(value)) = self.registers.slot_mut_at(frame.base() + register.index())
                && matches!(value, Value::Reference(cell) if is_sole(cell))
            {
                dissolved |= dissolve(value);
            }
        }
        dissolved
    }

    /// The reference in `register` of the running frame.
    fn reference_in(&self, position: Position, register: Reg) -> Option<&Shared<RefCell<Value>>> {
        match self
            .registers
            .stored_at(position.frame.base() + register.index())?
        {
            Some(Value::Reference(cell)) => Some(cell),
            _ => None,
        }
    }

    /// `$list[] = $value` where `$list` is a reference to an array. It stays
    /// an array, so no declared type of the reference has to be asked.
    pub(super) fn append_through_reference(
        &mut self,
        position: Position,
        local: Reg,
        source: Reg,
    ) -> Step {
        let base = position.frame.base();
        // `$list[] = $other` with `$other = &$list` puts the array in itself.
        if source != local
            && let Some(cell) = self.reference_in(position, source)
            && self
                .reference_in(position, local)
                .is_some_and(|list| Shared::ptr_eq(list, cell))
        {
            return Step::Slow;
        }
        let value = match self.registers.stored_at(base + source.index()) {
            Some(Some(value)) => match value.try_deref() {
                Ok(value) => duplicate(&value),
                Err(_) => return Step::Slow,
            },
            _ => return Step::Slow,
        };
        let appended = self.registers.update_array(base + local.index(), |array| {
            Shared::make_mut(array).push(value).is_ok()
        });
        match appended {
            Some(true) => Step::Done(position.ip),
            _ => Step::Slow,
        }
    }

    /// A one-argument built-in (`count($list)`) of what a reference holds.
    pub(super) fn builtin_through_reference<const GUARDED: bool>(
        &mut self,
        position: Position,
        (operation, destination, source): (BuiltinUnary, Reg, Reg),
    ) -> Step {
        let answer = self
            .reference_in(position, source)
            .and_then(|cell| cell.try_borrow().ok())
            .and_then(|value| crate::builtin_calls::builtin_value(operation, &value));
        match answer {
            Some(answer) => self.store_quiet::<GUARDED>(position, destination, answer),
            None => Step::Slow,
        }
    }

    /// `JumpIf` and `JumpIfNot` on what a reference holds.
    pub(super) fn branch_on_reference(
        &self,
        position: Position,
        condition: Reg,
        target: Target,
        when: bool,
    ) -> Step {
        // Leave backward edges to the VM's work counter.
        if target.index() < position.ip {
            return Step::Slow;
        }
        let truthy = self
            .reference_in(position, condition)
            .and_then(|cell| cell.try_borrow().ok())
            // PHP warns about NaN as a condition.
            .filter(|value| !matches!(&**value, Value::Double(number) if number.get().is_nan()))
            .map(|value| phera_value::to_bool(&value));
        match truthy {
            Some(truthy) if truthy == when => Step::Done(target.index()),
            Some(_) => Step::Done(position.ip),
            None => Step::Slow,
        }
    }

    /// `$total += $n`, `$text .= $part` and `$n++` on a local that is a
    /// reference: the value comes into the local while the ordinary step
    /// runs on it, which runs no PHP code, and goes back. Any other step
    /// that found no plain values may have found an object to convert to
    /// text.
    #[cold]
    #[inline(never)]
    pub(super) fn operate_through_reference<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: Position,
    ) -> Step {
        let (local, source) = match *instruction {
            Instruction::AssignOp { local, src, .. }
            | Instruction::AssignOpTake { local, src, .. } => (local, Some(src)),
            Instruction::IncDecLocal { local, .. } => (local, None),
            _ => return self.enter_text_conversion::<GUARDED>(instruction, position),
        };
        let Some(cell) = self.unconstrained_reference(position, local) else {
            return self.enter_text_conversion::<GUARDED>(instruction, position);
        };
        // The right operand would find the cell empty.
        if source
            .filter(|source| *source != local)
            .and_then(|source| self.reference_in(position, source))
            .is_some_and(|other| Shared::ptr_eq(other, &cell))
        {
            return Step::Slow;
        }
        let Ok(value) = cell
            .try_borrow_mut()
            .map(|mut held| std::mem::take(&mut *held))
        else {
            return Step::Slow;
        };
        let slot = position.frame.base() + local.index();
        self.registers.put(slot, value);
        let mut ip = position.ip;
        let slots = &mut self.registers.tail_mut(position.frame.base());
        let step = match scalar_step::<GUARDED, _>(instruction, slots, &mut ip) {
            ScalarStep::Fallback => value_step_on_window::<GUARDED>(instruction, slots, ip).0,
            done => done,
        };
        cell.replace(self.registers.take(slot));
        self.registers.put_empty(slot, Value::Reference(cell));
        match step {
            ScalarStep::Fallback => Step::Slow,
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
        }
    }

    /// The reference in `local`, unless a typed property has to check what
    /// is written to it.
    fn unconstrained_reference(
        &self,
        position: Position,
        local: Reg,
    ) -> Option<Shared<RefCell<Value>>> {
        let cell = self.reference_in(position, local)?;
        // ReferenceHolders::bind always records a weak handle, including
        // for static properties. No weak handles means no type constraint.
        if Shared::weak_count(cell) == 0 {
            return Some(cell.clone());
        }
        let holders = self.property_references.borrow();
        (!holders
            .constraints
            .contains_key(&(Shared::as_ptr(cell) as usize)))
        .then(|| cell.clone())
    }

    /// `Assign`, or `AssignTake`, to a local that is a reference, or of a
    /// reference to one that is not: `$x = $this->byReference();` copies
    /// what the reference holds.
    pub(super) fn assign_through_reference<const GUARDED: bool>(
        &mut self,
        position: Position,
        local: Reg,
        source: Reg,
        take: bool,
    ) -> Step {
        let from = position.frame.base() + source.index();
        let (value, by_reference) = match self.registers.stored_at(from) {
            Some(Some(value)) => match value.try_deref() {
                Ok(held) => (duplicate(&held), value.is_reference()),
                Err(_) => return Step::Slow,
            },
            _ => return Step::Slow,
        };
        let step = if by_reference && self.reference_in(position, local).is_none() {
            let slots = &mut self.registers.tail_mut(position.frame.base());
            match store::<GUARDED, _>(slots, local, value) {
                ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
                ScalarStep::Fallback => Step::Slow,
            }
        } else {
            self.store_through_reference(position, local, value)
        };
        if take && matches!(step, Step::Done(_)) {
            self.release_register(from);
        }
        step
    }

    /// Stores `value` in the reference that `local` holds, as the VM's
    /// `Assign` does. The guarded loop looks for a destructor that became due after
    /// every step, so what the reference held can go here.
    pub(super) fn store_through_reference(
        &mut self,
        position: Position,
        local: Reg,
        value: Value,
    ) -> Step {
        let Some(cell) = self.unconstrained_reference(position, local) else {
            return Step::Slow;
        };
        let Ok(old) = cell
            .try_borrow_mut()
            .map(|mut held| std::mem::replace(&mut *held, value))
        else {
            return Step::Slow;
        };
        drop(old);
        Step::Done(position.ip)
    }

    /// `unset($name)` of a whole local.
    pub(super) fn unset_variable(&mut self, position: Position, path: PathId) -> Step {
        let function = self.code.function(position.frame.function);
        let Some(path) = function.paths.get(path.index()) else {
            return Step::Slow;
        };
        let (PathBase::Register(local), []) = (path.base, path.steps.as_slice()) else {
            return Step::Slow;
        };
        if !self.locals_are_registers(position) {
            return Step::Slow;
        }
        self.release_register(position.frame.base() + local.index());
        Step::Done(position.ip)
    }

    /// Empties a register, as the VM's `Clear` does: a typed property that
    /// shared its reference with this register alone holds a value again.
    pub(super) fn release_register(&mut self, slot: usize) {
        if let Some(Some(Value::Reference(cell))) =
            self.registers.slot_mut_at(slot).map(Option::take)
        {
            release_property_reference(self.property_references, cell);
        }
    }

    /// `IterStartReference` of a place that holds an array: `subject` gets a
    /// reference to it, which the loop reads the array through every round.
    #[inline(never)]
    pub(super) fn start_reference_iteration(
        &mut self,
        position: Position,
        (iterator, subject): (IterId, Reg),
        path: PathId,
        copied: bool,
    ) -> Step {
        let Some(path) = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())
        else {
            return Step::Slow;
        };
        if !self.stack.current_iterators_mut().is_free(iterator.0) {
            return Step::Slow;
        }
        let reference = match (path.base, path.steps.as_slice()) {
            (PathBase::Register(local), []) => {
                let iterable = matches!(
                    self.registers
                        .stored_at(position.frame.base() + local.index()),
                    Some(Some(value)) if holds_array(value)
                );
                match iterable {
                    true => self.local_reference(position, local),
                    false => None,
                }
            }
            _ => self.existing_reference_at(position, path),
        };
        let Some(reference) = reference else {
            return Step::Slow;
        };
        if !holds_array(&reference) {
            return Step::Slow;
        }
        self.registers
            .put(position.frame.base() + subject.index(), reference);
        let walk = LiveWalk::start();
        if copied {
            walk.copied();
        }
        self.stack.current_iterators_mut().insert(
            iterator.0,
            IteratorState::over(Walked::Reference { subject, walk }),
        );
        Step::Switched(position.ip)
    }

    /// `IterNext` and `IterNextKeyed` of such a loop: the next element
    /// becomes a reference, and `value` gets another handle on it.
    #[inline(never)]
    pub(crate) fn next_reference(
        &mut self,
        position: Position,
        iterator: IterId,
        (key, value): (Option<Reg>, Reg),
        end: Target,
    ) -> Step {
        let base = position.frame.base();
        // The compiler gives such a loop registers of its own; a variable
        // would be assigned, not replaced.
        let locals = self.code.function(position.frame.function).locals.len();
        if value.index() < locals || key.is_some_and(|key| key.index() < locals) {
            return Step::Slow;
        }
        let Some(state) = self
            .stack
            .current_iterators_present()
            .and_then(|iterators| iterators.get_mut(iterator.0))
        else {
            return Step::Slow;
        };
        let Walked::Reference { subject, walk } = &state.walked else {
            return Step::Slow;
        };
        let subject = base + subject.index();
        let round = {
            let Some(Some(Value::Reference(cell))) = self.registers.stored_at(subject) else {
                return Step::Slow;
            };
            let Ok(mut held) = cell.try_borrow_mut() else {
                return Step::Slow;
            };
            let Value::Array(array) = &mut *held else {
                return Step::Slow;
            };
            walk.next_element(array)
        };
        let round = match round {
            LiveRound::Shared => match self.next_in_copy(position, (iterator, subject), value) {
                Some(round) => round,
                None => return Step::Slow,
            },
            round => round,
        };
        let LiveRound::Element(element_key, element) = round else {
            self.leave_reference_iteration(iterator, subject);
            self.release_register(subject);
            return Step::Done(end.index());
        };
        if let Some(key) = key {
            self.registers.put(base + key.index(), element_key.into());
        }
        if let Some(slot) = self.reference_target(position, value, locals) {
            self.bind_local_reference(slot, element);
            return Step::Done(position.ip + 2);
        }
        self.registers.put(base + value.index(), element);
        Step::Done(position.ip)
    }

    /// The round of a loop whose array got other owners before all of its
    /// elements were references: the loop goes on in a copy. The variable
    /// lets go of the last element first, as it does in this round anyway.
    /// Its reference would else tie that element of both arrays together.
    #[cold]
    #[inline(never)]
    fn next_in_copy(
        &mut self,
        position: Position,
        (iterator, subject): (IterId, usize),
        value: Reg,
    ) -> Option<LiveRound> {
        let locals = self.code.function(position.frame.function).locals.len();
        if let Some(slot) = self.reference_target(position, value, locals)
            && let Some(Some(Value::Reference(cell))) = self.registers.stored_at(slot)
            && Shared::strong_count(cell) == 2
            && Shared::weak_count(cell) == 0
        {
            self.release_register(slot);
        }
        let state = self
            .stack
            .current_iterators_present()?
            .get_mut(iterator.0)?;
        let Walked::Reference { walk, .. } = &state.walked else {
            return None;
        };
        let Some(Value::Reference(cell)) = self.registers.stored_at(subject)? else {
            return None;
        };
        match &mut *cell.try_borrow_mut().ok()? {
            Value::Array(array) => Some(walk.next_in_copy(array)),
            _ => None,
        }
    }

    /// After the last element. The array stays as it is: one with other
    /// owners is not separated for a loop that has ended.
    fn leave_reference_iteration(&mut self, iterator: IterId, subject: usize) {
        let Some(state) = self
            .stack
            .current_iterators_present()
            .and_then(|iterators| iterators.get_mut(iterator.0))
        else {
            return;
        };
        if let Walked::Reference { walk, .. } =
            std::mem::replace(&mut state.walked, Walked::Nothing)
            && let Some(Some(Value::Reference(cell))) = self.registers.stored_at(subject)
            && let Ok(mut held) = cell.try_borrow_mut()
            && let Value::Array(array) = &mut *held
            && let Some(array) = Shared::get_mut(array)
        {
            walk.leave(array);
        }
    }

    /// A plain `foreach ($items as &$value)` immediately binds the
    /// temporary and clears it. Move the handle straight to the variable
    /// when neither instruction can run PHP or be observed separately.
    #[inline]
    fn reference_target(&self, position: Position, temporary: Reg, locals: usize) -> Option<usize> {
        let function = position.frame.function;
        let [
            Instruction::BindReference { path, src },
            Instruction::Clear { reg },
            ..,
        ] = *self.code.instructions(function).get(position.ip..)?
        else {
            return None;
        };
        if src != temporary || reg != temporary || self.echo.is_none() || self.ids.has_doomed() {
            return None;
        }
        let path = self.code.function(function).paths.get(path.index())?;
        let (PathBase::Register(target), []) = (path.base, path.steps.as_slice()) else {
            return None;
        };
        let base = position.frame.base();
        let slot = base + target.index();
        if target.index() >= locals
            || self
                .registers
                .stored_at(base + temporary.index())?
                .is_some()
            || self
                .registers
                .stored_at(slot)?
                .as_ref()
                .is_some_and(Value::release_runs_code)
        {
            return None;
        }
        Some(slot)
    }

    /// Replacing the last alias of a typed property unwraps its slot.
    #[inline]
    pub(super) fn bind_local_reference(&mut self, slot: usize, value: Value) {
        let old = self.registers.slot_mut_at(slot).and_then(Option::take);
        self.registers.put(slot, value);
        if let Some(Value::Reference(old)) = old {
            release_property_reference(self.property_references, old);
        }
    }

    /// `IterEnd` of such a loop left before its last element.
    pub(super) fn end_reference_iteration(&mut self, position: Position, iterator: IterId) -> Step {
        let Some(iterators) = self.stack.current_iterators_present() else {
            return Step::Slow;
        };
        let Some(state) = iterators.get_mut(iterator.0) else {
            return Step::Slow;
        };
        let Walked::Reference { subject, .. } = state.walked else {
            return Step::Slow;
        };
        let walked = std::mem::replace(&mut state.walked, Walked::Nothing);
        iterators.remove(&iterator.0);
        let subject = position.frame.base() + subject.index();
        if let Walked::Reference { walk, .. } = walked
            && let Some(Some(array)) = self.registers.stored_at(subject)
        {
            crate::iteration::end_walk(walk, array);
        }
        self.release_register(subject);
        self.stack.settle_iterators();
        if let Some(frame) = self.stack.current_mut() {
            frame.set_ip(position.ip);
        }
        Step::Switched(position.ip)
    }
}

/// Whether `value` is an array, itself or through a reference.
fn holds_array(value: &Value) -> bool {
    value
        .try_deref()
        .is_ok_and(|value| matches!(&*value, Value::Array(_)))
}
