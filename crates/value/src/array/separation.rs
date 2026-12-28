//! Array separation keeps shared PHP references but copies an unaliased value.
//!
//! ```php
//! $a = ['GET'];
//! $v =& $a[0];
//! unset($v);
//! $b = $a;
//! $b[0] = 'POST'; // $a still contains 'GET'
//! ```

use crate::Shared;

use super::storage::{Entry, OrderedMap, Storage};
use super::{ArrayKey, PhpArray};
use crate::value::Value;

/// Room for the entries of a copy. A shared array is copied because it is
/// about to change, often by appending: a few free slots save moving all
/// the entries right after copying them.
fn copied_capacity(length: usize) -> usize {
    (length + 1).next_multiple_of(4)
}

impl Clone for PhpArray {
    fn clone(&self) -> Self {
        let storage = match &self.storage {
            Storage::List(values) => {
                let mut copy = Vec::with_capacity(copied_capacity(values.len()));
                copy.extend(values.iter().map(|value| self.copy_slot(value)));
                Storage::List(copy)
            }
            Storage::Map(map) => {
                let mut entries = super::recycle::entries(copied_capacity(map.entries.len()));
                entries.extend(map.entries.iter().map(|entry| Entry {
                    key: entry.key.clone(),
                    value: self.copy_slot(&entry.value),
                }));
                Storage::Map(OrderedMap {
                    entries,
                    index: map.index.clone(),
                })
            }
        };
        let mut copy = Self {
            storage,
            next_free: self.next_free,
            dead: self.dead,
            pos: self.copied_pointer(),
            list_start: self.list_start,
            meta: self.meta & 1,
            mark: self.mark.of_copy(),
        };
        copy.charge_initial();
        copy
    }
}

impl PhpArray {
    /// `Shared::make_mut`, whose check that nothing else holds the array, true for
    /// nearly every one, is made inline.
    #[inline(always)]
    pub fn separate(array: &mut Shared<Self>) -> &mut Self {
        if Shared::get_mut(array).is_none() {
            Self::leave_owners(array);
        }
        Shared::get_mut(array).expect("nothing else holds an array that was separated")
    }

    /// Weak owners, which a snapshot has, lose the array; others keep theirs.
    #[inline(never)]
    fn leave_owners(array: &mut Shared<Self>) {
        Shared::make_mut(array);
    }

    /// PHP's `array_values` shares a dense, zero-based list, including its
    /// cursor. Checking only the visible keys would also accept a map or
    /// a list with trailing holes, whose next append could skip a key.
    pub fn values_list(array: &Shared<Self>) -> Shared<Self> {
        if array.is_empty() {
            return Self::empty_rc();
        }
        if array.dead == 0 {
            match &array.storage {
                Storage::List(_)
                    if array.list_start == 0
                        && array.next_free_index() == Some(array.len() as i64) =>
                {
                    return Shared::clone(array);
                }
                Storage::Map(map) => {
                    // Every entry is live. Keep the exact iterator length
                    // so collect can fill the list without a growth check
                    // or a search for the next occupied slot per element.
                    let slots = map
                        .entries
                        .iter()
                        .map(|entry| array.copy_slot(&entry.value))
                        .collect();
                    return Shared::new(Self::from_list_slots(slots));
                }
                Storage::List(_) => {}
            }
        }
        // Renumber in insertion order, keeping live aliases just as a
        // copy-on-write separation would. The new list starts at key 0.
        Shared::new(Self::from_values(
            array.values().map(|value| array.copy_element(value)),
            array.len(),
        ))
    }

    #[inline(always)]
    pub(super) fn copy_slot(&self, slot: &Option<Value>) -> Option<Value> {
        slot.as_ref().map(|value| self.copy_element(value))
    }

    /// Copy an element into a fresh PHP array, retaining shared references
    /// and unwrapping an unaliased reference as on array separation.
    // Keep the tag check in the copy loop. Returning a Value from a call
    // for every element forces a stack round trip before the list store.
    #[inline(always)]
    pub fn copy_element(&self, value: &Value) -> Value {
        if let Value::Reference(reference) = value
            && Shared::strong_count(reference) == 1
            && let Ok(inner) = reference.try_borrow()
            && !matches!(&*inner, Value::Array(array) if std::ptr::eq(array.as_ref(), self))
        {
            return inner.clone();
        }
        value.clone()
    }

    /// A new binding to an unaliased element must be installed in the
    /// writable array, which may still share its storage with a by-value copy.
    pub fn get_for_reference_binding(&self, key: &ArrayKey) -> Option<Value> {
        self.get(key).map(|value| self.copy_element(value))
    }

    /// Clones the array in a single pass while transforming each element,
    /// preserving copy-on-write unaliasing of sole-owner references, next free
    /// key, dead count, and internal cursor position. No loop by reference
    /// goes on in it unless the caller says so.
    pub fn clone_mapped(&self, mut map: impl FnMut(&Value) -> Value) -> Self {
        let mut map_slot = |slot: &Option<Value>| {
            slot.as_ref().map(|value| {
                if let Value::Reference(reference) = value
                    && Shared::strong_count(reference) == 1
                    && let Ok(inner) = reference.try_borrow()
                    && !matches!(&*inner, Value::Array(array) if std::ptr::eq(array.as_ref(), self))
                {
                    map(&inner)
                } else {
                    map(value)
                }
            })
        };
        let storage = match &self.storage {
            Storage::List(values) => Storage::List(values.iter().map(&mut map_slot).collect()),
            Storage::Map(map_data) => Storage::Map(OrderedMap {
                entries: map_data
                    .entries
                    .iter()
                    .map(|entry| Entry {
                        key: entry.key.clone(),
                        value: map_slot(&entry.value),
                    })
                    .collect(),
                index: map_data.index.clone(),
            }),
        };
        let mut copy = Self {
            storage,
            next_free: self.next_free,
            dead: self.dead,
            pos: self.copied_pointer(),
            list_start: self.list_start,
            meta: self.meta & 1,
            mark: Default::default(),
        };
        copy.charge_initial();
        copy
    }
}
