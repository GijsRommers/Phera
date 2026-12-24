//! Request-local zones: `date_default_timezone_set('Europe/Brussels')` never
//! changes another request, the host timezone, or environment variables.

use std::borrow::Cow;
use std::sync::{Arc, OnceLock};

use phera_extension_api::{Context, NativeEnv, NativeResult, Value, args};
use tz::{LocalTimeType, TimeZoneRef};

use crate::calendar::Civil;

#[derive(Clone, Debug)]
pub struct Zone {
    id: ZoneId,
    // Preserve the supplied spelling without interning arbitrary case variants.
    spelling: Option<Arc<str>>,
}
phera_extension_api::state_slot!(Zone);

#[derive(Clone, Copy, Debug)]
struct ZoneId(u16);

impl ZoneId {
    const UTC: Self = {
        let mut index = 0;
        while !matches!(tzdb_data::TZ_NAMES[index].as_bytes(), b"UTC") {
            index += 1;
        }
        Self(index as u16)
    };

    fn find(name: &[u8]) -> Option<Self> {
        if name == b"UTC" {
            return Some(Self::UTC);
        }
        // The bundle's list is sorted case-insensitively.
        let index = tzdb_data::TZ_NAMES
            .binary_search_by(|candidate| {
                candidate
                    .bytes()
                    .map(|byte| byte.to_ascii_lowercase())
                    .cmp(name.iter().map(u8::to_ascii_lowercase))
            })
            .ok()?;
        Some(Self(index as u16))
    }

    fn name(self) -> &'static str {
        tzdb_data::TZ_NAMES[usize::from(self.0)]
    }

    fn rules(self) -> &'static ZoneRules {
        static TABLE: [OnceLock<ZoneRules>; tzdb_data::TZ_NAMES.len()] =
            [const { OnceLock::new() }; tzdb_data::TZ_NAMES.len()];

        TABLE[usize::from(self.0)].get_or_init(|| {
            let name = self.name();
            ZoneRules {
                historical: tzdb_data::find_tz(name.as_bytes()).expect("bundled timezone"),
                modern: jiff_tzdb::get(name)
                    .and_then(|(_, data)| tz::TimeZone::from_tz_data(data).ok()),
                quirk: Quirk::of(name),
            }
        })
    }
}

const _: () = assert!(tzdb_data::TZ_NAMES.len() <= u16::MAX as usize + 1);

struct ZoneRules {
    historical: &'static TimeZoneRef<'static>,
    modern: Option<tz::TimeZone>,
    quirk: Quirk,
}

/// The few identifiers whose PHP behaviour differs from a plain rule
/// lookup, recognised once when the zone is made instead of by comparing
/// lowercased copies of the name on every offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quirk {
    None,
    /// `Eire` and `Europe/Dublin`: PHP keeps vanguard's negative DST.
    Dublin,
    /// `Africa/Windhoek`: only the backzone history matches PHP.
    Windhoek,
    /// `Africa/Casablanca` and `Africa/El_Aaiun`: negative DST for Ramadan.
    Morocco,
    /// `EST5EDT`, `CST6CDT`, `MST7MDT` and `PST8PDT`: the historical US
    /// rules before 1970, with their standard and summer abbreviations.
    LegacyUs {
        seconds: i32,
        standard: &'static str,
        summer: &'static str,
    },
}

impl Quirk {
    fn of(name: &str) -> Self {
        let is = |other: &str| name.eq_ignore_ascii_case(other);
        if is("eire") || is("europe/dublin") {
            Self::Dublin
        } else if is("africa/windhoek") {
            Self::Windhoek
        } else if is("africa/casablanca") || is("africa/el_aaiun") {
            Self::Morocco
        } else if is("EST5EDT") {
            Self::legacy(-18000, "EST", "EDT")
        } else if is("CST6CDT") {
            Self::legacy(-21600, "CST", "CDT")
        } else if is("MST7MDT") {
            Self::legacy(-25200, "MST", "MDT")
        } else if is("PST8PDT") {
            Self::legacy(-28800, "PST", "PDT")
        } else {
            Self::None
        }
    }

    fn legacy(seconds: i32, standard: &'static str, summer: &'static str) -> Self {
        Self::LegacyUs {
            seconds,
            standard,
            summer,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Offset {
    pub seconds: i32,
    pub daylight: bool,
    /// Borrowed from the bundled databases, which live as long as the
    /// process, so that reading an offset allocates nothing.
    pub abbreviation: Cow<'static, str>,
}

impl Default for Zone {
    fn default() -> Self {
        Self {
            id: ZoneId::UTC,
            spelling: None,
        }
    }
}

impl Zone {
    pub fn named(name: &[u8]) -> Option<Self> {
        // PHP's timezone identifier lookup stops at NUL even though its strings do not.
        let name = name.split(|byte| *byte == 0).next()?;
        let id = ZoneId::find(name)?;
        let name = std::str::from_utf8(name).ok()?;
        Some(Self {
            id,
            spelling: (name != id.name()).then(|| Arc::from(name)),
        })
    }

    pub fn name(&self) -> &str {
        self.spelling.as_deref().unwrap_or_else(|| self.id.name())
    }

    pub fn rules(&self) -> &'static TimeZoneRef<'static> {
        self.id.rules().historical
    }

    /// Whether `name` is a known identifier, without building its zone.
    pub fn exists(name: &[u8]) -> bool {
        let name = name.split(|byte| *byte == 0).next().unwrap_or_default();
        tzdb_data::find_tz(name).is_some()
    }

    pub fn offset(&self, timestamp: i64) -> Offset {
        if self.id.0 == ZoneId::UTC.0 {
            return Offset {
                seconds: 0,
                daylight: false,
                abbreviation: Cow::Borrowed("UTC"),
            };
        }
        self.id.rules().offset(timestamp)
    }

    pub fn local(&self, timestamp: i64) -> (Civil, Offset) {
        let offset = self.offset(timestamp);
        let civil = Civil::from_timestamp(timestamp.wrapping_add(i64::from(offset.seconds)));
        (civil, offset)
    }
}

impl ZoneRules {
    fn offset(&'static self, timestamp: i64) -> Offset {
        let dublin = self.quirk == Quirk::Dublin;
        // IANA's main zones agree after 1970; backzone retains PHP's distinct
        // pre-1970 histories. Pin both bundles so host updates cannot change results.
        let rules = if (timestamp >= 0 || dublin) && self.quirk != Quirk::Windhoek {
            self.modern
                .as_ref()
                .map_or(*self.historical, tz::TimeZone::as_ref)
        } else {
            *self.historical
        };
        if let Some(offset) = self.legacy_alias(timestamp) {
            return offset;
        }
        match rules.find_local_time_type(timestamp) {
            Ok(kind) => {
                let mut offset = Offset::of_static(kind);
                // Jiff distributes rearguard data (positive DST). PHP exposes
                // vanguard's negative DST flags for Morocco's Ramadan rules.
                if matches!(self.quirk, Quirk::Morocco | Quirk::Dublin)
                    && (dublin || timestamp < 1789866000)
                    && let Ok(historical) = self.historical.find_local_time_type(timestamp)
                    && historical.ut_offset() == offset.seconds
                {
                    offset.daylight = historical.is_dst();
                }
                offset
            }
            Err(_) => {
                if let Some(rule) = rules.extra_rule()
                    && let Some(kind) = crate::posix::offset(rule, timestamp)
                {
                    let mut offset = Offset::of_static(kind);
                    if dublin {
                        offset.daylight = !offset.daylight;
                    }
                    return offset;
                }
                // timelib's next-year transitions overflow at PHP_INT_MAX.
                Offset {
                    seconds: 0,
                    daylight: false,
                    abbreviation: Cow::Borrowed(match self.quirk {
                        Quirk::LegacyUs { summer, .. } => summer,
                        _ => self.historical.local_time_types()[0].time_zone_designation(),
                    }),
                }
            }
        }
    }

    fn legacy_alias(&self, timestamp: i64) -> Option<Offset> {
        let Quirk::LegacyUs {
            seconds,
            standard,
            summer,
        } = self.quirk
        else {
            return None;
        };
        if timestamp < 0 {
            let local = Civil::from_timestamp(timestamp.wrapping_add(i64::from(seconds)));
            let daylight = match local.year {
                1918 | 1919 | 1967..=1969 => {
                    let start_month = if local.year < 1920 { 3 } else { 4 };
                    let start = last_sunday(local.year, start_month);
                    let end = last_sunday(local.year, 10) - 3600;
                    (start..end).contains(&local.timestamp())
                }
                1942..=1945 => {
                    let start = Civil {
                        year: 1942,
                        month: 2,
                        day: 9,
                        hour: 2,
                        minute: 0,
                        second: 0,
                    }
                    .timestamp();
                    let end = Civil {
                        year: 1945,
                        month: 9,
                        day: 30,
                        hour: 1,
                        minute: 0,
                        second: 0,
                    }
                    .timestamp();
                    (start..end).contains(&local.timestamp())
                }
                _ => false,
            };
            Some(Offset {
                seconds: seconds + if daylight { 3600 } else { 0 },
                daylight,
                abbreviation: Cow::Borrowed(if daylight { summer } else { standard }),
            })
        } else {
            None
        }
    }
}

impl From<&LocalTimeType> for Offset {
    fn from(kind: &LocalTimeType) -> Self {
        Self {
            seconds: kind.ut_offset(),
            daylight: kind.is_dst(),
            abbreviation: Cow::Owned(kind.time_zone_designation().to_owned()),
        }
    }
}

impl Offset {
    /// The offset of a type in rules that live as long as the process,
    /// with its abbreviation borrowed from them.
    fn of_static(kind: &'static LocalTimeType) -> Self {
        Self {
            seconds: kind.ut_offset(),
            daylight: kind.is_dst(),
            abbreviation: Cow::Borrowed(kind.time_zone_designation()),
        }
    }
}

pub fn current(context: &mut dyn phera_extension_api::NativeEnv) -> Zone {
    if let Some(explicit) = context.state().slot::<Zone>() {
        return explicit.clone();
    }
    context
        .ini_get(b"date.timezone")
        .and_then(|value| Zone::named(value.as_bytes()))
        .unwrap_or_default()
}

pub fn get(context: &mut dyn NativeEnv, _: &[Value]) -> NativeResult {
    Ok(Value::from(current(context).name()))
}

pub fn set(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let bytes = args::bytes(arguments, 0);
    if let Some(zone) = Zone::named(bytes) {
        *context.state().slot_or_default::<Zone>() = zone;
        Ok(Value::Bool(true))
    } else {
        let name =
            String::from_utf8_lossy(bytes.split(|byte| *byte == 0).next().unwrap_or_default());
        context.notice(format!(
            "date_default_timezone_set(): Timezone ID '{name}' is invalid"
        ));
        Ok(Value::Bool(false))
    }
}

pub fn version(_: &mut dyn NativeEnv, _: &[Value]) -> NativeResult {
    Ok(Value::from("2026.6"))
}

/// The historical US rules used by PHP's four legacy POSIX identifiers.
fn last_sunday(year: i64, month: i64) -> i128 {
    let last = Civil {
        year,
        month,
        day: 31,
        hour: 2,
        minute: 0,
        second: 0,
    };
    let day = crate::calendar::month_days(year, month);
    let last = Civil { day, ..last };
    last.timestamp() - i128::from(last.weekday()) * 86400
}

/// Validate the configured timezone without overwriting an explicit date setter.
pub fn update_ini(
    context: &mut dyn Context,
    _: &str,
    value: Option<&[u8]>,
    function: &str,
) -> bool {
    let bytes = value.unwrap_or_default();
    if Zone::named(bytes).is_some() {
        return true;
    }
    let name = String::from_utf8_lossy(bytes.split(|byte| *byte == 0).next().unwrap_or_default());
    context.warning(format!(
        "{function}(): Invalid date.timezone value '{name}', using 'UTC' instead"
    ));
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_identifiers_keep_their_index_and_spelling() {
        for (index, &name) in tzdb_data::TZ_NAMES.iter().enumerate() {
            let zone = Zone::named(name.as_bytes()).expect("bundled timezone");
            assert_eq!(usize::from(zone.id.0), index, "{name}");
            assert!(zone.spelling.is_none(), "{name}");

            let lowercase = name.to_ascii_lowercase();
            let zone = Zone::named(lowercase.as_bytes()).expect("case-insensitive lookup");
            assert_eq!(usize::from(zone.id.0), index, "{name}");
            assert_eq!(zone.name(), lowercase);
        }
    }
}
