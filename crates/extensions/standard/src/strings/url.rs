//! Percent encoding: `urlencode("a b&c")` is `"a+b%26c"`.
//!
//! These work on bytes: a UTF-8 `é` is two bytes and becomes `%C3%A9`.

use phera_extension_api::{FunctionEntry, NativeEnv, NativeResult, Param, ParamType, Value, args};

use super::{Cursor, buffer, filled};

pub(super) const FUNCTIONS: &[FunctionEntry] = &[URLENCODE, RAWURLENCODE, URLDECODE, RAWURLDECODE];

/// Which of PHP's two percent encodings.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Encoding {
    /// `application/x-www-form-urlencoded`: a space is `+`.
    Form,
    /// RFC 3986: a space is `%20`, and `~` stays as it is.
    Raw,
}

/// The value of a hexadecimal digit, either case.
pub(super) fn hex_digit(byte: u8) -> Option<u8> {
    char::from(byte).to_digit(16).map(|digit| digit as u8)
}

/// `urlencode(string $string): string`, for a query string.
///
/// ```php
/// urlencode("a b&c~"); // "a+b%26c%7E"
/// ```
const URLENCODE: FunctionEntry = FunctionEntry::lean(
    "urlencode",
    &[Param::new("string", ParamType::String)],
    urlencode,
);

fn urlencode(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    encoded(args::value(arguments, 0), Encoding::Form)
}

/// `rawurlencode(string $string): string`, for a URL path.
///
/// ```php
/// rawurlencode("a b&c~"); // "a%20b%26c~"
/// ```
const RAWURLENCODE: FunctionEntry = FunctionEntry::lean(
    "rawurlencode",
    &[Param::new("string", ParamType::String)],
    rawurlencode,
);

fn rawurlencode(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    encoded(args::value(arguments, 0), Encoding::Raw)
}

/// `urldecode(string $string): string`
///
/// A `%` not followed by two hexadecimal digits is kept as it is.
///
/// ```php
/// urldecode("a+b%26c%zz"); // "a b&c%zz"
/// ```
const URLDECODE: FunctionEntry = FunctionEntry::lean(
    "urldecode",
    &[Param::new("string", ParamType::String)],
    urldecode,
);

fn urldecode(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    decode(args::value(arguments, 0), Encoding::Form)
}

/// `rawurldecode(string $string): string`, which leaves `+` alone.
///
/// ```php
/// rawurldecode("a+b%20c"); // "a+b c"
/// ```
const RAWURLDECODE: FunctionEntry = FunctionEntry::lean(
    "rawurldecode",
    &[Param::new("string", ParamType::String)],
    rawurldecode,
);

fn rawurldecode(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    decode(args::value(arguments, 0), Encoding::Raw)
}

pub(crate) fn encode(
    string: &[u8],
    encoding: Encoding,
) -> Result<Vec<u8>, phera_extension_api::NativeError> {
    let mut result = buffer(string.len().saturating_mul(3))?;
    encode_into(&mut result, string, encoding);
    Ok(result)
}

pub(crate) fn encode_into(result: &mut Vec<u8>, string: &[u8], encoding: Encoding) {
    // Most keys and values need no escaping. Copy the leading span at
    // once, then stream arbitrary binary input without slicing per escape.
    let plain = string
        .iter()
        .take_while(|&&byte| encoding.keeps(byte))
        .count();
    let (unchanged, string) = string.split_at(plain);
    result.extend_from_slice(unchanged);
    for &byte in string {
        if encoding.keeps(byte) {
            result.push(byte);
        } else if encoding == Encoding::Form && byte == b' ' {
            result.push(b'+');
        } else {
            result.extend_from_slice(&percent(byte));
        }
    }
}

impl Encoding {
    /// Whether `byte` stands for itself.
    #[inline(always)]
    fn keeps(self, byte: u8) -> bool {
        PLAIN[usize::from(byte)] || (self == Self::Raw && byte == b'~')
    }
}

/// The bytes both encodings leave alone.
const PLAIN: [bool; 256] = {
    let mut plain = [false; 256];
    let mut byte = 0;
    while byte < 256 {
        plain[byte] =
            (byte as u8).is_ascii_alphanumeric() || matches!(byte as u8, b'-' | b'_' | b'.');
        byte += 1;
    }
    plain
};

fn percent(byte: u8) -> [u8; 3] {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    [
        b'%',
        HEX[usize::from(byte >> 4)],
        HEX[usize::from(byte & 0xf)],
    ]
}

/// `urlencode()` of a string argument; one that needs no change is returned
/// as it is.
fn encoded(string: &Value, encoding: Encoding) -> NativeResult {
    let bytes = string.as_str_bytes().unwrap_or_default();
    let kept = bytes.iter().filter(|&&byte| encoding.keeps(byte)).count();
    if kept == bytes.len() {
        return Ok(string.clone());
    }
    let short = if encoding == Encoding::Form {
        bytes.iter().filter(|&&byte| byte == b' ').count()
    } else {
        0
    };
    let length = bytes
        .len()
        .saturating_add((bytes.len() - kept - short).saturating_mul(2));
    filled(length, |result| {
        let mut result = Cursor::new(result);
        for &byte in bytes {
            if encoding.keeps(byte) {
                result.push(byte);
            } else if encoding == Encoding::Form && byte == b' ' {
                result.push(b'+');
            } else {
                result.extend(&percent(byte));
            }
        }
    })
}

fn decode(argument: &Value, encoding: Encoding) -> NativeResult {
    let string = argument.as_str_bytes().unwrap_or_default();
    let changes = |byte: &u8| *byte == b'%' || (encoding == Encoding::Form && *byte == b'+');
    if !string.iter().any(changes) {
        return Ok(argument.clone());
    }
    let mut result = buffer(string.len())?;
    let mut cursor = 0;
    while cursor < string.len() {
        let byte = string[cursor];
        if byte == b'%'
            && let Some(&[high, low]) = string.get(cursor + 1..cursor + 3)
            && let (Some(high), Some(low)) = (hex_digit(high), hex_digit(low))
        {
            result.push(high * 16 + low);
            cursor += 3;
            continue;
        }
        result.push(if encoding == Encoding::Form && byte == b'+' {
            b' '
        } else {
            byte
        });
        cursor += 1;
    }
    Ok(Value::from(result))
}
