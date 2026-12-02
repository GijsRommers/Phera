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
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::prepared_call::PreparedCallee;

impl Machine<'_> {
    /// `ReceiveDefault`: skip the default's code when the argument was passed.
    #[inline(always)]
    pub(super) fn receive_default(
        &self,
        position: Position,
        parameter: Reg,
        passed: Target,
    ) -> Step {
        let slot = position.frame.base() + parameter.index();
        match self.registers.window(slot, 1) {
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
        let accepted = match self.registers.window(frame.base() + local.index(), 1) {
            [Some(value)] => crate::types::accepts_as_is(value, declared),
            _ => false,
        };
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
    #[inline(always)]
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
        let reference = match self.registers.window(slot, 1) {
            [Some(Value::Reference(cell))] => Value::Reference(cell.clone()),
            [value] => {
                let value = value.clone().unwrap_or_default();
                let reference = Value::Reference(Rc::new(RefCell::new(value)));
                self.registers.put(slot, reference.clone());
                reference
            }
            _ => return Step::Slow,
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
        let reference = match self.registers.window(slot, 1) {
            [Some(Value::Reference(cell))] => Value::Reference(cell.clone()),
            [value] => {
                let value = value.clone().unwrap_or_default();
                let reference = Value::Reference(Rc::new(RefCell::new(value)));
                self.registers.put(slot, reference.clone());
                reference
            }
            _ => return Step::Slow,
        };
        self.registers
            .put(frame.base() + destination.index(), reference);
        Step::Done(position.ip)
    }
}
