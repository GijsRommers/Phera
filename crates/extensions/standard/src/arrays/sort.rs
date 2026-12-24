//! Sorting in place: `sort`, `rsort`, `asort`, `arsort`, `ksort`, `krsort`,
//! `natsort` and `natcasesort`.
//!
//! Use PHP's own algorithm ([`super::zend_sort`]) whenever comparisons
//! are observable. Entries that compare equal retain their order even
//! when sorting in reverse.

use std::cmp::Ordering;

use phera_extension_api::value::{NoDiagnostics, compare, compare_after_error};
use phera_extension_api::{
    ArrayKey, Context, FunctionEntry, LocalFuture, NativeError, NativeResult, Param, ParamType,
    PhpArray, Value, args,
};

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
        Param::new("array", ParamType::Array).by_ref(),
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
        Param::new("array", ParamType::Array).by_ref(),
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
        Param::new("array", ParamType::Array).by_ref(),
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
        Param::new("array", ParamType::Array).by_ref(),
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
        Param::new("array", ParamType::Array).by_ref(),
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
        Param::new("array", ParamType::Array).by_ref(),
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
    &[Param::new("array", ParamType::Array).by_ref()],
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
    &[Param::new("array", ParamType::Array).by_ref()],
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

/// Integer and string comparisons cannot reenter PHP, but mixed numeric
/// strings need Zend's exact comparison order. Sort positions over the
/// borrowed slots so the array remains intact until every comparison ends.
fn scalar_sort(array: &PhpArray, sort: Sort) -> Option<PhpArray> {
    let (_, slots) = array.dense_slots()?;
    if !slots.iter().all(|slot| {
        matches!(
            slot,
            Some(Value::Int(_) | Value::String(_) | Value::InternedStr(_))
        )
    }) {
        return None;
    }
    let at = |i: usize| slots[i].as_ref().expect("dense list");
    let order = zend_sort::order(slots.len(), |left, right| {
        let cmp = compare(at(left), at(right), &mut NoDiagnostics)?.cmp(&0);
        let cmp = if sort.reverse { cmp.reverse() } else { cmp };
        Ok(cmp.then_with(|| left.cmp(&right)))
    })
    .ok()?;
    Some(if sort.keys == IntegerKeys::Preserve {
        array.reordered(order.into_iter())
    } else {
        PhpArray::from_values(order.into_iter().map(|pos| at(pos).clone()), slots.len())
    })
}

/// Plain integers have a total order under SORT_REGULAR. No comparison can
/// reenter PHP, so keep the input borrowed until the new array is complete.
/// A reference, even to an integer, needs the ordinary separation rules.
fn regular_sort(array: &PhpArray, sort: Sort) -> Option<PhpArray> {
    if array.is_empty() || (sort.keys == IntegerKeys::Preserve && array.len() == 1) {
        return Some(array.clone());
    }
    // Check tags before allocating or copying an integer prefix.
    if sort.by == SortBy::Values && !array.values().all(|v| matches!(v, Value::Int(_))) {
        return scalar_sort(array, sort);
    }
    if sort.by == SortBy::Keys && array.list_slots().is_some() {
        if array.values().any(Value::is_reference) {
            return None;
        }
        let positions = (0..array.end_position()).filter(|&i| array.value_at(i).is_some());
        return Some(if sort.reverse {
            array.reordered(positions.rev())
        } else {
            array.reordered(positions)
        });
    }
    if sort.keys == IntegerKeys::Renumber {
        let mut numbers = Vec::with_capacity(array.len());
        for value in array.values() {
            let Value::Int(number) = value else {
                return None;
            };
            numbers.push(*number);
        }
        // Equal integers have neither identity nor retained keys.
        numbers.sort_unstable();
        if sort.reverse {
            numbers.reverse();
        }
        return Some(PhpArray::from_values(
            numbers.into_iter().map(Value::Int),
            array.len(),
        ));
    }

    if sort.by == SortBy::Keys && !matches!(array.first()?, (ArrayKey::Int(_), _)) {
        return None;
    }
    let mut entries = Vec::with_capacity(array.len());
    for position in 0..array.end_position() {
        let Some(value) = array.value_at(position) else {
            continue;
        };
        let number = match sort.by {
            SortBy::Values => match value {
                Value::Int(n) => *n,
                _ => return None,
            },
            SortBy::Keys => match array.entry_at(position)? {
                (ArrayKey::Int(n), v) if !v.is_reference() => n,
                _ => return None,
            },
        };
        entries.push((number, position));
    }
    // Reverse the comparison, never the equal-key runs.
    entries.sort_by(|a, b| {
        if sort.reverse {
            b.0.cmp(&a.0)
        } else {
            a.0.cmp(&b.0)
        }
    });
    Some(array.reordered(entries.into_iter().map(|(_, pos)| pos)))
}

async fn sort_array(
    context: &mut dyn Context,
    arguments: Vec<Value>,
    sort: Sort,
    flags: SortFlags,
) -> NativeResult {
    let variable = args::reference(&arguments, 0).ok_or_else(super::not_a_variable)?;
    if matches!(flags, SortFlags::Regular)
        && let Ok(mut target) = variable.try_borrow_mut()
        && let Value::Array(array) = &*target
        && let Some(sorted) = regular_sort(array, sort)
    {
        *target = Value::from(sorted);
        return Ok(Value::Bool(true));
    }
    // Entries may refer to this variable, so comparison needs it unborrowed.
    let entries: Vec<(ArrayKey, Value)> = match &*variable
        .try_borrow()
        .map_err(|_| super::variable_in_use())?
    {
        Value::Array(array) => array
            .iter()
            .map(|(key, value)| (key, array.copy_element(value)))
            .collect(),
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
                context,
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
        *array = result;
        Ok(())
    })?;
    match failure {
        Some(error) => Err(error),
        None => Ok(Value::Bool(true)),
    }
}
