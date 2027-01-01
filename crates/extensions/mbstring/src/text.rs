//! Counting and slicing by character instead of by byte:
//!
//! ```php
//! strlen('aéz');               // 4
//! mb_strlen('aéz');            // 3
//! mb_substr('aéz', 1, 1);      // "é"
//! mb_str_split('aéz');         // ["a", "é", "z"]
//! mb_ord('é');                 // 233
//! mb_strlen("\xFF");           // 1: an invalid byte is one character
//! ```

use std::borrow::Cow;

use phera_extension_api::value::TextKind;
use phera_extension_api::{
    DependsOn, FunctionEntry, NativeEnv, NativeError, NativeResult, Param, ParamType, PhpArray,
    PhpString, Registry, RequestState, StrRef, Value, args,
};

use crate::codec::{BAD, Substitute, boundaries, decode, encode};
use crate::encoding::{self, Encoding, Family, Transfer};
use crate::state::Settings;
use crate::{ENCODING, STRING, unicode};

pub fn register(registry: &mut Registry) {
    registry.string_window_function(
        FunctionEntry::lean("mb_strlen", MB_STRLEN, mb_strlen).depends_on(DependsOn::Worker),
        mb_strlen,
        borrowed_strlen,
    );
    registry.string_window_function(
        FunctionEntry::lean("mb_substr", MB_SUBSTR, mb_substr).depends_on(DependsOn::Worker),
        mb_substr,
        borrowed_substr,
    );
    registry.function(FunctionEntry::lean(
        "mb_str_split",
        MB_STR_SPLIT,
        mb_str_split,
    ));
    registry.function(FunctionEntry::lean("mb_strwidth", MB_STRWIDTH, mb_strwidth));
    registry.function(FunctionEntry::lean("mb_ord", MB_ORD, mb_ord));
    registry.function(FunctionEntry::lean("mb_chr", MB_CHR, mb_chr));
    registry.function(FunctionEntry::lean("mb_scrub", MB_SCRUB, mb_scrub));
}

/// The string argument decoded with the encoding argument at `index`.
pub fn decode_argument(
    ctx: &mut dyn NativeEnv,
    a: &[Value],
    index: usize,
    function: &str,
) -> Result<(Vec<u32>, Encoding), NativeError> {
    let encoding = encoding::argument(ctx, a, index, function)?;
    Ok((decode(args::bytes(a, 0), encoding), encoding))
}

/// `points` encoded with the request's substitute character.
pub fn encode_result(ctx: &mut dyn NativeEnv, points: &[u32], encoding: Encoding) -> Vec<u8> {
    let substitute = &ctx.state().slot_or_default::<Settings>().substitute;
    encode(points, encoding, substitute)
}

/// The effective encoding is request-local and can change between calls.
fn uses_utf8(state: &RequestState) -> bool {
    state
        .slot::<Settings>()
        .is_none_or(|settings| settings.internal == Encoding::Utf8)
}

fn borrowed_strlen(state: &RequestState, text: StrRef<'_>, args: &[i64]) -> Option<Value> {
    if !args.is_empty() || !uses_utf8(state) {
        return None;
    }
    Some(Value::Int(
        mb_strlen_utf8(text.as_bytes(), Some(text.text())) as i64,
    ))
}

fn borrowed_substr(state: &RequestState, text: StrRef<'_>, args: &[i64]) -> Option<Value> {
    let (&start, rest) = args.split_first()?;
    let length = rest.first().copied();
    if start == i64::MIN || length == Some(i64::MIN) || !uses_utf8(state) {
        return None;
    }
    // Never scan a long string just to optimize a short prefix. Unknown
    // and non-ASCII inputs use the regular boundary and substitution rules.
    if text.known_text() != Some(TextKind::Ascii) {
        return None;
    }
    let bytes = text.as_bytes();
    let (first, last) = bounds(bytes.len(), start, length);
    Some(if first == 0 && last == bytes.len() {
        text.to_value()
    } else {
        text_value(&bytes[first..last], TextKind::Ascii)
    })
}

const MB_STRLEN: &[Param] = &[STRING, ENCODING];

/// `mb_strlen(string $string, ?string $encoding = null): int`
fn mb_strlen(ctx: &mut dyn NativeEnv, a: &[impl args::Slot]) -> NativeResult {
    let encoding = encoding::argument(ctx, a, 1, "mb_strlen")?;
    let text = if encoding == Encoding::Utf8 {
        // Counting reads the whole UTF-8 string anyway, so keep its kind.
        args::string(a, 0).map(StrRef::text)
    } else {
        None
    };
    Ok(Value::Int(
        count_characters(args::bytes(a, 0), text, encoding) as i64,
    ))
}

/// `mb_strlen` for an encoding already resolved.
pub fn character_count(bytes: &[u8], encoding: Encoding) -> usize {
    count_characters(bytes, None, encoding)
}

/// [`character_count`] for bytes whose kind may be known: ASCII has one
/// character per byte, and valid UTF-8 needs no validation before counting.
fn count_characters(bytes: &[u8], text: Option<TextKind>, encoding: Encoding) -> usize {
    if encoding == Encoding::Uuencode {
        // PHP counts uuencoded bytes as they are.
        return bytes.len();
    }
    if let Some(width) = encoding.fixed_width() {
        return bytes.len() / width;
    }
    if encoding != Encoding::Utf8 {
        return decode(bytes, encoding).len();
    }
    mb_strlen_utf8(bytes, text)
}

/// Pass a known text kind only for these exact bytes.
pub fn mb_strlen_utf8(bytes: &[u8], text: Option<TextKind>) -> usize {
    match text.unwrap_or_else(|| TextKind::of(bytes)) {
        TextKind::Ascii => bytes.len(),
        TextKind::Utf8 => utf8_characters(bytes),
        TextKind::Binary => bytes
            .utf8_chunks()
            .map(|chunk| chunk.valid().chars().count() + usize::from(!chunk.invalid().is_empty()))
            .sum(),
    }
}

/// Count UTF-8 character starts, including when a block splits a character.
/// Only continuation bytes have high bits 10. Shifting bit 6 into bit 7
/// and masking out the other bits keeps each byte independent.
fn count_starts(block: &[u8; 8]) -> usize {
    let word = u64::from_ne_bytes(*block);
    let continuations = word & !(word << 1) & u64::from_ne_bytes([0x80; 8]);
    8 - continuations.count_ones() as usize
}

pub(crate) fn utf8_characters(utf8: &[u8]) -> usize {
    let (blocks, mut tail) = utf8.as_chunks::<8>();
    let mut count = blocks.iter().map(count_starts).sum::<usize>();
    if let Some((block, rest)) = tail.split_first_chunk::<4>() {
        let word = u32::from_ne_bytes(*block);
        let continuations = word & !(word << 1) & u32::from_ne_bytes([0x80; 4]);
        count += 4 - continuations.count_ones() as usize;
        tail = rest;
    }
    count + tail.iter().filter(|&&byte| !is_continuation(byte)).count()
}

/// A string value of `bytes`, which the caller knows to be `text`, so the
/// next `mb_*` call on it does not scan it again.
pub fn text_value(bytes: &[u8], text: TextKind) -> Value {
    match bytes {
        // Empty and one-byte strings exist once, without an allocation.
        [] | [_] => Value::from_bytes(bytes),
        _ => Value::String(PhpString::with_text(bytes, text)),
    }
}

const MB_SUBSTR: &[Param] = &[
    STRING,
    Param::new("start", ParamType::Int),
    Param::new("length", ParamType::Int).nullable().optional(),
    ENCODING,
];

/// `mb_substr(string $string, int $start, ?int $length = null, ?string $encoding = null): string`
fn mb_substr(ctx: &mut dyn NativeEnv, a: &[impl args::Slot]) -> NativeResult {
    check_offsets(args::int(a, 1).unwrap_or_default(), args::int(a, 2))?;
    let encoding = encoding::argument(ctx, a, 3, "mb_substr")?;
    let start = args::int(a, 1).unwrap_or(0);
    let length = args::int(a, 2);
    Ok(substring_value(
        ctx,
        args::string(a, 0),
        start,
        length,
        encoding,
    ))
}

fn check_offsets(start: i64, length: Option<i64>) -> Result<(), NativeError> {
    for (number, parameter, value) in [(2, "start", Some(start)), (3, "length", length)] {
        if value == Some(i64::MIN) {
            return Err(NativeError::value_error(format!(
                "mb_substr(): Argument #{number} (${parameter}) must be between -{} and {}",
                i64::MAX,
                i64::MAX
            )));
        }
    }
    Ok(())
}

/// Both native entry points finish a substring from the same borrowed input.
#[inline(never)]
fn substring_value(
    ctx: &mut dyn NativeEnv,
    string: Option<StrRef<'_>>,
    start: i64,
    length: Option<i64>,
    encoding: Encoding,
) -> Value {
    let bytes = string.map_or(&[][..], StrRef::as_bytes);
    let text = if encoding == Encoding::Utf8 {
        string.and_then(|string| {
            string
                .known_text()
                .or_else(|| whole_scan_pays(bytes.len(), start, length).then(|| string.text()))
        })
    } else {
        None
    };
    let substring = substring_of(ctx, bytes, text, start, length, encoding);
    match (substring, string) {
        (Cow::Borrowed(slice), Some(string)) if slice.len() == bytes.len() => string.to_value(),
        // Borrowing a UTF-8 slice means its character boundaries were checked.
        (Cow::Borrowed(slice), _) if encoding == Encoding::Utf8 => {
            let text = text.unwrap_or_else(|| {
                if slice.is_ascii() {
                    TextKind::Ascii
                } else {
                    TextKind::Utf8
                }
            });
            text_value(slice, text)
        }
        (Cow::Borrowed(slice), _) => Value::from(slice),
        (Cow::Owned(owned), _) => Value::from(owned),
    }
}

/// Whether finding the kind of the whole string costs about what slicing
/// it does anyway. A slice from the end, or up to the end, reads all of it;
/// a short slice near the start of a long text reads only the start, which
/// a scan of the whole text would make slower.
fn whole_scan_pays(size: usize, start: i64, length: Option<i64>) -> bool {
    if start < 0 {
        return true;
    }
    match length {
        None => true,
        Some(length) if length < 0 => true,
        Some(length) => {
            (start as u64)
                .saturating_add(length as u64)
                .saturating_mul(4)
                >= size as u64
        }
    }
}

/// `mb_substr` for an encoding already resolved. Valid UTF-8 and the
/// fixed-width encodings are sliced without decoding, so the result can
/// borrow from `bytes`.
pub fn substring<'a>(
    ctx: &mut dyn NativeEnv,
    bytes: &'a [u8],
    start: i64,
    length: Option<i64>,
    encoding: Encoding,
) -> Cow<'a, [u8]> {
    substring_of(ctx, bytes, None, start, length, encoding)
}

/// [`substring`] for bytes whose kind may be known: ASCII is sliced by
/// byte offsets, valid UTF-8 without validating it again, and invalid
/// UTF-8 goes to the decoder at once.
pub fn substring_of<'a>(
    ctx: &mut dyn NativeEnv,
    bytes: &'a [u8],
    text: Option<TextKind>,
    start: i64,
    length: Option<i64>,
    encoding: Encoding,
) -> Cow<'a, [u8]> {
    if encoding == Encoding::Utf8 {
        return slice_utf8(bytes, text, start, length, || {
            crate::frameless::substitute(ctx)
        });
    }
    if let Some(width) = encoding.fixed_width() {
        return Cow::Borrowed(fixed_width_substring(bytes, width, start, length));
    }
    let points = decode(bytes, encoding);
    let (start, end) = bounds(points.len(), start, length);
    Cow::Owned(encode_result(ctx, &points[start..end], encoding))
}

/// The optional text kind must describe the entire input.
pub fn mb_substr_utf8<'a>(
    bytes: &'a [u8],
    text: Option<TextKind>,
    start: i64,
    length: Option<i64>,
    substitute: &Substitute,
) -> Result<Cow<'a, [u8]>, NativeError> {
    check_offsets(start, length)?;
    Ok(slice_utf8(bytes, text, start, length, || {
        substitute.clone()
    }))
}

fn slice_utf8(
    bytes: &[u8],
    text: Option<TextKind>,
    start: i64,
    length: Option<i64>,
    substitute: impl FnOnce() -> Substitute,
) -> Cow<'_, [u8]> {
    let slice = match text {
        Some(TextKind::Ascii) => {
            let (first, last) = bounds(bytes.len(), start, length);
            Some(&bytes[first..last])
        }
        Some(TextKind::Binary) => None,
        Some(TextKind::Utf8) | None => utf8_substring(bytes, start, length, text.is_some()),
    };
    if let Some(slice) = slice {
        return Cow::Borrowed(slice);
    }
    let (first, last) = bounds(mb_strlen_utf8(bytes, Some(TextKind::Binary)), start, length);
    let points = crate::codec::utf8_points(bytes)
        .skip(first)
        .take(last - first);
    Cow::Owned(crate::codec::encode_utf8(
        points,
        last - first,
        &substitute(),
    ))
}

/// Walk from the end for negative offsets. Unknown input still needs
/// validation up to the last boundary we depend on. Return `None` if
/// the decoder must apply substitution and character grouping rules.
fn utf8_substring(
    bytes: &[u8],
    start: i64,
    length: Option<i64>,
    known_valid: bool,
) -> Option<&[u8]> {
    let first = if start < 0 {
        negative_offset(bytes, start).unwrap_or(0)
    } else {
        char_offset(bytes, 0, start as usize)
    };
    let last = match length {
        None => bytes.len(),
        Some(n) if n < 0 => negative_offset(bytes, n).unwrap_or(0).max(first),
        Some(n) => char_offset(bytes, first, n as usize),
    };
    if !known_valid {
        let checked = if start < 0 || length.is_some_and(|n| n < 0) {
            bytes
        } else {
            &bytes[..last]
        };
        std::str::from_utf8(checked).ok()?;
    }
    Some(&bytes[first..last])
}

/// The byte at which a negative character offset starts, if in range.
pub(crate) fn negative_offset(bytes: &[u8], offset: i64) -> Option<usize> {
    debug_assert!(offset < 0);
    let mut wanted = offset.unsigned_abs() as usize;
    if wanted > bytes.len() {
        return None;
    }
    let mut rest = bytes;
    while wanted > 8
        && let Some((head, block)) = rest.split_last_chunk::<8>()
    {
        wanted -= count_starts(block);
        rest = head;
    }
    rest.iter()
        .enumerate()
        .rev()
        .filter(|&(_, &byte)| !is_continuation(byte))
        .nth(wanted - 1)
        .map(|(index, _)| index)
}

/// Where the character `count` characters after byte `from` starts, or the
/// end of the text: the offset of the `count`th byte from `from` on that
/// does not continue a character (`0b10xxxxxx`). In valid UTF-8 that is a
/// character boundary; in other bytes the caller's validation fails.
pub(crate) fn char_offset(bytes: &[u8], from: usize, mut count: usize) -> usize {
    if count == 0 {
        return from;
    }
    let mut rest = &bytes[from..];
    if count >= rest.len() {
        return bytes.len();
    }
    // ASCII, the usual case, is one byte per character.
    if rest[..count].is_ascii() {
        return from + count;
    }
    // A block has at most 8 starts. The tail may begin inside a
    // character, so keep skipping continuation bytes even at count zero.
    while count >= 8
        && let Some((block, tail)) = rest.split_first_chunk::<8>()
    {
        count -= count_starts(block);
        rest = tail;
    }
    rest.iter()
        .enumerate()
        .filter(|&(_, &byte)| !is_continuation(byte))
        .nth(count)
        .map_or(bytes.len(), |(offset, _)| bytes.len() - rest.len() + offset)
}

fn is_continuation(byte: u8) -> bool {
    byte & 0xC0 == 0x80
}

/// PHP slices fixed-width encodings by bytes, and unlike [`bounds`] lets a
/// positive start run past the end.
fn fixed_width_substring(bytes: &[u8], width: usize, start: i64, length: Option<i64>) -> &[u8] {
    let characters = (bytes.len() / width) as i64;
    let start = if start < 0 {
        characters.saturating_add(start).max(0)
    } else {
        start
    } as usize;
    let first = start.saturating_mul(width).min(bytes.len());
    let length = match length {
        None => bytes.len(),
        Some(n) if n >= 0 => (n as usize).saturating_mul(width),
        Some(n) => {
            characters
                .saturating_sub(start as i64)
                .saturating_add(n)
                .max(0) as usize
                * width
        }
    };
    let end = first.saturating_add(length).min(bytes.len());
    &bytes[first..end]
}

/// The character range `start` and `length` select in a string of `size`
/// characters, with PHP's negative offsets counted from the end.
pub fn bounds(size: usize, start: i64, length: Option<i64>) -> (usize, usize) {
    let size = size as i64;
    let start = if start < 0 {
        size.saturating_add(start).max(0)
    } else {
        start.min(size)
    };
    let end = match length {
        None => size,
        Some(n) if n < 0 => size.saturating_add(n).max(start),
        Some(n) => start.saturating_add(n).min(size),
    };
    (start as usize, end as usize)
}

const MB_STR_SPLIT: &[Param] = &[
    STRING,
    Param::new("length", ParamType::Int).optional(),
    ENCODING,
];

/// `mb_str_split(string $string, int $length = 1, ?string $encoding = null): array`
fn mb_str_split(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let length = args::int(a, 1).unwrap_or(1);
    if length <= 0 {
        return Err(NativeError::value_error(
            "mb_str_split(): Argument #2 ($length) must be greater than 0",
        ));
    }
    let length = length as usize;
    let encoding = encoding::argument(ctx, a, 2, "mb_str_split")?;
    let bytes = args::bytes(a, 0);
    let mut pieces = PhpArray::new();
    if encoding == Encoding::Utf8 && args::string(a, 0).map(StrRef::text) == Some(TextKind::Ascii) {
        // One byte is one character.
        for chunk in bytes.chunks(length) {
            pieces.push(text_value(chunk, TextKind::Ascii))?;
        }
        return Ok(Value::from(pieces));
    }
    match encoding.family() {
        // PHP decodes these and encodes each piece again.
        Family::Utf16(_) | Family::Iso2022Jp | Family::Gb18030 => {
            for chunk in decode(bytes, encoding).chunks(length) {
                pieces.push(Value::from(encode_result(ctx, chunk, encoding)))?;
            }
        }
        // The others are cut at lead bytes, keeping invalid bytes as they are.
        _ => {
            let offsets = boundaries(bytes, encoding);
            let last = offsets.len() - 1;
            for index in (0..last).step_by(length) {
                let next = index.saturating_add(length).min(last);
                let end = offsets[next].min(bytes.len());
                pieces.push(Value::from(&bytes[offsets[index]..end]))?;
            }
        }
    }
    Ok(Value::from(pieces))
}

const MB_STRWIDTH: &[Param] = &[STRING, ENCODING];

/// `mb_strwidth(string $string, ?string $encoding = null): int`: East Asian
/// wide and full-width characters count as two.
fn mb_strwidth(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let encoding = encoding::argument(ctx, a, 1, "mb_strwidth")?;
    let bytes = args::bytes(a, 0);
    let width = if encoding == Encoding::Utf8 {
        let text = args::string(a, 0).map_or(TextKind::Ascii, StrRef::text);
        unicode::width_utf8(bytes, text)
    } else {
        decode(bytes, encoding)
            .into_iter()
            .map(unicode::width)
            .sum()
    };
    Ok(Value::Int(width as i64))
}

const MB_ORD: &[Param] = &[STRING, ENCODING];

/// `mb_ord(string $string, ?string $encoding = null): int|false`
fn mb_ord(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let encoding = encoding::argument(ctx, a, 1, "mb_ord")?;
    reject_stateful(encoding, "mb_ord")?;
    let bytes = args::bytes(a, 0);
    let first = if encoding == Encoding::Utf8 {
        crate::codec::utf8_points(bytes).next()
    } else {
        decode(bytes, encoding).first().copied()
    };
    match first {
        None => Err(NativeError::value_error(
            "mb_ord(): Argument #1 ($string) must not be empty",
        )),
        Some(BAD) => Ok(Value::Bool(false)),
        Some(point) => Ok(Value::Int(i64::from(point))),
    }
}

const MB_CHR: &[Param] = &[Param::new("codepoint", ParamType::Int), ENCODING];

/// `mb_chr(int $codepoint, ?string $encoding = null): string|false`
fn mb_chr(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let encoding = encoding::argument(ctx, a, 1, "mb_chr")?;
    reject_stateful(encoding, "mb_chr")?;
    let Ok(point @ 0..=0x10FFFF) = u32::try_from(args::int(a, 0).unwrap_or(0)) else {
        return Ok(Value::Bool(false));
    };
    // Lone surrogates are not characters, but the UTF-16, UTF-32, UCS-2 and
    // UCS-4 encoders write them as they are, as PHP does; every other
    // encoder rejects them.
    let bytes = encode(&[point], encoding, &Substitute::None);
    Ok(if bytes.is_empty() {
        Value::Bool(false)
    } else {
        Value::from(bytes)
    })
}

/// `mb_ord` and `mb_chr` work on single characters, which ISO-2022-JP and
/// the transfer encodings do not have.
fn reject_stateful(encoding: Encoding, function: &str) -> Result<(), NativeError> {
    if encoding == Encoding::Iso2022Jp || encoding.transfer().is_some() {
        return Err(NativeError::value_error(format!(
            "{function}() does not support the \"{}\" encoding",
            encoding.name()
        )));
    }
    Ok(())
}

const MB_SCRUB: &[Param] = &[STRING, ENCODING];

/// `mb_scrub(string $string, ?string $encoding = null): string`: invalid
/// sequences become the substitute character.
fn mb_scrub(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let encoding = encoding::argument(ctx, a, 1, "mb_scrub")?;
    if encoding == Encoding::Utf8
        && args::string(a, 0).is_some_and(|string| string.text().is_utf8())
    {
        return Ok(args::value(a, 0).clone());
    }
    let points = decode(args::bytes(a, 0), encoding);
    let scrubbed = match encoding.transfer() {
        // PHP encodes the raw bytes again for these two...
        Some(Transfer::Base64 | Transfer::QuotedPrintable) => {
            let raw: Vec<u32> = args::bytes(a, 0)
                .iter()
                .map(|&byte| u32::from(byte))
                .collect();
            encode_result(ctx, &raw, encoding)
        }
        // ...and returns uuencode decoded.
        Some(Transfer::Uuencode) => points.iter().map(|&point| point as u8).collect(),
        _ => encode_result(ctx, &points, encoding),
    };
    Ok(Value::from(scrubbed))
}
