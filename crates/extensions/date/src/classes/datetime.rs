//! `modify('+1 month')` edits a DateTime and returns a new DateTimeImmutable.

use phera_extension_api::{Context, MethodEnv, NativeError, NativeResult, Value, args};

use super::{
    This, datetime_factory, instant::Instant, make, receiver, state, store, zone_kind::ZoneKind,
};
use crate::{calendar::Civil, parse, parse_format::result::ParsedZone};

pub fn format(_: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    crate::frameless::datetime_format(receiver(this)?, args::bytes(arguments, 0))
}

pub(super) fn direct_format(
    object: &phera_extension_api::Object,
    arguments: &[Option<Value>],
) -> Option<Value> {
    let [Some(format)] = arguments else {
        return None;
    };
    let format = format.as_str_bytes()?;
    crate::frameless::datetime_format(object, format).ok()
}

/// `getTimestamp()` run by a method site on its receiver: an object whose
/// date cannot be read (one its constructor left uninitialized) declines,
/// for the general call to throw.
pub(super) fn direct_timestamp(
    object: &phera_extension_api::Object,
    arguments: &[Option<Value>],
) -> Option<Value> {
    let [] = arguments else { return None };
    Some(Value::Int(crate::frameless::timestamp(object).ok()?))
}

/// `getMicrosecond()` run by a method site (see [`direct_timestamp`]).
pub(super) fn direct_micros(
    object: &phera_extension_api::Object,
    arguments: &[Option<Value>],
) -> Option<Value> {
    let [] = arguments else { return None };
    Some(Value::Int(Instant::borrow(object).ok()?.micros))
}

/// `getOffset()` run by a method site (see [`direct_timestamp`]).
pub(super) fn direct_offset(
    object: &phera_extension_api::Object,
    arguments: &[Option<Value>],
) -> Option<Value> {
    let [] = arguments else { return None };
    let date = Instant::borrow(object).ok()?;
    Some(Value::Int(i64::from(date.offset.seconds)))
}

pub fn timestamp(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    Ok(Value::Int(crate::frameless::timestamp(receiver(this)?)?))
}

pub fn micros(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    Ok(Value::Int(Instant::borrow(receiver(this)?)?.micros))
}

pub fn offset(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let date = Instant::borrow(receiver(this)?)?;
    Ok(Value::Int(i64::from(date.offset.seconds)))
}

pub fn timezone(context: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let zone = Instant::borrow(receiver(this)?)?.zone().clone();
    make(context, "DateTimeZone", zone)
}

/// `getTimezone()` on an initialized date only makes the zone's object.
pub(super) fn quiet_timezone(
    env: &mut dyn MethodEnv,
    this: This<'_>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let [] = args else { return None };
    let zone = Instant::borrow(this?).ok()?.zone().clone();
    let object = env.allocate("DateTimeZone")?;
    store(&object, zone);
    Some(Value::Object(object))
}

pub fn modify(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    modify_with_site(context, this, arguments, false)
}

pub fn modify_with_site(
    context: &mut dyn Context,
    this: This<'_>,
    arguments: &[Value],
    procedural: bool,
) -> NativeResult {
    let object = receiver(this)?;
    let mut date = Instant::read(object)?;
    let input = args::bytes(arguments, 0);
    let mut parsed = parse::parse(input);
    datetime_factory::remember(context, &parsed.parsed);
    if let Some(error) = parsed.parsed.errors.first() {
        let site = if procedural {
            "date_modify"
        } else if date.base_class() == super::instant::IMMUTABLE {
            "DateTimeImmutable::modify"
        } else {
            "DateTime::modify"
        };
        let message = format!("{site}(): {}", datetime_factory::diagnostic(input, error));
        if procedural {
            context.warning(message);
            return Ok(Value::Bool(false));
        }
        return Err(NativeError::throw("DateMalformedStringException", message));
    }
    let base = date.civil();
    let daylight = date.offset.daylight;
    let reset_zone = parsed.have_zone > 0
        && matches!(parsed.parsed.zone, Some(ParsedZone::Offset(0)))
        && parsed.parsed.fields == [1970, 1, 1, 0, 0, 0].map(Some)
        && parsed.parsed.microsecond == Some(0);
    parsed.have_date = false;
    parsed.parsed.microsecond.get_or_insert(date.micros);
    date.apply(
        &parsed,
        base,
        Some(daylight),
        reset_zone.then_some(ZoneKind::Fixed(0)),
    );
    date.changed(context, object)
}

pub(super) fn quiet_set_zone(
    env: &mut dyn MethodEnv,
    this: This<'_>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let [Some(Value::Object(zone))] = args else {
        return None;
    };
    let object = this?;
    if !zone.class.is_instance_of("DateTimeZone") {
        return None;
    }
    let zone = super::read_timezone(zone).ok()?;
    if Instant::class_of(object) != super::instant::MUTABLE {
        // The result takes over the properties of a subclass and dynamic
        // ones; only a plain date is known to have none.
        if object.class.name() != super::instant::IMMUTABLE
            || object.with_properties(|properties| properties.is_empty()) != Some(true)
        {
            return None;
        }
        let mut date = Instant::read(object).ok()?;
        date.set_zone(Some(zone));
        let moved = env.allocate(super::instant::IMMUTABLE)?;
        store(&moved, date);
        return Some(Value::Object(moved));
    }
    let mut state = object.native.borrow_mut();
    let date = state.as_mut()?.downcast_mut::<Instant>()?;
    date.set_zone(Some(zone));
    Some(Value::Object(object.clone()))
}

pub fn set_zone(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let mut date = Instant::read(object)?;
    let timezone = args::object(arguments, 0).expect("timezone argument");
    date.set_zone(state(timezone, "DateTimeZone").ok());
    date.changed(context, object)
}

pub fn set_timestamp(
    context: &mut dyn Context,
    this: This<'_>,
    arguments: &[Value],
) -> NativeResult {
    let object = receiver(this)?;
    let mut date = Instant::read(object)?;
    date.set_timestamp(integer(arguments, 0));
    date.micros = 0;
    date.changed(context, object)
}

pub fn set_micros(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let micros = integer(arguments, 0);
    if !(0..1_000_000).contains(&micros) {
        let class = Instant::class_of(object);
        return Err(NativeError::throw(
            "DateRangeError",
            format!(
                "{class}::setMicrosecond(): Argument #1 ($microsecond) must be between \
             0 and 999999, {micros} given"
            ),
        ));
    }
    let mut date = Instant::read(object)?;
    date.micros = micros;
    date.changed(context, object)
}

pub fn set_time(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let mut date = Instant::read(object)?;
    let base = date.civil();
    let daylight = date.offset.daylight;
    let civil = Civil {
        hour: integer(arguments, 0),
        minute: integer(arguments, 1),
        second: integer(arguments, 2),
        ..base
    };
    date.wall(civil, integer(arguments, 3), Some(daylight), false);
    date.changed(context, object)
}

pub fn set_date(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let mut date = Instant::read(object)?;
    let base = date.civil();
    let daylight = date.offset.daylight;
    let civil = Civil {
        year: integer(arguments, 0),
        month: integer(arguments, 1),
        day: integer(arguments, 2),
        ..base
    };
    date.wall(civil, date.micros, Some(daylight), true);
    date.changed(context, object)
}

pub fn set_iso(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let mut date = Instant::read(object)?;
    let base = date.civil();
    let daylight = date.offset.daylight;
    let january = Civil {
        year: integer(arguments, 0),
        month: 1,
        day: 4,
        ..base
    };
    let monday = 4 - (january.weekday() + 6) % 7;
    let week = integer(arguments, 1);
    let weekday = args::int(arguments, 2).unwrap_or(1);
    let day = monday
        .wrapping_add(week.wrapping_sub(1).wrapping_mul(7))
        .wrapping_add(weekday.wrapping_sub(1));
    date.wall(Civil { day, ..january }, date.micros, Some(daylight), true);
    date.changed(context, object)
}

fn integer(arguments: &[Value], index: usize) -> i64 {
    args::int(arguments, index).unwrap_or(0)
}
