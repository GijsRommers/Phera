//! PHP format letters are byte-oriented: `date('Y\\Y', 0)` returns `1970Y`.
//! Unknown bytes pass through unchanged, including invalid UTF-8 and NUL.

use std::borrow::Cow;

use crate::calendar::{Civil, leap, month_days};
use crate::zone::{Offset, Zone};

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

    pub fn render(&self, format: &[u8]) -> Vec<u8> {
        let capacity = match format {
            [] => 0,
            [b'c' | b'r' | b'e'] => 40,
            _ => format.len().saturating_mul(2).saturating_add(16),
        };
        let mut output = Vec::with_capacity(capacity);
        self.render_into(format, &mut output);
        output
    }

    pub fn render_into(&self, format: &[u8], output: &mut Vec<u8>) {
        let mut bytes = format.iter();
        while let Some(&byte) = bytes.next() {
            if byte == b'\\' {
                output.push(bytes.next().copied().unwrap_or(0));
            } else {
                self.write_letter(output, byte);
            }
        }
    }

    fn write_letter(&self, output: &mut Vec<u8>, letter: u8) {
        let c = self.civil;
        let month = || MONTHS[(c.month - 1) as usize].as_bytes();
        let day = || DAYS[c.weekday() as usize].as_bytes();
        let twelve_hour = || (c.hour + 11) % 12 + 1;
        match letter {
            b'd' => two_digits(output, c.day as u8),
            b'j' => unsigned(output, c.day as u64, 0),
            b'D' => output.extend_from_slice(&day()[..3]),
            b'l' => output.extend_from_slice(day()),
            b'S' => output.extend_from_slice(match c.day {
                1 | 21 | 31 => b"st",
                2 | 22 => b"nd",
                3 | 23 => b"rd",
                _ => b"th",
            }),
            b'w' => output.push(b'0' + c.weekday() as u8),
            b'N' => output.push(b'1' + ((c.weekday() + 6) % 7) as u8),
            b'z' => unsigned(output, c.yearday() as u64, 0),
            b'W' => two_digits(output, c.iso_week().1 as u8),
            b'o' => signed(output, c.iso_week().0, 0),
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
            b'r' => {
                output.extend_from_slice(&day()[..3]);
                output.extend_from_slice(b", ");
                two_digits(output, c.day as u8);
                output.push(b' ');
                output.extend_from_slice(&month()[..3]);
                output.push(b' ');
                write_composite_year(output, c.year);
                output.push(b' ');
                write_clock(output, c);
                output.push(b' ');
                write_offset(output, self.offset.seconds, false);
            }
            b'U' => signed(output, self.timestamp, 0),
            _ => output.push(letter),
        }
    }

    pub fn beats(&self) -> i64 {
        ((self.timestamp % 86400 + 3600) * 10).rem_euclid(864000) / 864
    }
}

fn write_year(output: &mut Vec<u8>, year: i64, letter: u8) {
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

fn write_composite_year(output: &mut Vec<u8>, year: i64) {
    // c and r count the sign toward the four-character field width.
    if (0..10_000).contains(&year) {
        four_digits(output, year as u16);
    } else {
        signed(output, year, 4);
    }
}

fn write_clock(output: &mut Vec<u8>, civil: Civil) {
    let [h1, h2] = digit_pair(civil.hour as u8);
    let [m1, m2] = digit_pair(civil.minute as u8);
    let [s1, s2] = digit_pair(civil.second as u8);
    output.extend_from_slice(&[h1, h2, b':', m1, m2, b':', s1, s2]);
}

pub(crate) fn write_offset(output: &mut Vec<u8>, offset: i32, colon: bool) {
    output.push(if offset < 0 { b'-' } else { b'+' });
    let offset = offset.unsigned_abs();
    let hours = offset / 3600;
    if hours < 100 {
        two_digits(output, hours as u8);
    } else {
        unsigned(output, u64::from(hours), 2);
    }
    if colon {
        output.push(b':');
    }
    two_digits(output, (offset / 60 % 60) as u8);
}

pub(crate) fn write_fixed_zone(output: &mut Vec<u8>, offset: i32) {
    write_offset(output, offset, true);
    let seconds = offset.unsigned_abs() % 60;
    if seconds != 0 {
        output.push(b':');
        two_digits(output, seconds as u8);
    }
}

fn two_digits(output: &mut Vec<u8>, number: u8) {
    output.extend_from_slice(&digit_pair(number));
}

fn four_digits(output: &mut Vec<u8>, number: u16) {
    let [a, b] = digit_pair((number / 100) as u8);
    let [c, d] = digit_pair((number % 100) as u8);
    output.extend_from_slice(&[a, b, c, d]);
}

fn digit_pair(number: u8) -> [u8; 2] {
    [b'0' + number / 10, b'0' + number % 10]
}

fn signed(output: &mut Vec<u8>, number: i64, mut width: usize) {
    if number < 0 {
        output.push(b'-');
        width = width.saturating_sub(1);
    }
    unsigned(output, number.unsigned_abs(), width);
}

fn unsigned(output: &mut Vec<u8>, mut number: u64, width: usize) {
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
