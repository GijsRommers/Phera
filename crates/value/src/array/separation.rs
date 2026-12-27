//! Array separation keeps shared PHP references but copies an unaliased value.
//!
//! ```php
//! $a = ['GET'];
//! $v =& $a[0];
//! unset($v);
//! $b = $a;
//! $b[0] = 'POST'; // $a still contains 'GET'
//! ```

use std::rc::Rc;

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
        self.copy_with_room(copied_capacity)
    }
}

impl PhpArray {
    /// A copy with room for as many entries as `room` makes of their number.
    #[inline(always)]
    fn copy_with_room(&self, room: impl Fn(usize) -> usize) -> Self {
        let storage = match &self.storage {
            Storage::List(values) => {
                let mut copy = Vec::with_capacity(room(values.len()));
                copy.extend(values.iter().map(|value| self.copy_slot(value)));
                Storage::List(copy)
            }
            Storage::Map(map) => {
                let mut entries = super::recycle::entries(room(map.entries.len()));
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

    /// The array to fill in the elements of a literal in, with
    /// [`PhpArray::fill`]. The first time that is a copy of the constant with
    /// its keys, without room for more: few literals grow.
    #[inline(always)]
    pub fn for_filling(self: &mut Rc<Self>) -> &mut Self {
        if Rc::get_mut(self).is_none() {
            Self::copy_to_fill(self);
        }
        Rc::get_mut(self).expect("nothing else holds an array that was copied")
    }

    #[inline(never)]
    fn copy_to_fill(array: &mut Rc<Self>) {
        *array = Rc::new(array.copy_with_room(|length| length));
    }

    /// Gives the entry at `position`, which exists, another value. `false`
    /// when there is no such entry.
    #[inline(always)]
    pub fn fill(&mut self, position: usize, value: Value) -> bool {
        let slot = match &mut self.storage {
            Storage::List(values) => values.get_mut(position),
            Storage::Map(map) => map.entries.get_mut(position).map(|entry| &mut entry.value),
        };
        let Some(slot) = slot else { return false };
        *slot = Some(value);
        true
    }

    /// `Rc::make_mut`, whose check that nothing else holds the array, true for
    /// nearly every one, is made inline.
    #[inline(always)]
    pub fn separate(self: &mut Rc<Self>) -> &mut Self {
        if Rc::get_mut(self).is_none() {
            Self::leave_owners(self);
        }
        Rc::get_mut(self).expect("nothing else holds an array that was separated")
    }

    /// Weak owners, which a snapshot has, lose the array; others keep theirs.
    #[inline(never)]
    fn leave_owners(array: &mut Rc<Self>) {
        Rc::make_mut(array);
    }

    /// PHP's `array_values` shares a dense, zero-based list, including its
    /// cursor. Checking only the visible keys would also accept a map or
    /// a list with trailing holes, whose next append could skip a key.
    pub fn values_list(self: &Rc<Self>) -> Rc<Self> {
        if self.is_empty() {
            return Self::empty_rc();
        }
        if self.dead == 0 {
            match &self.storage {
                Storage::List(_)
                    if self.list_start == 0
                        && self.next_free_index() == Some(self.len() as i64) =>
                {
                    return Rc::clone(self);
                }
                Storage::Map(map) => {
                    // Every entry is live. Keep the exact iterator length
                    // so collect can fill the list without a growth check
                    // or a search for the next occupied slot per element.
                    let slots = map
                        .entries
                        .iter()
                        .map(|entry| self.copy_slot(&entry.value))
                        .collect();
                    return Rc::new(Self::from_list_slots(slots));
                }
                Storage::List(_) => {}
            }
        }
        // Renumber in insertion order, keeping live aliases just as a
        // copy-on-write separation would. The new list starts at key 0.
        Rc::new(Self::from_values(
            self.values().map(|value| self.copy_element(value)),
            self.len(),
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
            && Rc::strong_count(reference) == 1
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
                    && Rc::strong_count(reference) == 1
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
