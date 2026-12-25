//! Throwable objects are the VM's exception transport across native boundaries.
//!
//! `throw $failure` retains the same object in NativeError::Unwind. Engine and
//! native failures are materialized before frames are released, so catch and
//! uncaught reporting observe identical file, line, code and stack information.

use std::rc::Rc;

use phera_bytecode::Reg;
use phera_extension_api::{NativeError, Unwind};
use phera_value::{ArrayKey, Object, Value};

use crate::Vm;

/// Creation traces omit a failed native call; engine traces include that call itself.
#[derive(Clone, Copy)]
pub(crate) enum TraceOrigin {
    Construction,
    Engine,
}

/// Opaque native transport preserves PHP object identity during unwinding.
#[derive(Debug)]
pub(crate) struct Thrown {
    pub(crate) object: Rc<Object>,
    /// PHP return-opcode warnings escape the returning frame's own catches.
    pub(crate) skip_handlers: Option<usize>,
}

impl Thrown {
    /// A throw that every enclosing `catch` may handle.
    pub(crate) fn from_object(object: Rc<Object>) -> Self {
        Thrown {
            object,
            skip_handlers: None,
        }
    }

    /// Native callbacks forward this payload without constructing another exception.
    pub(crate) fn into_error(self) -> NativeError {
        NativeError::Unwind(Unwind(Box::new(self)))
    }

    /// A deferred cleanup can run after the original PHP caller has unwound.
    pub(crate) fn location(&self) -> crate::diagnostics::SourceLocation {
        crate::diagnostics::SourceLocation {
            file: property_text(&self.object, "file"),
            line: error_line(&self.object),
        }
    }
}

impl Vm {
    pub(crate) fn exception_with_previous(
        &mut self,
        error: NativeError,
        previous: NativeError,
    ) -> NativeError {
        let error = self.materialize_error(error);
        let previous = self.materialize_error(previous);
        if let NativeError::Unwind(previous) = &previous
            && let Some(previous) = previous.0.downcast_ref::<Thrown>()
            && let NativeError::Unwind(error) = &error
            && let Some(error) = error.0.downcast_ref::<Thrown>()
        {
            error.object.set(
                Object::private_key(throwable_root(&error.object), "previous"),
                Value::Object(previous.object.clone()),
            );
        }
        error
    }

    /// PHP accepts only objects implementing Throwable, including derived native classes.
    pub(crate) fn throw_operand(&mut self, source: Reg) -> Result<NativeError, NativeError> {
        let Value::Object(object) = self.read_local(source) else {
            return Err(NativeError::error("Can only throw objects"));
        };
        if !self
            .classes
            .for_object(&object)
            .is_some_and(|class| class.is_throwable)
        {
            return Err(NativeError::error(
                "Cannot throw objects that do not implement Throwable",
            ));
        }
        Ok(Thrown {
            object,
            skip_handlers: None,
        }
        .into_error())
    }

    /// Drop native diagnostic preparation state before an async method can suspend.
    pub(crate) fn prepare_native_method_arguments(
        &mut self,
        method: &crate::classes::Method,
        parameters: &[phera_extension_api::Param],
        arguments: &mut [Value],
    ) -> Result<(), NativeError> {
        let call_name = method.signature(&self.code).name.as_ref();
        // The parser gives a warning its frame (see `native_diagnostics`).
        let prepared = self.prepare_throwable_constructor(call_name, parameters, arguments);
        if let Err(error) = &prepared {
            self.record_native_failure(
                error,
                crate::calls::native_frames::NativeFrame::Method(method),
                arguments,
            );
        }
        prepared
    }

    /// Convert earlier constructor parameters before checking the narrower previous contract.
    pub(crate) fn prepare_throwable_constructor(
        &mut self,
        name: &str,
        parameters: &[phera_extension_api::Param],
        arguments: &mut [Value],
    ) -> Result<(), NativeError> {
        let previous = match name {
            "Exception::__construct" | "Error::__construct" => Some(2),
            "ErrorException::__construct" => Some(5),
            _ => None,
        };
        if let Some(index) =
            previous.filter(|index| arguments.len() > *index && arguments.len() <= parameters.len())
        {
            self.prepare_call_with_trace(name, &parameters[..index], &mut arguments[..index])?;
            self.check_throwable_constructor(name, arguments)?;
        }
        self.prepare_call_with_trace(name, parameters, arguments)
    }

    /// Native Throwable constructors require a Throwable previous value, rather than any object.
    pub(crate) fn check_throwable_constructor(
        &self,
        name: &str,
        arguments: &[Value],
    ) -> Result<(), NativeError> {
        let index = match name {
            "Exception::__construct" | "Error::__construct" => 2,
            "ErrorException::__construct" => 5,
            _ => return Ok(()),
        };
        let Some(previous) = arguments.get(index).filter(|value| !value.is_null()) else {
            return Ok(());
        };
        if matches!(previous, Value::Object(object) if self.classes.for_object(object).is_some_and(|class| class.is_throwable))
        {
            return Ok(());
        }
        let actual = match previous {
            Value::Object(object) => object.class.name().to_owned(),
            value => value.type_name(),
        };
        Err(NativeError::type_error(format!(
            "{name}(): Argument #{} ($previous) must be of type ?Throwable, {actual} given",
            index + 1
        )))
    }

    /// Creation, rather than throwing, fixes the source location and stack snapshot.
    /// Fails when the traces of a recursion take more than `memory_limit`.
    #[cold]
    #[inline(never)]
    pub(crate) fn initialize_throwable(
        &mut self,
        object: &Rc<Object>,
        origin: TraceOrigin,
    ) -> Result<(), NativeError> {
        thread_local! {
            static FILE: ArrayKey = Object::protected_key("file");
            static LINE: ArrayKey = Object::protected_key("line");
            static ERROR_TRACE: ArrayKey = Object::private_key("Error", "trace");
            static EXCEPTION_TRACE: ArrayKey = Object::private_key("Exception", "trace");
        }

        let (file, line) = self.exception_location();
        let redact = self.redact_exception_arguments(object, origin);
        let deferred = crate::exception_traces::DeferredTrace::capture(self, origin, redact);
        let installed = object.update(|properties| {
            let mut place = |key: &ArrayKey, slot, name, value| {
                match properties.slot_for(key, Some(slot)) {
                    Some(slot) => properties.set_slot(slot, value).flatten(),
                    // `public string $file` of a subclass takes its place.
                    None if properties.contains_key(&ArrayKey::str(name)) => {
                        properties.insert(ArrayKey::str(name), value)
                    }
                    None => properties.insert(key.clone(), value),
                }
            };
            FILE.with(|key| place(key, 3, "file", file));
            LINE.with(|key| place(key, 4, "line", Value::Int(line as i64)));
            let trace = EXCEPTION_TRACE
                .with(|key| properties.slot_for(key, Some(5)))
                .or_else(|| ERROR_TRACE.with(|key| properties.slot_for(key, Some(5))));
            if let (Some(slot), Some(deferred)) = (trace, deferred) {
                properties.defer_slot(slot, Box::new(deferred))
            } else {
                false
            }
        });
        if installed != Some(true) {
            let trace = self.throwable_trace(origin, redact);
            let held = crate::exception_traces::DeferredTrace::hold_array(self, &trace);
            let key = Object::private_key(throwable_root(object), "trace");
            object.set(key.clone(), trace);
            if let Some(held) = held {
                object.update(|properties| {
                    let slot = properties.slot_for(&key, Some(5))?;
                    Some(properties.defer_slot(slot, Box::new(held)))
                });
            }
        }
        if self.call_stack.memory.traces_exceed_limit() {
            return Err(self.memory_error());
        }
        Ok(())
    }

    fn redact_exception_arguments(&self, object: &Object, origin: TraceOrigin) -> bool {
        // One flag on the class, inherited by subclasses: every exception passes here.
        let class_redacts = object
            .class
            .as_any()
            .downcast_ref::<crate::classes::Class>()
            .and_then(|class| class.hooks.as_ref())
            .is_some_and(|hooks| hooks.redact_trace_arguments);
        class_redacts
            || matches!(origin, TraceOrigin::Engine)
                && matches!(object.class.name(), "TypeError" | "ArgumentCountError")
                && self.failed_native.as_ref().is_some_and(|native| {
                    self.registry.argument_error_trace_is_redacted(&native.name)
                })
    }

    /// Turn engine/native failures into the same transport as an explicit PHP throw.
    #[cold]
    pub(crate) fn materialize_error(&mut self, error: NativeError) -> NativeError {
        let (class, message, code, properties) = match error.into_exception_parts() {
            Ok(parts) => parts,
            Err(NativeError::Unwind(payload))
                if payload.0.is::<crate::error_traces::DeclarationFailure>() =>
            {
                let Ok(failure) = payload
                    .0
                    .downcast::<crate::error_traces::DeclarationFailure>()
                else {
                    return internal_error!("declaration diagnostic payload");
                };
                return self.fatal_error(
                    64,
                    failure.message,
                    crate::diagnostics::SourceLocation {
                        file: failure.file,
                        line: failure.line,
                    },
                );
            }
            Err(error) => {
                if matches!(&error, NativeError::Unwind(payload) if payload.0.is::<Thrown>()) {
                    self.failed_native = None;
                }
                return error;
            }
        };
        let Some(linked) = self.classes.get(class) else {
            return match code {
                Value::Int(code) if properties.is_empty() => {
                    NativeError::throw_with_code(class, message, code)
                }
                _ => NativeError::error(format!(
                    "Phera internal error: native exception class {class} is not registered"
                )),
            };
        };
        let mut declared_properties = Vec::with_capacity(properties.len());
        for (name, value) in properties.iter() {
            let property = linked
                .defaults
                .iter()
                .rev()
                .find(|property| name == phera_value::ArrayKey::str(property.name.as_str()));
            let Some(property) = property else {
                let name = match name {
                    phera_value::ArrayKey::Interned(name) => name.to_string_lossy(),
                    phera_value::ArrayKey::String(name) => name.to_string_lossy(),
                    phera_value::ArrayKey::Int(name) => name.to_string(),
                };
                return self.materialize_error(NativeError::error(format!(
                    "Phera internal error: native exception property \
                     {class}::${name} is not declared"
                )));
            };
            declared_properties.push((property.key.clone(), value.clone()));
        }
        let object = self.classes.allocate(linked.clone());
        for property in &linked.defaults {
            if property.initialized {
                object.set(property.key.clone(), property.value.clone());
            }
        }
        if let Err(error) = self.initialize_throwable(&object, TraceOrigin::Engine) {
            return error;
        }
        object.set(Object::protected_key("message"), Value::from(message));
        let public_code = phera_value::ArrayKey::str("code");
        let code_key = if object.has(&public_code) {
            public_code
        } else {
            Object::protected_key("code")
        };
        object.set(code_key, code);
        for (key, value) in declared_properties {
            object.set(key, value);
        }
        Thrown {
            object,
            skip_handlers: None,
        }
        .into_error()
    }

    /// Render native accessors from VM snapshots, including named arguments and escaped bytes.
    pub(crate) fn throwable_method_result(&self, name: &str, object: &Rc<Object>) -> Option<Value> {
        match name.to_ascii_lowercase().as_str() {
            "gettraceasstring" => Some(Value::from(crate::exception_rendering::render_trace_of(
                object,
                self.error_handlers.trace_string_limit,
            ))),
            "__tostring" => {
                let text = Value::from(crate::exception_rendering::describe_chain(
                    object,
                    self.error_handlers.trace_string_limit,
                ));
                object.set(
                    Object::private_key(throwable_root(object), "string"),
                    text.clone(),
                );
                Some(text)
            }
            _ => None,
        }
    }

    /// Stored object metadata survives complete unwinding of the original stack.
    pub(crate) fn report_throwable(&mut self, object: &Rc<Object>) {
        if object.class.name() == "ParseError" {
            let message = property_text(object, "message");
            let file = property_text(object, "file");
            let line = error_line(object);
            self.report_diagnostic(
                4,
                "Parse error",
                message.into(),
                crate::diagnostics::SourceLocation { file, line },
            );
            self.status = 255;
            return;
        }
        let text = crate::exception_rendering::describe_chain(
            object,
            self.error_handlers.trace_string_limit,
        );
        let file = property_text(object, "file");
        let file = if file.is_empty() {
            "Unknown".to_owned()
        } else {
            file
        };
        let line = error_line(object);
        let message = format!("Uncaught {text}\n  thrown");
        self.report_diagnostic(
            1,
            "Fatal error",
            message.into(),
            crate::diagnostics::SourceLocation { file, line },
        );
        self.status = 255;
    }
}

fn error_line(object: &Object) -> usize {
    property_text(object, "line").parse().unwrap_or_default()
}

/// PHP stores inherited private fields under the native root declaring them.
pub(crate) fn throwable_root(object: &Object) -> &'static str {
    if object.has(&Object::private_key("Error", "trace")) {
        "Error"
    } else {
        "Exception"
    }
}

/// A field that a subclass may have declared anew as public.
pub(crate) fn throwable_field(object: &Object, name: &str) -> Option<Value> {
    object
        .get(&Object::protected_key(name))
        .or_else(|| object.get(&ArrayKey::str(name)))
}

/// Throwable diagnostic fields are scalars, so reading them never invokes user code.
fn property_text(object: &Object, name: &str) -> String {
    let value = throwable_field(object, name).unwrap_or_default();
    phera_value::to_php_string(&value, &mut phera_value::NoDiagnostics)
        .map(|text| text.to_string_lossy())
        .unwrap_or_default()
}
