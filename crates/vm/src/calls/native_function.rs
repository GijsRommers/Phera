//! `sprintf('%s')` raises an error from a native body after binding its arguments.

use super::callback_binding::{ArgumentBinding, ArgumentOrigin};
use super::native_frames::NativeFrame;
use crate::Vm;
use crate::error_traces::{NativeCallbackSite, NativeCaller};
use phera_extension_api::{FunctionEntry, NativeError, NativeFn, NativeResult, SyncBody};
use phera_value::Value;

/// How far [`Vm::native_entry_sync`] took a native call.
pub(super) enum NativeEntry {
    /// The synchronous body ran.
    Finished(NativeResult),
    /// The arguments are bound; this asynchronous body runs them.
    Asynchronous(phera_extension_api::AsyncFn, Vec<Value>),
    /// The call has to wait before its body, from this stage on.
    Waiting(Vec<Value>, Stage),
}

/// An asynchronous body that has started ([`Vm::start_async_body`]).
pub(super) struct AsyncBody<'a> {
    /// The body's own future, as its handler made it.
    pub(super) future: phera_extension_api::LocalFuture<'a, NativeResult>,
    /// What the call keeps while the body runs, for
    /// [`Vm::end_async_body`].
    pub(super) kept: Option<KeptArguments>,
}

/// What [`Vm::keep_async_native_arguments`] kept of an asynchronous
/// body's call.
pub(super) struct KeptArguments {
    retained: super::native_frames::NativeArguments,
    /// The published warning frame's id, when a handler is installed.
    site: Option<u64>,
    /// Whether the call is in the traces of the PHP functions it calls.
    framed: bool,
}

/// Where a native call that has to wait goes on.
pub(super) enum Stage {
    /// A deprecation notice or an autoloader may run PHP first.
    Start,
    /// The arguments did not bind as they are; a string conversion may
    /// run `__toString` before they bind.
    Unbound(NativeError),
}

impl Vm {
    /// Validate native arguments using the calling syntax or internal callback rules.
    ///
    /// With a PHP error handler installed, a synchronous native call builds
    /// the frame of a warning only once it raises one (see
    /// `native_diagnostics`): the successful call copies no argument.
    ///
    /// The common call (a synchronous body whose arguments bind without
    /// running PHP) finishes in [`Vm::native_entry_sync`]; the rest, in
    /// [`Vm::native_entry_rest`]: a deprecation notice or an autoloader can
    /// run PHP before the body, a string conversion can run `__toString`,
    /// and an asynchronous body runs its own future. The interpreter's own
    /// native calls take these two steps apart
    /// (`Vm::finish_native_window_at`), so that a synchronous call builds no
    /// future at all.
    pub(crate) async fn native_entry_origin(
        &mut self,
        entry: FunctionEntry,
        arguments: Vec<Value>,
        origin: ArgumentOrigin,
        binding: ArgumentBinding,
    ) -> NativeResult {
        let stopped = self.native_entry_sync(entry, arguments, origin, binding);
        self.native_entry_rest(entry, stopped, origin, binding)
            .await
    }

    /// The part of a native call after [`Vm::native_entry_sync`] stopped
    /// short of a result: an asynchronous body, or a call that has to wait
    /// before its body.
    pub(super) async fn native_entry_rest(
        &mut self,
        entry: FunctionEntry,
        stopped: NativeEntry,
        origin: ArgumentOrigin,
        binding: ArgumentBinding,
    ) -> NativeResult {
        match stopped {
            NativeEntry::Finished(result) => result,
            NativeEntry::Asynchronous(handler, arguments) => {
                let traced = self.traced_native(binding);
                self.run_async_native_function(entry, handler, arguments, binding, traced)
                    .await
            }
            NativeEntry::Waiting(arguments, stage) => {
                Box::pin(self.native_entry_waiting(entry, arguments, (origin, binding), stage))
                    .await
            }
        }
    }

    /// Whether a warning raised by the call gets the call's frame: only
    /// with a PHP error handler installed and not already running.
    pub(super) fn traced_native(&self, binding: ArgumentBinding) -> bool {
        binding.has_native_frame() && self.error_handlers.error.is_some()
    }

    /// The part of a native call that runs no PHP: binding the arguments
    /// and, for a synchronous body, the body itself. Stops where the call
    /// would have to wait. Not inlined, so that the future of every native
    /// call holds none of this code.
    #[inline(never)]
    pub(super) fn native_entry_sync(
        &mut self,
        entry: FunctionEntry,
        mut arguments: Vec<Value>,
        origin: ArgumentOrigin,
        binding: ArgumentBinding,
    ) -> NativeEntry {
        let deprecated = matches!(
            entry.handler,
            NativeFn::DeprecatedSync(_) | NativeFn::DeprecatedAsync(_)
        );
        // Asked here, not inside the call: without a registered loader a
        // native call must not even build the future that would look.
        let autoloads = !self.autoload.callbacks.is_empty()
            && entry
                .params
                .iter()
                .any(|parameter| parameter.ty == phera_extension_api::ParamType::Callable);
        if deprecated || autoloads {
            return NativeEntry::Waiting(arguments, Stage::Start);
        }
        let traced = self.traced_native(binding);
        if let Err(error) = self.prepare_native(entry, &mut arguments, origin, binding) {
            return NativeEntry::Waiting(arguments, Stage::Unbound(error));
        }
        self.run_bound_native(entry, arguments, binding, traced)
    }

    /// Binds the arguments to the parameters, with the calling file's
    /// coercion rules.
    fn prepare_native(
        &mut self,
        entry: FunctionEntry,
        arguments: &mut [Value],
        origin: ArgumentOrigin,
        binding: ArgumentBinding,
    ) -> Result<(), NativeError> {
        let previous = std::mem::replace(&mut self.argument_origin, origin);
        let prepared = self.prepare_call_recording(entry.name, entry.params, arguments, binding);
        self.argument_origin = previous;
        prepared
    }

    /// Runs a synchronous body on bound arguments, or says which
    /// asynchronous body to run.
    fn run_bound_native(
        &mut self,
        entry: FunctionEntry,
        arguments: Vec<Value>,
        binding: ArgumentBinding,
        traced: bool,
    ) -> NativeEntry {
        if matches!(arguments.first(), Some(Value::Object(_)))
            && let Some(handler) = self.registry.object_handler(entry.name)
        {
            return NativeEntry::Asynchronous(handler, arguments);
        }
        match entry.handler {
            NativeFn::Sync(handler) | NativeFn::DeprecatedSync(handler) => NativeEntry::Finished(
                self.run_sync_native(entry, SyncBody::Full(handler), arguments, binding, traced),
            ),
            NativeFn::Lean(handler) => NativeEntry::Finished(self.run_sync_native(
                entry,
                SyncBody::Lean(handler),
                arguments,
                binding,
                traced,
            )),
            NativeFn::Async(handler) | NativeFn::DeprecatedAsync(handler) => {
                NativeEntry::Asynchronous(handler, arguments)
            }
        }
    }

    /// A synchronous body on bound arguments.
    fn run_sync_native(
        &mut self,
        entry: FunctionEntry,
        handler: SyncBody,
        arguments: Vec<Value>,
        binding: ArgumentBinding,
        traced: bool,
    ) -> NativeResult {
        let result = self.run_bound_sync(entry, handler, &arguments, binding, traced);
        self.call_stack.recycle_native_arguments(arguments);
        result
    }

    /// Native callback rows already have a bound argument in their input array.
    pub(super) fn run_bound_sync(
        &mut self,
        entry: FunctionEntry,
        handler: SyncBody,
        arguments: &[Value],
        binding: ArgumentBinding,
        traced: bool,
    ) -> NativeResult {
        let start = self.error_handlers.pending.len();
        let result = handler.call(self, arguments);
        // A synchronous body runs no PHP, so everything queued since
        // `start` is its own.
        if traced && self.error_handlers.pending.len() > start {
            let trace = self.native_parameter_trace(entry.name, entry.params, arguments);
            self.attach_native_trace(start, trace);
        }
        if let Err(error) = &result {
            self.native_body_failed(entry, error, arguments, binding);
        }
        result
    }

    /// What a failed synchronous body leaves: the arguments for a second
    /// call after a class miss (see `calls::native_retries`), and the
    /// frame of the exception.
    #[cold]
    #[inline(never)]
    fn native_body_failed(
        &mut self,
        entry: FunctionEntry,
        error: &NativeError,
        arguments: &[Value],
        binding: ArgumentBinding,
    ) {
        if crate::autoload::ClassMiss::is(error) {
            self.keep_missed_arguments(arguments);
        }
        if binding.has_native_frame() {
            self.record_native_failure(error, NativeFrame::Function(entry.name), arguments);
        }
    }

    /// The arguments failed to bind: the call ends with the error.
    #[cold]
    #[inline(never)]
    fn native_binding_failed(
        &mut self,
        entry: FunctionEntry,
        error: NativeError,
        arguments: Vec<Value>,
        binding: ArgumentBinding,
    ) -> NativeResult {
        if binding.has_native_frame() {
            self.record_native_failure(&error, NativeFrame::Function(entry.name), &arguments);
        }
        self.call_stack.recycle_native_arguments(arguments);
        Err(error)
    }

    /// The rest of a native call that has to wait, from where
    /// [`Vm::native_entry_sync`] stopped.
    #[cold]
    pub(super) async fn native_entry_waiting(
        &mut self,
        entry: FunctionEntry,
        mut arguments: Vec<Value>,
        (origin, binding): (ArgumentOrigin, ArgumentBinding),
        stage: Stage,
    ) -> NativeResult {
        let traced = self.traced_native(binding);
        let unbound = match stage {
            Stage::Start => {
                if matches!(
                    entry.handler,
                    NativeFn::DeprecatedSync(_) | NativeFn::DeprecatedAsync(_)
                ) && let Some(message) = phera_source::deprecations::kept_notice(
                    phera_source::deprecations::ItemKind::Function,
                    entry.name,
                ) {
                    let start = self.error_handlers.pending.len();
                    self.diagnostic("Deprecated", message.into());
                    if traced && self.error_handlers.pending.len() > start {
                        let trace =
                            self.native_parameter_trace(entry.name, entry.params, &arguments);
                        self.attach_native_trace(start, trace);
                    }
                    self.drain_error_handlers().await?;
                }
                if !self.autoload.callbacks.is_empty()
                    && let Err(error) = self
                        .autoload_native_callables(entry, &arguments, traced)
                        .await
                {
                    return self.native_binding_failed(entry, error, arguments, binding);
                }
                self.prepare_native(entry, &mut arguments, origin, binding)
                    .err()
            }
            Stage::Unbound(error) => Some(error),
        };
        if let Some(error) = unbound
            && let Err(error) = self
                .retry_native_strings(entry, &mut arguments, origin, binding, error)
                .await
        {
            return self.native_binding_failed(entry, error, arguments, binding);
        }
        match self.run_bound_native(entry, arguments, binding, traced) {
            NativeEntry::Finished(result) => result,
            NativeEntry::Asynchronous(handler, arguments) => {
                self.run_async_native_function(entry, handler, arguments, binding, traced)
                    .await
            }
            NativeEntry::Waiting(..) => Err(internal_error!("bound native call waits")),
        }
    }

    /// A callable named by a class, as in `usort($items, 'Sorter::compare')`,
    /// can run an autoloader before the native body. Its warnings are the
    /// native call's, so the call's frame is published while it runs.
    async fn autoload_native_callables(
        &mut self,
        entry: FunctionEntry,
        arguments: &[Value],
        traced: bool,
    ) -> Result<(), NativeError> {
        if !traced || !names_a_class(entry.params, arguments) {
            return self
                .autoload_native_parameters(entry.params, arguments)
                .await;
        }
        let trace = self.native_parameter_trace(entry.name, entry.params, arguments);
        let previous = self.error_handlers.native_site.replace(trace);
        let result = Box::pin(self.autoload_native_parameters(entry.params, arguments)).await;
        self.error_handlers.native_site = previous;
        result
    }

    /// The successful native call keeps the synchronous argument parser. Only
    /// a failed parse can request an interpreter call for a string conversion.
    #[cold]
    fn retry_native_strings<'a>(
        &'a mut self,
        entry: FunctionEntry,
        arguments: &'a mut [Value],
        origin: ArgumentOrigin,
        binding: ArgumentBinding,
        original_error: NativeError,
    ) -> phera_extension_api::LocalFuture<'a, Result<(), NativeError>> {
        Box::pin(async move {
            if !self.native_strings_needed(entry.params, arguments, origin) {
                return Err(original_error);
            }
            // A conversion can enter PHP and suspend before the native body runs.
            let traced = binding.has_native_frame();
            if traced {
                let trace = self.native_parameter_trace(entry.name, entry.params, arguments);
                self.native_callback_sites.push(NativeCallbackSite {
                    boundary: self.call_stack.depth(),
                    native: NativeCaller::Saved(trace),
                });
            }
            let converted = self
                .coerce_native_strings(entry.name, entry.params, arguments, origin)
                .await;
            if traced {
                self.native_callback_sites.pop();
            }
            converted?;
            self.with_argument_origin(origin, |vm| {
                vm.prepare_call_recording(entry.name, entry.params, arguments, binding)
            })
        })
    }

    /// An asynchronous body can run PHP, which takes queued warnings to the
    /// handler before the body returns. With a handler installed (`traced`),
    /// the call publishes the copies of its arguments it keeps for an
    /// exception's frame, and a warning's frame is built from them only when
    /// one is queued (see `error_traces::LazyNativeSite`).
    async fn run_async_native_function(
        &mut self,
        entry: FunctionEntry,
        handler: phera_extension_api::AsyncFn,
        arguments: Vec<Value>,
        binding: ArgumentBinding,
        traced: bool,
    ) -> NativeResult {
        let AsyncBody { future, kept } =
            self.start_async_body(entry, handler, arguments, binding, traced);
        let result = future.await;
        self.end_async_body(entry.name, kept, result)
    }

    /// Starts an asynchronous body: its own future, which the caller
    /// awaits, and what the call keeps while it runs. Nothing else is
    /// boxed for it.
    pub(super) fn start_async_body(
        &mut self,
        entry: FunctionEntry,
        handler: phera_extension_api::AsyncFn,
        arguments: Vec<Value>,
        binding: ArgumentBinding,
        traced: bool,
    ) -> AsyncBody<'_> {
        if !binding.has_native_frame() {
            return AsyncBody {
                future: handler(self, arguments),
                kept: None,
            };
        }
        if self.registry.has_callback_frame(entry.name) {
            return AsyncBody {
                future: self.native_callback_frame(entry, handler, arguments, traced),
                kept: None,
            };
        }
        let kept = self.keep_async_native_arguments(entry, &arguments, traced);
        AsyncBody {
            future: handler(self, arguments),
            kept: Some(kept),
        }
    }

    /// The end of an asynchronous body's call, after its future.
    pub(super) fn end_async_body(
        &mut self,
        name: &'static str,
        kept: Option<KeptArguments>,
        result: NativeResult,
    ) -> NativeResult {
        match kept {
            Some(kept) => self.end_async_native_function(name, kept, result),
            None => result,
        }
    }

    /// The copies of an asynchronous body's arguments that its call keeps
    /// while the body runs, published as a warning's frame when `traced`.
    /// Built outside the future, which holds only the result.
    fn keep_async_native_arguments(
        &mut self,
        entry: FunctionEntry,
        arguments: &[Value],
        traced: bool,
    ) -> KeptArguments {
        let mut retained = self.retain_native_arguments(arguments);
        let site = traced.then(|| self.publish_lazy_site(entry, retained.take()));
        // `array_walk($values, $callback)`, or `implode(', ', $stringables)`:
        // the trace of the PHP code this calls names it.
        let framed = arguments
            .iter()
            .any(|argument| matches!(&*argument.deref(), Value::Array(_) | Value::Object(_)))
            || entry
                .params
                .iter()
                .any(|param| param.ty == phera_extension_api::ParamType::Callable);
        if framed {
            let arguments = if traced {
                self.retain_native_arguments(arguments)
            } else {
                retained.take()
            };
            self.push_native_callback(NativeCaller::Waiting {
                name: entry.name,
                arguments,
            });
        }
        KeptArguments {
            retained,
            site,
            framed,
        }
    }

    /// The end of an asynchronous body's call: the kept arguments back, for
    /// a second call after a class miss and for an exception's frame.
    fn end_async_native_function(
        &mut self,
        name: &'static str,
        kept: KeptArguments,
        result: NativeResult,
    ) -> NativeResult {
        let KeptArguments {
            mut retained,
            site,
            framed,
        } = kept;
        if framed
            && let Some(NativeCallbackSite {
                native: NativeCaller::Waiting { arguments, .. },
                ..
            }) = self.native_callback_sites.pop()
        {
            retained = arguments;
        }
        if let Some(id) = site {
            retained = self.withdraw_lazy_site(id);
        }
        // Kept for a second call (see `calls::native_retries`).
        if let Err(error) = &result
            && crate::autoload::ClassMiss::is(error)
        {
            self.keep_missed_arguments(retained.as_slice());
        }
        self.finish_native_future(result, NativeFrame::Function(name), retained)
    }

    /// Publish the native frame while PHP callbacks are active, for Throwable::getTrace().
    fn native_callback_frame(
        &mut self,
        entry: FunctionEntry,
        handler: phera_extension_api::AsyncFn,
        arguments: Vec<Value>,
        traced: bool,
    ) -> phera_extension_api::LocalFuture<'_, NativeResult> {
        use crate::error_traces::NativeCaller;
        let name = entry.name;
        // The frame is built only for a trace or a warning that shows it,
        // unless it has to mask an argument: a frame holds the arrays of
        // by-reference arguments, and the body asks whether anything besides
        // the variable does (`PhpArray::entries_in_place`).
        let sensitive = entry.params.iter().any(|param| param.sensitive);
        let site = (traced && !sensitive).then(|| {
            let kept = self.retain_native_arguments(&arguments);
            self.publish_lazy_site(entry, kept)
        });
        let (native, outer) = if sensitive {
            let native = self.native_function_trace(name, &arguments);
            let outer = traced.then(|| self.error_handlers.native_site.replace(native.clone()));
            (NativeCaller::Saved(native), outer)
        } else {
            let mut kept = self.call_stack.native_arguments();
            kept.extend(arguments.iter().cloned());
            let native = NativeCaller::Function {
                name,
                arguments: kept,
            };
            (native, None)
        };
        Box::pin(async move {
            self.push_native_callback(native);
            let result =
                if let Some((input, callee, plan)) = self.filter_callback(entry, &arguments) {
                    let result =
                        Box::pin(self.native_callback_rows::<false>(&callee, plan, input)).await;
                    drop(arguments);
                    result
                } else {
                    handler(self, arguments).await
                };
            if let Some(outer) = outer {
                self.error_handlers.native_site = outer;
            }
            if let Some(id) = site {
                self.withdraw_lazy_site(id);
            }
            let site = self.native_callback_sites.pop();
            if let Some(crate::error_traces::NativeCallbackSite {
                native: NativeCaller::Function { arguments, .. },
                ..
            }) = site
            {
                if let Err(error) = &result {
                    if crate::autoload::ClassMiss::is(error) {
                        self.keep_missed_arguments(&arguments);
                    }
                    self.record_native_failure(error, NativeFrame::Function(name), &arguments);
                }
                self.call_stack.recycle_native_arguments(arguments);
                return result;
            }
            // Kept for a second call (see `calls::native_retries`).
            if let Err(error) = &result
                && crate::autoload::ClassMiss::is(error)
            {
                let trace = site.as_ref().and_then(|site| match &site.native {
                    NativeCaller::Saved(trace) => Some(trace),
                    _ => None,
                });
                self.keep_traced_arguments(name, trace);
            }
            if let Err(error) = &result
                && self.needs_native_failure_frame(error)
            {
                self.failed_native = site.and_then(|site| match site.native {
                    NativeCaller::Saved(trace) => Some(trace),
                    _ => None,
                });
            }
            result
        })
    }
}

/// Whether a callable argument names a class, which an autoloader may load:
/// `'Class::method'` or `['Class', 'method']`. A closure, an object or a
/// function name loads nothing.
fn names_a_class(parameters: &[phera_extension_api::Param], arguments: &[Value]) -> bool {
    parameters
        .iter()
        .zip(arguments)
        .any(|(parameter, argument)| {
            parameter.ty == phera_extension_api::ParamType::Callable
                && match &*argument.deref() {
                    Value::Array(parts) => parts
                        .values()
                        .next()
                        .is_some_and(|first| first.as_str_bytes().is_some()),
                    value => value
                        .as_str_bytes()
                        .is_some_and(|name| name.windows(2).any(|pair| pair == b"::")),
                }
        })
}
