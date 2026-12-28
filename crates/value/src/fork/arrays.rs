//! Arrays in a fork: shared unless something inside must be copied.
//!
//! ```php
//! $routes = ['home' => '/', 'posts' => '/posts'];   // shared by every fork
//! $services = ['mailer' => new Mailer];             // copied: holds an object
//! $nested = ['a' => ['b' => [$counter = new C]]];   // copied, all three levels
//! ```
//!
//! An array is a value, so a fork may keep using the snapshot's array as
//! long as it holds nothing with identity: a write copies it first, as any
//! write to a shared array does. An array that holds an object or a
//! reference, directly or in a nested array, is rebuilt with the copies.
//! The rebuilt array is a clone of the original, so its internal pointer
//! and next free key stay as they were.
//!
//! Nested arrays are visited with an explicit stack, children before their
//! parent, and each distinct array (by address) is handled once, so arrays
//! that share storage still share it in the fork. Every array is scanned
//! exactly once, when it is pushed: the scan collects the nested arrays
//! that still need a visit and remembers whether anything in it must be
//! copied.

use crate::{Shared, WeakValue};

use foldhash::HashMap;
use smallvec::SmallVec;

use super::Fork;
use crate::array::{LiveWalk, PhpArray, new_mark};
use crate::value::Value;

/// An array being visited, with the nested arrays still to visit.
struct Visit {
    array: Shared<PhpArray>,
    children: SmallVec<[Shared<PhpArray>; 4]>,
}

/// One scan of `array`'s values: the nested arrays that still need a visit
/// (not proven pure, not copied yet), and whether the array holds anything
/// with identity (an object, a reference or a resource, directly or through
/// an already-copied nested array).
fn scan(
    array: &PhpArray,
    pure: Option<&HashMap<usize, WeakValue<PhpArray>>>,
    done: &HashMap<usize, Shared<PhpArray>>,
) -> (SmallVec<[Shared<PhpArray>; 4]>, bool) {
    let mut children = SmallVec::new();
    // A loop by reference goes on in the fork's own copy.
    let mut has_identity = array.walked_mark().is_some();
    for value in array.values() {
        match value {
            Value::Array(child) => {
                let addr = address(child);
                if pure.is_some_and(|set| set.contains_key(&addr)) {
                    continue;
                }
                if let Some(done) = done.get(&addr) {
                    if !Shared::ptr_eq(done, child) {
                        has_identity = true;
                    }
                    continue;
                }
                children.push(child.clone());
            }
            Value::Object(_) | Value::Reference(_) | Value::Resource(_) => {
                has_identity = true;
            }
            _ => {}
        }
    }
    (children, has_identity)
}

impl Fork<'_> {
    /// The fork's version of an array: the same `Shared` when nothing inside
    /// needs copying, otherwise a rebuilt clone.
    pub fn array(&mut self, root: &Shared<PhpArray>) -> Shared<PhpArray> {
        let root_addr = address(root);
        let pure = self.pure_arrays;
        if pure.is_some_and(|set| set.contains_key(&root_addr)) {
            return root.clone();
        }
        if let Some(done) = self.arrays.get(&root_addr) {
            return done.clone();
        }
        let (children, has_identity) = scan(root, pure, &self.arrays);
        if children.is_empty() {
            let copy = match has_identity {
                true => self.rebuilt(root),
                false => root.clone(),
            };
            self.arrays.insert(root_addr, copy.clone());
            return copy;
        }
        let mut stack: SmallVec<[Visit; 4]> = SmallVec::new();
        stack.push(Visit {
            array: root.clone(),
            children,
        });
        let mut last_copy = None;
        while let Some(visit) = stack.last_mut() {
            if let Some(child) = visit.children.pop() {
                let child_addr = address(&child);
                if !pure.is_some_and(|set| set.contains_key(&child_addr))
                    && !self.arrays.contains_key(&child_addr)
                {
                    let (grandchildren, _) = scan(&child, pure, &self.arrays);
                    stack.push(Visit {
                        array: child,
                        children: grandchildren,
                    });
                }
                continue;
            }
            let Some(visit) = stack.pop() else { break };
            let copy = self.copy_array(&visit.array);
            self.arrays.insert(address(&visit.array), copy.clone());
            if stack.is_empty() {
                last_copy = Some(copy);
            }
        }
        last_copy.unwrap_or_else(|| root.clone())
    }

    /// One array whose nested arrays have all been handled.
    fn copy_array(&mut self, array: &Shared<PhpArray>) -> Shared<PhpArray> {
        let changes = array.walked_mark().is_some()
            || array.values().any(|value| match value {
                Value::Array(child) => self
                    .arrays
                    .get(&address(child))
                    .is_some_and(|copy| !Shared::ptr_eq(copy, child)),
                Value::Object(_) | Value::Reference(_) | Value::Resource(_) => true,
                _ => false,
            });
        if !changes {
            return array.clone();
        }
        self.rebuilt(array)
    }

    /// The array with the fork's version of each element.
    fn rebuilt(&mut self, array: &Shared<PhpArray>) -> Shared<PhpArray> {
        let mut copy = array.clone_mapped(|value| {
            if needs_copy(value) {
                self.value(value)
            } else {
                value.clone()
            }
        });
        if let Some(mark) = array.walked_mark() {
            copy.set_mark(self.mark(mark));
        }
        Shared::new(copy)
    }

    /// The mark that the copy of a walked array has (see `array/walks.rs`):
    /// the same for the array and for the loop, whichever is copied first.
    fn mark(&mut self, original: u32) -> u32 {
        if let Some((_, copy)) = self.marks.iter().find(|(known, _)| *known == original) {
            return *copy;
        }
        let copy = new_mark();
        self.marks.push((original, copy));
        copy
    }

    /// The fork's version of a running `foreach` by reference.
    pub fn live_walk(&mut self, walk: &LiveWalk) -> LiveWalk {
        walk.fork(|mark| self.mark(mark))
    }
}

/// Whether a value may differ in the fork: anything but a scalar or string.
pub(super) fn needs_copy(value: &Value) -> bool {
    matches!(
        value,
        Value::Array(_) | Value::Object(_) | Value::Reference(_) | Value::Resource(_)
    )
}

fn address(array: &Shared<PhpArray>) -> usize {
    Shared::as_ptr(array) as usize
}

/// Nested arrays deeper than this are taken to hold something with identity.
const MAX_DEPTH: usize = 64;

/// Whether an array holds nothing with identity, also in nested arrays.
/// `known` remembers the answers by address.
pub(super) fn is_pure(array: &PhpArray, known: &mut HashMap<usize, bool>, depth: usize) -> bool {
    depth < MAX_DEPTH
        && array.values().all(|value| match value {
            Value::Object(_) | Value::Reference(_) | Value::Resource(_) => false,
            Value::Array(child) => match known.get(&address(child)) {
                Some(&pure) => pure,
                None => {
                    let pure = is_pure(child, known, depth + 1);
                    known.insert(address(child), pure);
                    pure
                }
            },
            _ => true,
        })
}
