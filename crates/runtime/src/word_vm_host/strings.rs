//! Kernels over strings: standard, mbstring, PCRE, ctype and hash.
//!
//! Each borrows the bytes of its arguments from the heap, or from the word
//! itself for a short string, and calls the extension's `frameless`
//! function with them.

use phera_ext_ctype::frameless as ctype;
use phera_ext_hash::frameless as hashes;
use phera_ext_mbstring::frameless as mb;
use phera_ext_pcre::frameless as pcre;
use phera_ext_standard::frameless::{self as standard, CharMask, FormatArg};
use phera_value::PhpArray;
use phera_vm::word_vm::heap::WordStr;
use phera_vm::word_vm::{WordArray, WordVal, WordVm};

use super::host_state;

/// The bytes of a string argument.
#[inline(always)]
pub(super) fn text<'v>(vm: &'v WordVm<'_>, word: WordVal) -> Option<WordStr<'v>> {
    let word = vm.heap.deref(word);
    word.is_string().then(|| vm.heap.strings.bytes(word))
}

/// An integer argument, or the default of one that was left out.
#[inline(always)]
pub(super) fn int_or(vm: &WordVm<'_>, word: WordVal, default: i64) -> Option<i64> {
    if word.is_undef() {
        return Some(default);
    }
    vm.heap.as_int(vm.heap.deref(word))
}

/// A `?int` argument whose default is null.
#[inline(always)]
pub(super) fn optional_int(vm: &WordVm<'_>, word: WordVal) -> Option<Option<i64>> {
    let word = vm.heap.deref(word);
    if word.is_unset() {
        return Some(None);
    }
    vm.heap.as_int(word).map(Some)
}

/// A `bool` argument whose default is false.
pub(super) fn flag(vm: &WordVm<'_>, word: WordVal) -> Option<bool> {
    match vm.heap.deref(word) {
        WordVal::UNDEF | WordVal::FALSE => Some(false),
        WordVal::TRUE => Some(true),
        _ => None,
    }
}

/// A position, or false where there is none.
fn position(vm: &mut WordVm<'_>, found: Option<usize>) -> WordVal {
    found.map_or(WordVal::FALSE, |at| vm.heap.int(at as i64))
}

fn string(vm: &mut WordVm<'_>, bytes: &[u8]) -> Option<WordVal> {
    Some(vm.heap.strings.create(bytes))
}

pub(super) fn strlen(vm: &mut WordVm<'_>, s: WordVal, _: WordVal, _: WordVal) -> Option<WordVal> {
    let length = standard::strlen(&text(vm, s)?);
    Some(vm.heap.int(length))
}

/// The range of `whole` that `part`, a slice of it, covers.
fn range_of(whole: &[u8], part: &[u8]) -> std::ops::Range<usize> {
    if part.is_empty() {
        return 0..0;
    }
    let start = part.as_ptr().addr() - whole.as_ptr().addr();
    start..start + part.len()
}

/// A slice of a string argument as a new string.
fn cut(
    vm: &mut WordVm<'_>,
    s: WordVal,
    part: impl for<'b> FnOnce(&'b [u8]) -> &'b [u8],
) -> Option<WordVal> {
    let s = vm.heap.deref(s);
    let bytes = text(vm, s)?;
    let range = range_of(&bytes, part(&bytes));
    if range.len() == bytes.len() {
        return Some(vm.heap.own(s));
    }
    Some(vm.heap.strings.slice(s, range))
}

pub(super) fn substr(
    vm: &mut WordVm<'_>,
    s: WordVal,
    from: WordVal,
    length: WordVal,
) -> Option<WordVal> {
    let from = vm.heap.as_int(vm.heap.deref(from))?;
    let length = optional_int(vm, length)?;
    cut(vm, s, |bytes| standard::substr(bytes, from, length))
}

macro_rules! search {
    ($($name:ident,)*) => {$(
        pub(super) fn $name(
            vm: &mut WordVm<'_>,
            s: WordVal,
            needle: WordVal,
            offset: WordVal,
        ) -> Option<WordVal> {
            let offset = int_or(vm, offset, 0)?;
            let found = standard::$name(&text(vm, s)?, &text(vm, needle)?, offset).ok()?;
            Some(position(vm, found))
        }
    )*};
}
search! { strpos, stripos, strrpos, strripos, }

macro_rules! test {
    ($($name:ident,)*) => {$(
        pub(super) fn $name(
            vm: &mut WordVm<'_>,
            s: WordVal,
            needle: WordVal,
            _: WordVal,
        ) -> Option<WordVal> {
            let found = standard::$name(&text(vm, s)?, &text(vm, needle)?);
            Some(WordVal::bool(found))
        }
    )*};
}
test! { str_contains, str_starts_with, str_ends_with, }

pub(super) fn str_replace(
    vm: &mut WordVm<'_>,
    needle: WordVal,
    replacement: WordVal,
    subject: WordVal,
) -> Option<WordVal> {
    let mut count = 0;
    let replaced = standard::str_replace(
        &text(vm, needle)?,
        &text(vm, replacement)?,
        &text(vm, subject)?,
        &mut count,
    );
    match replaced.ok()? {
        Some(replaced) => string(vm, replaced.as_bytes()),
        None => Some(vm.heap.own(vm.heap.deref(subject))),
    }
}

/// A string with every byte changed on its own.
fn map_bytes(vm: &mut WordVm<'_>, s: WordVal, change: fn(&mut [u8])) -> Option<WordVal> {
    let mut bytes = text(vm, s)?.to_vec();
    change(&mut bytes);
    Some(vm.heap.strings.adopt(bytes))
}

pub(super) fn strtolower(
    vm: &mut WordVm<'_>,
    s: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    map_bytes(vm, s, <[u8]>::make_ascii_lowercase)
}

pub(super) fn strtoupper(
    vm: &mut WordVm<'_>,
    s: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    map_bytes(vm, s, <[u8]>::make_ascii_uppercase)
}

/// The second argument of `trim`. A malformed range warns, so it declines.
fn mask(vm: &WordVm<'_>, characters: WordVal) -> Option<CharMask> {
    if characters.is_undef() {
        return Some(CharMask::WHITESPACE);
    }
    let mut malformed = false;
    let mask = standard::charmask(&text(vm, characters)?, |_| malformed = true);
    (!malformed).then_some(mask)
}

macro_rules! trims {
    ($($name:ident,)*) => {$(
        pub(super) fn $name(
            vm: &mut WordVm<'_>,
            s: WordVal,
            characters: WordVal,
            _: WordVal,
        ) -> Option<WordVal> {
            let mask = mask(vm, characters)?;
            cut(vm, s, |bytes| standard::$name(bytes, mask))
        }
    )*};
}
trims! { trim, ltrim, rtrim, }

pub(super) fn explode(
    vm: &mut WordVm<'_>,
    separator: WordVal,
    s: WordVal,
    limit: WordVal,
) -> Option<WordVal> {
    let s = vm.heap.deref(s);
    let separator = text(vm, separator)?;
    if separator.is_empty() || !s.is_string() {
        return None;
    }
    if !limit.is_undef() {
        let limit = int_or(vm, limit, i64::MAX)?;
        let parts = standard::explode(&separator, &text(vm, s)?, limit).ok()?;
        return vm.from_value(&phera_value::Value::from(parts)).ok();
    }
    // Where each part is, so that each is copied once, to its own slot.
    let mut parts = smallvec::SmallVec::<[std::ops::Range<usize>; 16]>::new();
    let bytes = vm.heap.strings.bytes(s);
    let mut start = 0;
    while let Some(at) = standard::strpos(&bytes[start..], &separator, 0).ok()? {
        parts.push(start..start + at);
        start += at + separator.len();
    }
    parts.push(start..bytes.len());
    let mut list = Vec::with_capacity(parts.len());
    for part in parts {
        list.push(vm.heap.strings.slice(s, part));
    }
    Some(vm.heap.array(WordArray::list(list)))
}

/// `implode($separator, $array)`, or the array alone.
pub(super) fn implode(
    vm: &mut WordVm<'_>,
    separator: WordVal,
    array: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let (separator, array) = if array.is_undef() {
        (WordVal::EMPTY_STR, separator)
    } else {
        (separator, array)
    };
    let array = vm.heap.deref(array);
    let separator = text(vm, separator)?;
    if !array.is_array() {
        return None;
    }
    let mut joined = Vec::new();
    let elements = vm
        .heap
        .array_ref(array)
        .into_iter()
        .flat_map(WordArray::iter);
    for (at, (_, element)) in elements.enumerate() {
        if at != 0 {
            joined.extend_from_slice(&separator);
        }
        let element = vm.heap.deref(element);
        if element.is_string() {
            joined.extend_from_slice(&vm.heap.strings.bytes(element));
        } else if let Some(number) = vm.heap.as_int(element) {
            use std::io::Write;
            write!(joined, "{number}").ok()?;
        } else if element.is_true() {
            joined.push(b'1');
        } else if !element.is_unset() && !element.is_bool() {
            return None;
        }
    }
    Some(vm.heap.strings.adopt(joined))
}

pub(super) fn sprintf(
    vm: &mut WordVm<'_>,
    format: WordVal,
    first: WordVal,
    second: WordVal,
) -> Option<WordVal> {
    let (first, second) = (vm.heap.deref(first), vm.heap.deref(second));
    // Short strings live in their word, so the bytes are taken out first.
    let (first_text, second_text) = (text(vm, first), text(vm, second));
    let values = [(first, &first_text), (second, &second_text)];
    let values =
        values
            .iter()
            .filter(|(word, _)| !word.is_undef())
            .map(|(word, text)| match text {
                Some(text) => FormatArg::Bytes(text),
                None => vm
                    .heap
                    .as_int(*word)
                    .map_or(FormatArg::Unsupported, FormatArg::Int),
            });
    let result = standard::sprintf(&text(vm, format)?, values)?;
    string(vm, result.as_bytes())
}

pub(super) fn str_repeat(
    vm: &mut WordVm<'_>,
    s: WordVal,
    times: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let times = vm.heap.as_int(vm.heap.deref(times))?;
    let repeated = standard::str_repeat(&text(vm, s)?, times).ok()?;
    Some(vm.heap.strings.adopt(repeated))
}

/// `substr_replace($string, $replace, $offset)`, to the end of the string.
pub(super) fn substr_replace(
    vm: &mut WordVm<'_>,
    s: WordVal,
    replacement: WordVal,
    offset: WordVal,
) -> Option<WordVal> {
    let offset = vm.heap.as_int(vm.heap.deref(offset))?;
    let result = standard::substr_replace(&text(vm, s)?, &text(vm, replacement)?, offset, None);
    string(vm, result.ok()?.as_bytes())
}

pub(super) fn strtr(
    vm: &mut WordVm<'_>,
    s: WordVal,
    from: WordVal,
    to: WordVal,
) -> Option<WordVal> {
    let result = standard::strtr(&text(vm, s)?, &text(vm, from)?, &text(vm, to)?);
    string(vm, result.as_bytes())
}

pub(super) fn rawurlencode(
    vm: &mut WordVm<'_>,
    s: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let encoded = standard::rawurlencode(&text(vm, s)?).ok()?;
    Some(vm.heap.strings.adopt(encoded))
}

pub(super) fn urlencode(
    vm: &mut WordVm<'_>,
    s: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let encoded = standard::urlencode(&text(vm, s)?).ok()?;
    Some(vm.heap.strings.adopt(encoded))
}

/// An mbstring call without an encoding, or with UTF-8, while the program
/// has the default settings.
fn is_utf8(vm: &mut WordVm<'_>, encoding: WordVal) -> Option<()> {
    let named = encoding.is_undef()
        || encoding.is_null()
        || text(vm, encoding)?.eq_ignore_ascii_case(b"UTF-8");
    (named && host_state(vm).default_text).then_some(())
}

pub(super) fn mb_strlen(
    vm: &mut WordVm<'_>,
    s: WordVal,
    encoding: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    is_utf8(vm, encoding)?;
    let length = mb::mb_strlen_utf8(&text(vm, s)?, None);
    Some(vm.heap.int(length as i64))
}

pub(super) fn mb_substr(
    vm: &mut WordVm<'_>,
    s: WordVal,
    from: WordVal,
    length: WordVal,
) -> Option<WordVal> {
    is_utf8(vm, WordVal::UNDEF)?;
    let from = vm.heap.as_int(vm.heap.deref(from))?;
    let length = optional_int(vm, length)?;
    let bytes = text(vm, s)?;
    let part = mb::mb_substr_utf8(&bytes, None, from, length, &mb::Substitute::default()).ok()?;
    let part = part.into_owned();
    Some(vm.heap.strings.adopt(part))
}

pub(super) fn mb_strpos(
    vm: &mut WordVm<'_>,
    s: WordVal,
    needle: WordVal,
    offset: WordVal,
) -> Option<WordVal> {
    is_utf8(vm, WordVal::UNDEF)?;
    let offset = int_or(vm, offset, 0)?;
    let found = mb::mb_strpos_utf8(&text(vm, s)?, &text(vm, needle)?, offset).ok()?;
    Some(position(vm, found))
}

macro_rules! cases {
    ($($name:ident => $kernel:path,)*) => {$(
        pub(super) fn $name(
            vm: &mut WordVm<'_>,
            s: WordVal,
            encoding: WordVal,
            _: WordVal,
        ) -> Option<WordVal> {
            is_utf8(vm, encoding)?;
            let changed = $kernel(&text(vm, s)?, &mb::Substitute::default());
            match changed {
                Some(changed) => string(vm, changed.as_bytes()),
                None => Some(vm.heap.own(vm.heap.deref(s))),
            }
        }
    )*};
}
cases! {
    mb_strtolower => mb::mb_strtolower_utf8,
    mb_strtoupper => mb::mb_strtoupper_utf8,
}

pub(super) fn mb_check_encoding(
    vm: &mut WordVm<'_>,
    s: WordVal,
    encoding: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    is_utf8(vm, encoding)?;
    Some(WordVal::bool(mb::mb_check_encoding_utf8(&text(vm, s)?)))
}

/// Only from UTF-8 to UTF-8: what makes sure of an encoding.
pub(super) fn mb_convert_encoding(
    vm: &mut WordVm<'_>,
    s: WordVal,
    to: WordVal,
    from: WordVal,
) -> Option<WordVal> {
    if to.is_undef() {
        return None;
    }
    is_utf8(vm, to)?;
    is_utf8(vm, from)?;
    mb::mb_convert_encoding_utf8(&text(vm, s)?)?;
    Some(vm.heap.own(vm.heap.deref(s)))
}

pub(super) fn preg_match(
    vm: &mut WordVm<'_>,
    pattern: WordVal,
    subject: WordVal,
    matches: WordVal,
) -> Option<WordVal> {
    if !matches.is_undef() && !vm.takes_anything(matches) {
        return None;
    }
    let settings = *host_state(vm).request.slot_or_default::<pcre::Settings>();
    let mut groups = PhpArray::empty_rc();
    let wanted = (!matches.is_undef()).then_some(&mut groups);
    // The ordinary function warns about a pattern and records an error.
    let matched =
        pcre::preg_match(&text(vm, pattern)?, &text(vm, subject)?, wanted, settings).ok()?;
    *host_state(vm).request.slot_or_default::<pcre::Error>() = pcre::Error::None;
    if matches.is_ref() {
        let groups = vm.from_value(&phera_value::Value::Array(groups)).ok()?;
        let old = std::mem::replace(vm.heap.referent_mut(matches), groups);
        // What its destructors throw is raised after the call.
        vm.drop_quietly(old);
    }
    Some(WordVal::small(i32::from(matched)))
}

pub(super) fn preg_replace(
    vm: &mut WordVm<'_>,
    pattern: WordVal,
    replacement: WordVal,
    subject: WordVal,
) -> Option<WordVal> {
    let settings = *host_state(vm).request.slot_or_default::<pcre::Settings>();
    let replaced = pcre::preg_replace(
        &text(vm, pattern)?,
        &text(vm, replacement)?,
        &text(vm, subject)?,
        -1,
        &mut 0,
        settings,
    )
    .ok()?;
    *host_state(vm).request.slot_or_default::<pcre::Error>() = pcre::Error::None;
    match replaced {
        Some(replaced) => string(vm, replaced.as_bytes()),
        None => Some(vm.heap.own(vm.heap.deref(subject))),
    }
}

macro_rules! classes {
    ($($name:ident,)*) => {$(
        /// Of a string. A number is deprecated and goes the ordinary way.
        pub(super) fn $name(vm: &mut WordVm<'_>, s: WordVal, _: WordVal, _: WordVal) -> Option<WordVal> {
            Some(WordVal::bool(ctype::$name(&text(vm, s)?)))
        }
    )*};
}
classes! {
    ctype_alnum, ctype_alpha, ctype_cntrl, ctype_digit, ctype_graph, ctype_lower,
    ctype_print, ctype_punct, ctype_space, ctype_upper, ctype_xdigit,
}

pub(super) fn hash(
    vm: &mut WordVm<'_>,
    algorithm: WordVal,
    data: WordVal,
    binary: WordVal,
) -> Option<WordVal> {
    let binary = flag(vm, binary)?;
    let mut out = [0; 128];
    let digest = hashes::hash(&text(vm, algorithm)?, &text(vm, data)?, binary, &mut out).ok()?;
    string(vm, digest)
}

pub(super) fn hash_hmac(
    vm: &mut WordVm<'_>,
    algorithm: WordVal,
    data: WordVal,
    key: WordVal,
) -> Option<WordVal> {
    let mut out = [0; 128];
    let algorithm = text(vm, algorithm)?;
    let digest = hashes::hash_hmac(
        &algorithm,
        &text(vm, data)?,
        &text(vm, key)?,
        false,
        &mut out,
    )
    .ok()??;
    string(vm, digest)
}

pub(super) fn hash_equals(
    vm: &mut WordVm<'_>,
    known: WordVal,
    user: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    Some(WordVal::bool(hashes::hash_equals(
        &text(vm, known)?,
        &text(vm, user)?,
    )))
}
