//! Array elements as compiled code reads and writes them.
//!
//! ```php
//! $rows[$id]['name'] = $name;     // write_dims: [$id, 'name']
//! $list[] = $value;               // array_push
//! ```
//!
//! A write is checked first, without touching anything, and then done in
//! place when the body holds the only reference. Whatever PHP converts,
//! warns about or shares with a reference is declined.

use std::rc::Rc;

use phera_bytecode::FetchMode;
use phera_value::{ArrayKey, InternedStr, PhpArray, Value};

use super::abi::{Aot2Res, Aot2Val};
use super::heap::Heap;
use crate::typed_references::{dissolve, is_sole};

/// An element by a key that needs no conversion.
#[inline(always)]
pub(super) fn element<'a>(array: &'a PhpArray, key: &Value) -> Option<&'a Value> {
    match key {
        Value::Int(index) => array.get_int(*index),
        Value::InternedStr(string) => array.get_interned(string),
        Value::String(string) => array.get_str(string),
        _ => None,
    }
}

#[inline(always)]
pub(super) fn is_key(value: Aot2Val) -> bool {
    value.is_int48() || value.is_string()
}

/// [`element`] by the key a word stands for. Bytes held in the word itself
/// are looked up from there.
#[inline(always)]
pub(super) fn element_at<'a>(heap: &Heap, array: &'a PhpArray, key: Aot2Val) -> Option<&'a Value> {
    if key.is_int48() {
        return array.get_int(key.small_int());
    }
    if key.is_interned_str() {
        return array.get_interned(InternedStr::from_id(key.handle()));
    }
    if key.is_small_str() {
        let (bytes, len) = key.small_str_bytes();
        return array.get_str_bytes(&bytes[..len]);
    }
    let mut temp = Value::Null;
    element(array, heap.view(key, &mut temp))
}

fn array_key(heap: &Heap, word: Aot2Val) -> ArrayKey {
    if word.is_small_str() {
        let (bytes, len) = word.small_str_bytes();
        if let Some(known) = InternedStr::find(&bytes[..len]) {
            return known.to_array_key();
        }
    }
    match heap.export(word) {
        Value::Int(index) => ArrayKey::Int(index),
        Value::InternedStr(string) => string.to_array_key(),
        Value::String(string) => ArrayKey::from_string(string),
        _ => ArrayKey::Int(0),
    }
}

/// Whether `array[keys...]` can be assigned without a diagnostic, a
/// reference or an object on the way. `None`: nothing is there yet.
pub(super) fn storable(heap: &Heap, array: Option<&PhpArray>, keys: &[Aot2Val]) -> bool {
    let Some((&key, rest)) = keys.split_first() else {
        return true;
    };
    let child = if key.is_int48() {
        array.and_then(|array| array.get_int(key.small_int()))
    } else if key.is_undef() {
        if array.is_some_and(|array| array.next_free_index() == Some(i64::MAX)) {
            return false;
        }
        None
    } else if is_key(key) {
        array.and_then(|array| element_at(heap, array, key))
    } else {
        return false;
    };
    match child {
        None => rest.is_empty() || storable(heap, None, rest),
        // Left by a `foreach` by reference, usually.
        Some(Value::Reference(cell)) => {
            is_sole(cell)
                && (rest.is_empty()
                    || match &*cell.borrow() {
                        Value::Array(child) => storable(heap, Some(child), rest),
                        Value::Null => storable(heap, None, rest),
                        _ => false,
                    })
        }
        Some(_) if rest.is_empty() => true,
        Some(Value::Array(child)) => storable(heap, Some(child), rest),
        Some(Value::Null) => storable(heap, None, rest),
        Some(_) => false,
    }
}

/// `array[keys...] = value`, after [`storable`]. Answers what was replaced.
pub(super) fn store(
    heap: &Heap,
    array: &mut Rc<PhpArray>,
    keys: &[Aot2Val],
    value: Value,
) -> Option<Value> {
    let (&key, rest) = keys.split_first()?;
    let target = Rc::make_mut(array);
    if rest.is_empty() {
        if key.is_undef() {
            let _ = target.push(value);
            return None;
        }
        if key.is_int48() {
            return target.insert_int(key.small_int(), value);
        }
        return target.insert(array_key(heap, key), value);
    }
    let key = match key.is_undef() {
        true => ArrayKey::Int(target.next_free_index().unwrap_or(0)),
        false => array_key(heap, key),
    };
    if !matches!(
        target.get(&key),
        Some(Value::Array(_) | Value::Reference(_))
    ) {
        target.insert(key.clone(), Value::empty_array());
    }
    let child = target.get_mut(&key)?;
    if child.is_reference() && dissolve(child) && child.is_null() {
        *child = Value::empty_array();
    }
    match child {
        Value::Array(child) => store(heap, child, rest, value),
        _ => None,
    }
}

/// Whether `unset(array[keys...])` finds only arrays on its way.
pub(super) fn removable(heap: &Heap, array: &PhpArray, keys: &[Aot2Val]) -> bool {
    let Some((&key, rest)) = keys.split_first() else {
        return false;
    };
    if !is_key(key) {
        return false;
    }
    if rest.is_empty() {
        return true;
    }
    match element_at(heap, array, key) {
        None | Some(Value::Null) => true,
        Some(Value::Array(child)) => removable(heap, child, rest),
        Some(Value::Reference(cell)) => match &*cell.borrow() {
            Value::Array(child) => is_sole(cell) && removable(heap, child, rest),
            _ => false,
        },
        Some(_) => false,
    }
}

/// `unset(array[keys...])`, after [`removable`].
pub(super) fn remove(heap: &Heap, array: &mut Rc<PhpArray>, keys: &[Aot2Val]) -> Option<Value> {
    let (&key, rest) = keys.split_first()?;
    let mut temp = Value::Null;
    let key = heap.view(key, &mut temp);
    let found = element(array, key)?;
    if !rest.is_empty() && !matches!(&*found.deref(), Value::Array(_)) {
        return None;
    }
    let target = Rc::make_mut(array);
    if rest.is_empty() {
        return match key {
            Value::Int(index) => target.remove_int(*index),
            Value::InternedStr(string) => target.remove_interned(string),
            Value::String(string) => target.remove_str(string),
            _ => None,
        };
    }
    let child = match key {
        Value::Int(index) => target.get_mut(&ArrayKey::Int(*index)),
        Value::InternedStr(string) => target.get_mut(&string.to_array_key()),
        Value::String(string) => target.get_mut(&ArrayKey::from_string(string.clone())),
        _ => None,
    };
    let child = child?;
    if child.is_reference() {
        dissolve(child);
    }
    match child {
        Value::Array(child) => remove(heap, child, rest),
        _ => None,
    }
}

pub(super) fn is_quiet(mode: u32) -> bool {
    mode != FetchMode::Read as u32 && mode != FetchMode::Destructure as u32
}

#[inline(always)]
fn missing(mode: u32) -> Aot2Res {
    if is_quiet(mode) {
        Aot2Res::new(Aot2Val::NULL)
    } else {
        Aot2Res::DECLINED
    }
}

impl Heap {
    /// The exact key path also works for null and referenced elements.
    pub(super) fn has_key(&self, base: Aot2Val, key: Aot2Val) -> Option<bool> {
        let key = if key.is_bool() {
            Aot2Val::small(i32::from(key.is_true()))
        } else if is_key(key) || key.is_wide_int() {
            key
        } else {
            return None;
        };
        if base == Aot2Val::EMPTY_ARR {
            return Some(false);
        }
        if !base.is_heap_array() {
            return None;
        }
        let Value::Array(array) = self.cell(base.handle()) else {
            return None;
        };
        Some(element_at(self, array, key).is_some())
    }

    /// `base[key]`, borrowed (`scratch`) or with a reference for the body.
    #[inline]
    pub(super) fn read_element(
        &mut self,
        base: Aot2Val,
        key: Aot2Val,
        mode: u32,
        scratch: bool,
    ) -> Aot2Res {
        if !base.is_heap_array() {
            return self.read_offset(base, key, mode);
        }
        if !is_key(key) {
            return Aot2Res::DECLINED;
        }
        let Value::Array(array) = self.cell(base.handle()) else {
            return Aot2Res::DECLINED;
        };
        // Look up the element once, even when it needs a cell of its own.
        let read = match element_at(self, array, key) {
            None => return missing(mode),
            Some(Value::Reference(cell)) => {
                let Ok(value) = cell.try_borrow() else {
                    return Aot2Res::DECLINED;
                };
                Self::read_value(&value)
            }
            Some(found) => Self::read_value(found),
        };
        Aot2Res::new(match read {
            Ok(word) => word,
            Err((tag, value)) => self.import_cell(tag, value, scratch),
        })
    }

    /// A string offset is one byte, including for non-UTF-8 strings.
    #[inline(never)]
    fn read_offset(&self, base: Aot2Val, key: Aot2Val, mode: u32) -> Aot2Res {
        if base.is_unset() || (base == Aot2Val::EMPTY_ARR && is_key(key)) {
            return missing(mode);
        }
        if !base.is_string() || !key.is_int48() || mode == FetchMode::Destructure as u32 {
            return Aot2Res::DECLINED;
        }
        self.read_byte(base, key.small_int(), mode)
    }

    /// `text[index]`, in the word itself.
    #[inline]
    pub(super) fn read_byte(&self, text: Aot2Val, index: i64, mode: u32) -> Aot2Res {
        let mut temp = [0; Aot2Val::SMALL_STR_MAX];
        let bytes = self.bytes(text, &mut temp);
        let pos = if index < 0 {
            bytes.len() as i64 + index
        } else {
            index
        };
        match usize::try_from(pos).ok().and_then(|i| bytes.get(i)) {
            Some(&byte) => Aot2Val::small_str(&[byte]).map_or(Aot2Res::DECLINED, Aot2Res::new),
            None => missing(mode),
        }
    }

    #[cfg(test)]
    fn element(&mut self, base: Aot2Val, key: Aot2Val, mode: u32) -> Option<Value> {
        let result = self.read_element(base, key, mode, false);
        (!result.declined()).then(|| self.take(result.val()))
    }

    /// `base[keys...] = value`: consumes `base` unless it declines.
    #[inline]
    pub(super) fn write_dims(
        &mut self,
        base: Aot2Val,
        keys: &[Aot2Val],
        value: Aot2Val,
    ) -> Aot2Res {
        self.settle();
        if let &[key] = keys
            && let Some(answer) = if key.is_int48() {
                self.set_in_place(base, key.small_int(), value)
            } else {
                self.replace_in_place(base, key, value)
            }
        {
            return answer;
        }
        self.store_path(base, keys, value)
    }

    #[inline(never)]
    fn store_path(&mut self, base: Aot2Val, keys: &[Aot2Val], value: Aot2Val) -> Aot2Res {
        if base.is_rc() {
            let Value::Array(array) = self.cell(base.handle()) else {
                return Aot2Res::DECLINED;
            };
            if !storable(self, Some(array), keys) {
                return Aot2Res::DECLINED;
            }
        } else if !(base.is_unset() || base == Aot2Val::EMPTY_ARR) || !storable(self, None, keys) {
            return Aot2Res::DECLINED;
        }
        let value = self.export(value);
        let Some(mut array) = self.detach_array(base) else {
            return Aot2Res::DECLINED;
        };
        let replaced = store(self, &mut array, keys, value);
        let answer = self.attach_array(base, array);
        drop(replaced);
        Aot2Res::new(answer)
    }

    pub(super) fn unset_dims(&mut self, base: Aot2Val, keys: &[Aot2Val]) -> Aot2Res {
        self.settle();
        // The VM warns of a variable that was never assigned.
        if base.is_null() || base == Aot2Val::EMPTY_ARR {
            return match keys.iter().all(|&key| is_key(key)) {
                true => Aot2Res::new(base),
                false => Aot2Res::DECLINED,
            };
        }
        if !base.is_array() {
            return Aot2Res::DECLINED;
        }
        let Value::Array(array) = self.cell(base.handle()) else {
            return Aot2Res::DECLINED;
        };
        if !removable(self, array, keys) {
            return Aot2Res::DECLINED;
        }
        let Some(mut array) = self.detach_array(base) else {
            return Aot2Res::DECLINED;
        };
        let removed = remove(self, &mut array, keys);
        let answer = self.attach_array(base, array);
        drop(removed);
        Aot2Res::new(answer)
    }

    /// Takes the array out of its cell, which keeps its place when only
    /// this reference uses it, or shares it with the others.
    #[inline(always)]
    fn detach_array(&mut self, base: Aot2Val) -> Option<Rc<PhpArray>> {
        if !base.is_rc() {
            return Some(PhpArray::empty_rc());
        }
        if let Some(cell) = self.unique_cell(base) {
            return match std::mem::take(cell) {
                Value::Array(array) => Some(array),
                _ => None,
            };
        }
        match self.cell(base.handle()) {
            Value::Array(array) => Some(array.clone()),
            _ => None,
        }
    }

    #[inline(always)]
    fn attach_array(&mut self, base: Aot2Val, array: Rc<PhpArray>) -> Aot2Val {
        if let Some(cell) = self.unique_cell(base) {
            *cell = Value::Array(array);
            return base;
        }
        if base.is_rc() {
            self.dec(base);
        }
        self.import(Value::Array(array))
    }

    /// `$array[] = $value`.
    #[inline]
    pub(super) fn push_element(&mut self, array: Aot2Val, value: Aot2Val) -> Aot2Res {
        if array != value && array.is_array() {
            let exported = self.export(value);
            if let Some(Value::Array(cell)) = self.unique_cell(array)
                && let Some(target) = Rc::get_mut(cell)
                && target.next_free_index() != Some(i64::MAX)
            {
                let _ = target.push(exported);
                return Aot2Res::new(array);
            }
        }
        self.write_dims(array, &[Aot2Val::UNDEF], value)
    }

    /// `$array[$key] = $value`.
    #[inline(always)]
    pub(super) fn set_element(&mut self, array: Aot2Val, key: Aot2Val, value: Aot2Val) -> Aot2Res {
        self.write_dims(array, &[key], value)
    }

    /// The element at `position` of an array literal gets its value.
    pub(super) fn fill_element(
        &mut self,
        array: Aot2Val,
        position: usize,
        value: Aot2Val,
    ) -> Aot2Res {
        let value = self.export(value);
        let Some(mut held) = self.detach_array(array) else {
            return Aot2Res::DECLINED;
        };
        let filled = held.for_filling().fill(position, value);
        debug_assert!(filled, "a literal has the elements that are filled in");
        Aot2Res::new(self.attach_array(array, held))
    }

    /// `$array[$key] = $value` with a string key, where nobody else has the
    /// array; `None` for anything else.
    #[inline]
    fn replace_in_place(
        &mut self,
        array: Aot2Val,
        key: Aot2Val,
        value: Aot2Val,
    ) -> Option<Aot2Res> {
        if array == value || !array.is_array() || !key.is_string() {
            return None;
        }
        let exported = self.export(value);
        let key = array_key(self, key);
        let Some(Value::Array(cell)) = self.unique_cell(array) else {
            return None;
        };
        match Rc::get_mut(cell)?.insert_if_not_ref(key, exported) {
            Ok(old) => {
                drop(old);
                Some(Aot2Res::new(array))
            }
            Err(_) => Some(Aot2Res::DECLINED),
        }
    }

    /// The write into an array nobody else has; `None` for any other.
    #[inline(always)]
    fn set_in_place(&mut self, array: Aot2Val, index: i64, value: Aot2Val) -> Option<Aot2Res> {
        if array == value || !array.is_array() {
            return None;
        }
        let exported = self.export(value);
        let Some(Value::Array(cell)) = self.unique_cell(array) else {
            return None;
        };
        let target = Rc::get_mut(cell)?;
        if let Some(Value::Reference(cell)) = target.get_int(index)
            && !is_sole(cell)
        {
            return Some(Aot2Res::DECLINED);
        }
        let old = target.insert_int(index, exported);
        drop(old);
        Some(Aot2Res::new(array))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(values: &[i64]) -> Value {
        let values = values.iter().map(|&value| Value::Int(value));
        Value::Array(Rc::new(PhpArray::from_values(values, 4)))
    }

    #[test]
    fn a_shared_array_is_copied_before_a_write() {
        let mut heap = Heap::default();
        let original = list(&[1, 2]);
        let word = heap.import(original.clone());
        let written = heap.write_dims(word, &[Aot2Val::small(0)], Aot2Val::small(9));
        assert!(!written.declined());
        let read = |heap: &mut Heap, word| heap.element(word, Aot2Val::small(0), 0);
        assert!(matches!(
            read(&mut heap, written.val()),
            Some(Value::Int(9))
        ));
        let Value::Array(original) = &original else {
            unreachable!()
        };
        assert!(matches!(original.get_int(0), Some(Value::Int(1))));
        assert_eq!(written.val(), word, "the cell keeps its place");
    }

    #[test]
    fn string_offsets_are_binary_and_decline_before_a_warning() {
        let mut heap = Heap::default();
        for bytes in [b"\0\xff".as_slice(), b"longer\0\xff"] {
            let text = heap.import(Value::from_bytes(bytes));
            for (offset, expected) in [(-1, 255), (-2, 0)] {
                let key = Aot2Val::small(offset);
                let read = heap.read_element(text, key, FetchMode::Read as u32, false);
                assert_eq!(read.val(), Aot2Val::small_str(&[expected]).unwrap());
            }
            let key = Aot2Val::small(-20);
            assert!(
                heap.read_element(text, key, FetchMode::Read as u32, false)
                    .declined()
            );
            assert_eq!(
                heap.read_element(text, key, FetchMode::Quiet as u32, true)
                    .val(),
                Aot2Val::NULL
            );
            assert!(
                heap.read_element(
                    text,
                    Aot2Val::small(0),
                    FetchMode::Destructure as u32,
                    false
                )
                .declined()
            );
        }
    }

    #[test]
    fn the_empty_array_has_no_cell() {
        let mut heap = Heap::default();
        let (base, key) = (Aot2Val::EMPTY_ARR, Aot2Val::small(0));
        assert!(heap.element(base, key, 0).is_none());
        let quiet = heap.element(base, key, FetchMode::Quiet as u32);
        assert!(matches!(quiet, Some(Value::Null)));
        assert_eq!(heap.unset_dims(base, &[key]).val(), base);
        let pushed = heap.push_element(base, Aot2Val::TRUE).val();
        assert!(heap.element(pushed, key, 0).is_some());
    }

    #[test]
    fn a_new_array_takes_its_first_element() {
        let mut heap = Heap::default();
        let word = heap.import(Value::Array(Rc::new(PhpArray::with_capacity(2))));
        assert_eq!(heap.push_element(word, Aot2Val::TRUE).val(), word);
        let nested = heap.write_dims(word, &[Aot2Val::UNDEF, Aot2Val::UNDEF], Aot2Val::TRUE);
        assert!(!nested.declined());
    }

    #[test]
    fn an_array_can_be_stored_in_itself() {
        let mut heap = Heap::default();
        let word = heap.import(list(&[1]));
        let pushed = heap.push_element(word, word).val();
        let inner = heap.element(pushed, Aot2Val::small(1), 0);
        let Some(Value::Array(inner)) = inner else {
            panic!("an array")
        };
        assert_eq!(inner.len(), 1);
    }

    #[test]
    fn levels_are_made_on_the_way_and_only_where_php_makes_them_quietly() {
        let mut heap = Heap::default();
        let keys = [Aot2Val::UNDEF, Aot2Val::small(5)];
        let made = heap.write_dims(Aot2Val::UNDEF, &keys, Aot2Val::TRUE).val();
        let keys = [Aot2Val::small(0), Aot2Val::small(5)];
        // `true[...]` is an error.
        let deeper = [keys[0], keys[1], Aot2Val::small(1)];
        assert!(heap.write_dims(made, &deeper, Aot2Val::TRUE).declined());
        let left = heap.unset_dims(made, &keys).val();
        let Some(Value::Array(inner)) = heap.element(left, Aot2Val::small(0), 0) else {
            panic!("an array")
        };
        assert!(inner.is_empty());
        assert!(heap.element(left, Aot2Val::small(7), 0).is_none());
    }
}
