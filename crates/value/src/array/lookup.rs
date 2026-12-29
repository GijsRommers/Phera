//! Reading by key: `$a[5]`, `$a['name']`, `isset($a['name'])`.

use super::key::numeric_string_key;
use super::storage::{Storage, list_index};
use super::{ArrayKey, PhpArray};
use crate::intern::InternedStr;
use crate::string::PhpString;
use crate::value::Value;

/// The list position a key names inside a `Storage::List` starting at `start`.
#[inline(always)]
pub(super) fn list_position(start: i32, key: &ArrayKey) -> Option<usize> {
    match key {
        ArrayKey::Int(index) => list_index(start, *index),
        ArrayKey::Interned(_) | ArrayKey::String(_) => None,
    }
}

impl PhpArray {
    /// Direct borrowed slice access when this array uses packed `Storage::List`.
    #[inline(always)]
    pub fn list_slots(&self) -> Option<(i64, &[Option<Value>])> {
        match &self.storage {
            Storage::List(values) => Some((i64::from(self.list_start), values)),
            Storage::Map(_) => None,
        }
    }

    /// Direct mutable slice access when this array uses packed `Storage::List`.
    #[inline(always)]
    pub fn list_slots_mut(&mut self) -> Option<(i64, &mut [Option<Value>])> {
        match &mut self.storage {
            Storage::List(values) => Some((i64::from(self.list_start), values)),
            Storage::Map(_) => None,
        }
    }

    /// Direct mutable slice + dead-slot counter for fast `Storage::List` unsets.
    #[inline(always)]
    pub fn list_slots_mut_with_dead(&mut self) -> Option<(i64, &mut [Option<Value>], &mut u32)> {
        let start = i64::from(self.list_start);
        match &mut self.storage {
            Storage::List(values) => Some((start, values, &mut self.dead)),
            Storage::Map(_) => None,
        }
    }

    /// Position of the live slot with this key.
    #[inline]
    pub(super) fn find_pos(&self, key: &ArrayKey) -> Option<usize> {
        match &self.storage {
            Storage::List(values) => list_position(self.list_start, key)
                .filter(|&position| values.get(position).is_some_and(Option::is_some)),
            Storage::Map(map) => map.find(key),
        }
    }

    #[inline]
    pub fn get(&self, key: &ArrayKey) -> Option<&Value> {
        match &self.storage {
            Storage::List(values) => values.get(list_position(self.list_start, key)?)?.as_ref(),
            Storage::Map(map) => map.entries[map.find(key)?].value.as_ref(),
        }
    }

    #[inline]
    pub fn get_int(&self, key: i64) -> Option<&Value> {
        match &self.storage {
            Storage::List(values) => values.get(list_index(self.list_start, key)?)?.as_ref(),
            Storage::Map(map) => map.entries[map.find_int(key)?].value.as_ref(),
        }
    }

    /// Borrowed lookup by an interned string. A constant key of a small
    /// array is nearly always there under the same address or missing, and
    /// one walk over the entries tells; [`Self::find_interned_value`] has
    /// the rest.
    #[inline]
    pub fn get_interned(&self, key: &'static InternedStr) -> Option<&Value> {
        if let Storage::Map(map) = &self.storage {
            if map.index.is_some() {
                return match key.numeric_key() {
                    None => map.entries[map.find_interned(key)?].value.as_ref(),
                    Some(int_key) => self.get_int(int_key),
                };
            }
            let mut other_strings = false;
            for entry in &map.entries {
                match &entry.key {
                    ArrayKey::Interned(stored) if std::ptr::eq(*stored, key) => {
                        if let Some(value) = &entry.value {
                            // A string that names an integer is stored as one.
                            debug_assert!(key.numeric_key().is_none());
                            return Some(value);
                        }
                    }
                    ArrayKey::String(_) => other_strings = true,
                    _ => {}
                }
            }
            if !other_strings && key.numeric_key().is_none() {
                return None;
            }
        }
        self.find_interned_value(key)
    }

    /// [`Self::get_interned`] for a list, a key that names an integer, and a
    /// small array that can have the text in another string.
    #[inline(never)]
    fn find_interned_value(&self, key: &'static InternedStr) -> Option<&Value> {
        if let Some(int_key) = key.numeric_key() {
            return self.get_int(int_key);
        }
        let Storage::Map(map) = &self.storage else {
            return None;
        };
        map.entries
            .iter()
            .filter(|entry| matches!(&entry.key, ArrayKey::String(text) if text.eq_interned(key)))
            .find_map(|entry| entry.value.as_ref())
    }

    /// Borrowed lookup by a `PhpString` without cloning an `ArrayKey`.
    #[inline]
    pub fn get_str(&self, key: &PhpString) -> Option<&Value> {
        if let Some(int_key) = numeric_string_key(key.as_bytes()) {
            return self.get_int(int_key);
        }
        match &self.storage {
            Storage::List(_) => None,
            Storage::Map(map) => map.entries[map.find_str(key)?].value.as_ref(),
        }
    }

    /// Borrowed lookup by raw string bytes with PHP numeric-key normalization.
    #[inline]
    pub fn get_str_bytes(&self, bytes: &[u8]) -> Option<&Value> {
        if let Some(int_key) = numeric_string_key(bytes) {
            return self.get_int(int_key);
        }
        match &self.storage {
            Storage::List(_) => None,
            Storage::Map(map) => map.entries[map.find_str_bytes(bytes)?].value.as_ref(),
        }
    }

    #[inline]
    pub fn get_mut(&mut self, key: &ArrayKey) -> Option<&mut Value> {
        let list_start = self.list_start;
        match &mut self.storage {
            Storage::List(values) => values.get_mut(list_position(list_start, key)?)?.as_mut(),
            Storage::Map(map) => {
                let position = map.find(key)?;
                map.entries[position].value.as_mut()
            }
        }
    }

    #[inline]
    pub fn get_mut_int(&mut self, key: i64) -> Option<&mut Value> {
        let list_start = self.list_start;
        match &mut self.storage {
            Storage::List(values) => values.get_mut(list_index(list_start, key)?)?.as_mut(),
            Storage::Map(map) => {
                let position = map.find_int(key)?;
                map.entries[position].value.as_mut()
            }
        }
    }

    #[inline]
    pub fn get_mut_interned(&mut self, key: &'static InternedStr) -> Option<&mut Value> {
        if let Some(int_key) = key.numeric_key() {
            return self.get_mut_int(int_key);
        }
        match &mut self.storage {
            Storage::List(_) => None,
            Storage::Map(map) => {
                let position = map.find_interned(key)?;
                map.entries[position].value.as_mut()
            }
        }
    }

    #[inline]
    pub fn get_mut_str(&mut self, key: &PhpString) -> Option<&mut Value> {
        if let Some(int_key) = numeric_string_key(key.as_bytes()) {
            return self.get_mut_int(int_key);
        }
        match &mut self.storage {
            Storage::List(_) => None,
            Storage::Map(map) => {
                let position = map.find_str(key)?;
                map.entries[position].value.as_mut()
            }
        }
    }

    pub fn contains_key(&self, key: &ArrayKey) -> bool {
        self.find_pos(key).is_some()
    }

    /// The value of the string key `key` and its position. `near` is looked
    /// at before the keys are searched: where a caller found the same key in
    /// an array of the same make, such as the row before this one.
    #[inline(always)]
    pub(crate) fn get_near(&self, key: &ArrayKey, near: usize) -> Option<(usize, &Value)> {
        let Storage::Map(map) = &self.storage else {
            return None;
        };
        if let Some(entry) = map.entries.get(near)
            && let Some(value) = &entry.value
            && entry.key == *key
        {
            return Some((near, value));
        }
        let position = map.find(key)?;
        Some((position, map.entries[position].value.as_ref()?))
    }

    /// [`PhpArray::get_near`], to write the value.
    #[inline(always)]
    pub(crate) fn get_near_mut(
        &mut self,
        key: &ArrayKey,
        near: usize,
    ) -> Option<(usize, &mut Value)> {
        let Storage::Map(map) = &mut self.storage else {
            return None;
        };
        let known = map
            .entries
            .get(near)
            .is_some_and(|entry| entry.value.is_some() && entry.key == *key);
        let position = if known { near } else { map.find(key)? };
        Some((position, map.entries[position].value.as_mut()?))
    }

    #[inline]
    pub fn contains_int(&self, key: i64) -> bool {
        self.get_int(key).is_some()
    }

    #[inline]
    pub fn contains_interned(&self, key: &'static InternedStr) -> bool {
        self.get_interned(key).is_some()
    }

    #[inline]
    pub fn contains_str(&self, key: &PhpString) -> bool {
        self.get_str(key).is_some()
    }
}
