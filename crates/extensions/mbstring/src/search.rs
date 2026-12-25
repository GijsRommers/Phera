//! Searching returns and takes character positions, not byte offsets:
//!
//! ```php
//! mb_strpos('éabc', 'b');          // 2 (strpos says 3)
//! mb_stripos('ΣΑΣ', 'σ', 1);       // 2: case-insensitive, by simple case folding
//! mb_strrchr('a/b/c', '/');        // "/c"
//! mb_strstr('user@host', '@', true); // "user"
//! mb_substr_count('ababab', 'ab'); // 3
//! ```
//!
//! Like PHP, every encoding is searched as UTF-8: both strings are converted
//! first, with each invalid sequence as the byte 0xFF, which no valid UTF-8
//! contains, so bad bytes only match bad bytes.

use std::borrow::Cow;

use phera_extension_api::value::TextKind;
use phera_extension_api::{
    FunctionEntry, NativeEnv, NativeError, NativeResult, Param, ParamType, Registry, StrRef, Value,
    args,
};

use crate::codec::{BAD, decode};
use crate::encoding::{self, Encoding};
use crate::text;
use crate::unicode::{self, Case};

pub fn register(registry: &mut Registry) {
    registry.function(FunctionEntry::lean("mb_strpos", POSITION, mb_strpos));
    registry.function(FunctionEntry::lean("mb_strrpos", POSITION, mb_strrpos));
    registry.function(FunctionEntry::lean("mb_stripos", POSITION, mb_stripos));
    registry.function(FunctionEntry::lean("mb_strripos", POSITION, mb_strripos));
    registry.function(FunctionEntry::lean("mb_strstr", PORTION, mb_strstr));
    registry.function(FunctionEntry::lean("mb_strrchr", PORTION, mb_strrchr));
    registry.function(FunctionEntry::lean("mb_stristr", PORTION, mb_stristr));
    registry.function(FunctionEntry::lean("mb_strrichr", PORTION, mb_strrichr));
    registry.function(FunctionEntry::lean(
        "mb_substr_count",
        MB_SUBSTR_COUNT,
        mb_substr_count,
    ));
}

#[derive(Clone, Copy)]
enum Search {
    First,
    Last,
    FirstFolded,
    LastFolded,
}

impl Search {
    fn reverse(self) -> bool {
        matches!(self, Self::Last | Self::LastFolded)
    }

    fn folded(self) -> bool {
        matches!(self, Self::FirstFolded | Self::LastFolded)
    }
}

const HAYSTACK: Param = Param::new("haystack", ParamType::String);
const NEEDLE: Param = Param::new("needle", ParamType::String);

const POSITION: &[Param] = &[
    HAYSTACK,
    NEEDLE,
    Param::new("offset", ParamType::Int).optional(),
    crate::ENCODING,
];

/// `mb_strpos(string $haystack, string $needle, int $offset = 0, ?string $encoding = null): int|false`
fn mb_strpos(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    position(ctx, a, "mb_strpos", Search::First)
}

/// `mb_strrpos(string $haystack, string $needle, int $offset = 0, ?string $encoding = null): int|false`
fn mb_strrpos(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    position(ctx, a, "mb_strrpos", Search::Last)
}

/// `mb_stripos(string $haystack, string $needle, int $offset = 0, ?string $encoding = null): int|false`
fn mb_stripos(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    position(ctx, a, "mb_stripos", Search::FirstFolded)
}

/// `mb_strripos(string $haystack, string $needle, int $offset = 0, ?string $encoding = null): int|false`
fn mb_strripos(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    position(ctx, a, "mb_strripos", Search::LastFolded)
}

fn position(ctx: &mut dyn NativeEnv, a: &[Value], function: &str, search: Search) -> NativeResult {
    let encoding = encoding::argument(ctx, a, 3, function)?;
    let offset = args::int(a, 2).unwrap_or(0);
    let found = if encoding == Encoding::Utf8 && matches!(search, Search::First) {
        mb_strpos_utf8(args::bytes(a, 0), args::bytes(a, 1), offset)?
    } else {
        position_bytes(
            args::bytes(a, 0),
            args::bytes(a, 1),
            offset,
            encoding,
            search,
            function,
            encoding == Encoding::Utf8 && both_ascii(a),
        )?
    };
    Ok(found.map_or(Value::Bool(false), |index| Value::Int(index as i64)))
}

pub fn mb_strpos_utf8(
    haystack: &[u8],
    needle: &[u8],
    offset: i64,
) -> Result<Option<usize>, NativeError> {
    position_bytes(
        haystack,
        needle,
        offset,
        Encoding::Utf8,
        Search::First,
        "mb_strpos",
        haystack.is_ascii() && needle.is_ascii(),
    )
}

fn position_bytes(
    haystack: &[u8],
    needle: &[u8],
    offset: i64,
    encoding: Encoding,
    search: Search,
    function: &str,
    ascii: bool,
) -> Result<Option<usize>, NativeError> {
    let haystack = searchable(haystack, encoding, search.folded(), ascii);
    let needle = searchable(needle, encoding, search.folded(), ascii);
    let found = find(&haystack, &needle, offset, search.reverse(), ascii).ok_or_else(|| {
        NativeError::value_error(format!(
            "{function}(): Argument #3 ($offset) must be contained in argument #1 ($haystack)"
        ))
    })?;
    Ok(found)
}

const PORTION: &[Param] = &[
    HAYSTACK,
    NEEDLE,
    Param::new("before_needle", ParamType::Bool).optional(),
    crate::ENCODING,
];

/// `mb_strstr(string $haystack, string $needle, bool $before_needle = false, ?string $encoding = null): string|false`
fn mb_strstr(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    portion(ctx, a, "mb_strstr", Search::First)
}

/// `mb_strrchr(string $haystack, string $needle, bool $before_needle = false, ?string $encoding = null): string|false`
fn mb_strrchr(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    portion(ctx, a, "mb_strrchr", Search::Last)
}

/// `mb_stristr(string $haystack, string $needle, bool $before_needle = false, ?string $encoding = null): string|false`
fn mb_stristr(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    portion(ctx, a, "mb_stristr", Search::FirstFolded)
}

/// `mb_strrichr(string $haystack, string $needle, bool $before_needle = false, ?string $encoding = null): string|false`
fn mb_strrichr(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    portion(ctx, a, "mb_strrichr", Search::LastFolded)
}

/// The haystack from the needle on, or before it.
fn portion(ctx: &mut dyn NativeEnv, a: &[Value], function: &str, search: Search) -> NativeResult {
    let encoding = encoding::argument(ctx, a, 3, function)?;
    let haystack = args::bytes(a, 0);
    let ascii = encoding == Encoding::Utf8 && both_ascii(a);
    let searched = searchable(haystack, encoding, search.folded(), ascii);
    let needle = searchable(args::bytes(a, 1), encoding, search.folded(), ascii);
    let Some(Some(index)) = find(&searched, &needle, 0, search.reverse(), ascii) else {
        return Ok(Value::Bool(false));
    };
    let known = ascii.then_some(TextKind::Ascii);
    let portion = if args::bool(a, 2).unwrap_or(false) {
        text::substring_of(ctx, haystack, known, 0, Some(index as i64), encoding)
    } else {
        text::substring_of(ctx, haystack, known, index as i64, None, encoding)
    };
    Ok(match (portion, known) {
        (Cow::Borrowed(slice), Some(text)) => text::text_value(slice, text),
        (portion, _) => Value::from(portion.into_owned()),
    })
}

const MB_SUBSTR_COUNT: &[Param] = &[HAYSTACK, NEEDLE, crate::ENCODING];

/// `mb_substr_count(string $haystack, string $needle, ?string $encoding = null): int`:
/// matches do not overlap.
fn mb_substr_count(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let (haystack, encoding) = text::decode_argument(ctx, a, 2, "mb_substr_count")?;
    let needle = decode(args::bytes(a, 1), encoding);
    if needle.is_empty() {
        return Err(NativeError::value_error(
            "mb_substr_count(): Argument #2 ($needle) must not be empty",
        ));
    }
    let mut count = 0;
    let mut offset = 0;
    while offset < haystack.len() {
        if haystack[offset..].starts_with(&needle) {
            count += 1;
            offset += needle.len();
        } else {
            offset += 1;
        }
    }
    Ok(Value::Int(count))
}

/// Whether the haystack and the needle are both ASCII, where a character
/// is a byte. Searching reads the whole haystack, so its kind is worth
/// finding and keeping.
fn both_ascii(a: &[Value]) -> bool {
    [0, 1]
        .into_iter()
        .all(|index| args::string(a, index).map(StrRef::text) == Some(TextKind::Ascii))
}

/// The string as PHP searches it: UTF-8, folded for the case-insensitive
/// functions, invalid sequences as 0xFF. Simple case folding maps ASCII
/// letters to ASCII lower case and nothing else in ASCII.
fn searchable(bytes: &[u8], encoding: Encoding, folded: bool, ascii: bool) -> Cow<'_, [u8]> {
    if encoding == Encoding::Utf8 && !folded {
        return Cow::Borrowed(bytes);
    }
    if ascii {
        return Cow::Owned(bytes.to_ascii_lowercase());
    }
    let mut points = decode(bytes, encoding);
    if folded {
        points = unicode::convert(&points, Case::FoldSimple);
    }
    let mut utf8 = Vec::with_capacity(points.len());
    for point in points {
        if point == BAD {
            utf8.push(0xFF);
        } else if let Some(character) = char::from_u32(point) {
            utf8.extend_from_slice(character.encode_utf8(&mut [0; 4]).as_bytes());
        }
    }
    Cow::Owned(utf8)
}

/// The character position of the needle, `Ok(None)` if it is not there,
/// and `None` if the offset lies outside the haystack.
///
/// A negative offset counts from the end. Searching backwards from a
/// negative offset, as `mb_strrpos` does, a match may start up to there
/// and extend past it.
///
/// With `ascii`, both strings are ASCII and a character is a byte.
fn find(
    haystack: &[u8],
    needle: &[u8],
    offset: i64,
    reverse: bool,
    ascii: bool,
) -> Option<Option<usize>> {
    let count = |utf8: &[u8]| {
        if ascii { utf8.len() } else { characters(utf8) }
    };
    let offset_of = |utf8: &[u8], offset: i64| {
        if ascii {
            ascii_byte_offset(utf8, offset)
        } else {
            byte_offset(utf8, offset)
        }
    };
    let position = offset_of(haystack, offset)?;
    if ascii && !reverse {
        let remaining = &haystack[position..];
        let found = match needle {
            [] => Some(0),
            [byte] => memchr::memchr(*byte, remaining),
            _ => memchr::memmem::find(remaining, needle),
        };
        return Some(found.map(|index| position + index));
    }
    let (from, end) = if reverse && offset < 0 {
        let extra = offset_of(&haystack[position..], count(needle) as i64)
            .unwrap_or(haystack.len() - position);
        (0, position + extra)
    } else {
        (position, haystack.len())
    };
    if needle.is_empty() {
        return Some(Some(count(&haystack[..if reverse { end } else { from }])));
    }
    if needle.len() > end - from {
        return Some(None);
    }
    let mut matches =
        (from..=end - needle.len()).filter(|&index| haystack[index..].starts_with(needle));
    let found = if reverse {
        matches.next_back()
    } else {
        matches.next()
    };
    Some(found.map(|index| count(&haystack[..index])))
}

fn is_continuation(byte: u8) -> bool {
    byte & 0xC0 == 0x80
}

fn characters(utf8: &[u8]) -> usize {
    utf8.iter().filter(|&&byte| !is_continuation(byte)).count()
}

/// [`byte_offset`] in ASCII, where the character is the byte.
fn ascii_byte_offset(ascii: &[u8], offset: i64) -> Option<usize> {
    let size = ascii.len() as u64;
    if offset < 0 {
        size.checked_sub(offset.unsigned_abs())
            .map(|at| at as usize)
    } else {
        (offset as u64 <= size).then_some(offset as usize)
    }
}

/// The byte offset of character `offset`, counted from the end when it is
/// negative; `None` when the string is shorter.
fn byte_offset(utf8: &[u8], offset: i64) -> Option<usize> {
    if offset < 0 {
        let wanted = offset.unsigned_abs() as usize;
        return utf8
            .iter()
            .enumerate()
            .rev()
            .filter(|&(_, &byte)| !is_continuation(byte))
            .nth(wanted - 1)
            .map(|(index, _)| index);
    }
    let mut index = 0;
    for _ in 0..offset {
        if index >= utf8.len() {
            return None;
        }
        index += match utf8[index] {
            0xC2..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF4 => 4,
            _ => 1,
        };
    }
    Some(index.min(utf8.len()))
}
