//! A PHP array: an ordered map from integer or string keys to values.
//!
//! ```php
//! $a = [10, 20];       // a list: keys 0 and 1 are positions, not stored
//! $a['name'] = 'x';    // a string key makes it a map of key-value entries
//! unset($a[0]);        // leaves a hole; later entries keep their positions
//! $a[] = 30;           // key 2: one more than the largest integer key so far
//! ```
//!
//! The two storage shapes, both in insertion order:
//!
//! ```text
//! [10, 20, 30]             List: [Some(10), Some(20), Some(30)]
//! ['name' => 10, 7 => 20]  Map:  [('name', Some(10)), (7, Some(20))]
//!                                up to 8 slots: compare keys one by one
//!                                above 8: an index from hash(key) to position
//! ```
//!
//! A string key, or an integer key that is not the next position, turns a
//! list into a map. Unset leaves a hole, because a running foreach remembers
//! positions, so removal must not move later values (trailing holes
//! included; see php-src test gh13178_5). Holes are dropped later, when an
//! append or pop finds more holes than values, and by shift, which also
//! numbers the integer keys again and can turn a map back into a list. A
//! foreach by reference is then moved along (`walks.rs`).
//! Copy-on-write is `Rc::make_mut` on the `Rc<PhpArray>` inside a `Value`.

mod bulk;
mod drop;
mod iteration;
mod key;
mod lookup;
mod mutation;
mod pointer;
mod separation;
mod storage;
#[cfg(test)]
mod tests;
mod walks;

use crate::value::Value;
pub(crate) use drop::push_owners;
pub(crate) use key::numeric_string_key;
pub use key::{ArrayKey, KeyRef};
pub use mutation::{DistinctEntries, MapAddOutcome};
use std::fmt;
use std::rc::Rc;
use storage::Storage;
pub(crate) use storage::{hash_int_key, hash_str_bytes, hash_string_key, string_index_hash};
pub use walks::LiveWalk;
pub(crate) use walks::new_mark;

thread_local! {
    static EMPTY_ARRAY: Rc<PhpArray> = Rc::new(PhpArray::new());
}

#[derive(Default)]
pub struct PhpArray {
    storage: Storage,
    /// The key `$a[]` uses next when `has_next_free` is true: one more than the
    /// largest integer key ever inserted, stopping at `i64::MAX`.
    next_free: i64,
    /// Number of holes in `storage`.
    dead: u32,
    /// The internal pointer of `current()` and `next()`: a slot position;
    /// see `pointer.rs`.
    pos: u32,
    /// Starting integer key of `Storage::List` (0 when empty or map). Kept
    /// beside `has_next_free` so `size_of::<PhpArray>()` stays 56 bytes.
    list_start: i32,
    /// Whether any integer key has been inserted (so `next_free` is set).
    has_next_free: bool,
    /// Not zero when a `foreach` by reference walks this array, or did; see
    /// `walks.rs`.
    mark: walks::Mark,
}

impl PhpArray {
    pub fn new() -> Self {
        Self::default()
    }

    /// The pristine PHP empty array. A writer separates it through COW.
    #[inline]
    pub fn empty_rc() -> Rc<Self> {
        EMPTY_ARRAY.with(Rc::clone)
    }

    pub fn is_shared_empty(&self) -> bool {
        self.is_empty()
            && EMPTY_ARRAY
                .try_with(|empty| std::ptr::eq(self, empty.as_ref()))
                .unwrap_or(false)
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            storage: Storage::List(Vec::with_capacity(cap)),
            ..Self::default()
        }
    }

    /// Reserves entries and lookup space for an associative array.
    pub fn with_map_capacity(capacity: usize) -> Self {
        Self {
            storage: Storage::Map(storage::OrderedMap::with_capacity(capacity)),
            ..Self::default()
        }
    }

    /// Room for `capacity` entries of which `first` is the key of the first,
    /// if there is one. A list that gets a string key is allocated again as
    /// a map, so an array that starts with one is a map at once.
    pub fn with_capacity_for_key(capacity: usize, first: Option<&Value>) -> Self {
        let is_string_key = match first {
            Some(Value::InternedStr(key)) => numeric_string_key(key.as_bytes()).is_none(),
            Some(Value::String(key)) => numeric_string_key(key.as_bytes()).is_none(),
            _ => false,
        };
        Self::with_capacity_for(capacity, is_string_key)
    }

    /// Room for `capacity` entries taken from this array: a map when this
    /// array starts with a string key, as in [`Self::with_capacity_for_key`].
    pub fn with_capacity_like(&self, capacity: usize) -> Self {
        let is_string_key = match &self.storage {
            Storage::List(_) => false,
            Storage::Map(map) => map
                .entries
                .iter()
                .find(|entry| entry.value.is_some())
                .is_some_and(storage::Entry::has_string_key),
        };
        Self::with_capacity_for(capacity, is_string_key)
    }

    fn with_capacity_for(capacity: usize, is_string_key: bool) -> Self {
        if is_string_key {
            Self::with_map_capacity(capacity)
        } else {
            Self::with_capacity(capacity)
        }
    }

    /// Builds a packed list, reserving the caller's known length up front.
    pub fn from_values(values: impl IntoIterator<Item = Value>, capacity: usize) -> Self {
        let mut slots = Vec::with_capacity(capacity);
        slots.extend(values.into_iter().map(Some));
        Self::from_list_slots(slots)
    }

    /// A list of these slots. The caller has established that every slot
    /// contains a value.
    pub fn from_list_slots(slots: Vec<Option<Value>>) -> Self {
        debug_assert!(slots.iter().all(Option::is_some));
        let has_next_free = !slots.is_empty();
        let next_free = slots.len() as i64;
        Self {
            storage: Storage::List(slots),
            next_free,
            has_next_free,
            ..Self::default()
        }
    }

    /// Builds a fresh array with consecutive integer keys, starting at `start`.
    pub fn from_indexed_values(
        start: i64,
        values: impl ExactSizeIterator<Item = Value>,
    ) -> Result<Self, crate::OpError> {
        use storage::{Entry, OrderedMap};

        let count = values.len();
        if start == 0 || count == 0 {
            return Ok(Self::from_values(values, count));
        }
        let last = i64::try_from(count - 1)
            .ok()
            .and_then(|offset| start.checked_add(offset))
            .ok_or_else(|| {
                crate::OpError::error(
                    "Cannot add element to the array as the next element is already occupied",
                )
            })?;
        if let Ok(base) = i32::try_from(start) {
            let mut slots = Vec::with_capacity(count);
            slots.extend(values.map(Some));
            return Ok(Self {
                storage: Storage::List(slots),
                next_free: last.saturating_add(1),
                list_start: base,
                has_next_free: true,
                ..Self::default()
            });
        }
        let entries = values
            .enumerate()
            .map(|(offset, value)| Entry {
                key: ArrayKey::Int(start + offset as i64),
                value: Some(value),
            })
            .collect();
        Ok(Self {
            storage: Storage::Map(OrderedMap::new(entries)),
            next_free: last.saturating_add(1),
            has_next_free: true,
            ..Self::default()
        })
    }

    pub fn len(&self) -> usize {
        self.storage.len() - self.dead as usize
    }

    /// The bytes this array holds on the heap for its slots and its index
    /// (by capacity), not counting what its values point to. For the
    /// footprint of a fork (see `crate::fork::Fork::footprint`).
    pub fn heap_bytes(&self) -> usize {
        use std::mem::size_of;
        match &self.storage {
            storage::Storage::List(values) => values.capacity() * size_of::<Option<Value>>(),
            storage::Storage::Map(map) => {
                map.entries.capacity() * size_of::<storage::Entry>()
                    + map.index.as_ref().map_or(0, |index| {
                        size_of::<storage::Index>()
                            + index.positions.capacity() * (size_of::<[u32; 2]>() + 1)
                    })
            }
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The key `$a[]` would use next; see the field `next_free`.
    #[inline(always)]
    pub fn next_free_index(&self) -> Option<i64> {
        self.has_next_free.then_some(self.next_free)
    }

    #[inline(always)]
    pub(super) fn set_next_free(&mut self, value: i64) {
        self.next_free = value;
        self.has_next_free = true;
    }

    /// `array_is_list`: keys 0, 1, 2, ... in order. A list with holes is not
    /// one, and a map can be one: `$a = ['x' => 1, 0 => 2]; unset($a['x']);`
    pub fn is_list(&self) -> bool {
        if self.dead == 0
            && let Storage::List(values) = &self.storage
        {
            return self.list_start == 0 || values.is_empty();
        }
        self.keys()
            .enumerate()
            .all(|(index, key)| key == ArrayKey::Int(index as i64))
    }
}

impl fmt::Debug for PhpArray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl FromIterator<(ArrayKey, Value)> for PhpArray {
    /// Reserves once when the iterator knows its length.
    fn from_iter<T: IntoIterator<Item = (ArrayKey, Value)>>(iter: T) -> Self {
        let iter = iter.into_iter();
        let mut array = Self::with_capacity(iter.size_hint().0);
        for (key, value) in iter {
            array.insert(key, value);
        }
        array
    }
}
