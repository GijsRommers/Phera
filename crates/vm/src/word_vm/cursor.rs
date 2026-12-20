//! The internal pointer of an array: `current`, `key`, `next`, `prev`,
//! `reset` and `end`.
//!
//! ```php
//! $stops = ['Gent', 'Aalst', 'Brussel'];
//! next($stops);          // 'Aalst'
//! echo key($stops);      // 1
//! ```

use super::array::{WordArray, WordKey};
use super::val::WordVal;
use super::{Res, WordVm};

/// Where the pointer is: it skips elements that were removed. Past the last
/// element it points at nothing.
fn position(array: &WordArray) -> usize {
    let at = array.cursor as usize;
    (at..array.end())
        .find(|&at| !array.at(at).is_undef())
        .unwrap_or(array.end())
}

impl WordArray {
    /// The element the pointer is at.
    pub(super) fn at_cursor(&self) -> Option<(WordKey, WordVal)> {
        let at = position(self);
        (at < self.end()).then(|| (self.key_at(at), self.at(at)))
    }
}

fn after(array: &WordArray) -> usize {
    let at = position(array);
    let next = (at + 1..array.end()).find(|&at| !array.at(at).is_undef());
    next.unwrap_or(array.end())
}

fn before(array: &WordArray) -> usize {
    let at = position(array);
    if at == array.end() {
        return at;
    }
    (0..at)
        .rev()
        .find(|&at| !array.at(at).is_undef())
        .unwrap_or(array.end())
}

fn last(array: &WordArray) -> usize {
    (0..array.end())
        .rev()
        .find(|&at| !array.at(at).is_undef())
        .unwrap_or(array.end())
}

/// The value the pointer of an array is at, or `false`.
fn value_at_cursor(vm: &mut WordVm<'_>, array: WordVal) -> WordVal {
    let entry = vm.heap.array_ref(array).and_then(WordArray::at_cursor);
    match entry {
        Some((_, value)) => {
            let value = vm.heap.deref(value);
            vm.heap.own(value)
        }
        None => WordVal::FALSE,
    }
}

/// Checks the argument of a function called `name`.
fn subject(vm: &mut WordVm<'_>, arguments: &[WordVal], name: &str) -> Res<WordVal> {
    let value = vm.heap.deref(arguments[0]);
    if value.is_object() {
        return vm.unsupported("the internal pointer of an object");
    }
    if !value.is_array() {
        return vm.wrong_argument(name, 1, "array", "array", value);
    }
    Ok(value)
}

/// Moves the pointer of the array in a variable and answers what it is at.
fn advance(
    vm: &mut WordVm<'_>,
    arguments: &[WordVal],
    name: &str,
    to: fn(&WordArray) -> usize,
) -> Res<WordVal> {
    let array = subject(vm, arguments, name)?;
    let Some(source) = vm.heap.array_ref(array) else {
        return Ok(WordVal::FALSE);
    };
    let target = to(source) as u32;
    if source.cursor == target {
        return Ok(value_at_cursor(vm, array));
    }
    // Only a pointer that moves needs an array of its own.
    let Some(array) = vm.array_in(arguments[0]) else {
        return Ok(WordVal::FALSE);
    };
    if let Some(array) = vm.heap.array_mut(array) {
        array.cursor = target;
    }
    Ok(value_at_cursor(vm, array))
}

pub(super) fn current(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let array = subject(vm, arguments, "current")?;
    Ok(value_at_cursor(vm, array))
}

pub(super) fn key(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    let array = subject(vm, arguments, "key")?;
    match vm.heap.array_ref(array).and_then(WordArray::at_cursor) {
        Some((key, _)) => Ok(vm.key_value(key)),
        None => Ok(WordVal::NULL),
    }
}

pub(super) fn next(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    advance(vm, arguments, "next", after)
}

pub(super) fn prev(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    advance(vm, arguments, "prev", before)
}

pub(super) fn reset(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    advance(vm, arguments, "reset", |_| 0)
}

pub(super) fn end(vm: &mut WordVm<'_>, arguments: &[WordVal]) -> Res<WordVal> {
    advance(vm, arguments, "end", last)
}
