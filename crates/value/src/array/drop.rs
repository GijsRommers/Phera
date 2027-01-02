//! Dropping without recursion.
//!
//! `$a = []; for ($i = 0; $i < 200000; $i++) { $a = [$a]; }` nests arrays
//! 200,000 deep. Rust's own drop would recurse once per level and overflow
//! the stack, so an array that owns arrays, objects or references empties
//! them into a work list instead.

use super::PhpArray;
use super::storage::{SCAN_LIMIT, Storage};
use crate::Shared;
use crate::destruction::Destruction;
use crate::object::{Object, ObjectIds};
use crate::value::Value;
use std::rc::Rc;

impl PhpArray {
    /// Moves this array's values into `work`, leaving it empty, so that
    /// dropping it afterwards does nothing more. They go in last first, so
    /// that `pop` frees them in order: PHP destroys an array's elements
    /// first to last, which decides the order of their destructors.
    ///
    /// Scalars and strings are freed here instead: they own no PHP values
    /// and run no code, so the moment they go is not observable, and a list
    /// of flat rows is freed without the work list growing at all.
    pub(crate) fn take_values(&mut self, work: &mut Vec<Value>) {
        self.release_memory();
        match std::mem::take(&mut self.storage) {
            Storage::List(values) => push_owners(work, values.into_iter().rev().flatten()),
            Storage::Map(map) => push_owners(
                work,
                map.entries
                    .into_iter()
                    .rev()
                    .filter_map(|entry| entry.value),
            ),
        }
    }

    /// Drops the values one by one. An array, object or reference that this
    /// was the last owner of has its own values added to the list. At an
    /// object with a destructor the rest waits for the interpreter.
    pub(crate) fn drop_values(mut work: Vec<Value>) {
        if let Some(pool) = Self::drain_values(&mut work) {
            pool.release_later(work);
        }
    }

    /// Returns where the rest of `work` has to wait, if it has to.
    fn drain_values(work: &mut Vec<Value>) -> Option<Rc<ObjectIds>> {
        while let Some(value) = work.pop() {
            let stopped = Self::release_value(value, work);
            if stopped.is_some() {
                return stopped;
            }
        }
        None
    }

    fn release_value(value: Value, work: &mut Vec<Value>) -> Option<Rc<ObjectIds>> {
        match value {
            Value::Object(owner) if owner.waits_for_releases() => {
                let pool = owner.pool();
                work.push(Value::Object(owner));
                return pool;
            }
            Value::Array(owner) => {
                if let Ok(mut array) = Shared::try_unwrap(owner) {
                    array.take_values(work);
                }
            }
            // Another owner keeps the object. One that waits for its
            // destructor is handed to the interpreter whole by its own `Drop`.
            Value::Object(owner) if Shared::strong_count(&owner) == 1 => {
                if owner.destruction() == Destruction::Due {
                    let pool = owner.pool();
                    drop(owner);
                    return pool.filter(|pool| pool.doomed.holds_released());
                }
                Self::release_object(owner, work);
            }
            Value::Reference(owner) => {
                if let Ok(cell) = Shared::try_unwrap(owner) {
                    work.push(cell.into_inner());
                }
            }
            scalar => drop(scalar),
        }
        None
    }

    /// Frees an object after everything it holds, as PHP does: the object's
    /// id comes free last and is the first one to be used again.
    ///
    /// ```php
    /// $list = new Node(new Node(new Node));   // #1 holds #2 holds #3
    /// $list = null;                           // frees #3, #2, #1
    /// ```
    ///
    /// So an object with values to free goes back into the list, emptied,
    /// below those values.
    fn release_object(object: Shared<Object>, work: &mut Vec<Value>) {
        if object.holds_no_owners() {
            // Its own drop frees everything without recursion.
            return drop(object);
        }
        let properties = object.properties.take();
        let lazy = crate::lazy_object::take_lazy(&object);
        let shell = work.len();
        work.push(Value::Object(object));
        if let Some(lazy) = lazy {
            lazy.into_values(work);
        }
        properties.take_values(work);
        if work.len() == shell + 1 {
            work.pop();
        }
    }

    /// Walk the storage directly. Holes, scalars and shared objects need
    /// neither a work list nor an iterator over each individual slot.
    pub(crate) fn release_entries(mut values: impl Iterator<Item = Option<Value>>) {
        let mut work = Vec::new();
        while let Some(entry) = values.next() {
            let nested = match entry {
                None
                | Some(
                    Value::Null
                    | Value::Boolean(_)
                    | Value::Int(_)
                    | Value::Double(_)
                    | Value::InternedStr(_)
                    | Value::String(_),
                ) => continue,
                // Pending destructors must still see later elements alive.
                // Otherwise count and release a shared handle in one step.
                Some(Value::Object(owner)) if !owner.waits_for_releases() => {
                    let Err(owner) = Shared::release_unless_last(owner) else {
                        continue;
                    };
                    Value::Object(owner)
                }
                Some(nested) => nested,
            };
            if let Some(pool) = Self::release_nested(nested, &mut work) {
                let mut rest: Vec<Value> = Vec::new();
                push_owners(&mut rest, values.flatten());
                rest.reverse();
                rest.append(&mut work);
                return pool.release_later(rest);
            }
        }
    }

    // Keep the recursive cases out of each monomorphization of the slot walk.
    #[inline(never)]
    fn release_nested(value: Value, work: &mut Vec<Value>) -> Option<Rc<ObjectIds>> {
        Self::release_value(value, work).or_else(|| Self::drain_values(work))
    }

    // Keep the iterative walker and its work list off the stack of small drops.
    #[inline(never)]
    fn release_storage(&mut self) {
        match std::mem::take(&mut self.storage) {
            Storage::List(values) => Self::release_entries(values.into_iter()),
            Storage::Map(map) => {
                Self::release_entries(map.entries.into_iter().map(|entry| entry.value))
            }
        }
    }
}

/// Pushes the values that can own others or run code when freed (arrays,
/// objects, references and resources) and frees the rest on the spot.
#[inline]
pub(crate) fn push_owners(work: &mut Vec<Value>, values: impl Iterator<Item = Value>) {
    for value in values {
        if !is_inert(&value) {
            work.push(value);
        }
    }
}

/// A value whose drop frees at most its own string and nothing else.
#[inline(always)]
pub(crate) fn is_inert(value: &Value) -> bool {
    matches!(
        value,
        Value::Null
            | Value::Boolean(_)
            | Value::Int(_)
            | Value::Double(_)
            | Value::InternedStr(_)
            | Value::String(_)
    )
}

impl Drop for PhpArray {
    fn drop(&mut self) {
        self.release_memory();
        let nested = |value: &Option<Value>| {
            matches!(
                value,
                Some(Value::Array(_) | Value::Object(_) | Value::Reference(_))
            )
        };
        match &mut self.storage {
            // A bounded scan lets Rust drop small arrays with no recursive values.
            Storage::List(values) if values.len() <= SCAN_LIMIT && !values.iter().any(nested) => {}
            Storage::Map(map)
                if map.index.is_none() && !map.entries.iter().any(|entry| nested(&entry.value)) =>
            {
                super::recycle::save(&mut map.entries);
            }
            _ => self.release_storage(),
        }
    }
}
