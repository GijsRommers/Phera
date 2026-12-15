//! PHP arrays over [`WordVal`]: an insertion-ordered map whose values, keys
//! and key hashes are three flat columns.
//!
//! A list (`[1, 2, 3]`) has no key column at all: element `i` has key `i`.
//! A map of at most [`SCAN_LIMIT`] entries has no index either, because
//! comparing that many 32-bit hashes in one cache line is faster than
//! probing. Deleting leaves an [`WordVal::UNDEF`] hole, as in PHP, so
//! positions stay stable while something iterates.
//!
//! An array does not know the heap: whoever puts a counted value or key in
//! owns one reference less afterwards (see `heap`).

use super::heap::StringStore;
use super::val::WordVal;

/// Up to this many entries a map is searched by scanning its hashes.
const SCAN_LIMIT: usize = 8;

/// Set in the hash of every string key, clear in that of every integer key,
/// so equal hashes mean equal kinds.
const STRING_KEY: u32 = 1 << 31;

/// The hash of a deleted entry. No key has it.
const DELETED: u32 = STRING_KEY - 1;

/// An array key with its hash: an integer, or the word of a string.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WordKey {
    /// The integer's bits, or the string's [`WordVal`].
    raw: u64,
    hash: u32,
}

#[inline(always)]
fn mix(value: u64) -> u32 {
    // The golden-ratio multiplier; the high half is the well mixed one.
    (value.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 34) as u32
}

impl WordKey {
    #[inline(always)]
    pub fn int(value: i64) -> Self {
        Self {
            raw: value as u64,
            hash: mix(value as u64),
        }
    }

    /// A string key that is known not to spell an integer. `hash` is
    /// [`Self::hash_bytes`] of its bytes.
    #[inline(always)]
    pub(super) fn string(word: WordVal, hash: u32) -> Self {
        Self { raw: word.0, hash }
    }

    pub(super) fn hash_bytes(bytes: &[u8]) -> u32 {
        // FNV-like over words: keys are short, and only this VM sees them.
        let mut state = 0xCBF2_9CE4_8422_2325u64 ^ bytes.len() as u64;
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            state = (state ^ u64::from_le_bytes(*word)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            state ^= state >> 29;
        }
        let mut last = [0; 8];
        last[..rest.len()].copy_from_slice(rest);
        state = (state ^ u64::from_le_bytes(last)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (state >> 33) as u32 | STRING_KEY
    }

    #[inline(always)]
    pub fn is_string(self) -> bool {
        self.hash & STRING_KEY != 0
    }

    #[inline(always)]
    pub fn as_int(self) -> Option<i64> {
        (!self.is_string()).then_some(self.raw as i64)
    }

    #[inline(always)]
    pub fn as_string(self) -> Option<WordVal> {
        self.is_string().then_some(WordVal(self.raw))
    }

    /// The counted string this key owns, if any.
    #[inline(always)]
    pub(super) fn owned(self) -> Option<WordVal> {
        self.as_string().filter(|word| word.is_rc())
    }
}

/// The key columns of a map.
#[derive(Clone, Debug, Default)]
struct Keys {
    raw: Vec<u64>,
    hashes: Vec<u32>,
    /// Open addressing over entry numbers plus one, a power of two long and
    /// at most half full; empty while the map is scanned.
    index: Vec<u32>,
    /// Some key is a heap string, which equal bytes elsewhere can match.
    has_heap_strings: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WordArray {
    values: Vec<WordVal>,
    keys: Option<Box<Keys>>,
    /// The empty columns of the map that had this slot before, for the next.
    spare_keys: Option<Box<Keys>>,
    /// The key `$array[] =` uses next.
    next_free: i64,
    live: u32,
    /// The position of `current()` and `next()`.
    pub(super) cursor: u32,
    /// The `foreach` loops by reference that go over this array, one bit
    /// each. A copy keeps them, so a loop recognizes the array after
    /// `$array` was separated.
    pub(super) walks: u64,
    /// The lowest end the array had since such a loop took an element.
    pub(super) lowest_end: u32,
    /// An element was bound to a reference at some time, so a copy has to
    /// look at each element.
    pub(super) has_refs: bool,
}

impl WordArray {
    pub fn list(values: Vec<WordVal>) -> Self {
        Self {
            live: values.len() as u32,
            next_free: values.len() as i64,
            has_refs: values.iter().any(|value| value.is_ref()),
            values,
            ..Self::default()
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            values: Vec::with_capacity(capacity),
            ..Self::default()
        }
    }

    #[inline(always)]
    pub(super) fn reserve(&mut self, more: usize) {
        self.values.reserve(more);
    }

    pub fn len(&self) -> usize {
        self.live as usize
    }

    /// Whether nothing distinguishes this from a new `[]`: no next key to
    /// remember either.
    pub(super) fn is_pristine(&self) -> bool {
        self.live == 0 && self.next_free == 0
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.live == 0
    }

    /// One past the last position, holes included.
    #[inline(always)]
    pub fn end(&self) -> usize {
        self.values.len()
    }

    /// Whether the keys are 0, 1, 2, ... in order.
    pub fn is_list(&self) -> bool {
        match &self.keys {
            None => self.values.len() == self.len(),
            Some(_) => self
                .iter()
                .zip(0i64..)
                .all(|((key, _), at)| key.as_int() == Some(at)),
        }
    }

    /// The elements of a list without holes, to read by position.
    #[inline(always)]
    pub fn as_list(&self) -> Option<&[WordVal]> {
        (self.keys.is_none() && self.values.len() == self.live as usize).then_some(&self.values)
    }

    /// The value at a position, or `UNDEF` for a hole and past the end.
    #[inline(always)]
    pub fn at(&self, position: usize) -> WordVal {
        self.values.get(position).copied().unwrap_or(WordVal::UNDEF)
    }

    #[inline(always)]
    pub fn at_mut(&mut self, position: usize) -> &mut WordVal {
        &mut self.values[position]
    }

    #[inline(always)]
    pub fn key_at(&self, position: usize) -> WordKey {
        match &self.keys {
            None => WordKey::int(position as i64),
            Some(keys) => WordKey {
                raw: keys.raw[position],
                hash: keys.hashes[position],
            },
        }
    }

    /// Every element in order, holes left out.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (WordKey, WordVal)> {
        (0..self.values.len())
            .filter(|&at| !self.values[at].is_undef())
            .map(|at| (self.key_at(at), self.values[at]))
    }

    /// The value of an integer key in a list: the case worth inlining.
    #[inline(always)]
    pub fn list_get(&self, key: i64) -> Option<WordVal> {
        if self.keys.is_some() {
            return None;
        }
        self.values
            .get(usize::try_from(key).ok()?)
            .copied()
            .filter(|value| !value.is_undef())
    }

    /// The position of a key.
    #[inline]
    pub fn find(&self, key: WordKey, strings: &StringStore) -> Option<usize> {
        let Some(keys) = &self.keys else {
            let at = usize::try_from(key.as_int()?).ok()?;
            return (!self.at(at).is_undef()).then_some(at);
        };
        if keys.index.is_empty() {
            return (0..keys.hashes.len())
                .find(|&at| keys.hashes[at] == key.hash && keys.same(at, key, strings));
        }
        keys.probe(key, strings)
    }

    #[inline]
    pub fn get(&self, key: WordKey, strings: &StringStore) -> Option<WordVal> {
        self.find(key, strings).map(|at| self.values[at])
    }

    /// Adds `value` under a key that is not present and answers its position.
    /// A counted key becomes this array's.
    pub fn insert_new(&mut self, key: WordKey, value: WordVal) -> usize {
        let at = self.values.len();
        if self.keys.is_none() {
            if key.as_int() != Some(at as i64) {
                self.build_keys();
            }
        } else if at > 64 && self.len() < at / 2 && !self.has_refs {
            self.compact();
            return self.insert_new(key, value);
        }
        if let Some(number) = key.as_int()
            && (number >= self.next_free
                || self.next_free == 0 && self.iter().all(|(key, _)| key.is_string()))
        {
            self.next_free = number.saturating_add(1);
            if number == i64::MAX {
                // No key is left for `$array[]`, which `append` reports.
                self.next_free = i64::MIN;
            }
        }
        if let Some(keys) = &mut self.keys {
            keys.push(key);
        }
        self.values.push(value);
        self.live += 1;
        at
    }

    /// `$array[] = $value`. `None` when the next key would overflow.
    #[inline(always)]
    pub fn append(&mut self, value: WordVal) -> Option<usize> {
        if self.keys.is_none() && self.next_free == self.values.len() as i64 {
            self.values.push(value);
            self.next_free += 1;
            self.live += 1;
            return Some(self.values.len() - 1);
        }
        self.append_general(value)
    }

    #[cold]
    #[inline(never)]
    fn append_general(&mut self, value: WordVal) -> Option<usize> {
        if self.next_free == i64::MIN && !self.values.is_empty() {
            return None;
        }
        Some(self.insert_new(WordKey::int(self.next_free), value))
    }

    /// Whether `$array[] =` can be done `more` times before the integer keys
    /// run out.
    pub fn has_room_for(&self, more: u32) -> bool {
        (0..i64::MAX - i64::from(more)).contains(&self.next_free)
    }

    /// Takes out the element at a position: its key and value, now the
    /// caller's.
    pub fn remove_at(&mut self, at: usize) -> (WordKey, WordVal) {
        let key = self.key_at(at);
        let value = std::mem::replace(&mut self.values[at], WordVal::UNDEF);
        self.live -= 1;
        if at + 1 == self.values.len() {
            self.drop_trailing_holes();
            let end = self.values.len() as u32;
            self.cursor = self.cursor.min(end);
            self.lowest_end = self.lowest_end.min(end);
        } else if let Some(keys) = &mut self.keys {
            keys.hashes[at] = DELETED;
        }
        (key, value)
    }

    fn drop_trailing_holes(&mut self) {
        let end = self
            .values
            .iter()
            .rposition(|value| !value.is_undef())
            .map_or(0, |last| last + 1);
        if let Some(keys) = &mut self.keys {
            if !keys.index.is_empty() {
                for at in end..self.values.len() {
                    keys.hashes[at] = DELETED;
                }
                // The index still names these entries; keep them as holes.
                return;
            }
            keys.raw.truncate(end);
            keys.hashes.truncate(end);
        }
        self.values.truncate(end);
    }

    /// The key `$array[] =` uses next, unless there is none after the
    /// largest.
    pub(super) fn next_key(&self) -> Option<i64> {
        (self.next_free != i64::MIN).then_some(self.next_free)
    }

    /// Sets the key `$array[] =` uses next; there is none after the largest.
    pub(super) fn remember_next_key(&mut self, next: Option<i64>) {
        let is_used_up = self.next_free == i64::MIN && self.live != 0;
        if let Some(next) = next.filter(|_| !is_used_up) {
            self.next_free = next;
        }
    }

    /// `array_pop`: takes out the last element. The key it had is the next
    /// one `$array[]` uses, if it was the last of those.
    pub fn pop(&mut self) -> Option<(WordKey, WordVal)> {
        let last = self.values.iter().rposition(|value| !value.is_undef())?;
        let (key, value) = self.remove_at(last);
        if key
            .as_int()
            .is_some_and(|key| key.checked_add(1) == Some(self.next_free))
        {
            self.next_free -= 1;
        }
        self.cursor = 0;
        Some((key, value))
    }

    /// `array_shift`: takes out the first element and numbers the integer
    /// keys again from zero.
    pub fn shift(&mut self) -> Option<(WordKey, WordVal)> {
        self.cursor = 0;
        if self.keys.is_none() && self.values.len() == self.len() && !self.is_empty() {
            let value = self.values.remove(0);
            self.live -= 1;
            self.next_free = i64::from(self.live);
            return Some((WordKey::int(0), value));
        }
        let mut entries = std::mem::take(self).into_entries().into_iter();
        let first = entries.next()?;
        let mut next = 0;
        for (key, value) in entries {
            let key = if key.is_string() {
                key
            } else {
                next += 1;
                WordKey::int(next - 1)
            };
            self.insert_new(key, value);
        }
        self.next_free = next;
        Some(first)
    }

    fn into_entries(self) -> Vec<(WordKey, WordVal)> {
        self.iter().collect()
    }

    /// Whether an element may be a PHP reference, which a copy has to treat
    /// with care.
    pub fn has_references(&self) -> bool {
        self.has_refs
    }

    #[cold]
    #[inline(never)]
    fn build_keys(&mut self) {
        let mut keys = self.spare_keys.take().unwrap_or_default();
        let room = self.values.capacity().max(self.values.len() + 1);
        keys.raw.reserve(room);
        keys.hashes.reserve(room);
        for at in 0..self.values.len() {
            keys.push(WordKey::int(at as i64));
            if self.values[at].is_undef() {
                keys.hashes[at] = DELETED;
            }
        }
        self.keys = Some(keys);
    }

    /// Closes the holes. A loop by reference keeps a position, and makes
    /// every element it visits a reference, so such arrays stay as they are.
    fn compact(&mut self) {
        let entries: Vec<(WordKey, WordVal)> = self.iter().collect();
        self.values.clear();
        let mut keys = Keys::default();
        for (key, value) in entries {
            keys.push(key);
            self.values.push(value);
        }
        self.keys = Some(Box::new(keys));
        self.cursor = 0;
    }

    /// Makes this empty array equal to another one, in the buffers it has.
    /// The elements get no other owner by it.
    pub(super) fn copy_from(&mut self, source: &Self) {
        self.values.clone_from(&source.values);
        if let Some(from) = &source.keys {
            let mut keys = self.spare_keys.take().unwrap_or_default();
            keys.raw.clone_from(&from.raw);
            keys.hashes.clone_from(&from.hashes);
            keys.index.clone_from(&from.index);
            keys.has_heap_strings = from.has_heap_strings;
            self.keys = Some(keys);
        }
        self.next_free = source.next_free;
        self.live = source.live;
        self.cursor = source.cursor;
        self.walks = source.walks;
        self.lowest_end = source.lowest_end;
        self.has_refs = source.has_refs;
    }

    /// Empties the array, keeping small buffers for the next one.
    pub(super) fn recycle(&mut self) {
        if self.values.capacity() > 32 {
            self.values = Vec::new();
        } else {
            self.values.clear();
        }
        if let Some(mut keys) = self.keys.take()
            && keys.raw.capacity() <= 32
        {
            keys.raw.clear();
            keys.hashes.clear();
            keys.index.clear();
            keys.has_heap_strings = false;
            self.spare_keys = Some(keys);
        }
        self.next_free = 0;
        self.live = 0;
        self.cursor = 0;
        self.walks = 0;
        self.has_refs = false;
    }

    /// Every counted value and key, in order, last one first.
    pub(super) fn owned_reversed(&self, out: &mut Vec<WordVal>) {
        match &self.keys {
            None => out.extend(self.values.iter().rev().filter(|value| value.is_rc())),
            Some(keys) => {
                for at in (0..self.values.len()).rev() {
                    let value = self.values[at];
                    if value.is_undef() {
                        continue;
                    }
                    if value.is_rc() {
                        out.push(value);
                    }
                    if keys.has_heap_strings {
                        out.extend(self.key_at(at).owned());
                    }
                }
            }
        }
    }

    pub(super) fn values_mut(&mut self) -> &mut [WordVal] {
        &mut self.values
    }

    pub(super) fn values(&self) -> &[WordVal] {
        &self.values
    }

    pub(super) fn has_heap_keys(&self) -> bool {
        self.keys.as_ref().is_some_and(|keys| keys.has_heap_strings)
    }
}

impl Keys {
    fn push(&mut self, key: WordKey) {
        let entry = self.raw.len();
        self.raw.push(key.raw);
        self.hashes.push(key.hash);
        self.has_heap_strings |= key.owned().is_some();
        if entry >= SCAN_LIMIT {
            if (entry + 1) * 2 > self.index.len() {
                self.rebuild_index();
            } else {
                self.link(entry);
            }
        }
    }

    #[inline]
    fn link(&mut self, entry: usize) {
        let mask = self.index.len() - 1;
        let mut at = self.hashes[entry] as usize & mask;
        while self.index[at] != 0 {
            at = (at + 1) & mask;
        }
        self.index[at] = entry as u32 + 1;
    }

    #[cold]
    #[inline(never)]
    fn rebuild_index(&mut self) {
        let size = (self.raw.len() * 4).next_power_of_two();
        self.index.clear();
        self.index.resize(size, 0);
        for entry in 0..self.raw.len() {
            if self.hashes[entry] != DELETED {
                self.link(entry);
            }
        }
    }

    #[inline(always)]
    fn same(&self, entry: usize, key: WordKey, strings: &StringStore) -> bool {
        self.raw[entry] == key.raw
            || key.is_string() && strings.equal(WordVal(self.raw[entry]), WordVal(key.raw))
    }

    #[inline]
    fn probe(&self, key: WordKey, strings: &StringStore) -> Option<usize> {
        let mask = self.index.len() - 1;
        let mut at = key.hash as usize & mask;
        loop {
            let entry = (self.index[at] as usize).checked_sub(1)?;
            if self.hashes[entry] == key.hash && self.same(entry, key, strings) {
                return Some(entry);
            }
            at = (at + 1) & mask;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(array: &WordArray) -> Vec<(i64, i64)> {
        array
            .iter()
            .map(|(key, value)| (key.as_int().expect("an int key"), value.small_int()))
            .collect()
    }

    #[test]
    fn a_list_turns_into_a_map_and_keeps_its_order() {
        let strings = StringStore::default();
        let mut array = WordArray::default();
        for value in 0..3 {
            array.append(WordVal::small(value));
        }
        assert!(array.is_list());
        array.insert_new(WordKey::int(10), WordVal::small(10));
        array.insert_new(WordKey::int(-5), WordVal::small(-5));
        array.append(WordVal::small(11));
        assert_eq!(
            numbers(&array),
            [(0, 0), (1, 1), (2, 2), (10, 10), (-5, -5), (11, 11)]
        );
        assert_eq!(array.find(WordKey::int(-5), &strings), Some(4));
        assert!(!array.is_list());
    }

    #[test]
    fn deleted_entries_are_not_found_and_not_reused() {
        let strings = StringStore::default();
        let mut array = WordArray::default();
        for value in 0..1000i32 {
            array.insert_new(WordKey::int(i64::from(value) * 7), WordVal::small(value));
        }
        for value in (0..1000i64).filter(|value| value % 3 != 0) {
            let at = array
                .find(WordKey::int(value * 7), &strings)
                .expect("present");
            array.remove_at(at);
        }
        assert_eq!(array.len(), 334);
        for value in 0..1000i64 {
            let found = array.get(WordKey::int(value * 7), &strings);
            assert_eq!(found.is_some(), value % 3 == 0, "key {value}");
        }
        for value in 0..1000i32 {
            array.insert_new(
                WordKey::int(100_000 + i64::from(value)),
                WordVal::small(value),
            );
        }
        assert_eq!(array.len(), 1334);
        let first: Vec<i64> = array
            .iter()
            .take(3)
            .filter_map(|(key, _)| key.as_int())
            .collect();
        assert_eq!(first, [0, 21, 42]);
    }

    #[test]
    fn the_largest_key_leaves_no_room_to_append() {
        let mut array = WordArray::default();
        array.insert_new(WordKey::int(i64::MAX), WordVal::NULL);
        assert_eq!(array.append(WordVal::NULL), None);
        assert_eq!(array.len(), 1);
    }

    #[test]
    fn keys_outside_48_bits_stay_distinct_from_words() {
        let strings = StringStore::default();
        let mut array = WordArray::default();
        let text = WordVal::interned(0);
        let clash = WordKey::int(text.0 as i64);
        array.insert_new(clash, WordVal::small(1));
        assert!(
            array
                .find(WordKey::string(text, STRING_KEY), &strings)
                .is_none()
        );
        assert_eq!(array.get(clash, &strings), Some(WordVal::small(1)));
    }
}
