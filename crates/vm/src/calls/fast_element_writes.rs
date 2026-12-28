//! Writes of an array element, in the interpreter loop.
//!
//! ```php
//! $row['id'] = $id;                  // AssignPath of a local array
//! $this->items[$key] = $value;       // AssignPath of an array property
//! $total = $map[$a][$b] = $count;    // AssignPathFromLocal, the value kept
//! ```
//!
//! The array is a local variable, or a declared property of `$this` or of
//! an object in a register, reached through the instruction's property
//! site as reads of such elements are; a property at the end of a chain or
//! a static property is found by name (`fast_places`). The write is a plain
//! one (`crate::element_writes`): up to three integer, string or bool keys.
//! Anything else answers [`Step::Slow`] with nothing changed.
//!
//! The element's old value is let go of here, once the array is no longer
//! lent. The guarded loop (some object has a destructor due) looks for a
//! destructor that became due after each of these steps.

use phera_value::Shared;
use std::cell::RefCell;

use phera_bytecode::{Path, PathBase, PathId, Reg, Step as PathStep};
use phera_value::{KeyRef, PhpArray, Value};

use crate::calls::element_write_steps::in_local;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::element_writes::{Keys, NO_KEYS};
use crate::fast::{duplicate, store};

impl Machine<'_> {
    /// Whether an array that a write through `path` changes is the one in the
    /// reference `cell`: `$a['k'] = $b` with `$b = &$a` puts the array in
    /// itself, which is for the VM.
    #[cold]
    fn changes_array_of(
        &self,
        position: Position,
        path: &Path,
        cell: &Shared<RefCell<Value>>,
    ) -> bool {
        let PathBase::Register(root) = path.base else {
            return false;
        };
        let Some(Some(root)) = self
            .registers
            .stored_at(position.frame.base() + root.index())
        else {
            return false;
        };
        let mut room = NO_KEYS;
        // A key that is a reference, too: the VM can write any element.
        let Some(keys) = self.write_keys(position, &path.steps, &mut room) else {
            return true;
        };
        let levels = match keys.split_last() {
            Some((_, levels)) => Some(levels),
            None => keys.before_append(),
        };
        levels.is_some_and(|levels| leads_through(root, levels, cell))
    }

    /// `AssignPath`, or with `result` `AssignPathFromLocal`, of an array
    /// element.
    #[inline(never)]
    pub(super) fn assign_element<const GUARDED: bool>(
        &mut self,
        position: Position,
        (path, body): (PathId, &Path),
        (source, result): (Reg, Option<Reg>),
    ) -> Step {
        let base = position.frame.base();
        // The result register is checked first: once the element is
        // written, the value must be stored.
        if result.is_some_and(|result| self.registers.stored_at(base + result.index()).is_none()) {
            return Step::Slow;
        }
        let value = match self.registers.stored_at(base + source.index()) {
            Some(Some(Value::Reference(cell))) => match &*cell.borrow() {
                Value::Array(_) if self.changes_array_of(position, body, cell) => {
                    return Step::Slow;
                }
                value => duplicate(value),
            },
            Some(Some(value)) => duplicate(value),
            _ => return Step::Slow,
        };
        let result = result.map(|register| (register, duplicate(&value)));
        let mut value = Some(value);
        let write = |root: &mut Value, keys: &Keys<'_>| keys.write(root, &mut value);
        let mut old = match (body.base, body.steps.as_slice()) {
            (PathBase::Register(root), steps @ [PathStep::Index(_) | PathStep::Append, ..]) => {
                in_local(&mut self.registers.tail_mut(base), root, steps, write)
            }
            _ => self.in_property(position, path, body, write),
        };
        if old.is_none() && value.is_some() {
            self.fill_static_site(position, path, body);
            old = self.assign_distant_element(position, body, &mut value);
        }
        let Some(old) = old else {
            return Step::Slow;
        };
        drop(old);
        if let Some((register, value)) = result {
            let _ = store::<GUARDED, _>(&mut self.registers.tail_mut(base), register, value);
        }
        Step::Done(position.ip)
    }

    /// The writes that need the property at the end of a chain, a static
    /// property, or an object with native dimensions.
    #[cold]
    #[inline(never)]
    fn assign_distant_element(
        &mut self,
        position: Position,
        body: &Path,
        value: &mut Option<Value>,
    ) -> Option<Value> {
        // Nothing but elements of a local: tried already.
        if matches!(body.base, PathBase::Register(_))
            && body
                .steps
                .iter()
                .all(|step| matches!(step, PathStep::Index(_) | PathStep::Append))
        {
            return None;
        }
        if let Some(old) = self.write_element_at(position, body, value) {
            return Some(old);
        }
        if !self.classes.has_dimensions {
            return None;
        }
        self.write_native_property_element(position, body, value.take()?)
    }
}

/// Whether `value`, or an array found in it at the first of `levels`, at the
/// second in that one and so on, is held by the reference `cell`.
fn leads_through(value: &Value, levels: &[KeyRef<'_>], cell: &Shared<RefCell<Value>>) -> bool {
    match value {
        Value::Reference(held) => {
            Shared::ptr_eq(held, cell)
                || held
                    .try_borrow()
                    .is_ok_and(|value| leads_through(&value, levels, cell))
        }
        Value::Array(array) => levels.split_first().is_some_and(|(key, levels)| {
            key.get(array)
                .is_some_and(|value| leads_through(value, levels, cell))
        }),
        _ => false,
    }
}

/// `$array[$key] = $value` of an array held in a local, as the loop's
/// `AssignPath` writes it in place: an integer or string key, the element
/// not a PHP reference (a shared array is separated first). The replaced
/// element, or `Err` with nothing changed. For the direct forms of
/// `phera-native-gen`, which write arrays only in their own locals.
#[inline(always)]
pub(crate) fn write_local_index(
    array: &mut Shared<PhpArray>,
    key: &Value,
    value: Value,
) -> Result<Option<Value>, Value> {
    let Some(key) = KeyRef::of(key) else {
        return Err(value);
    };
    let (element, _) = phera_value::PhpArray::separate(array).element_or_null(key);
    if element.is_reference() {
        return Err(value);
    }
    Ok(Some(std::mem::replace(element, value)))
}
