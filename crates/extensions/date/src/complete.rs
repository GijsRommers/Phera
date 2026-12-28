//! Reads the timestamps programs write themselves without the date grammar:
//!
//! ```php
//! strtotime('2026-01-15 10:20:30 +0000');       // WordPress
//! new DateTime('2026-01-15T10:20:30.123456Z');  // Carbon and JavaScript
//! ```
//!
//! Only canonical fields in range are accepted. Other widths, an hour 24,
//! overflowing days and every warning stay with the grammar in `parse`.

use std::borrow::Cow;

use crate::{
    calendar::{Civil, month_days},
    classes::ZoneKind,
    zone::{Offset, Zone},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Suffix {
    /// `UTC` names an identifier, unlike the other two words.
    Utc,
    Gmt,
    Zulu,
    Offset(i32),
}

impl Suffix {
    pub fn seconds(self) -> i32 {
        match self {
            Self::Offset(seconds) => seconds,
            _ => 0,
        }
    }

    pub fn zone(self) -> ZoneKind {
        let abbreviation = match self {
            Self::Utc => return ZoneKind::Identifier(Zone::default()),
            Self::Offset(seconds) => return ZoneKind::Fixed(seconds),
            Self::Gmt => "GMT",
            Self::Zulu => "Z",
        };
        ZoneKind::Abbreviation(Offset {
            seconds: 0,
            daylight: false,
            abbreviation: Cow::Borrowed(abbreviation),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Complete {
    /// Midnight when the input is only a date.
    pub civil: Civil,
    pub micros: i64,
    pub suffix: Option<Suffix>,
}

pub(crate) fn parse(input: &[u8]) -> Option<Complete> {
    let (&[a, b, c, d, b'-', m, n, b'-', i, j], rest) = input.split_first_chunk::<10>()? else {
        return None;
    };
    let mut civil = Civil {
        year: pair(a, b)? * 100 + pair(c, d)?,
        month: pair(m, n)?,
        day: pair(i, j)?,
        hour: 0,
        minute: 0,
        second: 0,
    };
    if !(1..=12).contains(&civil.month)
        || !(1..=month_days(civil.year, civil.month)).contains(&civil.day)
    {
        return None;
    }
    if rest.is_empty() {
        return Some(Complete {
            civil,
            micros: 0,
            suffix: None,
        });
    }
    let (&[b' ' | b'T', h, k, b':', m, n, b':', s, t], rest) = rest.split_first_chunk::<9>()?
    else {
        return None;
    };
    civil.hour = pair(h, k)?;
    civil.minute = pair(m, n)?;
    civil.second = pair(s, t)?;
    if civil.hour > 23 || civil.minute > 59 || civil.second > 59 {
        return None;
    }
    let (micros, rest) = match rest {
        [b'.', digits @ ..] => fraction(digits)?,
        _ => (0, rest),
    };
    let suffix = if rest.is_empty() {
        None
    } else {
        Some(suffix(rest)?)
    };
    Some(Complete {
        civil,
        micros,
        suffix,
    })
}

fn pair(tens: u8, ones: u8) -> Option<i64> {
    let (tens, ones) = (tens.wrapping_sub(b'0'), ones.wrapping_sub(b'0'));
    (tens < 10 && ones < 10).then(|| i64::from(tens * 10 + ones))
}

/// One to six digits. The grammar rounds longer fractions through a float.
fn fraction(digits: &[u8]) -> Option<(i64, &[u8])> {
    let length = digits.iter().take_while(|b| b.is_ascii_digit()).count();
    if !(1..=6).contains(&length) {
        return None;
    }
    let (digits, rest) = digits.split_at(length);
    let value = digits
        .iter()
        .fold(0, |value, byte| value * 10 + i64::from(byte - b'0'));
    Some((value * 10_i64.pow(6 - length as u32), rest))
}

fn suffix(text: &[u8]) -> Option<Suffix> {
    let (sign, h, k, m, n) = match *text.strip_prefix(b" ").unwrap_or(text) {
        [b'Z'] => return Some(Suffix::Zulu),
        [b'U', b'T', b'C'] => return Some(Suffix::Utc),
        [b'G', b'M', b'T'] => return Some(Suffix::Gmt),
        [sign @ (b'+' | b'-'), h, k, b':', m, n] | [sign @ (b'+' | b'-'), h, k, m, n] => {
            (sign, h, k, m, n)
        }
        _ => return None,
    };
    let (hours, minutes) = (pair(h, k)?, pair(m, n)?);
    if hours > 23 || minutes > 59 {
        return None;
    }
    let seconds = (hours * 3600 + minutes * 60) as i32;
    Some(Suffix::Offset(if sign == b'-' {
        -seconds
    } else {
        seconds
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is accepted here must mean the same to the grammar.
    #[test]
    fn agrees_with_the_grammar() {
        let dates = [
            "2026-01-15",
            "2024-02-29",
            "2025-02-29",
            "0000-01-01",
            "0070-12-31",
            "9999-12-31",
            "2026-13-01",
            "2026-00-10",
            "2026-1-15",
        ];
        let times = [
            "",
            " 10:20:30",
            "T10:20:30",
            " 00:00:00",
            "T23:59:59",
            " 24:00:00",
            " 10:20:60",
            " 10:20",
            "t10:20:30",
            "  10:20:30",
        ];
        let fractions = [
            "", ".1", ".123", ".000001", ".999999", ".1234567", ".", ",5",
        ];
        let suffixes = [
            "",
            "Z",
            " Z",
            "z",
            "UTC",
            " UTC",
            " utc",
            "GMT",
            " GMT",
            "  GMT",
            "+00:00",
            " +0000",
            "-05:30",
            " -0530",
            "+1400",
            "+23:59",
            "+24:00",
            "+02",
            "+2:00",
            "-00:00",
            " +12:60",
            " CEST",
            " Europe/Brussels",
            "GMT+2",
        ];
        let mut accepted = 0;
        for date in dates {
            for time in times {
                for fraction in fractions {
                    for suffix in suffixes {
                        let text = format!("{date}{time}{fraction}{suffix}");
                        let Some(found) = parse(text.as_bytes()) else {
                            continue;
                        };
                        accepted += 1;
                        let full = crate::parse::parse(text.as_bytes());
                        assert!(full.parsed.errors.is_empty(), "{text}");
                        assert!(full.parsed.warnings.is_empty(), "{text}");
                        assert!(!full.relative && full.weekday.is_none(), "{text}");
                        let now = Civil {
                            year: 2001,
                            month: 2,
                            day: 3,
                            hour: 4,
                            minute: 5,
                            second: 6,
                        };
                        assert_eq!(
                            crate::parse::apply::wall(&full, now).timestamp(),
                            found.civil.timestamp(),
                            "{text}"
                        );
                        assert_eq!(full.parsed.microsecond.unwrap_or(0), found.micros, "{text}");
                        let zone = full.parsed.zone.as_ref().and_then(ZoneKind::parsed);
                        assert_eq!(
                            zone.map(|z| (z.kind(), z.name(), z.offset(0).seconds)),
                            found
                                .suffix
                                .map(|s| (s.zone().kind(), s.zone().name(), s.seconds())),
                            "{text}"
                        );
                    }
                }
            }
        }
        // Every valid date alone and with the four canonical clocks,
        // five fractions and fourteen zones.
        assert!(accepted > 1000, "{accepted}");
    }
}
