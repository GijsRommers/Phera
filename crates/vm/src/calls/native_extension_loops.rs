//! An extension's built-in whose callbacks run on the frame stack.
//!
//! ```php
//! // Carbon::isoFormat(): one callback per token of the format.
//! preg_replace_callback('/YYYY|MM|DD/', fn ($m) => $this->token($m[0]), $format);
//! ```
//!
//! An extension that registers a `CallbackLoop` for a function
//! (`Registry::function_with_callback_loop`) gives the VM the built-in as a
//! state that says what it needs next instead of awaiting it. The VM keeps
//! that state on the native loop stack (`calls::native_loops`) and does
//! what each step asks: enter a callback as an ordinary frame marked as
//! returning to the built-in, convert an object to a string, or return the
//! result to the caller's register. So a callback costs what a PHP call
//! costs, not an async call into PHP each time.
//!
//! The call is taken only when it is plain (no named arguments, no error
//! handler waiting to run) and every callback resolves without the
//! autoloader to PHP code that runs as an ordinary frame; otherwise it runs
//! the function's async handler as before.
//!
//! ```php
//! json_encode($rows);   // calls jsonSerialize() of each row that has one
//! ```
//!
//! Such a built-in has no callbacks to resolve before it starts. It names
//! the object and the method when it gets there (`LoopStep::CallMethod`),
//! and the method is entered in the same way.
//!
//! A callback that throws unwinds
//! its frame, and the state finishes what PHP still does on the way out
//! (`CallbackLoop::abandon`) before the exception goes on.

use phera_bytecode::Reg;
use phera_extension_api::{CallbackLoop, Context, FunctionEntry, LoopStep};
use phera_extension_api::{NativeError, value::Value};
use phera_value::{Object, Shared};

use crate::Vm;
use crate::calls::call_state::Callee;
use crate::calls::callback_binding::ArgumentOrigin;
use crate::calls::execution_loop::BatchExit;
use crate::calls::native_loop_steps::{LoopArguments, LoopTurn};
use crate::calls::native_loops::{ExtensionLoop, Kind, NativeLoop, Wanted};
use crate::error_traces::NativeCaller;

impl Vm {
    /// `Call` of `entry`, an async built-in, as a native loop when it has a
    /// callback loop; `None` with nothing changed when it has none, or the
    /// call or its callbacks are not ones it takes (see the module).
    #[inline(never)]
    pub(crate) fn start_extension_loop(
        &mut self,
        destination: Reg,
        entry: FunctionEntry,
    ) -> Result<Option<Option<BatchExit>>, NativeError> {
        let Some(plan) = self.registry.callback_loop(entry.id) else {
            return Ok(None);
        };
        let call = *self.call_stack.top_call()?;
        let plain = call.is_plain()
            && self
                .call_stack
                .top_named()
                .is_none_or(crate::calls::prepared_call::NamedArguments::is_empty)
            && self.error_handlers.pending.is_empty();
        if !plain || self.call_stack.nests_too_deep(&self.code) {
            return Ok(None);
        }
        let sent = call.sent as usize;
        let mut arguments = self.call_stack.native_arguments();
        for slot in self.registers.window(call.base(), sent).iter() {
            let Some(value) = slot.as_ref() else {
                self.call_stack.recycle_native_arguments(arguments);
                return Ok(None);
            };
            arguments.push(value.clone());
        }
        let Some(state) = plan(&arguments) else {
            self.call_stack.recycle_native_arguments(arguments);
            return Ok(None);
        };
        let Some(callees) = self.loop_callees(state.callbacks()) else {
            self.call_stack.recycle_native_arguments(arguments);
            return Ok(None);
        };
        // The call is taken over: its arguments go to the callback site
        // that puts the built-in in traces while its callbacks run.
        self.call_stack.pop_call()?;
        self.registers.truncate(call.start());
        self.push_native_callback(NativeCaller::Function {
            name: entry.name,
            arguments,
        });
        let callee = callees
            .first()
            .map_or_else(Callee::unresolved, Callee::clone);
        let depth = self.call_stack.depth() + 1;
        let extension = ExtensionLoop {
            state: Some(state),
            callees,
            current: Some(0),
            wants: None,
        };
        self.call_stack.native_loops.push(NativeLoop {
            extension: Some(Box::new(extension)),
            ..NativeLoop::new(depth, destination, Kind::Stepped, callee)
        });
        self.extension_loop_step(|state, context| state.start(context))?;
        Ok(Some(None))
    }

    /// The callbacks resolved, when each runs on the frame stack.
    fn loop_callees(&mut self, callbacks: &[Value]) -> Option<Vec<Callee>> {
        let mut callees = Vec::with_capacity(callbacks.len());
        for callback in callbacks {
            if !self.callable_ready_for_loop(callback) {
                return None;
            }
            let callee = self.resolve_checked_callable(callback).ok()?;
            if !self.callback_runs_on_the_frame_stack(&callee) {
                return None;
            }
            callees.push(callee);
        }
        Some(callees)
    }

    /// A callback of an extension's native loop returned `value`: its next
    /// step.
    pub(super) fn resume_extension_loop(&mut self, value: Value) -> Result<(), NativeError> {
        // The object whose method ran goes when the built-in lets go of it.
        if let Some(native_loop) = self.call_stack.native_loops.last_mut()
            && let Some(extension) = &native_loop.extension
            && extension.current.is_none()
        {
            native_loop.callee.release_receiver();
        }
        self.extension_loop_step(|state, context| state.resume(context, value))
    }

    /// The extension's built-in of the innermost native loop, if it is one.
    fn extension_loop(&mut self) -> Option<&mut ExtensionLoop> {
        self.call_stack
            .native_loops
            .last_mut()?
            .extension
            .as_deref_mut()
    }

    /// Whether the innermost native loop goes on with the pending callbacks:
    /// it waits for what it asked for (`Wanted`), for an argument of its
    /// callback as a string, or was delayed. Not while PHP code runs that it waits for.
    pub(crate) fn native_loop_waits(&self) -> bool {
        self.call_stack
            .native_loops
            .last()
            .is_some_and(|native_loop| {
                if native_loop.depth != self.call_stack.depth() + 1 {
                    return false;
                }
                native_loop.converts_arguments
                    || native_loop.delayed.is_some()
                    || native_loop.load.as_ref().is_some_and(|load| load.waits)
                    || native_loop
                        .extension
                        .as_ref()
                        .is_some_and(|extension| extension.wants.is_some())
            })
    }

    /// An exception came out of the PHP code the innermost native loop waited
    /// for: the built-in ends with it. No frame does that, as the callback's
    /// is gone.
    pub(crate) fn abandon_waiting_native_loop(&mut self, error: NativeError) -> NativeError {
        if !self.native_loop_waits() {
            return error;
        }
        let declaration = self.abandon_native_loop();
        self.required_declaration_failure(error, declaration)
    }

    /// Goes on with a native loop that waits. What it asked for is done
    /// here: the object's `__toString()` runs with the pending callbacks.
    /// When it throws, the built-in ends with that.
    pub(crate) async fn continue_waiting_native_loop(&mut self) -> Result<(), NativeError> {
        if let Some(state) = self.call_stack.native_loops.last_mut()
            && let Some(turn) = state.delayed.take()
        {
            return self.take_loop_turn(*turn);
        }
        if let Some(state) = self.call_stack.native_loops.last_mut()
            && std::mem::take(&mut state.converts_arguments)
        {
            let origin = state.origin;
            let entered = self.enter_converted_loop_callback(origin).await;
            return entered.map_err(|error| self.end_failed_loop(error));
        }
        if self.take_waiting_loader() {
            return Box::pin(self.call_waiting_loader()).await;
        }
        let Some(wanted) = self
            .extension_loop()
            .and_then(|extension| extension.wants.take())
        else {
            return Ok(());
        };
        let answer = match wanted {
            Wanted::Text(value) => self.stringify_value(&value).await.map(Value::String),
            Wanted::Method(callee) => self.invoke_resolved_callable(*callee, []).await,
            Wanted::View(request) => {
                let destination = self.end_native_loop()?;
                let result = Box::pin(self.drive_view_request(destination, *request)).await?;
                if let Some(value) = result {
                    self.set(destination, value);
                }
                return Ok(());
            }
        };
        match answer {
            Ok(value) => self.resume_extension_loop(value),
            Err(error) => {
                self.record_loop_failure(&error);
                self.abandon_native_loop();
                Err(error)
            }
        }
    }

    /// Runs one step of the innermost native loop's state and does what it
    /// asks.
    fn extension_loop_step(
        &mut self,
        step: impl FnOnce(&mut dyn CallbackLoop, &mut dyn Context) -> LoopStep,
    ) -> Result<(), NativeError> {
        let Some(mut state) = self
            .extension_loop()
            .and_then(|extension| extension.state.take())
        else {
            return Err(internal_error!("native loop state"));
        };
        let queued = self.error_handlers.pending.len();
        let next = step(&mut *state, self);
        let warned = self.error_handlers.pending.len() > queued;
        // Otherwise the built-in is still in traces when the handler runs.
        if warned && matches!(next, LoopStep::Done(_)) {
            self.attach_loop_trace(queued);
        }
        let Some(extension) = self.extension_loop() else {
            return Err(internal_error!("native loop state"));
        };
        extension.state = Some(state);
        match next {
            LoopStep::Call { callback, argument } => {
                if extension.current != Some(callback) {
                    let Some(callee) = extension.callees.get(callback).cloned() else {
                        return Err(internal_error!("native loop callback"));
                    };
                    extension.current = Some(callback);
                    if let Some(native_loop) = self.call_stack.native_loops.last_mut() {
                        native_loop.callee = callee;
                    }
                }
                let turn = LoopTurn::Call(LoopArguments::one(argument));
                if warned {
                    self.delay_native_loop(turn);
                    return Ok(());
                }
                self.take_loop_turn(turn)
            }
            LoopStep::CallMethod { object, method } => {
                extension.current = None;
                match self.loop_method(object, method) {
                    Ok(()) => self.call_method_from_loop(warned),
                    Err(error) => Err(self.end_failed_loop(error)),
                }
            }
            LoopStep::Stringify(value) => {
                extension.wants = Some(Wanted::Text(value));
                self.pending_callbacks = true;
                Ok(())
            }
            LoopStep::View(request) => {
                extension.wants = Some(Wanted::View(Box::new(request)));
                self.pending_callbacks = true;
                Ok(())
            }
            LoopStep::Done(Ok(value)) => {
                let destination = self.end_native_loop()?;
                self.set(destination, value);
                Ok(())
            }
            LoopStep::Done(Err(error)) => {
                self.record_loop_failure(&error);
                self.end_native_loop()?;
                Err(error)
            }
        }
    }

    /// The innermost native loop has nothing left to do. The answer is the
    /// register of its caller that its result goes to.
    fn end_native_loop(&mut self) -> Result<Reg, NativeError> {
        let Some(native_loop) = self.call_stack.native_loops.pop() else {
            return Err(internal_error!("native loop"));
        };
        self.finish_native_loop_site();
        Ok(native_loop.destination)
    }

    /// Makes `method` of `object` what the innermost native loop calls. Rows
    /// of one class share what the first one found.
    fn loop_method(
        &mut self,
        object: Shared<Object>,
        method: &'static str,
    ) -> Result<(), NativeError> {
        if let Some(native_loop) = self.call_stack.native_loops.last_mut()
            && native_loop.callee.rebind(&object, method)
        {
            return Ok(());
        }
        let callee = self.protocol_method(object, method)?;
        if let Some(native_loop) = self.call_stack.native_loops.last_mut() {
            native_loop.origin = callee.argument_binding.origin(ArgumentOrigin::Callback);
            native_loop.callee = callee;
        }
        Ok(())
    }

    /// Enters a method that the innermost native loop asked for. PHP calls
    /// it before the destructor of what the built-in let go of since the
    /// last one would be late, so that one runs first.
    fn call_method_from_loop(&mut self, warned: bool) -> Result<(), NativeError> {
        let Some(native_loop) = self.call_stack.native_loops.last() else {
            return Err(internal_error!("native loop"));
        };
        let waits =
            self.refuse_next_call || !self.callback_runs_on_the_frame_stack(&native_loop.callee);
        let delayed = warned || self.destructors_due();
        if waits {
            let callee = Box::new(native_loop.callee.clone());
            if let Some(extension) = self.extension_loop() {
                extension.wants = Some(Wanted::Method(callee));
            }
            self.pending_callbacks = true;
            return Ok(());
        }
        let turn = LoopTurn::Call(LoopArguments::default());
        if delayed {
            self.delay_native_loop(turn);
            return Ok(());
        }
        self.take_loop_turn(turn)
    }

    /// The warnings a step queued for a PHP error handler come from the
    /// built-in: they get its frame, as a native call's do.
    #[cold]
    #[inline(never)]
    fn attach_loop_trace(&mut self, queued: usize) {
        if let Some(trace) = self.loop_trace() {
            self.attach_native_trace(queued, trace);
        }
    }

    /// An error the built-in itself raises gets its frame in the trace.
    #[cold]
    #[inline(never)]
    pub(super) fn record_loop_failure(&mut self, error: &NativeError) {
        if self.needs_native_failure_frame(error) {
            self.failed_native = self.loop_trace();
        }
    }

    /// The frame of the innermost native loop's built-in, built now from
    /// the arguments its callback site keeps.
    fn loop_trace(&mut self) -> Option<crate::error_traces::NativeTrace> {
        let Some(crate::error_traces::NativeCallbackSite {
            native: NativeCaller::Function { name, arguments },
            ..
        }) = self.native_callback_sites.last()
        else {
            return None;
        };
        let (name, arguments) = (*name, arguments.clone());
        Some(self.native_function_trace(name, &arguments))
    }
}
