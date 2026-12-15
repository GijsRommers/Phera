//! Kernels over arrays, and JSON.
//!
//! The extensions' own array functions take a `PhpArray`. Copying a word
//! array into one to look up a key would cost more than the lookup, so these
//! work on the VM's arrays; what they decline still goes through the
//! extension.

use phera_ext_json::frameless as json;
use phera_value::Value;
use phera_vm::word_vm::{WordArray, WordKey, WordVal, WordVm};

use super::host_state;
use super::strings::{flag, optional_int, text};

/// An array argument without PHP references inside, which a built-in has to
/// look through or keep.
fn plain_array(vm: &WordVm<'_>, word: WordVal) -> Option<WordVal> {
    let word = vm.heap.deref(word);
    let plain = word.is_array()
        && vm
            .heap
            .array_ref(word)
            .is_none_or(|array| !array.has_references());
    plain.then_some(word)
}

/// A new array made of words that other arrays hold.
fn sharing(vm: &mut WordVm<'_>, mut array: WordArray) -> Option<WordVal> {
    vm.heap.own_elements(&mut array);
    Some(vm.heap.array(array))
}

/// The key a string or an integer names.
fn key(vm: &WordVm<'_>, word: WordVal) -> Option<WordKey> {
    let word = vm.heap.deref(word);
    if word.is_string() {
        return Some(vm.heap.strings.key(word));
    }
    vm.heap.as_int(word).map(WordKey::int)
}

/// A key as a value that its array still owns. A very large integer needs a
/// box of its own and is left to the ordinary function.
fn key_word(key: WordKey) -> Option<WordVal> {
    match key.as_string() {
        Some(word) => Some(word),
        None => WordVal::int48(key.as_int()?),
    }
}

pub(super) fn array_key_exists(
    vm: &mut WordVm<'_>,
    wanted: WordVal,
    array: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let array = vm.heap.deref(array);
    if !array.is_array() {
        return None;
    }
    let key = key(vm, wanted)?;
    let array = vm.heap.array_ref(array);
    Some(WordVal::bool(array.is_some_and(|array| {
        array.find(key, &vm.heap.strings).is_some()
    })))
}

/// Where `array_search` finds the needle.
fn find(
    vm: &mut WordVm<'_>,
    needle: WordVal,
    array: WordVal,
    strict: WordVal,
) -> Option<(WordVal, Option<usize>)> {
    let (needle, array) = (vm.heap.deref(needle), vm.heap.deref(array));
    let strict = flag(vm, strict)?;
    if !array.is_array() || needle.is_undef() {
        return None;
    }
    Some((array, vm.search(needle, array, strict)?))
}

pub(super) fn in_array(
    vm: &mut WordVm<'_>,
    needle: WordVal,
    array: WordVal,
    strict: WordVal,
) -> Option<WordVal> {
    let (_, found) = find(vm, needle, array, strict)?;
    Some(WordVal::bool(found.is_some()))
}

pub(super) fn array_search(
    vm: &mut WordVm<'_>,
    needle: WordVal,
    array: WordVal,
    strict: WordVal,
) -> Option<WordVal> {
    let (array, found) = find(vm, needle, array, strict)?;
    let Some(at) = found else {
        return Some(WordVal::FALSE);
    };
    let key = key_word(vm.heap.array_ref(array)?.key_at(at))?;
    Some(vm.heap.own(key))
}

/// `array_keys($array)`, without a value to look for.
pub(super) fn array_keys(
    vm: &mut WordVm<'_>,
    array: WordVal,
    filter: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let array = vm.heap.deref(array);
    if !array.is_array() || !filter.is_undef() {
        return None;
    }
    let elements = vm
        .heap
        .array_ref(array)
        .into_iter()
        .flat_map(WordArray::iter);
    let keys = elements
        .map(|(key, _)| key_word(key))
        .collect::<Option<Vec<_>>>()?;
    sharing(vm, WordArray::list(keys))
}

fn values(vm: &mut WordVm<'_>, array: WordVal) -> Option<WordVal> {
    let array = plain_array(vm, array)?;
    let Some(source) = vm.heap.array_ref(array) else {
        return Some(array);
    };
    let list = source.iter().map(|(_, value)| value).collect();
    sharing(vm, WordArray::list(list))
}

pub(super) fn array_values(
    vm: &mut WordVm<'_>,
    array: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    values(vm, array)
}

/// Adds an element as `array_merge` does: an integer key is renumbered, a
/// string key replaces what is there.
fn merge_into(vm: &WordVm<'_>, result: &mut WordArray, key: WordKey, value: WordVal) {
    if !key.is_string() {
        result.append(value);
    } else if let Some(at) = result.find(key, &vm.heap.strings) {
        *result.at_mut(at) = value;
    } else {
        result.insert_new(key, value);
    }
}

pub(super) fn array_merge(
    vm: &mut WordVm<'_>,
    a: WordVal,
    b: WordVal,
    c: WordVal,
) -> Option<WordVal> {
    if a.is_undef() {
        return Some(WordVal::EMPTY_ARR);
    }
    let mut sources = smallvec::SmallVec::<[WordVal; 3]>::new();
    let mut room = 0;
    for source in [a, b, c] {
        if !source.is_undef() {
            let source = plain_array(vm, source)?;
            room += vm.heap.array_len(source);
            sources.push(source);
        }
    }
    let mut result = WordArray::with_capacity(room);
    for source in sources {
        for (key, value) in vm
            .heap
            .array_ref(source)
            .into_iter()
            .flat_map(WordArray::iter)
        {
            merge_into(vm, &mut result, key, value);
        }
    }
    sharing(vm, result)
}

/// `array_slice($array, $offset, $length)`, renumbering the integer keys.
pub(super) fn array_slice(
    vm: &mut WordVm<'_>,
    array: WordVal,
    offset: WordVal,
    length: WordVal,
) -> Option<WordVal> {
    let array = plain_array(vm, array)?;
    let offset = vm.heap.as_int(vm.heap.deref(offset))?;
    let length = optional_int(vm, length)?;
    let count = vm.heap.array_len(array) as i64;
    let start = if offset < 0 {
        offset.saturating_add(count).max(0)
    } else {
        offset.min(count)
    };
    let end = match length {
        None => count,
        Some(length) if length < 0 => count.saturating_add(length),
        Some(length) => start.saturating_add(length).min(count),
    };
    let wanted = usize::try_from(end - start).unwrap_or_default();
    let mut result = WordArray::with_capacity(wanted);
    let elements = vm
        .heap
        .array_ref(array)
        .into_iter()
        .flat_map(WordArray::iter);
    for (key, value) in elements.skip(start as usize).take(wanted) {
        merge_into(vm, &mut result, key, value);
    }
    sharing(vm, result)
}

pub(super) fn array_push(
    vm: &mut WordVm<'_>,
    array: WordVal,
    first: WordVal,
    second: WordVal,
) -> Option<WordVal> {
    let own = vm.array_in(array)?;
    let target = vm.heap.array_mut(own)?;
    if !target.has_room_for(2) {
        return None;
    }
    for value in [first, second] {
        if !value.is_undef() {
            let value = vm.heap.deref(value);
            let value = vm.heap.own(value);
            vm.heap.array_mut(own)?.append(value);
        }
    }
    let length = vm.heap.array_len(own);
    Some(vm.heap.int(length as i64))
}

/// Takes an element out of a variable's array with `take`.
fn take_from(
    vm: &mut WordVm<'_>,
    array: WordVal,
    take: fn(&mut WordArray) -> Option<(WordKey, WordVal)>,
) -> Option<WordVal> {
    if !array.is_ref() {
        return None;
    }
    plain_array(vm, array)?;
    let own = vm.array_in(array)?;
    let Some((key, value)) = take(vm.heap.array_mut(own)?) else {
        return Some(WordVal::NULL);
    };
    if let Some(key) = key.as_string() {
        vm.drop_quietly(key);
    }
    Some(value)
}

pub(super) fn array_pop(
    vm: &mut WordVm<'_>,
    array: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    take_from(vm, array, WordArray::pop)
}

pub(super) fn array_shift(
    vm: &mut WordVm<'_>,
    array: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    take_from(vm, array, WordArray::shift)
}

pub(super) fn array_flip(
    vm: &mut WordVm<'_>,
    array: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let array = plain_array(vm, array)?;
    let mut result = WordArray::with_capacity(vm.heap.array_len(array));
    for (old_key, value) in vm
        .heap
        .array_ref(array)
        .into_iter()
        .flat_map(WordArray::iter)
    {
        let new_key = key(vm, value)?;
        let value = key_word(old_key)?;
        match result.find(new_key, &vm.heap.strings) {
            Some(at) => *result.at_mut(at) = value,
            None => {
                result.insert_new(new_key, value);
            }
        }
    }
    sharing(vm, result)
}

pub(super) fn array_reverse(
    vm: &mut WordVm<'_>,
    array: WordVal,
    preserve: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let array = plain_array(vm, array)?;
    let preserve = flag(vm, preserve)?;
    let mut result = WordArray::with_capacity(vm.heap.array_len(array));
    let elements = vm
        .heap
        .array_ref(array)
        .into_iter()
        .flat_map(WordArray::iter);
    for (key, value) in elements.rev() {
        if preserve {
            result.insert_new(key, value);
        } else {
            merge_into(vm, &mut result, key, value);
        }
    }
    sharing(vm, result)
}

pub(super) fn array_is_list(
    vm: &mut WordVm<'_>,
    array: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let array = vm.heap.deref(array);
    if !array.is_array() {
        return None;
    }
    Some(WordVal::bool(
        vm.heap.array_ref(array).is_none_or(WordArray::is_list),
    ))
}

pub(super) fn count(
    vm: &mut WordVm<'_>,
    array: WordVal,
    mode: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let array = vm.heap.deref(array);
    if !array.is_array() || !mode.is_undef() {
        return None;
    }
    let length = vm.heap.array_len(array);
    Some(vm.heap.int(length as i64))
}

pub(super) fn is_array(
    vm: &mut WordVm<'_>,
    value: WordVal,
    _: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    if value.is_undef() {
        return None;
    }
    Some(WordVal::bool(vm.heap.deref(value).is_array()))
}

/// Of an array. Iterators run PHP code and go the ordinary way.
pub(super) fn iterator_to_array(
    vm: &mut WordVm<'_>,
    items: WordVal,
    preserve: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let items = plain_array(vm, items)?;
    if preserve.is_undef() || vm.heap.deref(preserve).is_true() {
        return Some(vm.heap.own(items));
    }
    flag(vm, preserve)?;
    values(vm, items)
}

/// Of an array of scalars and arrays, with the default flags.
pub(super) fn json_encode(
    vm: &mut WordVm<'_>,
    value: WordVal,
    flags: WordVal,
    _: WordVal,
) -> Option<WordVal> {
    let value = vm.heap.deref(value);
    if !value.is_array() || !flags.is_undef() {
        return None;
    }
    let Value::Array(array) = vm.to_value(value)? else {
        return None;
    };
    let text = json::json_encode(&array)?.ok()?;
    *host_state(vm).request.slot_or_default::<json::Error>() = json::Error::None;
    Some(vm.heap.strings.adopt(text))
}

/// Into arrays: `json_decode($text, true)`.
pub(super) fn json_decode(
    vm: &mut WordVm<'_>,
    source: WordVal,
    associative: WordVal,
    depth: WordVal,
) -> Option<WordVal> {
    if !vm.heap.deref(associative).is_true() || !depth.is_undef() {
        return None;
    }
    let value = json::json_decode(&text(vm, source)?).ok()?;
    *host_state(vm).request.slot_or_default::<json::Error>() = json::Error::None;
    vm.from_value(&value).ok()
}
