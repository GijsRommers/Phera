//! `$result = $mysqli->query('SELECT ...')` keeps the rows as MySQL sent them.
//!
//! `data_seek()` can go back to any row, and a script can leave without
//! reading all of them, so a row becomes PHP values when it is fetched.

use std::io;

use phera_extension_api::value::memory::{CapacityCharge, is_exceeded};

use super::columns::Columns;
use super::values::{Cells, Decoder};
use super::wire::Format;
use crate::drivers::{RowBuffer, Rows};

/// What happens to the rows of an answer.
pub(super) trait Keep: Sized {
    /// `expected` rows get room at once.
    fn new(columns: Columns, format: Format, native: bool, expected: usize) -> Self;
    fn push(&mut self, row: &[u8]) -> io::Result<()>;
    fn len(&self) -> usize;
}

/// PDO moves each value out of its result, so it decodes the rows on arrival.
pub(super) struct Decoded {
    pub rows: Rows,
    decoder: Decoder,
}

impl Keep for Decoded {
    fn new(columns: Columns, format: Format, native: bool, expected: usize) -> Self {
        Self {
            decoder: Decoder::new(&columns, format, native),
            rows: Rows {
                values: RowBuffer::with_capacity(columns.len(), expected),
                columns,
                ..Rows::default()
            },
        }
    }

    #[inline]
    fn push(&mut self, row: &[u8]) -> io::Result<()> {
        self.decoder.row(row, &mut self.rows.values)
    }

    fn len(&self) -> usize {
        self.rows.values.len()
    }
}

/// A row whose cells do not fit in it.
#[derive(Debug)]
pub struct Malformed;

#[derive(Default)]
pub struct StoredRows {
    pub columns: Columns,
    decoder: Decoder,
    /// The rows one after another.
    bytes: Vec<u8>,
    /// Where each row ends in `bytes`, which can be larger than 4 GB.
    ends: Vec<usize>,
    charge: CapacityCharge,
}

impl Clone for StoredRows {
    fn clone(&self) -> Self {
        let mut copy = Self {
            columns: self.columns.clone(),
            decoder: self.decoder.clone(),
            bytes: self.bytes.clone(),
            ends: self.ends.clone(),
            charge: CapacityCharge::default(),
        };
        copy.count();
        copy
    }
}

impl Keep for StoredRows {
    fn new(columns: Columns, format: Format, native: bool, _: usize) -> Self {
        Self {
            decoder: Decoder::new(&columns, format, native),
            columns,
            ..Self::default()
        }
    }

    #[inline]
    fn push(&mut self, row: &[u8]) -> io::Result<()> {
        let room = (self.bytes.capacity(), self.ends.capacity());
        self.bytes.extend_from_slice(row);
        self.ends.push(self.bytes.len());
        if room == (self.bytes.capacity(), self.ends.capacity()) {
            return Ok(());
        }
        self.count();
        // The request ends, so nobody reads the rest.
        match is_exceeded() {
            true => Err(io::ErrorKind::OutOfMemory.into()),
            false => Ok(()),
        }
    }

    fn len(&self) -> usize {
        self.ends.len()
    }
}

impl StoredRows {
    /// The columns of a result without rows.
    pub fn of(columns: Columns) -> Self {
        Self {
            columns,
            ..Self::default()
        }
    }

    pub fn len(&self) -> usize {
        self.ends.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }

    /// Whether a prepared statement made them.
    pub fn is_prepared(&self) -> bool {
        self.decoder.is_binary()
    }

    pub(super) fn clear(&mut self) {
        self.bytes.clear();
        self.ends.clear();
    }

    /// `memory_limit` counts what the result holds.
    fn count(&mut self) {
        let ends = self.ends.capacity() * size_of::<usize>();
        self.charge.resize(self.bytes.capacity() + ends);
    }

    /// Gives a text result the types of its columns, when
    /// `MYSQLI_OPT_INT_AND_FLOAT_NATIVE` asks for them.
    pub fn make_native(&mut self) {
        self.decoder = Decoder::new(&self.columns, Format::Text, true);
    }

    #[inline]
    fn bytes_of(&self, index: usize) -> Option<&[u8]> {
        let end = *self.ends.get(index)?;
        let start = index.checked_sub(1).map_or(0, |before| self.ends[before]);
        self.bytes.get(start..end)
    }

    /// What `make` makes of the cells of a row, `None` after the last row.
    #[inline]
    pub fn row<T>(
        &self,
        index: usize,
        make: impl FnOnce(&mut Cells<'_>) -> T,
    ) -> Option<Result<T, Malformed>> {
        let mut cells = self.decoder.cells(self.bytes_of(index)?);
        let made = make(&mut cells);
        Some(cells.fit().then_some(made).ok_or(Malformed))
    }

    /// All rows, up to one that is malformed.
    pub fn decoded(&self) -> RowBuffer {
        let mut values = RowBuffer::with_capacity(self.columns.len(), self.len());
        for index in 0..self.len() {
            let Some(row) = self.bytes_of(index) else {
                break;
            };
            if self.decoder.row(row, &mut values).is_err() {
                break;
            }
        }
        values
    }
}

#[cfg(test)]
mod tests {
    use phera_extension_api::Value;

    use super::*;
    use crate::drivers::mysql::columns::{Definitions, kind};
    use crate::drivers::mysql::wire::push_text;

    fn stored(rows: &[&[u8]]) -> StoredRows {
        let mut columns = Definitions::new(3, None);
        for (name, kind) in [
            ("a", kind::LONG),
            ("b", kind::VAR_STRING),
            ("c", kind::LONG),
        ] {
            let mut column = Vec::new();
            for text in ["def", "app", "t", "t", name, name] {
                push_text(&mut column, text.as_bytes());
            }
            column.extend_from_slice(&[12, 45, 0, 11, 0, 0, 0, kind, 0, 0, 0, 0, 0]);
            columns.push(&column).expect("a definition");
        }
        let columns = columns.finish().expect("three columns");
        let mut stored = StoredRows::new(columns, Format::Text, true, 0);
        for row in rows {
            stored.push(row).expect("there is room");
        }
        stored
    }

    fn cell(stored: &StoredRows, row: usize, number: usize) -> Option<Result<Option<Value>, ()>> {
        let cell = stored.row(row, |cells| cells.nth(number));
        cell.map(|cell| cell.map_err(|Malformed| ()))
    }

    #[test]
    fn a_row_can_be_read_again_and_in_any_order() {
        let rows = stored(&[b"\x0212\x02ab\xfb", b"\xfb\x00\x017", b"\x013\x01x\x014"]);
        for row in [2, 0, 1, 1] {
            let all = rows.row(row, |cells| cells.collect::<Vec<_>>());
            let all = all.expect("a row").expect("it fits");
            assert_eq!(all, rows.decoded().get(row).expect("the same row"));
            for (number, value) in all.iter().enumerate() {
                assert_eq!(cell(&rows, row, number), Some(Ok(Some(value.clone()))));
            }
        }
        assert_eq!(cell(&rows, 0, 0), Some(Ok(Some(Value::Int(12)))));
        assert_eq!(cell(&rows, 0, 3), Some(Ok(None)));
        assert_eq!(cell(&rows, 3, 0), None);
        assert_eq!(rows.clone().decoded().len(), 3);
    }

    #[test]
    fn lengths_follow_converted_values_and_reject_truncated_text() {
        let rows = stored(&[b"\x0212\x03a\0b\xfb", b"\xfb\x00\x017", b"\xfb\x03ab"]);
        let lengths = |index| rows.row(index, |cells| cells.lengths().collect::<Vec<_>>());
        assert_eq!(lengths(0).unwrap().unwrap(), [0, 3, 0]);
        assert_eq!(lengths(1).unwrap().unwrap(), [0, 0, 0]);
        assert!(matches!(lengths(2), Some(Err(Malformed))));
    }

    #[test]
    fn a_row_that_does_not_fit_is_malformed_whatever_is_read_of_it() {
        for bad in [
            &b"\x7f1\x01a\x011"[..],
            b"\x011\x01a",
            b"\x011\x7fa\x011",
            b"\x011\xfc\x01",
            b"",
        ] {
            let rows = stored(&[b"\x011\x01a\x012", bad, b"\x013\x01c\x014"]);
            for number in 0..4 {
                assert_eq!(cell(&rows, 1, number), Some(Err(())), "{bad:?}");
            }
            assert!(matches!(rows.row(1, |_| ()), Some(Err(Malformed))));
            assert_eq!(cell(&rows, 2, 1), Some(Ok(Some(Value::from("c")))));
            assert_eq!(rows.decoded().len(), 1);
        }
    }
}
