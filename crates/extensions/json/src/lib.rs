//! PHP's JSON extension: `json_encode`, `json_decode`, `json_validate` and
//! the last-error functions.
//!
//! ```php
//! json_encode(['a' => 1.0, 'b' => 'é']);  // {"a":1,"b":"\u00e9"}
//! json_decode('{"a":1}', true);           // ['a' => 1]
//! json_last_error_msg();                  // "No error"
//! ```
//!
//! Calls JsonSerializable before falling back to a backed enum case’s value.

/// Default flags and depth 512. The caller publishes the returned error,
/// or Error::None on success. Encoding declines objects, references and
/// arrays beyond the synchronous traversal budget before producing output.
pub mod frameless {
    pub use crate::{
        decode::json_decode_assoc as json_decode, encode::json_encode_array as json_encode,
        error::Error,
    };
}
mod decode;
mod encode;
mod error;
mod flags;
mod recursion;
mod string;

use error::Error;
use phera_extension_api::{
    ClassEntry, Extension, FunctionEntry, LeanPair, MethodEntry, Param, ParamType, Registry,
};

/// Check JSON syntax without changing the request's `json_last_error()`.
pub fn valid_json(bytes: &[u8], depth: usize) -> bool {
    decode::validate(bytes, depth, 0).is_ok()
}

/// `json_encode($value, $flags)` straight from Rust, for a value that holds
/// no objects or references and is small enough to check quickly: such a
/// value runs no PHP (`jsonSerialize()`), so no call is needed. `None` for
/// any other value; the caller then calls `json_encode` through its
/// context. Errors are reported as `json_encode` reports them.
pub fn encode_plain(
    context: &mut dyn phera_extension_api::Context,
    value: &phera_extension_api::Value,
    flags: i64,
) -> Option<phera_extension_api::NativeResult> {
    let mut arguments = [Some(value.clone()), None];
    if !encode::can_encode_sync(&arguments) {
        return None;
    }
    let value = arguments[0].take().unwrap_or_default();
    Some(encode::encode_sync(
        context,
        &[value, phera_extension_api::Value::Int(flags)],
    ))
}

/// `json_decode($json, $associative, 512, $flags)` on bytes the caller
/// already holds (a request body), without copying them into a PHP string.
pub fn decode(
    context: &mut dyn phera_extension_api::Context,
    json: &[u8],
    associative: bool,
    flags: i64,
) -> phera_extension_api::NativeResult {
    decode::decode_bytes(context, json, Some(associative), 512, flags)
}

/// The `JSON_*` flag values, for callers of [`encode_plain`] and [`decode`].
pub mod flag {
    pub use crate::flags::{
        INVALID_UTF8_SUBSTITUTE, PARTIAL_OUTPUT_ON_ERROR, THROW_ON_ERROR, UNESCAPED_SLASHES,
        UNESCAPED_UNICODE,
    };
}

pub struct Json;

impl Extension for Json {
    fn name(&self) -> &'static str {
        "json"
    }

    fn register(&self, registry: &mut Registry) {
        // How a fork of a snapshot gets this extension's request state.
        registry.fork_state::<crate::recursion::Active>(phera_extension_api::fresh_state);
        registry.fork_state::<crate::error::Error>(phera_extension_api::fresh_state);
        registry.class(ClassEntry {
            methods: const { &[MethodEntry::required("jsonSerialize", &[]).tentative_return("mixed")] },
            ..ClassEntry::interface("JsonSerializable")
        });
        const ENCODE: &[Param] = &[
            Param::new("value", ParamType::Mixed),
            Param::new("flags", ParamType::Int).optional(),
            Param::new("depth", ParamType::Int).optional(),
        ];
        registry.function_with_callback_loop(
            FunctionEntry::asynchronous("json_encode", ENCODE, encode::json_encode),
            encode::stepped::start,
        );
        registry.register_lean_selector("json_encode", |slots| {
            encode::can_encode_sync(slots).then_some(LeanPair {
                values: encode::encode_sync,
                window: encode::encode_sync,
            })
        });

        const DECODE: &[Param] = &[
            Param::new("json", ParamType::String),
            Param::new("associative", ParamType::Bool)
                .nullable()
                .optional(),
            Param::new("depth", ParamType::Int).optional(),
            Param::new("flags", ParamType::Int).optional(),
        ];

        const VALIDATE: &[Param] = &[
            Param::new("json", ParamType::String),
            Param::new("depth", ParamType::Int).optional(),
            Param::new("flags", ParamType::Int).optional(),
        ];
        registry.function(FunctionEntry::sync(
            "json_decode",
            DECODE,
            decode::json_decode,
        ));
        registry.function(FunctionEntry::lean(
            "json_validate",
            VALIDATE,
            decode::json_validate,
        ));
        registry.function(FunctionEntry::lean("json_last_error", &[], error::last));
        registry.function(FunctionEntry::lean(
            "json_last_error_msg",
            &[],
            error::message,
        ));
        for (name, return_type) in [
            ("json_encode", "string|false"),
            ("json_decode", "mixed"),
            ("json_validate", "bool"),
            ("json_last_error", "int"),
            ("json_last_error_msg", "string"),
        ] {
            registry.describe_function(name, return_type, None);
        }
        for &(name, value) in CONSTANTS {
            registry.constant(name, value);
        }
    }
}

const CONSTANTS: &[(&str, i64)] = &[
    ("JSON_HEX_TAG", flags::HEX_TAG),
    ("JSON_HEX_AMP", flags::HEX_AMP),
    ("JSON_HEX_APOS", flags::HEX_APOS),
    ("JSON_HEX_QUOT", flags::HEX_QUOT),
    ("JSON_FORCE_OBJECT", flags::FORCE_OBJECT),
    ("JSON_NUMERIC_CHECK", flags::NUMERIC_CHECK),
    ("JSON_UNESCAPED_SLASHES", flags::UNESCAPED_SLASHES),
    ("JSON_PRETTY_PRINT", flags::PRETTY_PRINT),
    ("JSON_UNESCAPED_UNICODE", flags::UNESCAPED_UNICODE),
    (
        "JSON_PARTIAL_OUTPUT_ON_ERROR",
        flags::PARTIAL_OUTPUT_ON_ERROR,
    ),
    ("JSON_PRESERVE_ZERO_FRACTION", flags::PRESERVE_ZERO_FRACTION),
    (
        "JSON_UNESCAPED_LINE_TERMINATORS",
        flags::UNESCAPED_LINE_TERMINATORS,
    ),
    ("JSON_OBJECT_AS_ARRAY", flags::OBJECT_AS_ARRAY),
    ("JSON_BIGINT_AS_STRING", flags::BIGINT_AS_STRING),
    ("JSON_INVALID_UTF8_IGNORE", flags::INVALID_UTF8_IGNORE),
    (
        "JSON_INVALID_UTF8_SUBSTITUTE",
        flags::INVALID_UTF8_SUBSTITUTE,
    ),
    ("JSON_THROW_ON_ERROR", flags::THROW_ON_ERROR),
    ("JSON_ERROR_NONE", Error::None as i64),
    ("JSON_ERROR_DEPTH", Error::Depth as i64),
    ("JSON_ERROR_STATE_MISMATCH", Error::State as i64),
    ("JSON_ERROR_CTRL_CHAR", Error::Control as i64),
    ("JSON_ERROR_SYNTAX", Error::Syntax as i64),
    ("JSON_ERROR_UTF8", Error::Utf8 as i64),
    ("JSON_ERROR_RECURSION", Error::Recursion as i64),
    ("JSON_ERROR_INF_OR_NAN", Error::Infinite as i64),
    ("JSON_ERROR_UNSUPPORTED_TYPE", Error::Unsupported as i64),
    ("JSON_ERROR_INVALID_PROPERTY_NAME", Error::Property as i64),
    ("JSON_ERROR_UTF16", Error::Utf16 as i64),
    ("JSON_ERROR_NON_BACKED_ENUM", Error::NonBackedEnum as i64),
];
