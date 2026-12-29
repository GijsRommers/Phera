//! The two storage shapes behind `PhpArray`, and the index of a large map.
//!
//! A slot that holds `None` is a hole left by `unset`. Holes keep the
//! positions of later slots fixed, because a running `foreach` remembers a
//! position, not a key.

use foldhash::fast::RandomState;
use hashbrown::HashTable;
use hashbrown::hash_table::Entry as HashEntry;
use std::hash::BuildHasher;
use std::rc::Rc;
use std::sync::OnceLock;

use super::{ArrayKey, KeyRef};
use crate::intern::InternedStr;
use crate::string::PhpString;
use crate::value::Value;

/// A map with at most this many slots finds a key by comparing it with each
/// stored key in turn, and has no index. Measured when the two shapes were
/// written: building and reading a map of 8 string keys takes about 60% of
/// the cycles by scanning that it takes with an index, 4 keys about 50%.
pub(super) const SCAN_LIMIT: usize = 8;

/// Process-wide randomized hash seed shared across all arrays and interned
/// strings, matching Zend's per-process seed so pre-computed `InternedStr`
/// hashes work directly in every `PhpArray` without per-array rehashing.
#[inline(always)]
fn array_hasher() -> &'static RandomState {
    static HASHER: OnceLock<RandomState> = OnceLock::new();
    HASHER.get_or_init(RandomState::default)
}

#[inline]
pub(crate) fn hash_str_bytes(bytes: &[u8]) -> u64 {
    array_hasher().hash_one(bytes)
}

#[inline]
pub(crate) fn hash_string_key(bytes: &[u8]) -> u32 {
    string_index_hash(hash_str_bytes(bytes))
}

#[inline]
pub(crate) fn hash_int_key(key: i64) -> u64 {
    array_hasher().hash_one(key)
}

#[inline]
fn hash_array_key(key: &ArrayKey) -> u32 {
    match key {
        ArrayKey::Int(i) => short_hash(hash_int_key(*i)),
        ArrayKey::Interned(s) => s.array_hash(),
        ArrayKey::String(s) => s.array_hash(),
    }
}

/// One slot of a map: the key is stored once, here.
#[derive(Clone)]
pub(super) struct Entry {
    pub key: ArrayKey,
    pub value: Option<Value>,
}

impl Entry {
    #[inline(always)]
    pub fn has_string_key(&self) -> bool {
        !matches!(self.key, ArrayKey::Int(_))
    }
}

#[derive(Clone)]
pub(super) enum Storage {
    /// Consecutive integer keys `list_start, list_start + 1, ...` stored without keys.
    /// Keeping `List` at 24 bytes lets the enum tag sit in `OrderedMap`'s niche so
    /// `size_of::<Storage>() == 32` and `size_of::<PhpArray>() == 56`.
    List(Vec<Option<Value>>),
    Map(OrderedMap),
}

/// Maps an integer key to its slot position in a `Storage::List` starting at `start`.
#[inline(always)]
pub(super) fn list_index(start: i32, key: i64) -> Option<usize> {
    let base = i64::from(start);
    if key < base {
        return None;
    }
    usize::try_from(key.abs_diff(base)).ok()
}

/// Maps a slot position in a `Storage::List` starting at `start` to its integer key.
#[inline(always)]
pub(super) fn list_key(start: i32, position: usize) -> i64 {
    i64::from(start) + position as i64
}

impl Default for Storage {
    fn default() -> Self {
        Self::List(Vec::new())
    }
}

/// Entries in insertion order. The index is behind a pointer so that a
/// small map, which has none, pays one pointer for it. Maps with the same
/// keys at the same positions, such as the rows of a query and the copies of
/// an array, share it until one of them gets or loses a key.
#[derive(Clone)]
pub(super) struct OrderedMap {
    pub entries: Vec<Entry>,
    pub index: Option<Rc<Index>>,
}

/// A hash table of entry positions. It stores no keys: comparing goes
/// through the key in the entry, which is the only copy. Each slot keeps 32
/// bits of its key's hash beside the position, as PHP's buckets keep the
/// hash: growing the table never hashes a key again, and a probe that meets
/// another key's slot is turned away without reading that entry.
#[derive(Clone)]
pub(super) struct Index {
    pub positions: HashTable<Slot>,
}

/// One slot of an [`Index`]: where the entry is, and its key's hash.
#[derive(Clone, Copy, Debug)]
pub(super) struct Slot {
    position: u32,
    hash: u32,
}

impl Slot {
    #[inline(always)]
    fn new(position: usize, hash: u32) -> Self {
        let position = u32::try_from(position).expect("array position fits u32");
        Self { position, hash }
    }

    #[inline(always)]
    fn position(self) -> usize {
        self.position as usize
    }

    /// The hash the table files this slot under. Only 32 bits are kept, so
    /// they go to both halves: the table takes its bucket from the low bits
    /// and its control byte from the top ones.
    #[inline(always)]
    fn table_hash(self) -> u64 {
        spread(self.hash)
    }
}

/// The 32 bits of a key's hash that an [`Index`] keeps.
#[inline(always)]
fn short_hash(hash: u64) -> u32 {
    (hash >> 32) as u32
}

/// String caches reserve zero for an uncomputed hash.
#[inline(always)]
pub(crate) fn string_index_hash(hash: u64) -> u32 {
    short_hash(hash).max(1)
}

#[inline(always)]
fn spread(short: u32) -> u64 {
    let short = u64::from(short);
    short | (short << 32)
}

impl Storage {
    /// Number of slots, holes included.
    #[inline]
    pub fn len(&self) -> usize {
        match self {
            Self::List(values) => values.len(),
            Self::Map(map) => map.entries.len(),
        }
    }

    /// Drops every slot from `position` on. The caller has taken their
    /// values out of the index already (only holes and the removed entry
    /// are past `position`).
    pub fn truncate(&mut self, position: usize) {
        match self {
            Self::List(values) => values.truncate(position),
            Self::Map(map) => map.entries.truncate(position),
        }
    }

    /// The value at `position`, or `None` for a hole or past the end.
    #[inline]
    pub fn value(&self, position: usize) -> Option<&Value> {
        match self {
            Self::List(values) => values.get(position)?.as_ref(),
            Self::Map(map) => map.entries.get(position)?.value.as_ref(),
        }
    }

    /// The slot at `position`, so it can be filled or emptied.
    #[inline]
    pub fn slot_mut(&mut self, position: usize) -> Option<&mut Option<Value>> {
        match self {
            Self::List(values) => values.get_mut(position),
            Self::Map(map) => map.entries.get_mut(position).map(|entry| &mut entry.value),
        }
    }

    /// Storage for entries that have no holes: a list when their keys are
    /// consecutive integers starting from an `i32` offset, else a map.
    /// Compaction and shift use this to turn a map back into a list.
    pub fn from_entries(entries: Vec<Entry>) -> (i32, Self) {
        let Some(first) = entries.first() else {
            return (0, Self::List(Vec::new()));
        };
        if let ArrayKey::Int(base) = first.key
            && let Ok(start) = i32::try_from(base)
            && entries
                .iter()
                .enumerate()
                .all(|(position, entry)| entry.key == ArrayKey::Int(list_key(start, position)))
        {
            (
                start,
                Self::List(entries.into_iter().map(|entry| entry.value).collect()),
            )
        } else {
            (0, Self::Map(OrderedMap::new(entries)))
        }
    }
}

impl super::PhpArray {
    /// Convert a list and append a missing key before building the index.
    /// Keep holes in place so existing iteration positions stay valid.
    pub(super) fn promote_and_append(&mut self, key: ArrayKey, value: Value) {
        let Storage::List(values) = &mut self.storage else {
            unreachable!("only lists need promotion");
        };
        let address = values.as_ptr() as usize;
        let old_bytes = values.capacity() * std::mem::size_of::<Option<Value>>();
        let start = std::mem::take(&mut self.list_start);
        let mut entries = if values.is_empty() {
            super::recycle::entries(SCAN_LIMIT)
        } else {
            // from_entries can reuse a map allocation for smaller list slots.
            // Size by length so repeated round trips don't double the capacity.
            let capacity = (values.len() + 1).next_power_of_two().max(SCAN_LIMIT);
            let mut entries = super::recycle::entries(capacity);
            entries.extend(std::mem::take(values).into_iter().enumerate().map(
                |(position, value)| Entry {
                    key: ArrayKey::Int(list_key(start, position)),
                    value,
                },
            ));
            entries
        };
        entries.push(Entry {
            key,
            value: Some(value),
        });
        self.storage = Storage::Map(OrderedMap::new(entries));
        self.sync_memory(old_bytes, address);
    }
}

impl OrderedMap {
    #[inline(always)]
    pub fn index_bytes(&self) -> usize {
        match &self.index {
            None => 0,
            Some(index) => size_of::<Index>() + index.positions.allocation_size(),
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: super::recycle::entries(capacity),
            index: (capacity > SCAN_LIMIT).then(|| {
                Rc::new(Index {
                    positions: HashTable::with_capacity(capacity),
                })
            }),
        }
    }

    #[inline]
    pub fn new(entries: Vec<Entry>) -> Self {
        // A small map, the usual kind, has no index: decided without a call.
        let index = if entries.len() > SCAN_LIMIT {
            Index::build(&entries)
        } else {
            None
        };
        Self { entries, index }
    }

    /// Index a distinct prefix with room for the rest of the entries.
    pub(super) fn from_prefix(entries: Vec<Entry>, capacity: usize) -> Self {
        let index = Index::build_with_capacity(&entries, capacity);
        Self { entries, index }
    }

    /// Whether the live entry at `position` has this key. Arrays that are
    /// merged often have the same keys in the same order, so the place after
    /// the last key found is worth a look before the index.
    #[inline(always)]
    pub fn is_at(&self, position: usize, key: &ArrayKey) -> bool {
        self.entries
            .get(position)
            .is_some_and(|entry| entry.value.is_some() && entry.key == *key)
    }

    /// Whether other maps have the index of this one.
    #[inline]
    pub fn shares_index(&self) -> bool {
        self.index
            .as_ref()
            .is_some_and(|index| Rc::strong_count(index) != 1)
    }

    /// The index, for another map that starts with all keys of this one.
    /// `None` when it takes more memory than the entries do, which growing
    /// one key at a time never gives: `array_pop` leaves the index as large
    /// as the array once was, and each map that holds an index is charged
    /// for all of it. The allocated size counts, because the capacity of a
    /// table leaves out what removed keys still take.
    pub fn index_to_share(&self) -> Option<Rc<Index>> {
        let index = self.index.as_ref()?;
        let fits = self.index_bytes() <= self.entries.len() * size_of::<Entry>();
        fits.then(|| Rc::clone(index))
    }

    /// Gives this map an index of its own with room for `capacity` keys.
    pub fn own_index(&mut self, capacity: usize) {
        match &mut self.index {
            Some(shared) if shared.positions.capacity() >= capacity => {
                Rc::make_mut(shared);
            }
            // In the order of the entries: walking the old table instead
            // takes fewer instructions but more cycles.
            _ => self.index = Index::build_with_capacity(&self.entries, capacity),
        }
    }

    /// Position of the live entry with this key.
    #[inline]
    pub fn find(&self, key: &ArrayKey) -> Option<usize> {
        match &self.index {
            None => self
                .entries
                .iter()
                .position(|entry| entry.value.is_some() && entry.key == *key),
            Some(index) => index.find(&self.entries, key),
        }
    }

    /// Position of the live entry with integer key `key`.
    #[inline]
    pub fn find_int(&self, key: i64) -> Option<usize> {
        match &self.index {
            None => self.entries.iter().position(|entry| {
                entry.value.is_some() && matches!(entry.key, ArrayKey::Int(k) if k == key)
            }),
            Some(index) => index.find_int(&self.entries, key),
        }
    }

    /// Position of the live entry with non-numeric interned string key `key`.
    ///
    /// Nearly every constant key of a small array is found by its address.
    /// The text of other keys is compared in a second function, so that this
    /// one calls nothing in its loop and has no registers to save.
    #[inline]
    pub fn find_interned(&self, key: &'static InternedStr) -> Option<usize> {
        let Some(index) = &self.index else {
            let mut other_strings = false;
            for (position, entry) in self.entries.iter().enumerate() {
                match &entry.key {
                    ArrayKey::Interned(k) if std::ptr::eq(*k, key) && entry.value.is_some() => {
                        return Some(position);
                    }
                    ArrayKey::String(_) => other_strings = true,
                    _ => {}
                }
            }
            return match other_strings {
                true => self.find_interned_text(key),
                false => None,
            };
        };
        index.find_interned(&self.entries, key)
    }

    /// Position of the live entry whose key has the text of `key` in a
    /// string of its own, in a map without an index.
    #[inline(never)]
    fn find_interned_text(&self, key: &'static InternedStr) -> Option<usize> {
        self.entries.iter().position(|entry| {
            entry.value.is_some() && matches!(&entry.key, ArrayKey::String(k) if k.eq_interned(key))
        })
    }

    /// Position of the live entry with non-numeric dynamic string key `key`.
    #[inline]
    pub fn find_str(&self, key: &PhpString) -> Option<usize> {
        match &self.index {
            None => self.entries.iter().position(|entry| {
                entry.value.is_some()
                    && match &entry.key {
                        ArrayKey::Interned(k) => key.eq_interned(k),
                        ArrayKey::String(k) => k == key,
                        ArrayKey::Int(_) => false,
                    }
            }),
            Some(index) => index.find_str(&self.entries, key.as_bytes(), key.array_hash()),
        }
    }

    /// Position of the live entry with non-numeric string key bytes `bytes`.
    #[inline]
    pub fn find_str_bytes(&self, bytes: &[u8]) -> Option<usize> {
        match &self.index {
            None => self.entries.iter().position(|entry| {
                entry.value.is_some()
                    && match &entry.key {
                        ArrayKey::Interned(k) => k.as_bytes() == bytes,
                        ArrayKey::String(k) => k.as_bytes() == bytes,
                        ArrayKey::Int(_) => false,
                    }
            }),
            Some(index) => index.find_str(&self.entries, bytes, hash_string_key(bytes)),
        }
    }

    /// Single-probe insert or update that refuses to overwrite a PHP
    /// reference, returning `Err(value)` untouched when the slot is a
    /// reference. The key is hashed once, whether it is found or added.
    pub fn insert_if_not_ref(
        &mut self,
        key: ArrayKey,
        value: Value,
    ) -> Result<Option<Value>, Value> {
        match &mut self.index {
            None => {
                if let Some(entry) = self
                    .entries
                    .iter_mut()
                    .find(|entry| entry.value.is_some() && entry.key == key)
                {
                    if entry.value.as_ref().is_some_and(Value::is_reference) {
                        return Err(value);
                    }
                    return Ok(entry.value.replace(value));
                }
                self.entries.push(Entry {
                    key,
                    value: Some(value),
                });
                if self.entries.len() > SCAN_LIMIT {
                    self.index = Index::build(&self.entries);
                }
                Ok(None)
            }
            Some(table) => {
                let Some(table) = Rc::get_mut(table) else {
                    return match self.shared_entry(&key) {
                        Some(slot) if slot.as_ref().is_some_and(Value::is_reference) => Err(value),
                        Some(slot) => Ok(slot.replace(value)),
                        None => {
                            self.append(key, value);
                            Ok(None)
                        }
                    };
                };
                let short = hash_array_key(&key);
                let entries = &mut self.entries;
                match table.positions.entry(
                    spread(short),
                    |slot| slot.hash == short && entries[slot.position()].key == key,
                    |slot| slot.table_hash(),
                ) {
                    HashEntry::Occupied(occupied) => {
                        let position = occupied.get().position();
                        if entries[position]
                            .value
                            .as_ref()
                            .is_some_and(Value::is_reference)
                        {
                            return Err(value);
                        }
                        Ok(entries[position].value.replace(value))
                    }
                    HashEntry::Vacant(vacant) => {
                        vacant.insert(Slot::new(entries.len(), short));
                        entries.push(Entry {
                            key,
                            value: Some(value),
                        });
                        Ok(None)
                    }
                }
            }
        }
    }

    /// Single-probe insert or update: replaces an existing live entry's value
    /// and returns it, or appends a new entry and returns `None`.
    pub fn insert(&mut self, key: ArrayKey, value: Value) -> Option<Value> {
        match &mut self.index {
            None => {
                if let Some(entry) = self
                    .entries
                    .iter_mut()
                    .find(|entry| entry.value.is_some() && entry.key == key)
                {
                    return entry.value.replace(value);
                }
                self.entries.push(Entry {
                    key,
                    value: Some(value),
                });
                if self.entries.len() > SCAN_LIMIT {
                    self.index = Index::build(&self.entries);
                }
                None
            }
            Some(index) => {
                let Some(index) = Rc::get_mut(index) else {
                    if let Some(slot) = self.shared_entry(&key) {
                        return slot.replace(value);
                    }
                    self.append(key, value);
                    return None;
                };
                let short = hash_array_key(&key);
                let entries = &mut self.entries;
                match index.positions.entry(
                    spread(short),
                    |slot| slot.hash == short && entries[slot.position()].key == key,
                    |slot| slot.table_hash(),
                ) {
                    HashEntry::Occupied(occupied) => {
                        let position = occupied.get().position();
                        entries[position].value.replace(value)
                    }
                    HashEntry::Vacant(vacant) => {
                        vacant.insert(Slot::new(entries.len(), short));
                        entries.push(Entry {
                            key,
                            value: Some(value),
                        });
                        None
                    }
                }
            }
        }
    }

    /// Position of the live entry with this key, and whether it is new: a
    /// missing one is added at the end, holding null. `key` is not a string
    /// that names an integer. A stored key is made only for a new entry,
    /// and the key is hashed once.
    pub fn position_or_append(&mut self, key: KeyRef<'_>) -> (usize, bool) {
        let Some(index) = &mut self.index else {
            let found = match key {
                KeyRef::Int(integer) => self.find_int(integer),
                KeyRef::Interned(string) => self.find_interned(string),
                KeyRef::Str(string) => self.find_str(string),
            };
            if let Some(position) = found {
                return (position, false);
            }
            self.append(key.to_key(), Value::Null);
            return (self.entries.len() - 1, true);
        };
        let Some(index) = Rc::get_mut(index) else {
            let key = key.to_key();
            if let Some(position) = self.find(&key) {
                return (position, false);
            }
            self.append(key, Value::Null);
            return (self.entries.len() - 1, true);
        };
        let short = match key {
            KeyRef::Int(integer) => short_hash(hash_int_key(integer)),
            KeyRef::Interned(string) => string.array_hash(),
            KeyRef::Str(string) => string.array_hash(),
        };
        let entries = &mut self.entries;
        match index.positions.entry(
            spread(short),
            |slot| slot.hash == short && names(&entries[slot.position()].key, key),
            |slot| slot.table_hash(),
        ) {
            HashEntry::Occupied(occupied) => (occupied.get().position(), false),
            HashEntry::Vacant(vacant) => {
                let position = entries.len();
                vacant.insert(Slot::new(position, short));
                entries.push(Entry {
                    key: key.to_key(),
                    value: Some(Value::Null),
                });
                (position, true)
            }
        }
    }

    /// Single-probe insert of an entry whose key is not in the map yet:
    /// returns `false` without cloning `key` or `value` when a live entry
    /// with the key exists, otherwise appends one and returns `true`. The
    /// key is hashed once, whether it is found or added.
    pub fn insert_if_absent(&mut self, key: &ArrayKey, value: &Value) -> bool {
        match &mut self.index {
            None => {
                if self
                    .entries
                    .iter()
                    .any(|entry| entry.value.is_some() && &entry.key == key)
                {
                    return false;
                }
                self.entries.push(Entry {
                    key: key.clone(),
                    value: Some(value.clone()),
                });
                if self.entries.len() > SCAN_LIMIT {
                    self.index = Index::build(&self.entries);
                }
                true
            }
            Some(table) => {
                let Some(table) = Rc::get_mut(table) else {
                    let absent = self.shared_entry(key).is_none();
                    if absent {
                        self.append(key.clone(), value.clone());
                    }
                    return absent;
                };
                let short = hash_array_key(key);
                let entries = &mut self.entries;
                match table.positions.entry(
                    spread(short),
                    |slot| slot.hash == short && entries[slot.position()].key == *key,
                    |slot| slot.table_hash(),
                ) {
                    HashEntry::Occupied(_) => false,
                    HashEntry::Vacant(vacant) => {
                        vacant.insert(Slot::new(entries.len(), short));
                        entries.push(Entry {
                            key: key.clone(),
                            value: Some(value.clone()),
                        });
                        true
                    }
                }
            }
        }
    }

    /// The value of the live entry with this key, in a map that shares its
    /// index: a value can be written without a copy of the index.
    #[cold]
    #[inline(never)]
    fn shared_entry(&mut self, key: &ArrayKey) -> Option<&mut Option<Value>> {
        let position = self.find(key)?;
        Some(&mut self.entries[position].value)
    }

    /// Appends an entry whose key is not in the map yet. The entry is pushed
    /// before it is indexed, so that a growing table can rehash through it.
    pub fn append(&mut self, key: ArrayKey, value: Value) {
        self.entries.push(Entry {
            key,
            value: Some(value),
        });
        match &mut self.index {
            Some(index) => Rc::make_mut(index).insert(&self.entries, self.entries.len() - 1),
            None if self.entries.len() > SCAN_LIMIT => self.index = Index::build(&self.entries),
            None => {}
        }
    }

    /// Unsets the live entry with this key.
    pub fn remove(&mut self, key: &ArrayKey) -> Option<Value> {
        let position = match &mut self.index {
            None => self.find(key)?,
            Some(index) => {
                // Without the key, a shared index stays shared.
                if Rc::get_mut(index).is_none() {
                    index.find(&self.entries, key)?;
                }
                Rc::make_mut(index).remove(&self.entries, key)?
            }
        };
        let (_, value) = self.make_hole(position);
        value
    }

    /// Unsets the live entry with integer key `key`.
    #[inline]
    pub fn remove_int(&mut self, key: i64) -> Option<Value> {
        let position = self.find_int(key)?;
        self.remove_at(position).1
    }

    /// Unsets the live entry with non-numeric interned string key `key`.
    #[inline]
    pub fn remove_interned(&mut self, key: &'static InternedStr) -> Option<Value> {
        let position = self.find_interned(key)?;
        self.remove_at(position).1
    }

    /// Unsets the live entry with non-numeric dynamic string key `key`.
    #[inline]
    pub fn remove_str(&mut self, key: &PhpString) -> Option<Value> {
        let position = self.find_str(key)?;
        self.remove_at(position).1
    }

    /// Unsets the entry at a live `position` and returns its key and value.
    pub fn remove_at(&mut self, position: usize) -> (ArrayKey, Option<Value>) {
        if let Some(index) = &mut self.index {
            Rc::make_mut(index).remove_position(&self.entries, position);
        }
        self.make_hole(position)
    }

    /// Replaces the key of a hole with `Int(0)`, so that a string key is
    /// freed now rather than when the array is compacted.
    fn make_hole(&mut self, position: usize) -> (ArrayKey, Option<Value>) {
        let entry = &mut self.entries[position];
        (
            std::mem::replace(&mut entry.key, ArrayKey::Int(0)),
            entry.value.take(),
        )
    }
}

/// Whether a stored key is the one `key` names (see
/// [`OrderedMap::position_or_append`]).
#[inline(always)]
fn names(stored: &ArrayKey, key: KeyRef<'_>) -> bool {
    match (stored, key) {
        (ArrayKey::Int(stored), KeyRef::Int(key)) => *stored == key,
        (ArrayKey::Interned(stored), KeyRef::Interned(key)) => std::ptr::eq(*stored, key),
        (ArrayKey::String(stored), KeyRef::Interned(key)) => stored.eq_interned(key),
        (ArrayKey::Interned(stored), KeyRef::Str(key)) => key.eq_interned(stored),
        (ArrayKey::String(stored), KeyRef::Str(key)) => stored == key,
        _ => false,
    }
}

impl Index {
    /// The index for `entries`, or `None` when they are few enough to scan.
    fn build(entries: &[Entry]) -> Option<Rc<Self>> {
        Self::build_with_capacity(entries, entries.len())
    }

    fn build_with_capacity(entries: &[Entry], capacity: usize) -> Option<Rc<Self>> {
        if capacity <= SCAN_LIMIT {
            return None;
        }
        let mut index = Self {
            positions: HashTable::with_capacity(capacity),
        };
        for (position, entry) in entries.iter().enumerate() {
            if entry.value.is_some() {
                index.insert(entries, position);
            }
        }
        Some(Rc::new(index))
    }

    #[inline]
    fn find(&self, entries: &[Entry], key: &ArrayKey) -> Option<usize> {
        let short = hash_array_key(key);
        self.positions
            .find(spread(short), |slot| {
                slot.hash == short && entries[slot.position()].key == *key
            })
            .map(|slot| slot.position())
    }

    #[inline]
    fn find_int(&self, entries: &[Entry], key: i64) -> Option<usize> {
        let short = short_hash(hash_int_key(key));
        self.positions
            .find(spread(short), |slot| {
                slot.hash == short
                    && matches!(entries[slot.position()].key, ArrayKey::Int(k) if k == key)
            })
            .map(|slot| slot.position())
    }

    #[inline(never)]
    fn find_interned(&self, entries: &[Entry], key: &'static InternedStr) -> Option<usize> {
        let short = key.array_hash();
        self.positions
            .find(spread(short), |slot| {
                slot.hash == short
                    && match &entries[slot.position()].key {
                        ArrayKey::Interned(k) => std::ptr::eq(*k, key),
                        ArrayKey::String(k) => k.as_bytes() == key.as_bytes(),
                        ArrayKey::Int(_) => false,
                    }
            })
            .map(|slot| slot.position())
    }

    #[inline]
    fn find_str(&self, entries: &[Entry], bytes: &[u8], short: u32) -> Option<usize> {
        self.positions
            .find(spread(short), |slot| {
                slot.hash == short
                    && match &entries[slot.position()].key {
                        ArrayKey::Interned(k) => k.as_bytes() == bytes,
                        ArrayKey::String(k) => k.as_bytes() == bytes,
                        ArrayKey::Int(_) => false,
                    }
            })
            .map(|slot| slot.position())
    }

    #[inline(always)]
    fn insert(&mut self, entries: &[Entry], position: usize) {
        let short = hash_array_key(&entries[position].key);
        self.positions
            .insert_unique(spread(short), Slot::new(position, short), |slot| {
                slot.table_hash()
            });
    }

    /// Drops the key from the index and returns where its entry is.
    fn remove(&mut self, entries: &[Entry], key: &ArrayKey) -> Option<usize> {
        let short = hash_array_key(key);
        let (slot, _) = self
            .positions
            .find_entry(spread(short), |slot| {
                slot.hash == short && entries[slot.position()].key == *key
            })
            .ok()?
            .remove();
        Some(slot.position())
    }

    /// Drops the live entry at `position` from the index. It compares
    /// positions, not keys, which is cheaper.
    fn remove_position(&mut self, entries: &[Entry], position: usize) {
        let short = hash_array_key(&entries[position].key);
        self.positions
            .find_entry(spread(short), |slot| slot.position() == position)
            .expect("every live entry is in the index")
            .remove();
    }
}
