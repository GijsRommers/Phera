//! `EDT` stays four hours west of UTC in winter, while an identifier follows its rules.
use std::borrow::Cow;

use crate::{
    calendar::Civil,
    format::DateFormat,
    parse_format::result::ParsedZone,
    zone::{Offset, Zone},
};

#[derive(Clone, Debug)]
pub enum ZoneKind {
    Identifier(Zone),
    Abbreviation(Offset),
    Fixed(i32),
}

impl ZoneKind {
    pub fn parsed(zone: &ParsedZone) -> Option<Self> {
        Some(match zone {
            ParsedZone::Invalid => return None,
            ParsedZone::Identifier { name, .. } => Self::Identifier(Zone::named(name.as_bytes())?),
            ParsedZone::Offset(seconds) => Self::Fixed(*seconds as i32),
            ParsedZone::Abbreviation {
                seconds,
                daylight,
                name,
            } => Self::Abbreviation(Offset {
                seconds: *seconds as i32 + i32::from(*daylight) * 3600,
                daylight: *daylight,
                abbreviation: Cow::Owned(name.clone()),
            }),
        })
    }

    pub fn kind(&self) -> i64 {
        match self {
            Self::Fixed(_) => 1,
            Self::Abbreviation(_) => 2,
            Self::Identifier(_) => 3,
        }
    }

    pub fn name(&self) -> String {
        self.label().into_owned()
    }

    /// The name, borrowed where the zone holds it: `format('e')` and every
    /// other format letter build a `DateFormat`, which keeps it.
    fn label(&self) -> Cow<'static, str> {
        match self {
            Self::Identifier(z) => z.name.clone(),
            Self::Abbreviation(offset) => offset.abbreviation.clone(),
            Self::Fixed(s) => {
                let n = s.unsigned_abs();
                let mut name = String::with_capacity(9);
                name.push(if *s < 0 { '-' } else { '+' });
                push_two_digits(&mut name, n / 3600);
                name.push(':');
                push_two_digits(&mut name, n / 60 % 60);
                if n % 60 != 0 {
                    name.push(':');
                    push_two_digits(&mut name, n % 60);
                }
                Cow::Owned(name)
            }
        }
    }

    pub fn offset(&self, timestamp: i64) -> Offset {
        match self {
            Self::Identifier(z) => z.offset(timestamp),
            Self::Abbreviation(o) => o.clone(),
            Self::Fixed(s) => Offset {
                seconds: *s,
                daylight: false,
                abbreviation: Cow::Owned({
                    let n = s.unsigned_abs();
                    let mut name = String::with_capacity(8);
                    name.push_str(if *s < 0 { "GMT-" } else { "GMT+" });
                    push_two_digits(&mut name, n / 3600);
                    push_two_digits(&mut name, n / 60 % 60);
                    name
                }),
            },
        }
    }

    pub fn format(&self, timestamp: i64, microsecond: i64) -> DateFormat {
        let offset = self.offset(timestamp);
        DateFormat {
            civil: Civil::from_timestamp(timestamp.wrapping_add(i64::from(offset.seconds))),
            offset,
            timestamp,
            microsecond: microsecond as u32,
            zone: self.label(),
            gmt: false,
        }
    }

    pub fn resolve(&self, civil: Civil, daylight: Option<bool>) -> i64 {
        match self {
            Self::Identifier(z) => super::wall_time::resolve(z, civil, daylight),
            _ => crate::normalize::timestamp(civil).wrapping_sub(i64::from(self.offset(0).seconds)),
        }
    }
}

/// `number` with at least two digits, as `{:02}` writes it.
fn push_two_digits(text: &mut String, number: u32) {
    if number < 100 {
        text.push(char::from(b'0' + (number / 10) as u8));
        text.push(char::from(b'0' + (number % 10) as u8));
    } else {
        text.push_str(&number.to_string());
    }
}
