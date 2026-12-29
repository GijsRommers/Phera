//! Writing: `$a[$k] = $v`, `$a[] = $v`, `unset($a[$k])`, `array_pop`,
//! `array_shift`.
//!
//! ```php
//! $a = [5 => 'a'];
//! $a[] = 'b';        // key 6: one more than the largest integer key so far
//! unset($a[6]);
//! $a[] = 'c';        // key 7: unset does not give a key back
//! array_pop($a);
//! $a[] = 'd';        // key 7 again: pop does give it back
//! ```

use super::key::numeric_string_key;
use super::lookup::list_position;
use super::storage::{Entry, OrderedMap, SCAN_LIMIT, Storage, list_index, list_key};
use super::{ArrayKey, KeyRef, NEXT_FREE_BIT, PhpArray, push_list_tracked};
use crate::error::OpError;
use crate::intern::InternedStr;
use crate::string::PhpString;
use crate::value::Value;

/// The scan-only map can gain an index on its ninth entry. Below
/// that point an insertion into spare capacity cannot change its charge.
#[inline(always)]
fn map_insert_tracked<R>(
    meta: &mut u8,
    map: &mut super::storage::OrderedMap,
    op: impl FnOnce(&mut super::storage::OrderedMap) -> R,
) -> R {
    let old_ec = map.entries.capacity();
    if map.entries.len() < old_ec && map.entries.len() < SCAN_LIMIT && map.index.is_none() {
        return op(map);
    }
    let address = map.entries.as_ptr() as usize;
    let old_ic = map.index_bytes();
    let out = op(map);
    if map.entries.capacity() != old_ec || map.index_bytes() != old_ic {
        super::sync_bytes_slow(
            meta,
            (PhpArray::map_bytes(old_ec, old_ic), address),
            (
                PhpArray::map_bytes(map.entries.capacity(), map.index_bytes()),
                map.entries.as_ptr() as usize,
            ),
        );
    }
    out
}

/// Result of [`PhpArray::add_matching_map_entries_from`].
pub enum MapAddOutcome {
    /// Processed every live entry in `src`. `last` is `(last_pos, last_sum)` if non-empty.
    Done {
        last: Option<(usize, i64)>,
        count: usize,
    },
    /// Stopped early on a missing/non-int/ref/overflowing entry or work budget.
    Partial {
        last: Option<(usize, i64)>,
        count: usize,
        yielded: bool,
    },
}

/// The entries of an array being built by [`PhpArray::build_distinct`].
pub struct DistinctEntries {
    storage: Vec<Entry>,
    next_free: Option<i64>,
}

impl DistinctEntries {
    /// Capacity of the first map allocation for a string key. A linear
    /// duplicate check suffices until an additional entry needs an index.
    pub const SMALL_MAP_CAPACITY: usize = SCAN_LIMIT;

    /// No entries yet, with room for `capacity` of them.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            storage: super::recycle::entries(capacity),
            next_free: None,
        }
    }

    /// The entries pushed so far, in order.
    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = (&ArrayKey, &Value)> {
        let entries = self.storage.iter();
        entries.filter_map(|entry| Some((&entry.key, entry.value.as_ref()?)))
    }

    /// The array of these entries, which takes over their storage.
    #[inline(always)]
    pub fn into_array(self) -> PhpArray {
        // Only integer keys set next_free. A short, nonempty string map
        // needs neither a packed-list check nor an index.
        if self.next_free.is_none() && (1..=SCAN_LIMIT).contains(&self.storage.len()) {
            let map = OrderedMap {
                entries: self.storage,
                index: None,
            };
            return PhpArray::from_storage(Storage::Map(map), 0, None);
        }
        let (list_start, storage) = Storage::from_entries(self.storage);
        PhpArray::from_storage(storage, list_start, self.next_free)
    }

    /// Appends an entry whose key is not among those pushed before.
    #[inline]
    pub fn push(&mut self, key: ArrayKey, value: Value) {
        if let ArrayKey::Int(index) = key
            && self.next_free.is_none_or(|next| index >= next)
        {
            self.next_free = Some(index.saturating_add(1));
        }
        self.storage.push(Entry {
            key,
            value: Some(value),
        });
    }
}

impl PhpArray {
    /// Appends keys present only in `source`, in that array's iteration order.
    /// Probe each key once. Only references need separation before insertion.
    pub fn merge_missing(&mut self, source: &Self) {
        match &source.storage {
            Storage::List(slots) => {
                let start = source.list_start;
                for (position, slot) in slots.iter().enumerate() {
                    if let Some(value) = slot {
                        let value = match value {
                            Value::Reference(_) => &source.copy_element(value),
                            _ => value,
                        };
                        self.insert_int_if_absent(list_key(start, position), value);
                    }
                }
            }
            Storage::Map(map) => {
                // Source keys are distinct. If the result still fits in a
                // linear scan, only the original destination can conflict.
                // With no holes or moved cursor no append needs after_insert.
                if self.dead == 0
                    && self.pos == 0
                    && let Storage::Map(dst) = &mut self.storage
                    && dst.index.is_none()
                    && dst.entries.len() + source.len() <= SCAN_LIMIT
                {
                    let original = dst.entries.len();
                    let mut largest = None;
                    for entry in &map.entries {
                        let Some(value) = &entry.value else { continue };
                        if dst.entries[..original].iter().any(|e| e.key == entry.key) {
                            continue;
                        }
                        if let ArrayKey::Int(key) = entry.key {
                            largest = largest.max(Some(key));
                        }
                        let missing = Entry {
                            key: entry.key.clone(),
                            value: Some(source.copy_element(value)),
                        };
                        // This union cannot build an index. Only buffer
                        // growth can change the memory charge.
                        if dst.entries.len() < dst.entries.capacity() {
                            dst.entries.push(missing);
                        } else {
                            map_insert_tracked(&mut self.meta, dst, |dst| {
                                super::recycle::push(&mut dst.entries, missing);
                            });
                        }
                    }
                    if let Some(key) = largest {
                        self.note_int_key(key);
                    }
                    return;
                }
                if self.merge_into_few(source, map) {
                    return;
                }
                // Where the next key is while both have the same order.
                let mut near = Some(0);
                for entry in &map.entries {
                    if let Some(value) = &entry.value {
                        if let Some(position) = near
                            && let Storage::Map(own) = &self.storage
                        {
                            if own.is_at(position, &entry.key) {
                                near = Some(position + 1);
                                continue;
                            }
                            near = None;
                        }
                        let value = match value {
                            Value::Reference(_) => &source.copy_element(value),
                            _ => value,
                        };
                        self.insert_if_absent(&entry.key, value);
                    }
                }
            }
        }
    }

    /// [`PhpArray::merge_missing`] of `map`, the indexed storage of `source`,
    /// into a map small enough to have no index:
    ///
    /// ```php
    /// $options = ['id' => 7] + $defaults;
    /// ```
    ///
    /// Only the few keys here can be in both, so those are looked up in
    /// `map`, and no key of `map` is. `false` has done nothing.
    fn merge_into_few(&mut self, source: &Self, map: &OrderedMap) -> bool {
        let Storage::Map(own) = &mut self.storage else {
            return false;
        };
        let few = own.entries.len();
        if self.dead != 0 || self.pos != 0 || own.index.is_some() || map.index.is_none() {
            return false;
        }
        debug_assert!(few <= SCAN_LIMIT);
        let mut common = [usize::MAX; SCAN_LIMIT];
        // Whether the entries here are the first ones of `map`, in order.
        let mut leads = source.dead == 0;
        for (position, entry) in own.entries.iter().enumerate() {
            let found = match map.is_at(position, &entry.key) {
                true => Some(position),
                false => map.find(&entry.key),
            };
            leads &= found == Some(position);
            common[position] = found.unwrap_or(usize::MAX);
        }
        let common = &mut common[..few];
        common.sort_unstable();

        let address = own.entries.as_ptr() as usize;
        let old_bytes = Self::map_bytes(own.entries.capacity(), 0);
        let both = common.iter().filter(|&&at| at != usize::MAX).count();
        own.entries.reserve(source.len() - both);
        let mut largest = None;
        let mut from = 0;
        for &until in common.iter().chain([&usize::MAX]) {
            let until = until.min(map.entries.len());
            for entry in map.entries.get(from..until).unwrap_or_default() {
                let Some(value) = &entry.value else { continue };
                if let ArrayKey::Int(key) = entry.key {
                    largest = largest.max(Some(key));
                }
                own.entries.push(Entry {
                    key: entry.key.clone(),
                    value: Some(source.copy_element(value)),
                });
            }
            from = until + 1;
        }
        let entries = std::mem::take(&mut own.entries);
        *own = match map.index_to_share().filter(|_| leads) {
            Some(index) => OrderedMap {
                entries,
                index: Some(index),
            },
            None => OrderedMap::new(entries),
        };
        self.sync_memory(old_bytes, address);
        if let Some(key) = largest {
            self.note_int_key(key);
        }
        true
    }

    /// Appends `(key, value)` only when no live entry with `key` exists,
    /// returning whether it was inserted. One probe of the map, and neither
    /// `key` nor `value` is cloned when the key is already present.
    pub fn insert_if_absent(&mut self, key: &ArrayKey, value: &Value) -> bool {
        if let ArrayKey::Int(index) = key {
            return self.insert_int_if_absent(*index, value);
        }
        match &mut self.storage {
            Storage::List(_) => {
                self.promote_and_append(key.clone(), value.clone());
                self.after_insert();
                true
            }
            Storage::Map(map) => {
                let inserted =
                    map_insert_tracked(&mut self.meta, map, |map| map.insert_if_absent(key, value));
                if inserted {
                    self.after_insert();
                }
                inserted
            }
        }
    }

    /// [`PhpArray::insert_if_absent`] for an integer key, without
    /// constructing an `ArrayKey`. The next free key is noted only when the
    /// entry is actually added, as a merge that skips an existing key does.
    fn insert_int_if_absent(&mut self, index: i64, value: &Value) -> bool {
        let list_start = self.list_start;
        match &mut self.storage {
            Storage::List(values) => {
                if values.is_empty() {
                    if let Ok(base) = i32::try_from(index) {
                        self.list_start = base;
                        push_list_tracked(values, &mut self.meta, Some(value.clone()));
                        self.note_int_key(index);
                        return true;
                    }
                    self.note_int_key(index);
                    self.promote_and_append(ArrayKey::Int(index), value.clone());
                    return true;
                }
                if let Some(position) = list_index(list_start, index) {
                    if let Some(slot) = values.get_mut(position) {
                        if slot.is_some() {
                            return false;
                        }
                    } else if position == values.len() {
                        push_list_tracked(values, &mut self.meta, Some(value.clone()));
                        self.note_int_key(index);
                        self.after_insert();
                        return true;
                    }
                }
                self.note_int_key(index);
                self.promote_and_append(ArrayKey::Int(index), value.clone());
                self.after_insert();
                true
            }
            Storage::Map(map) => {
                let inserted = map_insert_tracked(&mut self.meta, map, |map| {
                    map.insert_if_absent(&ArrayKey::Int(index), value)
                });
                if inserted {
                    self.note_int_key(index);
                    self.after_insert();
                }
                inserted
            }
        }
    }

    /// Builds an ordered array from entries whose keys are already distinct.
    /// Callers must validate that property before using this constructor.
    pub fn try_from_distinct<E>(
        entries: impl IntoIterator<Item = Result<(ArrayKey, Value), E>>,
    ) -> Result<Self, E> {
        let entries = entries.into_iter();
        let capacity = entries.size_hint().0;
        Self::try_from_distinct_with_capacity(entries, capacity)
    }

    /// [`PhpArray::try_from_distinct`] for entries whose number the caller
    /// knows (or bounds closely): the slots are allocated once, at that
    /// size, where an iterator that filters reports none.
    pub fn try_from_distinct_with_capacity<E>(
        entries: impl IntoIterator<Item = Result<(ArrayKey, Value), E>>,
        capacity: usize,
    ) -> Result<Self, E> {
        let entries = entries.into_iter();
        let mut storage = Vec::with_capacity(capacity);
        let mut array = Self::new();
        for entry in entries {
            let (key, value) = entry?;
            if let ArrayKey::Int(index) = key {
                array.note_int_key(index);
            }
            storage.push(Entry {
                key,
                value: Some(value),
            });
        }
        let (list_start, storage) = Storage::from_entries(storage);
        array.list_start = list_start;
        array.storage = storage;
        array.charge_initial();
        Ok(array)
    }

    /// Bulk keyed-foreach integer accumulation: for each live entry `(k, v)` of
    /// `src` (a `Storage::Map`), adds `v` into `self[k]` when `self[k]` already
    /// exists as an `Int` (fast-pathing matching slot indices with zero hashing
    /// and zero key clones). Stops cleanly before any missing key, non-int,
    /// reference, overflow, or budget limit. Starts at entry position `from`
    /// of `src`, which is where a run that stopped at its budget goes on.
    pub fn add_matching_map_entries_from(
        &mut self,
        src: &PhpArray,
        from: usize,
        budget: usize,
    ) -> MapAddOutcome {
        let Storage::Map(src_map) = &src.storage else {
            return MapAddOutcome::Partial {
                last: None,
                count: 0,
                yielded: false,
            };
        };
        if !matches!(self.storage, Storage::Map(_)) {
            return MapAddOutcome::Partial {
                last: None,
                count: 0,
                yielded: false,
            };
        }

        let mut last: Option<(usize, i64)> = None;
        let mut count: usize = 0;

        for (pos, src_entry) in src_map.entries.iter().enumerate().skip(from) {
            let Some(src_val) = &src_entry.value else {
                continue;
            };
            let Value::Int(rv) = *src_val else {
                return MapAddOutcome::Partial {
                    last,
                    count,
                    yielded: false,
                };
            };

            // Fast path: aligned insertion order (`dst.entries[pos].key == src.entries[pos].key`)
            // skips hashing, probing, and key cloning completely!
            let aligned_res = if let Storage::Map(dst_map) = &mut self.storage
                && let Some(dst_entry) = dst_map.entries.get_mut(pos)
                && dst_entry.key == src_entry.key
            {
                match &mut dst_entry.value {
                    Some(Value::Int(lv)) => match lv.checked_add(rv) {
                        Some(sum) => {
                            *lv = sum;
                            Some(Some(sum))
                        }
                        None => Some(None),
                    },
                    _ => Some(None),
                }
            } else {
                None
            };

            let sum = match aligned_res {
                Some(Some(sum)) => sum,
                Some(None) => {
                    return MapAddOutcome::Partial {
                        last,
                        count,
                        yielded: false,
                    };
                }
                None => match self.get_mut(&src_entry.key) {
                    Some(Value::Int(lv)) => match lv.checked_add(rv) {
                        Some(sum) => {
                            *lv = sum;
                            sum
                        }
                        None => {
                            return MapAddOutcome::Partial {
                                last,
                                count,
                                yielded: false,
                            };
                        }
                    },
                    _ => {
                        return MapAddOutcome::Partial {
                            last,
                            count,
                            yielded: false,
                        };
                    }
                },
            };

            last = Some((pos, sum));
            count += 1;
            if count >= budget {
                return MapAddOutcome::Partial {
                    last,
                    count,
                    yielded: true,
                };
            }
        }

        MapAddOutcome::Done { last, count }
    }

    /// Builds an ordered array from entries whose keys are already distinct,
    /// which `fill` pushes one by one into slots made for `capacity`. The
    /// entries go straight into the array's storage, with no iterator and no
    /// result in between.
    pub fn build_distinct(capacity: usize, fill: impl FnOnce(&mut DistinctEntries)) -> Self {
        let mut entries = DistinctEntries::with_capacity(capacity);
        fill(&mut entries);
        entries.into_array()
    }

    /// Replaces the value of an existing key in place, or appends the entry
    /// at the end, even when the key was unset earlier. Returns the old value.
    pub fn insert(&mut self, key: ArrayKey, value: Value) -> Option<Value> {
        if let ArrayKey::Int(index) = key {
            return self.insert_int(index, value);
        }
        match &mut self.storage {
            Storage::List(_) => {
                self.promote_and_append(key, value);
                self.after_insert();
                None
            }
            Storage::Map(map) => {
                let replaced =
                    map_insert_tracked(&mut self.meta, map, |map| map.insert(key, value));
                if replaced.is_none() {
                    self.after_insert();
                }
                replaced
            }
        }
    }

    /// Negative keys count too, as in PHP 8.3 and later: after `[-5 => 1]`,
    /// `$a[]` uses -4.
    #[inline]
    pub(super) fn note_int_key(&mut self, key: i64) {
        if !self.has_next_free() || key >= self.next_free {
            self.set_next_free(key.saturating_add(1));
        }
    }

    /// `array_multisort()` starts appending at the row count, even for arrays
    /// that retained string keys.
    pub fn set_next_append_index_to_len(&mut self) {
        self.set_next_free(self.len() as i64);
    }

    /// `$a[] = $value` uses the remembered next key, even after unset.
    ///
    /// Nearly every append is to a list that has room, no holes and an
    /// unmoved pointer, and stores a value and two numbers. Every other one
    /// is in [`Self::push_slow`], so that this one has no registers to save.
    #[inline]
    pub fn push(&mut self, value: Value) -> Result<ArrayKey, OpError> {
        if let Storage::List(values) = &mut self.storage
            && values.len() < values.capacity()
            && self.pos == 0
            && self.dead == 0
            && self.meta & NEXT_FREE_BIT != 0
            && self.next_free == list_key(self.list_start, values.len())
        {
            let key = self.next_free;
            values.push(Some(value));
            // A list of `Value`s from an i32 on cannot reach PHP_INT_MAX.
            self.next_free = key + 1;
            return Ok(ArrayKey::Int(key));
        }
        self.push_slow(value)
    }

    #[inline(never)]
    fn push_slow(&mut self, value: Value) -> Result<ArrayKey, OpError> {
        let key = self.next_free_index().unwrap_or(0);
        match &mut self.storage {
            Storage::List(values) if key == list_key(self.list_start, values.len()) => {
                // An i32 base plus a Vec of Value slots cannot reach PHP_INT_MAX.
                push_list_tracked(values, &mut self.meta, Some(value));
                self.set_next_free(key + 1);
            }
            Storage::List(values) => {
                // A pop can leave an empty list with a nonzero next key.
                // Otherwise a gap or a reused hole must go at the end in a map.
                if values.is_empty()
                    && let Ok(base) = i32::try_from(key)
                {
                    self.list_start = base;
                    push_list_tracked(values, &mut self.meta, Some(value));
                } else {
                    self.promote_and_append(ArrayKey::Int(key), value);
                }
                self.set_next_free(key.saturating_add(1));
            }
            Storage::Map(map) => {
                // Only a map can already hold PHP_INT_MAX, where the key saturates.
                if key == i64::MAX && map.find_int(key).is_some() {
                    return Err(OpError::error(
                        "Cannot add element to the array as the next element is already occupied",
                    ));
                }
                map_insert_tracked(&mut self.meta, map, |map| {
                    map.append(ArrayKey::Int(key), value)
                });
                self.set_next_free(key.saturating_add(1));
            }
        }
        self.after_insert();
        Ok(ArrayKey::Int(key))
    }

    /// Replaces the value of an existing integer key in place, or appends it.
    #[inline]
    pub fn insert_int(&mut self, index: i64, value: Value) -> Option<Value> {
        self.note_int_key(index);
        let list_start = self.list_start;
        match &mut self.storage {
            Storage::List(values) => {
                if values.is_empty() {
                    if let Ok(base) = i32::try_from(index) {
                        self.list_start = base;
                        push_list_tracked(values, &mut self.meta, Some(value));
                        return None;
                    }
                } else if let Some(position) = list_index(list_start, index) {
                    if let Some(slot) = values.get_mut(position) {
                        if let Some(existing) = slot.as_mut() {
                            return Some(std::mem::replace(existing, value));
                        }
                    } else if position == values.len() {
                        push_list_tracked(values, &mut self.meta, Some(value));
                        self.after_insert();
                        return None;
                    }
                }
                self.promote_and_append(ArrayKey::Int(index), value);
                self.after_insert();
                None
            }
            Storage::Map(map) => {
                let replaced = map_insert_tracked(&mut self.meta, map, |map| {
                    map.insert(ArrayKey::Int(index), value)
                });
                if replaced.is_none() {
                    self.after_insert();
                }
                replaced
            }
        }
    }

    /// The element at `key`, to write to, and whether it is new: a missing
    /// one is added at the end, holding null, as `$a[$key] = null` adds it.
    /// A replaced value, a new level and an element that is a reference are
    /// then the caller's, with one lookup for all of them.
    #[inline]
    pub fn element_or_null(&mut self, key: KeyRef<'_>) -> (&mut Value, bool) {
        let integer = key.as_int();
        let list_start = self.list_start;
        let (position, added) = match &mut self.storage {
            Storage::List(values) => {
                let position = integer
                    .and_then(|integer| list_index(list_start, integer))
                    .filter(|&position| matches!(values.get(position), Some(Some(_))));
                match position {
                    Some(position) => (position, false),
                    None => (self.append_null(key), true),
                }
            }
            Storage::Map(map) => {
                let (position, added) = map_insert_tracked(&mut self.meta, map, |map| {
                    map.position_or_append(integer.map_or(key, KeyRef::Int))
                });
                match added {
                    true => (self.note_appended(integer), true),
                    false => (position, false),
                }
            }
        };
        let element = self
            .storage
            .slot_mut(position)
            .and_then(Option::as_mut)
            .expect("an element was found or added here");
        (element, added)
    }

    /// Adds null at `key`, which this list does not have, and answers its
    /// position.
    #[inline(never)]
    fn append_null(&mut self, key: KeyRef<'_>) -> usize {
        self.insert(key.to_key(), Value::Null);
        self.storage.len() - 1
    }

    /// What an entry just added to a map, with key `integer` if that is one,
    /// changes besides the entries. Answers its position.
    #[inline(never)]
    fn note_appended(&mut self, integer: Option<i64>) -> usize {
        if let Some(integer) = integer {
            self.note_int_key(integer);
        }
        self.after_insert();
        self.storage.len() - 1
    }

    /// `unset($a[$key])` with a borrowed key.
    #[inline]
    pub fn remove_ref(&mut self, key: KeyRef<'_>) -> Option<Value> {
        match key {
            KeyRef::Int(integer) => self.remove_int(integer),
            KeyRef::Interned(string) => self.remove_interned(string),
            KeyRef::Str(string) => self.remove_str(string),
        }
    }

    /// Single-probe integer insert or update that refuses to overwrite a PHP
    /// reference, returning `Err(value)` without mutating the array.
    #[inline]
    pub fn insert_int_if_not_ref(
        &mut self,
        index: i64,
        value: Value,
    ) -> Result<Option<Value>, Value> {
        let list_start = self.list_start;
        match &mut self.storage {
            Storage::List(values) => {
                if values.is_empty() {
                    if let Ok(base) = i32::try_from(index) {
                        self.list_start = base;
                        push_list_tracked(values, &mut self.meta, Some(value));
                        self.note_int_key(index);
                        return Ok(None);
                    }
                    self.note_int_key(index);
                    self.promote_and_append(ArrayKey::Int(index), value);
                    return Ok(None);
                }
                if let Some(position) = list_index(list_start, index) {
                    if let Some(slot) = values.get_mut(position) {
                        if let Some(existing) = slot.as_mut() {
                            if existing.is_reference() {
                                return Err(value);
                            }
                            return Ok(Some(std::mem::replace(existing, value)));
                        }
                    } else if position == values.len() {
                        push_list_tracked(values, &mut self.meta, Some(value));
                        self.note_int_key(index);
                        self.after_insert();
                        return Ok(None);
                    }
                }
                self.note_int_key(index);
                self.promote_and_append(ArrayKey::Int(index), value);
                self.after_insert();
                Ok(None)
            }
            Storage::Map(map) => {
                let replaced = map_insert_tracked(&mut self.meta, map, |map| {
                    map.insert_if_not_ref(ArrayKey::Int(index), value)
                })?;
                self.note_int_key(index);
                if replaced.is_none() {
                    self.after_insert();
                }
                Ok(replaced)
            }
        }
    }

    /// [`PhpArray::insert`] that refuses to overwrite a PHP reference,
    /// returning `Err(value)` without mutating the array. A new key costs one
    /// hash and one probe of the index, not a failed lookup and an insert.
    #[inline]
    pub fn insert_if_not_ref(
        &mut self,
        key: ArrayKey,
        value: Value,
    ) -> Result<Option<Value>, Value> {
        if let ArrayKey::Int(index) = key {
            return self.insert_int_if_not_ref(index, value);
        }
        match &mut self.storage {
            Storage::List(_) => {
                self.promote_and_append(key, value);
                self.after_insert();
                Ok(None)
            }
            Storage::Map(map) => {
                let replaced = map_insert_tracked(&mut self.meta, map, |map| {
                    map.insert_if_not_ref(key, value)
                })?;
                if replaced.is_none() {
                    self.after_insert();
                }
                Ok(replaced)
            }
        }
    }

    /// `unset($a[$key])`: leaves a hole, so later slots keep their positions.
    /// It never compacts, because a running foreach may hold one of them.
    pub fn remove(&mut self, key: &ArrayKey) -> Option<Value> {
        let list_start = self.list_start;
        let value = match &mut self.storage {
            Storage::List(values) => values.get_mut(list_position(list_start, key)?)?.take()?,
            Storage::Map(map) => map.remove(key)?,
        };
        self.dead += 1;
        Some(value)
    }

    /// `unset($a[$int_key])` without constructing an `ArrayKey`.
    #[inline]
    pub fn remove_int(&mut self, key: i64) -> Option<Value> {
        let list_start = self.list_start;
        let value = match &mut self.storage {
            Storage::List(values) => values.get_mut(list_index(list_start, key)?)?.take()?,
            Storage::Map(map) => map.remove_int(key)?,
        };
        self.dead += 1;
        Some(value)
    }

    /// `unset($a[$interned_key])` without cloning an `ArrayKey`.
    #[inline]
    pub fn remove_interned(&mut self, key: &'static InternedStr) -> Option<Value> {
        if let Some(int_key) = key.numeric_key() {
            return self.remove_int(int_key);
        }
        let value = match &mut self.storage {
            Storage::List(_) => return None,
            Storage::Map(map) => map.remove_interned(key)?,
        };
        self.dead += 1;
        Some(value)
    }

    /// `unset($a[$str_key])` without cloning an `ArrayKey`.
    #[inline]
    pub fn remove_str(&mut self, key: &PhpString) -> Option<Value> {
        if let Some(int_key) = numeric_string_key(key.as_bytes()) {
            return self.remove_int(int_key);
        }
        let value = match &mut self.storage {
            Storage::List(_) => return None,
            Storage::Map(map) => map.remove_str(key)?,
        };
        self.dead += 1;
        Some(value)
    }

    /// The common append has neither a moved pointer nor holes.
    #[inline(always)]
    fn after_insert(&mut self) {
        if self.pos != 0 && self.pos as usize + 1 == self.storage.len() {
            self.adjust_past_end_pointer();
        }
        self.maybe_compact();
    }

    /// Drops the holes once they outnumber the live entries. Runs after an
    /// append or a pop, never after a plain unset (see [`PhpArray::remove`]).
    /// An array without holes, nearly every one, decides that inline.
    #[inline(always)]
    fn maybe_compact(&mut self) {
        if self.dead != 0 {
            self.compact_if_mostly_holes();
        }
    }

    #[cold]
    #[inline(never)]
    fn compact_if_mostly_holes(&mut self) {
        if self.dead as usize <= self.len() {
            return;
        }
        self.move_loops_past_holes();
        let pointer = self.pointer_after_compaction();
        self.release_memory();
        let list_start = self.list_start;
        let entries: Vec<Entry> = match std::mem::take(&mut self.storage) {
            Storage::List(values) => values
                .into_iter()
                .enumerate()
                .filter_map(|(position, value)| {
                    Some(Entry {
                        key: ArrayKey::Int(list_key(list_start, position)),
                        value: Some(value?),
                    })
                })
                .collect(),
            Storage::Map(mut map) => {
                map.entries.retain(|entry| entry.value.is_some());
                map.entries
            }
        };
        let (new_start, new_storage) = Storage::from_entries(entries);
        self.list_start = new_start;
        self.storage = new_storage;
        self.charge_initial();
        self.dead = 0;
        self.set_pointer(pointer);
    }

    /// `array_pop`: removes the last entry. The next free key goes back by
    /// one when the popped key was the last one handed out.
    pub fn pop(&mut self) -> Option<Value> {
        let position = self.last_position()?;
        let list_start = self.list_start;
        let (key, value) = match &mut self.storage {
            Storage::List(values) => (
                ArrayKey::Int(list_key(list_start, position)),
                values[position].take(),
            ),
            Storage::Map(map) => map.remove_at(position),
        };
        // The slot goes, with the holes after it, so that the next `$a[]`
        // reuses it and a list stays a list. Not for a PHP reference: a
        // by-reference `foreach` binds the element it stands on, and those
        // it has visited, as references, and PHP's cursor on a removed slot
        // goes past it, so that slot must stay a hole (an element `$a[]`
        // adds then comes after it, where the loop still finds it).
        if matches!(value, Some(Value::Reference(_))) {
            self.dead += 1;
        } else {
            let holes_after = self.storage.len() - position - 1;
            self.storage.truncate(position);
            if self.storage.len() == 0 {
                self.list_start = 0;
            }
            self.dead -= holes_after as u32;
        }
        if let ArrayKey::Int(key) = key
            && self.next_free_index() == Some(key.saturating_add(1))
        {
            // Zend uses PHP_INT_MIN as its unset next-index sentinel.
            // Popping that key restores the initial append state.
            self.next_free = key;
            self.set_has_next_free(key != i64::MIN);
        }
        self.maybe_compact();
        value
    }

    /// Whether [`PhpArray::shift`] changes a remaining integer key. A list
    /// counts as changed, as in PHP.
    fn shift_renumbers(&self) -> bool {
        let Storage::Map(map) = &self.storage else {
            return true;
        };
        let live = map.entries.iter().filter(|entry| entry.value.is_some());
        let integers = live.skip(1).filter_map(|entry| match entry.key {
            ArrayKey::Int(key) => Some(key),
            _ => None,
        });
        (0..).zip(integers).any(|(number, key)| key != number)
    }

    /// `array_shift`: removes the first entry, drops every hole and numbers
    /// the integer keys again from 0. String keys keep their place.
    pub fn shift(&mut self) -> Option<Value> {
        let first = self.first_position()?;
        self.move_loops_for_shift(|| self.shift_renumbers());
        let value = self.storage.slot_mut(first)?.take();
        self.release_memory();
        let mut next = 0;
        let (new_start, new_storage) = match std::mem::take(&mut self.storage) {
            Storage::List(mut values) => {
                values.retain(Option::is_some);
                next = values.len() as i64;
                (0, Storage::List(values))
            }
            Storage::Map(mut map) => {
                map.entries.retain(|entry| entry.value.is_some());
                for entry in &mut map.entries {
                    if let ArrayKey::Int(key) = &mut entry.key {
                        *key = next;
                        next += 1;
                    }
                }
                Storage::from_entries(map.entries)
            }
        };
        self.list_start = new_start;
        self.storage = new_storage;
        self.charge_initial();
        self.dead = 0;
        self.set_next_free(next);
        self.reset();
        value
    }
}
