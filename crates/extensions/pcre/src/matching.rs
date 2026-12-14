//! `preg_match` and `preg_match_all`.
//!
//! ```php
//! preg_match('/(\d+)/', 'ab 12 cd 34', $m);       // 1, $m = ['12', '12']
//! preg_match_all('/\d+/', 'ab 12 cd 34', $m);     // 2, $m = [['12', '34']]
//! preg_match('/\d+/', 'ab 12 cd 34', $m, 0, -2);  // 1, $m = ['34']
//! ```

use std::{cell::RefCell, rc::Rc};

use crate::errors::Error;
use crate::flags::{self, CaptureFlags, Order};
use crate::scan::Scanner;
use crate::{cache, errors, matches};
use phera_extension_api::{InternedStr, NativeEnv, NativeError, NativeResult, StrRef, Value, args};

pub(crate) fn single(context: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    run(context, arguments, Function::Match)
}

pub(crate) fn all(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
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

    /// How many matches to look for.
    fn limit(self) -> usize {
        match self {
            Self::Match => 1,
            Self::MatchAll => usize::MAX,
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
            omitted_captures: arguments.len() < 3,
        },
    )
}

/// Bound PHP values and register windows share the scanner and capture writer.
struct MatchArguments<'a> {
    pattern: &'a Value,
    subject: StrRef<'a>,
    captures: Option<&'a Rc<RefCell<Value>>>,
    flags: i64,
    offset: i64,
    omitted_captures: bool,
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
    // PHP empties `$matches` before anything can fail. Only the failures
    // below leave it at that; every other path assigns the result once, as
    // nothing in between can observe `$matches`.
    let empty_matches = || {
        if let Some(cell) = args.captures {
            *cell.borrow_mut() = Value::empty_array();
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
    let mut scanner = Scanner::new(&compiled, subject.as_bytes(), position);
    let Some(captures) = args.captures else {
        let count = scanner.count_up_to(function.limit()).and_then(|count| {
            if function == Function::Match && args.omitted_captures {
                scanner.check_empty_retry()?;
            }
            Ok(count)
        });
        return Ok(match count {
            Ok(count) => Value::Int(count as i64),
            Err(error) => {
                errors::set(context, error);
                Value::Bool(false)
            }
        });
    };
    let capture_flags = CaptureFlags::parse(flags);
    let row = |locations: &pcre2::bytes::CaptureLocations, mark: Option<&[u8]>| {
        matches::row_from_locations(subject, locations, &compiled, capture_flags, mark)
    };
    let Some(order) = order else {
        let found = scanner.next_with_mark(|locations, mark| {
            if flags == 0
                && compiled.named_groups == 0
                && mark.is_none()
                && crate::scan::matched_groups(locations) == 2
                && let Some((start, end)) = locations.get(0)
                && end - start <= 32
                && locations.get(1) == Some((start, end))
            {
                return context
                    .state()
                    .slot_or_default::<matches::CapturePairs>()
                    .row(&subject.as_bytes()[start..end]);
            }
            row(locations, mark)
        });
        let (count, row) = match found {
            Some(Ok(row)) => (Value::Int(1), row),
            None => (Value::Int(0), Value::empty_array()),
            Some(Err(error)) => {
                errors::set(context, error);
                (Value::Bool(false), Value::empty_array())
            }
        };
        *captures.borrow_mut() = row;
        return Ok(count);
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
            // Store spans for all matches in one buffer for transposition.
            let mut spans = Vec::new();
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
