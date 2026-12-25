//! `preg_split`.
//!
//! ```php
//! preg_split('/,/', 'a,b,,c');                              // ['a', 'b', '', 'c']
//! preg_split('/,/', 'a,b,,c', -1, PREG_SPLIT_NO_EMPTY);     // ['a', 'b', 'c']
//! preg_split('/(,)/', 'a,b', -1, PREG_SPLIT_DELIM_CAPTURE); // ['a', ',', 'b']
//! preg_split('/,/', 'a,b,c', 2);                            // ['a', 'b,c']
//! ```

use crate::errors::Error;
use crate::flags::{CaptureFlags, SplitFlags};
use crate::scan::{Scanner, matched_groups};
use crate::{cache, errors, matches};
use phera_extension_api::{InternedStr, NativeEnv, NativeResult, StrRef, Value, args};

pub(crate) fn split(context: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    let Some(compiled) = cache::get_value(context, "preg_split", args::value(arguments, 0)) else {
        return Ok(Value::Bool(false));
    };
    let subject = args::string(arguments, 1).unwrap_or(StrRef::Interned(InternedStr::empty()));
    let flags = SplitFlags::parse(args::int(arguments, 3).unwrap_or(0));
    let capture_flags = CaptureFlags {
        offsets: flags.offsets,
        unmatched_null: false,
    };
    // The number of pieces, the last being the rest of the subject; -1 and
    // 0 mean no limit.
    let mut pieces_left = match args::int(arguments, 2).unwrap_or(-1) {
        -1 | 0 => None,
        limit => Some(limit),
    };
    let mut scanner = Scanner::new(&compiled, subject.as_bytes(), 0);
    let mut pieces = Vec::new();
    let mut previous_end = 0;
    errors::set(context, Error::None);
    while pieces_left.is_none_or(|left| left > 1) {
        match scanner.next_with(|locations, _, _, (start, end)| {
            if !flags.no_empty || start != previous_end {
                pieces.push(matches::captured(
                    subject,
                    Some((previous_end, start)),
                    capture_flags,
                ));
                if let Some(left) = &mut pieces_left {
                    *left -= 1;
                }
            }
            if flags.delimiters {
                for index in 1..matched_groups(locations) {
                    let span = locations.get(index);
                    if !flags.no_empty || span.is_some_and(|(start, end)| start != end) {
                        pieces.push(matches::captured(subject, span, capture_flags));
                    }
                }
            }
            previous_end = end;
        }) {
            Some(Ok(())) => {}
            None => break,
            Some(Err(error)) => {
                errors::set(context, error);
                return Ok(Value::Bool(false));
            }
        }
    }
    if !flags.no_empty || previous_end != subject.len() {
        pieces.push(matches::captured(
            subject,
            Some((previous_end, subject.len())),
            capture_flags,
        ));
    }
    Ok(matches::list(pieces))
}
