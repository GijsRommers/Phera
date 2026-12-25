//! The rows of a result as PostgreSQL sent them: the text of every cell in
//! one buffer. `pg_fetch_assoc($result)` makes strings of one row.

use std::io;

use super::super::wire::rows::Cells;

#[derive(Clone, Default)]
pub struct TextRows {
    text: Vec<u8>,
    /// Row after row.
    cells: Vec<Cell>,
    width: usize,
    /// A result without columns has rows too: `SELECT FROM users`.
    rows: usize,
}

#[derive(Clone, Copy)]
struct Cell {
    start: usize,
    /// [`NULL`] for SQL's `NULL`, which is not the empty string.
    length: u32,
}

/// PostgreSQL sends no cell longer than `i32::MAX`.
const NULL: u32 = u32::MAX;

/// One row of [`TextRows`].
#[derive(Clone, Copy)]
pub struct TextRow<'a> {
    text: &'a [u8],
    cells: &'a [Cell],
}

impl TextRows {
    pub(super) fn push(&mut self, row: &mut Cells<'_>) -> io::Result<()> {
        self.width = row.len();
        for _ in 0..self.width {
            let start = self.text.len();
            let length = match row.next()? {
                Some(bytes) => {
                    self.text.extend_from_slice(bytes);
                    bytes.len() as u32
                }
                None => NULL,
            };
            self.cells.push(Cell { start, length });
        }
        self.rows += 1;
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.rows
    }

    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    pub fn get(&self, row: usize) -> Option<TextRow<'_>> {
        if row >= self.rows {
            return None;
        }
        let start = row * self.width;
        Some(TextRow {
            text: &self.text,
            cells: self.cells.get(start..start + self.width)?,
        })
    }

    pub fn iter(&self) -> impl Iterator<Item = TextRow<'_>> {
        (0..self.rows).filter_map(|row| self.get(row))
    }

    /// The answer to a query for one value.
    pub fn first_cell(&self) -> Option<&[u8]> {
        self.get(0)?.get(0)
    }
}

impl<'a> TextRow<'a> {
    /// `None` for a `NULL`, and for a column that is not there.
    pub fn get(self, column: usize) -> Option<&'a [u8]> {
        self.cells.get(column).and_then(|cell| self.read(cell))
    }

    pub fn iter(self) -> impl ExactSizeIterator<Item = Option<&'a [u8]>> {
        self.cells.iter().map(move |cell| self.read(cell))
    }

    fn read(self, cell: &Cell) -> Option<&'a [u8]> {
        if cell.length == NULL {
            return None;
        }
        self.text.get(cell.start..)?.get(..cell.length as usize)
    }
}
