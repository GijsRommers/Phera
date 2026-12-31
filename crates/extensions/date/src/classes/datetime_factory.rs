//! `DateTimeImmutable::createFromFormat('!Y-m', '2024-02')` fills unset fields from epoch.

use std::time::{SystemTime, UNIX_EPOCH};

use phera_extension_api::{Context, NativeError, NativeResult, Object, Value, args};

use super::{
    This,
    instant::{Instant, local_civil},
    receiver, state,
    zone_kind::ZoneKind,
};
use crate::{
    complete,
    parse::{self, state::State, token::WeekdayBehavior},
    parse_format::{self, result::Parsed},
    zone,
};

#[derive(Default)]
pub(crate) struct LastErrors(Option<Value>);
phera_extension_api::state_slot!(LastErrors);

pub fn remember(context: &mut dyn phera_extension_api::NativeEnv, parsed: &Parsed) {
    let errors = (!parsed.errors.is_empty() || !parsed.warnings.is_empty())
        .then(|| Value::from(parsed.diagnostics()));
    context.state().slot_or_default::<LastErrors>().0 = errors;
}

pub fn last_errors(context: &mut dyn Context, _: This<'_>, _: &[Value]) -> NativeResult {
    Ok(stored_errors(context))
}

pub(super) fn stored_errors(context: &mut dyn phera_extension_api::NativeEnv) -> Value {
    context
        .state()
        .slot_or_default::<LastErrors>()
        .0
        .clone()
        .unwrap_or(Value::Bool(false))
}

fn quiet_zone(rest: &[Option<Value>]) -> Option<Option<ZoneKind>> {
    Some(match rest {
        [] | [Some(Value::Null)] => None,
        [Some(Value::Object(zone))] if zone.class.is_instance_of("DateTimeZone") => {
            Some(super::read_timezone(zone).ok()?)
        }
        _ => return None,
    })
}

pub(super) fn quiet_format(
    env: &mut dyn phera_extension_api::MethodEnv,
    _: This<'_>,
    class: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let [Some(format), Some(input), rest @ ..] = args else {
        return None;
    };
    let format = format.as_str_bytes()?;
    let input = input.as_str_bytes()?;
    if input.contains(&0) || !env.can_allocate(class) {
        return None;
    }
    let zone = quiet_zone(rest)?;
    // With a validated zone parsing can only succeed or record parse errors.
    match parse_in_zone(env.native(), input, Ok(zone), Some(format)).ok()? {
        Err(_) => Some(Value::Bool(false)),
        Ok(date) => {
            let object = env.allocate(class)?;
            date.initialize(&object);
            Some(Value::Object(object))
        }
    }
}

pub fn diagnostic(input: &[u8], error: &(usize, String)) -> String {
    let byte = parse::trim(input)
        .get(error.0)
        .copied()
        .filter(|b| *b != 0)
        .unwrap_or(b' ');
    let shown = input.split(|b| *b == 0).next().unwrap_or_default();
    let (shown, character) = (String::from_utf8_lossy(shown), [byte]);
    format!(
        "Failed to parse time string ({shown}) at position {} ({}): {}",
        error.0,
        String::from_utf8_lossy(&character),
        error.1
    )
}

/// Only commit a constructor that needs no conversions, parser diagnostics
/// or callbacks. In particular a failed reinitialization must still clear
/// the old state and throw through the ordinary constructor.
pub(super) fn quiet_construct(
    env: &mut dyn phera_extension_api::MethodEnv,
    this: This<'_>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let object = this?;
    let (input, rest) = match args {
        [] => (b"now".as_slice(), &[][..]),
        [Some(input), rest @ ..] => (input.as_str_bytes()?, rest),
        _ => return None,
    };
    let complete = Complete::parse(None, input)?;
    let timezone = quiet_zone(rest)?;
    complete
        .resolve(env.native(), Ok(timezone))
        .ok()?
        .initialize(object);
    Some(Value::Null)
}

pub fn construct(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let input = args::bytes(arguments, 0);
    *object.native.borrow_mut() = None;
    match parse_input(
        context,
        input,
        args::object(arguments, 1).map(|o| o.as_ref()),
        None,
    )? {
        Ok(date) => {
            date.initialize(object);
            Ok(Value::Null)
        }
        Err(error) => Err(NativeError::throw(
            "DateMalformedStringException",
            diagnostic(input, &error),
        )),
    }
}

pub fn create(
    context: &mut dyn Context,
    arguments: &[Value],
    class: &str,
    site: &str,
    formatted: bool,
) -> NativeResult {
    let index = usize::from(formatted);
    let input = args::bytes(arguments, index);
    if formatted && input.contains(&0) {
        return Err(NativeError::value_error(format!(
            "{site}(): Argument #2 ($datetime) must not contain any null bytes"
        )));
    }
    let timezone = args::object(arguments, index + 1).map(|object| object.as_ref());
    let format = formatted.then(|| args::bytes(arguments, 0));
    match parse_input(context, input, timezone, format)? {
        Ok(date) => date.make(context, class),
        Err(_) => Ok(Value::Bool(false)),
    }
}

type FirstError = (usize, String);

pub(super) fn parse_input(
    context: &mut dyn Context,
    input: &[u8],
    timezone: Option<&Object>,
    format: Option<&[u8]>,
) -> Result<Result<Instant, FirstError>, NativeError> {
    let timezone =
        timezone
            .map(|object| {
                state(object, "DateTimeZone").map_err(|_| NativeError::error(
            "The DateTimeZone object has not been correctly initialized by its constructor",
        ))
            })
            .transpose();
    parse_in_zone(context, input, timezone, format)
}

/// Inputs that can be resolved without running the relative-date grammar.
enum Complete {
    Timestamp(i64),
    Calendar(complete::Complete),
    Now,
}

impl Complete {
    fn parse(format: Option<&[u8]>, input: &[u8]) -> Option<Self> {
        if format.is_none() {
            if matches!(input, b"" | b"now") {
                return Some(Self::Now);
            }
            // Keep fractions, explicit plus signs and long padded numbers
            // on the grammar path.
            if let Some(seconds) = input.strip_prefix(b"@")
                && seconds.len() <= 20
                && !seconds.starts_with(b"+")
            {
                return std::str::from_utf8(seconds)
                    .ok()?
                    .parse()
                    .ok()
                    .map(Self::Timestamp);
            }
        }
        complete_datetime(format, input).map(Self::Calendar)
    }

    fn resolve(
        self,
        context: &mut dyn phera_extension_api::NativeEnv,
        timezone: Result<Option<ZoneKind>, NativeError>,
    ) -> Result<Instant, NativeError> {
        context.state().slot_or_default::<LastErrors>().0 = None;
        // Even a timestamp, which always uses a zero offset, must reject
        // an uninitialized DateTimeZone.
        let timezone = timezone?;
        let zone = || timezone.unwrap_or_else(|| ZoneKind::Identifier(zone::current(context)));
        Ok(match self {
            Self::Timestamp(timestamp) => Instant::new(timestamp, 0, ZoneKind::Fixed(0)),
            Self::Calendar(date) => {
                let zone = date.suffix.map_or_else(zone, complete::Suffix::zone);
                Instant::from_complete(date.civil, date.micros, zone)
            }
            Self::Now => {
                let zone = zone();
                let (timestamp, micros) = clock();
                Instant::new(timestamp, micros, zone)
            }
        })
    }
}

pub(super) fn parse_in_zone(
    context: &mut dyn phera_extension_api::NativeEnv,
    input: &[u8],
    timezone: Result<Option<ZoneKind>, NativeError>,
    format: Option<&[u8]>,
) -> Result<Result<Instant, FirstError>, NativeError> {
    if let Some(complete) = Complete::parse(format, input) {
        return complete.resolve(context, timezone).map(Ok);
    }
    let parsed = if let Some(format) = format {
        let parsed = parse_format::parse(format, input);
        State {
            weekday: parsed.weekday,
            behavior: WeekdayBehavior::OnOrAfter,
            parsed,
            ..State::default()
        }
    } else {
        parse::parse(input)
    };
    remember(context, &parsed.parsed);
    if let Some(error) = parsed.parsed.errors.first() {
        return Ok(Err(error.clone()));
    }
    let explicit = parsed.parsed.zone.as_ref().and_then(ZoneKind::parsed);
    let base = if let Some(zone) = timezone? {
        zone
    } else if let Some(zone @ ZoneKind::Identifier(_)) = &explicit {
        zone.clone()
    } else {
        ZoneKind::Identifier(zone::current(context))
    };
    Ok(Ok(resolve(parsed, base, explicit)))
}

/// `createFromFormat()` reads what [`complete::parse`] does only when the
/// format asks for just those fields.
fn complete_datetime(format: Option<&[u8]>, input: &[u8]) -> Option<complete::Complete> {
    match format {
        None => {}
        Some(b"Y-m-d H:i:s") if input.len() == 19 && input[10] == b' ' => {}
        Some(b"Y-m-d H:i:s.u") if input.len() == 26 && input[10] == b' ' && input[19] == b'.' => {
            // Six digits, and no shorter fraction with a zone behind it.
            return complete::parse(input).filter(|date| date.suffix.is_none());
        }
        Some(_) => return None,
    }
    complete::parse(input)
}

fn clock() -> (i64, i64) {
    let clock = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    (clock.as_secs() as i64, i64::from(clock.subsec_micros()))
}

fn resolve(mut parsed: State, base: ZoneKind, explicit: Option<ZoneKind>) -> Instant {
    let (timestamp, micros) = clock();
    let base_civil = local_civil(timestamp, base.local_offset(timestamp).seconds);
    let daylight = matches!(explicit, Some(ZoneKind::Identifier(_))).then_some(true);
    let zone = explicit.unwrap_or(base);
    let has_fields = parsed.parsed.fields.iter().any(Option::is_some);
    parsed
        .parsed
        .microsecond
        .get_or_insert(if has_fields { 0 } else { micros });
    Instant::from_parsed(&parsed, zone, base_civil, daylight)
}

/// `createFromTimestamp()` of an integer. A float has a range to check.
pub(super) fn quiet_from_timestamp(
    env: &mut dyn phera_extension_api::MethodEnv,
    _: This<'_>,
    class: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let [Some(Value::Int(timestamp))] = args else {
        return None;
    };
    let object = env.allocate(class)?;
    Instant::new(*timestamp, 0, ZoneKind::Fixed(0)).initialize(&object);
    Some(Value::Object(object))
}

pub fn from_timestamp(
    context: &mut dyn Context,
    arguments: &[Value],
    class: &str,
    declaring: &str,
) -> NativeResult {
    let (timestamp, micros) = match arguments[0] {
        Value::Int(timestamp) => (timestamp, 0),
        Value::Double(value) if (i64::MIN as f64..-(i64::MIN as f64)).contains(&value.get()) => {
            let fraction = (value.get().fract() * 1_000_000.0).round() as i64;
            (
                (value.get() as i64).wrapping_add(fraction.div_euclid(1_000_000)),
                fraction.rem_euclid(1_000_000),
            )
        }
        Value::Double(value) => {
            let shown = php_g(value.get());
            let bounds = format!("{} and {}.999999", i64::MIN, i64::MAX);
            return Err(NativeError::throw(
                "DateRangeError",
                format!(
                    "{declaring}::createFromTimestamp(): Argument #1 ($timestamp) must be a finite \
                 number between {bounds}, {shown} given"
                ),
            ));
        }
        _ => {
            return Err(NativeError::type_error(
                "Expected an int or float timestamp",
            ));
        }
    };
    Instant::new(timestamp, micros, ZoneKind::Fixed(0)).make(context, class)
}

fn php_g(value: f64) -> String {
    if value.is_nan() {
        return "NAN".into();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-INF"
        } else {
            "INF"
        }
        .into();
    }
    let formatted = format!("{value:.5e}");
    let (mantissa, exponent) = formatted.split_once('e').expect("scientific notation");
    let exponent: i32 = exponent.parse().expect("numeric exponent");
    let trimmed = mantissa.trim_end_matches('0').trim_end_matches('.');
    let decimal = if trimmed.contains('.') { "" } else { ".0" };
    format!("{trimmed}{decimal}e{exponent:+03}")
}

/// `createFromInterface()` and its older forms copy an initialized date.
/// `target` is the class the parameter accepts.
fn quiet_copy(
    env: &mut dyn phera_extension_api::MethodEnv,
    class: &str,
    args: &[Option<Value>],
    target: &str,
) -> Option<Value> {
    let [Some(Value::Object(source))] = args else {
        return None;
    };
    if !source.class.is_instance_of(target) {
        return None;
    }
    let date = Instant::read(source).ok()?;
    let object = env.allocate(class)?;
    date.initialize(&object);
    Some(Value::Object(object))
}

pub(super) fn quiet_from_interface(
    env: &mut dyn phera_extension_api::MethodEnv,
    _: This<'_>,
    class: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    quiet_copy(env, class, args, super::instant::INTERFACE)
}

pub(super) fn quiet_from_mutable(
    env: &mut dyn phera_extension_api::MethodEnv,
    _: This<'_>,
    class: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    quiet_copy(env, class, args, super::instant::MUTABLE)
}

pub(super) fn quiet_from_immutable(
    env: &mut dyn phera_extension_api::MethodEnv,
    _: This<'_>,
    class: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    quiet_copy(env, class, args, super::instant::IMMUTABLE)
}

pub fn from_object(context: &mut dyn Context, arguments: &[Value], class: &str) -> NativeResult {
    let source = args::object(arguments, 0).expect("date object");
    Instant::read(source)?.make(context, class)
}
