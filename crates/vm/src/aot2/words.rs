//! Built-in functions on short strings and numbers, answered from the words.
//!
//! ```php
//! if (ctype_digit($c) && ord($c) < 53) { $n = max($n, 5); }
//! ```
//!
//! None of these makes a [`Value`]: the bytes of a string are read where they
//! are, and an answer that fits is a word again. Everything that PHP would
//! convert, or say something about, is `None` here, with nothing done.

use phera_value::{PhpString, Value};

use super::abi::Aot2Val;
use super::heap::Heap;

pub(super) type WordNative = fn(&mut Heap, &[Aot2Val]) -> Option<Aot2Val>;

/// The function for a built-in one, by its lowercase name.
pub(super) fn word_native(name: &str) -> Option<WordNative> {
    Some(match name {
        "assert" => holds,
        "chr" => chr,
        "ord" => ord,
        "ctype_alnum" => |heap, args| in_class(heap, args, u8::is_ascii_alphanumeric),
        "ctype_alpha" => |heap, args| in_class(heap, args, u8::is_ascii_alphabetic),
        "ctype_digit" => |heap, args| in_class(heap, args, u8::is_ascii_digit),
        "ctype_lower" => |heap, args| in_class(heap, args, u8::is_ascii_lowercase),
        "ctype_punct" => |heap, args| in_class(heap, args, u8::is_ascii_punctuation),
        "ctype_space" => |heap, args| in_class(heap, args, |b| matches!(*b, 9..=13 | 32)),
        "ctype_upper" => |heap, args| in_class(heap, args, u8::is_ascii_uppercase),
        "ctype_xdigit" => |heap, args| in_class(heap, args, u8::is_ascii_hexdigit),
        "str_starts_with" => |heap, args| two(heap, args, |text, part| text.starts_with(part)),
        "str_ends_with" => |heap, args| two(heap, args, |text, part| text.ends_with(part)),
        "str_contains" => |heap, args| two(heap, args, |text, part| find(text, part).is_some()),
        "strpos" => strpos,
        "strcmp" => strcmp,
        "substr" => substr,
        "trim" => |heap, args| trim(heap, args, true, true),
        "ltrim" => |heap, args| trim(heap, args, true, false),
        "rtrim" => |heap, args| trim(heap, args, false, true),
        "strtolower" => |heap, args| {
            mapped(
                heap,
                args,
                u8::is_ascii_uppercase,
                <[u8]>::make_ascii_lowercase,
            )
        },
        "strtoupper" => |heap, args| {
            mapped(
                heap,
                args,
                u8::is_ascii_lowercase,
                <[u8]>::make_ascii_uppercase,
            )
        },
        "max\0two" => |_, args| of_two(args, |a, b| a >= b, |a, b| a >= b),
        "min\0two" => |_, args| of_two(args, |a, b| a < b, |a, b| a < b),
        "intdiv" => intdiv,
        "floor" => |_, args| rounded(args, f64::floor),
        "ceil" => |_, args| rounded(args, f64::ceil),
        _ => return None,
    })
}

/// Functions that also take what they have no answer for here, such as
/// `max($a, 'text')`, so that a call that declined has to be made after all.
pub fn often_declines(name: &str) -> bool {
    matches!(name, "max\0two" | "min\0two")
}

type Bytes = [u8; Aot2Val::SMALL_STR_MAX];

/// The strings that are the only arguments.
#[inline(always)]
fn strings<'a, const N: usize>(
    heap: &'a Heap,
    args: &[Aot2Val],
    temps: &'a mut [Bytes; N],
) -> Option<[&'a [u8]; N]> {
    let args: &[Aot2Val; N] = args.try_into().ok()?;
    if !args.iter().all(|arg| arg.is_string()) {
        return None;
    }
    let mut temps = temps.iter_mut();
    let mut texts = [&[][..]; N];
    for (text, &arg) in texts.iter_mut().zip(args) {
        *text = heap.bytes(arg, temps.next()?);
    }
    Some(texts)
}

fn in_class(heap: &mut Heap, args: &[Aot2Val], class: fn(&u8) -> bool) -> Option<Aot2Val> {
    let mut temps = [Bytes::default()];
    let [text] = strings(heap, args, &mut temps)?;
    Some(Aot2Val::bool(!text.is_empty() && text.iter().all(class)))
}

fn two(heap: &mut Heap, args: &[Aot2Val], test: fn(&[u8], &[u8]) -> bool) -> Option<Aot2Val> {
    let mut temps = [Bytes::default(); 2];
    let [text, part] = strings(heap, args, &mut temps)?;
    Some(Aot2Val::bool(test(text, part)))
}

/// `assert($condition, 'text')`, where the condition holds.
fn holds(_: &mut Heap, args: &[Aot2Val]) -> Option<Aot2Val> {
    let (condition, text) = match *args {
        [condition] => (condition, Aot2Val::NULL),
        [condition, text] => (condition, text),
        _ => return None,
    };
    let plain = text.is_string() || text.is_null();
    (condition == Aot2Val::bool(true) && plain).then_some(condition)
}

fn strcmp(heap: &mut Heap, args: &[Aot2Val]) -> Option<Aot2Val> {
    let mut temps = [Bytes::default(); 2];
    let [left, right] = strings(heap, args, &mut temps)?;
    // The difference of the first two that differ, or which one is longer.
    let unequal = left.iter().zip(right).find(|(a, b)| a != b);
    Some(Aot2Val::small(match unequal {
        Some((&a, &b)) => i32::from(a) - i32::from(b),
        None => left.len().cmp(&right.len()) as i32,
    }))
}

fn ord(heap: &mut Heap, args: &[Aot2Val]) -> Option<Aot2Val> {
    let mut temps = [Bytes::default()];
    let [text] = strings(heap, args, &mut temps)?;
    // Anything but one byte is deprecated.
    let &[byte] = text else { return None };
    Some(Aot2Val::small(byte.into()))
}

fn chr(_: &mut Heap, args: &[Aot2Val]) -> Option<Aot2Val> {
    let &[code] = args else { return None };
    if !code.is_int48() {
        return None;
    }
    Aot2Val::small_str(&[u8::try_from(code.small_int()).ok()?])
}

fn strpos(heap: &mut Heap, args: &[Aot2Val]) -> Option<Aot2Val> {
    let (strings_of, start) = match args {
        [_, _] => (args, 0),
        [both @ .., start] if both.len() == 2 && start.is_int48() => (both, start.small_int()),
        _ => return None,
    };
    let mut temps = [Bytes::default(); 2];
    let [text, part] = strings(heap, strings_of, &mut temps)?;
    let start = usize::try_from(start).ok()?;
    let found = find(text.get(start..)?, part);
    match found {
        Some(at) => Aot2Val::int48((start + at) as i64),
        None => Some(Aot2Val::FALSE),
    }
}

fn substr(heap: &mut Heap, args: &[Aot2Val]) -> Option<Aot2Val> {
    let (&text, rest) = args.split_first()?;
    let (start, length) = match *rest {
        [start] if start.is_int48() => (start.small_int(), None),
        [start, length] if start.is_int48() && length.is_null() => (start.small_int(), None),
        [start, length] if start.is_int48() && length.is_int48() => {
            (start.small_int(), Some(length.small_int()))
        }
        _ => return None,
    };
    let mut temp = [Bytes::default()];
    let [bytes] = strings(heap, &[text], &mut temp)?;
    // Both numbers have 48 bits, so nothing here overflows.
    let count = bytes.len() as i64;
    let start = match start < 0 {
        true => (count + start).max(0),
        false => start.min(count),
    };
    let end = match length {
        None => count,
        Some(length) if length < 0 => (count + length).max(start),
        Some(length) => (start + length).min(count),
    };
    part_of(heap, text, start as usize..end as usize)
}

fn trim(heap: &mut Heap, args: &[Aot2Val], left: bool, right: bool) -> Option<Aot2Val> {
    let &[text] = args else { return None };
    let mut temp = [Bytes::default()];
    let [bytes] = strings(heap, args, &mut temp)?;
    let kept = |byte: &u8| !matches!(*byte, b' ' | b'\n' | b'\r' | b'\t' | 11 | 0);
    let start = match left {
        true => bytes.iter().position(kept).unwrap_or(bytes.len()),
        false => 0,
    };
    let end = match right {
        true => bytes.iter().rposition(kept).map_or(start, |last| last + 1),
        false => bytes.len(),
    };
    part_of(heap, text, start..end)
}

/// The string with every byte changed, if one of them does change.
fn mapped(
    heap: &mut Heap,
    args: &[Aot2Val],
    changes: fn(&u8) -> bool,
    map: fn(&mut [u8]),
) -> Option<Aot2Val> {
    let &[text] = args else { return None };
    let mut temp = [Bytes::default()];
    let [bytes] = strings(heap, args, &mut temp)?;
    let count = bytes.len();
    if !bytes.iter().any(changes) {
        return Some(heap.shared(text));
    }
    if count <= Aot2Val::SMALL_STR_MAX {
        let mut short = Bytes::default();
        let short = &mut short[..count];
        short.copy_from_slice(bytes);
        map(short);
        return Aot2Val::small_str(short);
    }
    let mut bytes = bytes.to_vec();
    map(&mut bytes);
    Some(heap.import(Value::from(bytes)))
}

fn part_of(heap: &mut Heap, text: Aot2Val, range: std::ops::Range<usize>) -> Option<Aot2Val> {
    let mut temp = Bytes::default();
    let bytes = heap.bytes(text, &mut temp);
    let part = &bytes[range];
    if part.len() == bytes.len() {
        return Some(heap.shared(text));
    }
    if let Some(short) = Aot2Val::small_str(part) {
        return Some(short);
    }
    let part = Value::String(PhpString::from(part));
    Some(heap.import(part))
}

/// `max($a, $b)` and `min($a, $b)` written with two arguments: the first one
/// if `takes_first` says so, and the second one otherwise. That also decides
/// between two that are equal, two zeros and NAN.
fn of_two(
    args: &[Aot2Val],
    takes_first: fn(i64, i64) -> bool,
    takes_first_float: fn(f64, f64) -> bool,
) -> Option<Aot2Val> {
    let &[a, b] = args else { return None };
    let first = if a.is_int48() && b.is_int48() {
        takes_first(a.small_int(), b.small_int())
    } else if a.is_float() && b.is_float() {
        takes_first_float(a.as_float(), b.as_float())
    } else {
        return None;
    };
    Some(if first { a } else { b })
}

fn intdiv(_: &mut Heap, args: &[Aot2Val]) -> Option<Aot2Val> {
    let &[a, b] = args else { return None };
    if !a.is_int48() || !b.is_int48() {
        return None;
    }
    Aot2Val::int48(a.small_int().checked_div(b.small_int())?)
}

fn rounded(args: &[Aot2Val], round: fn(f64) -> f64) -> Option<Aot2Val> {
    let &[value] = args else { return None };
    value
        .is_float()
        .then(|| Aot2Val::float(round(value.as_float())))
}

fn find(text: &[u8], part: &[u8]) -> Option<usize> {
    match part {
        [] => Some(0),
        [byte] => text.iter().position(|at| at == byte),
        [first, ..] => {
            let last = text.len().checked_sub(part.len())?;
            let mut from = 0;
            while from <= last {
                let at = from + text[from..=last].iter().position(|at| at == first)?;
                if text[at..].starts_with(part) {
                    return Some(at);
                }
                from = at + 1;
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `min()` keeps the second argument unless the first is smaller, `max()`
    /// takes the first unless it is smaller. Zeros and NAN show it.
    #[test]
    fn two_arguments_that_neither_order_choose_as_php_does() {
        let answer = |name: &str, a: f64, b: f64| {
            let args = [Aot2Val::float(a), Aot2Val::float(b)];
            let answer = word_native(name).and_then(|word| word(&mut Heap::default(), &args));
            answer.expect("an answer for two floats").as_float()
        };
        assert!(answer("min\0two", -0.0, 0.0).is_sign_positive());
        assert!(answer("max\0two", -0.0, 0.0).is_sign_negative());
        assert_eq!(answer("min\0two", f64::NAN, 1.0), 1.0);
        assert_eq!(answer("max\0two", f64::NAN, 1.0), 1.0);
        assert!(answer("min\0two", 1.0, f64::NAN).is_nan());
        assert!(answer("max\0two", 1.0, f64::NAN).is_nan());
    }
}
