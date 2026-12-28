//! `htmlspecialchars("<a href='x'>")` is `"&lt;a href=&#039;x&#039;&gt;"`,
//! and `htmlspecialchars_decode` turns those five entities back.
//!
//! What the `$flags` select is parsed in [`options`]; the character
//! encodings and how PHP steps over invalid bytes in each are in
//! [`encoding`].

use phera_extension_api::{
    FunctionEntry, InPlace, NativeEnv, NativeResult, Param, ParamType, Value, args,
};

use super::buffer;
use super::url::hex_digit;
use crate::constants::{ENT_HTML401, ENT_QUOTES, ENT_SUBSTITUTE};

mod decode;
mod encoding;
mod entities;
mod full;
mod legacy;
mod options;

use encoding::{Decoded, Encoding};
use options::{Document, InvalidInput, Options};

/// These read their arguments where the caller put them.
pub(super) const IN_PLACE: &[InPlace] = &[
    ("htmlspecialchars", htmlspecialchars),
    ("htmlspecialchars_decode", htmlspecialchars_decode),
    ("html_entity_decode", decode::html_entity_decode),
];

pub(super) const FUNCTIONS: &[FunctionEntry] = &[
    HTMLSPECIALCHARS,
    full::HTMLENTITIES,
    HTMLSPECIALCHARS_DECODE,
    decode::HTML_ENTITY_DECODE,
    decode::GET_HTML_TRANSLATION_TABLE,
];

/// The `$flags` both functions default to.
const DEFAULT_FLAGS: i64 = ENT_QUOTES | ENT_SUBSTITUTE | ENT_HTML401;

/// `htmlspecialchars(string $string, int $flags = ENT_QUOTES |
/// ENT_SUBSTITUTE | ENT_HTML401, ?string $encoding = null, bool
/// $double_encode = true): string`, with `&`, `<`, `>` and the quotes the
/// flags name as entities.
///
/// Invalid bytes in the encoding (UTF-8 by default) are replaced by U+FFFD
/// with `ENT_SUBSTITUTE`, dropped with `ENT_IGNORE`, and otherwise make the
/// whole result empty. With `$double_encode` false, entities that are
/// already there stay as they are.
///
/// ```php
/// htmlspecialchars("<a href='x'>T&amp;C</a>");
/// // "&lt;a href=&#039;x&#039;&gt;T&amp;amp;C&lt;/a&gt;"
/// htmlspecialchars("T&amp;C", ENT_QUOTES, null, false); // "T&amp;C"
/// htmlspecialchars("\xff", ENT_QUOTES);                 // ""
/// ```
const HTMLSPECIALCHARS: FunctionEntry =
    FunctionEntry::lean("htmlspecialchars", ENCODE, htmlspecialchars);

const ENCODE: &[Param] = &[
    Param::new("string", ParamType::String),
    Param::new("flags", ParamType::Int)
        .with_default(phera_extension_api::ConstantValue::Int(DEFAULT_FLAGS)),
    Param::new("encoding", ParamType::String)
        .nullable()
        .optional(),
    Param::new("double_encode", ParamType::Bool)
        .with_default(phera_extension_api::ConstantValue::Bool(true)),
];

#[derive(Clone, Copy)]
enum SubstituteEntities {
    Special,
    All,
}

fn htmlspecialchars(context: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    encode(context, arguments, SubstituteEntities::Special)
}

fn encode(
    context: &mut dyn NativeEnv,
    arguments: &[impl args::Slot],
    entities: SubstituteEntities,
) -> NativeResult {
    let function = match entities {
        SubstituteEntities::Special => "htmlspecialchars",
        SubstituteEntities::All => "htmlentities",
    };
    let text = args::value(arguments, 0);
    let Some(input) = text.str_ref() else {
        return Ok(Value::from(""));
    };
    let string = input.as_bytes();
    let options = Options::from_flags(args::int(arguments, 1).unwrap_or(DEFAULT_FLAGS));
    // An empty string returns before the encoding is looked at, so an
    // unknown one does not warn.
    if string.is_empty() {
        return Ok(Value::from(""));
    }
    let encoding = Encoding::resolve(context, function, args::bytes(arguments, 2));
    let mut full = matches!(entities, SubstituteEntities::All);
    if full
        && !matches!(
            encoding,
            Encoding::Utf8 | Encoding::Latin1 | Encoding::SingleByte(_)
        )
    {
        context.notice(
            "htmlentities(): Only basic entities substitution is supported for multi-byte encodings other than UTF-8; functionality is equivalent to htmlspecialchars".into()
        );
        full = false;
    }
    let double_encode = args::bool(arguments, 3).unwrap_or(true);
    if !full
        && !options.replace_disallowed
        && matches!(encoding, Encoding::Utf8)
        && input.text().is_utf8()
    {
        return escape_text(text, string, options, double_encode);
    }
    let table = full
        .then(|| self::entities::translation(options.document, options.document != Document::Xml1));
    let mut result = buffer(string.len().saturating_mul(9))?;
    let mut cursor = 0;
    while cursor < string.len() {
        let rest = &string[cursor..];
        if !double_encode
            && let Some(entity) = entity_at(rest)
            && is_valid_entity(entity, options)
        {
            let length = entity.len() + 2;
            result.extend_from_slice(&rest[..length]);
            cursor += length;
            continue;
        }
        match encoding.next(rest) {
            Decoded::Invalid { length } => {
                match options.invalid {
                    InvalidInput::Ignore => {}
                    InvalidInput::Substitute => result.extend_from_slice(encoding.replacement()),
                    InvalidInput::Reject => return Ok(Value::from("")),
                }
                cursor += length;
            }
            Decoded::Valid { code, length } => {
                if let Some((name, extra)) = table
                    .and_then(|rows| full::entry(rows, &encoding, options, code, &rest[length..]))
                {
                    result.push(b'&');
                    result.extend_from_slice(name.as_bytes());
                    result.push(b';');
                    cursor += extra;
                } else if let Some(escaped) = escape(rest[0], options) {
                    result.extend_from_slice(escaped);
                } else if options.replace_disallowed
                    && if full {
                        !options.document.allows(full::unicode(&encoding, code))
                    } else {
                        encoding.disallowed(code, options.document)
                    }
                {
                    result.extend_from_slice(encoding.replacement());
                } else {
                    result.extend_from_slice(&rest[..length]);
                }
                cursor += length;
            }
        }
    }
    Ok(Value::from(result))
}

/// The bytes [`escape`] turns into an entity: always, or as a double or a
/// single quote.
const SPECIAL: [u8; 256] = {
    let mut special = [0; 256];
    special[b'&' as usize] = 1;
    special[b'<' as usize] = 1;
    special[b'>' as usize] = 1;
    special[b'"' as usize] = 2;
    special[b'\'' as usize] = 4;
    special
};

const BLOCK: usize = 16;

/// ASCII punctuation cannot be part of a multibyte UTF-8 character.
/// Check every lane together so plain blocks can be copied as a run.
fn clean_prefix(string: &[u8]) -> usize {
    let (blocks, _) = string.as_chunks::<BLOCK>();
    let clean = blocks.iter().take_while(|block| {
        !block.iter().fold(false, |found, &b| {
            found | (b == b'&') | (b == b'\'') | (b == b'<') | (b == b'>') | (b == b'"')
        })
    });
    clean.count() * BLOCK
}

/// Each input byte expands to at most six bytes. Write short strings in
/// one pass and let PHP keep a short result inline.
const SHORT_TEXT: usize = 64;

fn escape_short(string: &[u8], clean: usize, wanted: u8, document: Document) -> Value {
    let mut buffer = [0; SHORT_TEXT * 6];
    buffer[..clean].copy_from_slice(&string[..clean]);
    let mut used = clean;
    for &byte in &string[clean..] {
        if SPECIAL[usize::from(byte)] & wanted == 0 {
            buffer[used] = byte;
            used += 1;
        } else {
            with_entity(byte, document, |entity| {
                buffer[used..used + entity.len()].copy_from_slice(entity);
                used += entity.len();
            });
        }
    }
    Value::from(&buffer[..used])
}

/// `htmlspecialchars` of `string`, the bytes of `text`, when it is valid in
/// its encoding: the text between two special characters is copied whole,
/// and a text without any is returned as it is.
fn escape_text(text: &Value, string: &[u8], options: Options, double_encode: bool) -> NativeResult {
    let mut wanted = 1;
    for (quote, class) in [(b'"', 2), (b'\'', 4)] {
        if options.quotes.includes(quote) {
            wanted |= class;
        }
    }
    let mut result = Vec::new();
    let mut copied = 0;
    let mut start = clean_prefix(string);
    while start < string.len() {
        let end = (start + BLOCK).min(string.len());
        for (at, &byte) in (start..).zip(&string[start..end]) {
            if SPECIAL[usize::from(byte)] & wanted == 0 {
                continue;
            }
            if byte == b'&'
                && !double_encode
                && entity_at(&string[at..]).is_some_and(|entity| is_valid_entity(entity, options))
            {
                // The rest of the entity has no special character.
                continue;
            }
            if result.capacity() == 0 {
                if double_encode && string.len() <= SHORT_TEXT {
                    return Ok(escape_short(string, at, wanted, options.document));
                }
                result = buffer(string.len().saturating_add(32))?;
            }
            // A growing Vec may have spare capacity past the PHP size limit.
            let additional = at - copied + 6;
            if result.len().saturating_add(additional)
                > result.capacity().min(super::MAX_STRING_BYTES)
            {
                let length = with_entity(byte, options.document, |entity| entity.len());
                super::reserve(&mut result, at - copied + length)?;
            }
            if copied != at {
                result.extend_from_slice(&string[copied..at]);
            }
            with_entity(byte, options.document, |entity| {
                result.extend_from_slice(entity)
            });
            copied = at + 1;
        }
        start = end + clean_prefix(&string[end..]);
    }
    if copied == 0 {
        return Ok(text.clone());
    }
    super::reserve(&mut result, string.len() - copied)?;
    result.extend_from_slice(&string[copied..]);
    Ok(Value::from(result))
}

fn escape(byte: u8, options: Options) -> Option<&'static [u8]> {
    let class = SPECIAL[usize::from(byte)];
    (class == 1 || (class != 0 && options.quotes.includes(byte)))
        .then(|| with_entity(byte, options.document, |entity| entity))
}

/// Keep each fixed-size write visible to the compiler. HTML 4.01 has no
/// `&apos;`, so PHP writes the apostrophe as a number there.
#[inline]
fn with_entity<T>(byte: u8, document: Document, write: impl FnOnce(&'static [u8]) -> T) -> T {
    match byte {
        b'&' => write(b"&amp;"),
        b'<' => write(b"&lt;"),
        b'>' => write(b"&gt;"),
        b'"' => write(b"&quot;"),
        b'\'' if document == Document::Html401 => write(b"&#039;"),
        b'\'' => write(b"&apos;"),
        _ => unreachable!("not a special byte"),
    }
}

/// `htmlspecialchars_decode(string $string, int $flags = ENT_QUOTES |
/// ENT_SUBSTITUTE | ENT_HTML401): string`
///
/// Only the entities `htmlspecialchars` writes are decoded, by name or by
/// number; `&copy;` stays as it is.
///
/// ```php
/// htmlspecialchars_decode("&lt;b&gt; &#39;x&#x27; &copy;"); // "<b> 'x' &copy;"
/// htmlspecialchars_decode("&quot;", ENT_NOQUOTES);          // "&quot;"
/// ```
const HTMLSPECIALCHARS_DECODE: FunctionEntry = FunctionEntry::lean(
    "htmlspecialchars_decode",
    &[
        Param::new("string", ParamType::String),
        Param::new("flags", ParamType::Int).optional(),
    ],
    htmlspecialchars_decode,
);

fn htmlspecialchars_decode(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    let options = Options::from_flags(args::int(arguments, 1).unwrap_or(DEFAULT_FLAGS));
    // Fast path: without an ampersand no entity can start, so the string is
    // returned unchanged.
    if !string.contains(&b'&') {
        return Ok(args::value(arguments, 0).clone());
    }
    let mut result = buffer(string.len())?;
    let mut cursor = 0;
    while cursor < string.len() {
        let rest = &string[cursor..];
        if let Some(entity) = entity_at(rest)
            && let Some(decoded) = special_character(entity, options.document)
            && options.quotes.includes(decoded)
        {
            result.push(decoded);
            cursor += entity.len() + 2;
            continue;
        }
        result.push(rest[0]);
        cursor += 1;
    }
    Ok(Value::from(result))
}

/// The name of an entity at the start of `rest`, between `&` and `;`:
/// letters, digits and `#`, which is all that any entity has.
fn entity_at(rest: &[u8]) -> Option<&[u8]> {
    let name = rest.strip_prefix(b"&")?;
    let end = name
        .iter()
        .position(|&byte| !byte.is_ascii_alphanumeric() && byte != b'#')?;
    (name[end] == b';').then(|| &name[..end])
}

/// The code point of a numeric entity name such as `#39` or `#x27`; no
/// sign or space is allowed.
fn numeric_entity(name: &[u8]) -> Option<u32> {
    let digits = name.strip_prefix(b"#")?;
    let (radix, digits) = match digits {
        [b'x' | b'X', rest @ ..] => (16, rest),
        _ => (10, digits),
    };
    parse_numeric_digits(digits, radix)
}

fn parse_numeric_digits(digits: &[u8], radix: u32) -> Option<u32> {
    if digits.is_empty() {
        return None;
    }
    let mut code = 0u32;
    for &byte in digits {
        let digit = u32::from(hex_digit(byte)?);
        if digit >= radix {
            return None;
        }
        code = code.checked_mul(radix)?.checked_add(digit)?;
    }
    (code <= 0x10_ffff).then_some(code)
}

/// The special character an entity stands for, if it is one of the five.
fn special_character(name: &[u8], document: Document) -> Option<u8> {
    let code = match name {
        b"amp" => 38,
        b"lt" => 60,
        b"gt" => 62,
        b"quot" => 34,
        b"apos" if document != Document::Html401 => 39,
        _ => numeric_entity(name)?,
    };
    matches!(code, 34 | 38 | 39 | 60 | 62).then_some(code as u8)
}

/// Whether `htmlspecialchars` without double encoding keeps `&name;` as it
/// is: a named entity the document type knows, or a number it allows.
fn is_valid_entity(name: &[u8], options: Options) -> bool {
    let document = options.document;
    if let Some(code) = numeric_entity(name) {
        return !options.replace_disallowed
            || match document {
                Document::Html401 => true,
                Document::Html5 => {
                    (document.allows(code) || (0xd800..=0xdfff).contains(&code)) && code != 0x0d
                }
                _ => document.allows(code),
            };
    }
    entities::named(name, document).is_some()
}
