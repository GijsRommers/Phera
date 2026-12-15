//! Kernels for dates: formatting, parsing and the clock.

use phera_ext_date::ZoneKind;
use phera_ext_date::frameless as date_kernels;
use phera_ext_date::zone::Zone;
use phera_value::{Object, Value};
use phera_vm::word_vm::{WordVal, WordVm};

use super::host_state;
use super::strings::{optional_int, text};

/// Longer results are formatted again into a growing buffer.
const LONGEST: usize = 128;

/// `date_default_timezone_get()`: what the program set, or UTC.
fn zone(vm: &mut WordVm<'_>) -> Zone {
    host_state(vm)
        .request
        .slot::<Zone>()
        .cloned()
        .unwrap_or_default()
}

fn timestamp_or_now(vm: &WordVm<'_>, word: WordVal) -> Option<i64> {
    Some(optional_int(vm, word)?.unwrap_or_else(date_kernels::time))
}

fn formatted(vm: &mut WordVm<'_>, long: Value) -> Option<WordVal> {
    Some(vm.heap.strings.create(long.as_str_bytes()?))
}

pub(super) fn date(
    vm: &mut WordVm<'_>,
    format: WordVal,
    timestamp: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let timestamp = timestamp_or_now(vm, timestamp)?;
    let zone = zone(vm);
    let format = text(vm, format)?;
    let mut out = [0; LONGEST];
    match date_kernels::date_into(&format, timestamp, &zone, &mut out) {
        Some(short) => Some(vm.heap.strings.create(short)),
        None => {
            let long = date_kernels::date(&format, timestamp, &zone);
            formatted(vm, long)
        }
    }
}

pub(super) fn gmdate(
    vm: &mut WordVm<'_>,
    format: WordVal,
    timestamp: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let timestamp = timestamp_or_now(vm, timestamp)?;
    let format = text(vm, format)?;
    let mut out = [0; LONGEST];
    match date_kernels::gmdate_into(&format, timestamp, &mut out) {
        Some(short) => Some(vm.heap.strings.create(short)),
        None => {
            let long = date_kernels::gmdate(&format, timestamp);
            formatted(vm, long)
        }
    }
}

/// `$date->format($format)`.
pub(super) fn format(
    vm: &mut WordVm<'_>,
    this: WordVal,
    format: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let object = vm.host_state_of::<Object>(this)?;
    if *text(vm, format)? == *b"Y-m-d" {
        return civil(vm, this, WordVal::UNDEF, WordVal::UNDEF);
    }
    let format = text(vm, format)?;
    let mut out = [0; LONGEST];
    match date_kernels::datetime_format_into(&object, &format, &mut out).ok()? {
        Some(short) => Some(vm.heap.strings.create(short)),
        None => {
            let long = date_kernels::datetime_format(&object, &format).ok()?;
            formatted(vm, long)
        }
    }
}

/// `$date->format('Y-m-d')` from the date's own fields, without reading a
/// format.
pub(super) fn civil(vm: &mut WordVm<'_>, this: WordVal, _: WordVal, _: WordVal) -> Option<WordVal> {
    let object = vm.host_state_of::<Object>(this)?;
    let date = date_kernels::civil(&object).ok()?;
    if !(0..=9999).contains(&date.year) {
        let long = date_kernels::datetime_format(&object, b"Y-m-d").ok()?;
        return formatted(vm, long);
    }
    let digit = |number: i64| b'0' + (number % 10) as u8;
    let (y, m, d) = (date.year, date.month, date.day);
    let text = [
        digit(y / 1000),
        digit(y / 100),
        digit(y / 10),
        digit(y),
        b'-',
        digit(m / 10),
        digit(m),
        b'-',
        digit(d / 10),
        digit(d),
    ];
    Some(vm.heap.strings.create(&text))
}

pub(super) fn strtotime(
    vm: &mut WordVm<'_>,
    input: WordVal,
    base: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let base = timestamp_or_now(vm, base)?;
    let zone = zone(vm);
    let parsed = date_kernels::strtotime(&text(vm, input)?, base, &zone);
    Some(parsed.map_or(WordVal::FALSE, |timestamp| vm.heap.int(timestamp)))
}

pub(super) fn time(vm: &mut WordVm<'_>, extra: WordVal, _: WordVal, _: WordVal) -> Option<WordVal> {
    extra.is_undef().then(|| vm.heap.int(date_kernels::time()))
}

/// `microtime(true)`. Without the argument the result is a string.
pub(super) fn microtime(
    vm: &mut WordVm<'_>,
    as_float: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let as_float = vm.heap.deref(as_float).is_true();
    as_float.then(|| WordVal::float(date_kernels::microtime()))
}

/// `mktime($hour, $minute, $second)` of today.
pub(super) fn mktime(
    vm: &mut WordVm<'_>,
    hour: WordVal,
    minute: WordVal,
    second: WordVal,
) -> Option<WordVal> {
    let hour = vm.heap.as_int(vm.heap.deref(hour))?;
    let (minute, second) = (optional_int(vm, minute)?, optional_int(vm, second)?);
    let zone = zone(vm);
    let fields = [Some(hour), minute, second, None, None, None];
    let timestamp = date_kernels::mktime(&zone, date_kernels::time(), fields);
    Some(vm.heap.int(timestamp))
}

/// `timezone_offset_get($zone, $date)` and `$zone->getOffset($date)`.
pub(super) fn timezone_offset_get(
    vm: &mut WordVm<'_>,
    zone: WordVal,
    date: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let zone = vm.host_state_of::<Object>(vm.heap.deref(zone))?;
    let date = vm.host_state_of::<Object>(vm.heap.deref(date))?;
    let timestamp = date_kernels::timestamp(&date).ok()?;
    let state = zone.native.borrow();
    let zone = state.as_ref()?.downcast_ref::<ZoneKind>()?;
    Some(
        vm.heap
            .int(date_kernels::timezone_offset_get(zone, timestamp)),
    )
}

pub(super) fn get_timestamp(
    vm: &mut WordVm<'_>,
    this: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let object = vm.host_state_of::<Object>(this)?;
    let timestamp = date_kernels::timestamp(&object).ok()?;
    Some(vm.heap.int(timestamp))
}
