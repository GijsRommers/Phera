//! The columns of a MySQL result, as `mysqli_fetch_field()` and
//! `getColumnMeta()` report them.

use std::io;
use std::sync::Arc;

use super::wire::{Reader, malformed};
use crate::drivers::Column;
use crate::metadata::Metadata;

pub type Columns = Arc<[Column]>;

/// The types that a column can have.
pub mod kind {
    pub const DECIMAL: u8 = 0;
    pub const TINY: u8 = 1;
    pub const SHORT: u8 = 2;
    pub const LONG: u8 = 3;
    pub const FLOAT: u8 = 4;
    pub const DOUBLE: u8 = 5;
    pub const NULL: u8 = 6;
    pub const TIMESTAMP: u8 = 7;
    pub const LONGLONG: u8 = 8;
    pub const INT24: u8 = 9;
    pub const DATE: u8 = 10;
    pub const TIME: u8 = 11;
    pub const DATETIME: u8 = 12;
    pub const YEAR: u8 = 13;
    pub const BIT: u8 = 16;
    pub const NEWDECIMAL: u8 = 246;
    pub const VAR_STRING: u8 = 253;
}

/// What a column can be beside its type.
pub mod flag {
    pub const NOT_NULL: u16 = 1;
    pub const PRIMARY_KEY: u16 = 2;
    pub const UNIQUE_KEY: u16 = 4;
    pub const MULTIPLE_KEY: u16 = 8;
    pub const BLOB: u16 = 16;
    pub const UNSIGNED: u16 = 32;
    pub const ZEROFILL: u16 = 64;
    pub const NUMBER: u16 = 32768;
}

/// The description of a column. Its texts stay in the packets of the server,
/// which all columns of the result share: few programs read them.
#[derive(Clone, Debug)]
pub struct MysqlColumn {
    definitions: Arc<[u8]>,
    start: u32,
    end: u32,
    pub length: u32,
    pub charset: u16,
    pub flags: u16,
    /// One of [`kind`].
    pub kind: u8,
    pub decimals: u8,
}

/// The texts of a definition, by their position in it.
#[derive(Clone, Copy)]
enum Text {
    Schema = 1,
    Table = 2,
    OriginalTable = 3,
    Name = 4,
    OriginalName = 5,
}

impl MysqlColumn {
    pub fn has(&self, flag: u16) -> bool {
        self.flags & flag != 0
    }

    /// The bytes of a whole number in a binary row, 0 for other types.
    pub(super) fn integer_size(&self) -> u8 {
        match self.kind {
            kind::TINY => 1,
            kind::SHORT | kind::YEAR => 2,
            kind::INT24 | kind::LONG => 4,
            kind::LONGLONG => 8,
            _ => 0,
        }
    }

    /// The column and its name.
    fn parse(definitions: &Arc<[u8]>, start: u32, end: u32) -> io::Result<(Self, &[u8])> {
        let content = &definitions[start as usize..end as usize];
        let mut read = Reader::new(content);
        for _ in 0..Text::Name as usize {
            read.text()?;
        }
        let name = read.text()?;
        let _original_name = read.text()?;
        // The length of what follows, which has always been the same.
        read.number()?;
        let column = Self {
            charset: read.u16()?,
            length: read.u32()?,
            kind: read.u8()?,
            flags: read.u16()?,
            decimals: read.u8()?,
            definitions: definitions.clone(),
            start,
            end,
        };
        Ok((column, name))
    }

    fn definition(&self) -> &[u8] {
        &self.definitions[self.start as usize..self.end as usize]
    }

    fn text(&self, text: Text) -> &[u8] {
        let mut read = Reader::new(self.definition());
        for _ in 0..text as usize {
            let _ = read.text();
        }
        read.text().unwrap_or_default()
    }

    pub fn schema(&self) -> &[u8] {
        self.text(Text::Schema)
    }

    pub fn table(&self) -> &[u8] {
        self.text(Text::Table)
    }

    pub fn original_table(&self) -> &[u8] {
        self.text(Text::OriginalTable)
    }

    pub fn name(&self) -> &[u8] {
        self.text(Text::Name)
    }

    pub fn original_name(&self) -> &[u8] {
        self.text(Text::OriginalName)
    }

    /// `VAR_STRING`, or `None` for a type that this client does not know.
    pub fn type_name(&self) -> Option<&'static str> {
        Some(match self.kind {
            kind::DECIMAL => "DECIMAL",
            kind::TINY => "TINY",
            kind::SHORT => "SHORT",
            kind::LONG => "LONG",
            kind::FLOAT => "FLOAT",
            kind::DOUBLE => "DOUBLE",
            kind::NULL => "NULL",
            kind::TIMESTAMP => "TIMESTAMP",
            kind::LONGLONG => "LONGLONG",
            kind::INT24 => "INT24",
            kind::DATE => "DATE",
            kind::TIME => "TIME",
            kind::DATETIME => "DATETIME",
            kind::YEAR => "YEAR",
            14 => "NEWDATE",
            15 => "VARCHAR",
            kind::BIT => "BIT",
            242 => "VECTOR",
            245 => "JSON",
            kind::NEWDECIMAL => "NEWDECIMAL",
            247 => "ENUM",
            248 => "SET",
            249 => "TINY_BLOB",
            250 => "MEDIUM_BLOB",
            251 => "LONG_BLOB",
            252 => "BLOB",
            kind::VAR_STRING => "VAR_STRING",
            254 => "STRING",
            255 => "GEOMETRY",
            _ => return None,
        })
    }
}

/// Whether text for a parameter of this type is read as a number.
pub(super) fn is_number(kind: u8) -> bool {
    matches!(
        kind,
        kind::TINY
            | kind::SHORT
            | kind::LONG
            | kind::FLOAT
            | kind::DOUBLE
            | kind::LONGLONG
            | kind::INT24
            | kind::YEAR
            | kind::DECIMAL
            | kind::NEWDECIMAL
    )
}

pub(super) fn types(columns: &[Column]) -> Arc<[u8]> {
    columns
        .iter()
        .map(|column| mysql(column).map_or(kind::NULL, |column| column.kind))
        .collect()
}

#[inline]
pub(super) fn mysql(column: &Column) -> Option<&MysqlColumn> {
    match &column.metadata {
        Metadata::Mysql(column) => Some(column),
        _ => None,
    }
}

/// What a MySQL server allows, so that a broken count reserves no more.
const MAX_COLUMNS: usize = 4096;

/// Puts the definitions of a result together. A statement that runs again
/// has the same ones most of the time, and then keeps its columns.
pub(super) struct Definitions<'a> {
    count: usize,
    known: Option<&'a Columns>,
    /// How many are the same as the known ones.
    same: usize,
    bytes: Vec<u8>,
    ends: Vec<u32>,
}

impl<'a> Definitions<'a> {
    pub(super) fn new(count: usize, known: Option<&'a Columns>) -> Self {
        Self {
            count,
            known: known.filter(|known| known.len() == count),
            same: 0,
            bytes: Vec::new(),
            ends: Vec::new(),
        }
    }

    pub(super) fn push(&mut self, definition: &[u8]) -> io::Result<()> {
        if let Some(known) = self.known {
            let column = known.get(self.same).and_then(mysql);
            if column.is_some_and(|column| column.definition() == definition) {
                self.same += 1;
                return Ok(());
            }
            self.known = None;
            for column in known[..self.same].iter().filter_map(mysql) {
                self.append(column.definition())?;
            }
        }
        self.append(definition)
    }

    fn append(&mut self, definition: &[u8]) -> io::Result<()> {
        if self.ends.is_empty() {
            // Most definitions have fewer than 64 bytes.
            let count = self.count.min(MAX_COLUMNS);
            self.ends.reserve_exact(count);
            self.bytes.reserve(count * 64);
        }
        self.bytes.extend_from_slice(definition);
        let end = u32::try_from(self.bytes.len()).map_err(|_| malformed())?;
        self.ends.push(end);
        Ok(())
    }

    pub(super) fn finish(self) -> io::Result<Columns> {
        if let Some(known) = self.known {
            return Ok(known.clone());
        }
        let definitions: Arc<[u8]> = Arc::from(self.bytes);
        let mut start = 0;
        self.ends
            .iter()
            .map(|&end| {
                let (column, name) = MysqlColumn::parse(&definitions, start, end)?;
                start = end;
                Ok(Column {
                    name: match std::str::from_utf8(name) {
                        Ok(name) => name.into(),
                        Err(_) => String::from_utf8_lossy(name).into(),
                    },
                    metadata: Metadata::Mysql(column),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::wire::push_text;
    use super::*;

    fn definition(name: &str, kind: u8) -> Vec<u8> {
        let mut out = Vec::new();
        for text in ["def", "app", "o", "orders", name, "original"] {
            push_text(&mut out, text.as_bytes());
        }
        out.extend_from_slice(&[12, 45, 0, 11, 0, 0, 0, kind, 3, 0, 2, 0, 0]);
        out
    }

    fn read(definitions: &[Vec<u8>], known: Option<&Columns>) -> io::Result<Columns> {
        let mut columns = Definitions::new(definitions.len(), known);
        for definition in definitions {
            columns.push(definition)?;
        }
        columns.finish()
    }

    #[test]
    fn a_definition_is_read_when_it_is_asked_for() -> io::Result<()> {
        let columns = read(&[definition("id", 3), definition("naïve", 253)], None)?;
        let column = mysql(&columns[1]).expect("a column of MySQL");
        assert_eq!(&*columns[1].name, "naïve");
        assert_eq!(column.schema(), b"app");
        assert_eq!(column.table(), b"o");
        assert_eq!(column.original_table(), b"orders");
        assert_eq!(column.name(), "naïve".as_bytes());
        assert_eq!(column.original_name(), b"original");
        assert_eq!((column.length, column.charset), (11, 45));
        assert_eq!((column.flags, column.decimals), (3, 2));
        assert_eq!(column.type_name(), Some("VAR_STRING"));
        Ok(())
    }

    #[test]
    fn columns_are_kept_only_when_all_are_the_same() -> io::Result<()> {
        let old = [definition("a", 3), definition("b", 3), definition("c", 3)];
        let known = read(&old, None)?;
        assert!(Arc::ptr_eq(&read(&old, Some(&known))?, &known));
        for changed in 0..3 {
            let mut new = old.clone();
            new[changed] = definition("changed", 8);
            let columns = read(&new, Some(&known))?;
            let names: Vec<_> = columns.iter().map(|column| &*column.name).collect();
            let mut expected = ["a", "b", "c"];
            expected[changed] = "changed";
            assert_eq!(names, expected);
        }
        assert_eq!(read(&old[..2], Some(&known))?.len(), 2);
        assert!(read(&[vec![3, b'd', b'e', b'f', 200]], None).is_err());
        Ok(())
    }
}
