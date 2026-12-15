//! `array_slice([1, 2, 3, 4], 1, 2)` is `[2, 3]`; `array_reverse` too.

use phera_extension_api::{
    FunctionEntry, NativeEnv, NativeResult, Param, ParamType, PhpArray, Value, args,
};

use super::{IntegerKeys, append_entry};
use crate::arguments::required_array;
use crate::offsets::clamped_range;

pub(super) const FUNCTIONS: &[FunctionEntry] = &[ARRAY_SLICE, ARRAY_REVERSE];

/// `array_slice(array $array, int $offset, ?int $length = null, bool
/// $preserve_keys = false): array`
///
/// Offset and length count entries, not keys, and are clamped as in
/// `substr`. Integer keys are renumbered unless `$preserve_keys`; string
/// keys always stay.
///
/// ```php
/// array_slice([1, 2, 3, 4], 1, 2);              // [2, 3]
/// array_slice([1, 2, 3, 4], -2, null, true);    // [2 => 3, 3 => 4]
/// array_slice(["a" => 1, 5 => 2], 0);           // ["a" => 1, 0 => 2]
/// ```
const ARRAY_SLICE: FunctionEntry = FunctionEntry::lean(
    "array_slice",
    &[
        Param::new("array", ParamType::Array),
        Param::new("offset", ParamType::Int),
        Param::new("length", ParamType::Int).nullable().optional(),
        Param::new("preserve_keys", ParamType::Bool).optional(),
    ],
    array_slice,
);

fn array_slice(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    slice(
        required_array(arguments, 0),
        args::int(arguments, 1).unwrap_or_default(),
        args::int(arguments, 2),
        args::bool(arguments, 3).unwrap_or(false),
    )
    .map(Value::from)
}

pub fn slice(
    array: &PhpArray,
    offset: i64,
    length: Option<i64>,
    preserve: bool,
) -> Result<PhpArray, phera_extension_api::NativeError> {
    let range = clamped_range(array.len(), offset, length);
    let keys = IntegerKeys::preserve_if(preserve);
    let mut result = PhpArray::with_capacity(range.len());
    if !range.is_empty()
        && let Some(position) = array.position_at(range.start)
    {
        for (key, value) in array.iter_from(position).take(range.len()) {
            append_entry(&mut result, key, value, keys)?;
        }
    }
    Ok(result)
}

/// `array_reverse(array $array, bool $preserve_keys = false): array`
///
/// ```php
/// array_reverse([1, 2, "x" => 3]);       // ["x" => 3, 0 => 2, 1 => 1]
/// array_reverse([1, 2], true);           // [1 => 2, 0 => 1]
/// ```
const ARRAY_REVERSE: FunctionEntry = FunctionEntry::lean(
    "array_reverse",
    &[
        Param::new("array", ParamType::Array),
        Param::new("preserve_keys", ParamType::Bool).optional(),
    ],
    array_reverse,
);

fn array_reverse(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    reverse(
        required_array(arguments, 0),
        args::bool(arguments, 1).unwrap_or(false),
    )
    .map(Value::from)
}

pub fn reverse(
    array: &PhpArray,
    preserve: bool,
) -> Result<PhpArray, phera_extension_api::NativeError> {
    let keys = IntegerKeys::preserve_if(preserve);
    let mut result = PhpArray::with_capacity(array.len());
    for (key, value) in (0..array.end_position())
        .rev()
        .filter_map(|pos| array.entry_at(pos))
    {
        append_entry(&mut result, key, value, keys)?;
    }
    Ok(result)
}
