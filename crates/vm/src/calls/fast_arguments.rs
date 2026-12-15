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
use std::rc::Rc;

use phera_bytecode::{ConstId, Path, PathBase, PathId, Reg, Target, TypeId};
use phera_value::{ArrayKey, Value};

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::prepared_call::{CallFlags, PreparedCallee};

impl Machine<'_> {
    /// Validate the whole spread before writing any argument. The VM handles
    /// names, references, type coercion and arguments beyond the parameters.
    #[inline(never)]
    pub(super) fn send_array_spread(&mut self, position: Position, source: Reg) -> Step {
        let val = self
            .registers
            .val_at(position.frame.base() + source.index());
        if val.is_undef() {
            return Step::Slow;
        }
        // A local unpack operand can itself be a reference.
        // Clone the `Rc<PhpArray>` (O(1)) so no borrow lives across writes.
        let array = if let Some(array) = self.registers.heap.as_array_rc(val) {
            array.clone()
        } else if let Some(cell) = self.registers.heap.as_ref_cell(val) {
            let Ok(borrowed) = cell.try_borrow() else {
                return Step::Slow;
            };
            let Value::Array(array) = &*borrowed else {
                return Step::Slow;
            };
            array.clone()
        } else {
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
        if base + count > self.registers.len()
            || self
                .registers
                .window_vals(base, count)
                .iter()
                .any(|v| v.is_defined())
        {
            return Step::Slow;
        }
        let native_params = match call.callee {
            PreparedCallee::Native(id) => {
                let Some(params) = self
                    .registry
                    .function_at(id)
                    .and_then(|entry| entry.params.get(first..first + count))
                else {
                    return Step::Slow;
                };
                Some(params)
            }
            PreparedCallee::Constructed => return Step::Slow,
            _ => None,
        };
        let accepts = |(offset, value): (usize, &Value)| {
            !value.is_reference()
                && match call.callee {
                    PreparedCallee::Php(function) => {
                        self.accepts_argument(function, first + offset, value)
                    }
                    PreparedCallee::Native(_) => native_params
                        .is_some_and(|params| !params[offset].by_ref && !params[offset].variadic),
                    other => self.other_accepts(other, first + offset, value),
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
        if self.registers.val_at(slot).is_defined() {
            Step::Done(passed.index())
        } else {
            Step::Done(position.ip)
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
        let val = self.registers.val_at(frame.base() + local.index());
        let accepted = val.is_defined()
            && !val.is_ref_handle()
            && declared.classes.is_empty()
            && declared.mask.intersects(self.registers.heap.own_type(val));
        match accepted && !frame.has_extras() {
            true => Step::Done(position.ip),
            false => Step::Slow,
        }
    }

    /// `SendLocal` to an untyped by-reference parameter of a PHP function,
    /// or to a by-reference parameter of a lean native call, from a
    /// function's own local: the local becomes a reference if it is not
    /// one, and the parameter shares it. Top-level code (whose variables
    /// may be globals), frames with variables made by name and typed PHP
    /// parameters take the general path.
    #[cold]
    #[inline(never)]
    pub(super) fn send_reference(&mut self, position: Position, local: Reg) -> Step {
        let Some(call) = self.stack.last_call().copied() else {
            return Step::Slow;
        };
        let index = call.sent as usize;
        let takes_reference = match call.callee {
            PreparedCallee::Php(function) => {
                let facts = self.code.facts(function);
                self.code.takes_reference(function, index) && !facts.is_typed(index)
            }
            // `preg_match($pattern, $subject, $matches)` in a namespace: the
            // general send would make the same reference and store it as it
            // is (a native parameter's type is the function's to check).
            PreparedCallee::Native(id) => self.native_takes_reference(id, index),
            PreparedCallee::General | PreparedCallee::Constructed => false,
        };
        let frame = position.frame;
        if !takes_reference
            || call.flags != Default::default()
            || (frame.has_extras() && !self.variables_are_registers())
            || self.code.local(frame.function).is_none()
        {
            return Step::Slow;
        }
        let slot = frame.base() + local.index();
        if !self.registers.has_window(slot, 1) {
            return Step::Slow;
        }
        let val = self.registers.val_at(slot);
        let reference = if let Some(cell) = self.registers.heap.as_ref_cell(val) {
            Value::Reference(cell.clone())
        } else {
            let value = self.registers.take(slot);
            let reference = Value::Reference(Rc::new(RefCell::new(value)));
            self.registers.put(slot, reference.clone());
            reference
        };
        self.registers.put(call.base() + index, reference);
        if let Some(call) = self.stack.last_call_mut() {
            call.mark_sent(index, true);
        }
        Step::Done(position.ip)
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
        position: Position,
        destination: Reg,
        path: PathId,
    ) -> Step {
        let frame = position.frame;
        let function = self.code.function(frame.function);
        if (frame.has_extras() && !self.variables_are_registers())
            || function.dynamic_scope
            || self.code.local(frame.function).is_none()
        {
            return Step::Slow;
        }
        let Some(Path {
            base: PathBase::Register(local),
            steps,
        }) = function.paths.get(path.index())
        else {
            return Step::Slow;
        };
        if !steps.is_empty() {
            return Step::Slow;
        }
        let slot = frame.base() + local.index();
        if !self.registers.has_window(slot, 1) {
            return Step::Slow;
        }
        let val = self.registers.val_at(slot);
        let reference = if let Some(cell) = self.registers.heap.as_ref_cell(val) {
            Value::Reference(cell.clone())
        } else {
            let value = self.registers.take(slot);
            let reference = Value::Reference(Rc::new(RefCell::new(value)));
            self.registers.put(slot, reference.clone());
            reference
        };
        self.registers
            .put_fast(frame.base() + destination.index(), reference);
        Step::Done(position.ip)
    }
}
