//! Request-level error and exception handlers share the ordinary callable resolver.
//!
//! Diagnostics has a synchronous, infallible extension API. When a PHP handler
//! is installed, warnings are queued until the current instruction completes;
//! the interpreter then calls PHP before fetching another instruction. Recursive
//! warnings use built-in reporting while the handler is active.

use crate::{Vm, deferred_stores::DeferredStore, diagnostics::SourceLocation};
use phera_extension_api::{CompileDiagnosticKind, NativeError, NativeResult};
use phera_value::Flag;
use phera_value::{PhpString, Value};

/// Callable plus the error-level mask accepted by set_error_handler.
#[derive(Clone)]
pub(crate) struct ErrorHandler {
    pub(crate) callable: Value,
    pub(crate) levels: i64,
}

/// Retain the source before calling a handler changes the active frame.
pub(crate) struct DiagnosticEvent {
    pub(crate) level: i64,
    pub(crate) kind: String,
    pub(crate) message: PhpString,
    pub(crate) location: SourceLocation,
    pub(crate) native: Option<crate::error_traces::NativeTrace>,
    pub(crate) trace_location: Option<SourceLocation>,
    /// `#[Deprecated]` or `#[NoDiscard]` of the function that is called.
    pub(crate) announces: bool,
}

/// Resolve at registration so private scope and method callables survive unwinding.
#[derive(Clone)]
pub(crate) struct ExceptionHandler {
    pub(crate) callable: Value,
    pub(crate) callee: crate::calls::call_state::Callee,
}

/// All handler stacks and masks are request-local and retain PHP callable values.
pub(crate) struct ErrorHandlers {
    pub(crate) exception: Option<ExceptionHandler>,
    pub(crate) exception_history: Vec<Option<ExceptionHandler>>,
    pub(crate) error: Option<ErrorHandler>,
    pub(crate) error_history: Vec<Option<ErrorHandler>>,
    /// Native warning sites are retained only while PHP error handlers are installed.
    pub(crate) native_site: Option<crate::error_traces::NativeTrace>,
    /// Asynchronous native calls in progress that build a warning's frame
    /// only when one is queued, innermost last.
    pub(crate) lazy_sites: Vec<crate::error_traces::LazyNativeSite>,
    /// The id of the last of `lazy_sites` published.
    pub(crate) lazy_site_count: u64,
    pub(crate) warning_site: Option<crate::exception_traces::WarningSite>,
    pub(crate) pending: Vec<DiagnosticEvent>,
    /// The error that an exception for the event at that place in `pending`
    /// is the previous one of: PHP takes a conversion for a typed reference
    /// whose handler throws as refused.
    pub(crate) refusals: Vec<(usize, NativeError)>,
    /// The warning for which a handler threw last.
    pub(crate) threw_for: PhpString,
    /// What the current instruction stores once `pending` is handled.
    pub(crate) stores: Vec<DeferredStore>,
    pub(crate) reporting: i64,
    pub(crate) last_error: Option<crate::last_error::LastError>,
    pub(crate) fatal_trace: Option<Value>,
    pub(crate) fatal_error_backtraces: bool,
    pub(crate) trace_ignore_args: bool,
    /// PHP formats saved trace strings using the current request limit, not creation-time text.
    pub(crate) trace_string_limit: usize,
    pub(crate) constants: crate::class_constants::PendingConstants,
}

impl Default for ErrorHandlers {
    fn default() -> Self {
        Self {
            exception: None,
            exception_history: Vec::new(),
            error: None,
            error_history: Vec::new(),
            native_site: None,
            lazy_sites: Vec::new(),
            lazy_site_count: 0,
            warning_site: None,
            pending: Vec::new(),
            refusals: Vec::new(),
            threw_for: PhpString::default(),
            stores: Vec::new(),
            reporting: 30719,
            last_error: None,
            fatal_trace: None,
            fatal_error_backtraces: true,
            trace_ignore_args: false,
            trace_string_limit: 15,
            constants: Default::default(),
        }
    }
}

/// Handler intrinsics need asynchronous access to PHP callables.
#[derive(Clone, Copy)]
pub(crate) enum HandlerFunction {
    SetException,
    RestoreException,
    SetError,
    RestoreError,
    /// `get_exception_handler()`, new in PHP 8.5.
    GetException,
    /// `get_error_handler()`, new in PHP 8.5.
    GetError,
    TriggerError,
}

impl Vm {
    /// Installing or restoring handlers returns PHP's previous callable or success flag.
    pub(crate) async fn handler_intrinsic(
        &mut self,
        function: HandlerFunction,
        mut arguments: Vec<Value>,
        origin: crate::calls::callback_binding::ArgumentOrigin,
    ) -> NativeResult {
        self.prepare_handler_call(function, &mut arguments, origin)?;
        if !self.error_handlers.pending.is_empty() {
            self.drain_error_handlers().await?;
        }
        if matches!(function, HandlerFunction::TriggerError) {
            return self.trigger_error(&arguments).await;
        }
        if matches!(
            function,
            HandlerFunction::SetException | HandlerFunction::SetError
        ) && let Some(callback) = arguments.first()
        {
            self.autoload_callable(callback).await?;
            self.check_handler(function, &arguments)?;
            // What the check reports goes to the handler before this one.
            if !self.error_handlers.pending.is_empty() {
                self.drain_error_handlers().await?;
            }
        }
        self.change_handler(function, &arguments)
    }

    /// Whether the call binds its arguments and checks its callback without
    /// a warning, and names no class that may have to be loaded.
    pub(crate) fn handler_runs_at_once(
        &self,
        function: HandlerFunction,
        callback: Option<&Value>,
        levels: Option<&Value>,
    ) -> bool {
        if !self.error_handlers.pending.is_empty() {
            return false;
        }
        match function {
            HandlerFunction::SetException | HandlerFunction::SetError => {
                matches!(levels, None | Some(Value::Int(_)))
                    && match callback {
                        Some(Value::Null | Value::Object(_)) => true,
                        // The name of a function: `'Log::write'` names a
                        // class, which may have to be loaded.
                        Some(name @ (Value::String(_) | Value::InternedStr(_))) => name
                            .as_str_bytes()
                            .is_some_and(|name| !name.contains(&b':')),
                        // `[$object, 'parent::method']` is deprecated, which
                        // the handler before this one hears first.
                        Some(Value::Array(parts)) => {
                            let part = |index| parts.get(&phera_value::ArrayKey::Int(index));
                            matches!(part(0), Some(Value::Object(_)))
                                && part(1)
                                    .and_then(Value::as_str_bytes)
                                    .is_some_and(|name| !name.contains(&b':'))
                        }
                        _ => false,
                    }
            }
            HandlerFunction::TriggerError => false,
            _ => callback.is_none(),
        }
    }

    pub(crate) fn handler_at_once(
        &mut self,
        function: HandlerFunction,
        mut arguments: Vec<Value>,
        origin: crate::calls::callback_binding::ArgumentOrigin,
    ) -> NativeResult {
        self.prepare_handler_call(function, &mut arguments, origin)?;
        if matches!(
            function,
            HandlerFunction::SetException | HandlerFunction::SetError
        ) {
            self.check_handler(function, &arguments)?;
        }
        self.change_handler(function, &arguments)
    }

    fn prepare_handler_call(
        &mut self,
        function: HandlerFunction,
        arguments: &mut [Value],
        origin: crate::calls::callback_binding::ArgumentOrigin,
    ) -> Result<(), NativeError> {
        let signature = function.signature();
        let tracking = self.error_handlers.error.is_some();
        let previous = if tracking {
            self.error_handlers
                .native_site
                .replace(crate::error_traces::NativeTrace::new(
                    signature.name,
                    arguments,
                ))
        } else {
            None
        };
        let prepared = self.with_argument_origin(origin, |vm| {
            phera_extension_api::prepare_call(signature.name, signature.parameters, arguments, vm)
        });
        if tracking {
            self.error_handlers.native_site = previous;
        }
        if let Err(error) = prepared {
            self.failed_native = Some(crate::error_traces::NativeTrace::new(
                signature.name,
                arguments,
            ));
            return Err(error);
        }
        Ok(())
    }

    /// Installs, takes back or reads a handler, with its arguments bound.
    fn change_handler(&mut self, function: HandlerFunction, arguments: &[Value]) -> NativeResult {
        match function {
            HandlerFunction::SetException | HandlerFunction::SetError => {
                self.install_handler(function, arguments)
            }
            HandlerFunction::RestoreException => {
                self.error_handlers.exception =
                    self.error_handlers.exception_history.pop().flatten();
                Ok(Value::Bool(true))
            }
            HandlerFunction::RestoreError => {
                self.error_handlers.error = self.error_handlers.error_history.pop().flatten();
                Ok(Value::Bool(true))
            }
            // The callable as it was given to the set function, or null
            // when PHP's own handler is in place.
            HandlerFunction::GetException => Ok(self
                .error_handlers
                .exception
                .as_ref()
                .map(|handler| handler.callable.clone())
                .unwrap_or_default()),
            HandlerFunction::GetError => Ok(self
                .error_handlers
                .error
                .as_ref()
                .map(|handler| handler.callable.clone())
                .unwrap_or_default()),
            HandlerFunction::TriggerError => Err(internal_error!("handler function")),
        }
    }

    /// Runs the handler for what the current instruction reported, then makes
    /// its stores. A store can report something as well, when a declared type
    /// converts the value: its handler runs before that store is made, and the
    /// stores after it wait.
    ///
    /// ```php
    /// $int /= '5x';     // "non-numeric value", then "loses precision"
    /// ```
    pub(crate) async fn drain_error_handlers(&mut self) -> Result<(), NativeError> {
        loop {
            let stores = self.run_error_handlers().await?;
            let mut stores = stores.into_iter();
            for store in stores.by_ref() {
                self.finish_store(store)?;
                if !self.error_handlers.pending.is_empty() {
                    break;
                }
            }
            if self.error_handlers.pending.is_empty() {
                return Ok(());
            }
            self.error_handlers.stores.extend(stores);
        }
    }

    /// Runs the handler for each queued diagnostic, and gives the stores that
    /// wait for them. One that throws leaves those undone. Only a handler that
    /// returns false asks for PHP's own report.
    async fn run_error_handlers(&mut self) -> Result<Vec<DeferredStore>, NativeError> {
        let pending = std::mem::take(&mut self.error_handlers.pending);
        let stores = std::mem::take(&mut self.error_handlers.stores);
        let mut constants = std::mem::take(&mut self.error_handlers.constants);
        let mut refusals = std::mem::take(&mut self.error_handlers.refusals);
        self.refresh_pending_callbacks();
        for (index, event) in pending.into_iter().enumerate() {
            // There is no handler while it runs, except one that it sets.
            let handler = self.error_handlers.error.take_if(|handler| {
                event.level != CompileDiagnosticKind::Warning.error_level()
                    && handler.levels & event.level != 0
            });
            let handled = if let Some(handler) = handler {
                let warning_site =
                    event
                        .native
                        .as_ref()
                        .map(|native| crate::exception_traces::WarningSite {
                            boundary: self.call_stack.depth(),
                            native: native.clone(),
                            location: event
                                .trace_location
                                .clone()
                                .unwrap_or_else(|| event.location.clone()),
                        });
                let hidden = event.announces && self.hide_announced_frame();
                let previous_site =
                    std::mem::replace(&mut self.error_handlers.warning_site, warning_site);
                let arguments = [
                    Value::Int(event.level),
                    Value::from(event.message.clone()),
                    Value::from(event.location.file.clone()),
                    Value::Int(event.location.line as i64),
                ];
                // Found again for each error, which is when a name such as
                // `self::handler` is reported.
                let result = match self.resolve_callable(&handler.callable) {
                    Ok(callee) => self.invoke_resolved_callable(callee, arguments).await,
                    Err(error) => Err(error),
                };
                self.error_handlers.error.get_or_insert(handler);
                self.error_handlers.warning_site = previous_site;
                if hidden && let Some(frame) = self.call_stack.current_mut() {
                    frame.set_ip(0);
                }
                let result = result.inspect_err(|_| {
                    self.error_handlers.threw_for = event.message.clone();
                });
                let result = match result {
                    Err(error) => match refusals.iter().position(|(at, _)| *at == index) {
                        Some(at) => Err(self.with_previous(refusals.swap_remove(at).1, error)),
                        None => Err(error),
                    },
                    result => result,
                };
                !matches!(result?, Value::Boolean(Flag::False))
            } else {
                false
            };
            if !handled {
                let level = event.level;
                self.report_event(event);
                if level == 256 {
                    self.fiber_bailout = true;
                    self.status = 255;
                    return Err(NativeError::Unwind(phera_extension_api::Unwind(Box::new(
                        crate::request_end::FatalStop,
                    ))));
                }
            }
            constants.publish(self, index);
        }
        Ok(stores)
    }

    /// Makes the frame that waits for the report of its own `#[Deprecated]`
    /// one that is only announced ([`FrameView::is_announced`]), as if its
    /// first instruction had reported it. What its arguments reported has
    /// the frame in its trace.
    ///
    /// [`FrameView::is_announced`]: crate::calls::frame_view::FrameView::is_announced
    fn hide_announced_frame(&mut self) -> bool {
        let waits = self
            .current()
            .is_some_and(|frame| frame.ip() == 0 && frame.extras.announced);
        if waits && let Some(frame) = self.call_stack.current_mut() {
            frame.set_ip(1);
        }
        waits
    }

    pub(crate) fn enqueue_diagnostic(&mut self, event: DiagnosticEvent) {
        if event.level != 256 {
            self.error_handlers.fatal_trace = None;
        }
        self.error_handlers.pending.push(event);
        self.pending_callbacks = true;
    }

    /// Queuing is required even under @ or error_reporting(0): PHP still calls handlers.
    pub(crate) fn queue_diagnostic(&mut self, kind: &str, message: &PhpString) -> bool {
        let level = match kind {
            "Warning" => 2,
            "Notice" => 8,
            "Deprecated" => 8192,
            _ => 0,
        };
        if self.handles_diagnostic(level) {
            let native = self.queued_native_site();
            self.enqueue_diagnostic(DiagnosticEvent {
                level,
                kind: kind.into(),
                message: message.clone(),
                location: self.location(),
                native,
                trace_location: None,
                announces: false,
            });
            true
        } else {
            false
        }
    }

    pub(crate) fn handles_diagnostic(&self, level: i64) -> bool {
        self.error_handlers
            .error
            .as_ref()
            .is_some_and(|handler| handler.levels & level != 0)
    }

    /// Respect the reporting mask separately from whether a user callback was invoked.
    pub(crate) fn report_event(&mut self, event: DiagnosticEvent) {
        self.report_current_diagnostic(event.level, &event.kind, event.message, event.location);
    }
}

impl Vm {
    /// Let the active exception handler consume a throwable at a request boundary.
    pub(crate) async fn report_uncaught(&mut self, error: NativeError) -> bool {
        if let NativeError::Unwind(payload) = &error
            && let Some(thrown) = payload.0.downcast_ref::<crate::exceptions::Thrown>()
            && let Some(handler) = self.error_handlers.exception.as_ref()
        {
            let object = Value::Object(thrown.object.clone());
            return match self
                .invoke_resolved_callable(handler.callee.clone(), [object])
                .await
            {
                Ok(_) => true,
                Err(error) => {
                    self.unwind(error);
                    false
                }
            };
        }
        self.unwind(error);
        false
    }
}

impl Vm {
    /// Zend leaves a returning frame's catch region before invoking its warning callback.
    pub(crate) async fn drain_return_handlers(&mut self) -> Result<(), NativeError> {
        let depth = self.call_stack.depth();
        self.drain_error_handlers()
            .await
            .map_err(|error| match error {
                NativeError::Unwind(mut payload) => {
                    if let Some(thrown) = payload.0.downcast_mut::<crate::exceptions::Thrown>() {
                        thrown.skip_handlers = Some(depth);
                    }
                    NativeError::Unwind(payload)
                }
                error => error,
            })
    }
}

impl crate::snapshot::ForkCopy for ErrorHandler {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        ErrorHandler {
            callable: fork.value(&self.callable),
            levels: self.levels,
        }
    }
}

impl crate::snapshot::ForkCopy for ExceptionHandler {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        ExceptionHandler {
            callable: fork.value(&self.callable),
            callee: self.callee.fork_copy(fork),
        }
    }
}

/// A fork keeps the handlers and settings; what belongs to one diagnostic
/// in progress, and the last error (`error_get_last()`), start empty, as in
/// a new request.
impl crate::snapshot::ForkCopy for ErrorHandlers {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        ErrorHandlers {
            exception: self.exception.fork_copy(fork),
            exception_history: self.exception_history.fork_copy(fork),
            error: self.error.fork_copy(fork),
            error_history: self.error_history.fork_copy(fork),
            reporting: self.reporting,
            fatal_error_backtraces: self.fatal_error_backtraces,
            trace_ignore_args: self.trace_ignore_args,
            trace_string_limit: self.trace_string_limit,
            ..ErrorHandlers::default()
        }
    }
}
