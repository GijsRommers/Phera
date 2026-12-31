//! Splitting strings: `explode(",", "a,b")` is `["a", "b"]`.

use phera_extension_api::{
    DependsOn, FunctionEntry, InPlace, NativeEnv, NativeError, NativeResult, Param, ParamType,
    Value, args,
};

use super::{buffer, filled, find, join};
use crate::arrays::list;

/// These read their arguments where the caller put them.
pub(super) const IN_PLACE: &[InPlace] = &[("str_split", str_split)];

pub(super) const FUNCTIONS: &[FunctionEntry] =
    &[join::IMPLODE, join::JOIN, EXPLODE, STR_REPEAT, STR_SPLIT];

/// `explode(string $separator, string $string, int $limit = PHP_INT_MAX):
/// array`, the parts between the separators.
///
/// A positive limit caps the number of parts, the last one holding the
/// rest; 0 counts as 1. A negative limit drops that many parts at the end.
///
/// ```php
/// explode(",", "a,b,c");     // ["a", "b", "c"]
/// explode(",", "a,b,c", 2);  // ["a", "b,c"]
/// explode(",", "a,b,c", -1); // ["a", "b"]
/// ```
const EXPLODE: FunctionEntry = FunctionEntry::lean(
    "explode",
    &[
        Param::new("separator", ParamType::String),
        Param::new("string", ParamType::String),
        Param::new("limit", ParamType::Int).optional(),
    ],
    explode,
)
.depends_on(DependsOn::Arguments);

fn explode(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let separator = args::bytes(arguments, 0);
    let string = args::bytes(arguments, 1);
    let limit = args::int(arguments, 2).unwrap_or(i64::MAX);
    explode_bytes(separator, string, limit).map(Value::from)
}

pub fn explode_bytes(
    separator: &[u8],
    string: &[u8],
    limit: i64,
) -> Result<phera_extension_api::PhpArray, NativeError> {
    if separator.is_empty() {
        return Err(NativeError::value_error(
            "explode(): Argument #1 ($separator) must not be empty",
        ));
    }
    let most_parts = if limit < 0 {
        usize::MAX
    } else {
        limit.max(1) as usize
    };
    let parts = || {
        let mut remaining = most_parts;
        let mut rest = Some(string);
        std::iter::from_fn(move || {
            let part = rest.take()?;
            if remaining > 1
                && let Some(position) = find(part, separator)
            {
                remaining -= 1;
                rest = Some(&part[position + separator.len()..]);
                return Some(&part[..position]);
            }
            Some(part)
        })
    };
    if limit < 0 {
        // The discarded suffix must not allocate PHP strings.
        let keep = parts()
            .count()
            .saturating_sub(limit.unsigned_abs() as usize);
        return Ok(phera_extension_api::PhpArray::from_values(
            parts().take(keep).map(Value::from),
            keep,
        ));
    }
    // Counting one byte is far cheaper than growing the array.
    let capacity = match separator {
        [byte] => most_parts.min(memchr::memchr_iter(*byte, string).count() + 1),
        _ => 1,
    };
    Ok(phera_extension_api::PhpArray::from_values(
        parts().map(Value::from),
        capacity,
    ))
}

/// `str_repeat(string $string, int $times): string`
///
/// ```php
/// str_repeat("ab", 3); // "ababab"
/// ```
const STR_REPEAT: FunctionEntry = FunctionEntry::lean(
    "str_repeat",
    &[
        Param::new("string", ParamType::String),
        Param::new("times", ParamType::Int),
    ],
    str_repeat,
)
.depends_on(DependsOn::Arguments);

fn str_repeat(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    let length = repeated_length(string, args::int(arguments, 1).unwrap_or_default())?;
    filled(length, |result| repeat(result, string))
}

/// The length of `string` repeated `times` times, or PHP's error.
fn repeated_length(string: &[u8], times: i64) -> Result<usize, NativeError> {
    let Ok(times) = usize::try_from(times) else {
        return Err(NativeError::value_error(
            "str_repeat(): Argument #2 ($times) must be greater than or equal to 0",
        ));
    };
    string
        .len()
        .checked_mul(times)
        .ok_or_else(|| NativeError::error("String size exceeds the maximum allowed size"))
}

/// Fills `result`, a multiple of its length, with `string`.
fn repeat(result: &mut [u8], string: &[u8]) {
    match string {
        // An empty string repeated PHP_INT_MAX times is empty at once.
        _ if result.is_empty() => {}
        [byte] => result.fill(*byte),
        // Doubling what is there already: a few long copies instead of
        // `times` short ones.
        _ => {
            result[..string.len()].copy_from_slice(string);
            let mut done = string.len();
            while done < result.len() {
                let take = done.min(result.len() - done);
                result.copy_within(..take, done);
                done += take;
            }
        }
    }
}

pub fn repeat_bytes(string: &[u8], times: i64) -> Result<Vec<u8>, NativeError> {
    let length = repeated_length(string, times)?;
    let mut result = buffer(length)?;
    result.resize(length, 0);
    repeat(&mut result, string);
    Ok(result)
}

/// `str_split(string $string, int $length = 1): array`, the string in
/// pieces of `$length` bytes; the last one may be shorter.
///
/// ```php
/// str_split("abcde", 2); // ["ab", "cd", "e"]
/// str_split("");         // [] since PHP 8.2
/// ```
const STR_SPLIT: FunctionEntry = FunctionEntry::lean(
    "str_split",
    &[
        Param::new("string", ParamType::String),
        Param::new("length", ParamType::Int).optional(),
    ],
    str_split,
);

fn str_split(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    let length = args::int(arguments, 1).unwrap_or(1);
    if length < 1 {
        return Err(NativeError::value_error(
            "str_split(): Argument #2 ($length) must be greater than 0",
        ));
    }
    let pieces = args::bytes(arguments, 0).chunks(length as usize);
    Ok(Value::from(list(pieces.map(Value::from))))
}
