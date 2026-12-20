//! PHP format letters are byte-oriented: `date('Y\\Y', 0)` returns `1970Y`.
//! Unknown bytes pass through unchanged, including invalid UTF-8 and NUL.

use std::borrow::Cow;

use phera_extension_api::Value;

use crate::calendar::{Civil, leap, month_days};
use crate::zone::{Offset, Zone};

/// Date functions finish directly into a PHP string. Zone labels and
/// strftime append the same directives to an existing buffer.
pub(crate) trait FormatOutput: Sized {
    fn extend_from_slice(&mut self, bytes: &[u8]);

    fn push(&mut self, byte: u8);

    #[inline]
    fn calendar(&mut self, date: &DateFormat<'_>, letter: u8) {
        date.write_calendar(self, letter);
    }
}

/// Writes into the unused suffix of a fixed buffer. A long result is
/// rendered once more into a growable buffer. Formats already longer than
/// the scratch capacity go straight to that buffer.
struct Scratch<'a> {
    remaining: &'a mut [u8],
    overflow: bool,
}

impl FormatOutput for Scratch<'_> {
    // Short formats usually never ask for weekday or ISO week. Keep their
    // Gregorian divisions behind the directive. In the growable renderer,
    // LLVM can share those calculations across a long series of directives.
    #[inline(never)]
    fn calendar(&mut self, date: &DateFormat<'_>, letter: u8) {
        date.write_calendar(self, letter);
    }

    #[inline]
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        if let Some(out) = self.remaining.split_off_mut(..bytes.len()) {
            out.copy_from_slice(bytes);
        } else {
            self.overflow = true;
        }
    }

    #[inline]
    fn push(&mut self, byte: u8) {
        if let Some(out) = self.remaining.split_off_first_mut() {
            *out = byte;
        } else {
            self.overflow = true;
        }
    }
}

impl FormatOutput for Vec<u8> {
    #[inline]
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        Vec::extend_from_slice(self, bytes);
    }

    #[inline]
    fn push(&mut self, byte: u8) {
        Vec::push(self, byte);
    }
}

pub const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub struct DateFormat<'a> {
    pub civil: Civil,
    pub offset: Cow<'a, Offset>,
    // Fixed offsets generate their labels only for e, p and T.
    pub zone: Option<&'a str>,
    pub timestamp: i64,
    pub microsecond: u32,
    pub gmt: bool,
}

impl<'a> DateFormat<'a> {
    pub fn new(timestamp: i64, zone: &'a Zone, gmt: bool) -> Self {
        let (civil, mut offset) = zone.local(timestamp);
        if gmt {
            offset.abbreviation = "GMT".into();
        }
        Self {
            civil,
            offset: Cow::Owned(offset),
            zone: Some(zone.name()),
            timestamp,
            microsecond: 0,
            gmt,
        }
    }

    pub(crate) fn render_bounded<'b>(
        &self,
        format: &[u8],
        buffer: &'b mut [u8],
    ) -> Option<&'b [u8]> {
        let capacity = buffer.len();
        let mut scratch = Scratch {
            remaining: buffer,
            overflow: false,
        };
        self.render_into(format, &mut scratch);
        if scratch.overflow {
            return None;
        }
        let length = capacity - scratch.remaining.len();
        Some(&buffer[..length])
    }

    pub fn render(&self, format: &[u8]) -> Value {
        // A single two-digit field fits directly in the PHP string.
        let pair = match format {
            b"m" => Some(self.civil.month),
            b"d" => Some(self.civil.day),
            b"H" => Some(self.civil.hour),
            b"i" => Some(self.civil.minute),
            b"s" => Some(self.civil.second),
            _ => None,
        };
        if let Some(number) = pair {
            return Value::from_bytes(&digit_pair(number as u8));
        }
        const CAPACITY: usize = 64;
        if format.len() <= CAPACITY
            && let Some(bytes) = self.render_bounded(format, &mut [0; CAPACITY])
        {
            return Value::from_bytes(bytes);
        }
        let mut output = Vec::with_capacity(format.len().saturating_mul(2).saturating_add(16));
        self.render_into(format, &mut output);
        Value::from_vec(output)
    }

    pub(crate) fn render_into(&self, format: &[u8], output: &mut impl FormatOutput) {
        let mut bytes = format.iter();
        while let Some(&byte) = bytes.next() {
            if byte == b'\\' {
                output.push(bytes.next().copied().unwrap_or(0));
            } else {
                self.write_letter(output, byte);
            }
        }
    }

    fn write_letter(&self, output: &mut impl FormatOutput, letter: u8) {
        let c = self.civil;
        let month = || MONTHS[(c.month - 1) as usize].as_bytes();
        let twelve_hour = || (c.hour + 11) % 12 + 1;
        match letter {
            b'd' => two_digits(output, c.day as u8),
            b'j' => unsigned(output, c.day as u64, 0),
            b'D' | b'l' | b'w' | b'N' | b'z' | b'W' | b'o' | b'r' => {
                output.calendar(self, letter);
            }
            b'S' => output.extend_from_slice(match c.day {
                1 | 21 | 31 => b"st",
                2 | 22 => b"nd",
                3 | 23 => b"rd",
                _ => b"th",
            }),
            b'F' => output.extend_from_slice(month()),
            b'M' => output.extend_from_slice(&month()[..3]),
            b'm' => two_digits(output, c.month as u8),
            b'n' => unsigned(output, c.month as u64, 0),
            b't' => two_digits(output, month_days(c.year, c.month) as u8),
            // timelib explicitly narrows the year to a C int for this letter.
            b'L' => output.push(b'0' + u8::from(leap(i64::from(c.year as i32)))),
            b'y' => signed(output, c.year % 100, 2),
            b'Y' | b'X' | b'x' => write_year(output, c.year, letter),
            b'a' => output.extend_from_slice(if c.hour >= 12 { b"pm" } else { b"am" }),
            b'A' => output.extend_from_slice(if c.hour >= 12 { b"PM" } else { b"AM" }),
            b'B' => unsigned(output, self.beats() as u64, 3),
            b'g' => unsigned(output, twelve_hour() as u64, 0),
            b'h' => two_digits(output, twelve_hour() as u8),
            b'G' => unsigned(output, c.hour as u64, 0),
            b'H' => two_digits(output, c.hour as u8),
            b'i' => two_digits(output, c.minute as u8),
            b's' => two_digits(output, c.second as u8),
            b'u' if self.microsecond < 1_000_000 => {
                let fraction = self.microsecond;
                let [a, b] = digit_pair((fraction / 10_000) as u8);
                let [c, d] = digit_pair((fraction / 100 % 100) as u8);
                let [e, f] = digit_pair((fraction % 100) as u8);
                output.extend_from_slice(&[a, b, c, d, e, f]);
            }
            b'u' => unsigned(output, u64::from(self.microsecond), 6),
            b'v' if self.microsecond < 1_000_000 => {
                let fraction = self.microsecond / 1000;
                let [tens, ones] = digit_pair((fraction % 100) as u8);
                output.extend_from_slice(&[b'0' + (fraction / 100) as u8, tens, ones]);
            }
            b'v' => unsigned(output, u64::from(self.microsecond / 1000), 3),
            b'e' => match self.zone {
                Some(name) => output.extend_from_slice(name.as_bytes()),
                None => write_fixed_zone(output, self.offset.seconds),
            },
            b'I' => output.push(b'0' + u8::from(self.offset.daylight)),
            b'O' => write_offset(output, self.offset.seconds, false),
            b'P' => write_offset(output, self.offset.seconds, true),
            b'p' => {
                if self.gmt
                    || matches!(&*self.offset.abbreviation, "UTC" | "Z" | "GMT+0000")
                    || (self.zone.is_none() && (0..60).contains(&self.offset.seconds))
                {
                    output.push(b'Z');
                } else {
                    write_offset(output, self.offset.seconds, true);
                }
            }
            b'T' => {
                if self.zone.is_none() {
                    output.extend_from_slice(b"GMT");
                    write_offset(output, self.offset.seconds, false);
                } else {
                    output.extend_from_slice(self.offset.abbreviation.as_bytes());
                }
            }
            b'Z' => signed(output, i64::from(self.offset.seconds), 0),
            b'c' => {
                write_composite_year(output, c.year);
                output.push(b'-');
                two_digits(output, c.month as u8);
                output.push(b'-');
                two_digits(output, c.day as u8);
                output.push(b'T');
                write_clock(output, c);
                write_offset(output, self.offset.seconds, true);
            }
            b'U' => signed(output, self.timestamp, 0),
            _ => output.push(letter),
        }
    }

    #[inline(always)]
    fn write_calendar(&self, output: &mut impl FormatOutput, letter: u8) {
        let c = self.civil;
        let day = || DAYS[c.weekday() as usize].as_bytes();
        match letter {
            b'D' => output.extend_from_slice(&day()[..3]),
            b'l' => output.extend_from_slice(day()),
            b'w' => output.push(b'0' + c.weekday() as u8),
            b'N' => output.push(b'1' + ((c.weekday() + 6) % 7) as u8),
            b'z' => unsigned(output, c.yearday() as u64, 0),
            b'W' => two_digits(output, c.iso_week().1 as u8),
            b'o' => signed(output, c.iso_week().0, 0),
            b'r' => {
                output.extend_from_slice(&day()[..3]);
                output.extend_from_slice(b", ");
                two_digits(output, c.day as u8);
                output.push(b' ');
                output.extend_from_slice(&MONTHS[(c.month - 1) as usize].as_bytes()[..3]);
                output.push(b' ');
                write_composite_year(output, c.year);
                output.push(b' ');
                write_clock(output, c);
                output.push(b' ');
                write_offset(output, self.offset.seconds, false);
            }
            _ => unreachable!("calendar directive"),
        }
    }

    pub fn beats(&self) -> i64 {
        ((self.timestamp % 86400 + 3600) * 10).rem_euclid(864000) / 864
    }
}

fn write_year(output: &mut impl FormatOutput, year: i64, letter: u8) {
    if year < 0 {
        output.push(b'-');
    } else if letter == b'X' || (letter == b'x' && year >= 10_000) {
        output.push(b'+');
    }
    let year = year.unsigned_abs();
    if year < 10_000 {
        four_digits(output, year as u16);
    } else {
        unsigned(output, year, 0);
    }
}

fn write_composite_year(output: &mut impl FormatOutput, year: i64) {
    // c and r count the sign toward the four-character field width.
    if (0..10_000).contains(&year) {
        four_digits(output, year as u16);
    } else {
        signed(output, year, 4);
    }
}

fn write_clock(output: &mut impl FormatOutput, civil: Civil) {
    let [h1, h2] = digit_pair(civil.hour as u8);
    let [m1, m2] = digit_pair(civil.minute as u8);
    let [s1, s2] = digit_pair(civil.second as u8);
    output.extend_from_slice(&[h1, h2, b':', m1, m2, b':', s1, s2]);
}

pub(crate) fn write_offset(output: &mut impl FormatOutput, offset: i32, colon: bool) {
    let sign = if offset < 0 { b'-' } else { b'+' };
    let offset = offset.unsigned_abs();
    let hours = offset / 3600;
    let [m1, m2] = digit_pair((offset / 60 % 60) as u8);
    if hours < 100 {
        let [h1, h2] = digit_pair(hours as u8);
        if colon {
            output.extend_from_slice(&[sign, h1, h2, b':', m1, m2]);
        } else {
            output.extend_from_slice(&[sign, h1, h2, m1, m2]);
        }
    } else {
        output.push(sign);
        unsigned(output, u64::from(hours), 2);
        if colon {
            output.push(b':');
        }
        output.extend_from_slice(&[m1, m2]);
    }
}

pub(crate) fn write_fixed_zone(output: &mut impl FormatOutput, offset: i32) {
    write_offset(output, offset, true);
    let seconds = offset.unsigned_abs() % 60;
    if seconds != 0 {
        output.push(b':');
        two_digits(output, seconds as u8);
    }
}

fn two_digits(output: &mut impl FormatOutput, number: u8) {
    output.extend_from_slice(&digit_pair(number));
}

fn four_digits(output: &mut impl FormatOutput, number: u16) {
    let [a, b] = digit_pair((number / 100) as u8);
    let [c, d] = digit_pair((number % 100) as u8);
    output.extend_from_slice(&[a, b, c, d]);
}

fn digit_pair(number: u8) -> [u8; 2] {
    [b'0' + number / 10, b'0' + number % 10]
}

fn signed(output: &mut impl FormatOutput, number: i64, mut width: usize) {
    if number < 0 {
        output.push(b'-');
        width = width.saturating_sub(1);
    }
    unsigned(output, number.unsigned_abs(), width);
}

fn unsigned(output: &mut impl FormatOutput, mut number: u64, width: usize) {
    let mut buffer = [b'0'; 20];
    let mut start = buffer.len();
    loop {
        start -= 1;
        buffer[start] += (number % 10) as u8;
        number /= 10;
        if number == 0 {
            break;
        }
    }
    output.extend_from_slice(&buffer[start.min(buffer.len() - width)..]);
}
