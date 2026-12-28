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
use pcre2::bytes::CaptureLocations;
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
    let mut pieces = Vec::new();
    let mut previous_end = 0;
    errors::set(context, Error::None);
    if pieces_left.is_none_or(|left| left > 1) {
        // Only emitted fields count toward the limit. Delimiter captures
        // and empty fields suppressed by NO_EMPTY do not consume it.
        let mut emit = |(start, end), locations: Option<&CaptureLocations>| {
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
            if flags.delimiters
                && let Some(locations) = locations
            {
                for index in 1..matched_groups(locations) {
                    let span = locations.get(index);
                    if !flags.no_empty || span.is_some_and(|(start, end)| start != end) {
                        pieces.push(matches::captured(subject, span, capture_flags));
                    }
                }
            }
            previous_end = end;
            pieces_left.is_none_or(|left| left > 1)
        };
        if let Some(spans) = compiled.run_spans(subject.as_bytes()) {
            for span in spans {
                if !emit(span, None) {
                    break;
                }
            }
        } else {
            let mut scanner = Scanner::new(&compiled, subject.as_bytes(), 0);
            while let Some(found) =
                scanner.next_with(|locations, _, _, span| emit(span, Some(locations)))
            {
                match found {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(error) => {
                        errors::set(context, error);
                        return Ok(Value::Bool(false));
                    }
                }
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
