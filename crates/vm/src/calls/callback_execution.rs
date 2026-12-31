//! Native callbacks fill ordinary call windows and run to a heap-frame boundary.

use phera_extension_api::{
    FunctionEntry, NativeEnv, NativeError, NativeFn, NativeResult, ParamType, QuietFunction,
    Selector, SyncBody, Unwind, argument_is_ready,
};
use phera_value::stack;
use phera_value::{PhpArray, Value, cast_to_bool};

use crate::Vm;
use crate::calls::call_execution::CallEntry;
use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::call_view::CallView;
use crate::calls::callback_binding::ArgumentOrigin;
use crate::calls::native_loop_starts::LoopBuiltin;
use crate::calls::prepared_call::PreparedCallee;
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
            let mut arguments = arguments.into_iter().fuse().enumerate();
            // The PHP window already reserves the declared parameter slots.
            // Only surplus arguments need routing past captures and locals.
            let call = self.call_stack.top_call_mut()?;
            if let PreparedCallee::Php(function) = call.callee
                && let facts = self.code.facts(function)
                && facts.takes_values_only()
                && facts.typed_parameters() == 0
            {
                for (index, value) in arguments.by_ref().take(usize::from(facts.parameters)) {
                    let value = if value.is_reference() {
                        value.deref().clone()
                    } else {
                        value
                    };
                    self.registers.put_empty(call.base() + index, value);
                    call.mark_sent(index, true);
                }
            }
            for (index, value) in arguments {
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
        // Checking references and binding the window use the same origin.
        // Restore the caller's rules before any intervening PHP code runs.
        let previous = std::mem::replace(&mut self.argument_origin, origin);
        self.warn_callback_references();
        if !self.error_handlers.pending.is_empty() {
            self.argument_origin = previous;
            Box::pin(self.drain_error_handlers()).await?;
            self.argument_origin = origin;
        }
        let stop = self.call_stack.depth();
        let mut entered = self.enter_prepared_call(None);
        self.argument_origin = previous;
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
                if self.tracking_prefix() {
                    self.observe_native_callback();
                }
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

/// A single by-value argument, bound independently on each row. Only a
/// quiet handler can decline after binding, and it does so without effects.
pub(crate) struct UnaryNative {
    entry: FunctionEntry,
    body: UnaryBody,
}

enum UnaryBody {
    Lean(phera_extension_api::LeanFn),
    Quiet(QuietFunction),
}

impl Vm {
    /// The filter's binder has already checked the callback and cached a
    /// plain function name. Method resolution, key and pair modes stay in
    /// the extension. No PHP callable is resolved speculatively here.
    pub(super) fn filter_callback<'a>(
        &self,
        entry: FunctionEntry,
        arguments: &'a [Value],
    ) -> Option<(&'a PhpArray, Callee, UnaryNative)> {
        let [Value::Array(input), callback, mode @ ..] = arguments else {
            return None;
        };
        if !matches!(mode, [] | [Value::Int(0)])
            || LoopBuiltin::of(entry.name) != Some(LoopBuiltin::Filter)
        {
            return None;
        }
        let callee = self.code.names.resolved(callback.as_str_bytes()?)?;
        let plan = self.unary_native_callback(&callee)?;
        Some((input, callee, plan))
    }

    pub(crate) fn unary_native_callback(&self, callee: &Callee) -> Option<UnaryNative> {
        let CallTarget::Native(id) = callee.target else {
            return None;
        };
        let entry = *self.registry.function_at(id)?;
        let [first, rest @ ..] = entry.params else {
            return None;
        };
        if first.by_ref
            || first.variadic
            || matches!(first.ty, ParamType::Callable | ParamType::ReflectedObject)
            || rest
                .iter()
                .any(|p| !p.optional || p.by_ref || p.variadic || p.ty == ParamType::Callable)
            || self.registry.object_handler(entry.name).is_some()
            || self.debugger.is_some()
            || self.count_instructions
            || self.tracking_prefix()
        {
            return None;
        }
        let body = match entry.handler {
            NativeFn::Lean(handler) => UnaryBody::Lean(handler),
            NativeFn::Async(_) => {
                let Selector::Quiet(handler, _) = self.registry.sync_selector_at(id)? else {
                    return None;
                };
                UnaryBody::Quiet(handler)
            }
            _ => return None,
        };
        Some(UnaryNative { entry, body })
    }

    /// Bind one value without a window. None means nothing ran. A native
    /// error, like a successful result, commits the call.
    fn try_native_row(
        &mut self,
        callee: &Callee,
        plan: &UnaryNative,
        value: &Value,
    ) -> Option<NativeResult> {
        if self.refuse_next_call
            || !self.error_handlers.pending.is_empty()
            || self.output_writer.buffers.pending.is_some()
            || self.destructors_due()
            || !argument_is_ready(&plan.entry.params[0], value)
        {
            return None;
        }
        match plan.body {
            UnaryBody::Quiet(handler) => {
                // A quiet conversion may use the default float precision.
                if matches!(value, Value::Double(_))
                    && self.float_precision()
                        != phera_value::Diagnostics::float_precision(&phera_value::NoDiagnostics)
                {
                    return None;
                }
                let (mut env, _) = self.quiet_parts_with_strictness(false);
                handler(&mut env, &[Some(value.clone())]).map(Ok)
            }
            UnaryBody::Lean(handler) => {
                // As in start_native_function, a callback has neither a
                // called class nor a destination in the outer PHP frame.
                let class = self.native_called_class.take();
                let depth = self.native_view_depth.take();
                let binding = callee.argument_binding;
                let answer = self.with_argument_origin(ArgumentOrigin::Callback, |vm| {
                    vm.run_bound_sync(
                        plan.entry,
                        SyncBody::Lean(handler),
                        std::slice::from_ref(value),
                        binding,
                        vm.traced_native(binding),
                    )
                });
                self.native_view_depth = depth;
                self.native_called_class = class;
                Some(answer)
            }
        }
    }

    /// The outer built-in owns the trace site and input throughout. A row
    /// needing PHP enters the ordinary window at that row only. Earlier
    /// callbacks may already have changed state.
    pub(crate) async fn native_callback_rows<const MAP: bool>(
        &mut self,
        callee: &Callee,
        plan: UnaryNative,
        input: &PhpArray,
    ) -> NativeResult {
        let mut result = if MAP {
            PhpArray::with_capacity(input.len())
        } else {
            PhpArray::new()
        };
        for (key, value) in input.iter() {
            self.call_stack.enter_callback();
            let answer = if let Some(mut answer) = self.try_native_row(callee, &plan, value) {
                if self.output_writer.buffers.pending.is_some() && answer.is_ok() {
                    self.output_writer.chunk_caller = Some(plan.entry.name);
                    if let Err(error) = Box::pin(self.drain_output()).await {
                        answer = Err(error);
                    }
                }
                self.call_stack.leave_callback();
                let answer = answer.map_err(|error| self.materialize_error(error));
                if self.destructors_due() {
                    Box::pin(self.finish_callback_releases(answer)).await?
                } else {
                    answer?
                }
            } else {
                self.call_stack.leave_callback();
                self.invoke_resolved_callable(callee.clone(), [PhpArray::raw_element(value)])
                    .await?
            };
            if MAP {
                result.insert(key, answer);
            } else if cast_to_bool(&answer, self.diagnostics()) {
                result.insert(key, input.copy_element(value));
            }
        }
        Ok(Value::from(result))
    }
}
