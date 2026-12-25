//! `array_filter` and `array_reduce`.

use phera_extension_api::value::{cast_to_bool, to_bool};
use phera_extension_api::{
    Context, FunctionEntry, LocalFuture, NativeResult, Param, ParamType, PhpArray, Registry, Value,
    args,
};

use super::callback::{check_callback, check_callback_or_null};
use crate::arguments::required_array;
use crate::constants::{ARRAY_FILTER_USE_BOTH, ARRAY_FILTER_USE_KEY};

pub(super) const FUNCTIONS: &[FunctionEntry] = &[ARRAY_FILTER, ARRAY_REDUCE];

pub(super) fn register_sync_selectors(registry: &mut Registry) {
    registry.register_sync_selector("array_filter", |slots| match slots {
        [Some(Value::Array(_))]
        | [Some(Value::Array(_)), Some(Value::Null)]
        | [
            Some(Value::Array(_)),
            Some(Value::Null),
            Some(Value::Int(_)),
        ] => Some(array_filter_truthy),
        _ => None,
    });
    registry.register_quiet("array_filter", |_, slots| match slots {
        [Some(Value::Array(array))] | [Some(Value::Array(array)), Some(Value::Null)] => {
            filter_plain(array)
        }
        _ => None,
    });
}

/// The truthy entries of an array whose values say so by themselves:
/// `None` when one is an object, a reference or NAN, which warns.
fn filter_plain(array: &PhpArray) -> Option<Value> {
    let mut result = array.with_capacity_like(array.len().min(8));
    for (key, value) in array.iter() {
        match value {
            Value::Object(_) | Value::Reference(_) => return None,
            Value::Double(number) if number.get().is_nan() => return None,
            value if to_bool(value) => {
                result.insert(key, value.clone());
            }
            _ => {}
        }
    }
    Some(Value::from(result))
}

fn array_filter_truthy(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let array = required_array(arguments, 0);
    if array.is_empty() {
        return Ok(Value::empty_array());
    }
    let mut result = PhpArray::new();
    for (key, value) in array.iter() {
        if cast_to_bool(&value.deref(), context.diagnostics()) {
            result.insert(key, value.clone());
        }
    }
    Ok(Value::from(result))
}

/// `array_filter(array $array, ?callable $callback = null, int $mode = 0):
/// array`, the entries the callback accepts, keys kept. Without a callback,
/// the entries whose value is truthy.
///
/// The callback gets the value, the key (`ARRAY_FILTER_USE_KEY`) or both
/// (`ARRAY_FILTER_USE_BOTH`).
///
/// ```php
/// array_filter([0, 2, null, "a"]);                       // [1 => 2, 3 => "a"]
/// array_filter(["a" => 1, "b" => 2], fn($k) => $k != "a", ARRAY_FILTER_USE_KEY); // ["b" => 2]
/// ```
const ARRAY_FILTER: FunctionEntry = FunctionEntry::asynchronous(
    "array_filter",
    &[
        Param::new("array", ParamType::Array),
        Param::new("callback", ParamType::Callable)
            .nullable()
            .optional(),
        Param::new("mode", ParamType::Int).optional(),
    ],
    array_filter,
);

fn array_filter(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let callback = args::value(&arguments, 1);
        check_callback_or_null("array_filter", callback)?;
        let mode = args::int(&arguments, 2).unwrap_or_default();
        let array = required_array(&arguments, 0);
        if array.is_empty() {
            return Ok(Value::empty_array());
        }
        let mut result = PhpArray::new();
        for (key, value) in array.iter() {
            let verdict = if callback.is_null() {
                value.deref().clone()
            } else {
                let parameters = match mode {
                    ARRAY_FILTER_USE_BOTH => vec![value.clone(), Value::from(key.clone())],
                    ARRAY_FILTER_USE_KEY => vec![Value::from(key.clone())],
                    _ => vec![value.clone()],
                };
                context.call(callback, parameters).await?
            };
            if cast_to_bool(&verdict, context.diagnostics()) {
                result.insert(key, value.clone());
            }
        }
        Ok(Value::from(result))
    })
}

/// `array_reduce(array $array, callable $callback, mixed $initial = null):
/// mixed`, folding the values into one with `$callback($carry, $value)`.
///
/// ```php
/// array_reduce([1, 2, 3], fn($carry, $value) => $carry + $value, 10); // 16
/// ```
const ARRAY_REDUCE: FunctionEntry = FunctionEntry::asynchronous(
    "array_reduce",
    &[
        Param::new("array", ParamType::Array),
        Param::new("callback", ParamType::Callable),
        Param::new("initial", ParamType::Mixed).optional(),
    ],
    array_reduce,
);

fn array_reduce(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let callback = &arguments[1];
        check_callback("array_reduce", callback)?;
        let mut carry = args::value(&arguments, 2).clone();
        for value in required_array(&arguments, 0).values() {
            let next = context.call(callback, vec![carry, value.clone()]).await?;
            carry = next.deref().clone();
        }
        Ok(carry)
    })
}
