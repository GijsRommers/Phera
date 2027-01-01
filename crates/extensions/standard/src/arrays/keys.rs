//! Keys, values and lookups: `array_keys`, `in_array`, `array_search`,
//! `array_key_exists`, `array_first` and their relatives.

use phera_extension_api::{
    ArrayKey, Context, DependsOn, FunctionEntry, InPlace, LocalFuture, NativeEnv, NativeResult,
    Param, ParamType, PhpArray, PhpString, Registry, Value, args,
};

use super::search;
use crate::arguments::required_array;

/// These read their arguments where the caller put them.
pub(super) const IN_PLACE: &[InPlace] = &[("array_change_key_case", array_change_key_case)];

pub(super) const FUNCTIONS: &[FunctionEntry] = &[
    ARRAY_VALUES,
    ARRAY_KEYS,
    ARRAY_KEY_FIRST,
    ARRAY_KEY_LAST,
    ARRAY_FIRST,
    ARRAY_LAST,
    ARRAY_IS_LIST,
    search::IN_ARRAY,
    search::ARRAY_SEARCH,
    ARRAY_KEY_EXISTS,
    ARRAY_CHANGE_KEY_CASE,
    KEY_EXISTS,
];

pub(super) fn register_sync_selectors(registry: &mut Registry) {
    registry.register_sync_selector("array_keys", |slots| {
        matches!(slots, [Some(Value::Array(_))]).then_some(array_keys_unfiltered)
    });
}

/// `array_values(array $array): array`, the values as a list.
///
/// ```php
/// array_values(["a" => 1, 5 => 2]); // [1, 2]
/// ```
const ARRAY_VALUES: FunctionEntry = FunctionEntry::lean(
    "array_values",
    &[Param::new("array", ParamType::Array)],
    array_values,
)
.depends_on(DependsOn::Arguments);

fn array_values(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    Ok(Value::Array(
        phera_extension_api::value::PhpArray::values_list(required_array(arguments, 0)),
    ))
}

pub fn values(array: &PhpArray) -> PhpArray {
    PhpArray::from_values(array.copied_values(), array.len())
}

/// `array_keys(array $array, mixed $filter_value, bool $strict = false):
/// array`, the keys as a list, or only those whose value equals
/// `$filter_value` (with `==`, or `===` when strict).
///
/// ```php
/// array_keys(["a" => 1, "b" => "1", "c" => 2]);          // ["a", "b", "c"]
/// array_keys(["a" => 1, "b" => "1", "c" => 2], 1);       // ["a", "b"]
/// array_keys(["a" => 1, "b" => "1", "c" => 2], 1, true); // ["a"]
/// ```
const ARRAY_KEYS: FunctionEntry = FunctionEntry::asynchronous(
    "array_keys",
    &[
        Param::new("array", ParamType::Array),
        Param::new("filter_value", ParamType::Mixed).optional(),
        Param::new("strict", ParamType::Bool).optional(),
    ],
    array_keys,
)
.depends_on(DependsOn::Arguments);

fn array_keys(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(collect_keys(context, arguments))
}

fn array_keys_unfiltered(_: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let array = required_array(arguments, 0);
    if array.is_empty() {
        return Ok(Value::empty_array());
    }
    Ok(Value::from(keys(array)))
}

pub fn keys(array: &PhpArray) -> PhpArray {
    array.keys_list()
}

async fn collect_keys(context: &mut dyn Context, arguments: Vec<Value>) -> NativeResult {
    let arguments = &arguments;
    let Some(filter) = arguments.get(1) else {
        return array_keys_unfiltered(context, arguments);
    };
    let array = required_array(arguments, 0);
    let equality = search::Equality::new(filter, args::bool(arguments, 2).unwrap_or(false));
    let mut result = PhpArray::new();
    let mut start = 0;
    while let Some((slot, value)) = array.live_value(start) {
        if equality.equal(context, value).await? {
            result.push(Value::from(array.entry_at(slot).expect("live slot").0))?;
        }
        start = slot + 1;
    }
    Ok(Value::from(result))
}

/// `array_key_first(array $array): int|string|null`
///
/// ```php
/// array_key_first(["x" => 1, "y" => 2]); // "x"
/// array_key_first([]);                   // null
/// ```
const ARRAY_KEY_FIRST: FunctionEntry = FunctionEntry::lean(
    "array_key_first",
    &[Param::new("array", ParamType::Array)],
    array_key_first,
)
.depends_on(DependsOn::Arguments);

fn array_key_first(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let first = required_array(arguments, 0).first();
    Ok(first.map_or(Value::Null, |(key, _)| Value::from(key)))
}

/// `array_key_last(array $array): int|string|null`
const ARRAY_KEY_LAST: FunctionEntry = FunctionEntry::lean(
    "array_key_last",
    &[Param::new("array", ParamType::Array)],
    array_key_last,
)
.depends_on(DependsOn::Arguments);

fn array_key_last(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let last = required_array(arguments, 0).last();
    Ok(last.map_or(Value::Null, |(key, _)| Value::from(key)))
}

/// `array_first(array $array): mixed`, new in PHP 8.5; null for `[]`.
///
/// ```php
/// array_first(["x" => 1, "y" => 2]); // 1
/// ```
const ARRAY_FIRST: FunctionEntry = FunctionEntry::lean(
    "array_first",
    &[Param::new("array", ParamType::Array)],
    array_first,
)
.depends_on(DependsOn::Arguments);

fn array_first(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    match required_array(arguments, 0).first() {
        Some((_, value)) => Ok(value.try_deref()?.clone()),
        None => Ok(Value::Null),
    }
}

/// `array_last(array $array): mixed`, new in PHP 8.5; null for `[]`.
const ARRAY_LAST: FunctionEntry = FunctionEntry::lean(
    "array_last",
    &[Param::new("array", ParamType::Array)],
    array_last,
)
.depends_on(DependsOn::Arguments);

fn array_last(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    match required_array(arguments, 0).last() {
        Some((_, value)) => Ok(value.try_deref()?.clone()),
        None => Ok(Value::Null),
    }
}

/// `array_is_list(array $array): bool`, whether the keys are 0, 1, 2… in
/// order.
///
/// ```php
/// array_is_list([1, 2]);        // true
/// array_is_list([1 => 1, 0 => 2]); // false
/// ```
const ARRAY_IS_LIST: FunctionEntry = FunctionEntry::lean(
    "array_is_list",
    &[Param::new("array", ParamType::Array)],
    array_is_list,
)
.depends_on(DependsOn::Arguments);

fn array_is_list(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    Ok(Value::Bool(crate::frameless::array_is_list(
        required_array(arguments, 0),
    )))
}

/// `array_key_exists(string|int|float|bool|resource|null $key, array
/// $array): bool`, true also when the value is null, unlike `isset`.
///
/// The key is converted as in `$array[$key]`; a null key is the empty
/// string, which PHP 8.5 deprecates.
///
/// ```php
/// array_key_exists("a", ["a" => null]); // true
/// array_key_exists("1", [1 => "x"]);    // true
/// ```
const ARRAY_KEY_EXISTS: FunctionEntry = FunctionEntry::sync(
    "array_key_exists",
    &[
        Param::new("key", ParamType::Mixed),
        Param::new("array", ParamType::Array),
    ],
    array_key_exists,
)
.depends_on(DependsOn::Arguments);

/// `key_exists()`, another name for `array_key_exists()`.
const KEY_EXISTS: FunctionEntry = FunctionEntry::sync(
    "key_exists",
    &[
        Param::new("key", ParamType::Mixed),
        Param::new("array", ParamType::Array),
    ],
    array_key_exists,
)
.depends_on(DependsOn::Arguments);

fn array_key_exists(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let array = required_array(arguments, 1);
    contains(&arguments[0], array, context.diagnostics()).map(Value::Bool)
}

pub fn contains(
    key: &Value,
    array: &PhpArray,
    diagnostics: &mut dyn phera_extension_api::Diagnostics,
) -> Result<bool, phera_extension_api::NativeError> {
    let found = match key {
        Value::Int(i) => array.contains_int(*i),
        Value::InternedStr(s) => array.contains_interned(s),
        Value::String(s) => array.contains_str(s),
        Value::Null => {
            diagnostics.deprecated(
                "Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead"
                    .into(),
            );
            array.contains_interned(phera_extension_api::InternedStr::empty())
        }
        _ => {
            let key = ArrayKey::from_value_diag(key, diagnostics)?;
            array.contains_key(&key)
        }
    };
    Ok(found)
}

/// `array_change_key_case(array $array, int $case = CASE_LOWER): array`,
/// the array with its string keys in lower or upper case. Only the letters
/// a to z change (PHP 8.2 and later); integer keys stay as they are.
///
/// ```php
/// array_change_key_case(["Id" => 1, "NAME" => "x"]);             // ["id" => 1, "name" => "x"]
/// array_change_key_case(["Id" => 1, "ID" => 2], CASE_UPPER);     // ["ID" => 2]
/// ```
///
/// Two keys that become the same leave one entry, at the place of the
/// first and with the value of the last.
const ARRAY_CHANGE_KEY_CASE: FunctionEntry = FunctionEntry::lean(
    "array_change_key_case",
    &[
        Param::new("array", ParamType::Array),
        Param::new("case", ParamType::Int).optional(),
    ],
    array_change_key_case,
);

fn array_change_key_case(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    // CASE_LOWER is 0; PHP takes every other number as CASE_UPPER.
    let upper = args::int(arguments, 1).is_some_and(|case| case != 0);
    let mut result = PhpArray::new();
    let array = required_array(arguments, 0);
    for (key, value) in array.iter() {
        let key = match key {
            ArrayKey::Interned(name) if upper => {
                ArrayKey::String(PhpString::from(name.as_bytes().to_ascii_uppercase()))
            }
            ArrayKey::Interned(name) => {
                ArrayKey::String(PhpString::from(name.as_bytes().to_ascii_lowercase()))
            }
            ArrayKey::String(name) if upper => {
                ArrayKey::String(PhpString::from(name.as_bytes().to_ascii_uppercase()))
            }
            ArrayKey::String(name) => {
                ArrayKey::String(PhpString::from(name.as_bytes().to_ascii_lowercase()))
            }
            ArrayKey::Int(_) => key,
        };
        result.insert(key, array.copy_element(value));
    }
    Ok(Value::from(result))
}
