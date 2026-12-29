//! `array_slice([1, 2, 3, 4], 1, 2)` is `[2, 3]`; `array_reverse` too.

use phera_extension_api::{
    ArrayKey, FunctionEntry, InPlace, NativeEnv, NativeResult, Param, ParamType, PhpArray, Value,
    args,
};

use super::{IntegerKeys, append_copy};
use crate::arguments::required_array;
use crate::offsets::clamped_range;

/// These read their arguments where the caller put them.
pub(super) const IN_PLACE: &[InPlace] = &[
    ("array_slice", array_slice),
    ("array_reverse", array_reverse),
];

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

fn array_slice(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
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
    // With no holes, ordinals are physical offsets even when the first
    // integer key is nonzero. Build the result without synthesizing keys.
    if let Some((base, _)) = array.dense_slots() {
        let start = if preserve {
            base + range.start as i64
        } else {
            0
        };
        if let Some(result) = array.copy_dense_range(range.clone(), start) {
            return Ok(result);
        }
    }
    if range.is_empty() {
        return Ok(PhpArray::new());
    }
    let Some(position) = array.position_at(range.start) else {
        return Ok(PhpArray::new());
    };
    let entries = array.iter_from(position).take(range.len());
    // An integer-led slice with renumbered keys can start packed, even
    // when the source has holes or uses a map for sparse integer keys.
    if !preserve && array.key_bytes_at(position).is_none() {
        let mut result = array.with_capacity_like(range.len());
        for (key, value) in entries {
            append_copy(array, &mut result, key, value, IntegerKeys::Renumber)?;
        }
        return Ok(result);
    }

    // Slicing cannot repeat a key. Renumbering assigns consecutive keys
    // only to integers, so the string keys stay distinct as well. Write
    // the entries in order and build the lookup index just once.
    Ok(PhpArray::build_distinct(range.len(), |result| {
        let mut next = 0;
        for (mut key, value) in entries {
            if !preserve && matches!(key, ArrayKey::Int(_)) {
                key = ArrayKey::Int(next);
                next += 1;
            }
            result.push(key, array.copy_element(value));
        }
    }))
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

fn array_reverse(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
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
    if !preserve && let Some((_, slots)) = array.list_slots() {
        if slots.len() == array.len() {
            let values = slots
                .iter()
                .rev()
                .map(|slot| array.copy_element(slot.as_ref().expect("dense list")));
            return Ok(PhpArray::from_values(values, slots.len()));
        }
        let values = slots.iter().rev().flatten().map(|v| array.copy_element(v));
        return Ok(PhpArray::from_values(values, array.len()));
    }
    let keys = IntegerKeys::preserve_if(preserve);
    let mut result = array.with_capacity_like(array.len());
    for (key, value) in (0..array.end_position())
        .rev()
        .filter_map(|pos| array.entry_at(pos))
    {
        append_copy(array, &mut result, key, value, keys)?;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_keys_and_holes() {
        let mut input =
            PhpArray::from_indexed_values(-3, [0, 1, 2, 3, 4].into_iter().map(Value::Int)).unwrap();
        let kept = slice(&input, 1, Some(2), true).unwrap();
        assert_eq!(
            kept.keys().collect::<Vec<_>>(),
            [ArrayKey::Int(-2), ArrayKey::Int(-1)]
        );
        assert_eq!(kept.next_free_index(), Some(0));
        assert!(slice(&input, -3, None, false).unwrap().is_list());

        input.remove_int(-2);
        let reversed = reverse(&input, false).unwrap();
        assert!(reversed.is_list());
        assert_eq!(
            reversed.values().cloned().collect::<Vec<_>>(),
            [4, 3, 2, 0].map(Value::Int)
        );
        let kept = slice(&input, 1, Some(2), true).unwrap();
        assert_eq!(
            kept.keys().collect::<Vec<_>>(),
            [ArrayKey::Int(-1), ArrayKey::Int(0)]
        );
    }
}
