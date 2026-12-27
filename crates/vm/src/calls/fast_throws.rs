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

use crate::classes::{Class, MethodBody};
use crate::exception_traces::DeferredTrace;
use phera_bytecode::{Instruction, Reg};
use phera_value::{Properties, Value};
use std::rc::Rc;

use super::execution_loop::{Machine, Position, Step};
use super::prepared_call::CallKind;
use crate::exception_unwind::handler_at;

impl crate::Vm {
    /// These settings cannot change while the interpreter borrows the VM.
    /// Callback and generator sites, in contrast, can change inside the loop.
    pub(crate) fn construction_trace_args(&self) -> Option<bool> {
        (self.active_fiber.is_none()
            && self.generator_traces.is_empty()
            && self.error_handlers.warning_site.is_none()
            && self.diagnostic_location.is_none()
            && !self.request_end.shutting_down)
            .then_some(!self.error_handlers.trace_ignore_args)
    }
}

impl Machine<'_> {
    /// The built-in Exception and Error constructors with no arguments or
    /// just a string write at most the message. Fill the fresh template in
    /// one pass, leaving conversions and argument evaluation to the VM.
    /// No object ID or register is consumed until all checks have succeeded.
    #[inline(never)]
    pub(super) fn construct_throwable<const GUARDED: bool>(
        &mut self,
        position: Position,
        class: Rc<Class>,
    ) -> Option<Step> {
        use Instruction as I;
        let constructor = class.constructor.as_ref()?;
        // A compiled caller can resume at the instruction after the
        // constructor, including a Throw it handles itself.
        if !self.runs_lean()
            || self.code.has_compiled_bodies()
                && self.code.compiled_body(position.frame.function).is_some()
            || !matches!(constructor.declaring.as_str(), "Exception" | "Error")
            || !matches!(constructor.body, MethodBody::Native(entry) if entry.direct.is_some())
            || constructor.visibility != phera_bytecode::Visibility::Public
        {
            return None;
        }
        let function = position.frame.function;
        let base = position.frame.base();
        let code = self.code.instructions(function).get(position.ip..)?;
        let (destination, message) = match code {
            [I::Call { dst, .. }, ..] => (*dst, None),
            [send, I::Call { dst, .. }, ..] => {
                let value = match *send {
                    I::SendConst { constant } => {
                        self.code.cache(function).constants.get(constant.index())?
                    }
                    I::SendLocal { local: src }
                    | I::SendTake { src, .. }
                    | I::SendValue { src, .. } => {
                        self.registers.stored_at(base + src.index())?.as_ref()?
                    }
                    _ => return None,
                };
                value.as_str_bytes()?;
                (*dst, Some(value))
            }
            _ => return None,
        };
        let properties = self.throwable_properties(position, &class, message)?;
        let next = position.ip + 1 + usize::from(message.is_some());
        let object = self.classes.allocate_with_properties(class, properties);
        if let I::SendTake { src, .. } = code[0] {
            drop(self.registers.take_defined(base + src.index()));
        }
        self.registers
            .put(base + destination.index(), Value::Object(object));
        // The constructor has committed. If the unwind needs the VM, resume
        // at Throw with its object in place, never at New.
        if !GUARDED
            && !self.count_instructions
            && let Some(&I::Throw { source }) = self.code.instructions(function).get(next)
            && source == destination
            && let Step::Switched(ip) = self.throw_step::<false>(
                &Position {
                    ip: next + 1,
                    ..position
                },
                source,
            )
        {
            return Some(Step::Switched(ip));
        }
        Some(Step::Done(next))
    }

    /// Only replace slots with the native layout. No property lookup or
    /// detachment of the template is needed until we know the call qualifies.
    fn throwable_properties(
        &self,
        position: Position,
        class: &Class,
        message: Option<&Value>,
    ) -> Option<Properties> {
        let arguments = self.exception_args?;
        let depth = self.stack.depth();
        if depth > crate::recursion_memory::LONG_TRACE
            || self.stack.memory.traces_exceed_limit()
            || self.stack.has_looped_sites()
            || !self.callback_sites.is_empty()
        {
            return None;
        }
        // The native roots share these slots. A subclass may have made
        // file or line public or moved them, in which case use the VM.
        let template = self.classes.template(class)?;
        let keys = template.layout()?.keys();
        if keys.get(3)?.as_str_bytes()? != b"\0*\0file"
            || keys.get(4)?.as_str_bytes()? != b"\0*\0line"
            || !matches!(
                keys.get(5)?.as_str_bytes()?,
                b"\0Exception\0trace" | b"\0Error\0trace"
            )
        {
            return None;
        }
        if message.is_some()
            && (keys.first()?.as_str_bytes()? != b"\0*\0message"
                || !matches!(
                    template.slot(0)?,
                    Value::Null | Value::Int(_) | Value::String(_) | Value::InternedStr(_)
                ))
        {
            return None;
        }
        let mut properties = template.clone();
        // The active frame's IP is local to the interpreter until it exits.
        let mut current = self.frame_view(position.frame);
        current.frame.set_ip(position.ip);
        if depth == 1 {
            // The empty trace is already in the template at top level.
            if current.function_id().is_some()
                || !matches!(properties.slot(5), Some(Value::Array(a)) if a.is_empty())
            {
                return None;
            }
        } else {
            let redact = class
                .hooks
                .as_ref()
                .is_some_and(|hooks| hooks.redact_trace_arguments);
            let trace = DeferredTrace::for_constructor(current, self.stack, arguments, redact)?;
            // Deferring first also detaches the shared slots for file and line.
            if !properties.defer_slot(5, trace) {
                return None;
            }
        }
        properties.set_slot(3, current.cache().trace_file(current.unit()))?;
        properties.set_slot(4, Value::Int(current.line() as i64))?;
        if let Some(message) = message {
            properties.set_slot(0, message.duplicate())?;
        }
        Some(properties)
    }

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
        let Some(thrown_class) = object.class.as_any().downcast_ref::<Class>() else {
            return Step::Slow;
        };
        let silent = self.echo.is_none_or(|echo| echo.reporter.silence() != 0);
        if !thrown_class.is_throwable
            || silent
            || !self.finally_stack.is_empty()
            || !self.captures.is_empty()
            || (GUARDED && self.ids.has_due())
        {
            return Step::Slow;
        }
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
                // Resolve the first catch while we still have the thrown class.
                // A miss, a union's next test or a pending destructor goes
                // through the normal branch instructions.
                // Compiled bodies must resume at the handler's entry IP.
                if !GUARDED
                    && !self.count_instructions
                    && (!code.has_compiled_bodies() || code.compiled_body(frame.function).is_none())
                    && let Some(&Instruction::InstanceOfBranchIf {
                        src,
                        class,
                        target: body,
                    }) = function.instructions.get(target.index())
                    && src == handler.exception
                    && body.index() > target.index()
                    && let Some(id) =
                        code.unit_symbol_class_index(frame.function, class, self.classes)
                    && id.is_valid()
                    && thrown_class.derives_from_index(id)
                {
                    break (handler, body);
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
        let object = object.clone();
        while self.stack.depth() > depth {
            let Some(frame) = self.stack.current().copied() else {
                break;
            };
            self.stack.pop_for_return();
            // PHP frees the temporaries before the variables.
            let function = code.function(frame.function);
            let (first, end) = (function.locals.len(), function.registers as usize);
            if first < end {
                let locals_end = frame.base() + first;
                if self.registers.len() == frame.base() + end {
                    // Nothing follows the temporaries. Exclude them from the
                    // subsequent scan that releases the locals and receiver.
                    self.registers.truncate(locals_end);
                } else {
                    self.registers.clear_arguments(locals_end, end - first);
                }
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
        let end = self.frame_view(frame).end();
        self.registers.truncate(end);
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
