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
use std::cell::RefCell;

use super::ahead::is_ahead;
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
        self.copy_with_room(0)
    }
}

impl PhpArray {
    /// A separated copy, with room for `extra` entries that are added next.
    pub(super) fn copy_with_room(&self, extra: usize) -> Self {
        self.copy_with(|length| copied_capacity(length + extra))
    }

    /// A copy with room for as many entries as `room` makes of their number.
    #[inline(always)]
    fn copy_with(&self, room: impl Fn(usize) -> usize) -> Self {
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
    /// its keys and room for four elements: few literals grow further.
    #[inline(always)]
    pub fn for_filling(array: &mut Shared<Self>) -> &mut Self {
        if Shared::get_mut(array).is_none() {
            Self::copy_to_fill(array);
        }
        Shared::get_mut(array).expect("nothing else holds an array that was copied")
    }

    #[inline(never)]
    fn copy_to_fill(array: &mut Shared<Self>) {
        *array = Shared::new(array.copy_with(|length| length.max(4)));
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
        // One match on the tag, also for the values that are no reference.
        match value {
            Value::Reference(reference) => self.copy_reference(reference),
            value => value.duplicate(),
        }
    }

    #[inline(never)]
    fn copy_reference(&self, reference: &Shared<RefCell<Value>>) -> Value {
        if Shared::strong_count(reference) == 1
            && let Ok(inner) = reference.try_borrow()
            && !matches!(&*inner, Value::Array(array) if std::ptr::eq(array.as_ref(), self))
        {
            return inner.clone();
        }
        Value::Reference(reference.clone())
    }

    /// The entries for another array, each value as [`Self::copy_element`]
    /// gives it. A function that puts elements of its argument in its result
    /// takes them from here: with `iter()` and `clone()`, a reference that
    /// ended would still tie the result to the argument.
    ///
    /// ```php
    /// $list = [1, 2];
    /// foreach ($list as &$entry) {}
    /// unset($entry);                 // only $list holds the references now
    /// $copy = array_filter($list);
    /// $copy[0] = 5;                  // $list[0] is still 1
    /// ```
    #[inline]
    pub fn copied_entries(&self) -> impl Iterator<Item = (ArrayKey, Value)> + '_ {
        self.iter()
            .map(|(key, value)| (key, self.copy_element(value)))
    }

    /// The values of [`Self::copied_entries`].
    #[inline]
    pub fn copied_values(&self) -> impl Iterator<Item = Value> + '_ {
        self.values().map(|value| self.copy_element(value))
    }

    /// The entries for a function that PHP lets change the array of a
    /// variable in place, such as `array_multisort()`, and that puts a new
    /// array there. When nothing else holds the array its references stay;
    /// otherwise PHP separates it first, as [`Self::copied_entries`] does.
    ///
    /// ```php
    /// $list = [2, 1];
    /// foreach ($list as &$entry) {}
    /// unset($entry);
    /// array_multisort($list);
    /// $padded = array_pad($list, 3, 0);
    /// $list[1] = 9;                  // $padded[1] is 9 too
    /// ```
    pub fn entries_in_place(array: &Shared<Self>) -> impl Iterator<Item = (ArrayKey, Value)> + '_ {
        let is_shared = Shared::strong_count(array) != 1;
        array.iter().map(move |(key, value)| match is_shared {
            true => (key, array.copy_element(value)),
            false => (key, value.clone()),
        })
    }

    /// For an array in which `unset` finds nothing to take out. PHP makes it
    /// the variable's own first, and that ends the references which nothing
    /// but the array holds:
    ///
    /// ```php
    /// foreach ($list as &$entry) {}
    /// unset($entry);
    /// $copy = $list;
    /// unset($list['x']);      // no longer the array of $copy
    /// ```
    ///
    /// Here the array stays shared when PHP code cannot tell. A large one is
    /// not searched: it is copied once, as in PHP, however many keys are
    /// missing after that.
    #[inline]
    pub fn separate_for_nothing(array: &mut Shared<Self>) {
        if Shared::strong_count(array) > 1 && !array.may_stay_shared() {
            Self::leave_owners(array);
        }
    }

    #[inline(never)]
    fn may_stay_shared(&self) -> bool {
        const SEARCHED: usize = 256;
        self.len() <= SEARCHED && !self.values().any(Value::is_reference)
    }

    /// A new binding to an unaliased element must be installed in the
    /// writable array, which may still share its storage with a by-value copy.
    pub fn get_for_reference_binding(&self, key: &ArrayKey) -> Option<Value> {
        self.get(key).map(|value| self.copy_element(value))
    }

    /// Clones the array in a single pass while transforming each element,
    /// preserving copy-on-write unaliasing of sole-owner references, next free
    /// key, dead count, and internal cursor position. No loop by reference
    /// goes on in it unless the caller says so; `map` gets the references
    /// that such a loop made for later rounds.
    pub fn clone_mapped(&self, mut map: impl FnMut(&Value) -> Value) -> Self {
        let mut map_slot = |slot: &Option<Value>| {
            slot.as_ref().map(|value| {
                if let Value::Reference(reference) = value
                    && Shared::strong_count(reference) == 1
                    && !is_ahead(reference)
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
