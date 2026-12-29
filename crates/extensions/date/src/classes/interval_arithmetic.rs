//! `PT24H` adds 24 elapsed hours, while `P1D` advances one calendar day.

use phera_extension_api::{Context, Flag, MethodEnv, NativeError, NativeResult, Value, args};

use super::{
    This,
    instant::Instant,
    interval::{Arithmetic, CLASS, Interval, Relative},
    interval_diff, receiver, store,
};
use crate::parse::state::State;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Add,
    Subtract,
}

pub fn add(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    change(context, this, arguments, Direction::Add, false)
}

pub fn sub(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    change(context, this, arguments, Direction::Subtract, false)
}

pub fn sub_function(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    change(
        context,
        args::object(arguments, 0),
        &arguments[1..],
        Direction::Subtract,
        true,
    )
}

pub(super) fn quiet_add(
    env: &mut dyn MethodEnv,
    this: This<'_>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    quiet_change(env, this, args, Direction::Add)
}

pub(super) fn quiet_sub(
    env: &mut dyn MethodEnv,
    this: This<'_>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    quiet_change(env, this, args, Direction::Subtract)
}

fn quiet_change(
    env: &mut dyn MethodEnv,
    this: This<'_>,
    args: &[Option<Value>],
    direction: Direction,
) -> Option<Value> {
    let [Some(Value::Object(interval))] = args else {
        return None;
    };
    let object = this?;
    let mut date = Instant::read(object).ok()?;
    {
        let interval = Interval::borrow(interval).ok()?;
        if direction == Direction::Subtract && interval.special() {
            return None;
        }
        apply(&mut date, &interval, direction);
    }
    date.quiet_changed(env, object)
}

fn change(
    context: &mut dyn Context,
    this: This<'_>,
    arguments: &[Value],
    direction: Direction,
    procedural: bool,
) -> NativeResult {
    let object = receiver(this)?;
    let mut date = Instant::read(object)?;
    let interval = Interval::borrow(args::object(arguments, 0).expect("interval argument"))?;
    if direction == Direction::Subtract && interval.special() {
        drop(interval);
        let reason = "Only non-special relative time specifications are supported for subtraction";
        if procedural {
            context.warning(format!("date_sub(): {reason}"));
            return Ok(Value::Object(object.clone()));
        }
        return Err(NativeError::throw(
            "DateInvalidOperationException",
            format!("{}::sub(): {reason}", date.base_class()),
        ));
    }
    apply(&mut date, &interval, direction);
    drop(interval);
    date.changed(context, object)
}

fn apply(date: &mut Instant, interval: &Interval, direction: Direction) {
    if interval.special() {
        apply_relative(date, interval.relative);
        return;
    }
    let positive = (interval.invert == 0) == (direction == Direction::Add);
    let sign: i64 = if positive { 1 } else { -1 };
    let [years, months, days, hours, minutes, seconds, micros] = interval.relative.delta;
    if interval.arithmetic == Arithmetic::Civil {
        let delta = interval
            .relative
            .delta
            .map(|field| field.wrapping_mul(sign));
        apply_relative(
            date,
            Relative {
                delta,
                ..Relative::default()
            },
        );
        return;
    }
    if [years, months, days] != [0; 3] {
        let delta = [years, months, days, 0, 0, 0, 0].map(|field| field.wrapping_mul(sign));
        apply_relative(
            date,
            Relative {
                delta,
                ..Relative::default()
            },
        );
    }
    let seconds = hours
        .wrapping_mul(3600)
        .wrapping_add(minutes.wrapping_mul(60))
        .wrapping_add(seconds)
        .wrapping_add(micros.div_euclid(1_000_000));
    date.set_timestamp(date.timestamp.wrapping_add(seconds.wrapping_mul(sign)));
    if micros != 0 {
        let fraction = date.micros + micros.rem_euclid(1_000_000) * sign;
        date.wall(date.civil(), fraction, Some(date.offset.daylight), false);
    }
}

pub fn apply_relative(date: &mut Instant, relative: Relative) {
    let mut relative = State::from(relative);
    relative.parsed.microsecond = Some(date.micros);
    date.apply(&relative, date.civil(), Some(date.offset.daylight), None);
}

pub fn diff(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let date = Instant::borrow(receiver(this)?)?;
    let target = Instant::borrow(args::object(arguments, 0).expect("target date"))?;
    let absolute = args::bool(arguments, 1).unwrap_or(false);
    Interval::from_difference(interval_diff::difference(&date, &target, absolute)).make(context)
}

/// `diff()` between two initialized dates only makes the interval's object.
pub(super) fn quiet_diff(
    env: &mut dyn MethodEnv,
    this: This<'_>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let (target, absolute) = match args {
        [Some(Value::Object(target))] => (target, false),
        [Some(Value::Object(target)), Some(Value::Boolean(absolute))] => {
            (target, *absolute == Flag::True)
        }
        _ => return None,
    };
    let interval = {
        let date = Instant::borrow(this?).ok()?;
        let target = Instant::borrow(target).ok()?;
        Interval::from_difference(interval_diff::difference(&date, &target, absolute))
    };
    let object = env.allocate(CLASS)?;
    store(&object, interval);
    Some(Value::Object(object))
}
