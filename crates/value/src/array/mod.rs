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
//! Copy-on-write is `Shared::make_mut` on the `Shared<PhpArray>` inside a `Value`.

mod ahead;
mod bulk;
mod drop;
mod iteration;
mod key;
mod lookup;
mod mutation;
mod pointer;
mod recycle;
mod separation;
mod shape;
mod storage;
#[cfg(test)]
mod tests;
mod walks;

use crate::Shared;
use crate::value::Value;
pub(crate) use ahead::copy_ahead;
pub use ahead::{forget_dead_references, reference_taken};
pub(crate) use drop::{is_inert, push_owners};
pub(crate) use key::numeric_string_key;
pub use key::{ArrayKey, KeyRef};
pub use mutation::{DistinctEntries, MapAddOutcome};
pub use shape::RowShape;
use std::fmt;
use storage::Storage;
pub(crate) use storage::{hash_int_key, hash_str_bytes, hash_string_key, string_index_hash};
pub(crate) use walks::new_mark;
pub use walks::{LiveRound, LiveWalk};

thread_local! {
    static EMPTY_ARRAY: Shared<PhpArray> = Shared::new(PhpArray::new());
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
    /// Starting integer key of `Storage::List` (0 when empty or map).
    list_start: i32,
    /// Bit 0: `has_next_free`. Bits 1..=7: non-zero 7-bit tag of the request
    /// charged for `heap_bytes()` (`0` = untracked). Packed into one byte so
    /// `mark` keeps all 24 bits and `size_of::<PhpArray>()` stays 56 bytes.
    meta: u8,
    /// Not zero when a `foreach` by reference walks this array, or did; see
    /// `walks.rs`.
    mark: walks::Mark,
}

const _: () = assert!(std::mem::size_of::<PhpArray>() == 56);

const NEXT_FREE_BIT: u8 = 1;

/// Check large reservations before allocating. Small vectors still count
/// towards the live total, but do not need a separate preflight.
const PREFLIGHT_BYTES: usize = 512;

#[inline]
fn reserve_slots<T>(count: usize) -> Option<Vec<T>> {
    let bytes = count.saturating_mul(std::mem::size_of::<T>());
    if bytes < PREFLIGHT_BYTES {
        return Some(Vec::with_capacity(count));
    }
    crate::memory::growth_capacity(0, 0, bytes, bytes)?;
    let mut slots = Vec::new();
    slots.try_reserve_exact(count).ok()?;
    Some(slots)
}

#[cold]
#[inline(never)]
fn grow_list_and_push(values: &mut Vec<Option<Value>>, meta: &mut u8, value: Option<Value>) {
    let old = (
        values.capacity() * size_of::<Option<Value>>(),
        values.as_ptr() as usize,
    );
    // Callers such as element_or_null immediately borrow the new slot.
    // Complete this insertion and report any failure at the VM boundary.
    values.push(value);
    sync_bytes_slow(
        meta,
        old,
        (
            values.capacity() * size_of::<Option<Value>>(),
            values.as_ptr() as usize,
        ),
    );
}

#[inline(always)]
pub(super) fn push_list_tracked(
    values: &mut Vec<Option<Value>>,
    meta: &mut u8,
    value: Option<Value>,
) {
    if values.len() < values.capacity() {
        values.push(value);
    } else {
        grow_list_and_push(values, meta, value);
    }
}

#[cold]
#[inline(never)]
fn sync_bytes_slow(meta: &mut u8, old: (usize, usize), new: (usize, usize)) {
    let owner = crate::memory::resize_array(*meta >> 1, old, new);
    *meta = (*meta & NEXT_FREE_BIT) | (owner << 1);
}

impl PhpArray {
    #[inline(always)]
    pub(super) fn has_next_free(&self) -> bool {
        self.meta & NEXT_FREE_BIT != 0
    }

    #[inline(always)]
    pub(super) fn set_has_next_free(&mut self, value: bool) {
        if value {
            self.meta |= NEXT_FREE_BIT;
        } else {
            self.meta &= !NEXT_FREE_BIT;
        }
    }

    #[inline(always)]
    pub(super) fn meta_with(has_next_free: bool, owner: u8) -> u8 {
        u8::from(has_next_free) | (owner << 1)
    }

    #[inline]
    pub(super) fn release_memory(&mut self) {
        if self.meta >= 2 {
            crate::memory::release_array(self.meta >> 1, self.heap_bytes(), self.address());
            self.meta &= NEXT_FREE_BIT;
        }
    }

    #[inline]
    pub(super) fn charge_initial(&mut self) {
        let owner = crate::memory::charge_array(self.heap_bytes(), self.address());
        self.meta = (self.meta & NEXT_FREE_BIT) | (owner << 1);
    }

    #[inline]
    fn address(&self) -> usize {
        match &self.storage {
            Storage::List(slots) => slots.as_ptr() as usize,
            Storage::Map(map) => map.entries.as_ptr() as usize,
        }
    }

    fn sync_memory(&mut self, old_bytes: usize, address: usize) {
        let new = (self.heap_bytes(), self.address());
        sync_bytes_slow(&mut self.meta, (old_bytes, address), new);
    }

    #[inline]
    pub(super) fn map_bytes(entries_cap: usize, index_bytes: usize) -> usize {
        entries_cap * size_of::<storage::Entry>() + index_bytes
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// The pristine PHP empty array. A writer separates it through COW.
    #[inline]
    pub fn empty_rc() -> Shared<Self> {
        EMPTY_ARRAY.with(Shared::clone)
    }

    pub fn is_shared_empty(&self) -> bool {
        self.is_empty()
            && EMPTY_ARRAY
                .try_with(|empty| std::ptr::eq(self, empty.as_ref()))
                .unwrap_or(false)
    }

    pub fn with_capacity(cap: usize) -> Self {
        let Some(slots) = reserve_slots(cap) else {
            return Self::new();
        };
        Self::from_list_slots(slots)
    }

    /// Reserves entries and lookup space for an associative array.
    pub fn with_map_capacity(capacity: usize) -> Self {
        if capacity > storage::SCAN_LIMIT {
            // Include at least the entries and one hash slot per key.
            let bytes =
                capacity.saturating_mul(size_of::<storage::Entry>() + size_of::<storage::Slot>());
            if crate::memory::growth_capacity(0, 0, bytes, bytes).is_none() {
                return Self::new();
            }
        }
        Self::from_storage(
            Storage::Map(storage::OrderedMap::with_capacity(capacity)),
            0,
            None,
        )
    }

    /// Initialize a fresh header in place. Struct update from Self::default()
    /// would construct and drop a second, empty PhpArray on every allocation.
    #[inline]
    fn from_storage(storage: Storage, list_start: i32, next: Option<i64>) -> Self {
        let mut array = Self {
            storage,
            next_free: next.unwrap_or(0),
            dead: 0,
            pos: 0,
            list_start,
            meta: Self::meta_with(next.is_some(), 0),
            mark: Default::default(),
        };
        array.charge_initial();
        array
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

    pub fn with_capacity_for(capacity: usize, is_string_key: bool) -> Self {
        if is_string_key {
            Self::with_map_capacity(capacity)
        } else {
            Self::with_capacity(capacity)
        }
    }

    /// Builds a packed list, reserving the caller's known length up front.
    pub fn from_values(values: impl IntoIterator<Item = Value>, capacity: usize) -> Self {
        let Some(mut slots) = reserve_slots(capacity) else {
            return Self::new();
        };
        slots.extend(values.into_iter().map(Some));
        Self::from_list_slots(slots)
    }

    /// A list of these slots. The caller has established that every slot
    /// contains a value.
    pub fn from_list_slots(slots: Vec<Option<Value>>) -> Self {
        debug_assert!(slots.iter().all(Option::is_some));
        let next = (!slots.is_empty()).then_some(slots.len() as i64);
        Self::from_storage(Storage::List(slots), 0, next)
    }

    /// Builds a fresh array with consecutive integer keys, starting at `start`.
    pub fn from_indexed_values(
        start: i64,
        values: impl ExactSizeIterator<Item = Value>,
    ) -> Result<Self, crate::OpError> {
        use storage::{Entry, OrderedMap};

        let count = values.len();
        if count == 0 {
            return Ok(Self::new());
        }
        let last = i64::try_from(count - 1)
            .ok()
            .and_then(|offset| start.checked_add(offset))
            .ok_or_else(|| {
                crate::OpError::error(
                    "Cannot add element to the array as the next element is already occupied",
                )
            })?;
        let allocation_error = || crate::OpError::error("Could not allocate array");
        let (list_start, storage) = if let Ok(base) = i32::try_from(start) {
            let mut slots = reserve_slots(count).ok_or_else(allocation_error)?;
            slots.extend(values.map(Some));
            (base, Storage::List(slots))
        } else {
            let mut entries = reserve_slots(count).ok_or_else(allocation_error)?;
            entries.extend(values.enumerate().map(|(offset, value)| Entry {
                key: ArrayKey::Int(start + offset as i64),
                value: Some(value),
            }));
            (0, Storage::Map(OrderedMap::new(entries)))
        };
        Ok(Self::from_storage(
            storage,
            list_start,
            Some(last.saturating_add(1)),
        ))
    }

    pub fn len(&self) -> usize {
        self.storage.len() - self.dead as usize
    }

    /// The bytes this array holds on the heap for its slots and its index
    /// (by capacity), not counting what its values point to. An index that
    /// several arrays share counts for each of them. For the
    /// footprint of a fork (see `crate::fork::Fork::footprint`).
    pub fn heap_bytes(&self) -> usize {
        use std::mem::size_of;
        match &self.storage {
            storage::Storage::List(values) => values.capacity() * size_of::<Option<Value>>(),
            storage::Storage::Map(map) => {
                Self::map_bytes(map.entries.capacity(), map.index_bytes())
            }
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The key `$a[]` would use next; see the field `next_free`.
    #[inline(always)]
    pub fn next_free_index(&self) -> Option<i64> {
        self.has_next_free().then_some(self.next_free)
    }

    #[inline(always)]
    pub(super) fn set_next_free(&mut self, value: i64) {
        self.next_free = value;
        self.set_has_next_free(true);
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
