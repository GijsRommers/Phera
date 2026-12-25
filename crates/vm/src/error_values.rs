//! Render scalar values as PHP does in exception messages and argument traces.

use std::fmt::Write;

use phera_value::{Value, float_to_string_precision14};

/// Traces render a case as `Color::Red` and other objects as `Object(Color)`.
pub(crate) fn write_trace_argument(text: &mut String, value: &Value, limit: usize) {
    match &*value.deref() {
        Value::Null => text.push_str("NULL"),
        Value::Int(value) => text.push_str(itoa::Buffer::new().format(*value)),
        Value::Array(_) => text.push_str("Array"),
        Value::Object(object)
            if object.class.is_enum()
                && let Some(name) = object
                    .get(&phera_value::ArrayKey::interned_str(b"name"))
                    .and_then(|value| value.str_ref().map(|s| s.to_string_lossy())) =>
        {
            let _ = write!(text, "{}::{name}", object.class.name());
        }
        Value::Object(object) => {
            let class = phera_value::class_display_name(object.class.name());
            let _ = write!(text, "Object({class})");
        }
        Value::Resource(resource) => {
            let _ = write!(text, "Resource id #{}", resource.id);
        }
        value => match value.as_str_bytes() {
            Some(bytes) => write_quoted(text, bytes, limit),
            None => text.push_str(&describe_with_limit(value, limit)),
        },
    }
}

/// PHP limits exception strings to fifteen source bytes before escaping them.
pub(crate) fn describe(value: &Value) -> String {
    describe_with_limit(value, 15)
}

/// Trace rendering honors the request setting while engine messages retain their own limit.
pub(crate) fn describe_with_limit(value: &Value, limit: usize) -> String {
    match &*value.deref() {
        Value::Null => "NULL".into(),
        Value::Boolean(value) => value.get().to_string(),
        Value::Int(value) => value.to_string(),
        Value::Double(value) => {
            let mut text = float_to_string_precision14(value.get());
            if value.get().is_finite() && !text.contains(['.', 'E']) {
                text.push_str(".0");
            }
            text
        }
        Value::InternedStr(value) => quoted_string(value.as_bytes(), limit),
        Value::String(value) => quoted_string(value.as_bytes(), limit),
        value => format!("of type {}", value.type_name()),
    }
}

/// Escape bytes before adding PHP's truncation marker, preserving embedded controls.
fn quoted_string(bytes: &[u8], limit: usize) -> String {
    let mut text = String::new();
    write_quoted(&mut text, bytes, limit);
    text
}

fn write_quoted(text: &mut String, bytes: &[u8], limit: usize) {
    text.push('\'');
    for byte in bytes.iter().take(limit) {
        match byte {
            b'\n' => text.push_str("\\n"),
            b'\r' => text.push_str("\\r"),
            b'\t' => text.push_str("\\t"),
            12 => text.push_str("\\f"),
            11 => text.push_str("\\v"),
            27 => text.push_str("\\e"),
            b'\\' => text.push_str("\\\\"),
            32..=126 => text.push(char::from(*byte)),
            byte => {
                let _ = write!(text, "\\x{byte:02X}");
            }
        }
    }
    if bytes.len() > limit {
        text.push_str("...");
    }
    text.push('\'');
}
