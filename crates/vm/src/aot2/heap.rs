//! Counted values of AOT 2.0 code: one slab, addressed by a 32-bit handle.
//!
//! ```text
//! rcs:   [ 1 | 2 | 0 | P ]      references generated code holds
//! cells: [ a | b | - | c ]      the PHP value itself, owned once
//! ```
//!
//! Copying a value inside a compiled body changes one number in `rcs`; the
//! value's own `Rc` is only touched when it enters or leaves the slab.
//!
//! A *scratch* handle holds what a `peek_*` answered. It belongs to the
//! slab, not to the body, and is given up when the heap is next
//! [settled](Heap::settle) or its place in the ring is needed. Taking a
//! reference to it makes it an ordinary one.

use std::cell::RefCell;
use std::rc::Rc;

use phera_value::{InternedStr, Object, PhpArray, Value};

use super::abi::Aot2Val;

/// `rcs` of a scratch handle: this bit and its place in the ring.
const SCRATCH: u32 = 1 << 31;
const RING: usize = 16;
/// `rcs` of a constant: never reaches zero.
const PINNED: u32 = 1 << 30;
/// On the payload of `TAG_OTHER`: an index into the iterators.
pub(super) const ITERATOR: u64 = 1 << 47;

/// A by-value `foreach` over an array.
pub(super) struct ArrayIter {
    pub(super) array: Rc<PhpArray>,
    /// Where the next element is looked for.
    pub(super) next: Option<usize>,
    /// Where the last answered element is.
    pub(super) current: Option<usize>,
    pub(super) started: bool,
    rc: u32,
}

#[derive(Default)]
pub(crate) struct Heap {
    rcs: Vec<u32>,
    cells: Vec<Value>,
    free: Vec<u32>,
    ring: [u32; RING],
    /// How many ring places hold a handle, and the next one to use.
    ringed: u32,
    ring_next: usize,
    iters: Vec<Option<ArrayIter>>,
    free_iters: Vec<u32>,
}

impl Heap {
    /// Handles in use, for tests: every one a body still holds.
    #[cfg(test)]
    pub(super) fn live(&self) -> usize {
        self.rcs
            .iter()
            .filter(|&&rc| rc != 0 && rc & (SCRATCH | PINNED) == 0)
            .count()
            + self.iters.iter().flatten().count()
    }

    #[inline]
    fn alloc(&mut self, value: Value, rc: u32) -> u32 {
        if let Some(handle) = self.free.pop() {
            self.rcs[handle as usize] = rc;
            self.cells[handle as usize] = value;
            return handle;
        }
        let handle = self.rcs.len() as u32;
        self.rcs.push(rc);
        self.cells.push(value);
        handle
    }

    #[inline]
    fn release(&mut self, handle: u32) {
        self.rcs[handle as usize] = 0;
        self.free.push(handle);
        // Last: what it owns may be large, but it never comes back here.
        drop(std::mem::take(&mut self.cells[handle as usize]));
    }

    /// The word for a value that needs no cell, or the tag its cell gets.
    #[inline(always)]
    fn classify(value: &Value) -> Result<Aot2Val, u64> {
        Err(match value {
            Value::Null => return Ok(Aot2Val::NULL),
            Value::Bool(value) => return Ok(Aot2Val::bool(*value)),
            Value::Int(value) => match Aot2Val::int48(*value) {
                Some(word) => return Ok(word),
                None => Aot2Val::TAG_OTHER,
            },
            Value::Float(value) => return Ok(Aot2Val::float(*value)),
            Value::InternedStr(string) => {
                return Ok(Aot2Val(Aot2Val::TAG_INTERNED | u64::from(string.id())));
            }
            Value::String(_) => Aot2Val::TAG_STRING,
            Value::Array(array) if PhpArray::is_shared_empty(array) => {
                return Ok(Aot2Val::EMPTY_ARR);
            }
            Value::Array(_) => Aot2Val::TAG_ARRAY,
            Value::Object(_) => Aot2Val::TAG_OBJECT,
            Value::Resource(_) | Value::Reference(_) => Aot2Val::TAG_OTHER,
        })
    }

    /// The word of a value that needs no cell.
    #[inline(always)]
    pub(super) fn word(value: &Value) -> Option<Aot2Val> {
        Self::classify(value).ok()
    }

    /// Takes over a value, which is not a PHP reference.
    #[inline]
    pub(super) fn import(&mut self, value: Value) -> Aot2Val {
        debug_assert!(!value.is_reference());
        match Self::classify(&value) {
            Ok(word) => word,
            Err(tag) => Aot2Val(tag | u64::from(self.alloc(value, 1))),
        }
    }

    /// A PHP reference, on its way through a body that leaves with it.
    #[cold]
    pub(super) fn import_reference(&mut self, cell: Rc<RefCell<Value>>) -> Aot2Val {
        let handle = self.alloc(Value::Reference(cell), 1);
        Aot2Val(Aot2Val::TAG_OTHER | u64::from(handle))
    }

    /// As [`Heap::import`], as a scratch value.
    #[inline]
    pub(super) fn import_scratch(&mut self, value: Value) -> Aot2Val {
        let tag = match Self::classify(&value) {
            Ok(word) => return word,
            Err(tag) => tag,
        };
        let place = self.ring_next % RING;
        self.ring_next = place + 1;
        if self.ringed >> place & 1 != 0 {
            self.release(self.ring[place]);
        }
        let handle = self.alloc(value, SCRATCH | place as u32);
        self.ring[place] = handle;
        self.ringed |= 1 << place;
        Aot2Val(tag | u64::from(handle))
    }

    /// A constant of the program, which no body counts unless it is an
    /// array, whose count then never ends.
    pub(super) fn import_constant(&mut self, value: Value) -> Aot2Val {
        match Self::classify(&value) {
            Ok(word) => word,
            Err(tag) => {
                let handle = u64::from(self.alloc(value, PINNED));
                Aot2Val(match tag {
                    Aot2Val::TAG_STRING => Aot2Val::TAG_SMALLSTR | handle,
                    tag => tag | handle,
                })
            }
        }
    }

    /// Whether a string constant has a cell here.
    pub(super) fn is_pinned_string(value: Aot2Val) -> bool {
        value.0 >> 47 == TAG_SMALLSTR_47
    }

    /// Gives up every scratch value. Before anything that could notice a
    /// second owner: a write (which would copy), a new object (whose number
    /// may be a freed one's) and PHP code.
    #[inline(always)]
    pub(super) fn settle(&mut self) {
        if self.ringed != 0 {
            self.settle_ring();
        }
    }

    #[inline(never)]
    fn settle_ring(&mut self) {
        let mut ringed = std::mem::take(&mut self.ringed);
        while ringed != 0 {
            let place = ringed.trailing_zeros() as usize;
            ringed &= ringed - 1;
            self.release(self.ring[place]);
        }
        self.ring_next = 0;
    }

    #[inline(always)]
    pub(super) fn inc(&mut self, value: Aot2Val) {
        if Self::is_iterator(value) {
            if let Some(iter) = self.iter_mut(value) {
                iter.rc += 1;
            }
            return;
        }
        let handle = value.handle() as usize;
        let rc = self.rcs[handle];
        if rc & SCRATCH == 0 {
            self.rcs[handle] = rc + 1;
        } else {
            self.adopt(handle, rc);
        }
    }

    /// The body keeps a scratch value.
    #[inline]
    fn adopt(&mut self, handle: usize, rc: u32) {
        self.ringed &= !(1 << (rc & !SCRATCH));
        self.rcs[handle] = 1;
    }

    #[inline(always)]
    pub(super) fn dec(&mut self, value: Aot2Val) {
        if Self::is_iterator(value) {
            self.dec_iter(value);
            return;
        }
        let handle = value.handle();
        let rc = &mut self.rcs[handle as usize];
        debug_assert!(*rc != 0 && *rc & SCRATCH == 0, "released twice");
        *rc = rc.wrapping_sub(1);
        if *rc == 0 {
            self.release(handle);
        }
    }

    /// The value behind a word. `temp` holds one that has no cell.
    #[inline(always)]
    pub(super) fn view<'a>(&'a self, value: Aot2Val, temp: &'a mut Value) -> &'a Value {
        if value.is_rc() {
            return &self.cells[value.handle() as usize];
        }
        *temp = self.plain(value);
        temp
    }

    /// The value of a word that is not counted.
    #[inline(always)]
    fn plain(&self, value: Aot2Val) -> Value {
        if value.is_int48() {
            return Value::Int(value.small_int());
        }
        if value.is_float() {
            return Value::Float(value.as_float());
        }
        match value.0 >> 47 {
            TAG_INTERNED_47 => Value::InternedStr(InternedStr::from_id(value.handle())),
            TAG_SMALLSTR_47 => self.cells[value.handle() as usize].clone(),
            _ => match value {
                Aot2Val::TRUE => Value::Bool(true),
                Aot2Val::FALSE => Value::Bool(false),
                Aot2Val::EMPTY_ARR => Value::empty_array(),
                _ => Value::Null,
            },
        }
    }

    /// A copy of the value for the rest of the VM.
    #[inline]
    pub(super) fn export(&self, value: Aot2Val) -> Value {
        if value.is_rc() {
            return crate::fast::duplicate(&self.cells[value.handle() as usize]);
        }
        self.plain(value)
    }

    /// Moves a value out, giving up the body's reference.
    #[inline]
    pub(super) fn take(&mut self, value: Aot2Val) -> Value {
        if !value.is_rc() {
            return self.plain(value);
        }
        let handle = value.handle();
        if self.rcs[handle as usize] == 1 {
            self.rcs[handle as usize] = 0;
            self.free.push(handle);
            return std::mem::take(&mut self.cells[handle as usize]);
        }
        let copy = crate::fast::duplicate(&self.cells[handle as usize]);
        self.dec(value);
        copy
    }

    /// The cell of a counted value only this reference uses.
    #[inline(always)]
    pub(super) fn unique_cell(&mut self, value: Aot2Val) -> Option<&mut Value> {
        let handle = value.handle() as usize;
        (value.is_rc() && self.rcs[handle] == 1).then(|| &mut self.cells[handle])
    }

    #[inline(always)]
    pub(super) fn cell(&self, handle: u32) -> &Value {
        &self.cells[handle as usize]
    }

    #[inline(always)]
    pub(super) fn object(&self, handle: u32) -> Option<&Rc<Object>> {
        match self.cells.get(handle as usize) {
            Some(Value::Object(object)) => Some(object),
            _ => None,
        }
    }

    #[inline(always)]
    pub(super) fn is_iterator(value: Aot2Val) -> bool {
        value.0 >= Aot2Val::TAG_OTHER | ITERATOR
    }

    pub(super) fn add_iter(&mut self, array: Rc<PhpArray>) -> Aot2Val {
        let iter = ArrayIter {
            next: array.first_position(),
            array,
            current: None,
            started: false,
            rc: 1,
        };
        let index = match self.free_iters.pop() {
            Some(index) => {
                self.iters[index as usize] = Some(iter);
                index
            }
            None => {
                self.iters.push(Some(iter));
                self.iters.len() as u32 - 1
            }
        };
        Aot2Val(Aot2Val::TAG_OTHER | ITERATOR | u64::from(index))
    }

    #[inline(always)]
    pub(super) fn iter_mut(&mut self, value: Aot2Val) -> Option<&mut ArrayIter> {
        self.iters.get_mut(value.handle() as usize)?.as_mut()
    }

    #[inline(never)]
    fn dec_iter(&mut self, value: Aot2Val) {
        let Some(iter) = self.iter_mut(value) else {
            return;
        };
        iter.rc -= 1;
        if iter.rc == 0 {
            self.take_iter(value);
        }
    }

    pub(super) fn take_iter(&mut self, value: Aot2Val) -> Option<ArrayIter> {
        let iter = self.iters.get_mut(value.handle() as usize)?.take();
        self.free_iters.push(value.handle());
        iter
    }
}

const TAG_INTERNED_47: u64 = Aot2Val::TAG_INTERNED >> 47;
const TAG_SMALLSTR_47: u64 = Aot2Val::TAG_SMALLSTR >> 47;

#[cfg(test)]
mod tests {
    use super::*;

    fn string(text: &str) -> Value {
        Value::String(phera_value::PhpString::from(text.as_bytes()))
    }

    #[test]
    fn scalars_and_interned_strings_need_no_cell() {
        let mut heap = Heap::default();
        for value in [
            Value::Null,
            Value::Bool(true),
            Value::Int(-7),
            Value::Float(0.5),
            Value::interned(b"aot2 heap test"),
            Value::empty_array(),
        ] {
            let word = heap.import(value.clone());
            assert!(!word.is_rc());
            assert!(crate::fast_values::identical(&heap.export(word), &value));
        }
        assert_eq!(heap.live(), 0);
    }

    #[test]
    fn a_counted_value_lives_as_long_as_its_references() {
        let mut heap = Heap::default();
        let word = heap.import(string("counted"));
        heap.inc(word);
        heap.dec(word);
        assert_eq!(heap.live(), 1);
        assert!(crate::fast_values::identical(
            &heap.take(word),
            &string("counted")
        ));
        assert_eq!(heap.live(), 0);
        let wide = heap.import(Value::Int(i64::MAX));
        assert!(wide.is_rc());
        heap.dec(wide);
        assert_eq!(heap.live(), 0);
    }

    #[test]
    fn a_scratch_value_is_released_unless_the_body_keeps_it() {
        let mut heap = Heap::default();
        let array = Rc::new(PhpArray::from_values([Value::Int(1)], 1));
        let kept = heap.import_scratch(Value::Array(array.clone()));
        heap.import_scratch(Value::Array(array.clone()));
        heap.inc(kept);
        assert_eq!(Rc::strong_count(&array), 3);
        heap.settle();
        assert_eq!(Rc::strong_count(&array), 2);
        heap.dec(kept);
        assert_eq!(Rc::strong_count(&array), 1);
        // More than the ring holds.
        for _ in 0..40 {
            heap.import_scratch(Value::Array(array.clone()));
        }
        assert_eq!(Rc::strong_count(&array), 1 + RING);
    }

    #[test]
    fn a_string_constant_is_not_counted() {
        let mut heap = Heap::default();
        let word = heap.import_constant(string("a constant"));
        assert!(!word.is_rc() && word.is_string());
        assert!(crate::fast_values::identical(
            &heap.export(word),
            &string("a constant")
        ));
    }
}
