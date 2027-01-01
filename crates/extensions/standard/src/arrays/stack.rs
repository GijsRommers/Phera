//! Changing an array in place: `array_push`, `array_pop`, `array_shift`,
//! `array_unshift` and `array_splice`.

use phera_extension_api::value::{Shared, to_array};
use phera_extension_api::{
    DependsOn, FunctionEntry, InPlace, NativeEnv, NativeResult, Param, ParamType, PhpArray, Value,
    args,
};

use super::{IntegerKeys, append_entry, change_array_argument};
use crate::offsets::clamped_range;

/// These read their arguments where the caller put them.
pub(super) const IN_PLACE: &[InPlace] = &[
    ("array_push", array_push),
    ("array_unshift", array_unshift),
    ("array_splice", array_splice),
];

pub(super) const FUNCTIONS: &[FunctionEntry] = &[
    ARRAY_PUSH,
    ARRAY_POP,
    ARRAY_SHIFT,
    ARRAY_UNSHIFT,
    ARRAY_SPLICE,
];

/// `array_push(array &$array, mixed ...$values): int`, the new length.
///
/// ```php
/// $a = [1];
/// array_push($a, 2, 3); // 3, and $a is [1, 2, 3]
/// ```
const ARRAY_PUSH: FunctionEntry = FunctionEntry::lean(
    "array_push",
    &[
        Param::new("array", ParamType::Array).by_ref(),
        Param::new("values", ParamType::Mixed).variadic(),
    ],
    array_push,
)
.depends_on(DependsOn::Arguments);

fn array_push(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    change_array_argument(arguments, |array| {
        push(array, values(arguments).cloned()).map(Value::Int)
    })
}

/// The arguments after the array, which `array_push` and `array_unshift` add.
fn values(arguments: &[impl args::Slot]) -> impl Iterator<Item = &Value> {
    arguments[1..].iter().map(args::Slot::argument)
}

pub fn push(
    array: &mut PhpArray,
    values: impl IntoIterator<Item = Value>,
) -> Result<i64, phera_extension_api::NativeError> {
    for value in values {
        array.push(value)?;
    }
    Ok(array.len() as i64)
}

/// `array_pop(array &$array): mixed`, the last value removed, or null; the
/// pointer goes back to the start.
///
/// ```php
/// $a = [1, 2];
/// array_pop($a); // 2, and $a is [1]
/// ```
const ARRAY_POP: FunctionEntry = FunctionEntry::lean(
    "array_pop",
    &[Param::new("array", ParamType::Array).by_ref()],
    array_pop,
)
.depends_on(DependsOn::Arguments);

fn array_pop(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let last = change_array_argument(arguments, |array| Ok(pop(array)))?;
    Ok(last.try_deref()?.clone())
}

/// Dereference after releasing the mutable borrow of the variable.
pub fn pop(array: &mut PhpArray) -> Value {
    let last = array.pop().unwrap_or(Value::Null);
    array.reset();
    last
}

/// `array_shift(array &$array): mixed`, the first value removed, or null;
/// integer keys are numbered again from 0.
///
/// ```php
/// $a = [5 => "a", 9 => "b"];
/// array_shift($a); // "a", and $a is [0 => "b"]
/// ```
const ARRAY_SHIFT: FunctionEntry = FunctionEntry::lean(
    "array_shift",
    &[Param::new("array", ParamType::Array).by_ref()],
    array_shift,
)
.depends_on(DependsOn::Arguments);

fn array_shift(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let first = change_array_argument(arguments, |array| Ok(shift(array)))?;
    Ok(first.try_deref()?.clone())
}

/// Dereference after releasing the mutable borrow of the variable.
pub fn shift(array: &mut PhpArray) -> Value {
    array.shift().unwrap_or(Value::Null)
}

/// `array_unshift(array &$array, mixed ...$values): int`, the values put in
/// front; integer keys are numbered again, string keys stay.
///
/// ```php
/// $a = ["x" => 1, 5 => 2];
/// array_unshift($a, 0); // 3, and $a is [0 => 0, "x" => 1, 1 => 2]
/// ```
const ARRAY_UNSHIFT: FunctionEntry = FunctionEntry::lean(
    "array_unshift",
    &[
        Param::new("array", ParamType::Array).by_ref(),
        Param::new("values", ParamType::Mixed).variadic(),
    ],
    array_unshift,
)
.depends_on(DependsOn::Arguments);

fn array_unshift(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    change_array_argument(arguments, |array| {
        array.move_loops_for_unshift(arguments.len() - 1);
        if array
            .splice_list(0..0, values(arguments).cloned())
            .is_some()
        {
            return Ok(Value::Int(array.len() as i64));
        }
        let mut result = PhpArray::with_capacity(array.len() + arguments.len() - 1);
        for value in values(arguments) {
            result.push(value.clone())?;
        }
        for (key, value) in array.iter() {
            append_entry(&mut result, key, value, IntegerKeys::Renumber)?;
        }
        result.reset();
        *array = array.continued_by(result);
        Ok(Value::Int(array.len() as i64))
    })
}

/// `array_splice(array &$array, int $offset, ?int $length = null, mixed
/// $replacement = []): array`, the entries that `$offset` and `$length`
/// select (as in `array_slice`) replaced and returned.
///
/// Integer keys are numbered again, in the array and in the result; the
/// replacement's keys are dropped; a replacement that is no array is
/// one value.
///
/// ```php
/// $a = ["a", "b", "c", "d"];
/// array_splice($a, 1, 2, "X"); // ["b", "c"], and $a is ["a", "X", "d"]
/// ```
const ARRAY_SPLICE: FunctionEntry = FunctionEntry::lean(
    "array_splice",
    &[
        Param::new("array", ParamType::Array).by_ref().separated(),
        Param::new("offset", ParamType::Int),
        Param::new("length", ParamType::Int).nullable().optional(),
        Param::new("replacement", ParamType::Mixed).optional(),
    ],
    array_splice,
);

fn array_splice(context: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    // PHP puts the references of an array in, also those that nothing else
    // holds, and not copies of their values.
    let replacement = match &*args::value(arguments, 3).deref() {
        Value::Array(array) => array.clone(),
        value => Shared::new(to_array(value, context.diagnostics())),
    };
    let inserted = || replacement.values().map(PhpArray::raw_element);
    change_array_argument(arguments, |array| {
        let offset = args::int(arguments, 1).unwrap_or_default();
        let removed_range = clamped_range(array.len(), offset, args::int(arguments, 2));
        array.move_loops_for_splice(removed_range.clone(), replacement.len());
        if let Some(removed) = array.splice_list(removed_range.clone(), inserted()) {
            return Ok(Value::from(removed));
        }
        let mut removed = PhpArray::with_capacity(removed_range.len());
        let mut kept =
            PhpArray::with_capacity(array.len() - removed_range.len() + replacement.len());
        for (key, value) in array.iter().take(removed_range.start) {
            append_entry(&mut kept, key, value, IntegerKeys::Renumber)?;
        }
        for value in inserted() {
            kept.push(value)?;
        }
        for (index, (key, value)) in array.iter().enumerate().skip(removed_range.start) {
            let target = if index < removed_range.end {
                &mut removed
            } else {
                &mut kept
            };
            append_entry(target, key, value, IntegerKeys::Renumber)?;
        }
        kept.reset();
        *array = array.continued_by(kept);
        Ok(Value::from(removed))
    })
}
