//! Length, case and byte order: `strtoupper("abc")` is `"ABC"`.
//!
//! PHP strings are bytes, and since PHP 8.2 these functions change the case
//! of the ASCII letters only, whatever the locale. A UTF-8 `é` keeps its
//! case, and `strrev` reverses the two bytes it is made of.

use crate::frameless;
use phera_extension_api::{FunctionEntry, NativeEnv, NativeResult, Param, ParamType, Value, args};

pub(super) const FUNCTIONS: &[FunctionEntry] = &[
    STRLEN, STRTOUPPER, STRTOLOWER, UCFIRST, LCFIRST, UCWORDS, STRREV,
];

/// `strlen(string $string): int`, the length in bytes.
///
/// ```php
/// strlen("héllo"); // 6: é takes two bytes in UTF-8
/// ```
const STRLEN: FunctionEntry =
    FunctionEntry::lean("strlen", &[Param::new("string", ParamType::String)], strlen);

fn strlen(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    Ok(Value::Int(frameless::strlen(args::bytes(arguments, 0))))
}

/// `strtoupper(string $string): string`
///
/// ```php
/// strtoupper("abc é"); // "ABC é"
/// ```
const STRTOUPPER: FunctionEntry = FunctionEntry::lean(
    "strtoupper",
    &[Param::new("string", ParamType::String)],
    strtoupper,
);

fn strtoupper(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: already uppercase, return the original without copying.
    if !string.iter().any(|byte| byte.is_ascii_lowercase()) {
        return Ok(arguments[0].clone());
    }
    Ok(Value::from(frameless::strtoupper(string)))
}

/// `strtolower(string $string): string`
///
/// ```php
/// strtolower("ABC É"); // "abc É"
/// ```
const STRTOLOWER: FunctionEntry = FunctionEntry::lean(
    "strtolower",
    &[Param::new("string", ParamType::String)],
    strtolower,
);

fn strtolower(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: already lowercase, return the original without copying.
    if !string.iter().any(|byte| byte.is_ascii_uppercase()) {
        return Ok(arguments[0].clone());
    }
    Ok(Value::from(frameless::strtolower(string)))
}

/// `ucfirst(string $string): string`, the first byte in upper case.
///
/// ```php
/// ucfirst("hello world"); // "Hello world"
/// ```
const UCFIRST: FunctionEntry = FunctionEntry::lean(
    "ucfirst",
    &[Param::new("string", ParamType::String)],
    ucfirst,
);

fn ucfirst(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: empty or first byte already uppercase (or not a letter).
    if string.first().is_none_or(|byte| !byte.is_ascii_lowercase()) {
        return Ok(arguments[0].clone());
    }
    let mut owned = string.to_vec();
    owned[0].make_ascii_uppercase();
    Ok(Value::from(owned))
}

/// `lcfirst(string $string): string`, the first byte in lower case.
///
/// ```php
/// lcfirst("Hello World"); // "hello World"
/// ```
const LCFIRST: FunctionEntry = FunctionEntry::lean(
    "lcfirst",
    &[Param::new("string", ParamType::String)],
    lcfirst,
);

fn lcfirst(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: empty or first byte already lowercase (or not a letter).
    if string.first().is_none_or(|byte| !byte.is_ascii_uppercase()) {
        return Ok(arguments[0].clone());
    }
    let mut owned = string.to_vec();
    owned[0].make_ascii_lowercase();
    Ok(Value::from(owned))
}

/// `ucwords(string $string, string $separators = " \t\r\n\f\v"): string`,
/// the first byte and every byte after a separator in upper case.
///
/// ```php
/// ucwords("hello big-world");      // "Hello Big-world"
/// ucwords("hello big-world", "-"); // "Hello big-World"
/// ```
const UCWORDS: FunctionEntry = FunctionEntry::lean(
    "ucwords",
    &[
        Param::new("string", ParamType::String),
        Param::new("separators", ParamType::String).optional(),
    ],
    ucwords,
);

fn ucwords(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let separators = if args::given(arguments, 1) {
        args::bytes(arguments, 1)
    } else {
        b" \t\r\n\x0c\x0b"
    };
    let string = args::bytes(arguments, 0);
    let mut after_separator = true;
    // Fast path: scan first; when no byte would change, return the original.
    if !string.iter().any(|&byte| {
        let changed = after_separator && byte.is_ascii_lowercase();
        after_separator = separators.contains(&byte);
        changed
    }) {
        return Ok(arguments[0].clone());
    }
    let mut after_separator = true;
    let result: Vec<u8> = string
        .iter()
        .map(|&byte| {
            let changed = if after_separator {
                byte.to_ascii_uppercase()
            } else {
                byte
            };
            after_separator = separators.contains(&byte);
            changed
        })
        .collect();
    Ok(Value::from(result))
}

/// `strrev(string $string): string`, the bytes in reverse order.
///
/// ```php
/// strrev("abc"); // "cba"
/// ```
const STRREV: FunctionEntry =
    FunctionEntry::lean("strrev", &[Param::new("string", ParamType::String)], strrev);

fn strrev(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let mut string = args::bytes(arguments, 0).to_vec();
    string.reverse();
    Ok(Value::from(string))
}
