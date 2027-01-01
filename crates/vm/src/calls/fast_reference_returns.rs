//! The return of a function that returns by reference, in the interpreter
//! loop.
//!
//! ```php
//! class Registry {
//!     private array $items = [];
//!     public function &items(): array { return $this->items; }
//! }
//! $items = &$registry->items();      // the property itself
//! $items = $registry->items();       // a copy of what it holds
//! count($registry->items());         // only reads it
//! ```
//!
//! `MakeReference` turns the property into a reference, and `ReturnReference`
//! hands that reference to the caller's register. Most callers only read it:
//! the instruction after the call assigns the value, sends it to a parameter
//! that takes a value, or tests it. Such a caller gets the value at once
//! ([`Machine::leaves_a_value`]), as from any other function. When the
//! function returns a property, an element of one or a variable, it then
//! makes no reference at all ([`Machine::return_place_value`]). PHP code
//! cannot tell: a reference that nothing else holds is a plain value to it.
//!
//! A value that is no reference (PHP gives the notice "Only variable
//! references should be returned by reference"), one that the declared type
//! has to convert or refuse, the result of a magic method, a call from
//! native code, and a generator answer [`Step::Slow`] with nothing changed,
//! and the VM does the whole of it (`Vm::dispatched_return`).

use phera_bytecode::{Instruction, Path, PathBase, Reg, Step as PathStep};
use phera_value::Value;

use crate::calls::discarded_results::result_discarded;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::fast_calls::return_fits;
use crate::calls::frame::Frame;
use crate::calls::prepared_call::{CallFlags, CallKind, PreparedCallee};

impl Machine<'_> {
    /// Leaves `frame`, the running one, with the reference in `source`.
    #[inline(never)]
    pub(super) fn leave_by_reference<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        source: Reg,
    ) -> Step {
        let Some((caller, destination)) = self.reference_caller::<GUARDED>(frame) else {
            return Step::Slow;
        };
        // A result nobody uses goes before the function's variables.
        if GUARDED && result_discarded(self.code.instructions(caller.function), caller.ip()) {
            return Step::Slow;
        }
        let returned = frame.base() + source.index();
        let value = {
            let Some(reference @ Value::Reference(_)) = self.registers.value_at(returned) else {
                return Step::Slow;
            };
            let Ok(held) = reference.try_deref() else {
                return Step::Slow;
            };
            if !self.fits_return(frame, &held) {
                return Step::Slow;
            }
            self.leaves_a_value(caller, destination)
                .then(|| crate::fast::duplicate(&held))
        };
        let value = match value {
            Some(value) => {
                self.release_register(returned);
                value
            }
            None => self.registers.take(returned),
        };
        if GUARDED {
            self.keep_collected(frame);
        }
        self.stack.pop_for_return();
        self.finish_plain_return::<GUARDED>(frame, caller, destination, value)
    }

    /// `MakeReference` into `register` of the place `path` names, when all
    /// that the function still does is return it to a caller that only reads
    /// it: the whole return. `None`, with nothing changed, for anything else.
    /// Not for the guarded loop, where the order of releases can be seen.
    #[inline]
    pub(super) fn return_place_value(
        &mut self,
        position: Position,
        register: Reg,
        path: &Path,
    ) -> Option<Step> {
        let frame = position.frame;
        match self.code.instructions(frame.function).get(position.ip) {
            Some(Instruction::ReturnReference { src }) if *src == register => {}
            _ => return None,
        }
        let caller = self.stack.caller()?;
        if !self.leaves_a_value(*caller, frame.destination()?) {
            return None;
        }
        let (caller, destination) = self.reference_caller::<false>(frame)?;
        let value = match (path.base, path.steps.as_slice()) {
            (PathBase::Register(local), []) => {
                let value = self.registers.value_at(frame.base() + local.index())?;
                self.value_below(position, value, &[])?
            }
            _ => self.writable_place_value(position, path)?,
        };
        if !self.fits_return(frame, &value) {
            return None;
        }
        self.stack.pop_for_return();
        Some(self.finish_plain_return::<false>(frame, caller, destination, value))
    }

    /// The frame that `frame` returns to, and the register there, when its
    /// return needs nothing but the check of the value.
    fn reference_caller<const GUARDED: bool>(&self, frame: Frame) -> Option<(Frame, Reg)> {
        let destination = frame.destination()?;
        let depth = self.stack.depth();
        if depth <= self.stop + 1
            || self.code.facts(frame.function).local().is_none()
            || frame.kind() == CallKind::Constructor
            || (frame.has_side_state() && !self.releases_on_return::<GUARDED>(frame, depth))
            || (frame.has_extras() && self.stack.extras(depth - 1).holds_magic_entry())
            || self.stack.has_calls_from(frame.start())
        {
            return None;
        }
        Some((*self.stack.caller()?, destination))
    }

    /// Whether the declared return type takes `value`, which is no
    /// reference, as it is.
    fn fits_return(&self, frame: Frame, value: &Value) -> bool {
        self.code
            .facts(frame.function)
            .return_mask
            .is_none_or(|mask| {
                return_fits(mask, value) || self.returns_declared_class(frame, value)
            })
    }

    /// Whether `caller` takes the result of its call, in `result`, as a
    /// value: the next instruction reads it, before any PHP code can change
    /// the variable, or nobody does.
    fn leaves_a_value(&self, caller: Frame, result: Reg) -> bool {
        use Instruction as I;
        let code = self.code.instructions(caller.function);
        match code.get(caller.ip()) {
            Some(
                I::AssignTake { src, .. }
                | I::Assign { src, .. }
                | I::Return { src }
                | I::FetchIndex { base: src, .. }
                | I::BuiltinUnary { src, .. }
                | I::Cast { src, .. }
                | I::Echo { src }
                | I::IterStart { src, .. }
                | I::JumpIf { condition: src, .. }
                | I::JumpIfNot { condition: src, .. },
            ) if *src == result => true,
            Some(I::Binary { lhs, rhs, .. }) if *lhs == result || *rhs == result => true,
            Some(I::SendTake { src, .. } | I::SendValue { src, .. }) if *src == result => {
                self.next_parameter_takes_value()
            }
            _ => result_discarded(code, caller.ip()),
        }
    }

    /// Whether the next argument of the innermost prepared call goes to a
    /// parameter that takes a value.
    fn next_parameter_takes_value(&self) -> bool {
        let Some(call) = self.stack.last_call() else {
            return false;
        };
        let index = call.sent as usize;
        match call.callee {
            PreparedCallee::Php(function) => {
                !call.flags.contains(CallFlags::NAMED)
                    && !call.flags.contains(CallFlags::SIDE_ENTRIES)
                    && self.code.facts(function).takes_value(index)
            }
            PreparedCallee::Native(id) => {
                call.flags == CallFlags::default()
                    && self
                        .registry
                        .function_at(id)
                        .and_then(|entry| entry.params.get(index))
                        .is_some_and(|parameter| !parameter.by_ref)
            }
            _ => false,
        }
    }

    /// What `steps` lead to below `held`: itself, or an element of arrays
    /// that is there.
    pub(super) fn value_below(
        &self,
        position: Position,
        held: &Value,
        steps: &[PathStep],
    ) -> Option<Value> {
        if let Value::Reference(cell) = held {
            return self.value_below(position, &*cell.try_borrow().ok()?, steps);
        }
        let Some((step, below)) = steps.split_first() else {
            return Some(crate::fast::duplicate(held));
        };
        let (PathStep::Index(register), Value::Array(array)) = (step, held) else {
            return None;
        };
        let key = self
            .registers
            .array_key_at(position.frame.base() + register.index())?;
        self.value_below(position, key.get(array)?, below)
    }
}
