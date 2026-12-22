//! Typed kernels for prepared PHP arguments. The caller owns coercion, COW,
//! diagnostic delivery and by-reference writeback. See the binding manifest below.
use crate::strings::{
    self, CaseSensitivity, search,
    url::{self, Encoding},
};
pub use crate::strings::{
    join::join_scalars as implode,
    replace::replace_one as str_replace,
    split::{explode_bytes as explode, repeat_bytes as str_repeat},
    substitute::{replace_bytes as substr_replace, strtr_bytes as strtr},
    trim::{CharMask, charmask},
};
use phera_extension_api::{NativeError, PhpString, Value};
pub fn strlen(s: &[u8]) -> i64 {
    s.len() as i64
}

pub fn substr(s: &[u8], offset: i64, length: Option<i64>) -> &[u8] {
    &s[crate::offsets::clamped_range(s.len(), offset, length)]
}

pub fn strtolower(s: &[u8]) -> PhpString {
    let mut result = PhpString::from(s);
    result.make_mut_bytes().make_ascii_lowercase();
    result
}

pub fn strtoupper(s: &[u8]) -> PhpString {
    let mut result = PhpString::from(s);
    result.make_mut_bytes().make_ascii_uppercase();
    result
}

pub fn str_contains(s: &[u8], needle: &[u8]) -> bool {
    strings::find(s, needle).is_some()
}

pub fn str_starts_with(s: &[u8], needle: &[u8]) -> bool {
    s.starts_with(needle)
}

pub fn str_ends_with(s: &[u8], needle: &[u8]) -> bool {
    s.ends_with(needle)
}

pub fn ltrim(s: &[u8], mask: CharMask) -> &[u8] {
    &s[s.iter().position(|&b| !mask.contains(b)).unwrap_or(s.len())..]
}

pub fn rtrim(s: &[u8], mask: CharMask) -> &[u8] {
    &s[..s
        .iter()
        .rposition(|&b| !mask.contains(b))
        .map_or(0, |i| i + 1)]
}

pub fn trim(s: &[u8], mask: CharMask) -> &[u8] {
    rtrim(ltrim(s, mask), mask)
}

pub fn urlencode(s: &[u8]) -> Result<Vec<u8>, NativeError> {
    url::encode(s, Encoding::Form)
}

pub fn rawurlencode(s: &[u8]) -> Result<Vec<u8>, NativeError> {
    url::encode(s, Encoding::Raw)
}

/// Produced lazily from registers. An unsupported extra argument can be ignored.
pub enum FormatArg<'a> {
    Bytes(&'a [u8]),
    Int(i64),
    Unsupported,
}

impl<'a> From<&'a Value> for FormatArg<'a> {
    fn from(value: &'a Value) -> Self {
        match value {
            Value::Int(n) => Self::Int(*n),
            other => other.as_str_bytes().map_or(Self::Unsupported, Self::Bytes),
        }
    }
}

/// A miss resumes the full formatter before any observable effects.
/// Handle literal bytes, strings and decimal integers, including field
/// widths. Larger padding and nontrivial flags use the full parser.
pub fn sprintf<'a>(
    format: &[u8],
    values: impl IntoIterator<Item = FormatArg<'a>>,
) -> Option<PhpString> {
    use phera_extension_api::value::{StringBuilder, integer_digits};
    let mut out = StringBuilder::new();
    let mut args = values.into_iter();
    let mut rest = format;
    while let Some(at) = memchr::memchr(b'%', rest) {
        out.push(&rest[..at]);
        rest = &rest[at + 1..];
        if let Some(tail) = rest.strip_prefix(b"%") {
            out.push(b"%");
            rest = tail;
            continue;
        }
        let zero = rest.first() == Some(&b'0');
        let mut width = 0;
        while let Some(&digit @ b'0'..=b'9') = rest.first() {
            width = width * 10 + usize::from(digit - b'0');
            if width > 64 {
                return None;
            }
            rest = &rest[1..];
        }
        let (&spec, tail) = rest.split_first()?;
        rest = tail;
        let digits;
        let mut text = match (spec, args.next()?) {
            (b's', FormatArg::Bytes(text)) => text,
            (b'u', FormatArg::Int(n)) if n < 0 => {
                use std::io::Write;
                let mut buf = [0; 20];
                let mut dest = &mut buf[..];
                write!(dest, "{}", n as u64).ok()?;
                let len = 20 - dest.len();
                digits = buf;
                &digits[..len]
            }
            (b'd' | b'u', FormatArg::Int(n)) => {
                let start;
                (digits, start) = integer_digits(n);
                &digits[start..]
            }
            _ => return None,
        };
        let padding = width.saturating_sub(text.len());
        if padding > 0 {
            if zero && spec == b'd' && text.starts_with(b"-") {
                out.push(b"-");
                text = &text[1..];
            }
            out.push(if zero {
                &[b'0'; 64][..padding]
            } else {
                &[b' '; 64][..padding]
            });
        }
        out.push(text);
    }
    out.push(rest);
    Some(out.finish())
}

pub fn strpos(s: &[u8], needle: &[u8], offset: i64) -> Result<Option<usize>, NativeError> {
    search::find_first(s, needle, offset, "strpos", CaseSensitivity::Sensitive)
}

pub fn stripos(s: &[u8], needle: &[u8], offset: i64) -> Result<Option<usize>, NativeError> {
    search::find_first(s, needle, offset, "stripos", CaseSensitivity::Insensitive)
}

pub fn strrpos(s: &[u8], needle: &[u8], offset: i64) -> Result<Option<usize>, NativeError> {
    search::find_last(s, needle, offset, "strrpos", CaseSensitivity::Sensitive)
}

pub fn strripos(s: &[u8], needle: &[u8], offset: i64) -> Result<Option<usize>, NativeError> {
    search::find_last(s, needle, offset, "strripos", CaseSensitivity::Insensitive)
}

pub use crate::arrays::{
    build::flip as array_flip,
    combine::merge_pair as array_merge,
    keys::{
        contains as array_key_exists, contains as key_exists, keys as array_keys,
        values as array_values,
    },
    search::{can_search_loose, contains as in_array, search as array_search},
    slice::{reverse as array_reverse, slice as array_slice},
    stack::{pop as array_pop, push as array_push, shift as array_shift},
};
pub fn array_is_list(array: &phera_extension_api::PhpArray) -> bool {
    array.is_list()
}

/// Dispatch IDs for the VM and AOT. Resolve names once at binding time.
/// Each signature names a function in the indicated extension's `frameless`
/// module. The first group lives in standard. All errors are NativeError
/// unless a different error type is specified. Arrays and strings are PHP
/// values only where the signature requires them.
///
/// Use the normal native call for unsupported shapes, diagnostics requiring
/// PHP callbacks, or unprepared arguments. Apply PHP defaults before calling.
/// Search misses map to false, while a missing replacement reuses the input.
/// Check [can_search_loose] before loose array comparisons.
/// Start counts at zero. Mutating arrays must already be separated for COW.
/// A missing formatter, implode, conversion or JSON encode result requests
/// fallback. In mbstring pass None for unknown TextKind, and reuse the input
/// when casing returns None. PCRE and JSON state belongs to the caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum FramelessId {
    /// `strlen(&[u8]) -> i64`
    Strlen,
    /// `substr(&[u8], i64, Option<i64>) -> &[u8]`
    Substr,
    /// `strpos(&[u8], &[u8], i64) -> Result<Option<usize>, NativeError>`
    Strpos,
    /// `stripos(&[u8], &[u8], i64) -> Result<Option<usize>, NativeError>`
    Stripos,
    /// `strrpos(&[u8], &[u8], i64) -> Result<Option<usize>, NativeError>`
    Strrpos,
    /// `strripos(&[u8], &[u8], i64) -> Result<Option<usize>, NativeError>`
    Strripos,
    /// `str_contains(&[u8], &[u8]) -> bool`
    StrContains,
    /// `str_starts_with(&[u8], &[u8]) -> bool`
    StrStartsWith,
    /// `str_ends_with(&[u8], &[u8]) -> bool`
    StrEndsWith,
    /// `str_replace(&[u8], &[u8], &[u8], &mut i64) -> Result<Option<PhpString>, NativeError>`
    StrReplace,
    /// `strtolower(&[u8]) -> PhpString`
    Strtolower,
    /// `strtoupper(&[u8]) -> PhpString`
    Strtoupper,
    /// `trim(&[u8], CharMask) -> &[u8]` with CharMask::WHITESPACE or charmask(list, warn).
    Trim,
    /// `ltrim(&[u8], CharMask) -> &[u8]`
    Ltrim,
    /// `rtrim(&[u8], CharMask) -> &[u8]`
    Rtrim,
    /// `explode(&[u8], &[u8], i64) -> Result<PhpArray, NativeError>`
    Explode,
    /// `implode(&[u8], &PhpArray) -> Result<Option<PhpString>, NativeError>`
    Implode,
    /// `sprintf(&[u8], impl IntoIterator<Item = FormatArg<'_>>) -> Option<PhpString>`
    Sprintf,
    /// `str_repeat(&[u8], i64) -> Result<Vec<u8>, NativeError>`
    StrRepeat,
    /// `substr_replace(&[u8], &[u8], i64, Option<i64>) -> Result<PhpString, NativeError>`
    SubstrReplace,
    /// `strtr(&[u8], &[u8], &[u8]) -> PhpString`
    Strtr,
    /// `rawurlencode(&[u8]) -> Result<Vec<u8>, NativeError>`
    Rawurlencode,
    /// `urlencode(&[u8]) -> Result<Vec<u8>, NativeError>`
    Urlencode,
    /// `array_key_exists(&Value, &PhpArray, &mut dyn Diagnostics) -> Result<bool, NativeError>`
    ArrayKeyExists,
    /// `key_exists(&Value, &PhpArray, &mut dyn Diagnostics) -> Result<bool, NativeError>`
    KeyExists,
    /// `in_array(&Value, &PhpArray, bool, &mut dyn Diagnostics) -> Result<bool, NativeError>`
    InArray,
    /// `array_search(&Value, &PhpArray, bool, &mut dyn Diagnostics) -> Result<Option<ArrayKey>, NativeError>`
    ArraySearch,
    /// `array_keys(&PhpArray) -> PhpArray` without a filter.
    ArrayKeys,
    /// `array_values(&PhpArray) -> PhpArray`
    ArrayValues,
    /// `array_merge(&PhpArray, &PhpArray) -> Result<PhpArray, NativeError>`
    ArrayMerge,
    /// `array_slice(&PhpArray, i64, Option<i64>, bool) -> Result<PhpArray, NativeError>`
    ArraySlice,
    /// `array_push(&mut PhpArray, impl IntoIterator<Item = Value>) -> Result<i64, NativeError>`
    ArrayPush,
    /// `array_pop(&mut PhpArray) -> Value` then dereference outside the borrow.
    ArrayPop,
    /// `array_shift(&mut PhpArray) -> Value` then dereference outside the borrow.
    ArrayShift,
    /// `array_flip(&PhpArray, &mut dyn Diagnostics) -> Result<PhpArray, NativeError>`
    ArrayFlip,
    /// `array_reverse(&PhpArray, bool) -> Result<PhpArray, NativeError>`
    ArrayReverse,
    /// `array_is_list(&PhpArray) -> bool`
    ArrayIsList,
    /// Core `count(&PhpArray) -> i64` for COUNT_NORMAL.
    Count,
    /// Core `is_array(&Value) -> bool`
    IsArray,
    /// Mbstring `mb_strlen_utf8(&[u8], Option<TextKind>) -> usize`
    MbStrlen,
    /// Mbstring `mb_substr_utf8<'a>(&'a [u8], Option<TextKind>, i64, Option<i64>, &Substitute) -> Result<Cow<'a, [u8]>, NativeError>`
    MbSubstr,
    /// Mbstring `mb_strpos_utf8(&[u8], &[u8], i64) -> Result<Option<usize>, NativeError>`
    MbStrpos,
    /// Mbstring `mb_strtolower_utf8(&[u8], &Substitute) -> Option<PhpString>`
    MbStrtolower,
    /// Mbstring `mb_strtoupper_utf8(&[u8], &Substitute) -> Option<PhpString>`
    MbStrtoupper,
    /// Mbstring `mb_check_encoding_utf8(&[u8]) -> bool`
    MbCheckEncoding,
    /// Mbstring `mb_convert_encoding_utf8(&[u8]) -> Option<&[u8]>` for UTF-8 to UTF-8.
    MbConvertEncoding,
    /// PCRE `preg_match(&[u8], &[u8], Option<&mut Rc<PhpArray>>, Settings) -> Result<bool, Failure>`
    PregMatch,
    /// PCRE `preg_replace(&[u8], &[u8], &[u8], i64, &mut usize, Settings) -> Result<Option<PhpString>, Failure>`
    PregReplace,
    /// JSON `json_encode(&PhpArray) -> Option<Result<Vec<u8>, Error>>`
    JsonEncode,
    /// JSON `json_decode(&[u8]) -> Result<Value, Error>` for associative decoding.
    JsonDecode,
}
