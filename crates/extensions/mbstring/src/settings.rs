//! The request's settings, which the other functions fall back on:
//!
//! ```php
//! mb_internal_encoding('ISO-8859-1');
//! mb_strlen('é');                 // 2: now read as ISO-8859-1
//! mb_substitute_character('none');
//! mb_convert_encoding('aé', 'ASCII', 'UTF-8');  // "a"
//! mb_language('Japanese');
//! mb_get_info('mail_charset');    // "ISO-2022-JP"
//! ```
//!
//! [`crate::state`] holds them for the length of a request.

use phera_extension_api::{
    ArrayKey, FunctionEntry, NativeEnv, NativeError, NativeResult, Param, ParamType, PhpArray,
    Registry, Value, args,
};

use crate::codec::{Substitute, decode, encode};
use crate::encoding::{self, Encoding};
use crate::names::list;
use crate::state::{Language, Settings};

pub fn register(registry: &mut Registry) {
    registry.function(FunctionEntry::lean(
        "mb_internal_encoding",
        ONE_ENCODING,
        mb_internal_encoding,
    ));
    registry.function(FunctionEntry::lean(
        "mb_http_output",
        ONE_ENCODING,
        mb_http_output,
    ));
    registry.function(FunctionEntry::lean(
        "mb_regex_encoding",
        ONE_ENCODING,
        mb_regex_encoding,
    ));
    registry.describe_function("mb_regex_encoding", "string|bool", None);
    registry.function(FunctionEntry::lean(
        "mb_substitute_character",
        MB_SUBSTITUTE_CHARACTER,
        mb_substitute_character,
    ));
    registry.function(FunctionEntry::lean("mb_language", MB_LANGUAGE, mb_language));
    registry.function(FunctionEntry::lean(
        "mb_http_input",
        MB_HTTP_INPUT,
        mb_http_input,
    ));
    registry.function(FunctionEntry::lean("mb_get_info", MB_GET_INFO, mb_get_info));
    registry.function(FunctionEntry::lean(
        "mb_output_handler",
        MB_OUTPUT_HANDLER,
        mb_output_handler,
    ));
}

const ONE_ENCODING: &[Param] = &[Param::new("encoding", ParamType::String)
    .nullable()
    .optional()];

/// `mb_internal_encoding(?string $encoding = null): string|bool`: the
/// encoding of strings when a function is not given one.
fn mb_internal_encoding(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let Some(name) = args::string(a, 0) else {
        let current = ctx.state().slot_or_default::<Settings>().internal;
        return Ok(Value::from(current.name()));
    };
    let encoding = encoding::resolve(
        &name.to_string_lossy(),
        "mb_internal_encoding",
        1,
        "encoding",
    )?;
    ctx.state().slot_or_default::<Settings>().internal = encoding;
    Ok(Value::Bool(true))
}

/// `mb_http_output(?string $encoding = null): string|bool`: what
/// `mb_output_handler` converts to; `"pass"` leaves output alone.
fn mb_http_output(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let Some(name) = args::string(a, 0) else {
        let current = ctx.state().slot_or_default::<Settings>().output;
        return Ok(Value::from(current.map_or("pass", Encoding::name)));
    };
    let name = name.to_string_lossy();
    let output = if name == "pass" {
        None
    } else {
        Some(encoding::resolve(&name, "mb_http_output", 1, "encoding")?)
    };
    ctx.state().slot_or_default::<Settings>().output = output;
    Ok(Value::Bool(true))
}

/// mbregex uses a narrower alias table than mb_internal_encoding. In
/// particular UTF-16 and UCS-4 are fixed big endian even with a BOM.
pub(crate) fn regex_name(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Utf16Be => "UTF-16",
        Encoding::Utf32Be => "UCS-4",
        Encoding::Utf32Le => "UCS-4LE",
        Encoding::Big5 => "BIG5",
        Encoding::Cp936 => "EUC-CN",
        Encoding::Koi8R => "KOI8R",
        other => other.name(),
    }
}

fn regex_encoding(name: &str) -> Option<Encoding> {
    Some(match name.to_ascii_uppercase().as_str() {
        "UTF-8" | "UTF8" => Encoding::Utf8,
        "ASCII" | "US-ASCII" => Encoding::Ascii,
        "UTF-16" | "UTF-16BE" => Encoding::Utf16Be,
        "UTF-16LE" => Encoding::Utf16Le,
        "UCS-4" | "UTF-32" | "UTF-32BE" => Encoding::Utf32Be,
        "UCS-4LE" | "UTF-32LE" => Encoding::Utf32Le,
        "EUC-JP" | "EUCJP" | "X-EUC-JP" | "EUCJP-WIN" => Encoding::EucJp,
        "SJIS" | "CP932" | "MS932" | "SHIFT_JIS" | "SJIS-WIN" | "WINDOWS-31J" => Encoding::Sjis,
        "BIG5" | "BIG-5" | "BIGFIVE" | "CN-BIG5" | "BIG-FIVE" => Encoding::Big5,
        "EUC-CN" | "EUCCN" | "EUC_CN" | "GB2312" => Encoding::Cp936,
        "EUC-KR" | "EUCKR" | "EUC_KR" => Encoding::EucKr,
        "KOI8R" | "KOI8-R" => Encoding::Koi8R,
        iso if iso.starts_with("ISO-8859-") || iso.starts_with("ISO8859-") => Encoding::find(iso)?,
        _ => return None,
    })
}

fn mb_regex_encoding(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let Some(name) = args::string(a, 0) else {
        let current = ctx.state().slot_or_default::<Settings>().regex;
        return Ok(Value::from(regex_name(current)));
    };
    let name = name.to_string_lossy();
    let encoding = regex_encoding(&name).ok_or_else(|| NativeError::value_error(format!(
        "mb_regex_encoding(): Argument #1 ($encoding) must be a valid encoding, \"{name}\" given"
    )))?;
    ctx.state().slot_or_default::<Settings>().regex = encoding;
    Ok(Value::Bool(true))
}

const MB_SUBSTITUTE_CHARACTER: &[Param] =
    &[Param::new("substitute_character", ParamType::IntOrString)
        .nullable()
        .optional()];

/// `mb_substitute_character(string|int|null $substitute_character = null): string|int|bool`:
/// a code point, `"none"`, `"long"` or `"entity"`. The last code point set
/// stays in use for invalid bytes under `"long"` and `"entity"`.
fn mb_substitute_character(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let state = ctx.state().slot_or_default::<Settings>();
    if let Some(point) = args::int(a, 0) {
        let Some(character) = u32::try_from(point).ok().and_then(char::from_u32) else {
            return Err(NativeError::value_error(
                "mb_substitute_character(): Argument #1 ($substitute_character) \
                 is not a valid codepoint",
            ));
        };
        state.substitute_character = character;
        state.substitute = Substitute::Character(character);
        return Ok(Value::Bool(true));
    }
    let Some(name) = args::string(a, 0) else {
        return Ok(match state.substitute {
            Substitute::Character(character) => Value::Int(i64::from(u32::from(character))),
            Substitute::None => Value::from("none"),
            Substitute::Long(_) => Value::from("long"),
            Substitute::Entity(_) => Value::from("entity"),
        });
    };
    let stored = state.substitute_character;
    state.substitute = match name.to_string_lossy().to_ascii_lowercase().as_str() {
        "none" => Substitute::None,
        "long" => Substitute::Long(stored),
        "entity" => Substitute::Entity(stored),
        _ => {
            return Err(NativeError::value_error(concat!(
                "mb_substitute_character(): Argument #1 ($substitute_character) ",
                "must be \"none\", \"long\", \"entity\" or a valid codepoint"
            )));
        }
    };
    Ok(Value::Bool(true))
}
const MB_LANGUAGE: &[Param] = &[Param::new("language", ParamType::String)
    .nullable()
    .optional()];

/// `mb_language(?string $language = null): string|bool`
fn mb_language(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let Some(name) = args::string(a, 0) else {
        let current = ctx.state().slot_or_default::<Settings>().language;
        return Ok(Value::from(current.name()));
    };
    let name = name.to_string_lossy();
    let Some(language) = Language::parse(&name) else {
        return Err(NativeError::value_error(format!(
            "mb_language(): Argument #1 ($language) must be a valid language, \"{name}\" given"
        )));
    };
    ctx.state().slot_or_default::<Settings>().language = language;
    Ok(Value::Bool(true))
}

const MB_HTTP_INPUT: &[Param] = &[Param::new("type", ParamType::String).nullable().optional()];

/// `mb_http_input(?string $type = null): array|string|false`: Phera does
/// not translate request input, so there is never an input encoding to
/// report.
fn mb_http_input(_: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let kind = args::string(a, 0).map(|kind| kind.to_string_lossy().to_uppercase());
    match kind.as_deref() {
        None | Some("G" | "P" | "C" | "S" | "I") => Ok(Value::Bool(false)),
        Some("L") => Ok(Value::from("")),
        _ => Err(NativeError::value_error(concat!(
            "mb_http_input(): Argument #1 ($type) ",
            "must be one of \"G\", \"P\", \"C\", \"S\", \"I\", or \"L\""
        ))),
    }
}

const MB_GET_INFO: &[Param] = &[Param::new("type", ParamType::String).optional()];

/// `mb_get_info(string $type = "all"): array|string|int|false`
fn mb_get_info(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let settings = ctx.state().slot_or_default::<Settings>().clone();
    let substitute = mb_substitute_character(ctx, &[])?;
    let detect_order = list(
        settings
            .detect
            .iter()
            .map(|encoding| Value::from(encoding.name())),
    );
    let mail = settings.language.mail();
    let mut all = PhpArray::new();
    for (key, value) in [
        ("internal_encoding", Value::from(settings.internal.name())),
        (
            "http_output",
            Value::from(settings.output.map_or("pass", Encoding::name)),
        ),
        (
            "http_output_conv_mimetypes",
            Value::from("^(text/|application/xhtml\\+xml)"),
        ),
        ("mail_charset", Value::from(mail.charset)),
        ("mail_header_encoding", Value::from(mail.header_encoding)),
        ("mail_body_encoding", Value::from(mail.body_encoding)),
        ("illegal_chars", Value::Int(0)),
        ("encoding_translation", Value::from("Off")),
        ("language", Value::from(settings.language.name())),
        ("detect_order", detect_order),
        ("substitute_character", substitute),
        ("strict_detection", Value::from("Off")),
    ] {
        all.insert(ArrayKey::str(key), value);
    }
    let kind = args::string(a, 0).map_or_else(|| "all".into(), |kind| kind.to_string_lossy());
    match kind.as_str() {
        "all" => return Ok(Value::from(all)),
        "http_input" => return Ok(Value::Null),
        _ => {}
    }
    if let Some(value) = all.get(&ArrayKey::str(kind.as_str())) {
        return Ok(value.clone());
    }
    ctx.warning("mb_get_info(): argument #1 ($type) must be a valid type".into());
    Ok(Value::Bool(false))
}

const MB_OUTPUT_HANDLER: &[Param] = &[
    Param::new("string", ParamType::String),
    Param::new("status", ParamType::Int),
];

/// `mb_output_handler(string $string, int $status): string`: an output
/// buffer callback converting from the internal encoding to the HTTP output
/// encoding.
fn mb_output_handler(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let settings = ctx.state().slot_or_default::<Settings>();
    let Some(output) = settings.output else {
        return Ok(args::value(a, 0).clone());
    };
    let points = decode(args::bytes(a, 0), settings.internal);
    Ok(Value::from(encode(&points, output, &settings.substitute)))
}
