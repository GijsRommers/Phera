//! Operations on whole ranges of integer-keyed arrays. A packed array can
//! start at a nonzero key and can contain holes left by unset.

use super::{ArrayKey, PhpArray, Storage};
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
        use super::storage::{Entry, OrderedMap};
        let entries = positions
            .map(|pos| {
                let (key, value) = self.entry_at(pos).expect("live sort position");
                Entry {
                    key,
                    value: Some(value.clone()),
                }
            })
            .collect();
        Self {
            storage: Storage::Map(OrderedMap::new(entries)),
            next_free: self.next_free,
            has_next_free: self.has_next_free,
            ..Self::default()
        }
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
        Some(Self {
            storage: Storage::List(slots),
            list_start,
            next_free: first + source.len() as i64,
            has_next_free: true,
            ..Self::default()
        })
    }

    /// Integer keys are renumbered, so no key or index needs to be copied.
    /// Preserve real aliases while separating sole-owner reference cells.
    pub fn merge_lists(&self, other: &Self) -> Option<Self> {
        let (_, left) = self.dense_slots()?;
        let (_, right) = other.dense_slots()?;
        if left.is_empty() && other.list_start == 0 {
            return Some(other.clone());
        }
        if right.is_empty() && self.list_start == 0 {
            return Some(self.clone());
        }
        let mut slots = Vec::with_capacity(left.len() + right.len());
        slots.extend(left.iter().map(|slot| self.copy_slot(slot)));
        slots.extend(right.iter().map(|slot| other.copy_slot(slot)));
        Some(Self::from_list_slots(slots))
    }

    /// `array_pad()` of a list, which keeps every reference, also one that
    /// nothing else holds.
    pub fn pad_list(&self, value: &Value, count: usize, in_front: bool) -> Option<Self> {
        let (_, entries) = self.dense_slots()?;
        let mut slots = Vec::with_capacity(entries.len() + count);
        if in_front {
            slots.resize(count, Some(value.clone()));
            slots.extend_from_slice(entries);
        } else {
            slots.extend_from_slice(entries);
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
        let removed = slots.splice(range, replacement.map(Some)).collect();
        self.list_start = 0;
        self.pos = 0;
        self.next_free = slots.len() as i64;
        self.has_next_free = !slots.is_empty();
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
