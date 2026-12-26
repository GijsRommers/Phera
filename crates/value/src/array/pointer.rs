//! The internal pointer of `current()`, `key()`, `next()`, `prev()`,
//! `reset()` and `end()`. It is separate from the positions foreach keeps.
//!
//! ```php
//! $a = [1, 2, 3];
//! current($a);    // 1: a new array points at its first entry
//! unset($a[0]);
//! current($a);    // 2: a pointer on a hole reads the next live entry
//! end($a);
//! next($a);       // false: past the end
//! next($a);       // still past the end; it does not start over
//! $a[] = 4;
//! current($a);    // 4: the new entry is where the pointer was
//! ```
//!
//! As in php-src, the pointer is a slot position, and any position after
//! the last live slot means "past the end".

use super::{ArrayKey, PhpArray};
use crate::value::Value;

impl PhpArray {
    /// Position of the entry the pointer reads: the first live slot at or
    /// after it.
    fn pointed(&self) -> Option<usize> {
        self.live_from(self.pos as usize)
    }

    /// Where a walk by position starts that begins at the internal pointer.
    pub fn pointer_position(&self) -> usize {
        self.pos as usize
    }

    /// The pointer of a copy. One that is past the end starts over there:
    ///
    /// ```php
    /// $a = [1, 2];
    /// end($a);
    /// next($a);
    /// $b = $a;
    /// $b[] = 3;       // separates $b
    /// current($b);    // 1
    /// ```
    pub(super) fn copied_pointer(&self) -> u32 {
        if self.pointed().is_some() {
            self.pos
        } else {
            0
        }
    }

    pub(super) fn set_pointer(&mut self, position: usize) {
        self.pos = u32::try_from(position).expect("array position fits u32");
    }

    /// The pointer position meaning "past the end": the slot the next
    /// append fills, so that the appended entry becomes current, as in PHP.
    fn past_the_end(&self) -> usize {
        self.storage.len()
    }

    /// Zend keeps gaps as slots in a packed array. Converting to a hash
    /// table compacts those gaps *before* inserting the new entry, but a
    /// past-end cursor keeps its old slot number. Phera may already use a
    /// map for a gap, or a list starting above zero. Only reconstruct the
    /// packed positions when an insertion would make the cursor live.
    #[cold]
    pub(super) fn adjust_past_end_pointer(&mut self) {
        // A zero-based list without holes has no positions to lose.
        if self.dead == 0 && self.list_start == 0 && matches!(self.storage, super::Storage::List(_))
        {
            return;
        }
        let end = self.pos as usize;
        let mut capacity = 8; // HT_MIN_SIZE
        let mut used = 0;
        let mut live = 0;
        for position in 0..=end {
            let Some((key, _)) = self.entry_at(position) else {
                continue;
            };
            let index = match key {
                ArrayKey::Int(key) => usize::try_from(key).ok(),
                _ => None,
            };
            // Zend grows a packed table only when the key fits a
            // doubling and more than half of the old slots are live.
            if let Some(key) = index
                && key >= used
                && (key < capacity || (key / 2 < capacity && live > capacity / 2))
            {
                if key >= capacity {
                    capacity *= 2;
                }
                used = key + 1;
                live += 1;
            } else {
                if position == end && used > live {
                    // Our physical slots still include any unset entries.
                    self.set_pointer(end + (used - live));
                }
                return;
            }
        }
    }

    pub fn current(&self) -> Option<&Value> {
        self.storage.value(self.pointed()?)
    }

    pub fn key(&self) -> Option<ArrayKey> {
        self.entry_at(self.pointed()?).map(|(key, _)| key)
    }

    /// `next()`. Past the end it stays there.
    pub fn advance(&mut self) {
        if let Some(position) = self.pointed() {
            let next = self.next_position(position);
            self.set_pointer(next.unwrap_or_else(|| self.past_the_end()));
        }
    }

    /// `prev()`. Before the first entry it goes past the end, from where
    /// neither `prev()` nor `next()` moves it.
    pub fn rewind_back(&mut self) {
        if self.pointed().is_some() {
            let position = self.pos as usize;
            let previous = (0..position)
                .rev()
                .find(|&index| self.storage.value(index).is_some());
            self.set_pointer(previous.unwrap_or_else(|| self.past_the_end()));
        }
    }

    pub fn reset(&mut self) {
        let first = self.first_position();
        self.set_pointer(first.unwrap_or_else(|| self.past_the_end()));
    }

    pub fn end(&mut self) {
        let last = self.last_position();
        self.set_pointer(last.unwrap_or_else(|| self.past_the_end()));
    }

    /// Where the pointer goes when the holes are dropped: to the same entry,
    /// or, on a hole, to the live entry that followed it, which is the
    /// number of live slots before it. A pointer past the end keeps its
    /// number, as php-src's rehash does; so an append after compaction does
    /// not become current there.
    pub(super) fn pointer_after_compaction(&self) -> usize {
        let before = self.pos as usize;
        if self.pointed().is_none() {
            return before;
        }
        self.live_before(before)
    }

    /// How many elements stand before a slot.
    pub(super) fn live_before(&self, position: usize) -> usize {
        let (list, entries) = self.storage.parts();
        let live_list = list.iter().take(position).filter(|value| value.is_some());
        let live_map = entries
            .iter()
            .take(position)
            .filter(|entry| entry.value.is_some());
        live_list.count() + live_map.count()
    }
}
