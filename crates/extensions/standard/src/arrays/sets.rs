//! Sets of entries: `array_diff`, `array_intersect` and their `_key` and
//! `_assoc` forms, and `array_unique`. They keep the keys of the first
//! array and compare values as strings: `1`, `"1"` and `true` are equal.

use foldhash::{HashSet, HashSetExt};
use std::cmp::Ordering;

use phera_extension_api::Flag;
use phera_extension_api::value::{DistinctEntries, KeyRef, is_numeric};
use phera_extension_api::{
    ArrayKey, Context, DependsOn, FunctionEntry, InPlace, LocalFuture, NativeEnv, NativeResult,
    Param, ParamType, PhpArray, Registry, Value, args, finish_now,
};

use super::ordering::SortFlags;
use super::zend_sort;
use crate::arguments::{required_array, stringify};
use crate::constants::{SORT_REGULAR, SORT_STRING};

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
    let array = required_array(arguments, 0);
    let result = if arguments.len() == 2 {
        keep_keys_pair(array, required_array(arguments, 1), keep)
    } else {
        let in_all = keep == Keep::InAll;
        select_keys(array, |key| {
            other_arrays(arguments).all(|other| other.contains_key(key) == in_all)
        })
    };
    Ok(Value::from(result))
}

// Share the two-array path across both argument slot types.
#[inline(never)]
fn keep_keys_pair(a: &PhpArray, b: &PhpArray, keep: Keep) -> PhpArray {
    // With two dense integer ranges, intersection is one slice. So is
    // difference unless it removes an interior range.
    if let Some((base, slots)) = a.dense_slots()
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
            return result;
        }
    }
    let in_all = keep == Keep::InAll;
    if in_all && b.is_empty() {
        return PhpArray::new();
    }
    select_keys(a, |key| b.contains_key(key) == in_all)
}

// The first array's keys are distinct and in PHP iteration order. Build the
// index once, and only if enough entries survive to need one. Start small
// because a large input can still yield an empty result.
fn select_keys(array: &PhpArray, keep: impl Fn(&ArrayKey) -> bool) -> PhpArray {
    let mut result =
        DistinctEntries::with_capacity(array.len().min(DistinctEntries::SMALL_MAP_CAPACITY));
    if array.list_slots().is_some() {
        for (key, value) in array.iter() {
            if keep(&key) {
                result.push(key, array.copy_element(value));
            }
        }
    } else {
        // Borrow string keys until all comparisons succeed.
        let mut position = 0;
        while let Some((key, value)) = array.map_slot(position) {
            if let Some(value) = value
                && keep(key)
            {
                result.push(key.clone(), array.copy_element(value));
            }
            position += 1;
        }
    }
    result.into_array()
}

/// `array_unique(array $array, int $flags = SORT_STRING): array`, the
/// first entry of each value, with its key.
///
/// `SORT_STRING` uses string keys. For other flags PHP sorts and compares
/// neighbours. We can skip that sort when regular comparison is known to
/// be exact integer or byte equality.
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
)
.depends_on(DependsOn::Arguments);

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
        let mut seen = ScalarSet::new(array);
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

/// Canonical decimal strings and integers stringify identically. Borrow all
/// other strings, including binary strings, for the duration of the quiet call.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StringKey<'a> {
    Int(i64),
    Bytes(&'a [u8]),
}

#[inline(always)]
fn string_key(value: &Value) -> Option<StringKey<'_>> {
    Some(match value {
        Value::Int(n) => StringKey::Int(*n),
        Value::InternedStr(_) | Value::String(_) => match KeyRef::of(value)?.as_int() {
            Some(n) => StringKey::Int(n),
            None => StringKey::Bytes(value.as_str_bytes()?),
        },
        Value::Boolean(Flag::True) => StringKey::Int(1),
        Value::Boolean(Flag::False) | Value::Null => StringKey::Bytes(b""),
        _ => return None,
    })
}

/// Keep a 256-ID window around the first integer in four words. Wrapping
/// subtraction is one-to-one even at PHP_INT_MIN and PHP_INT_MAX. Sparse
/// integers and borrowed strings use separate, untagged sets.
struct ScalarSet<'a> {
    base: i64,
    bits: [u64; 4],
    capacity: usize,
    numbers: HashSet<i64>,
    strings: HashSet<&'a [u8]>,
}

impl<'a> ScalarSet<'a> {
    fn new(array: &PhpArray) -> Self {
        let first = array.values().next().and_then(string_key);
        let base = match first {
            Some(StringKey::Int(n)) => n.wrapping_sub(64),
            _ => 0,
        };
        let strings = match first {
            Some(StringKey::Bytes(_)) => HashSet::with_capacity(array.len()),
            _ => HashSet::new(),
        };
        Self {
            base,
            bits: [0; 4],
            capacity: array.len(),
            numbers: HashSet::new(),
            strings,
        }
    }

    #[inline(always)]
    fn insert(&mut self, key: StringKey<'a>) -> bool {
        let n = match key {
            StringKey::Bytes(bytes) => return self.strings.insert(bytes),
            StringKey::Int(n) => n,
        };
        let delta = n.wrapping_sub(self.base) as u64;
        if delta >= 256 {
            if self.numbers.is_empty() {
                self.numbers.reserve(self.capacity);
            }
            return self.numbers.insert(n);
        }
        let word = &mut self.bits[delta as usize / 64];
        let bit = 1 << (delta % 64);
        let fresh = *word & bit == 0;
        *word |= bit;
        fresh
    }

    #[inline(always)]
    fn contains(&self, key: StringKey<'_>) -> bool {
        let n = match key {
            StringKey::Bytes(bytes) => return self.strings.contains(bytes),
            StringKey::Int(n) => n,
        };
        let delta = n.wrapping_sub(self.base) as u64;
        if delta >= 256 {
            return self.numbers.contains(&n);
        }
        self.bits[delta as usize / 64] & (1 << (delta % 64)) != 0
    }

    fn extend(&mut self, array: &'a PhpArray) -> Option<()> {
        for value in array.values() {
            self.insert(string_key(value)?);
        }
        Some(())
    }
}

/// The result is a fresh array. Only keys actually retained contribute to
/// the next append index. Declining here cannot repeat a conversion or warning.
fn selected<'a>(
    array: &'a PhpArray,
    mut keep: impl FnMut(&ArrayKey, &'a Value) -> Option<bool>,
) -> Option<Value> {
    if let Some((base, slots)) = array.dense_slots() {
        // A single retained run can be copied directly, without allocating
        // space for rejected entries or inserting each retained key.
        let mut run = 0..0;
        let mut result = None;
        for (i, slot) in slots.iter().enumerate() {
            let key = base + i as i64;
            let value = slot.as_ref().expect("dense list");
            if !keep(&ArrayKey::Int(key), value)? {
                continue;
            }
            if run.is_empty() {
                run = i..i + 1;
            } else if i == run.end {
                run.end += 1;
            } else {
                if result.is_none() {
                    result = Some(array.copy_dense_range(run.clone(), base + run.start as i64)?);
                }
                result.as_mut()?.insert_int(key, array.copy_element(value));
            }
        }
        return Some(Value::from(match result {
            Some(result) => result,
            None => array.copy_dense_range(run.clone(), base + run.start as i64)?,
        }));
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
    let [
        Some(Value::Array(first)),
        Some(Value::Array(other)),
        rest @ ..,
    ] = slots
    else {
        return None;
    };
    if first.len() <= 1 {
        return None;
    }
    let mut values = ScalarSet::new(other);
    values.extend(other)?;
    if keep == Keep::InNone {
        let mut empty = other.is_empty();
        for arg in rest {
            let Some(Value::Array(array)) = arg else {
                return None;
            };
            values.extend(array)?;
            empty &= array.is_empty();
        }
        if empty {
            return Some(Value::Array(first.clone()));
        }
        return selected(first, |_, v| Some(!values.contains(string_key(v)?)));
    }

    // Intersection starts with a copy and unsets rejected entries. Its
    // cursor and next free key therefore come from the original array.
    // Reuse the surviving rows for each input, with only one set live.
    let mut result = (**first).clone();
    intersect(&mut result, &values)?;
    for arg in rest {
        let Some(Value::Array(array)) = arg else {
            return None;
        };
        values = ScalarSet::new(array);
        values.extend(array)?;
        intersect(&mut result, &values)?;
    }
    Some(Value::from(result))
}

fn intersect(result: &mut PhpArray, values: &ScalarSet<'_>) -> Option<()> {
    if result.is_empty() {
        return Some(());
    }
    let mut start = 0;
    while let Some((slot, value)) = result.live_value(start) {
        let keep = {
            let value = value.try_deref().ok()?;
            values.contains(string_key(&value)?)
        };
        if !keep {
            let (key, _) = result.entry_at(slot)?;
            result.remove(&key);
        }
        start = slot + 1;
    }
    Some(())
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

/// Regular comparison is exact within either of these two domains. Even
/// one numeric string or mixed value can change how PHP orders the whole
/// array, so check every value before constructing the result.
fn unique_regular_scalars(array: &PhpArray) -> Option<PhpArray> {
    let homogeneous = match array.values().next()? {
        Value::Int(_) => array.values().all(|value| matches!(value, Value::Int(_))),
        _ => array
            .values()
            .all(|value| value.as_str_bytes().is_some_and(|s| !is_numeric(s))),
    };
    if !homogeneous {
        return None;
    }

    // Unlike SORT_STRING, PHP deletes duplicates from a copy, preserving
    // the cursor and the append index even when the last key is removed.
    let mut result = array.clone();
    let mut seen = ScalarSet::new(array);
    for (key, value) in array.iter() {
        if !seen.insert(string_key(value)?) {
            result.remove(&key);
        }
    }
    Some(result)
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
    if flags == SORT_REGULAR
        && let Some(result) = unique_regular_scalars(array)
    {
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
