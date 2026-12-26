//! The internal array pointer: `current`, `key`, `next`, `prev`, `reset`
//! and `end`.
//!
//! Every array has a position of its own, separate from `foreach`. A new
//! array, and one that was just sorted, points at its first entry; moving
//! past either end leaves the pointer nowhere, and `current()` is then
//! `false`.
//!
//! ```php
//! $a = [1, 2];
//! next($a);     // 2
//! next($a);     // false
//! reset($a);    // 1
//! ```

use phera_extension_api::{
    FunctionEntry, NativeEnv, NativeResult, Param, ParamType, PhpArray, Value,
};

use super::change_array_argument;
use crate::arguments::required_array;

pub(super) const FUNCTIONS: &[FunctionEntry] = &[CURRENT, POS, KEY, NEXT, PREV, RESET, END];

/// Copy the entry itself so a self-reference can be resolved after mutation.
fn pointed_entry(array: &PhpArray) -> Value {
    array.current().cloned().unwrap_or(Value::Bool(false))
}

/// `current(array|object $array): mixed`, the value at the pointer.
const CURRENT: FunctionEntry = FunctionEntry::lean(
    "current",
    &[Param::new("array", ParamType::ArrayOrObject)],
    |env, args| current(env, args, "current"),
);

/// `pos()`, another name for `current()`.
const POS: FunctionEntry = FunctionEntry::lean(
    "pos",
    &[Param::new("array", ParamType::ArrayOrObject)],
    |env, args| current(env, args, "pos"),
);

fn current(env: &mut dyn NativeEnv, arguments: &[Value], name: &str) -> NativeResult {
    let entry = match &arguments[0] {
        Value::Object(object) => {
            env.deprecated(format!(
                "{name}(): Calling {name}() on an object is deprecated"
            ));
            object
                .with_properties(|props| props.values().next().cloned())
                .flatten()
                .unwrap_or(Value::Bool(false))
        }
        _ => pointed_entry(required_array(arguments, 0)),
    };
    Ok(entry.try_deref()?.clone())
}

/// `key(array|object $array): int|string|null`, the key at the pointer.
const KEY: FunctionEntry =
    FunctionEntry::lean("key", &[Param::new("array", ParamType::Array)], key);

fn key(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let key = required_array(arguments, 0).key();
    Ok(key.map_or(Value::Null, Value::from))
}

/// `next(array|object &$array): mixed`, moving the pointer forward and
/// returning the value there.
const NEXT: FunctionEntry = FunctionEntry::lean(
    "next",
    &[Param::new("array", ParamType::Array).by_ref()],
    next,
);

fn next(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    move_pointer(arguments, PhpArray::advance)
}

/// `prev(array|object &$array): mixed`, moving the pointer back.
const PREV: FunctionEntry = FunctionEntry::lean(
    "prev",
    &[Param::new("array", ParamType::Array).by_ref()],
    prev,
);

fn prev(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    move_pointer(arguments, PhpArray::rewind_back)
}

/// `reset(array|object &$array): mixed`, the pointer to the first entry.
const RESET: FunctionEntry = FunctionEntry::lean(
    "reset",
    &[Param::new("array", ParamType::Array).by_ref()],
    reset,
);

fn reset(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    move_pointer(arguments, PhpArray::reset)
}

/// `end(array|object &$array): mixed`, the pointer to the last entry.
const END: FunctionEntry = FunctionEntry::lean(
    "end",
    &[Param::new("array", ParamType::Array).by_ref()],
    end,
);

fn end(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    move_pointer(arguments, PhpArray::end)
}

/// Moves the pointer of the caller's array and returns the value there.
fn move_pointer(arguments: &[Value], movement: fn(&mut PhpArray)) -> NativeResult {
    let entry = change_array_argument(arguments, |array| {
        movement(array);
        Ok(pointed_entry(array))
    })?;
    Ok(entry.try_deref()?.clone())
}
