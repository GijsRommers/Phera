//! `throw` with a `catch` in the frames that the interpreter loop runs.
//!
//! ```php
//! try { $repository->find($id); } catch (NotFound) { $row = null; }
//! ```
//!
//! The loop leaves the frames between the two as it leaves them on a plain
//! `return`, and goes on at the first test of the `catch`. A frame with more
//! to undo than its registers (a constructor, a `foreach`, a file, a call
//! from native code, a `finally`) leaves the exception to
//! [`Vm::handle_exception`](crate::Vm::handle_exception), with nothing
//! changed.

use phera_bytecode::{Instruction, Reg};
use phera_value::Value;

use super::execution_loop::{Machine, Position, Step};
use super::prepared_call::CallKind;
use crate::exception_unwind::handler_at;

impl Machine<'_> {
    #[inline(never)]
    pub(super) fn throw_step<const GUARDED: bool>(
        &mut self,
        position: &Position,
        source: Reg,
    ) -> Step {
        let position = *position;
        let thrown = position.frame.base() + source.index();
        let Some(Some(Value::Object(object))) = self.registers.stored_at(thrown) else {
            return Step::Slow;
        };
        let throwable = object
            .class
            .as_any()
            .downcast_ref::<crate::classes::Class>()
            .is_some_and(|class| class.is_throwable);
        let silent = self.echo.is_none_or(|echo| echo.reporter.silence() != 0);
        if !throwable
            || silent
            || !self.finally_stack.is_empty()
            || !self.captures.is_empty()
            || (GUARDED && self.ids.has_due())
        {
            return Step::Slow;
        }
        let object = object.clone();
        let code = self.code;
        let mut depth = self.stack.depth();
        let mut ip = position.ip;
        let (caught, target) = loop {
            if depth <= self.stop {
                return Step::Slow;
            }
            let Some(frame) = self.stack.frames().get(depth - 1).copied() else {
                return Step::Slow;
            };
            let function = code.function(frame.function);
            if depth < self.stack.depth() {
                ip = frame.ip();
            }
            // Checks of the parameters come before the body.
            let handler = (ip != 0).then(|| handler_at(function, ip)).flatten();
            if let Some(handler) = handler {
                let Some(target) = handler.catch else {
                    return Step::Slow;
                };
                // A loop inside the `try` ends here.
                let tried = handler.start.index()..handler.end.index();
                let loops = function.instructions.get(tried).unwrap_or_default();
                if frame.has_extras()
                    || self
                        .stack
                        .has_calls_from(frame.base() + function.registers as usize)
                    || (frame.has_iterators()
                        && loops.iter().any(|instruction| {
                            matches!(
                                instruction,
                                Instruction::IterNext { .. } | Instruction::IterNextKeyed { .. }
                            )
                        }))
                {
                    return Step::Slow;
                }
                break (handler, target);
            }
            if frame.has_side_state()
                || frame.kind() == CallKind::Constructor
                || frame.destination().is_none()
                || frame.returns_to_native_loop()
                || function.is_generator
                || self.code.facts(frame.function).local().is_none()
            {
                return Step::Slow;
            }
            depth -= 1;
        };
        while self.stack.depth() > depth {
            let Some(frame) = self.stack.current().copied() else {
                break;
            };
            self.stack.pop_for_return();
            // PHP frees the temporaries before the variables.
            let function = code.function(frame.function);
            let (first, end) = (function.locals.len(), function.registers as usize);
            if first < end {
                self.registers
                    .clear_arguments(frame.base() + first, end - first);
            }
            if GUARDED {
                self.registers
                    .release_frame(self.ids, frame.start(), frame.base());
            } else {
                self.registers.release_returned(frame.start(), frame.base());
            }
        }
        let Some(frame) = self.stack.current().copied() else {
            return Step::Slow;
        };
        let registers = code.function(frame.function).registers as usize;
        self.registers.truncate(frame.base() + registers);
        for register in &caught.cleanup {
            self.registers
                .clear_arguments(frame.base() + register.index(), 1);
        }
        self.registers.put(
            frame.base() + caught.exception.index(),
            Value::Object(object),
        );
        self.publish(target.index());
        Step::Switched(target.index())
    }
}
