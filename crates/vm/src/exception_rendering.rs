//! Render stored Throwable snapshots without consulting frames already unwound.

use crate::exception_traces::Field;
use crate::exceptions::throwable_root;
use phera_value::Shared;
use phera_value::{ArrayKey, Object, Value};

/// PHP prints previous exceptions oldest first, separated by Next blocks.
pub(crate) fn describe_chain(object: &Shared<Object>, string_limit: usize) -> String {
    let mut chain = Vec::new();
    let mut current = Some(object.clone());
    while let Some(object) = current {
        if chain.iter().any(|seen| Shared::ptr_eq(seen, &object)) {
            break;
        }
        current = match object.get(&Object::private_key(throwable_root(&object), "previous")) {
            Some(Value::Object(previous)) => Some(previous),
            _ => None,
        };
        chain.push(object);
    }
    chain
        .iter()
        .rev()
        .map(|object| describe(object, string_limit))
        .collect::<Vec<_>>()
        .join("\n\nNext ")
}

/// Argument-binding errors retain PHP's connective without changing getMessage().
fn describe(object: &Object, string_limit: usize) -> String {
    let message = protected_text(object, "message");
    let connective = if message.contains(", called in ") {
        "and defined in"
    } else {
        "in"
    };
    let separator = if message.is_empty() { "" } else { ": " };
    format!(
        "{}{separator}{message} {connective} {}:{}\nStack trace:\n{}",
        object.class.name(),
        protected_text(object, "file"),
        protected_text(object, "line"),
        render_trace_of(object, string_limit)
    )
}

/// Trace formatting preserves named variadic arguments and PHP float spelling.
pub(crate) fn render_trace(trace: &Value, string_limit: usize) -> String {
    let mut text = String::new();
    let lines = write_lines(&mut text, trace, string_limit);
    finish(text, lines)
}

fn finish(mut text: String, lines: usize) -> String {
    text.push('#');
    add_number(&mut text, lines as i64);
    text.push_str(" {main}");
    text
}

/// `getTraceAsString()`: the trace of an exception, with named variadic
/// arguments and PHP's float spelling. A trace that PHP code has not read
/// yet is written without building its array.
pub(crate) fn render_trace_of(object: &Object, string_limit: usize) -> String {
    let key = Object::private_key(throwable_root(object), "trace");
    let mut text = String::with_capacity(256);
    let written = object.with_properties(|properties| {
        let slot = properties.layout()?.slot(&key)?;
        let deferred = properties.deferred(slot)?;
        let trace = deferred.downcast_ref::<crate::exception_traces::DeferredTrace>()?;
        trace.write_lines(&mut text, string_limit)
    });
    let lines = written.flatten().unwrap_or_else(|| {
        let trace = object.get(&key).unwrap_or_default();
        write_lines(&mut text, &trace, string_limit)
    });
    finish(text, lines)
}

/// `debug_print_backtrace()` prints a newline per frame and has no main marker.
pub(crate) fn render_backtrace(trace: &Value, string_limit: usize) -> String {
    let mut text = String::new();
    write_lines(&mut text, trace, string_limit);
    text
}

/// Adds a line for each frame, and says how many those are.
fn write_lines(text: &mut String, trace: &Value, string_limit: usize) -> usize {
    let Value::Array(frames) = trace else {
        return 0;
    };
    let mut lines = 0;
    for (index, frame) in frames.values().enumerate() {
        let Value::Array(frame) = frame else {
            continue;
        };
        let file = frame.get(&Field::File.key());
        let kind = frame.get(&Field::Type.key()).map(|kind| kind.deref());
        let shown = RenderedFrame {
            location: file.map(|file| (file, frame.get(&Field::Line.key()))),
            class: frame.get(&Field::Class.key()),
            kind: kind
                .as_deref()
                .and_then(|kind| std::str::from_utf8(kind.as_str_bytes()?).ok()),
            function: frame.get(&Field::Function.key()),
        };
        let arguments = match frame.get(&Field::Args.key()) {
            Some(Value::Array(arguments)) => Some(arguments),
            _ => None,
        };
        let arguments = arguments.into_iter().flat_map(|arguments| arguments.iter());
        shown.write(text, index, arguments, string_limit);
        lines += 1;
    }
    lines
}

/// What the line of a frame says besides the arguments. Missing fields
/// contribute no text.
pub(crate) struct RenderedFrame<'a> {
    pub(crate) location: Option<(&'a Value, Option<&'a Value>)>,
    pub(crate) class: Option<&'a Value>,
    pub(crate) kind: Option<&'a str>,
    pub(crate) function: Option<&'a Value>,
}

impl RenderedFrame<'_> {
    pub(crate) fn write<'v>(
        &self,
        text: &mut String,
        index: usize,
        arguments: impl Iterator<Item = (ArrayKey, &'v Value)>,
        string_limit: usize,
    ) {
        text.push('#');
        add_number(text, index as i64);
        if let Some((file, line)) = self.location {
            text.push(' ');
            add(text, Some(file));
            text.push('(');
            add(text, line);
            text.push_str("): ");
        } else {
            text.push_str(" [internal function]: ");
        }
        add_name(text, self.class);
        text.push_str(self.kind.unwrap_or_default());
        add_name(text, self.function);
        text.push('(');
        for (position, (name, value)) in arguments.enumerate() {
            if position > 0 {
                text.push_str(", ");
            }
            if let Some(name) = name.as_str_bytes() {
                text.push_str(&String::from_utf8_lossy(name));
                text.push_str(": ");
            }
            crate::error_values::write_trace_argument(text, value, string_limit);
        }
        text.push_str(")\n");
    }
}

/// `write!` of a number goes through a formatter, and a trace has many.
fn add_number(text: &mut String, number: i64) {
    text.push_str(itoa::Buffer::new().format(number));
}

/// A name up to the declaration site that an anonymous class or a closure
/// has in it.
fn add_name(text: &mut String, value: Option<&Value>) {
    match value.and_then(Value::as_str_bytes) {
        Some(name) => {
            let shown = name.split(|&byte| byte == 0).next().unwrap_or_default();
            text.push_str(&String::from_utf8_lossy(shown));
        }
        None => add(text, value),
    }
}

/// Missing optional frame fields contribute no text.
fn add(target: &mut String, value: Option<&Value>) {
    match value {
        Some(Value::Int(number)) => {
            add_number(target, *number);
        }
        Some(value) => match value.as_str_bytes() {
            Some(bytes) => target.push_str(&String::from_utf8_lossy(bytes)),
            None => target.push_str(&text(Some(value))),
        },
        None => {}
    }
}

/// PHP's diagnostic properties are scalar values and need no magic conversion.
fn protected_text(object: &Object, name: &str) -> String {
    text(crate::exceptions::throwable_field(object, name).as_ref())
}

/// Scalar formatting here cannot run user code while handling an uncaught error.
fn text(value: Option<&Value>) -> String {
    value
        .and_then(|value| phera_value::to_php_string(value, &mut phera_value::NoDiagnostics).ok())
        .map(|value| value.to_string_lossy())
        .unwrap_or_default()
}
