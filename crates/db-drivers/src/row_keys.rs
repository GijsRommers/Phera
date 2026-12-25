//! `mysqli_fetch_assoc($result)` and `pg_fetch_assoc($result)` name the cells
//! of each row in the same way, so the names are made once per result.

use std::convert::Infallible;

use phera_extension_api::{ArrayKey, InternedStr, PhpArray, Value};

/// Interned up to this length, like the column names of PDO.
const MAX_INTERNED: usize = 128;

/// More columns than this are inserted one by one.
const MAX_DISTINCT: usize = 64;

pub struct RowKeys {
    keys: Vec<ArrayKey>,
    /// No name comes twice, so a row needs no lookup to be made.
    distinct: bool,
    /// A name like `"1"`, which can be the number of another column.
    has_number: bool,
}

/// What a row has beside its names.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Numbers {
    None,
    /// `[0 => 1, 'id' => 1]`
    First,
    /// `['id' => 1, 0 => 1]`
    Last,
}

fn interned(name: &str) -> Option<&'static InternedStr> {
    (name.len() <= MAX_INTERNED)
        .then(|| InternedStr::try_intern(name.as_bytes()))
        .flatten()
}

impl RowKeys {
    pub fn new<'a>(names: impl Iterator<Item = &'a str>) -> Self {
        Self::of(names.map(|name| match interned(name) {
            Some(name) => name.to_array_key(),
            None => ArrayKey::from_string(name.into()),
        }))
    }

    /// The names of an object's properties. There a `"1"` stays text.
    pub fn properties<'a>(names: impl Iterator<Item = &'a str>) -> Self {
        Self::of(names.map(|name| match interned(name) {
            Some(name) => ArrayKey::Interned(name),
            None => ArrayKey::str(name),
        }))
    }

    fn of(keys: impl Iterator<Item = ArrayKey>) -> Self {
        let keys: Vec<_> = keys.collect();
        let distinct = keys.len() <= MAX_DISTINCT
            && keys
                .iter()
                .enumerate()
                .all(|(index, key)| !keys[..index].contains(key));
        let has_number = keys.iter().any(|key| matches!(key, ArrayKey::Int(_)));
        Self {
            keys,
            distinct,
            has_number,
        }
    }

    pub fn entries(
        &self,
        cells: impl Iterator<Item = Value>,
    ) -> impl Iterator<Item = (ArrayKey, Value)> {
        self.keys.iter().cloned().zip(cells)
    }

    pub fn row(&self, cells: impl Iterator<Item = Value>, numbers: Numbers) -> PhpArray {
        let named = self.entries(cells);
        if numbers == Numbers::None {
            if self.distinct {
                let named = named.map(Ok::<_, Infallible>);
                let Ok(row) = PhpArray::try_from_distinct(named);
                return row;
            }
            return named.collect();
        }
        let capacity = 2 * self.keys.len();
        if self.distinct && !self.has_number {
            let entries = named.enumerate().flat_map(|(index, (key, value))| {
                let index = ArrayKey::Int(index as i64);
                let (first, second) = match numbers {
                    Numbers::Last => (key, index),
                    _ => (index, key),
                };
                [(first, value.clone()), (second, value)]
            });
            let entries = entries.map(Ok::<_, Infallible>);
            let Ok(row) = PhpArray::try_from_distinct_with_capacity(entries, capacity);
            return row;
        }
        let mut row = PhpArray::with_capacity(capacity);
        for (index, (key, value)) in named.enumerate() {
            if numbers == Numbers::Last {
                // PHP gives the value the next free number here.
                row.insert(key, value.clone());
                let _ = row.push(value);
            } else {
                row.insert(ArrayKey::Int(index as i64), value.clone());
                row.insert(key, value);
            }
        }
        row
    }
}
