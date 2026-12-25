//! Sets of entries: `array_diff`, `array_intersect` and their `_key` and
//! `_assoc` forms, and `array_unique`. They keep the keys of the first
//! array and compare values as strings: `1`, `"1"` and `true` are equal.

use foldhash::{HashSet, HashSetExt};
use std::cmp::Ordering;

use phera_extension_api::Flag;
use phera_extension_api::{
    ArrayKey, Context, FunctionEntry, InPlace, LocalFuture, NativeEnv, NativeResult, Param,
    ParamType, PhpArray, Registry, Value, args, finish_now,
};

use super::ordering::SortFlags;
use super::zend_sort;
use crate::arguments::{required_array, stringify};
use crate::constants::SORT_STRING;

/// These read their arguments where the caller put them.
pub(super) const IN_PLACE: &[InPlace] = &[
    ("array_diff_key", array_diff_key),
    ("array_intersect_key", array_intersect_key),
];

pub(super) const FUNCTIONS: &[FunctionEntry] = &[
    ARRAY_DIFF,
    ARRAY_DIFF_KEY,
    ARRAY_DIFF_ASSOC,
    ARRAY_INTERSECT,
    ARRAY_INTERSECT_KEY,
    ARRAY_INTERSECT_ASSOC,
    ARRAY_UNIQUE,
];

/// `array_diff(array $array, array ...$arrays): array`, the entries whose
/// value is in none of the other arrays.
///
/// ```php
/// array_diff(["a" => 1, "b" => 2, "c" => 3], [2], ["3"]); // ["a" => 1]
/// ```
const ARRAY_DIFF: FunctionEntry = FunctionEntry::asynchronous(
    "array_diff",
    &[
        Param::new("array", ParamType::Array),
        Param::new("arrays", ParamType::Array).variadic(),
    ],
    array_diff,
);

/// Like php_array_diff, this converts each value to a string once and looks
/// it up, instead of comparing pairs; that decides which conversions (and
/// their warnings) happen.
fn array_diff(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        difference(context, &arguments)
            .await
            .map_err(|error| context.native_call_error("array_diff", &arguments, error))
    })
}

async fn difference(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let array = required_array(arguments, 0);
    if array.is_empty() {
        return Ok(arguments[0].clone());
    }
    // One value: PHP compares it with the others' values one by one, and
    // stops at the first that is equal.
    if let (1, Some(only)) = (array.len(), array.values().next()) {
        let only = stringify(context, only).await?;
        for other in other_arrays(arguments) {
            for value in other.values() {
                if only == stringify(context, value).await? {
                    return Ok(Value::from(PhpArray::new()));
                }
            }
        }
        return Ok(arguments[0].clone());
    }
    if arguments.len() == 1 {
        return Ok(arguments[0].clone());
    }
    let mut excluded = HashSet::new();
    for other in other_arrays(arguments) {
        for value in other.values() {
            excluded.insert(stringify(context, value).await?);
        }
    }
    if excluded.is_empty() {
        return Ok(arguments[0].clone());
    }
    let mut result = PhpArray::new();
    for (key, value) in array.iter() {
        if !excluded.contains(&stringify(context, value).await?) {
            result.insert(key, array.copy_element(value));
        }
    }
    Ok(Value::from(result))
}

/// The arrays after the first, which every set function compares with.
fn other_arrays(arguments: &[impl args::Slot]) -> impl Iterator<Item = &PhpArray> {
    (1..arguments.len()).map(|index| &**required_array(arguments, index))
}

/// `array_diff_key(array $array, array ...$arrays): array`, the entries
/// whose key is in none of the other arrays.
///
/// ```php
/// array_diff_key(["a" => 1, "b" => 2], ["a" => 9]); // ["b" => 2]
/// ```
const ARRAY_DIFF_KEY: FunctionEntry = FunctionEntry::lean(
    "array_diff_key",
    &[
        Param::new("array", ParamType::Array),
        Param::new("arrays", ParamType::Array).variadic(),
    ],
    array_diff_key,
);

fn array_diff_key(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    keep_keys(arguments, Keep::InNone)
}

/// `array_diff_assoc(array $array, array ...$arrays): array`, the entries
/// that no other array has with the same key and value.
///
/// ```php
/// array_diff_assoc(["a" => 1, "b" => 2], ["a" => "1", "b" => 3]); // ["b" => 2]
/// ```
const ARRAY_DIFF_ASSOC: FunctionEntry = FunctionEntry::asynchronous(
    "array_diff_assoc",
    &[
        Param::new("array", ParamType::Array),
        Param::new("arrays", ParamType::Array).variadic(),
    ],
    super::callback_sets::diff_associative_strings,
);

/// `array_intersect(array $array, array ...$arrays): array`, the entries
/// whose value is in every other array.
///
/// ```php
/// array_intersect(["a" => 1, "b" => 2], [2, 3]); // ["b" => 2]
/// ```
const ARRAY_INTERSECT: FunctionEntry = FunctionEntry::asynchronous(
    "array_intersect",
    &[
        Param::new("array", ParamType::Array),
        Param::new("arrays", ParamType::Array).variadic(),
    ],
    super::callback_sets::intersect_strings,
);

/// `array_intersect_key(array $array, array ...$arrays): array`, the
/// entries whose key is in every other array.
const ARRAY_INTERSECT_KEY: FunctionEntry = FunctionEntry::lean(
    "array_intersect_key",
    &[
        Param::new("array", ParamType::Array),
        Param::new("arrays", ParamType::Array).variadic(),
    ],
    array_intersect_key,
);

fn array_intersect_key(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    keep_keys(arguments, Keep::InAll)
}

/// `array_intersect_assoc(array $array, array ...$arrays): array`, the
/// entries that every other array has with the same key and value.
const ARRAY_INTERSECT_ASSOC: FunctionEntry = FunctionEntry::asynchronous(
    "array_intersect_assoc",
    &[
        Param::new("array", ParamType::Array),
        Param::new("arrays", ParamType::Array).variadic(),
    ],
    super::callback_sets::intersect_associative_strings,
);

/// Which entries of the first array a set function keeps.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Keep {
    /// Those found in none of the other arrays (`array_diff…`).
    InNone,
    /// Those found in all of them (`array_intersect…`).
    InAll,
}

fn keep_keys(arguments: &[impl args::Slot], keep: Keep) -> NativeResult {
    // With two dense integer ranges, intersection is one slice. So is
    // difference unless it removes an interior range.
    if arguments.len() == 2
        && let Some(a) = args::array(arguments, 0)
        && let Some(b) = args::array(arguments, 1)
        && let Some((base, slots)) = a.dense_slots()
        && let Some((other, right)) = b.dense_slots()
    {
        let len = slots.len();
        let start = (other - base).clamp(0, len as i64) as usize;
        let end = (other - base + right.len() as i64).clamp(0, len as i64) as usize;
        let range = match keep {
            Keep::InAll => Some(start..end),
            Keep::InNone if start == 0 => Some(end..len),
            Keep::InNone if end == len => Some(0..start),
            _ => None,
        };
        if let Some(range) = range
            && let Some(result) = a.copy_dense_range(range.clone(), base + range.start as i64)
        {
            return Ok(Value::from(result));
        }
    }
    let array = required_array(arguments, 0);
    let mut result = array.with_capacity_like(array.len().min(8));
    'entries: for (key, value) in array.iter() {
        for other in other_arrays(arguments) {
            if other.contains_key(&key) != (keep == Keep::InAll) {
                continue 'entries;
            }
        }
        result.insert(key, array.copy_element(value));
    }
    Ok(Value::from(result))
}

/// `array_unique(array $array, int $flags = SORT_STRING): array`, the
/// first entry of each value, with its key.
///
/// With `SORT_STRING`, values are compared as strings through a lookup;
/// with any other flag, PHP sorts and compares neighbours, which is why
/// that path goes through zend_sort too.
///
/// ```php
/// array_unique(["a" => 1, "b" => "1", "c" => 2]); // ["a" => 1, "c" => 2]
/// array_unique([4, "4", "3", 4, 3], SORT_REGULAR); // [0 => 4, 2 => "3"]
/// ```
const ARRAY_UNIQUE: FunctionEntry = FunctionEntry::asynchronous(
    "array_unique",
    &[
        Param::new("array", ParamType::Array),
        Param::new("flags", ParamType::Int).optional(),
    ],
    array_unique,
);

/// `array_unique` of an array that holds no object runs synchronously:
/// only an object's `__toString` or comparison can run PHP.
pub(super) fn register_sync_selectors(registry: &mut Registry) {
    registry.register_sync_selector("array_unique", |slots| {
        let (array, flags) = match slots {
            [Some(Value::Array(array))] => (array, SORT_STRING),
            [Some(Value::Array(array)), Some(Value::Int(flags))] => (array, *flags),
            _ => return None,
        };
        // `SORT_REGULAR` compares two arrays element by element, which can
        // reach an object inside them.
        let regular = matches!(SortFlags::from_flags(flags), SortFlags::Regular);
        array
            .values()
            .all(|value| match value {
                Value::Object(_) | Value::Reference(_) => false,
                Value::Array(_) => !regular,
                _ => true,
            })
            .then_some(array_unique_sync)
    });
    registry.register_quiet("array_unique", |_, slots| {
        let array = match slots {
            [Some(Value::Array(array))]
            | [Some(Value::Array(array)), Some(Value::Int(SORT_STRING))] => array,
            _ => return None,
        };
        if array.len() <= 1 {
            return Some(Value::Array(array.clone()));
        }
        let mut seen = HashSet::with_capacity(array.len());
        selected(array, |_, value| Some(seen.insert(string_key(value)?)))
    });
    registry.register_quiet("array_diff", |_, slots| plain_set(slots, Keep::InNone));
    registry.register_quiet("array_intersect", |_, slots| plain_set(slots, Keep::InAll));
    registry.register_quiet("array_diff_assoc", |_, slots| {
        plain_assoc(slots, Keep::InNone)
    });
    registry.register_quiet("array_intersect_assoc", |_, slots| {
        plain_assoc(slots, Keep::InAll)
    });
}

/// An integer and its canonical decimal spelling have the same string
/// representation. Array keys implement precisely this normalization, so
/// mixed inputs need neither temporary decimal strings nor a second pass.
fn string_key(value: &Value) -> Option<ArrayKey> {
    Some(match value {
        Value::Int(n) => ArrayKey::Int(*n),
        Value::InternedStr(s) => s.to_array_key(),
        Value::String(s) => ArrayKey::from_string(s.clone()),
        Value::Boolean(Flag::True) => ArrayKey::Int(1),
        Value::Boolean(Flag::False) | Value::Null => ArrayKey::interned(b""),
        _ => return None,
    })
}

/// The result is a fresh array. Only keys actually retained contribute to
/// the next append index. Declining here cannot repeat a conversion or warning.
fn selected(
    array: &PhpArray,
    mut keep: impl FnMut(&ArrayKey, &Value) -> Option<bool>,
) -> Option<Value> {
    if let Some((base, slots)) = array.dense_slots() {
        let mut result = PhpArray::with_capacity(slots.len());
        for (i, slot) in slots.iter().enumerate() {
            let key = base + i as i64;
            let value = slot.as_ref().expect("dense list");
            if keep(&ArrayKey::Int(key), value)? {
                result.insert_int(key, array.copy_element(value));
            }
        }
        return Some(Value::from(result));
    }
    let mut result = array.with_capacity_like(array.len());
    for (key, value) in array.iter() {
        if keep(&key, value)? {
            result.insert(key, array.copy_element(value));
        }
    }
    Some(Value::from(result))
}

fn plain_set(slots: &[Option<Value>], keep: Keep) -> Option<Value> {
    let [Some(Value::Array(first)), Some(Value::Array(other))] = slots else {
        return None;
    };
    if first.len() <= 1 || other.is_empty() {
        return None;
    }
    let mut values = HashSet::with_capacity(other.len());
    for value in other.values() {
        values.insert(string_key(value)?);
    }
    if keep == Keep::InNone {
        return selected(first, |_, v| Some(!values.contains(&string_key(v)?)));
    }
    // Intersection starts with a copy and unsets rejected entries. Its
    // cursor and next free key therefore come from the original array.
    let mut result = (**first).clone();
    for (key, value) in first.iter() {
        let value = value.try_deref().ok()?;
        if !values.contains(&string_key(&value)?) {
            result.remove(&key);
        }
    }
    Some(Value::from(result))
}

fn plain_assoc(slots: &[Option<Value>], keep: Keep) -> Option<Value> {
    let [Some(Value::Array(first)), Some(Value::Array(other))] = slots else {
        return None;
    };
    selected(first, |key, value| {
        let equal = match other.get(key) {
            Some(other) => string_key(value)? == string_key(other)?,
            None => false,
        };
        Some(equal == (keep == Keep::InAll))
    })
}

/// The general body, which without objects never waits, so that its first
/// poll finishes it (as [`zend_sort::order`] finishes a sort).
fn array_unique_sync(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let result = finish_now(unique(context, arguments));
    result.map_err(|error| context.native_call_error("array_unique", arguments, error))
}

fn array_unique(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        unique(context, &arguments)
            .await
            .map_err(|error| context.native_call_error("array_unique", &arguments, error))
    })
}

async fn unique(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let flags = args::int(arguments, 1).unwrap_or(SORT_STRING);
    let array = required_array(arguments, 0);
    if array.len() <= 1 {
        return Ok(arguments[0].clone());
    }
    if flags == SORT_STRING {
        let mut seen = HashSet::new();
        let mut result = PhpArray::new();
        for (key, value) in array.iter() {
            if seen.insert(stringify(context, value).await?) {
                result.insert(key, array.copy_element(value));
            }
        }
        return Ok(Value::from(result));
    }
    let flags = SortFlags::from_flags(flags);
    let entries: Vec<_> = array.iter().collect();
    let order = zend_sort::order_async(entries.len(), async |left, right| {
        flags
            .compare_unstable(context, entries[left].1, entries[right].1)
            .await
    })
    .await?;
    // Walk the sorted entries; of a run of equal values, the one that came
    // first in the array stays.
    let mut result = (**array).clone();
    let mut kept: Option<usize> = None;
    for index in order {
        if let Some(last) = kept
            && flags
                .compare_unstable(context, entries[last].1, entries[index].1)
                .await?
                == Ordering::Equal
        {
            if last > index {
                result.remove(&entries[last].0);
                kept = Some(index);
            } else {
                result.remove(&entries[index].0);
            }
            continue;
        }
        kept = Some(index);
    }
    Ok(Value::from(result))
}
