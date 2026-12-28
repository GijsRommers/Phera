//! SQLite values preserve bytes: `SELECT X'00FF', 9223372036854775807, NULL`.

use std::sync::Arc;

use rusqlite::types::{Assign, ToSql, ValueRef};

#[derive(Clone, Debug)]
pub enum Cell {
    Null,
    Integer(i64),
    Real(f64),
    Text(Vec<u8>),
    Blob(Vec<u8>),
}

/// SQLite's fundamental type codes, which PHP shows as `SQLITE3_INTEGER`
/// to `SQLITE3_NULL` and uses for `getColumnMeta()`'s types.
pub mod kind {
    pub const INTEGER: i64 = 1;
    pub const FLOAT: i64 = 2;
    pub const TEXT: i64 = 3;
    pub const BLOB: i64 = 4;
    pub const NULL: i64 = 5;
}

/// SQLite result codes the crate produces itself.
pub const SQLITE_ERROR: i32 = 1;
pub const SQLITE_BUSY: i32 = 5;
pub const SQLITE_LOCKED: i32 = 6;
pub const SQLITE_INTERRUPT: i32 = 9;
pub const SQLITE_CANTOPEN: i32 = 14;
pub const SQLITE_TOOBIG: i32 = 18;
pub const SQLITE_MISUSE: i32 = 21;
pub const SQLITE_RANGE: i32 = 25;

impl Cell {
    /// The value's fundamental type code, one of `kind`.
    pub fn kind(&self) -> i64 {
        match self {
            Self::Integer(_) => kind::INTEGER,
            Self::Real(_) => kind::FLOAT,
            Self::Text(_) => kind::TEXT,
            Self::Blob(_) => kind::BLOB,
            Self::Null => kind::NULL,
        }
    }

    pub fn as_ref(&self) -> CellRef<'_> {
        match self {
            Self::Null => CellRef::Null,
            Self::Integer(value) => CellRef::Integer(*value),
            Self::Real(value) => CellRef::Real(*value),
            Self::Text(value) => CellRef::Text(value),
            Self::Blob(value) => CellRef::Blob(value),
        }
    }
}

impl ToSql for CellRef<'_> {
    fn to_sql(&self, target: Assign<'_>) -> rusqlite::Result<()> {
        match *self {
            Self::Null => ValueRef::Null,
            Self::Integer(value) => ValueRef::Integer(value),
            Self::Real(value) => ValueRef::Real(value),
            Self::Text(value) => ValueRef::Text(value),
            Self::Blob(value) => ValueRef::Blob(value),
        }
        .to_sql(target)
    }
}

/// The largest text of a batch before a walk over the rows pauses. A cell
/// that SQLite returns holds at most a gigabyte, so its place always fits in
/// 32 bits.
const FULL: usize = 8 << 20;

/// A text of so many bytes has a buffer of its own, which can become a PHP
/// string.
const LONG: usize = 1024;

/// The rows that a batch makes room for when a second one comes.
const MORE_ROWS: usize = 24;

/// The buffers that an empty batch keeps.
const KEPT_CELLS: usize = 1024;
const KEPT_BYTES: usize = 64 * 1024;

/// One value of a row that was read, without a copy of its own.
#[derive(Clone, Copy, Debug)]
pub enum CellRef<'a> {
    Null,
    Integer(i64),
    Real(f64),
    Text(&'a [u8]),
    Blob(&'a [u8]),
}

impl CellRef<'_> {
    /// The value's fundamental type code, one of `kind`.
    pub fn kind(self) -> i64 {
        match self {
            Self::Integer(_) => kind::INTEGER,
            Self::Real(_) => kind::FLOAT,
            Self::Text(_) => kind::TEXT,
            Self::Blob(_) => kind::BLOB,
            Self::Null => kind::NULL,
        }
    }

    pub fn to_cell(self) -> Cell {
        match self {
            Self::Null => Cell::Null,
            Self::Integer(value) => Cell::Integer(value),
            Self::Real(value) => Cell::Real(value),
            Self::Text(value) => Cell::Text(value.to_vec()),
            Self::Blob(value) => Cell::Blob(value.to_vec()),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Place {
    /// A parameter that keeps its value. Only `Values` has them.
    Unset,
    Null,
    Integer(i64),
    Real(f64),
    Text {
        start: u32,
        length: u32,
    },
    Blob {
        start: u32,
        length: u32,
    },
    /// One of the long values.
    Long {
        index: u32,
        blob: bool,
    },
}

/// Rows of one result: all cells in one list, all texts in one block, except
/// for long ones. The buffers are kept from one execution to the next.
#[derive(Clone, Debug, Default)]
pub struct Batch {
    width: usize,
    rows: usize,
    cells: Vec<Place>,
    bytes: Vec<u8>,
    long: Vec<Vec<u8>>,
    /// The size of the long values.
    long_bytes: usize,
}

impl Batch {
    /// Forgets the rows. Buffers that held a large result are given back.
    pub fn clear(&mut self) {
        self.width = 0;
        self.rows = 0;
        self.cells.clear();
        self.bytes.clear();
        self.long.clear();
        self.long_bytes = 0;
        if self.cells.capacity() > KEPT_CELLS {
            self.cells.shrink_to(KEPT_CELLS);
        }
        if self.bytes.capacity() > KEPT_BYTES {
            self.bytes.shrink_to(KEPT_BYTES);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    pub fn len(&self) -> usize {
        self.rows
    }

    pub(crate) fn is_full(&self) -> bool {
        self.text_bytes() >= FULL
    }

    fn text_bytes(&self) -> usize {
        self.bytes.len() + self.long_bytes
    }

    pub(crate) fn start_row(&mut self, width: usize) {
        if self.rows == 1 {
            // Mostly a list follows, whose rows are about as long.
            self.cells.reserve(MORE_ROWS * width);
            self.bytes
                .reserve((MORE_ROWS * self.bytes.len()).min(KEPT_BYTES));
        }
        self.width = width;
        self.rows += 1;
    }

    pub(crate) fn push(&mut self, value: ValueRef<'_>) {
        let cell = self.place(match value {
            ValueRef::Null => CellRef::Null,
            ValueRef::Integer(value) => CellRef::Integer(value),
            ValueRef::Real(value) => CellRef::Real(value),
            ValueRef::Text(value) => CellRef::Text(value),
            ValueRef::Blob(value) => CellRef::Blob(value),
        });
        self.cells.push(cell);
    }

    /// Copies the bytes of a value.
    fn place(&mut self, value: CellRef<'_>) -> Place {
        let mut copy = |bytes: &[u8]| {
            let start = self.bytes.len() as u32;
            self.bytes.extend_from_slice(bytes);
            (start, bytes.len() as u32)
        };
        match value {
            CellRef::Text(bytes) | CellRef::Blob(bytes) if bytes.len() >= LONG => {
                let index = self.long.len() as u32;
                self.long.push(bytes.to_vec());
                self.long_bytes += bytes.len();
                Place::Long {
                    index,
                    blob: matches!(value, CellRef::Blob(_)),
                }
            }
            CellRef::Null => Place::Null,
            CellRef::Integer(value) => Place::Integer(value),
            CellRef::Real(value) => Place::Real(value),
            CellRef::Text(value) => {
                let (start, length) = copy(value);
                Place::Text { start, length }
            }
            CellRef::Blob(value) => {
                let (start, length) = copy(value);
                Place::Blob { start, length }
            }
        }
    }

    /// The bytes that the values take in the database, about.
    pub(crate) fn size(&self) -> usize {
        self.text_bytes() + 8 * self.cells.len()
    }

    /// The cells of one row. A row that is not there has none.
    pub fn row(&self, row: usize) -> Row<'_> {
        let start = row * self.width;
        let cells = self.cells.get(start..start + self.width);
        Row {
            batch: self,
            cells: cells.unwrap_or_default().iter(),
        }
    }

    /// The cells of one row, of which the long ones leave the batch.
    pub fn take_row(&mut self, row: usize) -> TakenRow<'_> {
        let start = row * self.width;
        let cells = self.cells.get(start..start + self.width);
        TakenRow {
            cells: cells.unwrap_or_default().iter(),
            bytes: &self.bytes,
            long: &mut self.long,
        }
    }

    /// Every cell, row after row.
    pub fn cells(&self) -> impl ExactSizeIterator<Item = CellRef<'_>> {
        self.cells.iter().map(|cell| self.read(*cell))
    }

    pub(crate) fn owned_rows(&self) -> Vec<Vec<Cell>> {
        (0..self.len())
            .map(|row| self.row(row).map(CellRef::to_cell).collect())
            .collect()
    }

    #[inline]
    fn read(&self, cell: Place) -> CellRef<'_> {
        cell.read(&self.bytes, &self.long)
    }
}

impl Place {
    #[inline]
    fn read<'a>(self, bytes: &'a [u8], long: &'a [Vec<u8>]) -> CellRef<'a> {
        let slice = |start: u32, length: u32| {
            let start = start as usize;
            bytes
                .get(start..start + length as usize)
                .unwrap_or_default()
        };
        match self {
            Self::Unset | Self::Null => CellRef::Null,
            Self::Integer(value) => CellRef::Integer(value),
            Self::Real(value) => CellRef::Real(value),
            Self::Text { start, length } => CellRef::Text(slice(start, length)),
            Self::Blob { start, length } => CellRef::Blob(slice(start, length)),
            Self::Long { index, blob } => {
                let value = long.get(index as usize).map_or(&[][..], Vec::as_slice);
                if blob {
                    CellRef::Blob(value)
                } else {
                    CellRef::Text(value)
                }
            }
        }
    }
}

/// A value of a row that is read once.
pub enum Taken<'a> {
    Cell(CellRef<'a>),
    /// A text or blob that needs no other copy.
    Long(Vec<u8>),
}

/// See [`Batch::take_row`].
pub struct TakenRow<'a> {
    cells: std::slice::Iter<'a, Place>,
    bytes: &'a [u8],
    long: &'a mut [Vec<u8>],
}

impl<'a> Iterator for TakenRow<'a> {
    type Item = Taken<'a>;

    #[inline]
    fn next(&mut self) -> Option<Taken<'a>> {
        let cell = *self.cells.next()?;
        Some(match cell {
            Place::Long { index, .. } => Taken::Long(
                self.long
                    .get_mut(index as usize)
                    .map(std::mem::take)
                    .unwrap_or_default(),
            ),
            cell => Taken::Cell(cell.read(self.bytes, &[])),
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.cells.size_hint()
    }
}

impl ExactSizeIterator for TakenRow<'_> {}

/// One row of a batch.
#[derive(Clone, Debug)]
pub struct Row<'a> {
    batch: &'a Batch,
    cells: std::slice::Iter<'a, Place>,
}

impl<'a> Iterator for Row<'a> {
    type Item = CellRef<'a>;

    #[inline]
    fn next(&mut self) -> Option<CellRef<'a>> {
        self.cells.next().map(|cell| self.batch.read(*cell))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.cells.size_hint()
    }
}

impl ExactSizeIterator for Row<'_> {}

/// The values that an execution gives to parameters. The other parameters
/// keep theirs.
#[derive(Debug, Default)]
pub struct Values {
    batch: Batch,
    given: bool,
    /// Whether they have no place in a batch. SQLite takes no value of more
    /// than a gigabyte.
    too_big: bool,
}

impl Values {
    /// For so many parameters, in the buffers of an old batch.
    pub(crate) fn new(count: usize, mut batch: Batch) -> Self {
        batch.clear();
        batch.width = count;
        batch.rows = usize::from(count != 0);
        batch.cells.resize(count, Place::Unset);
        Self {
            batch,
            given: false,
            too_big: false,
        }
    }

    /// Sets the value of a parameter, counted from 0.
    pub fn set(&mut self, index: usize, value: CellRef<'_>) -> Result<(), Error> {
        if index >= self.batch.cells.len() {
            return Err(Error::out_of_range());
        }
        self.given = true;
        self.put(index, value);
        Ok(())
    }

    fn put(&mut self, index: usize, value: CellRef<'_>) {
        if let CellRef::Text(bytes) | CellRef::Blob(bytes) = value
            && u32::try_from(self.batch.text_bytes() + bytes.len()).is_err()
        {
            self.too_big = true;
            return;
        }
        self.batch.cells[index] = self.batch.place(value);
    }

    /// Whether no value was set.
    pub(crate) fn is_empty(&self) -> bool {
        !self.given
    }

    /// All values, with those that were not set from `old`.
    pub(crate) fn over(mut self, old: &Batch) -> Result<Batch, Error> {
        for index in 0..self.batch.cells.len() {
            if matches!(self.batch.cells[index], Place::Unset) {
                let value = old
                    .cells
                    .get(index)
                    .map_or(CellRef::Null, |cell| old.read(*cell));
                self.put(index, value);
            }
        }
        if self.too_big {
            return Err(Error::too_big());
        }
        Ok(self.batch)
    }

    pub(crate) fn into_batch(self) -> Batch {
        self.batch
    }
}

#[derive(Clone, Debug)]
pub struct Column {
    pub name: Arc<str>,
    pub declared: Option<String>,
    pub table: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Description {
    pub columns: Arc<[Column]>,
    pub parameters: Vec<Option<String>>,
    pub readonly: bool,
    pub explain: i32,
}

impl Description {
    /// Of a text without a statement.
    pub(crate) fn empty() -> Self {
        Self {
            columns: Arc::new([]),
            parameters: Vec::new(),
            readonly: true,
            explain: 0,
        }
    }

    pub(crate) fn read(statement: &rusqlite::Statement<'_>) -> Self {
        Self {
            columns: read_columns(statement),
            parameters: (1..=statement.parameter_count())
                .map(|index| statement.parameter_name(index).map(str::to_owned))
                .collect(),
            readonly: statement.readonly(),
            explain: statement.is_explain(),
        }
    }
}

fn read_columns(statement: &rusqlite::Statement<'_>) -> Arc<[Column]> {
    statement
        .columns()
        .zip(statement.columns_with_metadata())
        .map(|(column, metadata)| Column {
            name: column.name().into(),
            declared: column.decl_type().map(str::to_owned),
            table: metadata.table_name().map(str::to_owned),
        })
        .collect::<Vec<_>>()
        .into()
}

#[derive(Debug)]
pub struct Execution {
    pub description: Arc<Description>,
    pub first: Option<Vec<Cell>>,
    pub changes: u64,
}

#[derive(Clone, Debug)]
pub struct Error {
    pub code: i32,
    pub message: String,
}

impl Error {
    /// What SQLite tells after it was asked to run no statement at all.
    pub fn no_statement() -> Self {
        Self {
            code: 0,
            message: "not an error".into(),
        }
    }

    /// SQLite's answer to a call at the wrong moment.
    pub fn misuse() -> Self {
        Self {
            code: SQLITE_MISUSE,
            message: "bad parameter or other API misuse".into(),
        }
    }

    pub fn out_of_range() -> Self {
        Self {
            code: SQLITE_RANGE,
            message: "column index out of range".into(),
        }
    }

    fn too_big() -> Self {
        Self {
            code: SQLITE_TOOBIG,
            message: "string or blob too big".into(),
        }
    }

    pub(crate) fn interrupted() -> Self {
        Self {
            code: SQLITE_INTERRUPT,
            message: "interrupted".into(),
        }
    }

    /// The code without the detail that SQLite adds in its higher bits.
    pub(crate) fn primary(&self) -> i32 {
        self.code & 0xff
    }

    pub fn closed() -> Self {
        Self {
            code: SQLITE_MISUSE,
            message: "database connection is closed".into(),
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        match error {
            rusqlite::Error::SqliteFailure(code, message) => Self {
                code: code.extended_code.get(),
                message: message.unwrap_or_else(|| code.to_string()),
            },
            rusqlite::Error::SqlInputError { error, msg, .. } => Self {
                code: error.extended_code.get(),
                message: msg,
            },
            rusqlite::Error::InvalidParameterName(_)
            | rusqlite::Error::InvalidParameterCount(..) => Self::out_of_range(),
            other => Self {
                code: SQLITE_ERROR,
                message: other.to_string(),
            },
        }
    }
}
