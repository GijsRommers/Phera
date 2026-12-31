//! `debug_backtrace()` and `$exception->getTrace()` read the same heap frames.

use phera_value::Shared;
use std::sync::LazyLock;

use phera_value::{ArrayKey, DistinctEntries, InternedStr, PhpArray, Value};

use crate::calls::prepared_call::CallKind;
use crate::unit_caches::TraceName;
use crate::{Vm, calls::frame::FrameView};

mod arguments;
mod deferred;

pub(crate) use deferred::DeferredTrace;

pub(crate) use arguments::{TraceArguments, materialize_trace_arguments, snapshot_arguments};

#[derive(Clone, Copy)]
pub(crate) struct TraceOptions {
    pub(crate) objects: bool,
    pub(crate) arguments: bool,
    pub(crate) limit: usize,
}

/// Whether a built-in waits below this frame for its result.
fn has_native_caller(callee: &FrameView<'_>) -> bool {
    callee
        .extras
        .property_hook
        .as_deref()
        .and_then(crate::property_hook_continuation::HookContinuation::native_trace)
        .is_some()
}

impl Vm {
    /// Capture before a user error handler runs, or before fatal unwinding releases frames.
    pub(crate) fn fatal_trace(
        &mut self,
        native: Option<&crate::error_traces::NativeTrace>,
        location: &crate::diagnostics::SourceLocation,
    ) -> Option<Value> {
        if self.error_handlers.fatal_error_backtraces {
            let arguments = !self.error_handlers.trace_ignore_args;
            let mut trace = PhpArray::new();
            if let Some(native) = native {
                append_native(
                    &mut trace,
                    &native.name,
                    Some((&location.file, location.line)),
                    arguments.then(|| native.arguments.clone()),
                    None,
                );
            }
            Some(Value::from(self.capture_trace(trace, false, arguments, 0)))
        } else {
            None
        }
    }

    pub(crate) fn exception_location(&self) -> (Value, usize) {
        if let Some(location) = &self.diagnostic_location {
            (Value::from(location.file.as_str()), location.line)
        } else if let Some(frame) = self.current() {
            (frame.cache().trace_file(frame.unit()), frame.line())
        } else {
            (Value::from("Unknown"), 0)
        }
    }

    /// Frame entries point at the caller's call instruction and omit the main frame.
    pub(crate) fn throwable_trace(
        &mut self,
        origin: crate::exceptions::TraceOrigin,
        redact: bool,
    ) -> Value {
        let arguments = !self.error_handlers.trace_ignore_args;
        let mut trace = PhpArray::new();
        if let Some(native) = matches!(origin, crate::exceptions::TraceOrigin::Engine)
            .then(|| self.failed_native.take())
            .flatten()
        {
            let mut entry = PhpArray::new();
            // `call_user_func('intdiv', 1, 0)`: a built-in called it.
            if !self.in_native_callback(self.call_stack.depth()) {
                let (file, line) = self.exception_location();
                entry.insert(Field::File.key(), file);
                entry.insert(Field::Line.key(), Value::Int(line as i64));
            }
            if let Some((class, method, operator)) = native_method(&native.name) {
                entry.insert(Field::Function.key(), name_value(method));
                entry.insert(Field::Class.key(), name_value(class));
                entry.insert(Field::Type.key(), name_value(operator));
            } else {
                entry.insert(Field::Function.key(), Value::from(native.name));
            }
            if arguments && !redact {
                entry.insert(Field::Args.key(), native.arguments);
            }
            let _ = trace.push(Value::Array(Shared::new(entry)));
        }
        let mut trace = self.capture_trace(trace, false, arguments && !redact, 0);
        if arguments && redact {
            let empty = Value::from(PhpArray::new());
            for (_, frame) in trace.iter_mut() {
                if let Value::Array(frame) = frame {
                    Shared::make_mut(frame).insert(Field::Args.key(), empty.clone());
                }
            }
        }
        Value::from(trace)
    }

    /// Stop at the requested number of PHP-visible frames, including native callbacks.
    pub(crate) fn capture_trace(
        &mut self,
        trace: PhpArray,
        objects: bool,
        arguments: bool,
        limit: i32,
    ) -> PhpArray {
        let limit = match limit {
            0 => usize::MAX,
            positive if positive > 0 => positive as usize,
            _ => return trace,
        };
        let options = TraceOptions {
            objects,
            arguments,
            limit,
        };
        let trace = if trace.is_empty() {
            PhpArray::with_capacity(limit.min(self.call_stack.depth()))
        } else {
            trace
        };
        let mut trace = self.capture_stack_trace(trace, options);
        if trace.len() < limit {
            self.append_fiber_caller(&mut trace, options);
        }
        trace
    }

    pub(crate) fn capture_stack_trace(
        &mut self,
        trace: PhpArray,
        options: TraceOptions,
    ) -> PhpArray {
        if self.generator_traces.is_empty() && !self.call_stack.has_looped_sites() {
            self.trace_frames::<false>(trace, options)
        } else {
            self.trace_frames::<true>(trace, options)
        }
    }

    /// Whether a built-in that is running at `depth` called what runs above.
    pub(crate) fn in_native_callback(&self, depth: usize) -> bool {
        self.native_callback_sites
            .last()
            .is_some_and(|site| site.boundary == depth)
    }

    /// The PHP code that called the running function. None when a built-in or
    /// the runtime itself called it: a trace says "[internal function]".
    pub(crate) fn calling_frame(&self) -> Option<FrameView<'_>> {
        let depth = self.call_stack.depth().checked_sub(1)?;
        let callee = self.frame_at(depth)?;
        let warning = self
            .error_handlers
            .warning_site
            .as_ref()
            .is_some_and(|site| site.boundary == depth);
        let callback = self.in_native_callback(depth);
        let from_shutdown = self.request_end.shutting_down && depth == 1;
        let internal = warning
            || callback
            || from_shutdown
            || has_native_caller(&callee)
            || callee.extras.invoked.is_some();
        depth
            .checked_sub(1)
            .and_then(|caller| self.frame_at(caller))
            .filter(|_| !internal)
    }

    /// The frame below `depth`, without one of a call that is only
    /// announced ([`FrameView::is_announced`]).
    fn frame_below(&self, depth: usize) -> Option<FrameView<'_>> {
        let below = depth.checked_sub(1)?;
        let frame = self.frame_at(below)?;
        if frame.is_announced() {
            return self.frame_at(below.checked_sub(1)?);
        }
        Some(frame)
    }

    /// Where the call that the frame at `depth` announces is made from, if
    /// that is PHP code. `callbacks` built-ins wait at this depth or below.
    fn add_announced_location(&self, entry: &mut Fields, depth: usize, callbacks: usize) {
        let callback = callbacks
            .checked_sub(1)
            .and_then(|index| self.native_callback_sites.get(index))
            .filter(|site| site.boundary == depth);
        let internal = callback.is_some()
            || self.request_end.shutting_down && depth == 1
            || self.frame_at(depth).is_some_and(|frame| {
                let invoked = frame.extras.invoked.as_deref();
                has_native_caller(&frame) || invoked.is_some_and(|it| it.bound)
            });
        if let Some((file, line)) = callback.and_then(|site| site.native.child_location()) {
            add_source_location(entry, file, line);
        } else if let Some(caller) = self.frame_below(depth).filter(|_| !internal) {
            add_location(entry, caller);
        }
    }

    fn trace_frames<const GENERATORS: bool>(
        &mut self,
        mut trace: PhpArray,
        options: TraceOptions,
    ) -> PhpArray {
        let TraceOptions {
            objects,
            arguments,
            limit,
        } = options;
        let mut generators = if GENERATORS {
            self.generator_traces.len()
        } else {
            0
        };
        let mut callbacks = self.native_callback_sites.len();
        let stack_depth = self.call_stack.depth();
        let mut child_file = None;
        if callbacks != 0 {
            child_file =
                self.append_trace_callbacks(&mut trace, &mut callbacks, stack_depth, options);
        }
        for depth in (0..stack_depth).rev() {
            if trace.len() >= limit {
                break;
            }
            let Some(callee) = self.frame_at(depth) else {
                break;
            };
            let caller = depth.checked_sub(1).and_then(|index| self.frame_at(index));
            let function = callee.function_id().is_some();
            if !function && caller.is_none() {
                break;
            }
            let warning = self
                .error_handlers
                .warning_site
                .as_ref()
                .is_some_and(|site| site.boundary == depth);
            let callback = callbacks
                .checked_sub(1)
                .and_then(|index| self.native_callback_sites.get(index))
                .filter(|site| site.boundary == depth);
            let suspended_native = has_native_caller(&callee);
            // At the end of the request PHP calls destructors from no code
            // at all: "[internal function]".
            let from_shutdown = self.request_end.shutting_down && depth == 1;
            // A generator runs without the call that made it.
            let invoked = callee
                .extras
                .invoked
                .clone()
                .filter(|_| !callee.function().is_generator);
            let internal = warning || callback.is_some() || suspended_native || from_shutdown;
            let announced = callee.is_announced();
            // The error handler for `#[Deprecated]` runs where the call is
            // going to be made from.
            let announces = caller.is_some_and(|caller| caller.is_announced());
            let include_parent =
                depth > 1 && caller.is_some_and(|caller| caller.function_id().is_none());
            let mut entry = Fields::default();
            // `Closure->call()` calls the closure as any built-in does, but
            // `__invoke` is the closure to PHP, called from the same place.
            let called = invoked.as_ref().is_some_and(|it| it.bound);
            if let Some((file, line)) = callback.and_then(|site| site.native.child_location()) {
                add_source_location(&mut entry, file, line);
            } else if announces && !internal {
                self.add_announced_location(&mut entry, depth - 1, callbacks);
            } else if let Some(caller) = caller.filter(|_| !internal && !called) {
                add_location(&mut entry, caller);
            }
            if announced {
                // No entry of its own.
            } else if function {
                let sensitive = add_function(&mut entry, callee, objects);
                if arguments {
                    let arguments = self.trace_arguments(depth, sensitive);
                    entry.put(Field::Args, arguments);
                }
            } else if let Some(kind) = caller.and_then(scoped_unit_name) {
                // The include path comes from its child frame's call site. PHP omits it
                // when the backtrace runs directly in the included top-level code.
                if kind != "eval"
                    && let Some(file) = child_file.take()
                {
                    let mut paths = PhpArray::new();
                    let _ = paths.push(file);
                    entry.put(Field::Args, Value::from(paths));
                }
                entry.put(Field::Function, name_value(kind));
            } else {
                break;
            }
            child_file = if include_parent {
                entry.get(Field::File).cloned()
            } else {
                None
            };
            let looped = if GENERATORS && !announced {
                self.call_stack.looped_site(depth)
            } else {
                None
            };
            let site = if GENERATORS
                && generators != 0
                && self.generator_traces[generators - 1].boundary == depth
            {
                generators -= 1;
                Some(&self.generator_traces[generators])
            } else {
                looped.as_ref()
            };
            if announced {
                // What called it, a built-in perhaps, does have an entry.
            } else if let Some(site) = site {
                let caller = depth
                    .checked_sub(1)
                    .and_then(|index| self.frame_at(index))
                    .filter(|_| !internal)
                    .map(|frame| {
                        (
                            self.code.unit(frame.frame.function).file.as_str(),
                            frame.line(),
                        )
                    });
                site.append_generator_trace(
                    &self.code,
                    &mut self.classes,
                    &mut trace,
                    entry.into_array(),
                    caller,
                    options,
                );
            } else {
                let _ = trace.push(Value::from(entry.into_array()));
            }
            if !internal && invoked.is_none() {
                continue;
            }
            if trace.len() >= limit {
                break;
            }
            if let Some(invoked) = invoked
                && let Some(callee) = self.frame_at(depth)
            {
                let sent = || {
                    let given = &invoked.arguments;
                    let mut sent = PhpArray::with_capacity(given.len());
                    for (key, value) in given.iter() {
                        sent.insert(key, value.deref().clone());
                    }
                    sent
                };
                let caller = depth.checked_sub(1).and_then(|index| self.frame_at(index));
                let location = caller
                    .filter(|_| !internal)
                    .map(|frame| (frame.unit().file.as_str(), frame.line()));
                append_native(
                    &mut trace,
                    invoked.method(),
                    location,
                    arguments.then(|| Value::from(sent())),
                    invoked
                        .closure
                        .as_ref()
                        .or_else(|| callee.closure())
                        .filter(|_| objects),
                );
            } else if warning
                && let Some(site) = self.error_handlers.warning_site.as_ref()
                // `array_filter($list, function (&$x) { ... })` warns while
                // it calls back: its site there is its one frame.
                && !callbacks
                    .checked_sub(1)
                    .and_then(|index| self.native_callback_sites.get(index))
                    .is_some_and(|callback| {
                        callback.boundary == depth
                            && callback.native.name() == Some(&site.native.name)
                    })
            {
                let location = (!self.in_native_callback(depth))
                    .then_some((site.location.file.as_str(), site.location.line));
                append_native(
                    &mut trace,
                    &site.native.name,
                    location,
                    arguments.then(|| site.native.arguments.clone()),
                    None,
                );
            } else if suspended_native
                && let Some(native) = self
                    .call_stack
                    .extras(depth)
                    .property_hook
                    .as_deref()
                    .and_then(crate::property_hook_continuation::HookContinuation::native_trace)
            {
                let caller = depth.checked_sub(1).and_then(|index| self.frame_at(index));
                let location = caller.map(|frame| (frame.unit().file.as_str(), frame.line()));
                append_native(
                    &mut trace,
                    &native.name,
                    location,
                    arguments.then(|| native.arguments.clone()),
                    None,
                );
                child_file = caller.map(|frame| frame.cache().trace_file(frame.unit()));
            }
            if callbacks != 0
                && let Some(file) =
                    self.append_trace_callbacks(&mut trace, &mut callbacks, depth, options)
            {
                child_file = Some(file);
            }
        }
        trace
    }

    /// A native operation can call another native function without pushing any PHP frame.
    fn append_trace_callbacks(
        &self,
        trace: &mut PhpArray,
        callbacks: &mut usize,
        boundary: usize,
        options: TraceOptions,
    ) -> Option<Value> {
        let mut last_file = None;
        while trace.len() < options.limit {
            let Some(index) = callbacks.checked_sub(1) else {
                break;
            };
            let Some(site) = self
                .native_callback_sites
                .get(index)
                .filter(|site| site.boundary == boundary)
            else {
                break;
            };
            *callbacks = index;
            let nested = index
                .checked_sub(1)
                .and_then(|parent| self.native_callback_sites.get(parent))
                .is_some_and(|parent| parent.boundary == boundary);
            let caller = if nested {
                None
            } else {
                self.frame_below(boundary)
            };
            if let Some(name) = site.native.name() {
                let location = caller.map(|caller| (caller.unit().file.as_str(), caller.line()));
                let arguments = options.arguments.then(|| site.native.arguments());
                if let crate::error_traces::NativeCaller::Entering(function) = &site.native {
                    let mut entry = Fields::default();
                    if let Some((file, line)) = location {
                        add_source_location(&mut entry, file, line);
                    }
                    add_trace_function(
                        &mut entry,
                        name,
                        function.scope.as_deref(),
                        function.object.as_ref(),
                        options.objects,
                    );
                    if let Some(arguments) = arguments {
                        entry.put(Field::Args, arguments);
                    }
                    let _ = trace.push(Value::from(entry.into_array()));
                } else {
                    append_native(
                        trace,
                        name,
                        location,
                        arguments,
                        options.objects.then(|| site.native.object()).flatten(),
                    );
                }
            }
            if let Some(caller) = caller {
                last_file = Some(caller.cache().trace_file(caller.unit()));
                break;
            }
        }
        last_file
    }
}

/// A native warning invokes a PHP handler through an internal frame at this stack boundary.
pub(crate) struct WarningSite {
    pub(crate) boundary: usize,
    pub(crate) native: crate::error_traces::NativeTrace,
    pub(crate) location: crate::diagnostics::SourceLocation,
}

/// A nested unit is shown as the construct that entered it.
pub(crate) fn scoped_unit_name(frame: FrameView<'_>) -> Option<&'static str> {
    use phera_bytecode::{IncludeKind, Instruction};
    Some(
        match frame
            .function()
            .instructions
            .get(frame.ip().saturating_sub(1))?
        {
            Instruction::Eval { .. } => "eval",
            Instruction::Include { kind, .. } => match kind {
                IncludeKind::Include => "include",
                IncludeKind::IncludeOnce => "include_once",
                IncludeKind::Require => "require",
                IncludeKind::RequireOnce => "require_once",
            },
            _ => return None,
        },
    )
}

fn add_location(entry: &mut impl FrameFields, caller: FrameView<'_>) {
    entry.put(Field::File, caller.cache().trace_file(caller.unit()));
    entry.put(Field::Line, Value::Int(caller.line() as i64));
}

/// Says whether a parameter of the function may be `#[SensitiveParameter]`.
fn add_function(entry: &mut impl FrameFields, callee: FrameView<'_>, objects: bool) -> bool {
    if callee.frame.kind() != CallKind::Closure
        && let Some(name) = TraceName::of(callee.code, callee.frame.function)
    {
        entry.put(Field::Function, name.function.clone());
        if let Some(class) = &name.class {
            add_class(entry, class.clone(), callee.this(), objects);
        }
        return name.sensitive;
    }
    let function = callee.code.function_name(callee.frame.function);
    // `format(...)` that was bound runs in the scope it was bound in.
    let scope = if callee.frame.kind() == CallKind::Closure {
        callee.scope().map(|scope| scope.name.as_str())
    } else {
        None
    };
    add_trace_function(entry, function, scope, callee.this(), objects);
    true
}

/// The class of a method, the object it runs on and the operator that calls it.
fn add_class(
    entry: &mut impl FrameFields,
    class: Value,
    object: Option<&Shared<phera_value::Object>>,
    objects: bool,
) {
    entry.put(Field::Class, class);
    if objects && let Some(object) = object {
        entry.put(Field::Object, Value::Object(Shared::clone(object)));
    }
    entry.put(Field::Type, call_operator(object.is_some()));
}

/// The class and the name in the name of a function that is no closure.
pub(crate) fn split_method(function: &str) -> (Option<&str>, &str) {
    match split_name(function, "::") {
        Some((class, name)) => (Some(class), name),
        None => (None, function),
    }
}

/// Receiver and declaring scope are independent when a closure is bound.
pub(crate) fn add_trace_function(
    entry: &mut impl FrameFields,
    function: &str,
    scope: Option<&str>,
    object: Option<&Shared<phera_value::Object>>,
    objects: bool,
) {
    let (name, class) = if function.starts_with("{closure:") {
        (
            function,
            scope.or_else(|| object.map(|object| object.class.name())),
        )
    } else {
        let (class, name) = split_method(function);
        (name, class.or(scope))
    };
    entry.put(Field::Function, name_value(name));
    if let Some(class) = class {
        add_class(entry, name_value(class), object, objects);
    }
}

fn append_native(
    trace: &mut PhpArray,
    name: &str,
    location: Option<(&str, usize)>,
    arguments: Option<Value>,
    object: Option<&Shared<phera_value::Object>>,
) {
    let mut entry = Fields::default();
    if let Some((file, line)) = location {
        add_source_location(&mut entry, file, line);
    }
    if let Some((class, method, operator)) = native_method(name) {
        entry.put(Field::Function, name_value(method));
        entry.put(Field::Class, name_value(class));
        if let Some(object) = object {
            entry.put(Field::Object, Value::Object(object.clone()));
        }
        entry.put(Field::Type, name_value(operator));
    } else {
        entry.put(Field::Function, name_value(name));
    }
    if let Some(arguments) = arguments {
        entry.put(Field::Args, arguments);
    }
    let _ = trace.push(Value::from(entry.into_array()));
}

fn native_method(name: &str) -> Option<(&str, &str, &str)> {
    if let Some((class, method)) = split_name(name, "->") {
        Some((class, method, "->"))
    } else {
        split_name(name, "::").map(|(class, method)| (class, method, "::"))
    }
}

/// Anonymous class names contain a path and line number, so scan from the right
/// to find the method separator. Property hooks use `Class::$prop::get` /
/// `Class::$prop::set`, whose method part includes `$prop::`.
fn split_name<'a>(name: &'a str, separator: &str) -> Option<(&'a str, &'a str)> {
    let (left, right) = name.rsplit_once(separator)?;
    if separator == "::"
        && matches!(right, "get" | "set")
        && let Some((class, prop)) = left.rsplit_once("::")
        && prop.starts_with('$')
    {
        return Some((class, &name[class.len() + separator.len()..]));
    }
    Some((left, right))
}

/// A function, class or operator name in a trace. Interned: a program has
/// few of them and asks for them again and again.
fn name_value(name: &str) -> Value {
    Value::interned(name.as_bytes())
}

/// `->` for a method of an object, `::` for a static one, interned once for
/// the process.
fn call_operator(instance: bool) -> Value {
    static OPERATORS: LazyLock<[Option<&'static InternedStr>; 2]> = LazyLock::new(|| {
        [
            InternedStr::try_intern(b"::"),
            InternedStr::try_intern(b"->"),
        ]
    });
    match OPERATORS[usize::from(instance)] {
        Some(operator) => Value::InternedStr(operator),
        None => Value::from(if instance { "->" } else { "::" }),
    }
}

/// The keys of a trace frame.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    File,
    Line,
    Function,
    Class,
    Object,
    Type,
    Args,
}

impl Field {
    const NAMES: [&str; 7] = [
        "file", "line", "function", "class", "object", "type", "args",
    ];

    /// The key, interned once for the process.
    pub(crate) fn key(self) -> ArrayKey {
        static KEYS: LazyLock<[Option<&'static InternedStr>; 7]> =
            LazyLock::new(|| Field::NAMES.map(|name| InternedStr::try_intern(name.as_bytes())));
        match KEYS[self as usize] {
            Some(key) => key.to_array_key(),
            None => ArrayKey::str(Field::NAMES[self as usize]),
        }
    }
}

fn add_source_location(entry: &mut impl FrameFields, file: &str, line: usize) {
    entry.put(Field::File, Value::from(file));
    entry.put(Field::Line, Value::Int(line as i64));
}

/// Where a trace frame's fields go: an array, or [`Fields`].
pub(crate) trait FrameFields {
    fn put(&mut self, field: Field, value: Value);
}

impl FrameFields for PhpArray {
    fn put(&mut self, field: Field, value: Value) {
        self.insert(field.key(), value);
    }
}

/// A trace frame's fields, put straight into the storage of the array they
/// become: each key comes at most once, so that takes no lookups.
struct Fields(DistinctEntries);

impl Default for Fields {
    fn default() -> Self {
        Self(DistinctEntries::with_capacity(Field::NAMES.len()))
    }
}

impl FrameFields for Fields {
    fn put(&mut self, field: Field, value: Value) {
        debug_assert!(self.get(field).is_none(), "a trace field set twice");
        self.0.push(field.key(), value);
    }
}

impl Fields {
    fn get(&self, wanted: Field) -> Option<&Value> {
        let wanted = wanted.key();
        let mut fields = self.0.iter();
        fields.find_map(|(key, value)| (*key == wanted).then_some(value))
    }

    fn into_array(self) -> PhpArray {
        self.0.into_array()
    }
}
