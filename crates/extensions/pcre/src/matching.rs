//! `preg_match` and `preg_match_all`.
//!
//! ```php
//! preg_match('/(\d+)/', 'ab 12 cd 34', $m);       // 1, $m = ['12', '12']
//! preg_match_all('/\d+/', 'ab 12 cd 34', $m);     // 2, $m = [['12', '34']]
//! preg_match('/\d+/', 'ab 12 cd 34', $m, 0, -2);  // 1, $m = ['34']
//! ```

use phera_extension_api::value::Shared;
use std::cell::RefCell;

use crate::errors::Error;
use crate::flags::{self, CaptureFlags, Order};
use crate::scan::Scanner;
use crate::{cache, errors, matches};
use phera_extension_api::{
    InternedStr, NativeEnv, NativeError, NativeResult, PhpArray, StrRef, Value, args,
};

pub(crate) fn single(context: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    // With no output argument, PHP still checks a retry after an empty
    // match for errors. No output cell, flags or offset need binding.
    if arguments.len() == 2 {
        let Some(compiled) = cache::get_value(context, "preg_match", args::value(arguments, 0))
        else {
            return Ok(Value::Bool(false));
        };
        let result = crate::frameless::predicate(&compiled, args::bytes(arguments, 1));
        return Ok(match result {
            Ok(hit) => {
                errors::set(context, Error::None);
                Value::Int(i64::from(hit))
            }
            Err(error) => {
                errors::set(context, error);
                Value::Bool(false)
            }
        });
    }
    run(context, arguments, Function::Match)
}

/// Three exact arguments. A compile warning needs the ordinary handler
/// and its PHP frame. A scan failure is a completed call returning false.
pub(crate) fn borrowed_single(
    state: &mut phera_extension_api::RequestState,
    pattern: StrRef<'_>,
    subject: StrRef<'_>,
    output: &RefCell<Value>,
) -> Option<Value> {
    let settings = *state.slot_or_default::<crate::settings::Settings>();
    let compiled = match pattern {
        StrRef::Interned(text) => cache::lookup_literal(text, settings),
        text => cache::lookup(text.as_bytes(), settings),
    }
    .ok()?;
    let result = crate::frameless::single(
        &compiled,
        subject.into(),
        0,
        CaptureFlags::default(),
        true,
        false,
    );
    let (answer, row, error) = match result {
        Ok((hit, row)) => (Value::Int(i64::from(hit)), row, Error::None),
        Err(error) => (Value::Bool(false), None, error),
    };
    *state.slot_or_default::<Error>() = error;
    matches::store(output, row.unwrap_or_default());
    Some(answer)
}

pub(crate) fn all(context: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    run(context, arguments, Function::MatchAll)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Function {
    Match,
    MatchAll,
}

impl Function {
    fn name(self) -> &'static str {
        match self {
            Self::Match => "preg_match",
            Self::MatchAll => "preg_match_all",
        }
    }

    /// The shape of `$matches` that the low byte of `$flags` asks for.
    fn order(self, bits: i64) -> Result<Option<Order>, NativeError> {
        match (self, bits & 0xff) {
            (Self::Match, 0) => Ok(None),
            (Self::MatchAll, 0 | flags::PATTERN_ORDER) => Ok(Some(Order::Pattern)),
            (Self::MatchAll, flags::SET_ORDER) => Ok(Some(Order::Set)),
            _ => Err(NativeError::value_error(format!(
                "{}(): Argument #4 ($flags) must be a PREG_* constant",
                self.name()
            ))),
        }
    }
}

fn run(
    context: &mut dyn NativeEnv,
    arguments: &[impl args::Slot],
    function: Function,
) -> NativeResult {
    execute(
        context,
        function,
        MatchArguments {
            pattern: args::value(arguments, 0),
            subject: args::string(arguments, 1).unwrap_or(StrRef::Interned(InternedStr::empty())),
            captures: args::reference(arguments, 2),
            flags: args::int(arguments, 3).unwrap_or(0),
            offset: args::int(arguments, 4).unwrap_or(0),
        },
    )
}

/// Bound PHP values and register windows share the scanner and capture writer.
struct MatchArguments<'a> {
    pattern: &'a Value,
    subject: StrRef<'a>,
    captures: Option<&'a Shared<RefCell<Value>>>,
    flags: i64,
    offset: i64,
}

#[inline(never)]
fn execute(
    context: &mut dyn NativeEnv,
    function: Function,
    args: MatchArguments<'_>,
) -> NativeResult {
    let name = function.name();
    let Some(compiled) = cache::get_value(context, name, args.pattern) else {
        return Ok(Value::Bool(false));
    };
    let offset = args.offset;
    if offset == i64::MIN {
        return Err(NativeError::value_error(format!(
            "{name}(): Argument #5 ($offset) must be greater than {}",
            i64::MIN
        )));
    }
    if let Some(cell) = args.captures {
        context.check_array_output(cell)?;
    }
    // PHP empties `$matches` before anything can fail. Only the failures
    // below leave it at that; every other path assigns the result once, as
    // nothing in between can observe `$matches`.
    let empty_matches = || {
        if let Some(cell) = args.captures {
            matches::store(cell, PhpArray::new());
        }
    };
    let flags = args.flags;
    let order = function.order(flags).inspect_err(|_| empty_matches())?;
    let subject = args.subject;
    // A negative offset counts from the end, and stops at the start.
    let position = if offset < 0 {
        subject.len().saturating_sub(offset.unsigned_abs() as usize)
    } else {
        offset as usize
    };
    if position > subject.len() {
        empty_matches();
        errors::set(context, Error::Internal);
        return Ok(Value::Bool(false));
    }
    errors::set(context, Error::None);
    let capture_flags = CaptureFlags::parse(flags);
    let Some(order) = order else {
        let result = crate::frameless::single(
            &compiled,
            subject.into(),
            position,
            capture_flags,
            args.captures.is_some(),
            false,
        );
        let (count, row) = match result {
            Ok((matched, row)) => (Value::Int(i64::from(matched)), row),
            Err(error) => {
                errors::set(context, error);
                (Value::Bool(false), None)
            }
        };
        if let Some(cell) = args.captures {
            matches::store(cell, row.unwrap_or_default());
        }
        return Ok(count);
    };
    let mut scanner = Scanner::new(&compiled, subject.as_bytes(), position);
    let Some(captures) = args.captures else {
        return Ok(match scanner.count_up_to(usize::MAX) {
            Ok(count) => Value::Int(count as i64),
            Err(error) => {
                errors::set(context, error);
                Value::Bool(false)
            }
        });
    };
    let row = |locations: &pcre2::bytes::CaptureLocations, mark: Option<&[u8]>| {
        matches::row_from_locations(subject, locations, &compiled, capture_flags, mark)
    };
    let mut count = 0;
    let mut error = None;
    let table = match order {
        Order::Set => matches::list(std::iter::from_fn(|| {
            match scanner.next_with_mark(row)? {
                Ok(row) => {
                    count += 1;
                    Some(row)
                }
                Err(failure) => {
                    error = Some(failure);
                    None
                }
            }
        })),
        Order::Pattern => {
            // Keep short scans inline. Grow only when the number of
            // matches times the number of groups exceeds eight.
            let mut spans = smallvec::SmallVec::<[Option<(usize, usize)>; 8]>::new();
            let mut marks = Vec::new();
            while let Some(found) = scanner.next_with_mark(|locations, mark| {
                spans.extend((0..locations.len()).map(|index| locations.get(index)));
                mark
            }) {
                match found {
                    Ok(mark) => {
                        if let Some(mark) = mark {
                            marks.push((count, mark));
                        }
                        count += 1;
                    }
                    Err(failure) => {
                        error = Some(failure);
                        break;
                    }
                }
            }
            matches::pattern_table(subject, &spans, &marks, &compiled, capture_flags)
        }
    };
    let result = match error {
        Some(error) => {
            errors::set(context, error);
            Value::Bool(false)
        }
        None => Value::Int(count as i64),
    };
    *captures.borrow_mut() = table;
    Ok(result)
}
