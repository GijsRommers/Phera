//! Native handlers keep the extension API while receiving window arguments.

use super::native_frames::NativeFrame;
use crate::Vm;
use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::call_view::{ArgumentSlots, CallView};
use crate::calls::callback_binding::{ArgumentBinding, ArgumentOrigin};
use crate::calls::native_function::{AsyncBody, NativeEntry};
use crate::calls::prepared_call::{PreparedCall, PreparedCallee};
use phera_bytecode::Reg;
use phera_extension_api::{
    FunctionEntry, LocalFuture, NativeError, NativeFn, NativeResult, PropertyViewRequest,
};
use phera_value::Value;

/// What [`Vm::open_native_window`] took off the call stack.
enum NativeWindow {
    /// `new` of a class whose constructor is native: the object.
    Constructed(Value),
    /// A native function, with its arguments.
    Function(FunctionEntry, Vec<Value>, ArgumentBinding),
    /// Any other native target, still on the call stack.
    Other,
}

/// What a native call replaces in the VM while it runs, put back when it
/// returns.
struct SavedNativeState {
    called_class: Option<std::rc::Rc<crate::classes::Class>>,
    view_depth: Option<usize>,
}

/// Whether a finished synchronous call's result still needs the
/// asynchronous part of the call: a class miss loads the class and calls
/// again, and a property view request (a caller waiting in `destination`)
/// may run PHP.
fn result_waits(result: &NativeResult, destination: Option<Reg>) -> bool {
    match result {
        Ok(_) => false,
        Err(error) => {
            crate::autoload::ClassMiss::is(error)
                || (destination.is_some()
                    && matches!(error, NativeError::Unwind(unwind) if unwind.0.is::<PropertyViewRequest>()))
        }
    }
}

/// How far a native window got before anything was awaited
/// ([`Vm::start_native_window`]).
enum NativeStart<'a> {
    /// The call finished: the value for its destination, if it has one.
    Finished(Result<Option<Value>, NativeError>),
    /// An asynchronous body is running in its own future; the call ends
    /// after it.
    Body(AsyncBody<'a>, NativeBodyEnd),
    /// Anything rarer goes on in a boxed future.
    Waiting(LocalFuture<'a, Result<Option<Value>, NativeError>>),
}

/// What the call of an asynchronous body does once the body returns.
struct NativeBodyEnd {
    entry: FunctionEntry,
    origin: ArgumentOrigin,
    binding: ArgumentBinding,
    destination: Option<Reg>,
    saved: SavedNativeState,
}

impl Vm {
    /// The extension API owns Vec arguments; only this boundary materializes one.
    pub(crate) async fn finish_native_window(&mut self) -> Result<Value, NativeError> {
        self.finish_native_window_at(None)
            .await?
            .ok_or_else(|| internal_error!("native result destination"))
    }

    /// An intrinsic with a PHP caller can retain its destination on a suspended hook.
    ///
    /// Every exit of the interpreter loop to a native call awaits this, and
    /// its future is part of the interpreter's, which is boxed again at
    /// every re-entry from native code. So it holds little: a native
    /// function whose synchronous body runs on its arguments as they bind
    /// finishes before anything is awaited, an asynchronous body is awaited
    /// in the future its handler boxed already, and every other call (one
    /// that has to wait, a native method, an intrinsic) continues in a
    /// boxed future of its own.
    pub(crate) async fn finish_native_window_at(
        &mut self,
        destination: Option<Reg>,
    ) -> Result<Option<Value>, NativeError> {
        let (AsyncBody { future, kept }, end) = match self.start_native_window(destination) {
            NativeStart::Finished(result) => return result,
            NativeStart::Waiting(future) => return future.await,
            NativeStart::Body(body, end) => (body, end),
        };
        let result = future.await;
        let result = self.end_async_body(end.entry.name, kept, result);
        if result_waits(&result, end.destination) {
            return Box::pin(self.finish_native_body(end, result)).await;
        }
        self.end_native_function(end.entry, end.saved, result)
            .map(Some)
    }

    /// The part of [`Vm::finish_native_window_at`] that awaits nothing.
    fn start_native_window(&mut self, destination: Option<Reg>) -> NativeStart<'_> {
        match self.open_native_window() {
            Err(error) => NativeStart::Finished(Err(error)),
            Ok(NativeWindow::Constructed(object)) => NativeStart::Finished(Ok(Some(object))),
            Ok(NativeWindow::Function(entry, arguments, binding)) => {
                self.start_native_function(entry, arguments, binding, destination)
            }
            Ok(NativeWindow::Other) => {
                NativeStart::Waiting(Box::pin(self.finish_other_native_window(destination)))
            }
        }
    }

    /// Takes the innermost prepared call off the call stack when it is a
    /// native function's, with its arguments out of its window. Any other
    /// call stays where it is, for [`Vm::finish_other_native_window`].
    #[inline]
    fn open_native_window(&mut self) -> Result<NativeWindow, NativeError> {
        let call = *self.call_stack.top_call()?;
        if call.callee == PreparedCallee::Constructed {
            self.call_stack.pop_call()?;
            let object = self.registers.take(call.base() - 1);
            self.registers.truncate(call.start());
            return Ok(NativeWindow::Constructed(object));
        }
        let function = self.call_stack.top_callee().and_then(|callee| {
            let CallTarget::Native(id) = callee.target else {
                return None;
            };
            let entry = self.registry.function_at(id).copied()?;
            let extra_named = self
                .call_stack
                .top_named()
                .is_some_and(|named| !named.extra.is_empty())
                && self.registry.extra_named_handler(entry.name).is_some();
            (!extra_named).then_some((entry, callee.argument_binding))
        });
        let Some((entry, binding)) = function else {
            return Ok(NativeWindow::Other);
        };
        // The arguments come out while the call is still prepared, so that
        // its callee's description stays where it is: only a skipped
        // parameter needs it. Then the call goes, error or not.
        let slots = CallView::top(&self.code, &self.call_stack)?.slots();
        let arguments = self.take_native_arguments(call, slots, None);
        self.call_stack.pop_plain();
        Ok(NativeWindow::Function(entry, arguments?, binding))
    }

    /// The arguments of a native call out of its window, with the defaults
    /// of the parameters that named arguments skipped. Without `callee`,
    /// the call is the innermost prepared one, still on the call stack.
    #[inline]
    fn take_native_arguments(
        &mut self,
        call: PreparedCall,
        slots: ArgumentSlots,
        callee: Option<&Callee>,
    ) -> Result<Vec<Value>, NativeError> {
        let mut arguments = self.call_stack.native_arguments();
        arguments.reserve(call.sent as usize);
        let mut missing = None;
        for index in 0..call.sent as usize {
            let value = self.registers.take_defined(slots.slot(index));
            let value = value.unwrap_or_else(|| match self.fill_gap_of(callee, index) {
                Ok(value) => value,
                Err(error) => {
                    missing.get_or_insert(error);
                    Value::Null
                }
            });
            arguments.push(value);
        }
        self.registers.truncate(slots.base);
        if let Some(error) = missing {
            self.record_gap_error_of(callee, &error, &arguments);
            self.call_stack.recycle_native_arguments(arguments);
            return Err(error);
        }
        Ok(arguments)
    }

    /// The default of the skipped parameter `index` of `callee`, or of the
    /// innermost prepared call's callee.
    #[cold]
    fn fill_gap_of(&mut self, callee: Option<&Callee>, index: usize) -> NativeResult {
        match callee {
            Some(callee) => self.fill_native_gap(callee, index),
            None => {
                let callee = self.top_native_callee()?;
                self.fill_native_gap(&callee, index)
            }
        }
    }

    /// Records the error of a skipped parameter without a default, for
    /// `callee` or the innermost prepared call's callee.
    #[cold]
    fn record_gap_error_of(
        &mut self,
        callee: Option<&Callee>,
        error: &NativeError,
        arguments: &[Value],
    ) {
        match callee {
            Some(callee) => self.record_native_gap_error(callee, error, arguments),
            None => {
                if let Ok(callee) = self.top_native_callee() {
                    self.record_native_gap_error(&callee, error, arguments);
                }
            }
        }
    }

    /// A copy of the innermost prepared call's callee description, for the
    /// rare paths that need it while the VM is borrowed mutably.
    fn top_native_callee(&self) -> Result<Callee, NativeError> {
        self.call_stack
            .top_callee()
            .cloned()
            .ok_or_else(|| internal_error!("native target"))
    }

    /// A native function's call, with the caller waiting for its result in
    /// `destination` when there is one: finished here when its body is
    /// synchronous and its result needs nothing more.
    fn start_native_function(
        &mut self,
        entry: FunctionEntry,
        arguments: Vec<Value>,
        binding: ArgumentBinding,
        destination: Option<Reg>,
    ) -> NativeStart<'_> {
        let origin = binding.origin(self.argument_origin);
        let saved = SavedNativeState {
            called_class: self.native_called_class.take(),
            view_depth: std::mem::replace(
                &mut self.native_view_depth,
                destination.map(|_| self.call_stack.depth()),
            ),
        };
        match self.native_entry_sync(entry, arguments, origin, binding) {
            NativeEntry::Finished(result) if !result_waits(&result, destination) => {
                NativeStart::Finished(self.end_native_function(entry, saved, result).map(Some))
            }
            NativeEntry::Asynchronous(handler, arguments) => {
                let traced = self.traced_native(binding);
                let end = NativeBodyEnd {
                    entry,
                    origin,
                    binding,
                    destination,
                    saved,
                };
                NativeStart::Body(
                    self.start_async_body(entry, handler, arguments, binding, traced),
                    end,
                )
            }
            stopped => NativeStart::Waiting(Box::pin(self.finish_native_function(
                entry,
                stopped,
                (origin, binding),
                destination,
                saved,
            ))),
        }
    }

    /// The end of a call whose asynchronous body returned a result that
    /// needs more ([`result_waits`]).
    #[cold]
    async fn finish_native_body(
        &mut self,
        end: NativeBodyEnd,
        result: NativeResult,
    ) -> Result<Option<Value>, NativeError> {
        let NativeBodyEnd {
            entry,
            origin,
            binding,
            destination,
            saved,
        } = end;
        self.finish_native_function(
            entry,
            NativeEntry::Finished(result),
            (origin, binding),
            destination,
            saved,
        )
        .await
    }

    /// The rest of a native function's call that [`Vm::start_native_function`]
    /// could not finish.
    async fn finish_native_function(
        &mut self,
        entry: FunctionEntry,
        stopped: NativeEntry,
        (origin, binding): (ArgumentOrigin, ArgumentBinding),
        destination: Option<Reg>,
        saved: SavedNativeState,
    ) -> Result<Option<Value>, NativeError> {
        let mut result = match stopped {
            // Inline: this future is boxed already.
            NativeEntry::Waiting(arguments, stage) => {
                self.native_entry_waiting(entry, arguments, (origin, binding), stage)
                    .await
            }
            stopped => {
                self.native_entry_rest(entry, stopped, origin, binding)
                    .await
            }
        };
        // A class miss loads the class and calls the native again
        // (see `calls::native_retries`).
        if let Err(error) = &result
            && crate::autoload::ClassMiss::is(error)
            && let Err(error) = result
        {
            result = self
                .retry_missed_function(entry, (origin, binding), error)
                .await;
        }
        match self.end_native_function(entry, saved, result) {
            Ok(value) => Ok(Some(value)),
            Err(error) if let Some(destination) = destination => {
                Box::pin(self.complete_native_view_result(destination, Err(error))).await
            }
            Err(error) => Err(error),
        }
    }

    /// Puts back what the call of `entry` replaced while it ran.
    fn end_native_function(
        &mut self,
        entry: FunctionEntry,
        saved: SavedNativeState,
        result: NativeResult,
    ) -> NativeResult {
        self.native_view_depth = saved.view_depth;
        self.native_called_class = saved.called_class;
        if self.output_writer.buffers.pending.is_some() && result.is_ok() {
            self.output_writer.chunk_caller = Some(entry.name);
        }
        result
    }

    /// A call of a native method or an intrinsic, or a native function's
    /// with extra named arguments.
    #[cold]
    pub(super) async fn finish_other_native_window(
        &mut self,
        destination: Option<Reg>,
    ) -> Result<Option<Value>, NativeError> {
        let slots = CallView::top(&self.code, &self.call_stack)?.slots();
        let (call, details) = self.call_stack.pop_call()?;
        let details = details.unwrap_or_default();
        let callee = details
            .callee
            .as_ref()
            .ok_or_else(|| internal_error!("native target"))?;
        let origin = callee.argument_binding.origin(self.argument_origin);
        if !details.named.extra.is_empty()
            && let CallTarget::Native(id) = callee.target
            && let Some(entry) = self.registry.function_at(id).copied()
            && let Some(handler) = self.registry.extra_named_handler(entry.name)
        {
            let mut arguments = self.call_stack.native_arguments();
            let mut extra = details.named.extra.iter().map(|(slot, _)| *slot).peekable();
            for index in 0..call.sent as usize {
                if extra.peek() == Some(&index) {
                    extra.next();
                    continue;
                }
                if let Some(value) = self.registers.take_defined(slots.slot(index)) {
                    arguments.push(value);
                }
            }
            self.registers.truncate(slots.base);
            let entry = FunctionEntry {
                handler: NativeFn::Sync(handler),
                ..entry
            };
            return Box::pin(self.native_entry_origin(
                entry,
                arguments,
                origin,
                callee.argument_binding,
            ))
            .await
            .map(Some);
        }
        let arguments = self.take_native_arguments(call, slots, Some(callee))?;
        let named = &details.named.extra;
        if !named.is_empty()
            && let CallTarget::Intrinsic(
                crate::intrinsics::Intrinsic::ArrayMap | crate::intrinsics::Intrinsic::Compact,
            ) = &callee.target
        {
            return Err(NativeError::argument_count_error(format!(
                "{}() does not accept unknown named parameters",
                callee.name
            )));
        }
        match &callee.target {
            CallTarget::Intrinsic(crate::intrinsics::Intrinsic::Snapshot) => {
                Box::pin(self.snapshot_intrinsic(destination, arguments))
                    .await
                    .map(Some)
            }
            CallTarget::Intrinsic(crate::intrinsics::Intrinsic::Clone)
                if let Some(destination) = destination =>
            {
                Box::pin(self.suspend_clone_intrinsic(destination, arguments)).await?;
                Ok(None)
            }
            CallTarget::Intrinsic(crate::intrinsics::Intrinsic::Class(
                crate::class_function::ClassFunction::PropertyExists,
            )) if let (Some(destination), [Value::Object(object), name]) =
                (destination, arguments.as_slice())
                && let Some(name) = name.to_php_string()
                && object.lazy().is_some() =>
            {
                Box::pin(self.lazy_property_exists(destination, object.clone(), name)).await?;
                self.call_stack.recycle_native_arguments(arguments);
                Ok(None)
            }
            CallTarget::Intrinsic(crate::intrinsics::Intrinsic::Class(
                crate::class_function::ClassFunction::GetObjectVars,
            )) if let (Some(destination), [Value::Object(object)]) =
                (destination, arguments.as_slice())
                && object.lazy().is_some() =>
            {
                Box::pin(self.lazy_object_vars(destination, object.clone())).await?;
                self.call_stack.recycle_native_arguments(arguments);
                Ok(None)
            }
            CallTarget::Intrinsic(crate::intrinsics::Intrinsic::Class(
                crate::class_function::ClassFunction::GetObjectVars,
            )) if let (Some(destination), [Value::Object(object)]) =
                (destination, arguments.as_slice())
                && let Some(class) = self.hooked_property_class(object) =>
            {
                Box::pin(self.suspend_object_vars(object.clone(), class, destination)).await?;
                self.call_stack.recycle_native_arguments(arguments);
                Ok(None)
            }
            CallTarget::Intrinsic(intrinsic) => {
                let dynamic = callee.argument_binding.is_dynamic()
                    || origin == crate::calls::callback_binding::ArgumentOrigin::Callback;
                // Boxed: an intrinsic such as `eval` runs code, and its future
                // must not make the future of every ordinary native call larger.
                if !callee.argument_binding.has_native_frame()
                    || matches!(
                        intrinsic,
                        crate::intrinsics::Intrinsic::ArrayMap
                            | crate::intrinsics::Intrinsic::ParentProperty(_)
                    )
                {
                    return Box::pin(self.intrinsic_origin(*intrinsic, arguments, origin, dynamic))
                        .await
                        .map(Some);
                }
                if matches!(
                    intrinsic,
                    crate::intrinsics::Intrinsic::CallUserFunc
                        | crate::intrinsics::Intrinsic::CallUserFuncArray
                ) {
                    return Box::pin(self.forward_call(*intrinsic, arguments, named, origin))
                        .await
                        .map(Some);
                }
                if self.runs_at_once(*intrinsic, arguments.first(), arguments.get(1)) {
                    let name = &callee.name;
                    return self
                        .traced_synchronous_intrinsic(*intrinsic, name, arguments, origin, dynamic)
                        .map(Some);
                }
                let retained = self.retain_native_arguments(&arguments);
                let result =
                    Box::pin(self.intrinsic_origin(*intrinsic, arguments, origin, dynamic)).await;
                self.finish_native_future(result, NativeFrame::Function(&callee.name), retained)
                    .map(Some)
            }
            CallTarget::Method { method, context } => {
                let mut result = self
                    .native_method_window(method, context, arguments, named, origin)
                    .await;
                // A class miss loads the class and calls the native again
                // (see `calls::native_retries`).
                if let Err(error) = &result
                    && crate::autoload::ClassMiss::is(error)
                    && let Err(error) = result
                {
                    result = self
                        .retry_missed_method((method, context), (named, origin), error)
                        .await;
                }
                match result {
                    Ok(value) => Ok(Some(value)),
                    Err(error) => {
                        Box::pin(self.finish_native_method_continuation(error, method, destination))
                            .await
                    }
                }
            }
            _ => Err(internal_error!("native target")),
        }
    }

    /// A native reflection access can enter a lazy initializer or a property hook.
    #[cold]
    pub(crate) async fn finish_native_method_continuation(
        &mut self,
        error: NativeError,
        method: &crate::classes::Method,
        destination: Option<Reg>,
    ) -> Result<Option<Value>, NativeError> {
        match crate::lazy_continuation::ReflectInitialize::take(error) {
            Ok(request) => Box::pin(self.finish_reflected_lazy(request, method, destination)).await,
            Err(error) => self.finish_reflected_hook(error, method, destination).await,
        }
    }
}
