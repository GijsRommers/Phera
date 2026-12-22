//! Register PHP SAX callbacks while the parser is idle.
//!
//! ```php
//! xml_set_character_data_handler($parser, [$feed, 'text']);
//! ```

use phera_extension_api::Flag;
use phera_extension_api::{Context, NativeError, NativeResult, Value, args};

use crate::bindings::{State, receiver};
use crate::events::Handler;

pub fn elements(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let (_, state) = receiver(arguments)?;
    let function = "xml_set_element_handler";
    let start = classify(context, arguments, 1, function, "start_handler");
    let end = classify(context, arguments, 2, function, "end_handler");
    // PHP checks both types before it looks up either method name.
    if matches!(start, Callback::Invalid) {
        return Err(wrong_type(function, 1, "start_handler"));
    }
    if matches!(end, Callback::Invalid) {
        return Err(wrong_type(function, 2, "end_handler"));
    }
    if [&start, &end]
        .iter()
        .any(|callback| matches!(callback, Callback::Name { .. }))
    {
        deprecate_name(context, function);
    }
    let start = resolve(start, function, 1, "start_handler")?;
    let end = resolve(end, function, 2, "end_handler")?;
    set(&state, Handler::Start, start)?;
    set(&state, Handler::End, end)?;
    Ok(Value::Bool(true))
}

pub fn register(
    context: &mut dyn Context,
    arguments: &[Value],
    which: Handler,
    function: &str,
) -> NativeResult {
    let (_, state) = receiver(arguments)?;
    let callback = classify(context, arguments, 1, function, "handler");
    if matches!(callback, Callback::Name { .. }) {
        deprecate_name(context, function);
    }
    let callback = resolve(callback, function, 1, "handler")?;
    set(&state, which, callback)?;
    Ok(Value::Bool(true))
}

/// What PHP's argument parser makes of a handler argument.
enum Callback {
    /// A callable, or null to remove the handler.
    Set(Option<Value>),
    /// A method name to look up on the object from `xml_set_object()`.
    Name {
        empty: bool,
    },
    Invalid,
}

fn classify(
    context: &mut dyn Context,
    arguments: &[Value],
    index: usize,
    function: &str,
    parameter: &str,
) -> Callback {
    let value = args::value(arguments, index);
    match value {
        Value::Null => return Callback::Set(None),
        Value::Boolean(_) | Value::Int(_) | Value::Double(_) if !context.strict_types() => {
            return Callback::Name {
                empty: matches!(value, Value::Boolean(Flag::False)),
            };
        }
        Value::InternedStr(_) | Value::String(_) | Value::Array(_) | Value::Object(_) => {}
        _ => return Callback::Invalid,
    }
    if context
        .validate_callback(function, index + 1, parameter, value)
        .is_ok()
    {
        return Callback::Set(Some(value.clone()));
    }
    value
        .as_str_bytes()
        .map_or(Callback::Invalid, |name| Callback::Name {
            empty: name.is_empty(),
        })
}

fn resolve(
    callback: Callback,
    function: &str,
    index: usize,
    parameter: &str,
) -> Result<Option<Value>, NativeError> {
    match callback {
        Callback::Set(callback) => Ok(callback),
        Callback::Name { empty: true } => Ok(None),
        Callback::Name { empty: false } => Err(NativeError::value_error(format!(
            "{function}(): Argument #{} (${parameter}) an object must be set \
            via xml_set_object() to be able to lookup method",
            index + 1,
        ))),
        Callback::Invalid => Err(wrong_type(function, index, parameter)),
    }
}

fn deprecate_name(context: &mut dyn Context, function: &str) {
    context.deprecated(format!(
        "{function}(): Passing non-callable strings is deprecated since 8.4"
    ));
}

fn wrong_type(function: &str, index: usize, parameter: &str) -> NativeError {
    NativeError::type_error(format!(
        "{function}(): Argument #{} (${parameter}) must be of type callable|string|null",
        index + 1,
    ))
}

fn set(state: &State, which: Handler, callback: Option<Value>) -> Result<(), NativeError> {
    if state.parsing.get() {
        return Err(NativeError::error("Cannot change handlers while parsing"));
    }
    let mut handlers = state.handlers.borrow_mut();
    if let Some(callback) = callback {
        handlers.insert(which, callback);
    } else {
        handlers.remove(&which);
    }
    Ok(())
}
