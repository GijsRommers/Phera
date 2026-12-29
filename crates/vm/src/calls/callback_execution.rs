//! Native callbacks fill ordinary call windows and run to a heap-frame boundary.

use phera_extension_api::{NativeError, NativeResult, Unwind};
use phera_value::Value;
use phera_value::stack;

use crate::Vm;
use crate::calls::call_execution::CallEntry;
use crate::calls::call_state::Callee;
use crate::calls::call_view::CallView;
use crate::calls::callback_binding::ArgumentOrigin;
use crate::destructors::is_thrown;
use crate::exceptions::Thrown;

impl Vm {
    /// Whether the next PHP function would run too deep ([`Vm::recursion_error`]).
    #[inline]
    pub(crate) fn has_no_room(&mut self) -> bool {
        // The calls on the frame stack count too: a call that is one too
        // many there comes here, and would go on on the native stack.
        stack::exhausted() || self.call_stack.nests_too_deep(&self.code)
    }

    /// [`Vm::recursion_error`] for a function that goes on after it was suspended.
    /// PHP runs none of its instructions, so its own handlers do not see it.
    #[cold]
    pub(crate) fn recursion_error_on_resume(&mut self) -> NativeError {
        let error = self.recursion_error();
        let NativeError::Unwind(payload) = error else {
            return error;
        };
        match payload.0.downcast::<Thrown>() {
            Ok(mut thrown) => {
                thrown.skip_handlers = Some(self.call_stack.depth());
                thrown.into_error()
            }
            Err(payload) => NativeError::Unwind(Unwind(payload)),
        }
    }

    /// Consume native API values directly, without building a second argument vector.
    pub(crate) fn invoke_callable_origin(
        &mut self,
        callee: Callee,
        arguments: impl IntoIterator<Item = Value>,
        origin: ArgumentOrigin,
    ) -> impl Future<Output = NativeResult> {
        let origin = callee.argument_binding.origin(origin);
        let base = self.registers.len();
        let depth = self.call_stack.call_depth();
        let routed = self.prepare_call(callee).and_then(|()| {
            for (index, value) in arguments.into_iter().enumerate() {
                let value = if value.is_reference() {
                    CallView::top(&self.code, &self.call_stack)?
                        .parameters()
                        .callback_argument(index, value)
                } else {
                    value
                };
                self.store_sent_value(index, value)?;
            }
            Ok(())
        });
        self.finish_callback(routed, base, depth, origin)
    }

    /// Every callback boundary restores unfinished outer calls, even when entry fails.
    pub(crate) async fn finish_callback(
        &mut self,
        routed: Result<(), NativeError>,
        base: usize,
        depth: usize,
        origin: ArgumentOrigin,
    ) -> NativeResult {
        self.call_stack.enter_callback();
        let result = match routed {
            Ok(()) => self.run_callback_window(origin).await,
            Err(error) => Err(error),
        };
        self.call_stack.leave_callback();
        let result = result.map_err(|error| self.materialize_error(error));
        self.call_stack.truncate_calls(depth);
        self.registers.truncate(base);
        if !self.destructors_due() {
            return result;
        }
        Box::pin(self.finish_callback_releases(result)).await
    }

    /// The callback's variables went as it returned or threw: their
    /// destructors run now, before the native code that called it goes on, as
    /// in PHP (`register_shutdown_function`, `array_map`, `usort`, ...).
    async fn finish_callback_releases(&mut self, result: NativeResult) -> NativeResult {
        if result.as_ref().is_err_and(|error| !is_thrown(error)) {
            return result;
        }
        match (result, self.run_destructors().await) {
            (result, Ok(())) => result,
            (Ok(_), Err(error)) => Err(self.materialize_error(error)),
            // The exception of the callback becomes the previous one.
            (Err(thrown), Err(later)) => Err(self.chain_exceptions(thrown, later)),
        }
    }

    /// Restore argument strictness before interpreting the PHP body, even when entry fails.
    pub(crate) async fn run_callback_window(&mut self, origin: ArgumentOrigin) -> NativeResult {
        let refused = std::mem::take(&mut self.refuse_next_call);
        self.with_argument_origin(origin, |vm| {
            vm.warn_callback_references();
            Ok(())
        })?;
        if !self.error_handlers.pending.is_empty() {
            Box::pin(self.drain_error_handlers()).await?;
        }
        let stop = self.call_stack.depth();
        let mut entered = self.with_argument_origin(origin, |vm| vm.enter_prepared_call(None));
        if matches!(entered, Ok(CallEntry::PrepareArguments)) {
            self.prepare_call_arguments(origin).await?;
            entered = self.with_argument_origin(origin, |vm| vm.enter_prepared_call(None));
        }
        match entered {
            Ok(CallEntry::Php) => {
                let refused = refused || self.has_no_room();
                if (self.debugger.is_some() || self.tracking_prefix()) && !refused {
                    return self.interpret(stop).await;
                }
                // A PHP callback may return before it needs any async service.
                let mut work = 0;
                let batch = if refused {
                    Err(self.recursion_error())
                } else {
                    self.run_batch(stop, &mut work)
                };
                match batch {
                    Ok(crate::calls::execution_loop::BatchExit::Returned(value)) => Ok(value),
                    pending => self.continue_execution(stop, work, Some(pending)).await,
                }
            }
            Ok(CallEntry::Native) => {
                let previous = std::mem::replace(&mut self.argument_origin, origin);
                // A synchronous native function finishes without a future.
                let result = self.finish_native_window().await;
                self.argument_origin = previous;
                if self.output_writer.buffers.pending.is_some() && result.is_ok() {
                    Box::pin(self.drain_output()).await?;
                }
                result
            }
            Ok(CallEntry::PrepareArguments) => {
                Err(internal_error!("unprepared callback arguments"))
            }
            Err(error) => {
                self.handle_exception(error, stop)?;
                Err(internal_error!("callback error escaped boundary"))
            }
        }
    }
}
