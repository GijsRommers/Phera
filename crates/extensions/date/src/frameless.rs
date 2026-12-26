//! Prepared timestamps and request-local zones. Object calls require a verified
//! native method. Keep the receiver's wall fields for DST gaps and overrides.
pub use crate::functions::now as time;
use crate::{
    ZoneKind,
    calendar::{Civil, month_days},
    classes::Instant,
    format::{DateFormat, render_field},
    parse, resolve,
    zone::Zone,
};
use phera_extension_api::{NativeError, NativeResult, Object, Value};
use std::time::{SystemTime, UNIX_EPOCH};

/// Shared byte IDs follow standard (0–49), date (50–59), SPL (60–65),
/// reflection (66–79), ctype (80–90) and hash (91–93).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum FramelessId {
    /// [date] or [date_into]
    Date = 50,
    /// [gmdate] or [gmdate_into]
    Gmdate,
    /// [datetime_format] or [datetime_format_into]
    DateTimeFormat,
    /// [strtotime]
    Strtotime,
    /// [time]
    Time,
    /// [microtime] float form only
    Microtime,
    /// [mktime]
    Mktime,
    /// [timezone_offset_get] also DateTimeZone::getOffset
    TimezoneOffsetGet,
    /// [timestamp]
    GetTimestamp,
    /// [civil] year, month and day in a single borrow
    Civil,
}

/// Bounded formatters return None on overflow. Discard partial output and
/// use the corresponding growable formatter with the same timestamp.
pub fn date_into<'a>(
    format: &[u8],
    timestamp: i64,
    zone: &Zone,
    out: &'a mut [u8],
) -> Option<&'a [u8]> {
    DateFormat::new(timestamp, zone, false).render_bounded(format, out)
}

pub fn gmdate_into<'a>(format: &[u8], timestamp: i64, out: &'a mut [u8]) -> Option<&'a [u8]> {
    DateFormat::new(timestamp, &Zone::default(), true).render_bounded(format, out)
}

pub fn datetime_format_into<'a>(
    object: &Object,
    format: &[u8],
    out: &'a mut [u8],
) -> Result<Option<&'a [u8]>, NativeError> {
    Ok(Instant::borrow(object)?
        .format()
        .render_bounded(format, out))
}

pub fn date(format: &[u8], timestamp: i64, zone: &Zone) -> Value {
    DateFormat::new(timestamp, zone, false).render(format)
}

pub fn gmdate(format: &[u8], timestamp: i64) -> Value {
    DateFormat::new(timestamp, &Zone::default(), true).render(format)
}

pub fn datetime_format(object: &Object, format: &[u8]) -> NativeResult {
    let date = Instant::borrow(object)?;
    Ok(render_field(format, date.civil(), date.micros as u32)
        .unwrap_or_else(|| date.format().render_pattern(format)))
}

pub fn timestamp(object: &Object) -> Result<i64, NativeError> {
    Ok(Instant::borrow(object)?.timestamp)
}

pub fn civil(object: &Object) -> Result<Civil, NativeError> {
    Ok(Instant::borrow(object)?.civil())
}

pub fn timezone_offset_get(zone: &ZoneKind, timestamp: i64) -> i64 {
    i64::from(match zone {
        ZoneKind::Fixed(seconds) => *seconds,
        ZoneKind::Abbreviation(offset) => offset.seconds,
        ZoneKind::Identifier(zone) => zone.offset(timestamp).seconds,
    })
}

pub fn microtime() -> f64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    now.as_secs() as f64 + f64::from(now.subsec_micros()) / 1_000_000.0
}

/// Arguments in PHP order. Resolve omitted components using the same clock sample.
pub fn mktime(
    zone: &Zone,
    base: i64,
    [hour, minute, second, month, day, year]: [Option<i64>; 6],
) -> i64 {
    let (current, offset) = zone.local(base);
    let civil = Civil {
        year: match year {
            Some(y @ 0..=69) => y + 2000,
            Some(y @ 70..=100) => y + 1900,
            Some(y) => y,
            None => current.year,
        },
        month: month.unwrap_or(current.month),
        day: day.unwrap_or(current.day),
        hour: hour.unwrap_or_default(),
        minute: minute.unwrap_or(current.minute),
        second: second.unwrap_or(current.second),
    };
    resolve::local_timestamp(zone, civil, Some(offset.daylight))
}

pub fn strtotime(input: &[u8], base: i64, zone: &Zone) -> Option<i64> {
    if input.is_empty() {
        return None;
    }
    if let Some(civil) = iso_local(input) {
        return Some(resolve::local_timestamp(zone, civil, None));
    }
    let parsed = parse::parse(input);
    if !parsed.parsed.errors.is_empty() {
        return None;
    }
    parse::apply::timestamp(&parsed, base, zone)
}

// Accept only complete local dates and clocks. Let timelib handle overflow,
// relative expressions, timezone suffixes, and all ambiguous forms.
fn iso_local(input: &[u8]) -> Option<Civil> {
    fn pair(a: u8, b: u8) -> Option<i64> {
        (a.is_ascii_digit() && b.is_ascii_digit()).then(|| i64::from((a - b'0') * 10 + (b - b'0')))
    }
    let &[a, b, c, d, b'-', m, n, b'-', i, j, ref rest @ ..] = input else {
        return None;
    };
    let year = pair(a, b)? * 100 + pair(c, d)?;
    let month = pair(m, n)?;
    let day = pair(i, j)?;
    let (hour, minute, second) = match *rest {
        [] => (0, 0, 0),
        [b' ' | b'T', h, k, b':', m, n, b':', s, t] => (pair(h, k)?, pair(m, n)?, pair(s, t)?),
        _ => return None,
    };
    if !(1..=12).contains(&month)
        || !(1..=month_days(year, month)).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    Some(Civil {
        year,
        month,
        day,
        hour,
        minute,
        second,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brussels_gap_overlap_and_calendar_overflow() {
        let zone = Zone::named(b"Europe/Brussels").unwrap();
        let mut out = [0; 25];
        for (text, expected, formatted) in [
            (
                "2026-03-29 02:30:00",
                1774747800,
                "2026-03-29T03:30:00+02:00",
            ),
            (
                "2026-10-25T02:30:00",
                1792891800,
                "2026-10-25T02:30:00+01:00",
            ),
            ("2026-02-29", 1772319600, "2026-03-01T00:00:00+01:00"),
        ] {
            assert_eq!(strtotime(text.as_bytes(), 0, &zone), Some(expected));
            assert_eq!(
                date_into(b"c", expected, &zone, &mut out),
                Some(formatted.as_bytes())
            );
        }
        assert!(gmdate_into(b"c", 0, &mut out[..24]).is_none());
        assert_eq!(gmdate_into(b"U", -1, &mut out), Some(&b"-1"[..]));
    }
}
