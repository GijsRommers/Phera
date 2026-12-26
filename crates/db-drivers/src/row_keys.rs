//! `mysqli_fetch_assoc($result)` and `pg_fetch_assoc($result)` name the cells
//! of each row in the same way, so the names are made once per result.

use std::cell::OnceCell;

use phera_extension_api::{ArrayKey, InternedStr, PhpArray, RowShape, Value};

/// Interned up to this length, like the column names of PDO.
const MAX_INTERNED: usize = 128;

pub struct RowKeys {
    keys: Vec<ArrayKey>,
    /// `None` when a name comes twice.
    named: Option<RowShape>,
    /// The names with the numbers, each before its name or after it. `None`
    /// when a name is like `"1"`, the number of another column.
    numbers_first: OnceCell<Option<RowShape>>,
    numbers_last: OnceCell<Option<RowShape>>,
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
        Self {
            named: RowShape::new(keys.iter().cloned()),
            keys,
            numbers_first: OnceCell::new(),
            numbers_last: OnceCell::new(),
        }
    }

    fn numbered(&self, first: bool) -> Option<&RowShape> {
        let shape = if first {
            &self.numbers_first
        } else {
            &self.numbers_last
        };
        let make = || {
            if self.keys.iter().any(|key| matches!(key, ArrayKey::Int(_))) {
                return None;
            }
            RowShape::new(self.keys.iter().enumerate().flat_map(|(number, name)| {
                let number = ArrayKey::Int(number as i64);
                if first {
                    [number, name.clone()]
                } else {
                    [name.clone(), number]
                }
            }))
        };
        shape.get_or_init(make).as_ref()
    }

    pub fn entries(
        &self,
        cells: impl Iterator<Item = Value>,
    ) -> impl Iterator<Item = (ArrayKey, Value)> {
        self.keys.iter().cloned().zip(cells)
    }

    pub fn row(&self, cells: impl Iterator<Item = Value>, numbers: Numbers) -> PhpArray {
        if numbers == Numbers::None {
            return match &self.named {
                Some(shape) => shape.row(cells),
                None => self.entries(cells).collect(),
            };
        }
        if let Some(shape) = self.numbered(numbers == Numbers::First) {
            return shape.row(cells.flat_map(|value| [value.clone(), value]));
        }
        let named = self.entries(cells);
        let capacity = 2 * self.keys.len();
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
