//! A PHP array of 8-byte values: packed, or four parallel columns.
//!
//! ```text
//! [10, 20, 30]             vals [10, 20, 30]      keys are base + position
//! ['name' => 10, 7 => 20]  vals [10, 20]          keys   ['name', 7]
//!                                                 hashes [h(name), 7]
//!                          up to 8 slots: scan `hashes`, one cache line
//!                          above 8: `index`, open addressing over positions
//! ```
//!
//! The order, the holes and the internal pointer behave as in
//! [`PhpArray`](crate::PhpArray), whose documentation explains why: `unset`
//! leaves a hole, so that a running `foreach` keeps its position, and an
//! append or a pop drops the holes once they outnumber the entries.
//!
//! This type knows nothing of reference counts. A method that stores a value
//! or a key takes over the caller's reference, and one that removes it gives
//! it back; [`ValHeap`](super::ValHeap) does the counting, and the copying on
//! write.

use std::fmt;

use super::strings::{StrTable, long_key_hash};
use super::val::Val;
use crate::array::{hash_int_key, numeric_string_key};

/// With at most this many slots a key is found by scanning the hashes.
const SCAN_LIMIT: usize = 8;

/// A freed array's columns are kept for the next array in its slot when they
/// hold at most this many entries.
pub(super) const RETAIN: usize = 64;

const EMPTY: u32 = u32::MAX;
/// Set on an index entry whose array entry was removed.
const TOMBSTONE: u32 = 1 << 31;

/// A stored key: the word of a 48-bit integer or of a string. An integer
/// outside 48 bits is a marker, and the entry's hash is the integer itself,
/// so no integer key needs a box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct ArrayKey8(u64);

const _: () = assert!(size_of::<ArrayKey8>() == 8);

impl ArrayKey8 {
    const HOLE: Self = Self(Val::UNDEF.0);
    const WIDE_INT: Self = Self(Val::TAG_SPECIAL | 6);
    /// Only in a [`Probe`]: a string that is not a value yet.
    pub(super) const BYTES: Self = Self(Val::TAG_SPECIAL | 7);

    #[inline(always)]
    pub(super) const fn from_val(val: Val) -> Self {
        Self(val.0)
    }

    #[inline(always)]
    pub const fn int(index: i64) -> Self {
        match Val::int48(index) {
            Some(val) => Self(val.0),
            None => Self::WIDE_INT,
        }
    }

    /// The key as a string value, if it is one.
    #[inline(always)]
    pub const fn as_str(self) -> Option<Val> {
        let val = Val(self.0);
        if val.is_string() { Some(val) } else { None }
    }

    #[inline(always)]
    const fn is_hole(self) -> bool {
        self.0 == Self::HOLE.0
    }

    /// Whether the key owns a reference to a heap string.
    #[inline(always)]
    pub(super) const fn is_rc(self) -> bool {
        Val(self.0).is_rc()
    }

    #[inline(always)]
    pub(super) const fn with_hash(self, hash: u64) -> Key {
        match self.as_str() {
            Some(string) => Key::Str(string),
            None => Key::Int(hash as i64),
        }
    }
}

/// An array key after PHP's normalization.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Int(i64),
    /// A string that is not a decimal integer.
    Str(Val),
}

/// What a lookup compares with: the stored form of the key and its hash. The
/// bytes are only there for a string that is not a value; those of a string
/// value are looked up in the rare case that the words cannot tell.
#[derive(Clone, Copy)]
pub struct Probe<'a> {
    key: ArrayKey8,
    hash: u64,
    bytes: &'a [u8],
}

impl<'a> Probe<'a> {
    /// A key whose word and hash tell it from every other key.
    #[inline(always)]
    pub(super) const fn exact(key: ArrayKey8, hash: u64) -> Self {
        Self {
            key,
            hash,
            bytes: &[],
        }
    }

    /// An integer's hash is the integer: [`ValArray::bucket`] mixes it.
    #[inline(always)]
    pub const fn int(index: i64) -> Self {
        Self::exact(ArrayKey8::int(index), index as u64)
    }

    /// An inline string's hash is its word.
    #[inline(always)]
    pub(super) const fn small(string: Val) -> Self {
        Self::exact(ArrayKey8::from_val(string), string.0)
    }

    /// The key that a string of these bytes is, without making a value.
    #[inline]
    pub fn of_bytes(bytes: &'a [u8]) -> Self {
        if let Some(index) = numeric_string_key(bytes) {
            return Self::int(index);
        }
        match Val::small_str(bytes) {
            Some(string) => Self::small(string),
            None => Self {
                key: ArrayKey8::BYTES,
                hash: long_key_hash(bytes),
                bytes,
            },
        }
    }

    #[inline(always)]
    pub(super) const fn key(&self) -> ArrayKey8 {
        self.key
    }
    #[inline(always)]
    pub(super) const fn hash(&self) -> u64 {
        self.hash
    }

    #[inline(always)]
    fn is(&self, key: ArrayKey8, hash: u64, strs: &StrTable) -> bool {
        hash == self.hash && (key == self.key || self.is_same_text(key, strs))
    }

    /// For keys with the same hash and different words: the same text as two
    /// values, or a collision.
    #[cold]
    #[inline(never)]
    fn is_same_text(&self, key: ArrayKey8, strs: &StrTable) -> bool {
        let is_long = |string: &Val| !string.is_small_str();
        let Some(stored) = key.as_str().filter(is_long) else {
            return false;
        };
        match self.key.as_str().filter(is_long) {
            Some(string) => *strs.view(stored) == *strs.view(string),
            None => self.key == ArrayKey8::BYTES && *strs.view(stored) == *self.bytes,
        }
    }
}

/// Where a key is, or where the index would put it.
#[derive(Clone, Copy)]
pub(super) enum Place {
    At(usize),
    /// The bucket for the new entry; meaningless without an index.
    Vacant(usize),
}

const MIXED: u32 = 1;
const INDEXED: u32 = 1 << 1;
/// Some value stored here was counted. Never cleared while the array lives,
/// so an array without it can be copied and freed without reading `vals`.
const HAS_RC: u32 = 1 << 2;
/// As `HAS_RC`, for the keys.
const HAS_RC_KEYS: u32 = 1 << 3;

/// From this bit up: the binary logarithm of the size PHP's table would have
/// while it is packed, or [`HASHED`] once it is not. It is here because it
/// shows: `$a[$i] = $v` on a packed table sets the next key to `$i + 1` even
/// when that is lower than it was, and on a hash table never lowers it.
const TABLE_SHIFT: u32 = 8;
/// As a table size this is past every key but the negative ones.
const HASHED: u32 = 63 << TABLE_SHIFT;
/// PHP's smallest table, 8 slots, which an empty array starts with.
const FRESH: u32 = 3 << TABLE_SHIFT;

/// `next_int_key` of an array that never had an integer key: `$a[]` uses 0,
/// and any integer key is larger or equal. The same sentinel as PHP's.
const NO_NEXT: i64 = i64::MIN;

/// The bits for PHP's table with room for this many entries.
fn table_for(capacity: usize) -> u32 {
    capacity.max(8).next_power_of_two().trailing_zeros() << TABLE_SHIFT
}

/// The first cache line answers a packed access on its own; the second holds
/// the columns a keyed one needs.
#[repr(C, align(64))]
pub struct ValArray {
    /// One word per slot; [`Val::UNDEF`] is a hole.
    pub(super) vals: Vec<Val>,
    /// Packed: the key of slot 0.
    base: i64,
    next_int_key: i64,
    live_count: u32,
    /// The slot `current()` reads: the first entry at or after it.
    pointer: u32,
    flags: u32,
    /// How many empty index buckets may be used before the index is rebuilt.
    index_left: u32,
    /// Secret for [`ValArray::bucket`].
    seed: u64,

    hashes: Vec<u64>,
    keys: Vec<ArrayKey8>,
    /// Positions by hash, linear probing, at most half full.
    index: Box<[u32]>,
}

const _: () = assert!(size_of::<ValArray>() == 128);

impl Default for ValArray {
    fn default() -> Self {
        Self {
            vals: Vec::new(),
            base: 0,
            next_int_key: NO_NEXT,
            live_count: 0,
            pointer: 0,
            flags: FRESH,
            index_left: 0,
            seed: 0,
            hashes: Vec::new(),
            keys: Vec::new(),
            index: Box::default(),
        }
    }
}

impl ValArray {
    /// A list of these values, whose references it takes over.
    pub fn from_vals(vals: Vec<Val>) -> Self {
        debug_assert!(vals.iter().all(|val| !val.is_undef()));
        let mut array = Self {
            live_count: vals.len() as u32,
            flags: rc_flag(&vals) | table_for(vals.len()),
            ..Self::default()
        };
        if !vals.is_empty() {
            array.next_int_key = vals.len() as i64;
        }
        array.vals = vals;
        array
    }

    // ----- Asking ---------------------------------------------------------

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.live_count as usize
    }
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.live_count == 0
    }
    /// Whether the keys are consecutive integers that are not stored.
    #[inline(always)]
    pub fn is_packed(&self) -> bool {
        self.flags & MIXED == 0
    }
    /// Whether PHP would have this array as a packed table, which also allows
    /// gaps between ascending keys.
    pub fn is_packed_in_php(&self) -> bool {
        self.flags < HASHED
    }
    /// The key `$a[]` uses next, if an integer key was ever used.
    #[inline]
    pub fn next_int_key(&self) -> Option<i64> {
        (self.next_int_key != NO_NEXT).then_some(self.next_int_key)
    }
    pub(super) fn set_next_int_key(&mut self, next: i64) {
        self.next_int_key = next;
    }
    #[inline(always)]
    pub(super) fn has_rc(&self) -> bool {
        self.flags & HAS_RC != 0
    }

    /// `array_is_list`: keys 0, 1, 2, ... in order.
    pub fn is_list(&self) -> bool {
        if self.is_packed() && self.holes() == 0 {
            return self.base == 0 || self.vals.is_empty();
        }
        self.iter()
            .enumerate()
            .all(|(position, (key, _))| key == Key::Int(position as i64))
    }

    #[inline(always)]
    fn holes(&self) -> usize {
        self.vals.len() - self.live_count as usize
    }

    /// The slot of an integer key in a packed array, in range or not. For a
    /// key below `base` the subtraction wraps past every possible position.
    #[inline(always)]
    fn packed_slot(&self, index: i64) -> u64 {
        index.wrapping_sub(self.base) as u64
    }

    // ----- Looking up -----------------------------------------------------

    /// The element under an integer key, borrowed, or [`Val::UNDEF`].
    #[inline(always)]
    pub fn get_int(&self, index: i64) -> Val {
        if self.is_packed() {
            let slot = self.packed_slot(index) as usize;
            return self.vals.get(slot).copied().unwrap_or(Val::UNDEF);
        }
        match self.find_mixed_int(index) {
            Some(position) => self.vals[position],
            None => Val::UNDEF,
        }
    }

    /// The element under a key, borrowed, or [`Val::UNDEF`].
    #[inline]
    pub fn get(&self, probe: &Probe<'_>, strs: &StrTable) -> Val {
        match self.position(probe, strs) {
            Some(position) => self.vals[position],
            None => Val::UNDEF,
        }
    }

    /// Where the live entry with this key is.
    #[inline]
    pub(super) fn position(&self, probe: &Probe<'_>, strs: &StrTable) -> Option<usize> {
        if self.flags & (MIXED | INDEXED) == MIXED {
            // Small maps are what rows and options are: the first slot with
            // this hash is nearly always the entry.
            let found = self.hashes.iter().position(|&hash| hash == probe.hash)?;
            if self.keys.get(found) == Some(&probe.key) {
                return Some(found);
            }
        }
        self.position_by_place(probe, strs)
    }

    fn position_by_place(&self, probe: &Probe<'_>, strs: &StrTable) -> Option<usize> {
        match self.place(probe, strs) {
            Place::At(position) => Some(position),
            Place::Vacant(_) => None,
        }
    }

    #[inline]
    pub(super) fn position_int(&self, index: i64) -> Option<usize> {
        if self.is_packed() {
            let slot = self.packed_slot(index) as usize;
            return self
                .vals
                .get(slot)
                .is_some_and(|val| !val.is_undef())
                .then_some(slot);
        }
        self.find_mixed_int(index)
    }

    #[inline]
    pub(super) fn place_int(&self, index: i64) -> Place {
        if self.is_packed() {
            return match self.position_int(index) {
                Some(position) => Place::At(position),
                None => Place::Vacant(0),
            };
        }
        self.place_mixed_int(index)
    }

    fn find_mixed_int(&self, index: i64) -> Option<usize> {
        match self.place_mixed_int(index) {
            Place::At(position) => Some(position),
            Place::Vacant(_) => None,
        }
    }

    #[inline]
    fn place_mixed_int(&self, index: i64) -> Place {
        let key = ArrayKey8::int(index);
        self.place_mixed(index as u64, |stored, hash| {
            hash == index as u64 && stored == key
        })
    }

    #[inline]
    pub(super) fn place(&self, probe: &Probe<'_>, strs: &StrTable) -> Place {
        if self.is_packed() {
            if probe.key.as_str().is_none() && probe.key != ArrayKey8::BYTES {
                let slot = self.packed_slot(probe.hash as i64) as usize;
                if self.vals.get(slot).is_some_and(|val| !val.is_undef()) {
                    return Place::At(slot);
                }
            }
            return Place::Vacant(0);
        }
        self.place_mixed(probe.hash, |key, hash| probe.is(key, hash, strs))
    }

    #[inline(always)]
    fn place_mixed(&self, hash: u64, is: impl Fn(ArrayKey8, u64) -> bool) -> Place {
        if self.flags & INDEXED == 0 {
            let found = self
                .hashes
                .iter()
                .zip(&self.keys)
                .position(|(&stored, &key)| is(key, stored));
            return match found {
                Some(position) => Place::At(position),
                None => Place::Vacant(0),
            };
        }
        let index = &self.index[..];
        let mask = index.len() - 1;
        let mut bucket = self.bucket(hash) & mask;
        // The new entry goes into the first tombstone of its chain, if any.
        let mut vacant = usize::MAX;
        loop {
            let entry = index[bucket];
            if entry < TOMBSTONE {
                let position = entry as usize;
                if is(self.keys[position], self.hashes[position]) {
                    return Place::At(position);
                }
            } else if entry == EMPTY {
                return Place::Vacant(if vacant == usize::MAX { bucket } else { vacant });
            } else if vacant == usize::MAX {
                vacant = bucket;
            }
            bucket = (bucket + 1) & mask;
        }
    }

    /// A folded multiplication, keyed by a secret of the process: integer
    /// and inline keys hash to themselves, and a request chooses its keys.
    #[inline(always)]
    fn bucket(&self, hash: u64) -> usize {
        let wide = u128::from(hash ^ self.seed) * 0x9E37_79B9_7F4A_7C15;
        (wide as u64 ^ (wide >> 64) as u64) as usize
    }

    // ----- Writing --------------------------------------------------------

    /// Replaces the value in a live slot and gives back the old one.
    #[inline(always)]
    pub(super) fn replace_at(&mut self, position: usize, val: Val) -> Val {
        self.note_rc(val);
        std::mem::replace(&mut self.vals[position], val)
    }

    #[inline(always)]
    fn note_rc(&mut self, val: Val) {
        self.flags |= u32::from(val.is_rc()) * HAS_RC;
    }

    /// Accounts for a new integer key, as `_zend_hash_index_add_or_update_i`
    /// does. Comes before the entry is added.
    #[inline(always)]
    fn note_int_key(&mut self, index: i64) {
        if index as u64 >= 1 << (self.flags >> TABLE_SHIFT) {
            self.outgrow_table(index as u64);
        }
        if index >= self.next_int_key {
            self.next_int_key = index.saturating_add(1);
        } else if self.flags < HASHED {
            self.note_late_key(index);
        }
    }

    /// A key past the end of PHP's table: a packed table that is more than
    /// half full doubles if that is enough, any other becomes a hash table.
    #[cold]
    #[inline(never)]
    fn outgrow_table(&mut self, index: u64) {
        if self.flags >= HASHED {
            return;
        }
        let size = 1 << (self.flags >> TABLE_SHIFT);
        if index >> 1 < size && size >> 1 < u64::from(self.live_count) {
            self.flags += 1 << TABLE_SHIFT;
        } else {
            self.hash_table();
        }
    }

    /// A new key below the next one, in what PHP still has as a packed
    /// table. After its last entry the key lowers the next one; before it
    /// the table becomes a hash table.
    #[cold]
    #[inline(never)]
    fn note_late_key(&mut self, index: i64) {
        if index < self.table_used() {
            self.hash_table();
        } else {
            self.next_int_key = index + 1;
        }
    }

    /// `nNumUsed` of PHP's packed table: one past the last entry's key.
    fn table_used(&self) -> i64 {
        match self.last_position().map(|position| self.key_at(position)) {
            Some(Key::Int(last)) => last + 1,
            _ => 0,
        }
    }

    /// Whether there is no entry at or after the pointer. It is a number, in
    /// PHP too: the entry that gets that position later is the current one
    /// again. Right after the last entry is every hole there and
    /// `vals.len()`; past that the pointer is still that much further off.
    ///
    /// Two things differ from PHP, both in hash tables that lost entries,
    /// because PHP drops their holes when the table is full or copied and
    /// `ValArray` when they are half of it: which later entry a pointer past
    /// the end finds, and where the pointer of a copy is when it stood on an
    /// entry that was removed. PHP keeps the old slot's number there, which
    /// is some other entry by then; here it is the next entry.
    fn pointer_is_past(&self) -> bool {
        self.pointer != 0 && self.live_from(self.pointer as usize).is_none()
    }

    /// PHP's packed table becomes a hash table, which drops its holes. A
    /// pointer past the end keeps its number, and so is further from it.
    #[cold]
    #[inline(never)]
    fn hash_table(&mut self) {
        if !self.is_empty() && self.pointer_is_past() {
            let holes = self.table_used() - i64::from(self.live_count);
            self.pointer = self.pointer.max(self.vals.len() as u32) + holes as u32;
        }
        self.flags |= HASHED;
    }

    /// `index` skips some slots of PHP's packed table, so a pointer further
    /// than its end gets that much closer. Comes before the entry is added.
    #[cold]
    #[inline(never)]
    fn skip_to(&mut self, index: i64) {
        let end = self.vals.len() as u32;
        let added = index + 1 - self.table_used();
        let left = i64::from(self.pointer - end) - added;
        self.pointer = if left < 0 { end } else { end + 1 + left as u32 };
    }

    /// `$a[$index] = $val`. Gives back the old value, or [`Val::UNDEF`] for
    /// a new entry.
    #[inline]
    pub fn set_int(&mut self, index: i64, val: Val) -> Val {
        debug_assert!(!val.is_undef());
        if self.is_packed() {
            let slot = self.packed_slot(index) as usize;
            if let Some(held) = self.vals.get(slot).copied()
                && !held.is_undef()
            {
                return self.replace_at(slot, val);
            }
            self.add_int(index, val, Place::Vacant(0));
            return Val::UNDEF;
        }
        match self.place_mixed_int(index) {
            Place::At(position) => self.replace_at(position, val),
            vacant => {
                self.add_int(index, val, vacant);
                Val::UNDEF
            }
        }
    }

    /// Appends an entry for an integer key that is not in the array.
    #[inline]
    pub(super) fn add_int(&mut self, index: i64, val: Val, place: Place) {
        self.note_int_key(index);
        if self.is_packed() {
            if self.vals.is_empty() {
                self.base = index;
                return self.push_packed(val);
            }
            if self.packed_slot(index) == self.vals.len() as u64 {
                return self.push_packed(val);
            }
            if self.pointer as usize > self.vals.len() && self.flags < HASHED {
                self.skip_to(index);
            }
            self.make_mixed(0);
            let place = self.place_mixed_int(index);
            return self.push_mixed(ArrayKey8::int(index), index as u64, val, place);
        }
        if self.pointer as usize > self.vals.len() && self.flags < HASHED {
            self.skip_to(index);
        }
        self.push_mixed(ArrayKey8::int(index), index as u64, val, place);
    }

    /// Appends an entry for a string key that is not in the array. `key` is
    /// its stored form.
    pub(super) fn add_str(&mut self, key: ArrayKey8, hash: u64, val: Val, place: Place) {
        debug_assert!(key.as_str().is_some());
        if self.flags < HASHED {
            self.hash_table();
        }
        let mut place = place;
        if self.is_packed() {
            self.make_mixed(0);
            if self.flags & INDEXED != 0 {
                // No string key can be in it: this only finds the bucket.
                place = self.place_mixed(hash, |_, _| false);
            }
        }
        self.flags |= u32::from(key.is_rc()) * HAS_RC_KEYS;
        self.push_mixed(key, hash, val, place);
    }

    /// `$a[] = $val`. `None`, with nothing stored, when the key
    /// `PHP_INT_MAX` is taken.
    #[inline]
    pub fn push(&mut self, val: Val) -> Option<i64> {
        debug_assert!(!val.is_undef());
        let index = match self.next_int_key {
            NO_NEXT => 0,
            next => next,
        };
        let mut place = Place::Vacant(0);
        if !self.is_packed() {
            place = self.place_mixed_int(index);
        }
        if index == i64::MAX && self.position_int(index).is_some() {
            return None;
        }
        self.add_int(index, val, place);
        Some(index)
    }

    #[inline(always)]
    fn push_packed(&mut self, val: Val) {
        self.note_rc(val);
        self.vals.push(val);
        self.live_count += 1;
        self.drop_holes_if_mostly();
    }

    fn push_mixed(&mut self, key: ArrayKey8, hash: u64, val: Val, place: Place) {
        let position = self.vals.len();
        self.note_rc(val);
        self.vals.push(val);
        self.keys.push(key);
        self.hashes.push(hash);
        self.live_count += 1;
        if self.flags & INDEXED != 0 {
            let Place::Vacant(bucket) = place else {
                unreachable!("the key is new")
            };
            let fresh = self.index[bucket] == EMPTY;
            if fresh && self.index_left == 0 {
                self.build_index();
            } else {
                self.index_left -= u32::from(fresh);
                self.index[bucket] = position as u32;
            }
        } else if position >= SCAN_LIMIT {
            self.build_index();
        }
        self.drop_holes_if_mostly();
    }

    /// Removes the entry at a live position, leaving a hole, and gives back
    /// the stored key (a packed array has none) and the value.
    pub(super) fn remove_at(&mut self, position: usize) -> (Option<ArrayKey8>, Val) {
        let val = std::mem::replace(&mut self.vals[position], Val::UNDEF);
        debug_assert!(!val.is_undef());
        self.live_count -= 1;
        if self.pointer as usize > self.vals.len() && self.live_from(position).is_none() {
            // PHP pulls the pointer back to the end with the last entry.
            self.pointer = self.vals.len() as u32;
        }
        if self.is_packed() {
            return (None, val);
        }
        if self.flags & INDEXED != 0 {
            self.unindex(position);
        }
        self.hashes[position] = 0;
        let key = std::mem::replace(&mut self.keys[position], ArrayKey8::HOLE);
        (Some(key), val)
    }

    /// `array_pop`: the last entry's stored key and value. The next integer
    /// key goes back by one when the popped key was the last one given out.
    pub(super) fn pop(&mut self) -> Option<(Option<ArrayKey8>, Val)> {
        let position = self.last_position()?;
        let index = match self.key_at(position) {
            Key::Int(index) => Some(index),
            Key::Str(_) => None,
        };
        let (key, val) = self.remove_at(position);
        // The slot goes, so that a list stays a list. Not for a reference:
        // a `foreach` by reference may stand on it (see `PhpArray::pop`).
        if !val.is_ref() {
            self.truncate(position);
        }
        if let Some(index) = index
            && self.next_int_key == index.saturating_add(1)
        {
            self.next_int_key = index;
        }
        self.drop_holes_if_mostly();
        Some((key, val))
    }

    /// `array_shift`: the first entry's stored key and value. The holes go,
    /// and the integer keys are numbered again from 0.
    pub(super) fn shift(&mut self) -> Option<(Option<ArrayKey8>, Val)> {
        let removed = self.remove_at(self.first_position()?);
        let mut next = 0;
        if self.is_packed() {
            self.vals.retain(|val| !val.is_undef());
            self.base = 0;
            next = self.vals.len() as i64;
        } else {
            self.squeeze();
            for (key, hash) in self.keys.iter_mut().zip(&mut self.hashes) {
                if key.as_str().is_none() {
                    *key = ArrayKey8::int(next);
                    *hash = next as u64;
                    next += 1;
                }
            }
            self.settle();
        }
        self.next_int_key = next;
        self.pointer = 0;
        Some(removed)
    }

    /// Drops the slots from `position` on, which are all holes.
    fn truncate(&mut self, position: usize) {
        self.pointer = self.pointer.min(position as u32);
        self.vals.truncate(position);
        self.keys.truncate(position);
        self.hashes.truncate(position);
        if position == 0 {
            self.flags &= !(MIXED | INDEXED);
            self.base = 0;
        }
    }

    // ----- Changing shape -------------------------------------------------

    /// Stores the keys of a packed array. Every position stays what it was.
    fn make_mixed(&mut self, more: usize) {
        let len = self.vals.len();
        // Most maps are small: one allocation per column is enough for them.
        let room = (len + more).max(SCAN_LIMIT);
        self.vals.reserve(room - len);
        self.keys.clear();
        self.hashes.clear();
        self.keys.reserve(room);
        self.hashes.reserve(room);
        for (position, val) in self.vals.iter().enumerate() {
            let (key, hash) = if val.is_undef() {
                (ArrayKey8::HOLE, 0)
            } else {
                let index = self.base.wrapping_add(position as i64);
                (ArrayKey8::int(index), index as u64)
            };
            self.keys.push(key);
            self.hashes.push(hash);
        }
        self.base = 0;
        self.flags |= MIXED;
        if len > SCAN_LIMIT {
            self.build_index();
        }
    }

    /// Room for `capacity` entries, with keys when `mixed`.
    pub(super) fn reserve(&mut self, capacity: usize, mixed: bool) {
        let more = capacity.saturating_sub(self.vals.len());
        if mixed {
            self.flags |= HASHED;
        } else if self.flags < table_for(capacity) {
            self.flags = self.flags & ((1 << TABLE_SHIFT) - 1) | table_for(capacity);
        }
        if mixed && self.is_packed() {
            self.make_mixed(more);
        }
        self.vals.reserve(more);
        if !self.is_packed() {
            self.keys.reserve(more);
            self.hashes.reserve(more);
        }
    }

    /// Indexes every live entry, with room for as many as `vals` can take.
    #[inline(never)]
    fn build_index(&mut self) {
        let room = self.vals.capacity().max(self.vals.len() + 1);
        let buckets = (room * 2).next_power_of_two();
        // A position must leave bit 31 free.
        assert!(buckets <= 1 << 32, "array of more than 2^31 entries");
        if self.index.len() == buckets {
            self.index.fill(EMPTY);
        } else {
            self.index = vec![EMPTY; buckets].into_boxed_slice();
        }
        self.seed = hash_int_key(0);
        self.flags |= INDEXED;
        let mask = buckets - 1;
        for position in 0..self.keys.len() {
            if self.keys[position].is_hole() {
                continue;
            }
            let mut bucket = self.bucket(self.hashes[position]) & mask;
            while self.index[bucket] != EMPTY {
                bucket = (bucket + 1) & mask;
            }
            self.index[bucket] = position as u32;
        }
        self.index_left = (buckets / 2 - self.live_count as usize) as u32;
    }

    /// Takes a live position out of the index.
    fn unindex(&mut self, position: usize) {
        let mask = self.index.len() - 1;
        let mut bucket = self.bucket(self.hashes[position]) & mask;
        while self.index[bucket] != position as u32 {
            bucket = (bucket + 1) & mask;
        }
        // At the end of its chain the bucket is simply empty again, so that
        // a stack of pushes and pops leaves no tombstones behind.
        if self.index[(bucket + 1) & mask] == EMPTY {
            self.index[bucket] = EMPTY;
            self.index_left += 1;
        } else {
            self.index[bucket] = TOMBSTONE;
        }
    }

    #[inline(always)]
    fn drop_holes_if_mostly(&mut self) {
        if self.holes() > self.live_count as usize {
            self.drop_holes();
        }
    }

    #[cold]
    #[inline(never)]
    fn drop_holes(&mut self) {
        // The pointer stays on its entry, or as far past the last one.
        let (slots, pointer) = (self.vals.len(), self.pointer as usize);
        let before = &self.vals[..pointer.min(slots)];
        let kept = before.iter().filter(|val| !val.is_undef()).count();
        self.set_pointer(kept + pointer.saturating_sub(slots));
        if self.is_packed() {
            self.make_mixed(0);
        }
        self.squeeze();
        self.settle();
    }

    /// Moves the entries of a mixed array over the holes.
    fn squeeze(&mut self) {
        let mut kept = 0;
        for position in 0..self.vals.len() {
            if !self.vals[position].is_undef() {
                self.vals[kept] = self.vals[position];
                self.keys[kept] = self.keys[position];
                self.hashes[kept] = self.hashes[position];
                kept += 1;
            }
        }
        self.vals.truncate(kept);
        self.keys.truncate(kept);
        self.hashes.truncate(kept);
    }

    /// Gives a mixed array without holes its shape: packed when its keys are
    /// consecutive integers, else with a fresh index if it needs one.
    fn settle(&mut self) {
        self.flags &= !INDEXED;
        let base = self.hashes.first().map_or(0, |&hash| hash as i64);
        let consecutive =
            self.keys
                .iter()
                .zip(&self.hashes)
                .enumerate()
                .all(|(position, (key, &hash))| {
                    key.as_str().is_none() && Some(hash as i64) == base.checked_add(position as i64)
                });
        if consecutive {
            self.keys.clear();
            self.hashes.clear();
            self.base = base;
            self.flags &= !MIXED;
        } else if self.vals.len() > SCAN_LIMIT {
            self.build_index();
        }
    }

    // ----- Copying and freeing --------------------------------------------

    /// Makes this empty array a word-for-word copy of `source`. The caller
    /// counts the references it now holds.
    pub(super) fn copy_from(&mut self, source: &Self) {
        debug_assert!(self.vals.is_empty() && self.keys.is_empty());
        self.vals.extend_from_slice(&source.vals);
        self.base = source.base;
        self.next_int_key = source.next_int_key;
        self.live_count = source.live_count;
        // As in `zend_array_dup`, a pointer past the end starts over.
        self.pointer = if source.pointer_is_past() {
            0
        } else {
            source.pointer
        };
        self.flags = if source.is_empty() {
            FRESH
        } else {
            source.flags
        };
        if source.is_packed() {
            return;
        }
        self.keys.extend_from_slice(&source.keys);
        self.hashes.extend_from_slice(&source.hashes);
        if source.flags & INDEXED != 0 {
            if self.index.len() == source.index.len() {
                self.index.copy_from_slice(&source.index);
            } else {
                self.index = source.index.clone();
            }
            self.index_left = source.index_left;
            self.seed = source.seed;
        }
    }

    /// The stored keys that own a heap string.
    pub(super) fn rc_keys(&self) -> impl Iterator<Item = Val> {
        let keys = if self.flags & HAS_RC_KEYS != 0 {
            &self.keys[..]
        } else {
            &[]
        };
        keys.iter().filter(|key| key.is_rc()).map(|key| Val(key.0))
    }

    /// An empty array again. The caller has released what it held. Keeps
    /// small columns for the next array.
    pub(super) fn recycle(&mut self) {
        recycle(&mut self.vals);
        recycle(&mut self.keys);
        recycle(&mut self.hashes);
        if self.index.len() > 4 * RETAIN {
            self.index = Box::default();
        }
        self.base = 0;
        self.next_int_key = NO_NEXT;
        self.live_count = 0;
        self.pointer = 0;
        self.flags = FRESH;
    }

    /// The bytes on the heap, by capacity.
    pub fn heap_bytes(&self) -> usize {
        8 * (self.vals.capacity() + self.keys.capacity() + self.hashes.capacity())
            + 4 * self.index.len()
    }

    // ----- Walking --------------------------------------------------------

    /// The entries in insertion order, borrowed.
    pub fn iter(&self) -> impl Iterator<Item = (Key, Val)> {
        self.vals
            .iter()
            .enumerate()
            .filter(|(_, val)| !val.is_undef())
            .map(|(position, &val)| (self.key_at(position), val))
    }

    /// The key of a live slot.
    #[inline]
    pub fn key_at(&self, position: usize) -> Key {
        if self.is_packed() {
            Key::Int(self.base.wrapping_add(position as i64))
        } else {
            self.keys[position].with_hash(self.hashes[position])
        }
    }

    /// The value in a slot, borrowed: [`Val::UNDEF`] for a hole and past
    /// the end.
    #[inline(always)]
    pub fn value_at(&self, position: usize) -> Val {
        self.vals.get(position).copied().unwrap_or(Val::UNDEF)
    }

    /// The first live slot at or after `position`, which may be stale.
    #[inline]
    pub fn live_from(&self, position: usize) -> Option<usize> {
        if self.holes() == 0 {
            return (position < self.vals.len()).then_some(position);
        }
        let rest = self.vals.get(position..)?;
        Some(position + rest.iter().position(|val| !val.is_undef())?)
    }

    #[inline]
    pub fn first_position(&self) -> Option<usize> {
        self.live_from(0)
    }
    #[inline]
    pub fn last_position(&self) -> Option<usize> {
        self.vals.iter().rposition(|val| !val.is_undef())
    }
    /// One past the last slot, holes included.
    #[inline]
    pub fn end_position(&self) -> usize {
        self.vals.len()
    }

    // ----- The internal pointer -------------------------------------------

    /// The slot `current()` and `key()` read.
    pub fn current_position(&self) -> Option<usize> {
        self.live_from(self.pointer as usize)
    }

    /// Whether a copy differs from this array in more than its identity, so
    /// that an operation which finds nothing to do must copy all the same.
    /// A reference counts: whether the copy shares it or takes its value
    /// depends on who else holds it now.
    pub(super) fn copy_differs(&self) -> bool {
        self.pointer_is_past()
            || self.has_rc() && self.vals.iter().any(|val| val.is_ref())
            || self.is_empty() && self.flags >> TABLE_SHIFT != 3
    }

    /// Any position: past the last entry it means "past the end".
    pub(super) fn set_pointer(&mut self, position: usize) {
        self.pointer = u32::try_from(position).expect("array position fits u32");
    }

    /// `next()`. Past the end it stays there.
    pub fn advance(&mut self) {
        if let Some(position) = self.current_position() {
            let next = self.live_from(position + 1);
            self.set_pointer(next.unwrap_or(self.vals.len()));
        }
    }

    /// `prev()`. Before the first entry it goes past the end.
    pub fn step_back(&mut self) {
        if self.current_position().is_some() {
            let before = &self.vals[..self.pointer as usize];
            let previous = before.iter().rposition(|val| !val.is_undef());
            self.set_pointer(previous.unwrap_or(self.vals.len()));
        }
    }

    pub fn reset_pointer(&mut self) {
        self.set_pointer(self.first_position().unwrap_or(self.vals.len()));
    }

    pub fn end_pointer(&mut self) {
        self.set_pointer(self.last_position().unwrap_or(self.vals.len()));
    }
}

#[inline]
fn rc_flag(vals: &[Val]) -> u32 {
    u32::from(vals.iter().any(|val| val.is_rc())) * HAS_RC
}

/// Empties a column, keeping its allocation when it is small.
#[inline(always)]
pub(super) fn recycle<T: Copy>(column: &mut Vec<T>) {
    if column.capacity() <= RETAIN {
        column.clear();
    } else {
        *column = Vec::new();
    }
}

impl fmt::Debug for ValArray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}
