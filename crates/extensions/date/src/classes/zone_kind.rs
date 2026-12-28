//! `EDT` stays four hours west of UTC in winter, while an identifier follows its rules.
use std::borrow::Cow;

use phera_extension_api::Value;

use crate::{
    calendar::Civil,
    format::{DateFormat, write_fixed_zone, write_offset},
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
        match self {
            Self::Fixed(seconds) => {
                let mut name = Vec::with_capacity(9);
                write_fixed_zone(&mut name, *seconds);
                String::from_utf8(name).expect("ASCII timezone name")
            }
            _ => self.label().expect("named timezone").to_owned(),
        }
    }

    /// [`Self::name`] as a PHP string, without a Rust one in between.
    pub(super) fn name_value(&self) -> Value {
        self.label()
            .map_or_else(|| Value::from(self.name()), Value::from)
    }

    pub(super) fn label(&self) -> Option<&str> {
        match self {
            Self::Identifier(zone) => Some(zone.name()),
            Self::Abbreviation(offset) => Some(&offset.abbreviation),
            Self::Fixed(_) => None,
        }
    }

    pub fn offset(&self, timestamp: i64) -> Offset {
        let mut offset = self.local_offset(timestamp);
        if let Self::Fixed(seconds) = self {
            let mut abbreviation = Vec::with_capacity(8);
            abbreviation.extend_from_slice(b"GMT");
            write_offset(&mut abbreviation, *seconds, false);
            offset.abbreviation =
                Cow::Owned(String::from_utf8(abbreviation).expect("ASCII timezone abbreviation"));
        }
        offset
    }

    // Fixed offsets have no stored abbreviation. Formatting generates it on demand.
    pub(super) fn local_offset(&self, timestamp: i64) -> Offset {
        match self {
            Self::Identifier(zone) => zone.offset(timestamp),
            Self::Abbreviation(offset) => offset.clone(),
            Self::Fixed(seconds) => Offset {
                seconds: *seconds,
                daylight: false,
                abbreviation: Cow::Borrowed(""),
            },
        }
    }

    pub fn format(&self, timestamp: i64, microsecond: i64) -> DateFormat<'_> {
        let offset = self.offset(timestamp);
        DateFormat {
            civil: super::instant::local_civil(timestamp, offset.seconds),
            offset: Cow::Owned(offset),
            zone: self.label(),
            timestamp,
            microsecond: microsecond as u32,
            gmt: false,
        }
    }

    pub fn resolve(&self, civil: Civil, daylight: Option<bool>) -> i64 {
        self.resolve_wall(crate::normalize::timestamp(civil), daylight)
    }

    pub(super) fn resolve_wall(&self, wall: i64, daylight: Option<bool>) -> i64 {
        let seconds = match self {
            Self::Identifier(zone) => return super::wall_time::resolve(zone, wall, daylight),
            Self::Fixed(seconds) => *seconds,
            Self::Abbreviation(offset) => offset.seconds,
        };
        wall.wrapping_sub(i64::from(seconds))
    }
}
