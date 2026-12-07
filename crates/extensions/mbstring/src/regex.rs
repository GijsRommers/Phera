//! Multibyte regular expression splitting (`mb_split`), using the request's
//! `mb_regex_encoding()` (UTF-8 by default).
//!
//! ```php
//! mb_split('\s+', 'foo  bar baz');     // ['foo', 'bar', 'baz']
//! mb_split('\s+', 'foo  bar baz', 2);  // ['foo', 'bar baz']
//! mb_split('(?=\p{Lu})', 'fooBarBaz'); // ['foo', 'Bar', 'Baz']
//! ```
//!
//! Unlike `preg_split`, the pattern takes no delimiters and defaults to
//! Oniguruma's `'pr'` options (`.` matches `\n`, `^`/`$` match only at
//! string boundaries, Unicode character properties enabled).

use std::cell::RefCell;
use std::rc::Rc;

use pcre2::bytes::{Regex, RegexBuilder};
use phera_extension_api::value::TextKind;
use phera_extension_api::{
    FunctionEntry, InternedStr, NativeEnv, NativeResult, Param, ParamType, PhpArray, Registry,
    Value, args,
};

use crate::codec::{BAD, Substitute, boundaries, decode, encode};
use crate::encoding::Encoding;
use crate::state::Settings;
use crate::text::text_value;

pub fn register(registry: &mut Registry) {
    registry.function(FunctionEntry::lean("mb_split", MB_SPLIT, mb_split));
}

const MB_SPLIT: &[Param] = &[
    Param::new("pattern", ParamType::String),
    Param::new("string", ParamType::String),
    Param::new("limit", ParamType::Int).optional(),
];

/// PCRE2 JIT stack cap, matching `phera-ext-pcre` / `php_pcre.c`.
const JIT_STACK_MAX_SIZE: usize = 192 * 1024;

/// Number of compiled patterns kept per worker thread.
const CACHE_SLOTS: usize = 64;
/// Direct-mapped fast slots for interned literal patterns (such as `'\s+'`).
const LITERAL_SLOTS: usize = 8;

struct CacheEntry {
    pattern: Box<str>,
    regex: Rc<Regex>,
}

struct LiteralEntry {
    pattern: &'static InternedStr,
    regex: Rc<Regex>,
}

struct PatternCache {
    entries: Vec<CacheEntry>,
    next_evict: usize,
}

impl PatternCache {
    const fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_evict: 0,
        }
    }

    fn get_or_compile(&mut self, pattern: &str) -> Result<Rc<Regex>, String> {
        if let Some(entry) = self.entries.iter().find(|e| e.pattern.as_ref() == pattern) {
            return Ok(Rc::clone(&entry.regex));
        }
        let regex = Rc::new(compile(pattern)?);
        let entry = CacheEntry {
            pattern: pattern.into(),
            regex: Rc::clone(&regex),
        };
        if self.entries.len() < CACHE_SLOTS {
            self.entries.push(entry);
        } else {
            self.entries[self.next_evict] = entry;
            self.next_evict = (self.next_evict + 1) % CACHE_SLOTS;
        }
        Ok(regex)
    }
}

thread_local! {
    static CACHE: RefCell<PatternCache> = const { RefCell::new(PatternCache::new()) };
    static LITERALS: RefCell<[Option<LiteralEntry>; LITERAL_SLOTS]> =
        const { RefCell::new([const { None }; LITERAL_SLOTS]) };
}

fn literal_slot(pattern: &'static InternedStr) -> usize {
    let address = std::ptr::from_ref(pattern).addr() as u64;
    (address.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (64 - LITERAL_SLOTS.trailing_zeros())) as usize
}

fn compile(pattern: &str) -> Result<Regex, String> {
    RegexBuilder::new()
        .utf(true)
        .ucp(true)
        .dotall(true)
        .jit_if_available(true)
        .max_jit_stack_size(Some(JIT_STACK_MAX_SIZE))
        .build(pattern)
        .map_err(|error| format_compile_error(&error))
}

fn format_compile_error(error: &pcre2::Error) -> String {
    let description = error.to_string();
    let message = description
        .split_once(": ")
        .map_or(description.as_str(), |(_, rest)| rest);
    let message = message.split_once(": ").map_or(message, |(_, rest)| rest);
    format!("mb_split(): mbregex compile err: {message}")
}

fn get_cached(pattern: &str, literal: Option<&'static InternedStr>) -> Result<Rc<Regex>, String> {
    if let Some(interned) = literal {
        let slot = literal_slot(interned);
        let hit = LITERALS.with(|slots| {
            slots.borrow()[slot]
                .as_ref()
                .filter(|entry| std::ptr::eq(entry.pattern, interned))
                .map(|entry| Rc::clone(&entry.regex))
        });
        if let Some(regex) = hit {
            return Ok(regex);
        }
        let regex = CACHE.with(|cache| cache.borrow_mut().get_or_compile(pattern))?;
        LITERALS.with(|slots| {
            slots.borrow_mut()[slot] = Some(LiteralEntry {
                pattern: interned,
                regex: Rc::clone(&regex),
            });
        });
        return Ok(regex);
    }
    CACHE.with(|cache| cache.borrow_mut().get_or_compile(pattern))
}

/// `mb_split(string $pattern, string $string, int $limit = -1): array|false`
fn mb_split(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let encoding = ctx.state().slot_or_default::<Settings>().regex;
    let pattern_val = args::value(a, 0);
    let subject_val = args::value(a, 1);
    let pattern_bytes = args::bytes(a, 0);
    let subject_bytes = args::bytes(a, 1);
    let limit = args::int(a, 2).unwrap_or(-1);

    if encoding == Encoding::Utf8 {
        return split_utf8(
            ctx,
            pattern_val,
            pattern_bytes,
            subject_val,
            subject_bytes,
            limit,
        );
    }
    split_encoded(
        ctx,
        encoding,
        pattern_bytes,
        subject_val,
        subject_bytes,
        limit,
    )
}

fn split_utf8(
    ctx: &mut dyn NativeEnv,
    pattern_val: &Value,
    pattern_bytes: &[u8],
    subject_val: &Value,
    subject_bytes: &[u8],
    limit: i64,
) -> NativeResult {
    let Ok(pattern_str) = std::str::from_utf8(pattern_bytes) else {
        return Ok(Value::Bool(false));
    };
    let Ok(subject_str) = std::str::from_utf8(subject_bytes) else {
        return Ok(Value::Bool(false));
    };
    let literal = match pattern_val {
        Value::InternedStr(interned) => Some(*interned),
        _ => None,
    };
    let regex = match get_cached(pattern_str, literal) {
        Ok(regex) => regex,
        Err(warning) => {
            ctx.warning(warning);
            return Ok(Value::Bool(false));
        }
    };

    // PHP's mb_split treats limit == 0 identically to limit == 1 (returns [$string]).
    // Negative limits mean unlimited splits.
    if limit == 0 || limit == 1 {
        let mut pieces = PhpArray::with_capacity(1);
        pieces.push(subject_val.clone())?;
        return Ok(Value::from(pieces));
    }

    let text_kind = match subject_val.str_ref() {
        Some(s) => s.text(),
        None => TextKind::Utf8,
    };

    let ranges = match collect_split_ranges(&regex, subject_str, limit) {
        Ok(ranges) => ranges,
        Err(warning) => {
            ctx.warning(warning);
            return Ok(Value::Bool(false));
        }
    };

    if ranges.len() == 1 && ranges[0] == (0, subject_bytes.len()) {
        let mut pieces = PhpArray::with_capacity(1);
        pieces.push(subject_val.clone())?;
        return Ok(Value::from(pieces));
    }

    let mut pieces = PhpArray::with_capacity(ranges.len());
    for (start, end) in ranges {
        pieces.push(text_value(&subject_bytes[start..end], text_kind))?;
    }
    Ok(Value::from(pieces))
}

fn split_encoded(
    ctx: &mut dyn NativeEnv,
    encoding: Encoding,
    pattern_bytes: &[u8],
    subject_val: &Value,
    subject_bytes: &[u8],
    limit: i64,
) -> NativeResult {
    let Some(pattern_utf8) = decode_valid_utf8(pattern_bytes, encoding) else {
        return Ok(Value::Bool(false));
    };
    let subject_points = decode(subject_bytes, encoding);
    let mut subject_utf8 = String::with_capacity(subject_points.len());
    let mut utf8_bounds = Vec::with_capacity(subject_points.len() + 1);
    utf8_bounds.push(0);
    for &point in &subject_points {
        if point == BAD {
            return Ok(Value::Bool(false));
        }
        let Some(ch) = char::from_u32(point) else {
            return Ok(Value::Bool(false));
        };
        subject_utf8.push(ch);
        utf8_bounds.push(subject_utf8.len());
    }

    let regex = match get_cached(&pattern_utf8, None) {
        Ok(regex) => regex,
        Err(warning) => {
            ctx.warning(warning);
            return Ok(Value::Bool(false));
        }
    };

    if limit == 0 || limit == 1 {
        let mut pieces = PhpArray::with_capacity(1);
        pieces.push(subject_val.clone())?;
        return Ok(Value::from(pieces));
    }

    let ranges = match collect_split_ranges(&regex, &subject_utf8, limit) {
        Ok(ranges) => ranges,
        Err(warning) => {
            ctx.warning(warning);
            return Ok(Value::Bool(false));
        }
    };

    if ranges.len() == 1 && ranges[0] == (0, subject_utf8.len()) {
        let mut pieces = PhpArray::with_capacity(1);
        pieces.push(subject_val.clone())?;
        return Ok(Value::from(pieces));
    }

    let orig_bounds = if encoding != Encoding::Iso2022Jp {
        let b = boundaries(subject_bytes, encoding);
        (b.len() == subject_points.len() + 1).then_some(b)
    } else {
        None
    };

    let mut pieces = PhpArray::with_capacity(ranges.len());
    if let Some(orig_bounds) = orig_bounds {
        let mut cursor = 0usize;
        for (u_start, u_end) in ranges {
            while cursor < utf8_bounds.len() && utf8_bounds[cursor] < u_start {
                cursor += 1;
            }
            let orig_start = orig_bounds[cursor];
            while cursor < utf8_bounds.len() && utf8_bounds[cursor] < u_end {
                cursor += 1;
            }
            let orig_end = orig_bounds[cursor];
            pieces.push(Value::from(&subject_bytes[orig_start..orig_end]))?;
        }
    } else {
        for (u_start, u_end) in ranges {
            let chunk_points: Vec<u32> = subject_utf8[u_start..u_end]
                .chars()
                .map(u32::from)
                .collect();
            pieces.push(Value::from(encode(
                &chunk_points,
                encoding,
                &Substitute::None,
            )))?;
        }
    }
    Ok(Value::from(pieces))
}

fn decode_valid_utf8(bytes: &[u8], encoding: Encoding) -> Option<String> {
    let points = decode(bytes, encoding);
    let mut out = String::with_capacity(points.len());
    for point in points {
        if point == BAD {
            return None;
        }
        out.push(char::from_u32(point)?);
    }
    Some(out)
}

/// PHP's `php_mbregex.c` `mb_split` loop:
/// - Tracks `chunk_start` (start of next emitted slice) and `pos` (search cursor).
/// - When a match ends right at `pos` (zero-length match at the search cursor),
///   no split is emitted; `pos` advances by one character (or breaks at EOF).
/// - Otherwise `subject[chunk_start..match.start()]` is emitted, and both
///   `chunk_start` and `pos` move to `match.end()`.
fn collect_split_ranges(
    regex: &Regex,
    subject: &str,
    limit: i64,
) -> Result<Vec<(usize, usize)>, String> {
    let bytes = subject.as_bytes();
    let mut ranges = Vec::new();
    let mut chunk_start = 0usize;
    let mut pos = 0usize;
    let mut remaining = if limit < 0 { None } else { Some(limit.max(1)) };

    while remaining.is_none_or(|left| left > 1) && pos <= bytes.len() {
        match regex.find_at(bytes, pos) {
            Ok(Some(found)) => {
                let beg = found.start();
                let end = found.end();
                if end == pos {
                    if pos >= bytes.len() {
                        break;
                    }
                    let step = subject[pos..].chars().next().map_or(1, char::len_utf8);
                    pos += step;
                    continue;
                }
                ranges.push((chunk_start, beg));
                chunk_start = end;
                pos = end;
                if let Some(left) = &mut remaining {
                    *left -= 1;
                }
            }
            Ok(None) => break,
            Err(error) => {
                return Err(format!(
                    "mb_split(): mbregex search failure in mbsplit(): {error}"
                ));
            }
        }
    }
    ranges.push((chunk_start, bytes.len()));
    Ok(ranges)
}
