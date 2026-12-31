//! Length, case and byte order: `strtoupper("abc")` is `"ABC"`.
//!
//! PHP strings are bytes, and since PHP 8.2 these functions change the case
//! of the ASCII letters only, whatever the locale. A UTF-8 `é` keeps its
//! case, and `strrev` reverses the two bytes it is made of.

use crate::frameless;
use phera_extension_api::{
    DependsOn, FunctionEntry, InPlace, NativeEnv, NativeResult, Param, ParamType, Value, args,
};

/// These read their arguments where the caller put them.
pub(super) const IN_PLACE: &[InPlace] = &[("ucwords", ucwords)];

pub(super) const FUNCTIONS: &[FunctionEntry] = &[
    STRLEN, STRTOUPPER, STRTOLOWER, UCFIRST, LCFIRST, UCWORDS, STRREV,
];

/// `strlen(string $string): int`, the length in bytes.
///
/// ```php
/// strlen("héllo"); // 6: é takes two bytes in UTF-8
/// ```
const STRLEN: FunctionEntry =
    FunctionEntry::lean("strlen", &[Param::new("string", ParamType::String)], strlen)
        .depends_on(DependsOn::Arguments);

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
        return Ok(args::value(arguments, 0).clone());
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
)
.depends_on(DependsOn::Arguments);

fn strtolower(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: already lowercase, return the original without copying.
    if !string.iter().any(|byte| byte.is_ascii_uppercase()) {
        return Ok(args::value(arguments, 0).clone());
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
)
.depends_on(DependsOn::Arguments);

fn ucfirst(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: empty or first byte already uppercase (or not a letter).
    if string.first().is_none_or(|byte| !byte.is_ascii_lowercase()) {
        return Ok(args::value(arguments, 0).clone());
    }
    super::filled(string.len(), |result| {
        result.copy_from_slice(string);
        result[0].make_ascii_uppercase();
    })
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
)
.depends_on(DependsOn::Arguments);

fn lcfirst(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    // Fast path: empty or first byte already lowercase (or not a letter).
    if string.first().is_none_or(|byte| !byte.is_ascii_uppercase()) {
        return Ok(args::value(arguments, 0).clone());
    }
    super::filled(string.len(), |result| {
        result.copy_from_slice(string);
        result[0].make_ascii_lowercase();
    })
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

fn ucwords(context: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    let string = args::bytes(arguments, 0);
    if string.is_empty() {
        return Ok(args::value(arguments, 0).clone());
    }
    if args::given(arguments, 1) {
        let mask = super::trim::charmask(args::bytes(arguments, 1), |reason| {
            context.warning(format!("ucwords(): Invalid '..'-range{reason}"))
        });
        return Ok(uppercase_words(args::value(arguments, 0), string, |b| {
            mask.contains(b)
        }));
    }
    Ok(uppercase_words(args::value(arguments, 0), string, |b| {
        matches!(b, b' ' | 9..=13)
    }))
}

fn uppercase_words(original: &Value, bytes: &[u8], separator: impl Fn(u8) -> bool) -> Value {
    // Defer copying until a byte changes. PHP tests the preceding byte
    // after uppercasing it, which matters for custom alphabetic separators.
    let mut at_start = true;
    let Some(first) = bytes.iter().position(|&b| {
        let change = at_start && b.is_ascii_lowercase();
        at_start = separator(b);
        change
    }) else {
        return original.clone();
    };
    let mut out = bytes.to_vec();
    at_start = true;
    for byte in &mut out[first..] {
        if at_start {
            byte.make_ascii_uppercase();
        }
        at_start = separator(*byte);
    }
    Value::from(out)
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
