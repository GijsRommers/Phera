//! String functions. PHP strings are bytes, not characters: every function
//! here works on bytes, and none of them looks at the locale.
//!
//! The helpers below are what several modules share: the size limit every
//! growing string checks, and substring search.

use phera_extension_api::{NativeError, NativeResult, PhpString, Registry, Value};

mod alphanumeric;
pub(crate) mod base64;
mod case;
mod compare;
mod decimal;
mod encode;
mod escaping;
pub(crate) mod format;
mod hebrew;
mod html;
pub(crate) mod join;
mod metaphone;
mod number_format;
mod padding;
mod quoted_printable;
pub(crate) mod replace;
pub(crate) mod search;
mod similarity;
pub(crate) mod split;
pub(crate) mod substitute;
mod substring;
mod tags;
mod text;
pub(crate) mod tokens;
pub(crate) mod trim;
pub(crate) mod url;
mod uuencode;

/// The longest string a function here builds before failing as PHP fails
/// for a string past its memory limit.
pub(crate) const MAX_STRING_BYTES: usize = 2 * 1024 * 1024 * 1024;

pub(crate) fn register(registry: &mut Registry) {
    registry.function(hebrew::ENTRY);
    registry.function(quoted_printable::ENCODE);
    registry.function(quoted_printable::DECODE);
    registry.function(encode::UTF8_DECODE);
    for entry in [
        alphanumeric::FUNCTIONS,
        base64::FUNCTIONS,
        case::FUNCTIONS,
        compare::FUNCTIONS,
        encode::FUNCTIONS,
        escaping::FUNCTIONS,
    ]
    .into_iter()
    .flatten()
    {
        registry.function(*entry);
    }
    format::register(registry);
    join::register_sync_selectors(registry);
    let modules = [
        html::FUNCTIONS,
        metaphone::FUNCTIONS,
        number_format::FUNCTIONS,
        padding::FUNCTIONS,
        replace::FUNCTIONS,
        search::FUNCTIONS,
        similarity::FUNCTIONS,
        split::FUNCTIONS,
        substitute::FUNCTIONS,
        substring::FUNCTIONS,
        tags::FUNCTIONS,
        text::FUNCTIONS,
        tokens::FUNCTIONS,
        trim::FUNCTIONS,
        url::FUNCTIONS,
        uuencode::FUNCTIONS,
    ];
    for entry in modules.into_iter().flatten() {
        registry.function(*entry);
    }
    for functions in [
        base64::IN_PLACE,
        case::IN_PLACE,
        compare::IN_PLACE,
        escaping::IN_PLACE,
        html::IN_PLACE,
        number_format::IN_PLACE,
        padding::IN_PLACE,
        search::IN_PLACE,
        similarity::IN_PLACE,
        split::IN_PLACE,
        substring::IN_PLACE,
        tags::IN_PLACE,
        text::IN_PLACE,
    ] {
        registry.read_in_place(functions);
    }
    registry.describe_function("utf8_encode", "string", None);
    registry.describe_function("utf8_decode", "string", None);
    replace::register_selectors(registry);
    registry.register_quiet("strtr", substitute::quiet_translate);
    registry.register_quiet("substr_replace", substitute::quiet_replace);
}

/// PHP's error for a string that would pass [`MAX_STRING_BYTES`].
pub(super) fn check_size(length: usize) -> Result<(), NativeError> {
    if length > MAX_STRING_BYTES {
        return Err(NativeError::error(
            "String size exceeds the maximum allowed size",
        ));
    }
    Ok(())
}

/// Makes room for `additional` more bytes, or fails as PHP does when the
/// string would grow too large or memory runs out.
pub(super) fn reserve(result: &mut Vec<u8>, additional: usize) -> Result<(), NativeError> {
    check_size(result.len().saturating_add(additional))?;
    result
        .try_reserve(additional)
        .map_err(|_| NativeError::error("Could not allocate string"))
}

/// All growing string operations share the same memory bound and error path.
pub(super) fn buffer(length: usize) -> Result<Vec<u8>, NativeError> {
    let mut result = Vec::new();
    reserve(&mut result, length)?;
    Ok(result)
}

/// A result of exactly `length` bytes, which `fill` writes into zeroed
/// memory: a short one inside the string itself, without a buffer besides.
/// A function that changes the length of its input counts first.
#[inline]
pub(super) fn filled(length: usize, fill: impl FnOnce(&mut [u8])) -> NativeResult {
    if length < 2 {
        // The shared string of an empty or one-byte result.
        let mut byte = [0; 1];
        fill(&mut byte[..length]);
        return Ok(Value::from(&byte[..length]));
    }
    check_size(length)?;
    PhpString::filled(length, fill)
        .map(Value::String)
        .ok_or_else(|| NativeError::error("Could not allocate string"))
}

/// A result whose length was not known: a short one is copied into its
/// string, which frees the buffer, a longer one keeps the buffer.
pub(super) fn compact(result: Vec<u8>) -> Value {
    match result.len() {
        0 | 1 => Value::from(result),
        _ => Value::String(PhpString::from_compact_vec(result)),
    }
}

/// Writes pieces one after another into a [`filled`] result.
pub(super) struct Cursor<'a> {
    bytes: &'a mut [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    pub(super) fn new(bytes: &'a mut [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    #[inline(always)]
    pub(super) fn push(&mut self, byte: u8) {
        self.bytes[self.at] = byte;
        self.at += 1;
    }

    #[inline(always)]
    pub(super) fn extend(&mut self, bytes: &[u8]) {
        self.bytes[self.at..][..bytes.len()].copy_from_slice(bytes);
        self.at += bytes.len();
    }
}

/// The first position of `needle` in `haystack`; an empty needle is found
/// at 0, as in PHP.
pub(super) fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    CaseSensitivity::Sensitive.find(haystack, needle)
}

/// A haystack this short is searched through the needle's first byte, which
/// needs no preparation. A longer one is worth the search that prepares
/// itself and takes linear time for every needle.
const SHORT_HAYSTACK: usize = 256;

fn find_short(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    let (first, rest) = needle.split_first()?;
    let starts = haystack.len().checked_sub(rest.len())?;
    let mut from = 0;
    while let Some(found) = memchr::memchr(*first, &haystack[from..starts]) {
        let after = from + found + 1;
        if haystack[after..].starts_with(rest) {
            return Some(after - 1);
        }
        from = after;
    }
    None
}

/// Whether a search tells upper and lower case apart. PHP's case-insensitive
/// functions (`stripos`, `str_ireplace`, `strcasecmp`) fold the ASCII
/// letters only, whatever the locale.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CaseSensitivity {
    Sensitive,
    Insensitive,
}

impl CaseSensitivity {
    /// The first position of `needle` in `haystack`; an empty needle is
    /// found at 0.
    #[inline]
    pub(super) fn find(self, haystack: &[u8], needle: &[u8]) -> Option<usize> {
        match (self, needle) {
            (_, []) => Some(0),
            (Self::Sensitive, [byte]) => memchr::memchr(*byte, haystack),
            (Self::Sensitive, _) if haystack.starts_with(needle) => Some(0),
            (Self::Sensitive, _) if haystack.len() <= SHORT_HAYSTACK => {
                find_short(haystack, needle)
            }
            (Self::Sensitive, _) => memchr::memmem::find(haystack, needle),
            (Self::Insensitive, _) => find_insensitive::<false>(haystack, needle),
        }
    }

    /// The last position of the needle, including the end for an empty needle.
    #[inline]
    pub(super) fn rfind(self, haystack: &[u8], needle: &[u8]) -> Option<usize> {
        match (self, needle) {
            (_, []) => Some(haystack.len()),
            (Self::Sensitive, [byte]) => memchr::memrchr(*byte, haystack),
            (Self::Sensitive, _) if haystack.ends_with(needle) => {
                Some(haystack.len() - needle.len())
            }
            (Self::Sensitive, _) => memchr::memmem::rfind(haystack, needle),
            // PHP 8.5 strripos stores a single folded needle in a C char
            // and compares it to an unsigned byte. On signed-char targets
            // a high byte cannot match. Longer needles use byte strings.
            (Self::Insensitive, [byte]) if std::ffi::c_char::MIN != 0 && !byte.is_ascii() => None,
            (Self::Insensitive, _) => find_insensitive::<true>(haystack, needle),
        }
    }
}

/// Check the first window in search order before preparing a byte search.
/// Short inputs can check every window directly.
#[inline]
fn find_insensitive<const REVERSE: bool>(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    let last = haystack.len().checked_sub(needle.len())?;
    let edge = if REVERSE { last } else { 0 };
    if haystack[edge..][..needle.len()].eq_ignore_ascii_case(needle) {
        return Some(edge);
    }
    if last < 16 {
        let matches = |s: &[u8]| s.eq_ignore_ascii_case(needle);
        return if REVERSE {
            haystack[..haystack.len() - 1]
                .windows(needle.len())
                .rposition(matches)
        } else {
            haystack[1..]
                .windows(needle.len())
                .position(matches)
                .map(|i| i + 1)
        };
    }
    search_candidates::<REVERSE>(haystack, needle, last, edge)
}

/// Filter on a differing byte, so even a common prefix like "aaab" in
/// a run of 'a' bytes lets us skip impossible starts.
fn search_candidates<const REVERSE: bool>(
    haystack: &[u8],
    needle: &[u8],
    last: usize,
    edge: usize,
) -> Option<usize> {
    let at = needle
        .iter()
        .zip(&haystack[edge..])
        .position(|(a, b)| !a.eq_ignore_ascii_case(b))?;
    // Index i in this slice corresponds to a match starting at i. Both
    // endpoints leave room for the rest of the needle.
    let candidates = &haystack[at..=at + last];
    let byte = needle[at];
    let matches = |&i: &usize| {
        needle.len() == 1 || haystack[i..][..needle.len()].eq_ignore_ascii_case(needle)
    };
    if byte.is_ascii_alphabetic() {
        let mut positions = memchr::memchr2_iter(byte, byte ^ 0x20, candidates);
        if REVERSE {
            positions.rfind(matches)
        } else {
            positions.find(matches)
        }
    } else {
        let mut positions = memchr::memchr_iter(byte, candidates);
        if REVERSE {
            positions.rfind(matches)
        } else {
            positions.find(matches)
        }
    }
}

/// Match PHP's startup LC_CTYPE alphabet for word and phonetic boundaries.
/// Darwin classifies these Latin-1 bytes as letters; glibc's UTF-8 locale does not.
pub(super) fn alphabetic(byte: u8) -> bool {
    byte.is_ascii_alphabetic()
        || cfg!(target_vendor = "apple")
            && matches!(byte, 170 | 181 | 186 | 192..=214 | 216..=246 | 248..=255)
}
