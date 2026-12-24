//! Base64: `base64_encode("hi")` is `"aGk="`.

use phera_extension_api::{
    FunctionEntry, InPlace, NativeEnv, NativeError, NativeResult, Param, ParamType, Value, args,
};

use super::{buffer, filled};

/// These read their arguments where the caller put them.
pub(super) const IN_PLACE: &[InPlace] = &[("base64_decode", base64_decode)];

pub(super) const FUNCTIONS: &[FunctionEntry] = &[BASE64_ENCODE, BASE64_DECODE];

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `base64_encode(string $string): string`, always padded with `=`.
///
/// ```php
/// base64_encode("hi");  // "aGk="
/// base64_encode("hi!"); // "aGkh"
/// ```
const BASE64_ENCODE: FunctionEntry = FunctionEntry::lean(
    "base64_encode",
    &[Param::new("string", ParamType::String)],
    base64_encode,
);

fn base64_encode(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    filled(encoded_length(string), |result| encode_into(result, string))
}

fn encoded_length(string: &[u8]) -> usize {
    string.len().div_ceil(3).saturating_mul(4)
}

/// Encodes bytes using the padded PHP Base64 alphabet.
pub fn encode(string: &[u8]) -> Result<Vec<u8>, NativeError> {
    let length = encoded_length(string);
    let mut result = buffer(length)?;
    result.resize(length, 0);
    encode_into(&mut result, string);
    Ok(result)
}

/// Writes the [`encoded_length`] letters of `string`.
fn encode_into(result: &mut [u8], string: &[u8]) {
    // Three bytes are four letters of six bits each.
    let letters = |first: u8, second: u8, third: u8| {
        [
            first >> 2,
            ((first & 0b11) << 4) | (second >> 4),
            ((second & 0b1111) << 2) | (third >> 6),
            third & 0b11_1111,
        ]
        .map(|letter| ALPHABET[usize::from(letter)])
    };
    let (groups, rest) = string.as_chunks::<3>();
    let (texts, _) = result.as_chunks_mut::<4>();
    for (text, &[first, second, third]) in texts.iter_mut().zip(groups) {
        *text = letters(first, second, third);
    }
    // A short last group is filled with zero bits and its missing letters
    // with `=`.
    let Some(text) = texts.get_mut(groups.len()) else {
        return;
    };
    match *rest {
        [first] => {
            *text = letters(first, 0, 0);
            text[2..].fill(b'=');
        }
        [first, second] => {
            *text = letters(first, second, 0);
            text[3] = b'=';
        }
        _ => {}
    }
}

/// `base64_decode(string $string, bool $strict = false): string|false`
///
/// By default, bytes outside the alphabet are skipped. In strict mode they
/// make the result `false`, as does anything after padding or a length that
/// no encoding produces; missing padding is still accepted. Whitespace is
/// skipped in both modes.
///
/// ```php
/// base64_decode("aGk=");        // "hi"
/// base64_decode("a G k");       // "hi"
/// base64_decode("aG*k", true);  // false
/// ```
const BASE64_DECODE: FunctionEntry = FunctionEntry::lean(
    "base64_decode",
    &[
        Param::new("string", ParamType::String),
        Param::new("strict", ParamType::Bool).optional(),
    ],
    base64_decode,
);

fn base64_decode(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    let strict = args::bool(arguments, 1).unwrap_or(false);
    if let Some(length) = plain_length(string) {
        let mut plain = true;
        let result = filled(length, |result| plain = decode_plain(result, string))?;
        if plain {
            return Ok(result);
        }
    }
    Ok(decode(string, strict)?.map_or(Value::Bool(false), Value::from))
}

/// The value of each Base64 letter; 64 and up for any other byte.
const VALUES: [u8; 256] = {
    let mut values = [64; 256];
    let mut value = 0;
    while value < ALPHABET.len() {
        values[ALPHABET[value] as usize] = value as u8;
        value += 1;
    }
    values
};

/// How many bytes `string` holds if it is whole groups of four letters, the
/// last one with at most two `=`, as every encoder writes it.
fn plain_length(string: &[u8]) -> Option<usize> {
    let (groups, []) = string.as_chunks::<4>() else {
        return None;
    };
    let padding = match groups.last()? {
        [_, _, b'=', b'='] => 2,
        [_, _, _, b'='] => 1,
        _ => 0,
    };
    Some(groups.len() * 3 - padding)
}

/// Decodes a string of [`plain_length`]; false when it has another byte,
/// which the general decoder skips or refuses.
fn decode_plain(result: &mut [u8], string: &[u8]) -> bool {
    let (groups, _) = string.as_chunks::<4>();
    let (bytes, last) = result.as_chunks_mut::<3>();
    let value = |letter: u8| VALUES[usize::from(letter)];
    let values = |&[a, b, c, d]: &[u8; 4]| [value(a), value(b), value(c), value(d)];
    let join = |[a, b, c, d]: [u8; 4]| [(a << 2) | (b >> 4), (b << 4) | (c >> 2), (c << 6) | d];
    let mut seen = 0;
    for (bytes, group) in bytes.iter_mut().zip(groups) {
        let values = values(group);
        seen |= values[0] | values[1] | values[2] | values[3];
        *bytes = join(values);
    }
    if !last.is_empty() {
        let mut values = values(&groups[groups.len() - 1]);
        // The missing letters are `=`.
        values[last.len() + 1..].fill(0);
        seen |= values[0] | values[1] | values[2];
        last.copy_from_slice(&join(values)[..last.len()]);
    }
    seen < 64
}

/// Decodes PHP Base64, skipping all non-alphabet bytes in non-strict mode.
pub fn decode(string: &[u8], strict: bool) -> Result<Option<Vec<u8>>, NativeError> {
    let mut result = buffer(string.len())?;
    let mut padding = 0;
    let mut letters = 0;
    // The bits of the current letter group that do not fill a byte yet.
    let mut pending = 0u8;
    for &byte in string {
        let value = match byte {
            b'=' => {
                padding += 1;
                continue;
            }
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b' ' | b'\t' | b'\r' | b'\n' => continue,
            _ if strict => return Ok(None),
            _ => continue,
        };
        if strict && padding > 0 {
            return Ok(None);
        }
        match letters % 4 {
            0 => pending = value << 2,
            1 => {
                result.push(pending | (value >> 4));
                pending = (value & 0b1111) << 4;
            }
            2 => {
                result.push(pending | (value >> 2));
                pending = (value & 0b11) << 6;
            }
            _ => result.push(pending | value),
        }
        letters += 1;
    }
    let impossible_length =
        letters % 4 == 1 || padding > 0 && (padding > 2 || (letters + padding) % 4 != 0);
    if strict && impossible_length {
        return Ok(None);
    }
    Ok(Some(result))
}
