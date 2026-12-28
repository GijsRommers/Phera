//! Render uncaught PHP errors from heap frames, including failed parameter binding.

use crate::{Vm, calls::frame::FrameView};
use phera_value::Shared;
use phera_value::Value;

/// Native calls have no bytecode frame, so capture only their cold error path.
#[derive(Clone)]
pub(crate) struct NativeTrace {
    pub(crate) name: String,
    pub(crate) arguments: Value,
}

impl NativeTrace {
    /// Render before native argument storage is released, without retaining PHP values.
    pub(crate) fn new(name: &str, arguments: &[Value]) -> Self {
        Self {
            name: name.into(),
            arguments: Self::snapshot_arguments(arguments),
        }
    }

    /// A PHP trace distinguishes `$reflector->getName()` from `Class::method()`.
    pub(crate) fn method_name(method: &crate::classes::Method) -> String {
        let operator = if method.is_static { "::" } else { "->" };
        format!("{}{operator}{}", method.declaring, method.name)
    }

    fn snapshot_arguments(arguments: &[Value]) -> Value {
        let mut array = phera_value::PhpArray::new();
        for value in arguments {
            let _ = array.push(value.deref().clone());
        }
        Value::from(array)
    }
}

/// The frame of a native call with `arguments[index]` shown as `original`,
/// the value it had before the parser converted it in place: a warning
/// raised while parsing `str_repeat('ab', 2.5)` shows `2.5`, not `2`.
/// A `#[\SensitiveParameter]` argument is shown as a `SensitiveParameterValue`.
fn build_native_trace(
    classes: &mut crate::classes::ClassTable,
    name: &str,
    parameters: &[phera_extension_api::Param],
    arguments: &[Value],
    replaced: Option<(usize, &Value)>,
) -> NativeTrace {
    let sensitive = parameters.iter().any(|parameter| parameter.sensitive);
    let mut values = phera_value::PhpArray::new();
    for (index, argument) in arguments.iter().enumerate() {
        let argument = match replaced {
            Some((at, original)) if at == index => original,
            _ => argument,
        };
        let mut value = argument.deref().clone();
        if sensitive
            && parameters
                .get(index)
                .or_else(|| parameters.last().filter(|last| last.variadic))
                .is_some_and(|parameter| parameter.sensitive)
        {
            value = crate::sensitive_parameters::wrap_value(classes, value);
        }
        let _ = values.push(value);
    }
    NativeTrace {
        name: name.into(),
        arguments: Value::from(values),
    }
}

/// An asynchronous native call in progress, while a PHP error handler is
/// installed. Its body may run PHP, which hands queued warnings to the
/// handler before the body returns, so a warning's frame is built when the
/// warning is queued ([`Vm::queued_native_site`]), from these copies of the
/// arguments, which the call keeps anyway for an exception's frame.
pub(crate) struct LazyNativeSite {
    pub(crate) name: &'static str,
    pub(crate) parameters: &'static [phera_extension_api::Param],
    pub(crate) arguments: crate::calls::native_frames::NativeArguments,
    /// The published trace of an enclosing call, put back afterwards.
    pub(crate) outer: Option<NativeTrace>,
    /// Which call published it: a fiber can suspend inside one call while
    /// another finishes, so a call withdraws its own site, not the last.
    pub(crate) id: u64,
}

/// Exception traces label arrays and objects without recursively dumping their contents.
fn argument(value: &Value) -> String {
    let mut text = String::new();
    crate::error_values::write_trace_argument(&mut text, value, 15);
    text
}

/// Read user parameter slots after coercion, as PHP's stack traces do.
fn frame_arguments(vm: &Vm, frame: FrameView<'_>) -> String {
    let mut arguments = Vec::new();
    for (index, parameter) in frame.function().parameters.iter().enumerate() {
        let operand = frame.slots(&vm.registers).get(index);
        let Some(Some(value)) = operand.as_deref() else {
            continue;
        };
        let sensitive = crate::sensitive_parameters::is_sensitive(frame, index);
        let describe = |value: &Value| {
            if sensitive {
                "Object(SensitiveParameterValue)".into()
            } else {
                argument(value)
            }
        };
        if parameter.variadic {
            if let Value::Array(values) = &*value.deref() {
                for (key, value) in values.iter() {
                    let text = describe(value);
                    arguments.push(match key {
                        phera_value::ArrayKey::Interned(name) => {
                            format!("{}: {text}", name.to_string_lossy())
                        }
                        phera_value::ArrayKey::String(name) => {
                            format!("{}: {text}", name.to_string_lossy())
                        }
                        _ => text,
                    });
                }
            }
        } else {
            arguments.push(describe(value));
        }
    }
    arguments.join(", ")
}

impl Vm {
    /// Capture a function frame, replacing sensitive arguments with the PHP wrapper.
    pub(crate) fn native_function_trace(&mut self, name: &str, arguments: &[Value]) -> NativeTrace {
        let parameters = self
            .registry
            .get_function(name)
            .map_or(&[][..], |entry| entry.params);
        self.native_parameter_trace(name, parameters, arguments)
    }

    pub(crate) fn native_parameter_trace(
        &mut self,
        name: &str,
        parameters: &[phera_extension_api::Param],
        arguments: &[Value],
    ) -> NativeTrace {
        self.native_trace_replacing(name, parameters, arguments, None)
    }

    /// [`build_native_trace`] for one call.
    pub(crate) fn native_trace_replacing(
        &mut self,
        name: &str,
        parameters: &[phera_extension_api::Param],
        arguments: &[Value],
        replaced: Option<(usize, &Value)>,
    ) -> NativeTrace {
        build_native_trace(&mut self.classes, name, parameters, arguments, replaced)
    }

    /// Publishes the frame of an asynchronous native call in progress; the
    /// call withdraws it with the returned id.
    pub(crate) fn publish_lazy_site(
        &mut self,
        entry: phera_extension_api::FunctionEntry,
        arguments: crate::calls::native_frames::NativeArguments,
    ) -> u64 {
        let handlers = &mut self.error_handlers;
        handlers.lazy_site_count += 1;
        let id = handlers.lazy_site_count;
        let outer = handlers.native_site.take();
        handlers.lazy_sites.push(LazyNativeSite {
            name: entry.name,
            parameters: entry.params,
            arguments,
            outer,
            id,
        });
        id
    }

    /// Withdraws the site [`Vm::publish_lazy_site`] published, giving back
    /// its copies of the arguments.
    pub(crate) fn withdraw_lazy_site(
        &mut self,
        id: u64,
    ) -> crate::calls::native_frames::NativeArguments {
        let handlers = &mut self.error_handlers;
        let Some(position) = handlers.lazy_sites.iter().rposition(|site| site.id == id) else {
            return crate::calls::native_frames::NativeArguments::Empty;
        };
        let site = handlers.lazy_sites.remove(position);
        handlers.native_site = site.outer;
        site.arguments
    }

    /// The native frame a diagnostic queued now belongs to: the innermost
    /// published trace, or else the frame of the innermost asynchronous
    /// native call, built here from the copies of its arguments.
    pub(crate) fn queued_native_site(&mut self) -> Option<NativeTrace> {
        if let Some(trace) = &self.error_handlers.native_site {
            return Some(trace.clone());
        }
        let site = self.error_handlers.lazy_sites.last()?;
        Some(build_native_trace(
            &mut self.classes,
            site.name,
            site.parameters,
            site.arguments.as_slice(),
            None,
        ))
    }

    /// Give the diagnostics queued since `start` the frame of the native call
    /// that raised them. A native call builds that frame only here, once one
    /// of its warnings is queued for a PHP error handler, never on the way
    /// to a successful result.
    #[cold]
    #[inline(never)]
    pub(crate) fn attach_native_trace(&mut self, start: usize, trace: NativeTrace) {
        if let Some(events) = self.error_handlers.pending.get_mut(start..) {
            for event in events {
                event.native = Some(trace.clone());
            }
        }
    }

    /// [`Vm::attach_native_trace`] for a body that may have run PHP or other
    /// native calls: a diagnostic that has the frame of one of those keeps it.
    #[cold]
    #[inline(never)]
    pub(crate) fn attach_missing_native_trace(&mut self, start: usize, trace: NativeTrace) {
        if let Some(events) = self.error_handlers.pending.get_mut(start..) {
            for event in events.iter_mut().filter(|event| event.native.is_none()) {
                event.native = Some(trace.clone());
            }
        }
    }

    /// Binding failures point at the declaration and keep the caller as trace frame zero.
    pub(crate) fn error_trace(
        &mut self,
        class: &str,
        message: &str,
        file: &str,
        line: usize,
    ) -> String {
        let binding_failure = self
            .current()
            .is_some_and(|frame| frame.ip() == 0 && frame.function_id().is_some());
        let connective = if binding_failure {
            "and defined in"
        } else {
            "in"
        };
        let mut text = format!(
            "\nFatal error: Uncaught {class}: {message} {connective} {file}:{line}\nStack trace:\n"
        );
        let mut number = 0;
        if let Some(native) = self.failed_native.take() {
            text.push_str(&format!(
                "#0 {file}({line}): {}({})\n",
                native.name,
                match &native.arguments {
                    Value::Array(values) =>
                        values.values().map(argument).collect::<Vec<_>>().join(", "),
                    _ => String::new(),
                }
            ));
            number += 1;
        }
        for (parent, child) in self.frames().rev().skip(1).zip(self.frames().rev()) {
            text.push_str(&format!(
                "#{number} {}({}): {}({})\n",
                parent.unit().file,
                parent.line(),
                if child.this().is_some() {
                    self.code
                        .function_name(child.frame.function)
                        .replacen("::", "->", 1)
                } else {
                    self.code.function_name(child.frame.function).to_owned()
                },
                frame_arguments(self, child)
            ));
            number += 1;
        }
        text.push_str(&format!(
            "#{number} {{main}}\n  thrown in {file} on line {line}\n"
        ));
        text
    }
}

/// Declaration incompatibilities are fatal diagnostics rather than catchable runtime Errors.
pub(crate) struct DeclarationFailure {
    pub(crate) message: String,
    pub(crate) file: String,
    pub(crate) line: usize,
}

/// Native operations that enter PHP record the caller without allocating a PHP frame.
pub(crate) struct NativeCallbackSite {
    pub(crate) boundary: usize,
    pub(crate) native: NativeCaller,
}

/// `array_map($callback, $values)` already owns its arguments for the duration of the call.
pub(crate) enum NativeCaller {
    Saved(NativeTrace),
    ArrayMap(Vec<Value>),
    /// `array_walk($values, $callback)`: a built-in with a body that can
    /// wait, which holds the copies its call keeps anyway.
    Waiting {
        name: &'static str,
        arguments: crate::calls::native_frames::NativeArguments,
    },
    /// A built-in whose callbacks run on the frame stack
    /// (`calls::native_extension_loops`), with its arguments: its frame is
    /// built only when a trace shows it.
    Function {
        name: &'static str,
        arguments: Vec<Value>,
    },
    Method {
        name: &'static str,
        object: Shared<phera_value::Object>,
        arguments: Vec<Value>,
        declaration: Option<std::rc::Rc<phera_extension_api::reflection::AttributeSite>>,
    },
    /// A PHP function whose arguments are converted before its frame is
    /// made: `f($object)` of `function f(string $s)` is in the trace of the
    /// object's `__toString()`, which PHP calls from inside `f()`.
    Entering(Box<EnteredFunction>),
    Internal(Option<crate::diagnostics::SourceLocation>),
}

pub(crate) struct EnteredFunction {
    pub(crate) name: String,
    pub(crate) scope: Option<String>,
    pub(crate) object: Option<Shared<phera_value::Object>>,
    pub(crate) arguments: Value,
    /// Where its parameters are.
    pub(crate) location: crate::diagnostics::SourceLocation,
}

impl NativeCaller {
    pub(crate) fn name(&self) -> Option<&str> {
        match self {
            Self::Saved(trace) => Some(&trace.name),
            Self::Method { name, .. } => Some(name),
            Self::ArrayMap(_) => Some("array_map"),
            Self::Waiting { name, .. } => Some(name),
            Self::Function { name, .. } => Some(name),
            Self::Entering(function) => Some(&function.name),
            Self::Internal(_) => None,
        }
    }

    pub(crate) fn arguments(&self) -> Value {
        match self {
            Self::Saved(trace) => trace.arguments.clone(),
            Self::Waiting { arguments, .. } => {
                NativeTrace::snapshot_arguments(arguments.as_slice())
            }
            Self::ArrayMap(arguments)
            | Self::Method { arguments, .. }
            | Self::Function { arguments, .. } => NativeTrace::snapshot_arguments(arguments),
            Self::Entering(function) => function.arguments.clone(),
            Self::Internal(_) => Value::Null,
        }
    }

    pub(crate) fn object(&self) -> Option<&Shared<phera_value::Object>> {
        match self {
            Self::Method { object, .. } => Some(object),
            Self::Entering(function) => function.object.as_ref(),
            _ => None,
        }
    }

    pub(crate) fn child_location(&self) -> Option<(&str, usize)> {
        match self {
            Self::Method {
                declaration: Some(site),
                ..
            } => Some((&site.file, site.line)),
            Self::Entering(function) => Some((&function.location.file, function.location.line)),
            Self::Internal(Some(location)) => Some((&location.file, location.line)),
            _ => None,
        }
    }
}

impl Vm {
    /// Puts a built-in that is about to run PHP code in its traces, unless
    /// its call did so already. Whether it has to be taken out again.
    pub(crate) fn enter_native_trace(&mut self, native: NativeTrace) -> bool {
        let boundary = self.call_stack.depth();
        let entered = self.native_callback_sites.last().is_none_or(|site| {
            site.boundary != boundary || site.native.name() != Some(&native.name)
        });
        if entered {
            self.push_native_callback(NativeCaller::Saved(native));
        }
        entered
    }

    pub(crate) fn push_native_callback(&mut self, native: NativeCaller) {
        self.native_callback_sites.push(NativeCallbackSite {
            boundary: self.call_stack.depth(),
            native,
        });
    }
}
