//! One iterative unwind routine crosses PHP frames and native callback boundaries.
//!
//! `try { invoke(); } catch (Error $error) { recover(); }` has no try-entry
//! instruction. Its table covers invoke's instructions and names the catch
//! tests. A throw scans the innermost handler in each frame; frames without
//! one release their registers, iterators and incomplete argument lists. The
//! surviving frame receives the same object in a reserved register and resumes
//! its instanceof tests. At a native callback boundary the object travels in
//! NativeError::Unwind until the outer interpreter resumes this same algorithm.

use crate::{
    Vm,
    autoload::RequiredDeclaration,
    calls::frame::Frame,
    exceptions::{Thrown, throwable_root},
    finally::Continuation,
};
use phera_bytecode::{Handler, Instruction, IterId};
use phera_extension_api::NativeError;
use phera_value::Shared;
use phera_value::{ArrayKey, Object, Value};

impl Vm {
    /// Goes on in the `catch` or `finally` for an exception, when that is
    /// all there is to do. The async shell takes the error otherwise
    /// (`Vm::recover`): it runs a destructor or an error handler first, or
    /// gives the exception to native code. A class that is missing is loaded
    /// in the loop too (`calls::class_loads`).
    #[cold]
    #[inline(never)]
    pub(crate) fn catch_in_loop(
        &mut self,
        error: NativeError,
        stop: usize,
    ) -> Result<(), NativeError> {
        if crate::autoload::ClassMiss::is(&error) {
            return self.start_class_load(error, stop);
        }
        let is_thrown = match &error {
            NativeError::Unwind(payload) => payload.0.is::<Thrown>(),
            NativeError::Throw { .. } => true,
        };
        if !is_thrown
            || self.debugger.is_some()
            || !self.error_handlers.pending.is_empty()
            || self.generator_releases_pending()
            || self.classes.ids().has_due()
            || self.destructors_due()
            || !self.has_handler(stop)
        {
            return Err(error);
        }
        self.handle_exception(error, stop)
    }

    /// Whether a frame above depth `stop` has a `catch` or `finally` around
    /// what it runs now.
    fn has_handler(&self, stop: usize) -> bool {
        let frames = self.call_stack.frames();
        frames
            .get(stop..)
            .unwrap_or_default()
            .iter()
            .rev()
            .any(|frame| {
                frame.ip() != 0
                    && handler_at(self.code.function(frame.function), frame.ip()).is_some()
            })
    }

    /// Only error exits consult tables; normal instruction dispatch remains unchanged.
    pub(crate) fn handle_exception(
        &mut self,
        error: NativeError,
        stop: usize,
    ) -> Result<(), NativeError> {
        let error = self.materialize_error(error);
        let NativeError::Unwind(payload) = error else {
            return Err(error);
        };
        let thrown = match payload.0.downcast::<Thrown>() {
            Ok(thrown) => thrown,
            Err(payload) if payload.is::<crate::fibers::GracefulClose>() => {
                return self.unwind_fiber_close(stop);
            }
            Err(payload) => return Err(NativeError::Unwind(phera_extension_api::Unwind(payload))),
        };
        let object = thrown.object;
        let mut skip_handlers = thrown.skip_handlers;
        while self.call_stack.depth() > stop {
            let handler = self.current().and_then(|frame| {
                // Parameter checks occur before the body and cannot enter its catches.
                if frame.ip() == 0 || skip_handlers == Some(self.call_stack.depth()) {
                    return None;
                }
                handler_at(frame.function(), frame.ip()).cloned()
            });
            let target = handler
                .as_ref()
                .and_then(|handler| handler.catch.or(handler.finally));
            self.replace_finally_exceptions(&object, target.map(|target| target.index()));
            if let (Some(handler), Some(target)) = (handler, target) {
                self.prepare_handler(&handler, target.index());
                if let Some(target) = handler.catch {
                    self.set(handler.exception, Value::Object(object));
                    return self.jump(target);
                }
                if let Some(target) = handler.finally {
                    return self.enter_finally(
                        handler.exception,
                        target,
                        Continuation::Throw { object },
                    );
                }
            }
            if skip_handlers == Some(self.call_stack.depth()) {
                skip_handlers = None;
            }
            let declaration = self.discard_exception_frame()?;
            if declaration.is_some() {
                let error = Thrown {
                    object,
                    skip_handlers,
                };
                return Err(self.required_declaration_failure(error.into_error(), declaration));
            }
        }
        Err(Thrown {
            object,
            skip_handlers,
        }
        .into_error())
    }

    /// A fiber's graceful close runs finally blocks and skips PHP catches.
    #[cold]
    fn unwind_fiber_close(&mut self, stop: usize) -> Result<(), NativeError> {
        while self.call_stack.depth() > stop {
            let handler = self.current().and_then(|frame| {
                let position = frame.ip().saturating_sub(1);
                frame
                    .function()
                    .handlers
                    .iter()
                    .find(|handler| {
                        handler.finally.is_some()
                            && handler.start.index() <= position
                            && position < handler.end.index()
                    })
                    .cloned()
            });
            let target = handler.as_ref().and_then(|handler| handler.finally);
            if let (Some(handler), Some(target)) = (handler, target) {
                self.prepare_handler(&handler, target.index());
                return self.enter_finally(handler.exception, target, Continuation::FiberClose);
            }
            self.discard_exception_frame()?;
        }
        Err(crate::fibers::GracefulClose::error())
    }

    /// Abandoned calls and try-local expression owners cannot survive into a catch.
    fn prepare_handler(&mut self, handler: &Handler, target: usize) {
        let Some(frame) = self.current() else {
            return;
        };
        let (base, end) = (frame.base(), frame.end());
        let iterators = if self.call_stack.current_iterates() {
            left_iterators(&frame.function().instructions, target)
        } else {
            Vec::new()
        };
        self.end_reference_loops(iterators.iter().copied());
        if let Some(frame) = self.call_stack.current().copied() {
            self.abandon_frame_calls(&frame, end, handler.cleanup.iter().copied());
        }
        self.closure_captures.retain(|capture| capture.base < base);
        self.registers.truncate(end);
        for register in &handler.cleanup {
            self.registers.clear_arguments(base + register.index(), 1);
        }
        if !iterators.is_empty() {
            let running = self.call_stack.current_iterators_mut();
            for iterator in iterators {
                running.remove(&iterator.0);
            }
            self.call_stack.settle_iterators();
        }
        self.restore_lexical_silence(Some(target));
    }

    fn restore_lexical_silence(&mut self, target: Option<usize>) {
        if self.diagnostic_reporter.silence() == 0 {
            return;
        }
        let depth =
            self.frames()
                .rev()
                .enumerate()
                .map(|(index, frame)| {
                    let end = if index == 0 {
                        target.unwrap_or_else(|| frame.ip())
                    } else {
                        frame.ip()
                    };
                    frame.function().instructions.iter().take(end).fold(
                        0usize,
                        |depth, instruction| match instruction {
                            Instruction::BeginSilence => depth + 1,
                            Instruction::EndSilence => depth.saturating_sub(1),
                            _ => depth,
                        },
                    )
                })
                .sum();
        self.restore_silence(depth);
    }

    /// Include symbol-table changes survive exceptional exit just as normal return.
    /// The answer is that of [`Vm::abandon_native_loop`].
    fn discard_exception_frame(&mut self) -> Result<Option<RequiredDeclaration>, NativeError> {
        let mut declaration = None;
        if self.call_stack.current_iterates()
            && let Some(frame) = self.current()
        {
            let loops = frame.function().iterators;
            self.end_reference_loops((0..loops).map(IterId));
        }
        self.finish_include_scope()?;
        self.abandon_native_view();
        if let Some(frame) = self.call_stack.current().copied()
            && frame.has_extras()
        {
            let extras = self.call_stack.current_extras_mut();
            let guards = extras.take_magic_guards();
            self.registers
                .keep_past_locals(frame.start(), extras.take_outliving());
            self.pop_property_guards(guards);
        }
        // Before the loops, which go with the frame.
        if let Some(frame) = self.call_stack.current().copied() {
            self.abandon_calls_of(&frame);
        }
        if let Some(frame) = self.call_stack.pop() {
            self.closure_captures
                .retain(|capture| capture.base < frame.base());
            self.mark_failed_constructor(&frame);
            self.release_temporaries(&frame);
            self.registers
                .release_frame(&self.object_ids, frame.start(), frame.base());
            // The built-in that called it lets go of its result after that.
            if frame.returns_to_native_loop() {
                declaration = self.abandon_native_loop();
            }
        }
        self.fail_looped_generator()?;
        self.restore_lexical_silence(None);
        Ok(declaration)
    }

    /// Empties the temporaries of a frame that leaves in the middle of a
    /// statement (a `foreach` subject, an operand, an argument). PHP frees
    /// those before the function's variables, in order.
    pub(crate) fn release_temporaries(&mut self, frame: &Frame) {
        let function = self.code.function(frame.function);
        let (first, end) = (function.locals.len(), function.registers as usize);
        if first < end {
            self.registers
                .clear_arguments(frame.base() + first, end - first);
        }
    }

    /// A throw escaping finally appends its saved exception to the new previous chain.
    fn replace_finally_exceptions(&mut self, object: &Shared<Object>, target: Option<usize>) {
        if self.finally_stack.is_empty() {
            return;
        }
        let Some(frame) = self.call_stack.current() else {
            return;
        };
        let frame_base = frame.base();
        let instructions = &self.code.function(frame.function).instructions;
        let mut index = self.finally_stack.len();
        while index > 0 {
            index -= 1;
            let saved = &self.finally_stack[index];
            if saved.frame_base != frame_base
                || target.is_some_and(|target| saved.contains(target, instructions))
            {
                continue;
            }
            if let Continuation::Throw { object: previous } =
                self.finally_stack.remove(index).continuation
            {
                append_previous(object, 1, previous);
            }
        }
    }
}

/// The innermost handler around the instruction before `ip`.
pub(crate) fn handler_at(function: &phera_bytecode::Function, ip: usize) -> Option<&Handler> {
    let position = ip.saturating_sub(1);
    function
        .handlers
        .iter()
        .find(|handler| handler.start.index() <= position && position < handler.end.index())
}

/// Append at the tail, avoiding self-links and cycles as Zend does on replacement throws.
/// `held` is how often the caller itself holds `object`.
pub(crate) fn append_previous(object: &Shared<Object>, held: usize, previous: Shared<Object>) {
    let chain = PreviousKeys::new();
    let Some(last) = chain.last(object) else {
        return;
    };
    // Chains that share an exception end in the same one. The chain of
    // `previous` can be as long as exceptions are nested, so it is not
    // walked when nothing else holds the end of the other.
    let owners = if Shared::ptr_eq(&last, object) {
        held
    } else {
        1
    };
    if Shared::strong_count(&last) > owners + 1
        && chain
            .last(&previous)
            .is_none_or(|shared| Shared::ptr_eq(&shared, &last))
    {
        return;
    }
    let key = Object::private_key(throwable_root(&last), "previous");
    last.set(key, Value::Object(previous));
}

/// The private `$previous` of both roots, made once for a walk.
struct PreviousKeys([ArrayKey; 2]);

impl PreviousKeys {
    fn new() -> Self {
        Self(["Exception", "Error"].map(|root| Object::private_key(root, "previous")))
    }

    fn previous(&self, exception: &Object) -> Option<Shared<Object>> {
        match self.0.iter().find_map(|key| exception.get(key)) {
            Some(Value::Object(previous)) => Some(previous),
            _ => None,
        }
    }

    /// The end of the chain from `first`; none when code made it a circle.
    fn last(&self, first: &Shared<Object>) -> Option<Shared<Object>> {
        let mut last = first.clone();
        let mut mark = first.clone();
        let (mut steps, mut until_mark) = (0usize, 16);
        while let Some(next) = self.previous(&last) {
            if Shared::ptr_eq(&next, &mark) {
                return None;
            }
            steps += 1;
            if steps == until_mark {
                until_mark *= 2;
                mark = next.clone();
            }
            last = next;
        }
        Some(last)
    }
}

/// The iterators of the loops that a jump to the handler at `target` leaves.
///
/// Loops that never run together share an iterator:
///
/// ```php
/// foreach ($a as &$x) { }
/// foreach ($b as &$y) { try { f(); } catch (E) { /* target */ } }
/// ```
///
/// The first loop does not contain the handler, but its iterator is the one
/// that the second loop still walks with.
pub(crate) fn left_iterators(
    instructions: &[Instruction],
    target: usize,
) -> Vec<phera_bytecode::IterId> {
    let loops = || {
        instructions
            .iter()
            .enumerate()
            .filter_map(|(start, instruction)| match instruction {
                Instruction::IterNext { iter, end, .. }
                | Instruction::IterNextKeyed { iter, end, .. } => {
                    Some((*iter, start <= target && target < end.index()))
                }
                _ => None,
            })
    };
    let running: Vec<_> = loops()
        .filter_map(|(iterator, contains)| contains.then_some(iterator))
        .collect();
    loops()
        .filter_map(|(iterator, _)| (!running.contains(&iterator)).then_some(iterator))
        .collect()
}
