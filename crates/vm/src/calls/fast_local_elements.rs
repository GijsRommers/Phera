//! Reads of an element of a local array, in the interpreter loop.
//!
//! ```php
//! $type = $row['type'];                   // Fetch, Read
//! if (isset($data[$field])) { ... }       // Fetch, Isset
//! $name = $options['name'] ?? 'default';  // Fetch, Quiet
//! if (empty($cache[$group][$key])) { ... } // Fetch, Empty
//! ```
//!
//! The path starts at a register that holds an array and walks up to
//! [`MOST_KEYS`] integer or string keys through arrays. A read gives the
//! element's value. `isset`, `??` and `empty` give the value too, or null
//! when a key is missing, and the instruction after them tests it, as the
//! VM's `Fetch` does.
//!
//! Everything else goes to the VM ([`Step::Slow`]):
//! - a missing element in a plain read, which warns;
//! - a key that is not an integer or a string;
//! - a level that is not an array (a string offset, an `ArrayAccess`
//!   object, null);
//! - a function with a dynamic scope (`$$name`, `extract`).

use phera_bytecode::{FetchMode, PathBase, PathId, Reg, Step as PathStep};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::element_writes::MOST_KEYS;

impl Machine<'_> {
    /// `Fetch` of an element of a local array, in `mode`.
    #[inline(never)]
    pub(super) fn fetch_local_element<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        (path, mode): (PathId, FetchMode),
    ) -> Step {
        let value = match (self.local_element(position, path), mode) {
            (Some(Some(element)), _) => element,
            (Some(None), FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty) => Value::Null,
            _ => return Step::Slow,
        };
        self.store_quiet::<GUARDED>(position, destination, value)
    }

    /// The element `path` names in a local array: `Some(None)` when a key
    /// on the way is missing, `None` for a path or a value that is not
    /// this shape. The root and final element may be PHP references.
    pub(super) fn local_element(&self, position: Position, path: PathId) -> Option<Option<Value>> {
        let function = self.code.function(position.frame.function);
        if function.dynamic_scope {
            return None;
        }
        let body = function.paths.get(path.index())?;
        let PathBase::Register(root) = body.base else {
            return None;
        };
        if body.steps.is_empty() || body.steps.len() > MOST_KEYS {
            return None;
        }
        let base = position.frame.base();
        let [Some(root)] = self.registers.window(base + root.index(), 1) else {
            return None;
        };
        let root = root.try_deref().ok()?;
        let array = match &*root {
            Value::EmptyArray => {
                for step in &body.steps {
                    let PathStep::Index(register) = *step else {
                        return None;
                    };
                    self.array_key_ref(position, register)?;
                }
                return Some(None);
            }
            Value::Array(array) => array,
            _ => return None,
        };
        let mut keys = [None; MOST_KEYS];
        for (slot, step) in keys.iter_mut().zip(&body.steps) {
            let PathStep::Index(register) = *step else {
                return None;
            };
            *slot = Some(self.array_key_ref(position, register)?);
        }
        let (last, levels) = keys[..body.steps.len()].split_last()?;
        let mut current = &**array;
        for key in levels {
            current = match (*key)?.get(current) {
                Some(Value::Array(inner)) => inner,
                Some(Value::EmptyArray) | None => return Some(None),
                Some(_) => return None,
            };
        }
        match (*last)?.get(current) {
            Some(value) => Some(Some(value.try_deref().ok()?.clone())),
            None => Some(None),
        }
    }
}
