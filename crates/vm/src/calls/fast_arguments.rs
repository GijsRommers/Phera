//! Default and by-reference arguments in the interpreter loop.
//!
//! ```php
//! function step(int $value, int $by = 1, ?string $unit = null) { ... }
//! step($i);                // ReceiveDefault, LoadConst, CheckType
//! sort_in_place($items);   // SendLocal to a by-reference parameter
//! ```
//!
//! A parameter with a default starts with `ReceiveDefault`: if the caller
//! passed the argument, it jumps past the code that computes the default.
//! That code is ordinary instructions; a constant default is `LoadConst`
//! and, for a typed parameter, `CheckType`, which here only has to confirm
//! that the value already has the type. A local sent to a by-reference
//! parameter becomes a PHP reference (if it is not one yet) shared by the
//! caller's variable and the callee's parameter.

use std::cell::RefCell;

use phera_bytecode::{ConstId, Path, PathBase, PathId, Reg, Target, TypeId};
use phera_extension_api::FunctionEntry;
use phera_value::{ArrayKey, Value};

use crate::calls::call_state::CallTarget;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::prepared_call::{CallFlags, PreparedCall, PreparedCallee};
use crate::code_table::FunctionIndex;

impl Machine<'_> {
    /// Validate the whole spread before writing any argument. The VM handles
    /// names, references, type coercion and arguments beyond the parameters.
    #[inline(never)]
    pub(super) fn send_array_spread(&mut self, position: Position, source: Reg) -> Step {
        let operand = self
            .registers
            .slot_at(position.frame.base() + source.index());
        let Some(Some(source)) = operand.as_deref() else {
            return Step::Slow;
        };
        // A local unpack operand can itself be a reference.
        // Release its borrow before writing the first positional argument.
        let Ok(borrowed) = source.try_deref() else {
            return Step::Slow;
        };
        let Value::Array(array) = &*borrowed else {
            return Step::Slow;
        };
        let count = array.len();
        if count == 0 {
            return Step::Done(position.ip);
        }
        let Some(call) = self.stack.last_call().copied() else {
            return Step::Slow;
        };
        if call.flags.contains(CallFlags::NAMED)
            || call.flags.contains(CallFlags::MAGIC)
            || self.stack.top_named().is_some()
        {
            return Step::Slow;
        }
        let first = call.sent as usize;
        let base = call.base() + first;
        // `max(...$numbers)`: a built-in function's window starts with room
        // for its declared parameters, and a variadic one takes any number.
        let native = match call.callee {
            PreparedCallee::Native(id) => self.registry.function_at(id),
            PreparedCallee::Constructed => return Step::Slow,
            PreparedCallee::General => match self.stack.top_callee().map(|it| &it.target) {
                Some(CallTarget::Native(id)) => self.registry.function_at(*id),
                _ => None,
            },
            PreparedCallee::Php(_) => None,
        };
        let room = self.registers.len().saturating_sub(base);
        if (native.is_none() && room < count)
            || self
                .registers
                .window(base, count.min(room))
                .iter()
                .any(|x| x.is_some())
        {
            return Step::Slow;
        }
        let takes = |entry: &FunctionEntry, index: usize| {
            let last = entry.params.last().filter(|last| last.variadic);
            let parameter = entry.params.get(index).or(last);
            parameter.is_some_and(|parameter| !parameter.by_ref)
        };
        let accepts = |(offset, value): (usize, &Value)| {
            !value.is_reference()
                && match call.callee {
                    PreparedCallee::Php(function) => {
                        self.accepts_argument(function, first + offset, value)
                    }
                    other => match native {
                        Some(entry) => takes(entry, first + offset),
                        None => self.other_accepts(other, first + offset, value),
                    },
                }
        };
        let accepted = match array.list_slots() {
            Some((_, slots)) => slots.iter().flatten().enumerate().all(accepts),
            None => array.iter().enumerate().all(|(offset, (key, value))| {
                matches!(key, ArrayKey::Int(_)) && accepts((offset, value))
            }),
        };
        if !accepted {
            return Step::Slow;
        }
        let array = array.clone();
        drop(borrowed);
        self.registers.grow_to(base + count);
        let mut write = |(offset, value)| {
            self.registers
                .put_empty(base + offset, crate::fast::duplicate(value));
        };
        match array.list_slots() {
            Some((_, slots)) => slots.iter().flatten().enumerate().for_each(write),
            None => array
                .iter()
                .enumerate()
                .for_each(|(offset, (_, value))| write((offset, value))),
        }
        if let Some(call) = self.stack.last_call_mut() {
            call.mark_sent(first + count - 1, true);
        }
        Step::Done(position.ip)
    }

    /// `ReceiveDefault`: skip the default's code when the argument was passed.
    #[inline(always)]
    pub(super) fn receive_default(
        &self,
        position: Position,
        parameter: Reg,
        passed: Target,
    ) -> Step {
        let slot = position.frame.base() + parameter.index();
        match self.registers.one(slot).as_slice() {
            [Some(_)] => Step::Done(passed.index()),
            _ => Step::Done(position.ip),
        }
    }

    /// `LoadConst`: copy a literal of the file into a register.
    #[inline(always)]
    pub(super) fn load_constant(
        &mut self,
        position: Position,
        dst: Reg,
        constant: ConstId,
    ) -> Step {
        let cache = self.code.cache(position.frame.function);
        let Some(value) = cache.constants.get(constant.index()) else {
            return Step::Slow;
        };
        self.registers
            .put(position.frame.base() + dst.index(), value.clone());
        Step::Done(position.ip)
    }

    /// `CheckType` of a local that has the declared type already. A
    /// conversion, a class type or a frame with `foreach` state takes the
    /// general path.
    #[inline(always)]
    pub(super) fn check_type(&self, position: Position, local: Reg, ty: TypeId) -> Step {
        let frame = position.frame;
        let declared = &self.code.unit(frame.function).types[ty.index()];
        let accepted = match self.registers.one(frame.base() + local.index()).as_slice() {
            [Some(value)] => crate::types::accepts_as_is(value, declared),
            _ => false,
        };
        match accepted && !frame.has_extras() {
            true => Step::Done(position.ip),
            false => Step::Slow,
        }
    }

    /// Whether parameter `index` of a prepared call takes a reference (and
    /// is not variadic), which the general send would store as it is: a
    /// native parameter's type is the function's to check, and a PHP
    /// function's is for [`Self::accepts_reference`].
    pub(super) fn takes_reference(&self, call: &PreparedCall, index: usize) -> bool {
        let plain = call.flags == CallFlags::default();
        match call.callee {
            PreparedCallee::Php(function) => plain && self.code.takes_reference(function, index),
            PreparedCallee::Native(id) => plain && self.native_takes_reference(id, index),
            // `sort($this->names)`, which can call back into PHP code.
            PreparedCallee::General => {
                call.flags == CallFlags::DETAILS
                    && self.stack.top_callee().is_some_and(|callee| {
                        matches!(callee.target, CallTarget::Native(_))
                            && callee.parameters.get(index).is_some_and(|parameter| {
                                parameter.by_reference && !parameter.variadic
                            })
                    })
            }
            PreparedCallee::Constructed => false,
        }
    }

    /// Whether such a parameter takes a reference to `value` without a
    /// conversion: always, but for the declared type of a PHP function's.
    pub(super) fn accepts_reference(
        &self,
        callee: PreparedCallee,
        index: usize,
        value: &Value,
    ) -> bool {
        match callee {
            PreparedCallee::Php(function) => {
                !self.code.facts(function).is_typed(index)
                    || self
                        .code
                        .parameter_masks(function)
                        .get(index)
                        .is_some_and(|mask| mask.intersects(crate::types::own_type(value)))
            }
            _ => true,
        }
    }

    /// `SendLocal` to a by-reference parameter, from a function's own
    /// local: the local becomes a reference if it is not one, and the
    /// parameter shares it. Top-level code (whose variables may be globals)
    /// and frames with variables made by name take the general path.
    #[cold]
    #[inline(never)]
    pub(super) fn send_reference(&mut self, position: Position, local: Reg) -> Step {
        let Some(call) = self.stack.last_call().copied() else {
            return Step::Slow;
        };
        let index = call.sent as usize;
        if !self.takes_reference(&call, index) {
            return Step::Slow;
        }
        let Some(reference) = self.sent_local_reference(position, local, (call.callee, index))
        else {
            return Step::Slow;
        };
        self.registers.put(call.base() + index, reference);
        if let Some(call) = self.stack.last_call_mut() {
            call.mark_sent(index, true);
        }
        Step::Done(position.ip)
    }

    /// The reference to a local that such a send gives parameter `index` of
    /// `callee`.
    fn sent_local_reference(
        &mut self,
        position: Position,
        local: Reg,
        (callee, index): (PreparedCallee, usize),
    ) -> Option<Value> {
        let frame = position.frame;
        if (frame.has_extras() && !self.variables_are_registers())
            || self.code.local(frame.function).is_none()
        {
            return None;
        }
        let slot = frame.base() + local.index();
        let accepted = match self.registers.stored_at(slot)? {
            Some(value) => value
                .try_deref()
                .is_ok_and(|value| self.accepts_reference(callee, index, &value)),
            None => self.accepts_reference(callee, index, &Value::Null),
        };
        accepted.then(|| self.register_reference(slot))
    }

    /// `send`, in a run of sends, to parameter `index` of `function`, which
    /// takes no value: the reference to the variable, property or element it
    /// sends. `None`, with nothing changed that PHP code could see, for the
    /// separate send to do.
    #[inline(never)]
    pub(super) fn sent_reference(
        &mut self,
        position: Position,
        send: &phera_bytecode::Instruction,
        (function, index): (FunctionIndex, usize),
    ) -> Option<Value> {
        use phera_bytecode::Instruction;
        if !self.code.takes_reference(function, index) {
            return None;
        }
        let parameter = (PreparedCallee::Php(function), index);
        match *send {
            Instruction::SendLocal { local } => {
                self.sent_local_reference(position, local, parameter)
            }
            Instruction::SendPath { path } => self.sent_place_reference(position, path, parameter),
            _ => None,
        }
    }

    /// For a running frame with a side table (one inside `foreach`, say):
    /// whether its variables are all registers, so that a local may become
    /// a reference here. Out of line and cold, as its callers are inlined
    /// into the loop.
    #[cold]
    #[inline(never)]
    fn variables_are_registers(&self) -> bool {
        self.stack.current_extras().variables_are_registers()
    }

    /// Whether the running code reaches its variables through its registers
    /// alone, not by name as well: then a local can become a reference, or
    /// be unset, in its register.
    pub(super) fn locals_are_registers(&self, position: Position) -> bool {
        let frame = position.frame;
        !(frame.has_extras() && !self.variables_are_registers())
            && !self.code.function(frame.function).dynamic_scope
            && self.code.local(frame.function).is_some()
    }

    /// Makes `local` a reference, if it is not one, and gives another handle
    /// on it.
    pub(super) fn local_reference(&mut self, position: Position, local: Reg) -> Option<Value> {
        let slot = position.frame.base() + local.index();
        (self.locals_are_registers(position) && slot < self.registers.len())
            .then(|| self.register_reference(slot))
    }

    fn register_reference(&mut self, slot: usize) -> Value {
        if let Some(Some(Value::Reference(cell))) = self.registers.stored_at(slot) {
            return Value::Reference(cell.clone());
        }
        let cell = phera_value::Shared::new(RefCell::new(self.registers.take(slot)));
        self.registers
            .put_empty(slot, Value::Reference(cell.clone()));
        Value::Reference(cell)
    }

    /// Whether parameter `index` of a lean native call takes a reference
    /// (and is not variadic). Out of line, as `send_reference` is inlined
    /// into the loop.
    #[inline(never)]
    pub(super) fn native_takes_reference(
        &self,
        id: phera_extension_api::NativeId,
        index: usize,
    ) -> bool {
        self.registry
            .function_at(id)
            .and_then(|entry| entry.params.get(index))
            .is_some_and(|parameter| parameter.by_ref && !parameter.variadic)
    }

    /// `MakeReference` of a function's own plain local, as a direct native
    /// call's by-reference argument (`preg_match($pattern, $subject,
    /// $matches)`): the local becomes a reference if it is not one, and the
    /// register gets another handle on it. Under the same conditions as
    /// [`Self::send_reference`]; code whose variables can also be reached by
    /// name takes the general path too.
    #[inline(never)]
    pub(super) fn make_local_reference(
        &mut self,
        position: &Position,
        destination: Reg,
        path: PathId,
        fuse: bool,
    ) -> Step {
        let position = *position;
        let frame = position.frame;
        let function = self.code.function(frame.function);
        if !self.locals_are_registers(position) {
            return Step::Slow;
        }
        let Some(path) = function.paths.get(path.index()) else {
            return Step::Slow;
        };
        if fuse && let Some(step) = self.return_place_value(position, destination, path) {
            return step;
        }
        let Path {
            base: PathBase::Register(local),
            steps,
        } = path
        else {
            return self.make_place_reference(position, destination, path);
        };
        if !steps.is_empty() {
            return self.make_place_reference(position, destination, path);
        }
        let slot = frame.base() + local.index();
        if fuse
            && self.natives.lean
            && !self.count_instructions
            && self.echo.is_some()
            && let Some(next) = self.string_output_call(position, destination, slot)
        {
            return Step::Done(next);
        }
        if slot >= self.registers.len() {
            return Step::Slow;
        }
        let reference = self.register_reference(slot);
        self.registers
            .put_fast(frame.base() + destination.index(), reference);
        Step::Done(position.ip)
    }

    /// Fuse MakeReference and the adjacent direct call when the output
    /// already has a cell. On a decline the temporary is still empty and
    /// the regular send can run with the original arguments and call PC.
    #[inline]
    fn string_output_call(
        &mut self,
        position: Position,
        temporary: Reg,
        local: usize,
    ) -> Option<usize> {
        use phera_bytecode::Instruction;
        let facts = self.code.facts(position.frame.function);
        let Instruction::CallNativeDirect {
            function,
            args,
            count: 3,
            dst,
            ..
        } = *facts.instructions.get(position.ip)?
        else {
            return None;
        };
        let base = position.frame.base();
        let first = base + args.index();
        let result = base + dst.index();
        if args.index() + 2 != temporary.index()
            || result >= self.registers.len()
            || (first..first + 3).contains(&local)
            || self.registers.slot_at(first + 2)?.is_some()
        {
            return None;
        }
        let link = self
            .code
            .unit_cache(facts)
            .direct_native(function.index())?;
        if !link.accepts_string_output() {
            return None;
        }
        let body = self.registry.string_output_body(link.id)?;
        let Some(Value::Reference(cell)) = self.registers.stored_at(local)? else {
            return None;
        };
        crate::typed_references::check_array_output(cell, self.property_references).ok()?;
        drop(cell.try_borrow_mut().ok()?);
        let value = body(
            self.natives.state,
            self.registers.string_at(first)?,
            self.registers.string_at(first + 1)?,
            cell,
        )?;
        self.registers.clear_arguments(first, 2);
        self.registers.put_fast(result, value);
        Some(position.ip + 1)
    }
}
