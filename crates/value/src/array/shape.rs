//! The keys that the rows of a result have in common.
//!
//! ```php
//! $rows = $pdo->query('SELECT id, name FROM users')->fetchAll(PDO::FETCH_ASSOC);
//! // [['id' => 1, 'name' => 'a'], ['id' => 2, 'name' => 'b'], ...]
//! ```

use std::rc::Rc;

use super::storage::{Entry, Index, OrderedMap, Storage};
use super::{ArrayKey, PhpArray, reserve_slots};
use crate::value::Value;

/// Distinct keys in their order, with what an array of them needs beside its
/// entries: the rows share one index until PHP code adds or unsets a key.
pub struct RowShape {
    keys: Box<[ArrayKey]>,
    /// `None` when there are few enough keys to compare one by one.
    index: Option<Rc<Index>>,
    /// The first key when they are consecutive integers, as in a list.
    list_start: Option<i32>,
    next_free: Option<i64>,
}

impl RowShape {
    /// `None` when a key comes twice.
    pub fn new(keys: impl IntoIterator<Item = ArrayKey>) -> Option<Self> {
        let entry = |key| Entry {
            key,
            value: Some(Value::Null),
        };
        let entries: Vec<Entry> = keys.into_iter().map(entry).collect();
        let mut numbers = PhpArray::new();
        for entry in &entries {
            if let ArrayKey::Int(number) = entry.key {
                numbers.note_int_key(number);
            }
        }
        let count = entries.len();
        let (start, storage) = Storage::from_entries(entries);
        let (keys, index, list_start) = match storage {
            Storage::List(_) => {
                let key = |position| ArrayKey::Int(super::storage::list_key(start, position));
                ((0..count).map(key).collect(), None, Some(start))
            }
            Storage::Map(map) => {
                // Of a key that comes twice only one position is found.
                let mut entries = map.entries.iter().enumerate();
                if !entries.all(|(position, entry)| map.find(&entry.key) == Some(position)) {
                    return None;
                }
                let keys = map.entries.into_iter().map(|entry| entry.key).collect();
                (keys, map.index, None)
            }
        };
        Some(Self {
            keys,
            index,
            list_start,
            next_free: numbers.next_free_index(),
        })
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// The array of these values, one for each key.
    #[inline]
    pub fn row(&self, values: impl Iterator<Item = Value>) -> PhpArray {
        if self.list_start.is_some() {
            return self.list(values);
        }
        let Some(mut entries) = reserve_slots(self.keys.len()) else {
            return PhpArray::new();
        };
        entries.extend(self.keys.iter().zip(values).map(|(key, value)| Entry {
            key: key.clone(),
            value: Some(value),
        }));
        if entries.len() != self.keys.len() {
            return Self::short(entries);
        }
        self.array(Storage::Map(OrderedMap {
            entries,
            index: self.index.clone(),
        }))
    }

    #[inline(never)]
    fn list(&self, values: impl Iterator<Item = Value>) -> PhpArray {
        let Some(mut slots) = reserve_slots(self.keys.len()) else {
            return PhpArray::new();
        };
        slots.extend(values.take(self.keys.len()).map(Some));
        if slots.len() != self.keys.len() {
            let entry = |(key, value): (&ArrayKey, _)| Entry {
                key: key.clone(),
                value,
            };
            return Self::short(self.keys.iter().zip(slots).map(entry).collect());
        }
        self.array(Storage::List(slots))
    }

    /// Every row counts the index for the memory limit, also when it shares
    /// it: in PHP each has its own.
    #[inline]
    fn array(&self, storage: Storage) -> PhpArray {
        let mut array = PhpArray {
            storage,
            next_free: self.next_free.unwrap_or_default(),
            meta: PhpArray::meta_with(self.next_free.is_some(), 0),
            list_start: self.list_start.unwrap_or_default(),
            ..PhpArray::default()
        };
        array.charge_initial();
        array
    }

    /// A row with fewer values than there are keys.
    #[cold]
    #[inline(never)]
    fn short(entries: Vec<Entry>) -> PhpArray {
        let entry = |entry: Entry| Some((entry.key, entry.value?));
        entries.into_iter().filter_map(entry).collect()
    }
}
