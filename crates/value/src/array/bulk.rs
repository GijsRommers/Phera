//! Operations on whole ranges of integer-keyed arrays. A packed array can
//! start at a nonzero key and can contain holes left by unset.

use super::storage::{Entry, OrderedMap, SCAN_LIMIT};
use super::{ArrayKey, PhpArray, Storage, reserve_slots};
use crate::Shared;
use crate::Value;
use std::ops::Range;

impl PhpArray {
    /// The start key and slots when ordinal and physical positions agree.
    #[inline]
    pub fn dense_slots(&self) -> Option<(i64, &[Option<Value>])> {
        if self.dead == 0 {
            self.list_slots()
        } else {
            None
        }
    }

    pub fn keys_list(&self) -> Self {
        if let Some((start, slots)) = self.dense_slots() {
            let keys = (0..slots.len()).map(|i| Value::Int(start + i as i64));
            return Self::from_values(keys, slots.len());
        }
        Self::from_values(self.keys().map(Value::from), self.len())
    }

    /// A key-preserving permutation can leave the largest live key below
    /// the old append index if a higher key was unset before the sort.
    pub fn preserve_append_index(&mut self, original: &Self) {
        if let Some(next) = original.next_free_index()
            && self.next_free_index().is_none_or(|current| current < next)
        {
            self.set_next_free(next);
        }
    }

    /// Reorder the live entries without renumbering. PHP preserves the
    /// append index (including past unsets) and uses hash storage even
    /// when the sorted integer keys happen to be consecutive. The caller
    /// supplies a permutation of this array's live physical positions.
    pub fn reordered(&self, positions: impl Iterator<Item = usize>) -> Self {
        let entries = positions
            .map(|pos| {
                let (key, value) = self.entry_at(pos).expect("live sort position");
                Entry {
                    key,
                    value: Some(value.clone()),
                }
            })
            .collect();
        Self::from_storage(
            Storage::Map(OrderedMap::new(entries)),
            0,
            self.next_free_index(),
        )
    }

    /// Puts the live entries in the order of `positions`, a permutation of
    /// their physical positions, as [`PhpArray::reordered`] does, or with
    /// `renumber` as a list. The entries move: an array with one owner is
    /// sorted without touching the reference count of any element.
    pub fn reorder(&mut self, positions: impl ExactSizeIterator<Item = usize>, renumber: bool) {
        let mark = self.mark_in_place();
        self.release_memory();
        let start = self.list_start;
        let mut old = std::mem::take(&mut self.storage);
        let count = positions.len();
        let mut take = |position: usize| match &mut old {
            Storage::List(slots) => (
                ArrayKey::Int(super::storage::list_key(start, position)),
                slots[position].take(),
            ),
            Storage::Map(map) => {
                let entry = &mut map.entries[position];
                let key = std::mem::replace(&mut entry.key, ArrayKey::Int(0));
                (key, entry.value.take())
            }
        };
        if renumber {
            let mut slots = Vec::with_capacity(count);
            slots.extend(positions.map(|position| take(position).1));
            *self = Self::from_list_slots(slots);
            self.mark = mark;
            return;
        }
        let mut entries = super::recycle::entries(count);
        entries.extend(positions.map(|position| {
            let (key, value) = take(position);
            Entry { key, value }
        }));
        *self = Self::from_storage(
            Storage::Map(OrderedMap::new(entries)),
            0,
            self.next_free_index(),
        );
        self.mark = mark;
    }

    /// Copy a dense run with consecutive output keys. The first key must
    /// fit the packed representation's signed 32-bit base. Wider keys use
    /// the ordinary map insertion path. Keep the copy in the slot loop so
    /// there is no intermediate Value per element at the call boundary.
    pub fn copy_dense_range(&self, range: Range<usize>, first: i64) -> Option<Self> {
        let (_, slots) = self.dense_slots()?;
        let source = slots.get(range)?;
        if source.is_empty() {
            return Some(Self::new());
        }
        let list_start = i32::try_from(first).ok()?;
        let slots = source.iter().map(|slot| self.copy_slot(slot)).collect();
        Some(Self::from_storage(
            Storage::List(slots),
            list_start,
            Some(first + source.len() as i64),
        ))
    }

    /// Array `+`. The left keys win. Both operands copy elements as on
    /// separation: a live alias stays shared, a lone reference becomes a value.
    /// A loop by reference over the left one goes on in the sum, as in a copy.
    pub(crate) fn union(array: &Shared<Self>, right: &Shared<Self>) -> Shared<Self> {
        // With no new keys a plain packed result can keep its existing
        // backing until the first write. A reference cell needs separation,
        // a running foreach needs its own mark, and the cursor and append
        // history of the right operand must not leak into a new result.
        if right.is_empty() && array.shareable_list() {
            return Shared::clone(array);
        }
        if array.is_empty()
            && !array.has_next_free()
            && array.mark == Default::default()
            && right.shareable_list()
        {
            return Shared::clone(right);
        }
        Shared::new(array.union_copy(right))
    }

    fn shareable_list(&self) -> bool {
        self.pos == 0
            && self.mark == Default::default()
            && self.dead == 0
            && self.list_start == 0
            && matches!(&self.storage, Storage::List(slots)
                if self.next_free_index() == Some(slots.len() as i64)
                    && !slots.iter().any(|slot| matches!(slot, Some(Value::Reference(_)))))
    }

    fn union_copy(&self, right: &Self) -> Self {
        // Zend duplicates an empty array without a table. Its first
        // insertion starts a packed table for keys below HT_MIN_SIZE,
        // resetting even the append index left by unset or array_pop.
        const HT_MIN_SIZE: i64 = 8;
        if self.has_next_free()
            && self.is_empty()
            && matches!(right.first(), Some((ArrayKey::Int(0..HT_MIN_SIZE), _)))
        {
            let mut result = Self::new();
            result.merge_missing(right);
            return self.continued_by(result);
        }
        match (self.dense_slots(), &right.storage) {
            (Some((start, left)), Storage::List(other))
                if right.dead == 0 && self.list_start == right.list_start =>
            {
                // Only the suffix beyond the left keys can contribute.
                if other.len() <= left.len() {
                    return self.clone();
                }
                let slots = left
                    .iter()
                    .map(|slot| self.copy_slot(slot))
                    .chain(other[left.len()..].iter().map(|slot| right.copy_slot(slot)))
                    .collect();
                let mut result = Self::from_storage(
                    Storage::List(slots),
                    self.list_start,
                    Some(start + other.len() as i64),
                );
                result.preserve_append_index(self);
                result.pos = self.copied_pointer();
                self.continued_by(result)
            }
            (Some((start, left)), Storage::Map(map))
                if map
                    .entries
                    .iter()
                    .any(|e| e.value.is_some() && e.has_string_key()) =>
            {
                // A string key requires a map. Copy the packed slots into
                // their final entries instead of allocating a temporary list.
                let mut result = Self::new();
                if let Some(next) = self.next_free_index() {
                    result.set_next_free(next);
                }
                result.pos = self.copied_pointer();
                let keys = start..start + left.len() as i64;
                let mut entries = super::recycle::entries(left.len() + right.len());
                entries.extend(left.iter().enumerate().map(|(i, slot)| Entry {
                    key: ArrayKey::Int(start + i as i64),
                    value: self.copy_slot(slot),
                }));
                // Right keys are distinct. A range check rules out all
                // collisions with the left, so index the result only once.
                for entry in &map.entries {
                    let Some(value) = &entry.value else { continue };
                    if let ArrayKey::Int(key) = entry.key {
                        if keys.contains(&key) {
                            continue;
                        }
                        result.note_int_key(key);
                    }
                    entries.push(Entry {
                        key: entry.key.clone(),
                        value: Some(right.copy_element(value)),
                    });
                }
                result.storage = Storage::Map(OrderedMap::new(entries));
                result.charge_initial();
                self.continued_by(result)
            }
            _ => {
                // Few keys on the left leave nearly all of the right to add.
                let room = match self.storage.len() <= SCAN_LIMIT {
                    true => right.len(),
                    false => 0,
                };
                let mut result = self.copy_with_room(room);
                result.merge_missing(right);
                result
            }
        }
    }

    /// `array_merge()`: the entries of all arrays in order, integer keys
    /// renumbered from 0 and a string key's later value in its first place.
    /// A sole-owner reference cell becomes its value in the copy. As in PHP,
    /// two arrays of which one is empty give the other one itself, with its
    /// internal pointer, when its keys stay as they are.
    pub fn merged<'a>(arrays: impl Iterator<Item = &'a Shared<Self>> + Clone) -> Shared<Self> {
        let total: usize = arrays.clone().map(|array| array.len()).sum();
        if total == 0 {
            return Self::empty_rc();
        }
        if let Some(only) = Self::merged_with_empty(arrays.clone()) {
            return only;
        }
        Self::joined(arrays, total).map_or_else(Self::empty_rc, Shared::new)
    }

    /// `[...$first, ...$second]`: the entries of all arrays in order, with the
    /// keys and values of [`PhpArray::merged`], and always a new array: the
    /// internal pointer of an operand does not come along. `None` when the
    /// memory limit refuses it.
    pub fn unpacked<'a>(
        arrays: impl Iterator<Item = &'a Shared<Self>> + Clone,
    ) -> Option<Shared<Self>> {
        let total = arrays.clone().map(|array| array.len()).sum();
        if total == 0 {
            return Some(Shared::new(Self::new()));
        }
        Self::joined(arrays, total).map(Shared::new)
    }

    /// `['id' => 1, ...$source]`: adds the entries of `source` to an array
    /// that is being built. An integer key becomes the next free one, which
    /// fails when there is none.
    pub fn unpack(&mut self, source: &Self) -> Result<(), crate::OpError> {
        for (key, value) in source.iter() {
            let value = source.copy_element(value);
            if matches!(key, ArrayKey::Int(_)) {
                self.push(value)?;
            } else {
                self.insert(key, value);
            }
        }
        Ok(())
    }

    /// The `total` entries of `arrays`, one after another. `None` when the
    /// memory limit refuses them.
    fn joined<'a>(
        arrays: impl Iterator<Item = &'a Shared<Self>> + Clone,
        total: usize,
    ) -> Option<Self> {
        let mut keyed = arrays
            .clone()
            .enumerate()
            .filter_map(|(i, array)| match &array.storage {
                Storage::Map(map) if map.entries.iter().any(Entry::has_string_key) => Some(i),
                _ => None,
            });
        if keyed.next().is_some() {
            // No key can repeat before the second input with string keys.
            let distinct = keyed.next().unwrap_or(usize::MAX);
            return Self::merged_map(arrays, total, distinct);
        }
        let mut slots = reserve_slots(total)?;
        for array in arrays {
            match &array.storage {
                Storage::List(values) if array.dead == 0 => {
                    slots.extend(values.iter().map(|slot| array.copy_slot(slot)));
                }
                Storage::List(values) => {
                    slots.extend(
                        values
                            .iter()
                            .filter(|slot| slot.is_some())
                            .map(|slot| array.copy_slot(slot)),
                    );
                }
                Storage::Map(map) => {
                    slots.extend(
                        map.entries
                            .iter()
                            .filter(|entry| entry.value.is_some())
                            .map(|entry| array.copy_slot(&entry.value)),
                    );
                }
            }
        }
        Some(Self::from_list_slots(slots))
    }

    /// The other of two arrays of which one is empty, when a merge would not
    /// change its keys.
    pub fn merged_with_empty<'a>(
        mut arrays: impl Iterator<Item = &'a Shared<Self>>,
    ) -> Option<Shared<Self>> {
        let (first, second) = (arrays.next()?, arrays.next()?);
        if arrays.next().is_some() {
            return None;
        }
        let other = match (first.is_empty(), second.is_empty()) {
            (true, false) => second,
            (false, true) => first,
            _ => return None,
        };
        other
            .keeps_its_keys_in_a_merge()
            .then(|| Shared::clone(other))
    }

    /// Whether renumbering this array's integer keys would change nothing.
    /// Holes after the last value are none to PHP, which shortens the array
    /// when its last value is unset.
    fn keeps_its_keys_in_a_merge(&self) -> bool {
        match &self.storage {
            Storage::List(values) => {
                self.list_start == 0
                    && (self.dead == 0 || values[..self.len()].iter().all(Option::is_some))
            }
            Storage::Map(map) => map
                .entries
                .iter()
                .all(|entry| entry.value.is_none() || entry.has_string_key()),
        }
    }

    /// All integer keys are renumbered and the first input with string
    /// keys has no duplicates of its own. Copy that entire prefix directly
    /// into the final entries before building the index for later inputs.
    fn merged_map<'a>(
        arrays: impl Iterator<Item = &'a Shared<Self>>,
        total: usize,
        distinct: usize,
    ) -> Option<Self> {
        // The first loop can meet the end of the arrays, and the second asks
        // for more. Not every iterator, `map_while` for one, stays ended.
        let mut arrays = arrays.fuse();
        let mut entries = if total <= SCAN_LIMIT {
            super::recycle::entries(total)
        } else {
            reserve_slots(total)?
        };
        let mut next = 0;
        // The first map that is copied, while nothing came before it.
        let mut first: Option<&OrderedMap> = None;
        for array in arrays.by_ref().take(distinct) {
            if entries.is_empty()
                && let Storage::Map(map) = &array.storage
            {
                first = Some(map);
            }
            array.merge_entries(&mut next, |key, value| {
                entries.push(Entry {
                    key,
                    value: Some(value),
                });
            });
        }
        // `array_merge($defaults, $options)`: the entries so far are those of
        // `$defaults`, without holes or new numbers, so its index is theirs.
        let index = first
            .filter(|map| next == 0 && map.entries.len() == entries.len())
            .and_then(OrderedMap::index_to_share);
        let mut result = match index {
            Some(index) => OrderedMap {
                entries,
                index: Some(index),
            },
            None => OrderedMap::from_prefix(entries, total),
        };
        for array in arrays {
            // Where the next key is if this array has the order of the result.
            // Comparing text for nothing costs, so a few misses end the guess.
            let mut near = 0;
            let mut misses = 0;
            array.merge_entries(&mut next, |key, value| {
                if misses < 4 && !matches!(key, ArrayKey::Int(_)) {
                    if result.is_at(near, &key) {
                        result.entries[near].value = Some(value);
                        near += 1;
                        return;
                    }
                    misses += 1;
                }
                // Without an index, most keys are found or not by address.
                let place = match &key {
                    ArrayKey::Int(_) => None,
                    _ if result.shares_index() => result.find(&key),
                    _ if result.index.is_some() => {
                        result.insert(key, value);
                        return;
                    }
                    ArrayKey::Interned(key) => result.find_interned(key),
                    ArrayKey::String(key) => result.find_str(key),
                };
                match place {
                    Some(place) => {
                        result.entries[place].value = Some(value);
                        near = place + 1;
                    }
                    None => {
                        if result.shares_index() {
                            result.own_index(total);
                        }
                        result.append(key, value);
                    }
                }
            });
        }
        let next = (next > 0).then_some(next);
        Some(Self::from_storage(Storage::Map(result), 0, next))
    }

    /// Copy the live entries in order, renumbering only integer keys.
    #[inline]
    fn merge_entries(&self, next: &mut i64, mut write: impl FnMut(ArrayKey, Value)) {
        let mut number = || {
            let key = ArrayKey::Int(*next);
            *next += 1;
            key
        };
        match &self.storage {
            Storage::List(slots) => {
                for value in slots.iter().flatten() {
                    write(number(), self.copy_element(value));
                }
            }
            Storage::Map(map) => {
                for entry in &map.entries {
                    let Some(value) = &entry.value else { continue };
                    let key = if entry.has_string_key() {
                        entry.key.clone()
                    } else {
                        number()
                    };
                    write(key, self.copy_element(value));
                }
            }
        }
    }

    /// `array_replace()`: a copy of this array in which each entry of
    /// `others`, in order, replaces the value of its key or is added.
    pub fn replaced<'a>(&self, others: impl Iterator<Item = &'a Shared<Self>> + Clone) -> Self {
        let mut result = self.clone();
        if let Storage::Map(map) = &mut result.storage {
            let address = map.entries.as_ptr() as usize;
            let old_ec = map.entries.capacity();
            let old_ic = map.index_bytes();
            map.entries
                .reserve(others.clone().map(|other| other.len()).sum());
            if map.entries.capacity() != old_ec {
                result.sync_memory(Self::map_bytes(old_ec, old_ic), address);
            }
        }
        for other in others {
            for (key, value) in other.iter() {
                result.insert(key, other.copy_element(value));
            }
        }
        result
    }

    /// `array_pad()` of a list, which keeps every reference, also one that
    /// nothing else holds.
    pub fn pad_list(&self, value: &Value, count: usize, in_front: bool) -> Option<Self> {
        let (_, entries) = self.dense_slots()?;
        let mut slots = reserve_slots(entries.len().checked_add(count)?)?;
        let copies = entries
            .iter()
            .map(|slot| slot.as_ref().map(Self::raw_element));
        if in_front {
            slots.resize(count, Some(value.clone()));
            slots.extend(copies);
        } else {
            slots.extend(copies);
            slots.resize(entries.len() + count, Some(value.clone()));
        }
        Some(Self::from_list_slots(slots))
    }

    /// Move the removed slots into the return value. The caller has already
    /// separated the array and clamped the range to its live entries.
    pub fn splice_list(
        &mut self,
        range: Range<usize>,
        replacement: impl Iterator<Item = Value>,
    ) -> Option<Self> {
        if self.dead != 0 {
            return None;
        }
        let Storage::List(slots) = &mut self.storage else {
            return None;
        };
        let address = slots.as_ptr() as usize;
        let old_cap = slots.capacity();
        let removed = slots.splice(range, replacement.map(Some)).collect();
        let new_cap = slots.capacity();
        let len = slots.len();
        self.list_start = 0;
        self.pos = 0;
        self.next_free = len as i64;
        self.set_has_next_free(len != 0);
        if new_cap != old_cap {
            self.sync_memory(old_cap * std::mem::size_of::<Option<Value>>(), address);
        }
        Some(Self::from_list_slots(removed))
    }

    /// Strict integer and byte-string search. The outer None requests the
    /// ordinary comparison path (including any reference borrow errors).
    pub fn strict_scalar_search(&self, needle: &Value) -> Option<Option<ArrayKey>> {
        match needle {
            Value::Int(n) => self.find_scalar(|v| matches!(v, Value::Int(i) if i == n)),
            _ => {
                let bytes = needle.as_str_bytes()?;
                self.find_scalar(|v| v.as_str_bytes() == Some(bytes))
            }
        }
    }

    fn find_scalar(&self, matches: impl Fn(&Value) -> bool) -> Option<Option<ArrayKey>> {
        let check = |value: &Value| match value {
            Value::Reference(cell) => {
                let borrowed = cell.try_borrow().ok()?;
                Some(matches(&borrowed))
            }
            _ => Some(matches(value)),
        };
        match &self.storage {
            Storage::List(slots) => {
                for (i, slot) in slots.iter().enumerate() {
                    if let Some(value) = slot
                        && check(value)?
                    {
                        return Some(Some(ArrayKey::Int(i64::from(self.list_start) + i as i64)));
                    }
                }
            }
            Storage::Map(map) => {
                for entry in &map.entries {
                    if let Some(value) = &entry.value
                        && check(value)?
                    {
                        return Some(Some(entry.key.clone()));
                    }
                }
            }
        }
        Some(None)
    }
}
