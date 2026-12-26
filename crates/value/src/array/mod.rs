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
pub use key::ArrayKey;
pub(crate) use key::numeric_string_key;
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

/// Arrays smaller than this stay untracked (`owner == 0`) so short-lived
/// literals and small return arrays pay zero TLS overhead on creation or drop.
/// Once an array grows to or past this size, its full capacity is tracked.
pub(super) const SMALL_ARRAY_BYTES: usize = 512;

#[cold]
#[inline(never)]
fn grow_list_and_push(values: &mut Vec<Option<Value>>, meta: &mut u8, value: Option<Value>) {
    let mut owner = *meta >> 1;
    let old_cap = values.capacity();
    let old_bytes = old_cap * std::mem::size_of::<Option<Value>>();
    let needed = (values.len() + 1).saturating_mul(std::mem::size_of::<Option<Value>>());
    if (needed >= SMALL_ARRAY_BYTES || owner != 0)
        && !crate::memory::can_grow_tag(owner, old_bytes, needed)
    {
        return;
    }
    values.push(value);
    let new_bytes = values.capacity() * std::mem::size_of::<Option<Value>>();
    if new_bytes != old_bytes && (new_bytes >= SMALL_ARRAY_BYTES || owner != 0) {
        crate::memory::record_resize_tag(&mut owner, old_bytes, new_bytes);
        *meta = (*meta & NEXT_FREE_BIT) | (owner << 1);
    }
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
fn sync_bytes_slow(meta: &mut u8, old_bytes: usize, new_bytes: usize) {
    let mut owner = *meta >> 1;
    crate::memory::record_resize_tag(&mut owner, old_bytes, new_bytes);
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
        let owner = self.meta >> 1;
        if owner != 0 {
            let bytes = self.heap_bytes();
            self.meta &= NEXT_FREE_BIT;
            crate::memory::release_for_tag(owner, bytes);
        }
    }

    #[inline(always)]
    pub(super) fn charge_initial(&mut self) {
        let bytes = self.heap_bytes();
        if bytes >= SMALL_ARRAY_BYTES {
            self.charge_initial_slow(bytes);
        }
    }

    #[cold]
    #[inline(never)]
    fn charge_initial_slow(&mut self, bytes: usize) {
        let owner = crate::memory::charge_tag(bytes);
        self.meta = (self.meta & NEXT_FREE_BIT) | (owner << 1);
    }

    #[inline(always)]
    pub(super) fn sync_memory(&mut self, old_bytes: usize) {
        let new_bytes = self.heap_bytes();
        if new_bytes != old_bytes && ((self.meta >> 1) != 0 || new_bytes >= SMALL_ARRAY_BYTES) {
            sync_bytes_slow(&mut self.meta, old_bytes, new_bytes);
        }
    }

    #[inline]
    pub(super) fn map_bytes(entries_cap: usize, index_cap: usize) -> usize {
        use std::mem::size_of;
        entries_cap * size_of::<storage::Entry>()
            + if index_cap != 0 {
                size_of::<storage::Index>() + index_cap * (size_of::<[u32; 2]>() + 1)
            } else {
                0
            }
    }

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
        if cap == 0 {
            return Self::new();
        }
        if cap < SMALL_ARRAY_BYTES / std::mem::size_of::<Option<Value>>() {
            return Self {
                storage: Storage::List(Vec::with_capacity(cap)),
                ..Self::default()
            };
        }
        let Some(bytes) = cap.checked_mul(std::mem::size_of::<Option<Value>>()) else {
            let _ = crate::memory::try_reserve_tag(usize::MAX);
            return Self::new();
        };
        let Some(mut owner) = crate::memory::try_reserve_tag(bytes) else {
            return Self::new();
        };
        let mut values = Vec::new();
        if values.try_reserve_exact(cap).is_err() {
            crate::memory::release_for_tag(owner, bytes);
            return Self::new();
        }
        let actual = values.capacity() * std::mem::size_of::<Option<Value>>();
        if actual != bytes {
            crate::memory::record_resize_tag(&mut owner, bytes, actual);
        }
        Self {
            storage: Storage::List(values),
            meta: Self::meta_with(false, owner),
            ..Self::default()
        }
    }

    /// Reserves entries and lookup space for an associative array.
    pub fn with_map_capacity(capacity: usize) -> Self {
        if capacity <= storage::SCAN_LIMIT {
            return Self {
                storage: Storage::Map(storage::OrderedMap::with_capacity(capacity)),
                ..Self::default()
            };
        }
        let index_est = capacity;
        let est = Self::map_bytes(capacity, index_est);
        let Some(mut owner) = crate::memory::try_reserve_tag(est) else {
            return Self::new();
        };
        let map = storage::OrderedMap::with_capacity(capacity);
        let actual = Self::map_bytes(map.entries.capacity(), map.index_capacity());
        if actual != est {
            crate::memory::record_resize_tag(&mut owner, est, actual);
        }
        Self {
            storage: Storage::Map(map),
            meta: Self::meta_with(false, owner),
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
        let mut array = Self::with_capacity(capacity);
        if crate::memory::is_exceeded() && capacity != 0 {
            return array;
        }
        if let Storage::List(slots) = &mut array.storage {
            for value in values {
                push_list_tracked(slots, &mut array.meta, Some(value));
                if crate::memory::is_exceeded() {
                    break;
                }
            }
            let len = slots.len();
            array.next_free = len as i64;
            array.set_has_next_free(len != 0);
        }
        array
    }

    /// A list of these slots. The caller has established that every slot
    /// contains a value.
    pub fn from_list_slots(slots: Vec<Option<Value>>) -> Self {
        debug_assert!(slots.iter().all(Option::is_some));
        let has_next_free = !slots.is_empty();
        let next_free = slots.len() as i64;
        let mut array = Self {
            storage: Storage::List(slots),
            next_free,
            meta: Self::meta_with(has_next_free, 0),
            ..Self::default()
        };
        array.charge_initial();
        array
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
        if start == 0 {
            let bytes = count
                .checked_mul(std::mem::size_of::<Option<Value>>())
                .ok_or_else(|| crate::OpError::error("Could not allocate array"))?;
            let Some(mut owner) = crate::memory::try_reserve_tag(bytes) else {
                return Err(crate::OpError::error("Could not allocate array"));
            };
            let mut slots = Vec::new();
            if slots.try_reserve_exact(count).is_err() {
                crate::memory::release_for_tag(owner, bytes);
                return Err(crate::OpError::error("Could not allocate array"));
            }
            slots.extend(values.map(Some));
            let actual = slots.capacity() * std::mem::size_of::<Option<Value>>();
            if actual != bytes {
                crate::memory::record_resize_tag(&mut owner, bytes, actual);
            }
            return Ok(Self {
                storage: Storage::List(slots),
                next_free: count as i64,
                meta: Self::meta_with(true, owner),
                ..Self::default()
            });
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
            let bytes = count
                .checked_mul(std::mem::size_of::<Option<Value>>())
                .ok_or_else(|| crate::OpError::error("Could not allocate array"))?;
            let Some(mut owner) = crate::memory::try_reserve_tag(bytes) else {
                return Err(crate::OpError::error("Could not allocate array"));
            };
            let mut slots = Vec::new();
            if slots.try_reserve_exact(count).is_err() {
                crate::memory::release_for_tag(owner, bytes);
                return Err(crate::OpError::error("Could not allocate array"));
            }
            slots.extend(values.map(Some));
            let actual = slots.capacity() * std::mem::size_of::<Option<Value>>();
            if actual != bytes {
                crate::memory::record_resize_tag(&mut owner, bytes, actual);
            }
            return Ok(Self {
                storage: Storage::List(slots),
                next_free: last.saturating_add(1),
                list_start: base,
                meta: Self::meta_with(true, owner),
                ..Self::default()
            });
        }
        let index_est = if count > storage::SCAN_LIMIT {
            count
        } else {
            0
        };
        let est = Self::map_bytes(count, index_est);
        let Some(mut owner) = crate::memory::try_reserve_tag(est) else {
            return Err(crate::OpError::error("Could not allocate array"));
        };
        let mut entries = Vec::new();
        if entries.try_reserve_exact(count).is_err() {
            crate::memory::release_for_tag(owner, est);
            return Err(crate::OpError::error("Could not allocate array"));
        }
        entries.extend(values.enumerate().map(|(offset, value)| Entry {
            key: ArrayKey::Int(start + offset as i64),
            value: Some(value),
        }));
        let map = OrderedMap::new(entries);
        let actual = Self::map_bytes(map.entries.capacity(), map.index_capacity());
        if actual != est {
            crate::memory::record_resize_tag(&mut owner, est, actual);
        }
        Ok(Self {
            storage: Storage::Map(map),
            next_free: last.saturating_add(1),
            meta: Self::meta_with(true, owner),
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
