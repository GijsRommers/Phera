//! `(new DateTimeZone("+02:00"))->getLocation()` returns false for fixed offsets.

use phera_extension_api::{ArrayKey, Context, NativeError, NativeResult, Object, Value, args};

use super::{
    This, assoc, borrow, catalog::Location, instant::Instant, make, receiver, state, store,
    uninitialized,
};
use super::{transition_list, zone_kind::ZoneKind};

const CLASS: &str = "DateTimeZone";

pub(super) fn parse(input: &[u8]) -> Result<ZoneKind, String> {
    // Abbreviations take precedence over identifiers except for UTC.
    // They never contain a slash. Resolve these names once, without an
    // intermediate owned ParsedZone or a second database lookup.
    if input == b"UTC" {
        return Ok(ZoneKind::Identifier(crate::zone::Zone::default()));
    }
    if input.contains(&b'/')
        && !input.contains(&0)
        && let Some(zone) = crate::zone::Zone::named(input)
    {
        return Ok(ZoneKind::Identifier(zone));
    }
    let mut end = 0;
    let (parsed, found) = crate::parse_format::zone::parse(input, &mut end);
    if let Some(zone) = ZoneKind::parsed(&parsed) {
        if matches!(zone, ZoneKind::Fixed(seconds) if seconds.unsigned_abs() >= 360_000) {
            return Err(format!(
                "Timezone offset is out of range ({})",
                String::from_utf8_lossy(input)
            ));
        }
        if found && end == input.len() {
            return Ok(zone);
        }
    }
    Err(format!(
        "Unknown or bad timezone ({})",
        String::from_utf8_lossy(input)
    ))
}

fn input_zone(input: &[u8], site: &str) -> Result<Result<ZoneKind, String>, NativeError> {
    if input.contains(&0) {
        return Err(NativeError::value_error(format!(
            "{site}(): Argument #1 ($timezone) must not contain any null bytes"
        )));
    }
    Ok(parse(input))
}

pub(super) fn quiet_construct(
    _: &mut dyn phera_extension_api::MethodEnv,
    this: This<'_>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let [Some(input)] = args else {
        return None;
    };
    let zone = input_zone(input.as_str_bytes()?, "DateTimeZone::__construct")
        .ok()?
        .ok()?;
    store(this?, zone);
    Some(Value::Null)
}

pub fn construct(_: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let zone =
        input_zone(args::bytes(arguments, 0), "DateTimeZone::__construct")?.map_err(|message| {
            NativeError::throw(
                "DateInvalidTimeZoneException",
                format!("DateTimeZone::__construct(): {message}"),
            )
        })?;
    store(receiver(this)?, zone);
    Ok(Value::Null)
}

pub fn open(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    match input_zone(args::bytes(arguments, 0), "timezone_open")? {
        Ok(zone) => make(context, CLASS, zone),
        Err(message) => {
            context.warning(format!("timezone_open(): {message}"));
            Ok(Value::Bool(false))
        }
    }
}

pub fn name(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let state = borrow::<ZoneKind>(object).ok_or_else(|| uninitialized(object, CLASS))?;
    Ok(state.name_value())
}

/// `getName()` run by a method site on its receiver. A zone that its
/// constructor left uninitialized declines, for the general call to throw.
pub(super) fn direct_name(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    let [] = arguments else { return None };
    Some(borrow::<ZoneKind>(object)?.name_value())
}

pub fn offset(_: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let zone = state::<ZoneKind>(receiver(this)?, CLASS)?;
    let date = args::object(arguments, 0).expect("DateTimeInterface argument");
    let instant = Instant::borrow(date)?;
    Ok(Value::Int(crate::frameless::timezone_offset_get(
        &zone,
        instant.timestamp,
    )))
}

/// `getOffset()` of two initialized objects.
pub(super) fn quiet_offset(
    _: &mut dyn phera_extension_api::MethodEnv,
    this: This<'_>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let [Some(Value::Object(date))] = args else {
        return None;
    };
    let zone = borrow::<ZoneKind>(this?)?;
    let timestamp = Instant::borrow(date).ok()?.timestamp;
    Some(Value::Int(crate::frameless::timezone_offset_get(
        &zone, timestamp,
    )))
}

pub fn location(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let ZoneKind::Identifier(zone) = state(receiver(this)?, CLASS)? else {
        return Ok(Value::Bool(false));
    };
    Ok(Location::find(zone.name()).map_or(Value::Bool(false), Location::value))
}

pub fn transitions(_: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let ZoneKind::Identifier(zone) = state(receiver(this)?, CLASS)? else {
        return Ok(Value::Bool(false));
    };
    let begin = args::int(arguments, 0).unwrap_or(i64::MIN);
    let end = args::int(arguments, 1).unwrap_or(i64::from(i32::MAX));
    transition_list::list(&zone, begin, end)
}

pub fn serialize(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let zone: ZoneKind = state(object, CLASS)?;
    let mut data = assoc([
        ("timezone_type", Value::Int(zone.kind())),
        ("timezone", zone.name().into()),
    ]);
    for (key, value) in object.to_array().iter() {
        if data.get(&key).is_none() {
            data.insert(key.clone(), value.clone());
        }
    }
    Ok(data.into())
}

pub fn unserialize(_: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    store(object, restore_zone(arguments)?);
    restore_custom_properties(object, arguments);
    Ok(Value::Null)
}

pub fn set_state(context: &mut dyn Context, _: This<'_>, arguments: &[Value]) -> NativeResult {
    make(context, CLASS, restore_zone(arguments)?)
}

fn restore_zone(arguments: &[Value]) -> Result<ZoneKind, NativeError> {
    let invalid = || NativeError::error("Invalid serialization data for DateTimeZone object");
    let data = args::array(arguments, 0).expect("serialization array");
    if let (Some(Value::Int(1..=3)), Some(zone)) = (
        data.get(&ArrayKey::str("timezone_type")),
        data.get(&ArrayKey::str("timezone"))
            .and_then(Value::as_str_bytes),
    ) && !zone.contains(&0)
    {
        return parse(zone).map_err(|_| invalid());
    }
    Err(invalid())
}

fn restore_custom_properties(object: &Object, arguments: &[Value]) {
    let data = args::array(arguments, 0).expect("serialization array");
    for (key, value) in data.iter() {
        if let Some(name) = key.as_str_bytes()
            && !matches!(name, b"timezone_type" | b"timezone")
            && !value.is_reference()
        {
            object.set(key.clone(), value.clone());
        }
    }
}
