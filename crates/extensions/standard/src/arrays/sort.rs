//! Sorting in place: `sort`, `rsort`, `asort`, `arsort`, `ksort`, `krsort`,
//! `natsort` and `natcasesort`.
//!
//! Use PHP's own algorithm ([`super::zend_sort`]) whenever comparisons
//! are observable. Entries that compare equal retain their order even
//! when sorting in reverse.

use phera_extension_api::value::Shared;
use std::cmp::Ordering;

use phera_extension_api::value::compare_after_error;
use phera_extension_api::{
    ArrayKey, Context, Diagnostics, FunctionEntry, LocalFuture, MethodEnv, NativeError,
    NativeResult, Param, ParamType, PhpArray, Registry, Value, args,
};
use smallvec::SmallVec;

use super::ordering::SortFlags;
use super::{IntegerKeys, zend_sort};

pub(super) const FUNCTIONS: &[FunctionEntry] = &[
    SORT,
    RSORT,
    ASORT,
    ARSORT,
    KSORT,
    KRSORT,
    NATSORT,
    NATCASESORT,
];

/// What one of the sort functions sorts, and how.
#[derive(Clone, Copy)]
struct Sort {
    by: SortBy,
    reverse: bool,
    keys: IntegerKeys,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SortBy {
    Values,
    Keys,
}

/// `sort(array &$array, int $flags = SORT_REGULAR): true`, the values in
/// ascending order, numbered from 0.
///
/// ```php
/// $a = [3, "10", 2];
/// sort($a);              // $a is [2, 3, "10"]
/// sort($a, SORT_STRING); // $a is ["10", 2, 3]
/// ```
const SORT: FunctionEntry = FunctionEntry::asynchronous(
    "sort",
    &[
        Param::new("array", ParamType::Array).by_ref().separated(),
        Param::new("flags", ParamType::Int).optional(),
    ],
    sort,
);

fn sort(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    let sort = Sort {
        by: SortBy::Values,
        reverse: false,
        keys: IntegerKeys::Renumber,
    };
    let flags = flags_argument(&arguments);
    Box::pin(sort_array(context, arguments, sort, flags))
}

/// `rsort()`, `sort()` in descending order.
const RSORT: FunctionEntry = FunctionEntry::asynchronous(
    "rsort",
    &[
        Param::new("array", ParamType::Array).by_ref().separated(),
        Param::new("flags", ParamType::Int).optional(),
    ],
    rsort,
);

fn rsort(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    let sort = Sort {
        by: SortBy::Values,
        reverse: true,
        keys: IntegerKeys::Renumber,
    };
    let flags = flags_argument(&arguments);
    Box::pin(sort_array(context, arguments, sort, flags))
}

/// `asort()`, `sort()` keeping each value's key.
///
/// ```php
/// $a = ["x" => 3, "y" => 1];
/// asort($a); // $a is ["y" => 1, "x" => 3]
/// ```
const ASORT: FunctionEntry = FunctionEntry::asynchronous(
    "asort",
    &[
        Param::new("array", ParamType::Array).by_ref().separated(),
        Param::new("flags", ParamType::Int).optional(),
    ],
    asort,
);

fn asort(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    let sort = Sort {
        by: SortBy::Values,
        reverse: false,
        keys: IntegerKeys::Preserve,
    };
    let flags = flags_argument(&arguments);
    Box::pin(sort_array(context, arguments, sort, flags))
}

/// `arsort()`, `asort()` in descending order.
const ARSORT: FunctionEntry = FunctionEntry::asynchronous(
    "arsort",
    &[
        Param::new("array", ParamType::Array).by_ref().separated(),
        Param::new("flags", ParamType::Int).optional(),
    ],
    arsort,
);

fn arsort(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    let sort = Sort {
        by: SortBy::Values,
        reverse: true,
        keys: IntegerKeys::Preserve,
    };
    let flags = flags_argument(&arguments);
    Box::pin(sort_array(context, arguments, sort, flags))
}

/// `ksort(array &$array, int $flags = SORT_REGULAR): true`, the entries in
/// ascending order of their keys.
///
/// ```php
/// $a = ["b" => 1, "a" => 2, 10 => 3];
/// ksort($a); // $a is ["a" => 2, "b" => 1, 10 => 3]
/// ```
const KSORT: FunctionEntry = FunctionEntry::asynchronous(
    "ksort",
    &[
        Param::new("array", ParamType::Array).by_ref().separated(),
        Param::new("flags", ParamType::Int).optional(),
    ],
    ksort,
);

fn ksort(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    let sort = Sort {
        by: SortBy::Keys,
        reverse: false,
        keys: IntegerKeys::Preserve,
    };
    let flags = flags_argument(&arguments);
    Box::pin(sort_array(context, arguments, sort, flags))
}

/// `krsort()`, `ksort()` in descending order.
const KRSORT: FunctionEntry = FunctionEntry::asynchronous(
    "krsort",
    &[
        Param::new("array", ParamType::Array).by_ref().separated(),
        Param::new("flags", ParamType::Int).optional(),
    ],
    krsort,
);

fn krsort(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    let sort = Sort {
        by: SortBy::Keys,
        reverse: true,
        keys: IntegerKeys::Preserve,
    };
    let flags = flags_argument(&arguments);
    Box::pin(sort_array(context, arguments, sort, flags))
}

/// `natsort(array &$array): true`, `asort()` in `strnatcmp` order.
///
/// ```php
/// $a = ["img12", "img10", "img2"];
/// natsort($a); // $a is [2 => "img2", 1 => "img10", 0 => "img12"]
/// ```
const NATSORT: FunctionEntry = FunctionEntry::asynchronous(
    "natsort",
    &[Param::new("array", ParamType::Array).by_ref().separated()],
    natsort,
);

fn natsort(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    let sort = Sort {
        by: SortBy::Values,
        reverse: false,
        keys: IntegerKeys::Preserve,
    };
    let flags = SortFlags::Natural { ignore_case: false };
    Box::pin(sort_array(context, arguments, sort, flags))
}

/// `natcasesort()`, `natsort()` ignoring ASCII case.
const NATCASESORT: FunctionEntry = FunctionEntry::asynchronous(
    "natcasesort",
    &[Param::new("array", ParamType::Array).by_ref().separated()],
    natcasesort,
);

fn natcasesort(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    let sort = Sort {
        by: SortBy::Values,
        reverse: false,
        keys: IntegerKeys::Preserve,
    };
    let flags = SortFlags::Natural { ignore_case: true };
    Box::pin(sort_array(context, arguments, sort, flags))
}

fn flags_argument(arguments: &[Value]) -> SortFlags {
    SortFlags::from_flags(args::int(arguments, 1).unwrap_or_default())
}

/// Runs a sort in the interpreter loop (see [`sort_plain`]), or declines
/// before it changes anything.
fn quiet_sort(env: &mut dyn MethodEnv, slots: &[Option<Value>], sort: Sort) -> Option<Value> {
    match slots {
        [variable] => quiet_order(env, variable, sort, SortFlags::Regular),
        [variable, Some(Value::Int(flags))] => {
            quiet_order(env, variable, sort, SortFlags::from_flags(*flags))
        }
        _ => None,
    }
}

fn quiet_natural(
    env: &mut dyn MethodEnv,
    slots: &[Option<Value>],
    ignore_case: bool,
) -> Option<Value> {
    let [variable] = slots else { return None };
    let sort = Sort {
        by: SortBy::Values,
        reverse: false,
        keys: IntegerKeys::Preserve,
    };
    quiet_order(env, variable, sort, SortFlags::Natural { ignore_case })
}

fn quiet_order(
    env: &mut dyn MethodEnv,
    variable: &Option<Value>,
    sort: Sort,
    flags: SortFlags,
) -> Option<Value> {
    let Some(Value::Reference(variable)) = variable else {
        return None;
    };
    let mut target = variable.try_borrow_mut().ok()?;
    let Value::Array(array) = &mut *target else {
        return None;
    };
    sort_plain(array, sort, flags, env.native().diagnostics()).then_some(Value::Bool(true))
}

/// Registers the sorts that the interpreter loop runs itself.
pub(super) fn register_quiet(registry: &mut Registry) {
    macro_rules! quiet {
        ($($name:literal: $by:ident $reverse:literal $keys:ident),* $(,)?) => {
            $(registry.register_quiet($name, |env, slots| {
                quiet_sort(env, slots, Sort {
                    by: SortBy::$by,
                    reverse: $reverse,
                    keys: IntegerKeys::$keys,
                })
            });)*
        };
    }
    quiet! {
        "sort": Values false Renumber,
        "rsort": Values true Renumber,
        "asort": Values false Preserve,
        "arsort": Values true Preserve,
        "ksort": Keys false Preserve,
        "krsort": Keys true Preserve,
    }
    registry.register_quiet("natsort", |env, slots| quiet_natural(env, slots, false));
    registry.register_quiet("natcasesort", |env, slots| quiet_natural(env, slots, true));
}

/// Sorts an array whose comparisons run no PHP code and raise nothing:
/// integer and string keys, or values without arrays, objects, references,
/// resources and NAN. False, with nothing changed, for any other array.
fn sort_plain(
    array: &mut Shared<PhpArray>,
    sort: Sort,
    flags: SortFlags,
    diagnostics: &mut dyn Diagnostics,
) -> bool {
    // PHP leaves these alone, with their internal pointer.
    if array.is_empty() || (sort.keys == IntegerKeys::Preserve && array.len() == 1) {
        return true;
    }
    // One look at the tags decides how to compare.
    let mut integers = true;
    let mut strings = true;
    match sort.by {
        SortBy::Values => {
            for value in array.values() {
                match value {
                    Value::Int(_) => strings = false,
                    Value::String(_) | Value::InternedStr(_) => integers = false,
                    Value::Null | Value::Boolean(_) => (integers, strings) = (false, false),
                    Value::Double(number) if !number.get().is_nan() => {
                        (integers, strings) = (false, false);
                    }
                    _ => return false,
                }
            }
        }
        SortBy::Keys if array.list_slots().is_some() => strings = false,
        SortBy::Keys => {
            for key in array.keys() {
                match key {
                    ArrayKey::Int(_) => strings = false,
                    _ => integers = false,
                }
            }
        }
    }
    if integers
        && sort.keys == IntegerKeys::Renumber
        && matches!(flags, SortFlags::Regular | SortFlags::Numeric)
        && sort_integer_list(array, sort.reverse, matches!(flags, SortFlags::Numeric))
    {
        return true;
    }
    let array_order = match flags {
        SortFlags::Regular if integers => integer_order(array, sort, |number| number),
        // PHP compares integer keys as they are, but values as floats, which
        // makes some large integers equal. Every float in range has its own
        // integer, in the same order.
        SortFlags::Numeric if integers => integer_order(
            array,
            sort,
            match sort.by {
                SortBy::Values => |number| number as f64 as i64,
                SortBy::Keys => |number| number,
            },
        ),
        SortFlags::Regular if strings => string_order(array, sort, starts_like_a_number),
        SortFlags::String { ignore_case: false } if strings => string_order(array, sort, |_| false),
        _ => None,
    };
    let Some(order) = array_order.or_else(|| compared_order(array, sort, flags, diagnostics))
    else {
        return false;
    };
    let order = order.iter().map(|&position| position as usize);
    let renumber = sort.keys == IntegerKeys::Renumber;
    if let Some(array) = Shared::get_mut(array) {
        array.reorder(order, renumber);
    } else if array.values().any(Value::is_reference) {
        // The copy separates the references that only this array holds.
        Shared::make_mut(array).reorder(order, renumber);
    } else {
        let sorted = if renumber {
            let values = order.map(|position| {
                let value = array.value_at(position).expect("live sort position");
                value.clone()
            });
            PhpArray::from_values(values, array.len())
        } else {
            array.reordered(order)
        };
        *array = Shared::new(array.sorted_into(sorted));
    }
    true
}

/// Renumbering discards keys. Without references, equal integers are
/// indistinguishable, so neither the original positions nor a permutation
/// need to travel through the sort. Keep the general path for numeric
/// comparisons outside the exact integer range of a double.
fn sort_integer_list(array: &mut Shared<PhpArray>, reverse: bool, numeric: bool) -> bool {
    let Some((0, slots)) = array.dense_slots() else {
        return false;
    };
    if array.next_free_index() != Some(slots.len() as i64) {
        return false;
    }
    let mut numbers = SmallVec::<[i64; 16]>::with_capacity(slots.len());
    for slot in slots {
        let Some(Value::Int(number)) = slot else {
            return false;
        };
        if numeric && number.unsigned_abs() > 1 << 53 {
            return false;
        }
        numbers.push(*number);
    }
    numbers.sort_unstable();
    if reverse {
        numbers.reverse();
    }

    if let Some(unique) = Shared::get_mut(array) {
        // Dense slots keep their positions and append index. A by-reference
        // walk can keep its mark, but the internal pointer returns to zero.
        let (_, slots) = unique.list_slots_mut().expect("dense integer list");
        for (slot, &number) in slots.iter_mut().zip(&numbers) {
            *slot = Some(Value::Int(number));
        }
        unique.reset();
    } else {
        let sorted = PhpArray::from_values(numbers.iter().copied().map(Value::Int), numbers.len());
        *array = Shared::new(array.sorted_into(sorted));
    }
    true
}

/// Physical positions of an array's live entries, in sorted order.
type Order = SmallVec<[u32; 16]>;

/// Each entry to sort beside a number that decides most comparisons, so
/// that they do not read the entry itself.
type Ranked<T> = SmallVec<[(T, u32); 16]>;

fn live_positions(array: &PhpArray) -> impl Iterator<Item = usize> {
    (0..array.end_position()).filter(|&position| array.value_at(position).is_some())
}

/// The order of integers. Equal ones keep their order, also in reverse.
fn integer_order(array: &PhpArray, sort: Sort, rank: fn(i64) -> i64) -> Option<Order> {
    let mut entries: Ranked<i64> = SmallVec::with_capacity(array.len());
    for position in live_positions(array) {
        let number = match sort.by {
            SortBy::Values => match array.value_at(position) {
                Some(Value::Int(number)) => *number,
                _ => return None,
            },
            SortBy::Keys => match array.entry_at(position)? {
                (ArrayKey::Int(number), _) => number,
                _ => return None,
            },
        };
        entries.push((rank(number), u32::try_from(position).ok()?));
    }
    if sort.reverse {
        entries.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    } else {
        entries.sort_unstable();
    }
    Some(entries.into_iter().map(|(_, position)| position).collect())
}

/// Whether the string may be numeric, which PHP compares by value: a numeric
/// string starts with white space, a sign, a dot or a digit.
fn starts_like_a_number(string: &[u8]) -> bool {
    matches!(
        string.first(),
        Some(b'0'..=b'9' | b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c | b'+' | b'-' | b'.')
    )
}

/// The order of strings compared byte by byte, which is a total order: any
/// stable sort finds PHP's result. `None` when `declines` one of them.
fn string_order(array: &PhpArray, sort: Sort, declines: fn(&[u8]) -> bool) -> Option<Order> {
    let bytes = |position: u32| match sort.by {
        SortBy::Values => array.value_at(position as usize)?.as_str_bytes(),
        SortBy::Keys => array.key_bytes_at(position as usize),
    };
    let mut entries: Ranked<u64> = SmallVec::with_capacity(array.len());
    for position in live_positions(array) {
        let position = u32::try_from(position).ok()?;
        let string = bytes(position)?;
        if declines(string) {
            return None;
        }
        let mut first = [0; 8];
        let length = string.len().min(8);
        first[..length].copy_from_slice(&string[..length]);
        entries.push((u64::from_be_bytes(first), position));
    }
    entries.sort_unstable_by(|a, b| {
        // Equal first bytes: a string of fewer than eight has zeros there.
        let order = a.0.cmp(&b.0).then_with(|| bytes(a.1).cmp(&bytes(b.1)));
        let order = if sort.reverse { order.reverse() } else { order };
        order.then(a.1.cmp(&b.1))
    });
    Some(entries.into_iter().map(|(_, position)| position).collect())
}

/// The order that PHP's own algorithm finds. Mixed values have no total
/// order, so the result depends on which pairs it compares.
fn compared_order(
    array: &PhpArray,
    sort: Sort,
    flags: SortFlags,
    diagnostics: &mut dyn Diagnostics,
) -> Option<Order> {
    let mut positions = Order::with_capacity(array.len());
    for position in live_positions(array) {
        positions.push(u32::try_from(position).ok()?);
    }
    let keys: Vec<Value> = match sort.by {
        SortBy::Keys => array.keys().map(Value::from).collect(),
        SortBy::Values => Vec::new(),
    };
    let entry = |index: usize| match sort.by {
        SortBy::Keys => &keys[index],
        SortBy::Values => array
            .value_at(positions[index] as usize)
            .expect("live sort position"),
    };
    let order = zend_sort::order(positions.len(), |left, right| {
        let order = flags.compare(diagnostics, entry(left), entry(right))?;
        let order = if sort.reverse { order.reverse() } else { order };
        // PHP 8's stable sort: equal entries stay in their old order.
        Ok(order.then_with(|| left.cmp(&right)))
    })
    .ok()?;
    Some(order.into_iter().map(|index| positions[index]).collect())
}

async fn sort_array(
    context: &mut dyn Context,
    arguments: Vec<Value>,
    sort: Sort,
    flags: SortFlags,
) -> NativeResult {
    let variable = args::reference(&arguments, 0).ok_or_else(super::not_a_variable)?;
    if let Ok(mut target) = variable.try_borrow_mut()
        && let Value::Array(array) = &mut *target
        && sort_plain(array, sort, flags, context.diagnostics())
    {
        return Ok(Value::Bool(true));
    }
    // Entries may refer to this variable, so comparison needs it unborrowed.
    let entries: Vec<(ArrayKey, Value)> = match &*variable
        .try_borrow()
        .map_err(|_| super::variable_in_use())?
    {
        Value::Array(array) => PhpArray::entries_in_place(array).collect(),
        _ => return Err(super::not_a_variable()),
    };
    let mut failure = None;
    let order = zend_sort::order_async(entries.len(), async |left, right| {
        let (Some(left_entry), Some(right_entry)) = (entries.get(left), entries.get(right)) else {
            return Ok(Ordering::Equal);
        };
        let compared = match sort.by {
            SortBy::Values if failure.is_some() && matches!(flags, SortFlags::Regular) => {
                compare_after_error(&left_entry.1, &right_entry.1, context.diagnostics())
                    .map(|result| result.cmp(&0))
                    .map_err(NativeError::from)
            }
            SortBy::Values => {
                flags
                    .compare_with_objects(context, &left_entry.1, &right_entry.1)
                    .await
            }
            SortBy::Keys => flags.compare(
                context.diagnostics(),
                &Value::from(left_entry.0.clone()),
                &Value::from(right_entry.0.clone()),
            ),
        };
        let order = match compared {
            Ok(order) => order,
            Err(error) => {
                // Zend continues sorting with an uncomparable result and throws afterward.
                failure.get_or_insert(error);
                Ordering::Greater
            }
        };
        let order = if sort.reverse { order.reverse() } else { order };
        // PHP 8's stable sort: equal entries stay in their old order.
        Ok(order.then_with(|| left.cmp(&right)))
    })
    .await?;
    let mut result = PhpArray::with_capacity(entries.len());
    for index in order {
        let Some((key, value)) = entries.get(index) else {
            return Err(NativeError::error(
                "Internal error: invalid array sort position",
            ));
        };
        if sort.keys == IntegerKeys::Preserve {
            result.insert(key.clone(), value.clone());
        } else {
            result.push(value.clone())?;
        }
    }
    result.reset();
    super::change_array_argument(&arguments, |array| {
        if sort.keys == IntegerKeys::Preserve {
            result.preserve_append_index(array);
        }
        *array = array.sorted_into(result);
        Ok(())
    })?;
    match failure {
        Some(error) => Err(error),
        None => Ok(Value::Bool(true)),
    }
}
