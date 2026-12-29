//! Parameters go to MySQL and cells come back: `execute([42])` sends `42` as
//! an integer, and a column `INT` gives one.

use std::io;

use phera_extension_api::Value;
use smallvec::SmallVec;

use super::Quoting;
use super::columns::{MysqlColumn, flag, kind, mysql};
use super::wire::{Format, Reader, malformed, push_text};
use crate::drivers::{Column, RowBuffer};
use crate::parameters::BoundValue;

/// The value for a `?`.
#[derive(Clone, Debug, PartialEq)]
pub enum Parameter<B = Vec<u8>> {
    Null,
    Int(i64),
    Double(f64),
    Bytes(B),
}

pub(super) fn parameter(value: &BoundValue) -> Parameter<&[u8]> {
    match value {
        BoundValue::Null => Parameter::Null,
        BoundValue::Int(value) => Parameter::Int(*value),
        BoundValue::Double(value) => Parameter::Double(*value),
        BoundValue::Bool(value) => Parameter::Int(i64::from(*value)),
        BoundValue::String(value) | BoundValue::Blob(value) => Parameter::Bytes(value),
    }
}

impl<B: AsRef<[u8]>> Parameter<B> {
    fn kind(&self) -> u8 {
        match self {
            Self::Null => kind::NULL,
            Self::Int(_) => kind::LONGLONG,
            Self::Double(_) => kind::DOUBLE,
            Self::Bytes(_) => kind::VAR_STRING,
        }
    }

    /// The value in SQL text, `'O\'Reilly'`.
    pub fn literal(&self, quoting: Quoting) -> Vec<u8> {
        match self {
            Self::Null => "NULL".into(),
            Self::Int(value) => value.to_string().into(),
            Self::Double(value) => value.to_string().into(),
            Self::Bytes(bytes) => quoting.quote(bytes.as_ref()),
        }
    }
}

/// Which are NULL, the types, and the values of the others.
pub(super) fn push_parameters<B: AsRef<[u8]>>(values: &[Parameter<B>], out: &mut Vec<u8>) {
    out.extend(values.chunks(8).map(|chunk| {
        let nulls = chunk.iter().enumerate();
        nulls.fold(0, |byte, (bit, value)| {
            byte | u8::from(matches!(value, Parameter::Null)) << bit
        })
    }));
    out.push(1);
    out.extend(values.iter().flat_map(|value| [value.kind(), 0]));
    for value in values {
        match value {
            Parameter::Null => {}
            Parameter::Int(value) => out.extend_from_slice(&value.to_le_bytes()),
            Parameter::Double(value) => out.extend_from_slice(&value.to_le_bytes()),
            Parameter::Bytes(bytes) => push_text(out, bytes.as_ref()),
        }
    }
}

/// How the bytes of a cell become a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    /// As they are, after their length.
    Bytes,
    /// `-12`, `0.5` and the bits of `b'101'`, after their length.
    Integer,
    Double,
    Bits,
    /// `b'101'` as the text `5`.
    BitsText,
    Null,
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
    /// An unsigned number of so many bytes that becomes text of at least this
    /// width: `INT(6) ZEROFILL` and `YEAR`.
    Filled {
        bytes: u8,
        width: u8,
    },
    Date,
    DateTime,
    Time,
}

#[derive(Clone, Copy)]
struct Cell {
    read: Read,
    decimals: u8,
}

impl Cell {
    /// Without `native`, numbers in the text protocol stay text.
    fn new(column: Option<&MysqlColumn>, format: Format, native: bool) -> Self {
        let Some(column) = column else {
            let read = Read::Bytes;
            return Self { read, decimals: 0 };
        };
        Self {
            read: match format {
                Format::Text => Self::text(column, native),
                Format::Binary => Self::binary(column),
            },
            decimals: column.decimals,
        }
    }

    fn text(column: &MysqlColumn, native: bool) -> Read {
        match column.kind {
            kind::BIT if native => Read::Bits,
            kind::BIT => Read::BitsText,
            _ if !native => Read::Bytes,
            kind::FLOAT | kind::DOUBLE => Read::Double,
            _ if column.integer_size() > 0 && !column.has(flag::ZEROFILL) => Read::Integer,
            _ => Read::Bytes,
        }
    }

    fn binary(column: &MysqlColumn) -> Read {
        if column.has(flag::ZEROFILL) && column.integer_size() > 0 {
            return Read::Filled {
                bytes: column.integer_size(),
                width: u8::try_from(column.length).unwrap_or(u8::MAX),
            };
        }
        match (column.kind, column.has(flag::UNSIGNED)) {
            (kind::TINY, false) => Read::I8,
            (kind::TINY, true) => Read::U8,
            (kind::SHORT | kind::YEAR, false) => Read::I16,
            (kind::SHORT | kind::YEAR, true) => Read::U16,
            (kind::LONG | kind::INT24, false) => Read::I32,
            (kind::LONG | kind::INT24, true) => Read::U32,
            (kind::LONGLONG, false) => Read::I64,
            (kind::LONGLONG, true) => Read::U64,
            (kind::FLOAT, _) => Read::F32,
            (kind::DOUBLE, _) => Read::F64,
            (kind::DATE, _) => Read::Date,
            (kind::DATETIME | kind::TIMESTAMP, _) => Read::DateTime,
            (kind::TIME, _) => Read::Time,
            (kind::BIT, _) => Read::Bits,
            (kind::NULL, _) => Read::Null,
            _ => Read::Bytes,
        }
    }

    fn skip(self, read: &mut Reader<'_>) -> io::Result<()> {
        match self.read {
            Read::Bytes | Read::Integer | Read::Double | Read::Bits | Read::BitsText => {
                read.text().map(|_| ())
            }
            _ => self.value(read).map(|_| ()),
        }
    }

    #[inline]
    fn value(self, read: &mut Reader<'_>) -> io::Result<Value> {
        Ok(match self.read {
            Read::Bytes => Value::from(read.text()?),
            Read::Integer => integer(read.text()?),
            Read::Double => double(read.text()?),
            Read::Bits => unsigned(bits(read.text()?)),
            Read::BitsText => Value::from(bits(read.text()?).to_string()),
            Read::Null => Value::Null,
            Read::I8 => Value::Int(i8::from_le_bytes(read.array()?).into()),
            Read::U8 => Value::Int(read.u8()?.into()),
            Read::I16 => Value::Int(i16::from_le_bytes(read.array()?).into()),
            Read::U16 => Value::Int(read.u16()?.into()),
            Read::I32 => Value::Int(i32::from_le_bytes(read.array()?).into()),
            Read::U32 => Value::Int(read.u32()?.into()),
            Read::I64 => Value::Int(i64::from_le_bytes(read.array()?)),
            Read::U64 => unsigned(read.u64()?),
            Read::F32 => Value::Float(float(f32::from_le_bytes(read.array()?), self.decimals)),
            Read::F64 => Value::Float(f64::from_le_bytes(read.array()?)),
            Read::Filled { bytes, width } => {
                let bytes = read.bytes(usize::from(bytes))?.iter().rev();
                let number = bytes.fold(0, |number, &byte| number << 8 | u64::from(byte));
                let width = usize::from(width);
                Value::from(format!("{number:0width$}"))
            }
            Read::Date => date(read, None)?,
            Read::DateTime => date(read, Some(self.decimals))?,
            Read::Time => time(read, self.decimals)?,
        })
    }
}

/// Turns the rows of one result into PHP values.
#[derive(Clone)]
pub(super) struct Decoder {
    cells: SmallVec<[Cell; 16]>,
    format: Format,
}

impl Default for Decoder {
    fn default() -> Self {
        Self::new(&[], Format::Text, false)
    }
}

impl Decoder {
    pub(super) fn new(columns: &[Column], format: Format, native: bool) -> Self {
        let cell = |column| Cell::new(mysql(column), format, native);
        Self {
            cells: columns.iter().map(cell).collect(),
            format,
        }
    }

    pub(super) fn is_binary(&self) -> bool {
        self.format == Format::Binary
    }

    /// A whole row at once, for a result that keeps values.
    pub(super) fn row(&self, row: &[u8], values: &mut RowBuffer) -> io::Result<()> {
        let mut read = Reader::new(row);
        if self.format == Format::Text {
            let mut cell = |cell: &Cell| {
                if read.null() {
                    return Ok(Value::Null);
                }
                cell.value(&mut read)
            };
            return values.try_push(self.cells.iter().map(&mut cell));
        }
        read.u8()?;
        // The first two bits are not used.
        let nulls = read.bytes((self.cells.len() + 9) / 8)?;
        let mut cell = |(i, cell): (usize, &Cell)| {
            if nulls[(i + 2) / 8] & 1 << ((i + 2) % 8) != 0 {
                return Ok(Value::Null);
            }
            cell.value(&mut read)
        };
        values.try_push(self.cells.iter().enumerate().map(&mut cell))
    }

    #[inline]
    pub(super) fn cells<'a>(&'a self, row: &'a [u8]) -> Cells<'a> {
        let mut cells = Cells {
            read: Reader::new(row),
            cells: self.cells.iter(),
            nulls: &[],
            number: 0,
            malformed: false,
        };
        if self.format == Format::Binary {
            let head = cells.read.bytes(1 + (self.cells.len() + 9) / 8);
            match head {
                Ok(head) => cells.nulls = &head[1..],
                Err(_) => cells.stop(),
            }
        }
        cells
    }
}

/// The values of one row. They end early when the row is malformed.
pub struct Cells<'a> {
    read: Reader<'a>,
    cells: std::slice::Iter<'a, Cell>,
    /// A bit for each cell of a binary row, after two that are not used. In a
    /// text row a NULL has no length.
    nulls: &'a [u8],
    number: usize,
    malformed: bool,
}

impl Cells<'_> {
    #[cold]
    fn stop(&mut self) {
        self.cells = [].iter();
        self.malformed = true;
    }

    #[inline]
    fn null(&mut self) -> bool {
        if self.nulls.is_empty() {
            return self.read.null();
        }
        let bit = self.number + 2;
        self.number += 1;
        self.nulls[bit / 8] & 1 << (bit % 8) != 0
    }

    /// Lengths exposed by mysqli for the remaining cells. Plain strings
    /// retain their packet length, including embedded NULs. Converted
    /// columns can instead produce numbers or a different string (BIT).
    pub fn lengths(&mut self) -> impl Iterator<Item = usize> + '_ {
        std::iter::from_fn(|| {
            let cell = self.cells.next()?;
            if self.null() {
                return Some(0);
            }
            let length = match cell.read {
                Read::Bytes => self.read.text().map(<[u8]>::len),
                _ => cell
                    .value(&mut self.read)
                    .map(|value| value.as_str_bytes().map_or(0, <[u8]>::len)),
            };
            match length {
                Ok(length) => Some(length),
                Err(_) => {
                    self.stop();
                    None
                }
            }
        })
    }

    /// Goes past a cell without making its value.
    fn pass(&mut self) {
        let Some(cell) = self.cells.next() else {
            return;
        };
        if !self.null() && cell.skip(&mut self.read).is_err() {
            self.stop();
        }
    }

    /// Whether the cells that are left are in the row too.
    #[inline]
    pub(super) fn fit(mut self) -> bool {
        while !self.cells.as_slice().is_empty() {
            self.pass();
        }
        !self.malformed
    }
}

impl Iterator for Cells<'_> {
    type Item = Value;

    #[inline(always)]
    fn next(&mut self) -> Option<Value> {
        let cell = self.cells.next()?;
        if self.null() {
            return Some(Value::Null);
        }
        match cell.value(&mut self.read) {
            Ok(value) => Some(value),
            Err(_) => {
                self.stop();
                None
            }
        }
    }

    fn nth(&mut self, number: usize) -> Option<Value> {
        for _ in 0..number {
            self.pass();
        }
        self.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.cells.len()))
    }
}

/// `-12`. What does not fit stays text: `18446744073709551615`.
#[inline]
fn integer(text: &[u8]) -> Value {
    let digits = text.strip_prefix(b"-").unwrap_or(text);
    // Eighteen digits always fit.
    if (1..=18).contains(&digits.len()) && digits.iter().all(u8::is_ascii_digit) {
        let number = digits
            .iter()
            .fold(0, |number, digit| number * 10 + i64::from(digit - b'0'));
        return Value::Int(if digits.len() == text.len() {
            number
        } else {
            -number
        });
    }
    std::str::from_utf8(text)
        .ok()
        .and_then(|text| text.parse().ok())
        .map_or_else(|| Value::from(text), Value::Int)
}

fn double(text: &[u8]) -> Value {
    std::str::from_utf8(text)
        .ok()
        .and_then(|text| text.parse().ok())
        .map_or_else(|| Value::from(text), Value::Float)
}

fn bits(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0, |value, byte| value << 8 | u64::from(*byte))
}

fn unsigned(value: u64) -> Value {
    i64::try_from(value).map_or_else(|_| Value::from(value.to_string()), Value::Int)
}

/// `2024-05-01`, and with a time `2024-05-01 12:30:00.25`. The server leaves
/// out what is zero at the end.
fn date(read: &mut Reader<'_>, decimals: Option<u8>) -> io::Result<Value> {
    let length = read.u8()?;
    if !matches!(length, 0 | 4 | 7 | 11) {
        return Err(malformed());
    }
    let (mut year, mut month, mut day) = (0, 0, 0);
    if length >= 4 {
        year = read.u16()?;
        [month, day] = read.array()?;
    }
    let [hour, minute, second] = if length >= 7 { read.array()? } else { [0; 3] };
    let micros = if length >= 11 { read.u32()? } else { 0 };
    let mut text = Text::new();
    text.digits(year.into(), 4);
    text.push(b'-');
    text.digits(month.into(), 2);
    text.push(b'-');
    text.digits(day.into(), 2);
    if let Some(decimals) = decimals {
        text.push(b' ');
        text.clock(hour.into(), minute, second);
        text.fraction(micros, decimals);
    }
    Ok(Value::from(text.as_bytes()))
}

/// `-838:59:59`
fn time(read: &mut Reader<'_>, decimals: u8) -> io::Result<Value> {
    let length = read.u8()?;
    if !matches!(length, 0 | 8 | 12) {
        return Err(malformed());
    }
    let mut negative = false;
    let (mut hours, mut minute, mut second) = (0, 0, 0);
    if length >= 8 {
        negative = read.u8()? != 0;
        let days = read.u32()?;
        let clock: [u8; 3] = read.array()?;
        hours = u64::from(days) * 24 + u64::from(clock[0]);
        [minute, second] = [clock[1], clock[2]];
    }
    let micros = if length >= 12 { read.u32()? } else { 0 };
    let mut text = Text::new();
    if negative {
        text.push(b'-');
    }
    text.clock(hours, minute, second);
    text.fraction(micros, decimals);
    Ok(Value::from(text.as_bytes()))
}

/// Room for the longest date or time.
struct Text {
    bytes: [u8; 40],
    length: usize,
}

impl Text {
    fn new() -> Self {
        Self {
            bytes: [0; 40],
            length: 0,
        }
    }

    fn push(&mut self, byte: u8) {
        self.bytes[self.length] = byte;
        self.length += 1;
    }

    /// The number in at least `width` digits.
    fn digits(&mut self, mut number: u64, width: usize) {
        let mut digits = [b'0'; 20];
        let mut start = digits.len();
        while number > 0 {
            start -= 1;
            digits[start] = b'0' + (number % 10) as u8;
            number /= 10;
        }
        let start = start.min(digits.len() - width);
        let end = self.length + digits.len() - start;
        self.bytes[self.length..end].copy_from_slice(&digits[start..]);
        self.length = end;
    }

    fn clock(&mut self, hours: u64, minute: u8, second: u8) {
        self.digits(hours, 2);
        self.push(b':');
        self.digits(minute.into(), 2);
        self.push(b':');
        self.digits(second.into(), 2);
    }

    fn fraction(&mut self, micros: u32, decimals: u8) {
        if !(1..=6).contains(&decimals) {
            return;
        }
        self.push(b'.');
        let start = self.length;
        self.digits(micros.into(), 6);
        self.length = start + usize::from(decimals);
    }

    fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.length]
    }
}

/// PHP widens a FLOAT through decimal text, with six digits that count for a
/// column without a number of decimals: `0.1` and not `0.10000000149011612`.
fn float(value: f32, decimals: u8) -> f64 {
    let value = f64::from(value);
    let text = if decimals < 31 {
        format!("{value:.precision$}", precision = usize::from(decimals))
    } else {
        format!("{value:.5e}")
    };
    text.parse().unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_that_does_not_fit_stays_text() {
        for (text, value) in [
            ("0", Value::Int(0)),
            ("-12", Value::Int(-12)),
            ("00042", Value::Int(42)),
            ("999999999999999999", Value::Int(999_999_999_999_999_999)),
            ("9223372036854775807", Value::Int(i64::MAX)),
            ("-9223372036854775808", Value::Int(i64::MIN)),
            ("9223372036854775808", Value::from("9223372036854775808")),
            ("", Value::from("")),
            ("-", Value::from("-")),
        ] {
            assert_eq!(integer(text.as_bytes()), value, "{text}");
        }
    }

    #[test]
    fn dates_come_back_in_every_length() -> io::Result<()> {
        let date = |bytes: &[u8], decimals| date(&mut Reader::new(bytes), decimals);
        let time = |bytes: &[u8], decimals| time(&mut Reader::new(bytes), decimals);
        assert_eq!(date(&[0], None)?, Value::from("0000-00-00"));
        assert_eq!(date(&[0], Some(0))?, Value::from("0000-00-00 00:00:00"));
        assert_eq!(
            date(&[4, 0xe8, 7, 5, 1], Some(3))?,
            Value::from("2024-05-01 00:00:00.000")
        );
        assert_eq!(
            date(&[11, 0xe8, 7, 5, 1, 12, 30, 9, 0x90, 0xd0, 3, 0], Some(2))?,
            Value::from("2024-05-01 12:30:09.25")
        );
        assert_eq!(time(&[0], 0)?, Value::from("00:00:00"));
        assert_eq!(
            time(&[8, 1, 34, 0, 0, 0, 22, 59, 59], 0)?,
            Value::from("-838:59:59")
        );
        // The largest that a server could make up has room too.
        let far = [12, 1, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
        assert!(time(&far, 6).is_ok());
        assert!(
            date(
                &[11, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255],
                Some(6)
            )
            .is_ok()
        );
        assert!(date(&[5, 0, 0, 0, 0, 0], None).is_err());
        assert!(date(&[7, 0, 0], None).is_err());
        Ok(())
    }

    #[test]
    fn parameters_have_their_nulls_types_and_values() {
        let mut out = Vec::new();
        let mut values = vec![Parameter::Null; 9];
        values[0] = Parameter::Int(-2);
        values[1] = Parameter::Bytes(&b"ab"[..]);
        values[8] = Parameter::Double(1.0);
        push_parameters(&values, &mut out);
        let mut expected = vec![0b1111_1100, 0, 1, 8, 0, 253, 0];
        expected.extend([6, 0].repeat(6));
        expected.extend([5, 0]);
        expected.extend((-2_i64).to_le_bytes());
        expected.extend(b"\x02ab");
        expected.extend(1_f64.to_le_bytes());
        assert_eq!(out, expected);
    }
}
