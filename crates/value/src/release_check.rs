//! Whether releasing values would run PHP code.
//!
//! ```php
//! class Lock { function __destruct() { echo "released\n"; } }
//! $kept = new Lock;                        // a destructor is due somewhere
//! for ($i = 0; $i < 1000; $i++) {
//!     $row = [$i, new ArrayObject];        // the old row runs nothing
//! }
//! $list = [new Lock, $kept];
//! $list = null;                            // this release runs a destructor
//! ```
//!
//! The fast tiers cannot run a destructor in the middle of what they do. They
//! ask here before they release a value, and leave the instruction to the
//! interpreter when the answer is yes, with nothing done yet.
//!
//! The answer follows the release: a value goes when its last owner does, and
//! only then what it holds. A value that several of the released values own
//! goes with the last of them, so the walk counts how many of its owners it
//! met. Nothing is changed or copied on the way. What it cannot look into (the
//! state of most built-in classes, a value borrowed elsewhere, very deep
//! nesting) counts as running code: the interpreter then finds out.
//!
//! The question may not cost more than the release. Most values that go are
//! objects that hold only scalars and strings, which one look at their slots
//! tells. And the walk ends after [`VISITED`] values: for a large list, going
//! to the interpreter costs less than looking at everything twice.

use crate::Shared;
use std::cell::RefCell;

use smallvec::SmallVec;

use crate::array::is_inert;
use crate::destruction::Destruction;
use crate::object::Object;
use crate::value::Value;

/// How deep the walk goes: it recurses, and a release does not.
const DEPTH: u32 = 64;
/// How many values it looks at, and how many of those can have other owners.
const VISITED: usize = 256;
const SHARED: usize = 32;

impl Value {
    /// Whether giving up this owner would run PHP code (a destructor, a
    /// `finally` block of a generator, the close of a stream). Two tests for a
    /// value that has another owner, or owns nothing.
    #[inline]
    pub fn release_runs_code(&self) -> bool {
        owners(self) == 1 && last_release_runs_code(self)
    }

    /// Whether it has owners to count: anything but a scalar or a string. Only
    /// these matter to [`releases_run_code`].
    #[inline]
    pub fn is_owned(&self) -> bool {
        !is_inert(self)
    }
}

/// The same for giving up one owner of each of `values`, where some may hold
/// what others do.
///
/// Usually none of them goes. The first that does has all its owners among
/// `values`, so nothing goes when none of them has.
pub fn releases_run_code(values: &[&Value]) -> bool {
    values.iter().any(|value| all_owners_among(value, values))
        && !values.iter().all(|value| goes_quietly(value))
        && walk(values)
}

#[inline]
fn all_owners_among(value: &Value, values: &[&Value]) -> bool {
    let owners = owners(value);
    owners == 1
        || owners <= values.len()
            && owners <= values.iter().filter(|other| is_same(value, other)).count()
}

#[inline(never)]
fn last_release_runs_code(value: &Value) -> bool {
    !goes_quietly(value) && walk(&[value])
}

#[inline(never)]
fn walk(values: &[&Value]) -> bool {
    let mut release = Release {
        shared: SmallVec::new(),
        left: VISITED,
    };
    values.iter().any(|value| release.runs_code(value, 0))
}

/// How many owners a value has; no limit for one that has nothing to release.
#[inline]
fn owners(value: &Value) -> usize {
    match value {
        Value::Array(array) => Shared::strong_count(array),
        Value::Object(object) => Shared::strong_count(object),
        Value::Reference(cell) => Shared::strong_count(cell),
        Value::Resource(resource) => Shared::strong_count(resource),
        _ => usize::MAX,
    }
}

/// Whether both own the same thing.
#[inline]
fn is_same(value: &Value, other: &Value) -> bool {
    match (value, other) {
        (Value::Array(value), Value::Array(other)) => Shared::ptr_eq(value, other),
        (Value::Object(value), Value::Object(other)) => Shared::ptr_eq(value, other),
        (Value::Reference(value), Value::Reference(other)) => Shared::ptr_eq(value, other),
        (Value::Resource(value), Value::Resource(other)) => Shared::ptr_eq(value, other),
        _ => false,
    }
}

/// Whether `value` runs no code and frees no other value that could, whoever
/// else owns it: a scalar, a string, or an object of a PHP class without a
/// destructor that holds only those.
#[inline]
fn goes_quietly(value: &Value) -> bool {
    match value {
        Value::Object(object) => {
            object.destruction() != Destruction::Due
                && object
                    .native
                    .try_borrow()
                    .is_ok_and(|native| native.is_none())
                && object
                    .properties
                    .try_borrow()
                    .is_ok_and(|properties| properties.holds_only_scalars())
                && !object.has_attachments()
        }
        _ => is_inert(value),
    }
}

struct Release {
    /// The owners met so far of the values that have more than one.
    shared: SmallVec<[(usize, usize); SHARED]>,
    /// How many values it may still look at.
    left: usize,
}

impl Release {
    /// Whether the walk may look at `count` more values.
    #[inline]
    fn may_visit(&mut self, count: usize) -> bool {
        let left = self.left.checked_sub(count);
        self.left = left.unwrap_or(0);
        left.is_some()
    }

    /// Whether the owner that is given up now is the last one of `owners`, as
    /// far as is known.
    #[inline]
    fn is_last(&mut self, address: usize, owners: usize) -> bool {
        owners == 1 || self.count_owner(address).is_none_or(|met| met == owners)
    }

    /// How many owners of a value it has met; `None` when it no longer counts.
    fn count_owner(&mut self, address: usize) -> Option<usize> {
        let known = self.shared.iter().position(|&(known, _)| known == address);
        let at = match known {
            Some(at) => at,
            None if self.shared.len() == SHARED => {
                self.left = 0;
                return None;
            }
            None => {
                self.shared.push((address, 0));
                self.shared.len() - 1
            }
        };
        self.shared[at].1 += 1;
        Some(self.shared[at].1)
    }

    fn runs_code(&mut self, value: &Value, depth: u32) -> bool {
        match value {
            Value::Array(array) => {
                self.is_last(Shared::as_ptr(array) as usize, Shared::strong_count(array))
                    && (depth >= DEPTH
                        || !self.may_visit(array.len())
                        || array.values().any(|value| self.runs_code(value, depth + 1)))
            }
            Value::Object(object) => {
                !goes_quietly(value)
                    && self.is_last(object.address(), Shared::strong_count(object))
                    && (depth >= DEPTH || self.object_runs_code(object, depth))
            }
            Value::Reference(cell) => {
                self.is_last(Shared::as_ptr(cell) as usize, Shared::strong_count(cell))
                    && (depth >= DEPTH || self.cell_runs_code(cell, depth))
            }
            Value::Resource(resource) => self.is_last(
                Shared::as_ptr(resource) as usize,
                Shared::strong_count(resource),
            ),
            _ => false,
        }
    }

    fn cell_runs_code(&mut self, cell: &RefCell<Value>, depth: u32) -> bool {
        match cell.try_borrow() {
            Ok(value) => self.runs_code(&value, depth + 1),
            Err(_) => true,
        }
    }

    /// A value held by native state, which may show it through a handle made
    /// for the occasion: an owner that is not one of the others. Taking an
    /// owner too few into account only looks into more values.
    fn traced_runs_code(&mut self, value: &Value, depth: u32) -> bool {
        match value {
            Value::Object(object) => {
                let owners = Shared::strong_count(object);
                let met = self.count_owner(object.address());
                met.is_none_or(|met| met == owners || met + 1 == owners)
                    && (depth >= DEPTH || self.object_runs_code(object, depth))
            }
            _ => self.runs_code(value, depth),
        }
    }

    fn object_runs_code(&mut self, object: &Object, depth: u32) -> bool {
        if object.destruction() == Destruction::Due
            || object.has_attachments()
            || !self.may_visit(1)
        {
            return true;
        }
        let (Ok(native), Ok(properties)) =
            (object.native.try_borrow(), object.properties.try_borrow())
        else {
            return true;
        };
        if let Some(native) = native.as_deref() {
            let mut runs = false;
            let seen = object.class.trace_native_values(native, &mut |value| {
                runs = runs || self.traced_runs_code(value, depth + 1);
            });
            // A `WeakMap` keeps its values on its keys, out of sight here.
            if runs || !seen || object.class.name() == "WeakMap" {
                return true;
            }
        }
        properties
            .values()
            .any(|value| self.runs_code(value, depth + 1))
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::releases_run_code;
    use crate::object::{ClassHandle, Object, ObjectIds};
    use crate::{ArrayKey, PhpArray, Value};

    struct Plain;

    impl ClassHandle for Plain {
        fn name(&self) -> &str {
            "Plain"
        }

        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    fn plain(ids: &Rc<ObjectIds>) -> crate::Shared<Object> {
        crate::Shared::new(Object::allocate(ids, Rc::new(Plain)))
    }

    fn due(ids: &Rc<ObjectIds>) -> crate::Shared<Object> {
        let object = plain(ids);
        object.expect_destructor();
        object
    }

    fn list(values: impl IntoIterator<Item = Value>) -> Value {
        let mut list = PhpArray::new();
        for value in values {
            let _ = list.push(value);
        }
        Value::Array(crate::Shared::new(list))
    }

    #[test]
    fn only_the_last_owner_counts() {
        let ids = ObjectIds::new();
        let object = due(&ids);
        let (first, second) = (Value::Object(object.clone()), Value::Object(object));
        assert!(!first.release_runs_code());
        assert!(!list([first.clone()]).release_runs_code());
        assert!(releases_run_code(&[&first, &second]));
        drop(first);
        assert!(second.release_runs_code());
    }

    #[test]
    fn owners_of_different_values_do_not_add_up() {
        let ids = ObjectIds::new();
        let (first, second) = (Value::Object(due(&ids)), Value::Object(due(&ids)));
        let (one, other) = (first.clone(), second.clone());
        assert!(!releases_run_code(&[&first, &second]));
        assert!(!releases_run_code(&[&first, &Value::Int(1), &second]));
        assert!(releases_run_code(&[&first, &second, &one]));
        drop((one, other));
        assert!(releases_run_code(&[&Value::Int(1), &second]));
    }

    #[test]
    fn a_value_goes_with_the_last_of_the_released_values_that_hold_it() {
        let ids = ObjectIds::new();
        let shared = plain(&ids);
        shared.set(ArrayKey::str("due"), Value::Object(due(&ids)));
        let rows = list([
            list([Value::Object(shared.clone())]),
            Value::Reference(crate::Shared::new(RefCell::new(Value::Object(
                shared.clone(),
            )))),
        ]);
        assert!(!rows.release_runs_code(), "`shared` is a third owner");
        drop(shared);
        assert!(rows.release_runs_code());
        let other = rows.clone();
        assert!(!rows.release_runs_code());
        drop(other);
    }

    #[test]
    fn many_shared_values_are_counted() {
        let ids = ObjectIds::new();
        let objects: Vec<_> = (0..100).map(|_| plain(&ids)).collect();
        objects[99].set(ArrayKey::str("due"), Value::Object(due(&ids)));
        let all = || list(objects.iter().cloned().map(Value::Object));
        let both = list([all(), all()]);
        assert!(!both.release_runs_code());
        drop(objects);
        assert!(both.release_runs_code());
    }

    #[test]
    fn a_large_release_is_left_to_the_interpreter() {
        let ids = ObjectIds::new();
        let kept = due(&ids);
        let numbers = |count| list((0..count).map(Value::Int));
        assert!(!numbers(200).release_runs_code());
        assert!(numbers(1000).release_runs_code());
        let mut chain = plain(&ids);
        for _ in 0..40 {
            let next = plain(&ids);
            next.set(ArrayKey::str("next"), Value::Object(chain));
            chain = next;
        }
        assert!(!Value::Object(chain.clone()).release_runs_code());
        let wide = |count| {
            let owner = || list([Value::Object(plain(&ids))]);
            let rows: Vec<_> = (0..count).map(|_| owner()).collect();
            (list(rows.iter().cloned()), rows)
        };
        let (few, _rows) = wide(20);
        assert!(!few.release_runs_code());
        let (many, _rows) = wide(40);
        assert!(many.release_runs_code(), "it counts the owners of few");
        drop(kept);
    }

    #[test]
    fn an_object_with_only_scalars_goes_quietly() {
        let ids = ObjectIds::new();
        let kept = due(&ids);
        let object = plain(&ids);
        object.set(ArrayKey::str("name"), Value::from("text"));
        assert!(!Value::Object(object.clone()).release_runs_code());
        let all = list((0..100).map(|_| Value::Object(object.clone())));
        drop(object);
        assert!(!all.release_runs_code());
        assert!(Value::Object(kept).release_runs_code());
    }

    #[test]
    fn plain_values_run_nothing_and_deep_ones_might() {
        let ids = ObjectIds::new();
        let kept = due(&ids);
        let row = list([
            Value::Int(1),
            Value::from("text"),
            Value::Object(plain(&ids)),
        ]);
        assert!(!row.release_runs_code());
        let mut nested = row;
        for _ in 0..200 {
            nested = list([nested]);
        }
        assert!(nested.release_runs_code());
        drop(kept);
    }

    #[test]
    fn a_cycle_ends_the_walk() {
        let ids = ObjectIds::new();
        let (a, b) = (plain(&ids), plain(&ids));
        a.set(ArrayKey::str("other"), Value::Object(b.clone()));
        b.set(ArrayKey::str("other"), Value::Object(a.clone()));
        let (a, b) = (Value::Object(a), Value::Object(b));
        assert!(!releases_run_code(&[&a, &b]));
    }
}
