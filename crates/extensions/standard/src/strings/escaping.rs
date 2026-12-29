//! Backslash escapes: `addslashes("O'Reilly")` is `"O\'Reilly"`,
//! `stripcslashes('\x41\n')` is `"A"` and a line break.

use phera_extension_api::{
    FunctionEntry, InPlace, NativeEnv, NativeResult, Param, ParamType, Value, args,
};

use super::trim::character_mask;
use super::url::hex_digit;
use super::{Cursor, buffer, filled};

pub(super) const IN_PLACE: &[InPlace] = &[("addslashes", addslashes)];

pub(super) const FUNCTIONS: &[FunctionEntry] = &[
    ADDSLASHES,
    STRIPSLASHES,
    ADDCSLASHES,
    STRIPCSLASHES,
    QUOTEMETA,
];

/// The C escapes that `addcslashes` writes and `stripcslashes` reads, as
/// (byte, letter after the backslash).
const NAMED_ESCAPES: [(u8, u8); 7] = [
    (b'\n', b'n'),
    (b'\r', b'r'),
    (b'\t', b't'),
    (0x07, b'a'),
    (0x0b, b'v'),
    (0x08, b'b'),
    (0x0c, b'f'),
];

/// `addslashes(string $string): string`, a backslash before `'`, `"`, `\`
/// and NUL, which becomes `\0`.
///
/// ```php
/// addslashes("O'Reilly"); // "O\'Reilly"
/// ```
const ADDSLASHES: FunctionEntry = FunctionEntry::lean(
    "addslashes",
    &[Param::new("string", ParamType::String)],
    addslashes,
);

fn addslashes(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Below one full block, a clean string needs no position mask.
    if string.len() < 16 && string.iter().all(|&b| SLASH_ESCAPE[usize::from(b)] == 0) {
        return Ok(args::value(arguments, 0).clone());
    }

    let (blocks, tail) = string.as_chunks::<16>();
    let mut hits = blocks
        .iter()
        .map(|block| slash_mask(block))
        .chain(std::iter::once(slash_mask(tail)))
        .enumerate()
        .filter(|&(_, mask)| mask != 0);
    let Some(first) = hits.next() else {
        return Ok(args::value(arguments, 0).clone());
    };

    // Each escape adds one byte. Reuse the first mask so even a late
    // escape needs only one scan of the unchanged prefix.
    let hits = std::iter::once(first).chain(hits);
    let extra: usize = hits
        .clone()
        .map(|(_, mask)| mask.count_ones() as usize)
        .sum();
    filled(string.len().saturating_add(extra), |result| {
        // When every byte expands, each output pair is independent.
        if extra == string.len() {
            for (pair, &byte) in result.as_chunks_mut::<2>().0.iter_mut().zip(string) {
                *pair = [b'\\', escaped_byte(byte)];
            }
            return;
        }
        let mut out = Cursor::new(result);
        // For dense escapes, copying individual runs of a few bytes costs
        // more than writing the bytes in sequence.
        if extra > string.len() / 4 {
            for &byte in string {
                let escape = SLASH_ESCAPE[usize::from(byte)];
                if escape == 0 {
                    out.push(byte);
                } else {
                    out.push(b'\\');
                    out.push(escape);
                }
            }
            return;
        }

        let mut from = 0;
        for (block, mut mask) in hits {
            while mask != 0 {
                let at = block * 16 + mask.trailing_zeros() as usize;
                out.extend(&string[from..at]);
                out.push(b'\\');
                out.push(SLASH_ESCAPE[usize::from(string[at])]);
                from = at + 1;
                mask &= mask - 1;
            }
        }
        out.extend(&string[from..]);
    })
}

/// One bit per input byte, low bit first. Full blocks can compare all
/// lanes together. The final 0..15 bytes use the scalar escape table.
#[inline]
fn slash_mask(block: &[u8]) -> u16 {
    let mut mask = 0;
    for (i, &byte) in block.iter().enumerate() {
        let escape = if block.len() == 16 {
            needs_slash(byte)
        } else {
            SLASH_ESCAPE[usize::from(byte)] != 0
        };
        mask |= u16::from(escape) << i;
    }
    mask
}

#[inline]
const fn needs_slash(byte: u8) -> bool {
    (byte == 0) | (byte == b'\'') | (byte == b'"') | (byte == b'\\')
}

const fn escaped_byte(byte: u8) -> u8 {
    if byte == 0 { b'0' } else { byte }
}

/// The byte to write after a slash, or zero for an unchanged byte. NUL
/// itself escapes to the digit '0', so the sentinel is unambiguous.
const SLASH_ESCAPE: [u8; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < table.len() {
        if needs_slash(i as u8) {
            table[i] = escaped_byte(i as u8);
        }
        i += 1;
    }
    table
};

/// `stripslashes(string $string): string`, the reverse of `addslashes`.
///
/// Any backslash goes and keeps the byte after it; `\0` is NUL and a
/// backslash at the very end disappears.
///
/// ```php
/// stripslashes("O\\'Reilly"); // "O'Reilly"
/// ```
const STRIPSLASHES: FunctionEntry = FunctionEntry::lean(
    "stripslashes",
    &[Param::new("string", ParamType::String)],
    stripslashes,
);

fn stripslashes(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: no backslash means nothing is stripped.
    if !string.contains(&b'\\') {
        return Ok(arguments[0].clone());
    }
    let mut result = buffer(string.len())?;
    let mut bytes = string.iter();
    while let Some(&byte) = bytes.next() {
        if byte != b'\\' {
            result.push(byte);
        } else if let Some(&escaped) = bytes.next() {
            result.push(if escaped == b'0' { 0 } else { escaped });
        }
    }
    Ok(Value::from(result))
}

/// `quotemeta(string $string): string`, a backslash before each of
/// `. \ + * ? [ ^ ] ( $ )`.
///
/// ```php
/// quotemeta("1+1=2?"); // "1\+1=2\?"
/// ```
const QUOTEMETA: FunctionEntry = FunctionEntry::lean(
    "quotemeta",
    &[Param::new("string", ParamType::String)],
    quotemeta,
);

fn quotemeta(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: no meta-characters means no change.
    if !string.iter().any(|byte| b".\\+*?[^]($)".contains(byte)) {
        return Ok(arguments[0].clone());
    }
    let mut result = buffer(string.len().saturating_mul(2))?;
    for &byte in string {
        if b".\\+*?[^]($)".contains(&byte) {
            result.push(b'\\');
        }
        result.push(byte);
    }
    Ok(Value::from(result))
}

/// `addcslashes(string $string, string $characters): string`, C-style
/// escapes for the listed characters (ranges such as `"\0..\37"` allowed).
///
/// Control characters get their C name (`\n`, `\t`, …) or three octal
/// digits; other characters just a backslash.
///
/// ```php
/// addcslashes("foo[bar]", "A..Z"); // "foo[bar]"
/// addcslashes("a\tb\x01", "\0..\37"); // 'a\tb\001'
/// ```
const ADDCSLASHES: FunctionEntry = FunctionEntry::lean(
    "addcslashes",
    &[
        Param::new("string", ParamType::String),
        Param::new("characters", ParamType::String),
    ],
    addcslashes,
);

fn addcslashes(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // PHP returns an empty string before reading the list, so a bad range
    // in it does not warn.
    if string.is_empty() {
        return Ok(Value::from(""));
    }
    let escape = character_mask(context, "addcslashes", args::bytes(arguments, 1));
    // Fast path: no byte in the string is in the mask, so nothing changes.
    if !string.iter().any(|&byte| escape.contains(byte)) {
        return Ok(arguments[0].clone());
    }
    let mut result = buffer(string.len().saturating_mul(4))?;
    for &byte in string {
        if !escape.contains(byte) {
            result.push(byte);
            continue;
        }
        result.push(b'\\');
        if let Some(&(_, letter)) = NAMED_ESCAPES.iter().find(|(named, _)| *named == byte) {
            result.push(letter);
        } else if (32..=126).contains(&byte) {
            result.push(byte);
        } else {
            result.extend_from_slice(&[
                b'0' + (byte >> 6),
                b'0' + ((byte >> 3) & 7),
                b'0' + (byte & 7),
            ]);
        }
    }
    Ok(Value::from(result))
}

/// `stripcslashes(string $string): string`, reading C-style escapes: the
/// named ones, `\x` with one or two hexadecimal digits, and one to three
/// octal digits (wrapping above 255).
///
/// ```php
/// stripcslashes('\x41\102\n'); // "AB" and a line break
/// stripcslashes('\q');         // "q"
/// ```
const STRIPCSLASHES: FunctionEntry = FunctionEntry::lean(
    "stripcslashes",
    &[Param::new("string", ParamType::String)],
    stripcslashes,
);

fn stripcslashes(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: no backslash means no escapes to read.
    if !string.contains(&b'\\') {
        return Ok(arguments[0].clone());
    }
    let mut result = buffer(string.len())?;
    let mut cursor = 0;
    while cursor < string.len() {
        let byte = string[cursor];
        cursor += 1;
        if byte != b'\\' {
            result.push(byte);
            continue;
        }
        // A backslash at the end stays.
        let Some(&escaped) = string.get(cursor) else {
            result.push(byte);
            break;
        };
        cursor += 1;
        if let Some(&(named, _)) = NAMED_ESCAPES.iter().find(|(_, letter)| *letter == escaped) {
            result.push(named);
        } else {
            result.push(numeric_escape(escaped, string, &mut cursor));
        }
    }
    Ok(Value::from(result))
}

/// The byte a `\x41` or `\101` escape stands for, consuming its digits
/// after `cursor`; any other escaped byte stands for itself.
fn numeric_escape(escaped: u8, string: &[u8], cursor: &mut usize) -> u8 {
    if escaped == b'x' && string.get(*cursor).copied().and_then(hex_digit).is_some() {
        // `\x` and one or two hexadecimal digits.
        add_digits(0, 16, hex_digit, string, cursor)
    } else if let Some(first) = octal_digit(escaped) {
        // One to three octal digits; a value above 255 wraps around.
        add_digits(first, 8, octal_digit, string, cursor)
    } else {
        escaped
    }
}

/// `number` followed by up to two more digits from `cursor` on.
fn add_digits(
    mut number: u8,
    radix: u8,
    digit: fn(u8) -> Option<u8>,
    string: &[u8],
    cursor: &mut usize,
) -> u8 {
    for _ in 0..2 {
        let Some(value) = string.get(*cursor).copied().and_then(digit) else {
            break;
        };
        number = number.wrapping_mul(radix).wrapping_add(value);
        *cursor += 1;
    }
    number
}

fn octal_digit(byte: u8) -> Option<u8> {
    (b'0'..=b'7').contains(&byte).then(|| byte - b'0')
}
