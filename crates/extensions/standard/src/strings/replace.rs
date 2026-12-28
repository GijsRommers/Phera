//! `str_replace("fox", "cat", "the fox")` is `"the cat"`.

use phera_extension_api::value::StringBuilder;
use phera_extension_api::{
    Context, FunctionEntry, LocalFuture, NativeError, NativeResult, Param, ParamType, PhpArray,
    PhpString, Registry, Value, args, finish_now,
};

use super::{CaseSensitivity, SHORT_HAYSTACK, check_size};
use crate::arguments::stringify;

pub(super) const FUNCTIONS: &[FunctionEntry] = &[STR_REPLACE, STR_IREPLACE];

/// Arrays without objects take a body that never waits; strings and arrays
/// of strings are replaced where they are.
pub(super) fn register_selectors(registry: &mut Registry) {
    registry.register_sync_selector("str_replace", |slots| {
        plain_window(slots).then_some(replace_plain)
    });
    registry.register_sync_selector("str_ireplace", |slots| {
        plain_window(slots).then_some(ireplace_plain)
    });
    registry.register_quiet("str_replace", |_, slots| {
        replace_strings(slots, CaseSensitivity::Sensitive)
    });
    registry.register_quiet("str_ireplace", |_, slots| {
        replace_strings(slots, CaseSensitivity::Insensitive)
    });
}

/// Arrays without objects: `str_replace(['-', '_'], ' ', $value)` calls no
/// `__toString()`.
fn plain_window(slots: &[Option<Value>]) -> bool {
    slots.len() == 3
        && slots.iter().all(|slot| match slot {
            Some(Value::Array(array)) => array
                .values()
                .all(|value| !matches!(value, Value::Object(_) | Value::Reference(_))),
            Some(Value::InternedStr(_) | Value::String(_)) => true,
            _ => false,
        })
}

fn replace_plain(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let name = "str_replace";
    let replaced = replace_with(context, arguments, name, CaseSensitivity::Sensitive);
    finish_now(replaced).map_err(|error| context.native_call_error(name, arguments, error))
}

fn ireplace_plain(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let name = "str_ireplace";
    let replaced = replace_with(context, arguments, name, CaseSensitivity::Insensitive);
    finish_now(replaced).map_err(|error| context.native_call_error(name, arguments, error))
}

/// The result for strings and arrays of strings, which need no conversion;
/// `None` leaves any other call, and every error, to the general body.
fn replace_strings(slots: &[Option<Value>], case: CaseSensitivity) -> Option<Value> {
    let [Some(search), Some(replace), Some(subject)] = slots else {
        return None;
    };
    if replace.is_array() && !search.is_array() {
        return None;
    }
    let Value::Array(subjects) = subject else {
        return replace_in_string(search, replace, subject, case);
    };
    let mut result = subjects.with_capacity_like(subjects.len());
    for (key, subject) in subjects.iter() {
        result.insert(key, replace_in_string(search, replace, subject, case)?);
    }
    Some(Value::from(result))
}

fn replace_in_string(
    search: &Value,
    replace: &Value,
    subject: &Value,
    case: CaseSensitivity,
) -> Option<Value> {
    let original = subject.as_str_bytes()?;
    let mut changed: Option<PhpString> = None;
    let mut replace_term = |needle: &[u8], replacement: &[u8]| {
        let text = changed.as_ref().map_or(original, PhpString::as_bytes);
        if let Some(result) = replace_all(case, &mut 0, text, needle, replacement).ok()? {
            changed = Some(result);
        }
        Some(())
    };
    match (search, replace) {
        (Value::Array(terms), Value::Array(replacements)) => {
            let mut replacements = replacements.values();
            for term in terms.values() {
                let replacement = match replacements.next() {
                    Some(replacement) => replacement.as_str_bytes()?,
                    None => b"",
                };
                replace_term(term.as_str_bytes()?, replacement)?;
            }
        }
        (Value::Array(terms), replacement) => {
            let replacement = replacement.as_str_bytes()?;
            for term in terms.values() {
                replace_term(term.as_str_bytes()?, replacement)?;
            }
        }
        (term, replacement) => replace_term(term.as_str_bytes()?, replacement.as_str_bytes()?)?,
    }
    Some(changed.map_or_else(|| subject.clone(), Value::from))
}

/// `str_replace(array|string $search, array|string $replace,
/// string|array $subject, &$count = null): string|array`
///
/// With arrays, each search string is replaced in turn, in the result of
/// the one before, so a replacement can be replaced again by a later
/// search. A missing replacement is the empty string. An array subject is
/// replaced in value by value, keeping its keys.
///
/// ```php
/// str_replace("fox", "cat", "the fox");      // "the cat"
/// str_replace(["a", "b"], ["b", "c"], "ab"); // "cc"
/// str_replace("a", "x", ["k" => "aa"], $n);  // ["k" => "xx"], and $n is 2
/// ```
const STR_REPLACE: FunctionEntry = FunctionEntry::asynchronous(
    "str_replace",
    &[
        Param::new("search", ParamType::ArrayOrString),
        Param::new("replace", ParamType::ArrayOrString),
        Param::new("subject", ParamType::ArrayOrString),
        Param::new("count", ParamType::Mixed).by_ref().optional(),
    ],
    str_replace,
);

fn str_replace(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        replace_with(
            context,
            &arguments,
            "str_replace",
            CaseSensitivity::Sensitive,
        )
        .await
        .map_err(|error| context.native_call_error("str_replace", &arguments, error))
    })
}

/// `str_ireplace()`, `str_replace()` finding the search strings in any
/// ASCII case.
///
/// ```php
/// str_ireplace("FOX", "cat", "the Fox"); // "the cat"
/// ```
const STR_IREPLACE: FunctionEntry = FunctionEntry::asynchronous(
    "str_ireplace",
    &[
        Param::new("search", ParamType::ArrayOrString),
        Param::new("replace", ParamType::ArrayOrString),
        Param::new("subject", ParamType::ArrayOrString),
        Param::new("count", ParamType::Mixed).by_ref().optional(),
    ],
    str_ireplace,
);

fn str_ireplace(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        replace_with(
            context,
            &arguments,
            "str_ireplace",
            CaseSensitivity::Insensitive,
        )
        .await
        .map_err(|error| context.native_call_error("str_ireplace", &arguments, error))
    })
}

async fn replace_with(
    context: &mut dyn Context,
    arguments: &[Value],
    function: &str,
    case: CaseSensitivity,
) -> NativeResult {
    let search = args::value(arguments, 0);
    let replace = args::value(arguments, 1);
    if !search.is_array() && replace.is_array() {
        return Err(NativeError::type_error(format!(
            "{function}(): Argument #2 ($replace) must be of type string \
             when argument #1 ($search) is a string"
        )));
    }
    let mut replacer = Replacer {
        search,
        replace,
        case,
        count: 0,
    };
    let result = replacer.subjects(context, args::value(arguments, 2)).await;
    if let Some(count) = args::reference(arguments, 3) {
        *count.borrow_mut() = Value::Int(replacer.count);
    }
    result
}

struct Replacer<'a> {
    search: &'a Value,
    replace: &'a Value,
    case: CaseSensitivity,
    count: i64,
}

impl Replacer<'_> {
    async fn subjects(&mut self, context: &mut dyn Context, subject: &Value) -> NativeResult {
        if let Value::Array(subjects) = subject {
            let mut result = PhpArray::new();
            for (key, subject) in subjects.iter() {
                let subject = stringify(context, subject).await?;
                let value = self.replace_subject(context, subject).await?;
                result.insert(key, Value::String(value));
            }
            Ok(Value::from(result))
        } else {
            let subject = stringify(context, subject).await?;
            Ok(Value::String(self.replace_subject(context, subject).await?))
        }
    }

    /// Convert array elements for each subject independently. A replacement
    /// may have side effects even when the corresponding search does not match.
    async fn replace_subject(
        &mut self,
        context: &mut dyn Context,
        mut subject: PhpString,
    ) -> Result<PhpString, NativeError> {
        if subject.is_empty() {
            return Ok(subject);
        }
        if let Value::Array(search) = self.search {
            let mut replacements = match self.replace {
                Value::Array(array) => Some(array.values()),
                _ => None,
            };
            for term in search.values() {
                let needle = stringify(context, term).await?;
                let replacement = match &mut replacements {
                    Some(values) => values.next(),
                    None => Some(self.replace),
                };
                let replacement = match replacement {
                    Some(value) => stringify(context, value).await?,
                    None => PhpString::from(""),
                };
                if !needle.is_empty()
                    && let Some(replaced) = replace_all(
                        self.case,
                        &mut self.count,
                        subject.as_bytes(),
                        &needle,
                        replacement.as_bytes(),
                    )?
                {
                    subject = replaced;
                    // PHP does not even convert the terms after this.
                    if subject.is_empty() {
                        break;
                    }
                }
            }
        } else {
            let needle = stringify(context, self.search).await?;
            let replacement = stringify(context, self.replace).await?;
            if !needle.is_empty()
                && let Some(replaced) = replace_all(
                    self.case,
                    &mut self.count,
                    subject.as_bytes(),
                    &needle,
                    replacement.as_bytes(),
                )?
            {
                subject = replaced;
            }
        }
        Ok(subject)
    }
}

pub fn replace_one(
    needle: &[u8],
    replacement: &[u8],
    subject: &[u8],
    count: &mut i64,
) -> Result<Option<PhpString>, NativeError> {
    replace_all(
        CaseSensitivity::Sensitive,
        count,
        subject,
        needle,
        replacement,
    )
}

/// The subject with every `needle` replaced, or `None` when there is
/// none, so an unchanged subject keeps sharing its bytes.
fn replace_all(
    case: CaseSensitivity,
    count: &mut i64,
    subject: &[u8],
    needle: &[u8],
    replacement: &[u8],
) -> Result<Option<PhpString>, NativeError> {
    if needle.is_empty() || needle.len() > subject.len() {
        return Ok(None);
    }
    if let ([search], [replacement]) = (needle, replacement) {
        let Some(first) = case.find(subject, needle) else {
            return Ok(None);
        };
        check_size(subject.len())?;
        let mut result = PhpString::from(subject);
        // A failed request-memory charge can leave the copy empty.
        if result.is_empty() {
            return Err(NativeError::error("Could not allocate string"));
        }
        let bytes = &mut result.make_mut_bytes()[first..];
        // Only ASCII letters have a second spelling differing by bit 5.
        *count += if case == CaseSensitivity::Insensitive && search.is_ascii_alphabetic() {
            replace_byte::<0xdf>(bytes, *search, *replacement)
        } else {
            replace_byte::<0xff>(bytes, *search, *replacement)
        };
        return Ok(Some(result));
    }
    if let [byte] = needle
        && (case == CaseSensitivity::Sensitive || !byte.is_ascii_alphabetic())
    {
        return replace_single(count, subject, *byte, replacement);
    }

    // Keep the cheap prefix test for adjacent matches, and prepare
    // the substring search only once when we have to scan ahead.
    if case == CaseSensitivity::Sensitive && subject.len() > SHORT_HAYSTACK {
        let finder = memchr::memmem::Finder::new(needle);
        return replace_matches(count, subject, needle.len(), replacement, |rest| {
            if rest.starts_with(needle) {
                Some(0)
            } else {
                finder.find(rest)
            }
        });
    }
    replace_matches(count, subject, needle.len(), replacement, |rest| {
        case.find(rest, needle)
    })
}

/// The number of one-byte hits gives the exact output length. In particular,
/// escaping punctuation needs no intermediate growth or per-hit size checks.
fn replace_single(
    count: &mut i64,
    subject: &[u8],
    search: u8,
    replacement: &[u8],
) -> Result<Option<PhpString>, NativeError> {
    let mut positions = memchr::memchr_iter(search, subject);
    let Some(first) = positions.next() else {
        return Ok(None);
    };
    // Count only the suffix. A sparse hit never rescans a long prefix.
    let hits = 1 + positions.clone().count();
    let length = (subject.len() - hits).saturating_add(hits.saturating_mul(replacement.len()));
    if length > super::MAX_STRING_BYTES {
        // Preserve the count reached at the point of the size error.
        return replace_matches(count, subject, 1, replacement, |rest| {
            memchr::memchr(search, rest)
        });
    }
    let mut result = StringBuilder::for_length(length)
        .ok_or_else(|| NativeError::error("Could not allocate string"))?;
    result.push(&subject[..first]);
    result.push(replacement);
    let mut next = first + 1;
    for at in positions {
        result.push(&subject[next..at]);
        result.push(replacement);
        next = at + 1;
    }
    result.push(&subject[next..]);
    *count += hits as i64;
    Ok(Some(result.finish()))
}

fn replace_matches(
    count: &mut i64,
    subject: &[u8],
    width: usize,
    replacement: &[u8],
    mut find: impl FnMut(&[u8]) -> Option<usize>,
) -> Result<Option<PhpString>, NativeError> {
    let mut result = StringBuilder::new();
    let mut rest = subject;
    while let Some(position) = find(rest) {
        check_size(
            result
                .len()
                .saturating_add(position)
                .saturating_add(replacement.len()),
        )?;
        if position != 0 {
            result.push(&rest[..position]);
        }
        result.push(replacement);
        rest = &rest[position + width..];
        *count += 1;
    }
    if rest.len() == subject.len() {
        return Ok(None);
    }
    check_size(result.len().saturating_add(rest.len()))?;
    if !rest.is_empty() {
        result.push(rest);
    }
    Ok(Some(result.finish()))
}

#[inline]
fn replace_byte<const MASK: u8>(bytes: &mut [u8], search: u8, replacement: u8) -> i64 {
    // check_size bounds the total at 2 GiB. Keep a local count so the
    // loop can compare and replace multiple bytes at a time.
    let mut hits = 0u32;
    for byte in bytes {
        let hit = *byte & MASK == search & MASK;
        *byte = if hit { replacement } else { *byte };
        hits += u32::from(hit);
    }
    i64::from(hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacement_matches_a_byte_at_a_time_scan() {
        let needles: &[&[u8]] = &[
            b"",
            b"a",
            b"AA",
            b"aaab",
            b"B\0",
            b"\0",
            b"\xff",
            b"\xff[",
            b"[",
            b"aaaaaaaaaaaaaaaaa",
            b"absent",
        ];
        for length in [0, 1, 15, 16, 255, 256, 257, 1024] {
            for pattern in [b"aaAab\0\xff[{".as_slice(), b"a", b"\xff[\0B"] {
                let subject: Vec<_> = pattern.iter().copied().cycle().take(length).collect();
                for &needle in needles {
                    for replacement in [b"".as_slice(), b"X", b"aaa", b"\0\xff"] {
                        for case in [CaseSensitivity::Sensitive, CaseSensitivity::Insensitive] {
                            check_replace(&subject, needle, replacement, case);
                        }
                    }
                }
            }
        }
    }

    fn check_replace(subject: &[u8], needle: &[u8], replacement: &[u8], case: CaseSensitivity) {
        let mut rest = subject;
        let mut expected = Vec::new();
        let mut hits = 0;
        while !rest.is_empty() {
            if !needle.is_empty()
                && rest.get(..needle.len()).is_some_and(|window| match case {
                    CaseSensitivity::Sensitive => window == needle,
                    CaseSensitivity::Insensitive => window.eq_ignore_ascii_case(needle),
                })
            {
                expected.extend_from_slice(replacement);
                rest = &rest[needle.len()..];
                hits += 1;
            } else {
                expected.push(rest[0]);
                rest = &rest[1..];
            }
        }
        let mut count = 7;
        let result = replace_all(case, &mut count, subject, needle, replacement).unwrap();
        assert_eq!(count, 7 + hits);
        assert_eq!(
            result.as_ref().map(PhpString::as_bytes),
            (hits != 0).then_some(expected.as_slice())
        );
    }
}
