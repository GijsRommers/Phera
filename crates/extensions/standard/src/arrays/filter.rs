//! `array_filter` and `array_reduce`.

use phera_extension_api::value::{DistinctEntries, Shared, cast_to_bool, to_bool};
use phera_extension_api::{
    Context, DependsOn, FunctionEntry, LocalFuture, NativeResult, Param, ParamType, PhpArray,
    Registry, Value, args,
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
fn filter_plain(array: &Shared<PhpArray>) -> Option<Value> {
    if array.is_empty() {
        return Some(Value::empty_array());
    }

    // A fresh result starts at its first entry and appends after its
    // last integer key. Do not inherit a moved pointer or an unset tail.
    if let Some((0, slots)) = array.dense_slots() {
        let mut rest = slots.iter();
        let mut prefix = slots.len();
        while let Some(slot) = rest.next() {
            if !plain_truth(slot.as_ref()?)? {
                prefix = slots.len() - rest.len() - 1;
                break;
            }
        }
        if prefix == slots.len()
            && array.pointer_position() == 0
            && array.next_free_index() == Some(prefix as i64)
        {
            return Some(Value::Array(array.clone()));
        }
        // If only a suffix was removed, the result is still packed.
        // Never skip an element whose truth test may need diagnostics.
        if rest.all(|slot| slot.as_ref().and_then(plain_truth) == Some(false)) {
            return array.copy_dense_range(0..prefix, 0).map(Value::from);
        }
    } else if array.pointer_position() == 0
        && array.end_position() == array.len()
        && array.next_free_index().is_none()
        && array.values().all(|value| plain_truth(value) == Some(true))
    {
        return Some(Value::Array(array.clone()));
    }

    // Filtering preserves unique keys. Build the index once, after we
    // know how many entries survived and whether they still form a list.
    let mut result =
        DistinctEntries::with_capacity(array.len().min(DistinctEntries::SMALL_MAP_CAPACITY));
    for (key, value) in array.iter() {
        if plain_truth(value)? {
            result.push(key, value.clone());
        }
    }
    Some(Value::from(result.into_array()))
}

fn plain_truth(value: &Value) -> Option<bool> {
    match value {
        Value::Object(_) | Value::Reference(_) => None,
        Value::Double(number) if number.get().is_nan() => None,
        _ => Some(to_bool(value)),
    }
}

fn array_filter_truthy(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let array = required_array(arguments, 0);
    if array.is_empty() {
        return Ok(Value::empty_array());
    }
    let mut result = PhpArray::new();
    for (key, value) in array.iter() {
        if cast_to_bool(&value.deref(), context.diagnostics()) {
            result.insert(key, array.copy_element(value));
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
)
.depends_on(DependsOn::Arguments);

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
                let argument = || PhpArray::raw_element(value);
                let parameters = match mode {
                    ARRAY_FILTER_USE_BOTH => vec![argument(), Value::from(key.clone())],
                    ARRAY_FILTER_USE_KEY => vec![Value::from(key.clone())],
                    _ => vec![argument()],
                };
                context.call(callback, parameters).await?
            };
            if cast_to_bool(&verdict, context.diagnostics()) {
                result.insert(key, array.copy_element(value));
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
)
.depends_on(DependsOn::Arguments);

fn array_reduce(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let callback = &arguments[1];
        check_callback("array_reduce", callback)?;
        let mut carry = args::value(&arguments, 2).clone();
        for value in required_array(&arguments, 0).values() {
            let next = context
                .call(callback, vec![carry, PhpArray::raw_element(value)])
                .await?;
            carry = next.deref().clone();
        }
        Ok(carry)
    })
}
