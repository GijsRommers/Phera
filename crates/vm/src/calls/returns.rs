//! Return instructions preserve PHP aliases and stop at native callback boundaries.

use phera_bytecode::Reg;
use phera_extension_api::{NativeError, NativeResult};
use phera_value::Value;

use crate::calls::discarded_results::{frees_on_drop, result_discarded};
use crate::calls::frame_extras::IssetEntry;
use crate::calls::native_loop_steps::LoopTurn;
use crate::{Vm, destructors::is_thrown, dispatch::DispatchResult};

/// Cold return variants keep handler futures out of the ordinary instruction dispatcher.
pub(crate) enum DispatchedReturn {
    Value(Reg),
    Reference(Reg),
    Checked(Reg),
    Generator(Reg),
}

/// Retain code metadata while coercion mutably borrows the interpreter.
struct ReturnTypeSite {
    unit: std::sync::Arc<phera_bytecode::CompiledUnit>,
    function: crate::code_table::FunctionIndex,
    declaration: phera_bytecode::TypeId,
}

impl Vm {
    /// Check the declared result before releasing registers and recycling the callee.
    #[inline]
    pub(crate) fn return_value(
        &mut self,
        value: Value,
        stop: usize,
    ) -> Result<Option<Value>, NativeError> {
        let value = self.fit_return_value(value)?;
        self.finish_return_value(value, stop)
    }

    #[inline]
    fn fit_return_value(&mut self, value: Value) -> NativeResult {
        if let Some(frame) = self.call_stack.current()
            && let Some(mask) = self.code.facts(frame.function).return_mask
            && !crate::calls::fast_calls::return_fits(mask, &value)
        {
            return self.check_return_value(value);
        }
        Ok(value)
    }

    /// Whether PHP code may have to run before the function is left: for the
    /// check of its result, or as the destructor of a result nobody uses.
    pub(crate) fn return_needs_code(&self, value: &Value) -> bool {
        self.check_needs_code(value)
            || (self.object_ids.has_due()
                && frees_on_drop(value)
                && self
                    .call_stack
                    .current()
                    .is_some_and(|frame| self.drops_result(frame, 0)))
    }

    /// Whether the check of a result has to run PHP code first: the
    /// `__toString()` of an object, or the autoloader for a callable's class.
    fn check_needs_code(&self, value: &Value) -> bool {
        self.current().is_some_and(|frame| {
            let function = frame.function();
            function
                .return_type
                .and_then(|ty| frame.unit().types.get(ty.index()))
                .is_some_and(|ty| {
                    self.needs_string_coercion(value, ty, function.strict_types.into())
                        || self.needs_callable_class(value, ty)
                })
        })
    }

    /// Whether the conversion of a result may call the error handler, which
    /// sees the returning function in its trace.
    pub(crate) fn return_may_report(&self, value: &Value) -> bool {
        self.error_handlers.error.is_some()
            && matches!(
                value,
                Value::Double(_) | Value::String(_) | Value::InternedStr(_)
            )
            && !self.returns_as_is(value)
    }

    fn returns_as_is(&self, value: &Value) -> bool {
        self.call_stack.current().is_none_or(|frame| {
            self.code
                .facts(frame.function)
                .return_mask
                .is_none_or(|mask| crate::calls::fast_calls::return_fits(mask, value))
        })
    }

    /// The result as its type takes it, with everything done that runs PHP
    /// code: the error handler is called with the function still running.
    /// When it throws, PHP refuses the value as well.
    pub(crate) async fn checked_return(&mut self, value: Value) -> NativeResult {
        let value = self.prepare_return(value).await?;
        if !self.return_may_report(&value) {
            return self.fit_return_value(value);
        }
        let converted = self.check_return_value(value.clone())?;
        match self.settle_diagnostics().await {
            Ok(()) => Ok(converted),
            Err(thrown) => Err(self.refusal_after(thrown, &value)),
        }
    }

    /// The error for a result whose check ran code that threw: `thrown` is
    /// its previous one.
    fn refusal_after(&mut self, thrown: NativeError, value: &Value) -> NativeError {
        if !is_thrown(&thrown) {
            return thrown;
        }
        match self.refused_return(value) {
            Some(refused) => self.chain_exceptions(thrown, refused),
            None => thrown,
        }
    }

    /// Runs that code. An exception it throws becomes the previous one of the
    /// error for the value, which PHP refuses as it is.
    pub(crate) async fn prepare_return(&mut self, value: Value) -> NativeResult {
        if !self.check_needs_code(&value) {
            return Ok(value);
        }
        let result = if value.is_object() {
            self.coerce_stringable(value.clone()).await
        } else {
            let loaded = Box::pin(self.autoload_callable(&value)).await;
            loaded.map(|()| value.clone())
        };
        match result {
            Err(thrown) => Err(self.refusal_after(thrown, &value)),
            result => result,
        }
    }

    pub(crate) fn missing_return(&self) -> NativeError {
        let Some(frame) = self.current() else {
            return internal_error!("missing return frame");
        };
        let name = self.return_function_name(frame.frame.function);
        let declared = frame
            .function()
            .return_type
            .and_then(|id| frame.unit().types.get(id.index()));
        if declared.is_some_and(|ty| ty.mask.intersects(phera_bytecode::TypeMask::NEVER)) {
            let kind = if frame.scope().is_some() {
                "method"
            } else {
                "function"
            };
            NativeError::type_error(format!(
                "{name}(): never-returning {kind} must not implicitly return"
            ))
        } else {
            let scoped = declared.and_then(|ty| self.scoped_return_type(ty));
            let display = scoped
                .as_ref()
                .or(declared)
                .map_or_else(|| "string".into(), crate::types::php_type_display);
            NativeError::type_error(format!(
                "{name}(): Return value must be of type {}, none returned",
                crate::types::diagnostic_type(&display)
            ))
        }
    }

    /// Coercion precedes finally, allowing a surrounding catch to handle an invalid return.
    pub(crate) fn check_return_value(&mut self, value: Value) -> Result<Value, NativeError> {
        let Some(frame) = self.current() else {
            return Ok(value);
        };
        let Some(declaration) = frame.function().return_type else {
            return Ok(value);
        };
        if let Some(declared) = frame.unit().types.get(declaration.index()) {
            if let Some(float) = crate::types::widen_int_to_float(&value, declared.mask) {
                return Ok(float);
            }
            if crate::types::accepts_as_is(&value, declared) {
                return Ok(value);
            }
        }
        // Direct ancestry check accepts an object without cloning its declaration.
        // References still need the ordinary cell-write and borrow checks below.
        if matches!(value, Value::Object(_))
            && self.matches_declared_class_type(frame.frame.function, declaration, &value)
        {
            return Ok(value);
        }
        let site = ReturnTypeSite {
            unit: frame.unit().clone(),
            function: frame.frame.function,
            declaration,
        };
        self.coerce_return_value(value, site)
    }

    /// Slow coercion may warn, throw or update a returned PHP reference cell.
    fn coerce_return_value(
        &mut self,
        value: Value,
        site: ReturnTypeSite,
    ) -> Result<Value, NativeError> {
        let ReturnTypeSite {
            unit,
            function,
            declaration: index,
        } = site;
        let strict = self.code.function(function).strict_types;
        let declaration_type = &unit.types[index.index()];
        let scoped = self.scoped_return_type(declaration_type);
        let declaration_type = scoped.as_ref().unwrap_or(declaration_type);
        let reference = match &value {
            Value::Reference(reference) => Some(reference.clone()),
            _ => None,
        };
        let scope = declaration_type
            .mask
            .intersects(phera_bytecode::TypeMask::CALLABLE)
            .then(|| self.current().and_then(|frame| frame.method()))
            .flatten();
        let checked = crate::types::coerce_in_scope(
            value,
            declaration_type,
            strict.into(),
            self,
            scope.as_ref(),
        )
        .map_err(|error| self.return_error(function, error))?;
        if let Some(reference) = reference {
            *reference
                .try_borrow_mut()
                .map_err(|_| internal_error!("return reference"))? = checked;
            Ok(Value::Reference(reference))
        } else {
            Ok(checked)
        }
    }

    fn return_error(
        &self,
        function: crate::code_table::FunctionIndex,
        error: NativeError,
    ) -> NativeError {
        let NativeError::Throw { class, message, .. } = error else {
            return error;
        };
        let message = message
            .strip_suffix(" given")
            .map(|message| format!("{message} returned"))
            .unwrap_or(message);
        NativeError::throw(
            class,
            format!(
                "{}(): Return value {message}",
                self.return_function_name(function)
            ),
        )
    }

    /// The error for a result that its type does not take as it is.
    fn refused_return(&self, value: &Value) -> Option<NativeError> {
        let frame = self.current()?;
        let ty = frame
            .unit()
            .types
            .get(frame.function().return_type?.index())?;
        let scoped = self.scoped_return_type(ty);
        let error = crate::types::type_mismatch(&value.deref(), scoped.as_ref().unwrap_or(ty));
        Some(self.return_error(frame.frame.function, error))
    }

    /// PHP names the declaring class for self, its parent for parent,
    /// and the late-bound class for static, including in unions.
    fn scoped_return_type(&self, ty: &phera_bytecode::Type) -> Option<phera_bytecode::Type> {
        if !ty
            .display
            .split(['|', '&', '?', '(', ')'])
            .any(|name| matches!(name, "self" | "parent" | "static"))
        {
            return None;
        }
        Some(crate::closure_types::parameter_type(
            ty,
            &self.current()?.method()?,
        ))
    }

    fn return_function_name(
        &self,
        function: crate::code_table::FunctionIndex,
    ) -> std::borrow::Cow<'_, str> {
        crate::types::return_function_name(
            self.code.function_name(function),
            self.current()
                .and_then(|frame| frame.scope())
                .map(|scope| scope.name.as_str()),
        )
    }

    /// A validated result is held across finally without checking aliases a second time.
    #[inline]
    pub(crate) fn finish_return_value(
        &mut self,
        mut value: Value,
        stop: usize,
    ) -> Result<Option<Value>, NativeError> {
        let mut frame = self
            .call_stack
            .current()
            .copied()
            .ok_or_else(|| internal_error!("return without frame"))?;
        if frame.kind() == crate::calls::prepared_call::CallKind::Constructor {
            value = self
                .current()
                .and_then(|frame| frame.this().cloned())
                .map(Value::Object)
                .unwrap_or_default();
        }
        if self.code.facts(frame.function).local().is_none() {
            // Includes may move their frame while copying locals back to the caller.
            self.finish_include_scope()?;
            frame = self
                .call_stack
                .current()
                .copied()
                .ok_or_else(|| internal_error!("include return without frame"))?;
        }
        if self.object_ids.has_due() && self.drops_result(&frame, stop) {
            value = Value::Null;
        }
        let mut then_get = None;
        let mut then_offset = None;
        let property_hook = if frame.has_extras() {
            let take_hook = frame.destination().is_none() && self.call_stack.depth() > stop + 1;
            let extras = self.call_stack.current_extras_mut();
            let isset = std::mem::take(&mut extras.isset);
            let mut guards = extras.take_magic_guards();
            // An `__isset` the interpreter loop entered: a bool for
            // `isset()`, or the `__get` that follows a truthy result;
            // `empty()` keeps the `__isset` guard while that runs.
            match isset {
                IssetEntry::None => {}
                IssetEntry::Isset => value = crate::calls::fast_calls::isset_result(value),
                IssetEntry::Empty | IssetEntry::Coalesce if !phera_value::to_bool(&value) => {
                    value = Value::Null;
                }
                // `offsetExists`: `offsetGet` of the same object follows.
                IssetEntry::Empty | IssetEntry::Coalesce if extras.offset.is_some() => {
                    then_offset = extras.offset.take();
                }
                IssetEntry::Empty | IssetEntry::Coalesce => {
                    let kept = usize::from(isset == IssetEntry::Empty).min(guards);
                    guards -= kept;
                    then_get = self
                        .property_guards
                        .last()
                        .map(|guard| (guard.object.clone(), guard.name.clone(), kept));
                }
            }
            self.pop_property_guards(guards);
            let extras = self.call_stack.current_extras_mut();
            if let Some(joined) = extras.joined.take() {
                value = self.join_text(joined, frame.destination(), value)?;
            }
            let extras = self.call_stack.current_extras_mut();
            // A `__clone` the interpreter loop entered: `clone` evaluates
            // to the copy (`calls::fast_magic`).
            if extras.returns_this {
                extras.returns_this = false;
                if let [Some(this)] = self.registers.one(frame.base() - 1).as_slice() {
                    value = this.clone();
                }
            }
            if take_hook {
                extras.property_hook.take()
            } else {
                None
            }
        } else {
            None
        };
        let then_offset =
            then_offset.and_then(|offset| match self.registers.stored_at(frame.start()) {
                Some(Some(Value::Object(this))) => Some((this.clone(), offset)),
                _ => None,
            });
        let collected = if frame.has_extras() {
            self.call_stack.current_extras_mut().take_outliving()
        } else {
            None
        };
        self.call_stack.pop_for_return();
        self.call_stack.abandon_calls_from(frame.start());
        if frame.has_iterators() {
            // A return out of `foreach` lets go of what it iterates over first.
            self.release_temporaries(&frame);
        }
        self.registers.keep_past_locals(frame.start(), collected);
        self.registers
            .release_frame(&self.object_ids, frame.start(), frame.base());
        // The loop gives such an entry a register; should one return any
        // other way, its kept `__isset` guard goes with it.
        if let Some((_, _, kept)) = then_get
            && (frame.destination().is_none()
                || frame.returns_to_native_loop()
                || self.call_stack.depth() == stop)
        {
            self.pop_property_guards(kept);
            then_get = None;
        }
        if frame.returns_to_native_loop() {
            self.continue_native_loop(LoopTurn::Returned(value))?;
            // Without a frame above `stop` the built-in is done, and compiled
            // code made the call (`crate::aot2::calls`): the frame on top is
            // that code's, and not the interpreter's to run.
            let done = self.call_stack.depth() <= stop && !self.native_loop_waits();
            return Ok(done.then_some(Value::Null));
        }
        if self.call_stack.depth() == stop {
            return Ok(Some(value));
        }
        if let Some(destination) = frame.destination() {
            if let Some((object, name, kept)) = then_get {
                value = Value::Null;
                if let Some(object) = object.upgrade()
                    && self.enter_get_after_isset(object, name, destination, kept)?
                {
                    return Ok(None);
                }
                self.pop_property_guards(kept);
            }
            if let Some((object, offset)) = then_offset {
                value = Value::Null;
                if let Some(class) = self.classes.for_object(&object)
                    && let Some(function) = crate::classes::offsets::plain_offset_method(
                        &self.code,
                        &class,
                        crate::classes::operations::NativeDimension::Get,
                    )
                {
                    self.enter_offset_get(function, object, offset, destination)?;
                    return Ok(None);
                }
            }
            self.set(destination, value);
        } else if let Some(continuation) = property_hook {
            self.returned_hook = Some(crate::property_hook_continuation::ReturnedHook {
                continuation,
                value,
            });
            self.pending_callbacks = true;
        }
        Ok(None)
    }
    /// Whether the call `frame` returns to is a statement, whose result PHP
    /// frees before the function's variables (`calls::discarded_results`).
    #[cold]
    fn drops_result(&self, frame: &crate::calls::frame::Frame, stop: usize) -> bool {
        frame.destination().is_some()
            && !frame.returns_to_native_loop()
            && frame.kind() != crate::calls::prepared_call::CallKind::Constructor
            // The result of a magic method goes last.
            && !(frame.has_extras()
                && self
                    .call_stack
                    .extras(self.call_stack.depth() - 1)
                    .holds_magic_entry())
            && self.call_stack.depth() > stop + 1
            && self.call_stack.caller().is_some_and(|caller| {
                result_discarded(self.code.instructions(caller.function), caller.ip())
            })
    }
    /// Whether `source` is a temporary of the current function and its value
    /// the unused result of a call, or what a constructor returns, while a
    /// destructor can become due.
    fn drops_temporary(&self, source: Reg, stop: usize) -> bool {
        (self.object_ids.has_due() || self.destructors_due())
            && self.call_stack.current().is_some_and(|frame| {
                source.index() >= self.code.function(frame.function).locals.len()
                    && (self.drops_result(frame, stop)
                        || (frame.kind() == crate::calls::prepared_call::CallKind::Constructor
                            && frame.destination().is_some()
                            && !frame.returns_to_native_loop()
                            && self.call_stack.depth() > stop + 1))
            })
    }

    /// Whether nothing is in register `source` of the current function.
    fn is_register_empty(&self, source: Reg) -> bool {
        self.call_stack.current().is_some_and(|frame| {
            self.registers
                .value_at(frame.base() + source.index())
                .is_none()
        })
    }

    /// Leaves the current function, whose checked result is a temporary that
    /// nobody uses. PHP frees such a result with the function still
    /// running, so it is in the backtrace of a destructor. But its handlers
    /// are done: what the destructor throws goes to the caller, after the
    /// function's variables are released.
    async fn leave_unused(&mut self, stop: usize) -> Result<DispatchResult, NativeError> {
        if let Some(frame) = self.call_stack.current().copied() {
            if self.call_stack.current_iterates() {
                // What a `foreach` iterates over goes before the result.
                self.call_stack.current_iterators_mut().clear();
                self.call_stack.settle_iterators();
            }
            // Also the copy of the result that was kept for a `finally`.
            self.release_temporaries(&frame);
        }
        let mut thrown = None;
        if self.destructors_due()
            && let Err(error) = self.run_destructors().await
        {
            let error = self.materialize_error(error);
            if !is_thrown(&error) {
                return Err(error);
            }
            thrown = Some(error);
        }
        let left = self.finish_return_value(Value::Null, stop);
        let Some(thrown) = thrown else {
            return left.map(DispatchResult::from_return);
        };
        left?;
        Err(match self.run_destructors().await {
            Ok(()) => thrown,
            Err(later) => self.chain_exceptions(thrown, later),
        })
    }

    /// Only these cold returns allocate an erased future; ordinary PHP returns stay synchronous.
    pub(crate) fn dispatched_return(
        &mut self,
        kind: DispatchedReturn,
        stop: usize,
    ) -> phera_extension_api::LocalFuture<'_, Result<DispatchResult, NativeError>> {
        Box::pin(async move {
            let source = match kind {
                DispatchedReturn::Value(source)
                | DispatchedReturn::Reference(source)
                | DispatchedReturn::Checked(source)
                | DispatchedReturn::Generator(source) => source,
            };
            let unused = !matches!(kind, DispatchedReturn::Generator(_))
                && self.drops_temporary(source, stop);
            if unused && self.is_register_empty(source) {
                // The interpreter loop has checked and dropped it.
                return self.leave_unused(stop).await;
            }
            let value = if matches!(
                kind,
                DispatchedReturn::Value(_) | DispatchedReturn::Generator(_)
            ) {
                self.read_local(source)
            } else {
                self.current()
                    .and_then(|frame| frame.slots(&self.registers).get(source.index()))
                    .as_deref()
                    .and_then(Option::as_ref)
                    .cloned()
                    .unwrap_or_default()
            };
            let reference_return = matches!(kind, DispatchedReturn::Reference(_))
                || (matches!(kind, DispatchedReturn::Checked(_))
                    && self
                        .current()
                        .is_some_and(|frame| frame.function().returns_reference));
            if reference_return && !value.is_reference() {
                self.diagnostic(
                    "Notice",
                    "Only variable references should be returned by reference".into(),
                );
            }
            if !self.error_handlers.pending.is_empty() {
                // PHP reads a variable for return type verification inside the
                // try region. A plain or mixed return only reads it on exit.
                if matches!(kind, DispatchedReturn::Value(_))
                    && self.current().is_some_and(|frame| {
                        frame
                            .function()
                            .return_type
                            .and_then(|id| frame.unit().types.get(id.index()))
                            .is_some_and(|ty| ty.display != "mixed")
                    })
                {
                    self.drain_error_handlers().await?;
                } else {
                    self.drain_return_handlers().await?;
                }
            }
            if matches!(kind, DispatchedReturn::Generator(_)) {
                self.finish_generator(value, stop)
                    .map(DispatchResult::from_return)
            } else if unused {
                if !matches!(kind, DispatchedReturn::Checked(_)) {
                    drop(self.checked_return(value).await?);
                } else {
                    drop(value);
                }
                self.leave_unused(stop).await
            } else if matches!(kind, DispatchedReturn::Checked(_)) {
                self.finish_return_value(value, stop)
                    .map(DispatchResult::from_return)
            } else {
                let value = self.checked_return(value).await?;
                self.finish_return_value(value, stop)
                    .map(DispatchResult::from_return)
            }
        })
    }
}
