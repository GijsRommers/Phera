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

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::rc::Rc;

use smallvec::SmallVec;

use crate::cycles::AddressHasher;
use crate::destruction::Destruction;
use crate::object::Object;
use crate::value::Value;

/// How deep the walk goes: it recurses, and a release does not.
const DEPTH: u32 = 64;
/// How many shared values are found by looking through a short list.
const LISTED: usize = 8;

impl Value {
    /// Whether giving up this owner would run PHP code (a destructor, a
    /// `finally` block of a generator, the close of a stream). Two tests for a
    /// value that has another owner, or owns nothing.
    #[inline]
    pub fn release_runs_code(&self) -> bool {
        owners(self) == 1 && walk(&[self])
    }
}

/// The same for giving up one owner of each of `values`, where some may hold
/// what others do.
///
/// Usually none of them goes. The first that does has all its owners among
/// `values`, so nothing goes when each has more owners than that.
#[inline]
pub fn releases_run_code<'a>(values: impl IntoIterator<Item = &'a Value>) -> bool {
    let mut held = SmallVec::<[&Value; LISTED]>::new();
    let mut fewest = usize::MAX;
    for value in values {
        let owners = owners(value);
        if owners != usize::MAX {
            fewest = fewest.min(owners);
            held.push(value);
        }
    }
    fewest <= held.len() && walk(&held)
}

#[inline(never)]
fn walk(values: &[&Value]) -> bool {
    let mut release = Release::default();
    values.iter().any(|value| release.runs_code(value, 0))
}

/// How many owners a value has; no limit for one that has nothing to release.
#[inline]
fn owners(value: &Value) -> usize {
    match value {
        Value::Array(array) => Rc::strong_count(array),
        Value::Object(object) => Rc::strong_count(object),
        Value::Reference(cell) => Rc::strong_count(cell),
        Value::Resource(resource) => Rc::strong_count(resource),
        _ => usize::MAX,
    }
}

/// The owners met so far of the values that have more than one.
#[derive(Default)]
struct Release {
    listed: SmallVec<[(usize, usize); LISTED]>,
    others: HashMap<usize, usize, BuildHasherDefault<AddressHasher>>,
}

impl Release {
    /// Whether the owner that is given up now is the last one of `owners`.
    #[inline]
    fn is_last(&mut self, address: usize, owners: usize) -> bool {
        owners == 1 || self.count_owner(address) == owners
    }

    fn count_owner(&mut self, address: usize) -> usize {
        let known = self.listed.iter().position(|&(known, _)| known == address);
        let met = match known {
            Some(at) => &mut self.listed[at].1,
            None if self.listed.len() < LISTED => {
                self.listed.push((address, 1));
                return 1;
            }
            None => self.others.entry(address).or_default(),
        };
        *met += 1;
        *met
    }

    fn runs_code(&mut self, value: &Value, depth: u32) -> bool {
        match value {
            Value::Array(array) => {
                self.is_last(Rc::as_ptr(array) as usize, Rc::strong_count(array))
                    && (depth >= DEPTH
                        || array.values().any(|value| self.runs_code(value, depth + 1)))
            }
            Value::Object(object) => {
                self.is_last(object.address(), Rc::strong_count(object))
                    && (depth >= DEPTH || self.object_runs_code(object, depth))
            }
            Value::Reference(cell) => {
                self.is_last(Rc::as_ptr(cell) as usize, Rc::strong_count(cell))
                    && (depth >= DEPTH || self.cell_runs_code(cell, depth))
            }
            Value::Resource(resource) => {
                self.is_last(Rc::as_ptr(resource) as usize, Rc::strong_count(resource))
            }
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
                let (met, owners) = (self.count_owner(object.address()), Rc::strong_count(object));
                (met == owners || met + 1 == owners)
                    && (depth >= DEPTH || self.object_runs_code(object, depth))
            }
            _ => self.runs_code(value, depth),
        }
    }

    fn object_runs_code(&mut self, object: &Object, depth: u32) -> bool {
        if object.destruction() == Destruction::Due || object.has_attachments() {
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

    fn plain(ids: &Rc<ObjectIds>) -> Rc<Object> {
        Rc::new(Object::allocate(ids, Rc::new(Plain)))
    }

    fn due(ids: &Rc<ObjectIds>) -> Rc<Object> {
        let object = plain(ids);
        object.expect_destructor();
        object
    }

    fn list(values: impl IntoIterator<Item = Value>) -> Value {
        let mut list = PhpArray::new();
        for value in values {
            let _ = list.push(value);
        }
        Value::Array(Rc::new(list))
    }

    #[test]
    fn only_the_last_owner_counts() {
        let ids = ObjectIds::new();
        let object = due(&ids);
        let (first, second) = (Value::Object(object.clone()), Value::Object(object));
        assert!(!first.release_runs_code());
        assert!(!list([first.clone()]).release_runs_code());
        assert!(releases_run_code([&first, &second]));
        drop(first);
        assert!(second.release_runs_code());
    }

    #[test]
    fn a_value_goes_with_the_last_of_the_released_values_that_hold_it() {
        let ids = ObjectIds::new();
        let shared = plain(&ids);
        shared.set(ArrayKey::str("due"), Value::Object(due(&ids)));
        let rows = list([
            list([Value::Object(shared.clone())]),
            Value::Reference(Rc::new(RefCell::new(Value::Object(shared.clone())))),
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
        assert!(!releases_run_code([&a, &b]));
    }
}
