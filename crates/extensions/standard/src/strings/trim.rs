//! Trimming: `trim("  hi\n")` is `"hi"`, `rtrim("1.500", "0")` is `"1.5"`.
//!
//! The list of characters to strip may contain ranges: `trim($s, "a..z")`.
//! [`character_mask`] reads such a list, for `addcslashes` and
//! `str_word_count` as well.

use phera_extension_api::{
    DependsOn, FunctionEntry, NativeEnv, NativeResult, Param, ParamType, Value, args,
};

pub(super) const FUNCTIONS: &[FunctionEntry] = &[TRIM, LTRIM, RTRIM, CHOP];

/// One bit per possible byte, including non-ASCII ranges.
#[derive(Clone, Copy)]
pub struct CharMask([u64; 4]);
impl CharMask {
    /// PHP includes NUL and vertical tab but excludes form feed.
    pub const WHITESPACE: Self =
        Self([1 | 1 << 9 | 1 << 10 | 1 << 11 | 1 << 13 | 1 << 32, 0, 0, 0]);
    fn insert(&mut self, b: u8) {
        self.0[usize::from(b >> 6)] |= 1 << (b & 63);
    }
    pub fn contains(&self, b: u8) -> bool {
        self.0[usize::from(b >> 6)] & (1 << (b & 63)) != 0
    }
}

/// The bytes a character list such as `"a..z\n"` names, as `php_charmask`
/// in ext/standard/string.c reads it.
///
/// `x..y` with `x <= y` is the range of bytes from `x` to `y`. Any other
/// `..` warns (PHP tries to say what is wrong with it) and then counts as
/// characters: `"z..a"` names `z`, `.` and `a`.
pub(super) fn character_mask(context: &mut dyn NativeEnv, function: &str, list: &[u8]) -> CharMask {
    charmask(list, |reason| {
        context.warning(format!("{function}(): Invalid '..'-range{reason}"))
    })
}

/// Report each malformed range in encounter order.
pub fn charmask(list: &[u8], mut warn: impl FnMut(&'static str)) -> CharMask {
    let mut mask = CharMask([0; 4]);
    let mut cursor = 0;
    while cursor < list.len() {
        let byte = list[cursor];
        if let &[_, b'.', b'.', last, ..] = &list[cursor..]
            && last >= byte
        {
            for b in byte..=last {
                mask.insert(b);
            }
            cursor += 4;
            continue;
        }
        if byte == b'.' && list.get(cursor + 1) == Some(&b'.') {
            // The first dot of a bad range is dropped; the second one is
            // read as a character on the next step.
            let reason = if cursor == 0 {
                ", no character to the left of '..'"
            } else if cursor + 2 >= list.len() {
                ", no character to the right of '..'"
            } else if list[cursor - 1] > list[cursor + 2] {
                ", '..'-range needs to be incrementing"
            } else {
                ""
            };
            warn(reason);
        } else {
            mask.insert(byte);
        }
        cursor += 1;
    }
    mask
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
    Both,
}

/// The string without the listed characters at the start, the end or both.
fn trim_with(
    context: &mut dyn NativeEnv,
    arguments: &[Value],
    function: &str,
    side: Side,
) -> NativeResult {
    let original = args::bytes(arguments, 0);
    let mask = if args::given(arguments, 1) {
        character_mask(context, function, args::bytes(arguments, 1))
    } else {
        CharMask::WHITESPACE
    };
    let trimmed = match side {
        Side::Left => crate::frameless::ltrim(original, mask),
        Side::Right => crate::frameless::rtrim(original, mask),
        Side::Both => crate::frameless::trim(original, mask),
    };
    Ok(if trimmed.len() == original.len() {
        arguments[0].clone()
    } else {
        Value::from(trimmed)
    })
}

/// `trim(string $string, string $characters = " \n\r\t\v\0"): string`
///
/// ```php
/// trim("  hello\n");       // "hello"
/// trim("[hello]", "[]");   // "hello"
/// trim("abcba", "a..b");   // "c"
/// ```
const TRIM: FunctionEntry = FunctionEntry::lean(
    "trim",
    &[
        Param::new("string", ParamType::String),
        Param::new("characters", ParamType::String).optional(),
    ],
    trim,
)
.depends_on(DependsOn::Arguments);

fn trim(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    trim_with(context, arguments, "trim", Side::Both)
}

/// `ltrim(string $string, string $characters = " \n\r\t\v\0"): string`,
/// trimming the start only.
///
/// ```php
/// ltrim("0012", "0"); // "12"
/// ```
const LTRIM: FunctionEntry = FunctionEntry::lean(
    "ltrim",
    &[
        Param::new("string", ParamType::String),
        Param::new("characters", ParamType::String).optional(),
    ],
    ltrim,
)
.depends_on(DependsOn::Arguments);

fn ltrim(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    trim_with(context, arguments, "ltrim", Side::Left)
}

/// `rtrim(string $string, string $characters = " \n\r\t\v\0"): string`,
/// trimming the end only.
///
/// ```php
/// rtrim("line\r\n"); // "line"
/// ```
const RTRIM: FunctionEntry = FunctionEntry::lean(
    "rtrim",
    &[
        Param::new("string", ParamType::String),
        Param::new("characters", ParamType::String).optional(),
    ],
    rtrim,
)
.depends_on(DependsOn::Arguments);

fn rtrim(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    trim_with(context, arguments, "rtrim", Side::Right)
}

/// `chop()`, another name for `rtrim()`; its warnings name `chop()`.
const CHOP: FunctionEntry = FunctionEntry::lean(
    "chop",
    &[
        Param::new("string", ParamType::String),
        Param::new("characters", ParamType::String).optional(),
    ],
    chop,
);

fn chop(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    trim_with(context, arguments, "chop", Side::Right)
}
