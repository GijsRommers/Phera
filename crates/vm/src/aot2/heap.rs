//! The AOT heap stores PHP values in a slab with 32-bit handles.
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

use phera_value::Shared;
use std::cell::RefCell;

use phera_value::{InternedStr, Object, PhpArray, ShortStr, StrRef, Value};

use super::abi::Aot2Val;

/// `rcs` of a scratch handle: this bit and its place in the ring.
const SCRATCH: u32 = 1 << 31;
const RING: usize = 16;
/// `rcs` of a constant: never reaches zero.
const PINNED: u32 = 1 << 30;

/// A by-value `foreach` over an array.
pub(super) struct ArrayIter {
    pub(super) array: Shared<PhpArray>,
    /// Where the next element is looked for.
    pub(super) next: Option<usize>,
    /// Where the last answered element is.
    pub(super) current: Option<usize>,
    pub(super) started: bool,
    rc: u32,
}

#[derive(Default)]
pub(super) struct Heap {
    rcs: Vec<u32>,
    pub(super) cells: Vec<Option<Value>>,
    /// One-based index of the first vacant cell, or zero. A vacant cell
    /// owns no PHP payload, so it can store the next link in its integer field.
    free_head: u32,
    // Any integer link can also be a valid PHP integer. Track vacancies
    // independently in debug builds so a stale handle cannot read a link.
    #[cfg(debug_assertions)]
    vacant: Vec<u64>,
    ring: [u32; RING],
    /// How many ring places hold a handle, and the next one to use.
    ringed: u32,
    ring_next: usize,
    iters: Vec<Option<ArrayIter>>,
    /// Strings made of constants, by function and instruction.
    pub(super) joined: foldhash::HashMap<(u32, u32), Aot2Val>,
    free_iters: Vec<u32>,
}

impl crate::Vm {
    #[inline(always)]
    pub(super) fn request_heap(&self) -> &Heap {
        &self.aot2.heap
    }

    #[inline(always)]
    pub(super) fn request_heap_mut(&mut self) -> &mut Heap {
        &mut self.aot2.heap
    }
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

    #[inline(always)]
    pub(super) fn live_index(&self, handle: u32) -> usize {
        let i = handle as usize;
        #[cfg(debug_assertions)]
        assert!(
            self.vacant[i / 64] & (1 << (i % 64)) == 0,
            "vacant heap cell"
        );
        i
    }

    #[inline]
    fn allocate_slot(&mut self, value: Option<Value>) -> u32 {
        if self.free_head != 0 {
            let handle = self.free_head - 1;
            #[cfg(debug_assertions)]
            {
                let i = handle as usize;
                let bits = &mut self.vacant[i / 64];
                let bit = 1 << (i % 64);
                assert_ne!(*bits & bit, 0, "live cell in free list");
                *bits &= !bit;
            }
            let cell = &mut self.cells[handle as usize];
            let Some(Value::Int(next)) = *cell else {
                unreachable!("vacant heap cell must contain a link")
            };
            self.free_head = next as u32;
            // The link is a number: there is nothing to drop.
            std::mem::forget(std::mem::replace(cell, value));
            return handle;
        }
        self.grow(value)
    }

    #[cold]
    fn grow(&mut self, value: Option<Value>) -> u32 {
        let handle = u32::try_from(self.cells.len() + 1).expect("request heap overflow") - 1;
        #[cfg(debug_assertions)]
        if handle.is_multiple_of(64) {
            self.vacant.push(0);
        }
        self.cells.push(value);
        self.rcs.push(0);
        handle
    }

    #[inline]
    fn unlink_slot(&mut self, handle: u32) -> (&mut Option<Value>, Value) {
        debug_assert_eq!(self.rcs[handle as usize], 0);
        let i = self.live_index(handle);
        #[cfg(debug_assertions)]
        {
            self.vacant[i / 64] |= 1 << (i % 64);
        }
        let next = std::mem::replace(&mut self.free_head, handle + 1);
        (&mut self.cells[i], Value::Int(i64::from(next)))
    }

    #[inline]
    fn take_slot(&mut self, handle: u32) -> Option<Value> {
        let (cell, link) = self.unlink_slot(handle);
        cell.replace(link)
    }

    /// Drop in the cell itself. No 16-byte temporary needs to be returned
    /// to the dispatch loop when a register simply dies.
    #[inline]
    fn drop_slot(&mut self, handle: u32) {
        let (cell, link) = self.unlink_slot(handle);
        *cell = Some(link);
    }

    #[inline]
    fn alloc(&mut self, value: Value, rc: u32) -> u32 {
        let handle = self.allocate_slot(Some(value));
        debug_assert_eq!(self.rcs[handle as usize], 0);
        self.rcs[handle as usize] = rc;
        handle
    }

    /// In line although compiled code has thousands of places that count: one
    /// shared copy made that code a quarter smaller and Laravel 3% slower.
    #[inline]
    pub(super) fn release(&mut self, handle: u32) {
        self.rcs[handle as usize] = 0;
        self.drop_slot(handle);
    }

    /// The word for a value that needs no cell, or the tag its cell gets.
    #[inline(always)]
    fn classify(value: &Value) -> Result<Aot2Val, u64> {
        Err(match value {
            Value::Null => return Ok(Aot2Val::NULL),
            Value::Boolean(value) => return Ok(Aot2Val::bool(value.get())),
            Value::Int(value) => match Aot2Val::int48(*value) {
                Some(word) => return Ok(word),
                None => Aot2Val::TAG_OTHER,
            },
            Value::Double(value) => return Ok(Aot2Val::float(value.get())),
            Value::InternedStr(string) => {
                return Ok(Aot2Val(Aot2Val::TAG_INTERNED | u64::from(string.id())));
            }
            Value::String(s) => match Aot2Val::small_str(s.as_bytes()) {
                Some(word) => return Ok(word),
                None => Aot2Val::TAG_STRING,
            },
            Value::Array(array) if PhpArray::is_shared_empty(array) => {
                return Ok(Aot2Val::EMPTY_ARR);
            }
            Value::Array(_) => Aot2Val::TAG_ARRAY,
            Value::Object(_) => Aot2Val::TAG_OBJECT,
            Value::Resource(_) => Aot2Val::TAG_RESOURCE,
            Value::Reference(_) => Aot2Val::TAG_REF,
        })
    }

    /// Copy an element or property before releasing its borrow. Only a
    /// value that needs a new cell has to be duplicated.
    #[inline(always)]
    pub(super) fn read_value(value: &Value) -> Result<Aot2Val, (u64, Value)> {
        Self::classify(value).map_err(|tag| (tag, crate::fast::duplicate(value)))
    }

    /// Takes over a value, which is not a PHP reference.
    #[inline]
    pub(super) fn import(&mut self, value: Value) -> Aot2Val {
        debug_assert!(!value.is_reference());
        match Self::classify(&value) {
            Ok(word) => {
                // Most of them are numbers, which own nothing.
                if matches!(value, Value::String(_) | Value::Array(_)) {
                    drop(value);
                } else {
                    std::mem::forget(value);
                }
                word
            }
            Err(tag) => Aot2Val(tag | u64::from(self.alloc(value, 1))),
        }
    }

    /// A PHP reference, on its way through a body that leaves with it.
    #[cold]
    pub(super) fn import_reference(&mut self, cell: Shared<RefCell<Value>>) -> Aot2Val {
        let handle = self.alloc(Value::Reference(cell), 1);
        Aot2Val::other(Aot2Val::TAG_REF, handle)
    }

    /// As [`Heap::import`], as a scratch value.
    #[inline]
    pub(super) fn import_scratch(&mut self, value: Value) -> Aot2Val {
        let tag = match Self::classify(&value) {
            Ok(word) => return word,
            Err(tag) => tag,
        };
        self.import_cell(tag, value, true)
    }

    /// Finish a read after the array or property has been released.
    #[inline]
    pub(super) fn import_cell(&mut self, tag: u64, value: Value, scratch: bool) -> Aot2Val {
        if !scratch {
            return Aot2Val(tag | u64::from(self.alloc(value, 1)));
        }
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
                    Aot2Val::TAG_STRING => Aot2Val::TAG_PINNED_STR | handle,
                    tag => tag | handle,
                })
            }
        }
    }

    /// Whether a string constant has a cell here.
    pub(super) fn is_pinned_string(value: Aot2Val) -> bool {
        value.is_pinned_str()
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

    /// The word with a reference for whoever gets it.
    #[inline]
    pub(super) fn shared(&mut self, word: Aot2Val) -> Aot2Val {
        if word.is_rc() {
            self.inc(word);
        }
        word
    }

    /// The body keeps a scratch value.
    #[inline]
    fn adopt(&mut self, handle: usize, rc: u32) {
        self.ringed &= !(1 << (rc & !SCRATCH));
        self.rcs[handle] = 1;
    }

    #[inline(always)]
    pub(super) fn dec(&mut self, value: Aot2Val) {
        if self.count_down(value) {
            self.release(value.handle());
        }
    }

    /// Gives up one reference. `true` when it was the last one to a cell,
    /// which the caller then has to empty.
    #[inline(always)]
    pub(super) fn count_down(&mut self, value: Aot2Val) -> bool {
        if Self::is_iterator(value) {
            self.dec_iter(value);
            return false;
        }
        let rc = &mut self.rcs[value.handle() as usize];
        debug_assert!(*rc != 0 && *rc & SCRATCH == 0, "released twice");
        *rc = rc.wrapping_sub(1);
        *rc == 0
    }

    /// Empties the cell of an object [`Heap::count_down`] found dead.
    pub(super) fn take_dead(&mut self, handle: u32) -> Option<Value> {
        self.take_slot(handle)
    }

    /// The value behind a word. `temp` holds one that has no cell.
    #[inline(always)]
    pub(super) fn view<'a>(&'a self, value: Aot2Val, temp: &'a mut Value) -> &'a Value {
        if value.is_rc() || value.is_pinned_str() {
            return self.cell(value.handle());
        }
        *temp = self.plain(value);
        temp
    }

    /// Also used by PHP helpers whose input is a borrowed register slot.
    #[inline]
    pub(super) fn view_slot<'a>(
        &'a self,
        word: Aot2Val,
        temp: &'a mut Option<Value>,
    ) -> &'a Option<Value> {
        if word.is_rc() || word.is_pinned_str() {
            return &self.cells[self.live_index(word.handle())];
        }
        *temp = Some(self.plain(word));
        temp
    }

    /// The string a word stands for, borrowed; `short` gets the bytes of
    /// one that is in the word itself.
    #[inline]
    pub(super) fn str_ref<'a>(
        &'a self,
        word: Aot2Val,
        short: &'a mut ShortStr,
    ) -> Option<StrRef<'a>> {
        if word.is_small_str() {
            let (bytes, len) = word.small_str_bytes();
            *short = ShortStr::new(&bytes[..len])?;
            return Some(StrRef::Short(short));
        }
        if word.is_interned_str() {
            return Some(StrRef::Interned(InternedStr::from_id(word.handle())));
        }
        if !word.is_string() {
            return None;
        }
        self.cell(word.handle()).str_ref()
    }

    /// Borrow bytes from the word or its backing storage. No PHP string
    /// allocation for a short word, even if the result grows out of line.
    #[inline]
    pub(super) fn bytes<'a>(
        &'a self,
        word: Aot2Val,
        temp: &'a mut [u8; Aot2Val::SMALL_STR_MAX],
    ) -> &'a [u8] {
        debug_assert!(word.is_string());
        if word.is_small_str() {
            let (bytes, len) = word.small_str_bytes();
            *temp = bytes;
            &temp[..len]
        } else if word.is_interned_str() {
            InternedStr::from_id(word.handle()).as_bytes()
        } else {
            self.cell(word.handle())
                .as_str_bytes()
                .expect("string cell")
        }
    }

    /// Strict equality uses bytes, even for numeric-looking strings. The
    /// process interner gives each byte sequence a unique ID. Inline words
    /// also have a unique encoding that includes the length.
    #[inline(always)]
    pub(super) fn identical_strings(&self, lhs: Aot2Val, rhs: Aot2Val) -> bool {
        if lhs == rhs {
            return true;
        }
        if (lhs.is_interned_str() && rhs.is_interned_str())
            || (lhs.is_small_str() && rhs.is_small_str())
        {
            return false;
        }
        self.same_bytes(lhs, rhs)
    }

    #[inline(never)]
    fn same_bytes(&self, lhs: Aot2Val, rhs: Aot2Val) -> bool {
        let mut a = [0; Aot2Val::SMALL_STR_MAX];
        let mut b = [0; Aot2Val::SMALL_STR_MAX];
        self.bytes(lhs, &mut a) == self.bytes(rhs, &mut b)
    }

    /// Two strings that fit in one word together.
    #[inline(always)]
    pub(super) fn join_short(lhs: Aot2Val, rhs: Aot2Val) -> Option<Aot2Val> {
        const LENGTH: u32 = 40;
        const BYTES: u64 = (1 << LENGTH) - 1;
        if !lhs.is_small_str() || !rhs.is_small_str() {
            return None;
        }
        let (first, second) = (lhs.0 >> LENGTH & 7, rhs.0 >> LENGTH & 7);
        (first + second <= Aot2Val::SMALL_STR_MAX as u64)
            .then(|| Aot2Val(lhs.0 + (second << LENGTH) + ((rhs.0 & BYTES) << (8 * first))))
    }

    pub(super) fn concat_strings(&mut self, lhs: Aot2Val, rhs: Aot2Val) -> Aot2Val {
        let mut a = [0; Aot2Val::SMALL_STR_MAX];
        let mut b = [0; Aot2Val::SMALL_STR_MAX];
        let left = self.bytes(lhs, &mut a);
        let right = self.bytes(rhs, &mut b);
        if left.is_empty() || right.is_empty() {
            let other = if left.is_empty() { rhs } else { lhs };
            if other.is_rc() {
                self.inc(other);
            }
            return other;
        }
        let len = left.len() + right.len();
        if len <= Aot2Val::SMALL_STR_MAX {
            let mut short = [0; Aot2Val::SMALL_STR_MAX];
            short[..left.len()].copy_from_slice(left);
            short[left.len()..len].copy_from_slice(right);
            return Aot2Val::small_str(&short[..len]).expect("short string");
        }
        let text = Value::String(phera_value::PhpString::concat(left, right));
        Aot2Val::string(self.alloc(text, 1))
    }

    /// Only a uniquely held accumulator can keep its handle. A distinct
    /// source cell can still share its PHP string, which separates on write.
    #[inline(never)]
    pub(super) fn append_string(&mut self, target: Aot2Val, rhs: Aot2Val) -> bool {
        if !target.is_heap_str() {
            return false;
        }
        let index = self.live_index(target.handle());
        if self.rcs[index] != 1 {
            return false;
        }
        let bytes;
        let digits;
        let (cell, more) = if rhs.is_rc() || rhs.is_pinned_str() {
            let source = self.live_index(rhs.handle());
            let Ok([cell, source]) = self.cells.get_disjoint_mut([index, source]) else {
                return false;
            };
            let source = source.as_ref().expect("owned heap cell");
            if let Some(text) = source.as_str_bytes() {
                (cell, text)
            } else if let Value::Int(number) = source {
                digits = phera_value::integer_digits(*number);
                (cell, &digits.0[digits.1..])
            } else {
                return false;
            }
        } else {
            // Inline and interned bytes require no temporary PHP string.
            let more = if rhs.is_small_str() {
                let len;
                (bytes, len) = rhs.small_str_bytes();
                &bytes[..len]
            } else if rhs.is_interned_str() {
                InternedStr::from_id(rhs.handle()).as_bytes()
            } else if rhs.is_int48() {
                digits = phera_value::integer_digits(rhs.small_int());
                &digits.0[digits.1..]
            } else {
                return false;
            };
            (&mut self.cells[index], more)
        };
        let Some(Value::String(text)) = cell else {
            return false;
        };
        if !more.is_empty() {
            text.append_growing(more);
        }
        true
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
        match value.0 >> 46 {
            TAG_INTERNED_46 => Value::InternedStr(InternedStr::from_id(value.handle())),
            TAG_PINNED_46 => self.cell(value.handle()).clone(),
            _ if value.is_small_str() => {
                let (bytes, len) = value.small_str_bytes();
                Value::from_bytes(&bytes[..len])
            }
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
            return crate::fast::duplicate(self.cell(value.handle()));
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
            return self.take_slot(handle).expect("owned heap cell");
        }
        let copy = crate::fast::duplicate(self.cell(handle));
        self.dec(value);
        copy
    }

    /// The cell of a counted value only this reference uses.
    #[inline(always)]
    pub(super) fn unique_cell(&mut self, value: Aot2Val) -> Option<&mut Value> {
        let handle = value.handle() as usize;
        (value.is_rc() && self.rcs[handle] == 1)
            .then(|| self.cells[handle].as_mut().expect("owned heap cell"))
    }

    #[inline(always)]
    pub(super) fn cell(&self, handle: u32) -> &Value {
        self.cells[self.live_index(handle)]
            .as_ref()
            .expect("owned heap cell")
    }

    #[inline(always)]
    pub(super) fn object(&self, handle: u32) -> Option<&Shared<Object>> {
        match self.cells.get(handle as usize)?.as_ref() {
            Some(Value::Object(object)) => Some(object),
            _ => None,
        }
    }

    #[inline(always)]
    pub(super) fn is_iterator(value: Aot2Val) -> bool {
        value.is_iterator()
    }

    pub(super) fn add_iter(&mut self, array: Shared<PhpArray>) -> Aot2Val {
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
        Aot2Val::other(Aot2Val::OTHER_ITER, index)
    }

    /// A loop the interpreter began, which goes on where it stands.
    pub(super) fn continue_iter(&mut self, state: crate::calls::frame::IteratorState) -> Aot2Val {
        let started = state.has_started();
        let array = match state.walked {
            crate::calls::frame::Walked::Array { array, .. } => array,
            _ => Shared::default(),
        };
        let next = array.live_from(state.next);
        let word = self.add_iter(array);
        if let Some(iter) = self.iter_mut(word) {
            iter.next = next;
            iter.current = match state.next {
                0 | crate::calls::frame::IteratorState::END => None,
                next => Some(next - 1),
            };
            iter.started = started;
        }
        word
    }

    #[inline(always)]
    pub(super) fn iter_mut(&mut self, value: Aot2Val) -> Option<&mut ArrayIter> {
        self.iters.get_mut(value.handle() as usize)?.as_mut()
    }

    /// Decrement an iterator's reference count. The common case (other
    /// references remain) is one decrement; the free list push is cold.
    #[inline]
    fn dec_iter(&mut self, value: Aot2Val) {
        let Some(iter) = self.iter_mut(value) else {
            return;
        };
        iter.rc -= 1;
        if iter.rc == 0 {
            self.take_iter(value);
        }
    }

    #[cold]
    #[inline(never)]
    pub(super) fn take_iter(&mut self, value: Aot2Val) -> Option<ArrayIter> {
        let iter = self.iters.get_mut(value.handle() as usize)?.take();
        self.free_iters.push(value.handle());
        iter
    }
}

const TAG_INTERNED_46: u64 = Aot2Val::TAG_INTERNED >> 46;
const TAG_PINNED_46: u64 = Aot2Val::TAG_PINNED_STR >> 46;

#[cfg(test)]
mod tests {
    use super::*;

    fn string(text: &str) -> Value {
        Value::String(phera_value::PhpString::from(text.as_bytes()))
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "vacant heap cell")]
    fn stale_read_cannot_observe_a_free_list_link() {
        let mut heap = Heap::default();
        for n in 0..65 {
            heap.allocate_slot(Some(Value::Int(n)));
        }
        heap.take_slot(64);
        assert_eq!(heap.cell(0), &Value::Int(0));
        heap.cell(64);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "vacant heap cell")]
    fn taking_a_slot_twice_cannot_form_a_free_list_cycle() {
        let mut heap = Heap::default();
        let handle = heap.allocate_slot(None);
        heap.take_slot(handle);
        heap.take_slot(handle);
    }

    #[test]
    fn reuse_noncontiguous_cells_without_disturbing_live_words() {
        let mut heap = Heap::default();
        let zero = heap.allocate_slot(None);
        let live = heap.import(string("still live"));
        let last = heap.allocate_slot(Some(Value::Int(i64::MAX)));
        assert_eq!(heap.take_slot(zero), None);
        assert_eq!(heap.take_slot(last), Some(Value::Int(i64::MAX)));
        let replacement = heap.import(string("another string"));
        assert_eq!(replacement.handle(), last);
        assert_eq!(heap.allocate_slot(Some(Value::Null)), zero);
        assert_eq!(heap.cells.len(), 3);
        assert_eq!(heap.take_slot(zero), Some(Value::Null));
        assert_eq!(heap.export(live), string("still live"));
        assert_eq!(heap.export(replacement), string("another string"));
        heap.dec(live);
        heap.dec(replacement);
        assert_eq!(heap.live(), 0);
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
    fn string_identity_across_representations_matches_php_values() {
        let mut heap = Heap::default();
        let mut words = Vec::new();
        for text in ["", "0", "00", "1", "1\0", "x\0y", "longer", "longer\0"] {
            words.push(heap.import(Value::interned(text.as_bytes())));
            words.push(heap.import(string(text)));
            words.push(heap.import_constant(string(text)));
        }
        assert!(words.iter().any(|w| w.is_pinned_str()));
        for &a in &words {
            for &b in &words {
                assert_eq!(
                    heap.identical_strings(a, b),
                    crate::fast_values::identical(&heap.export(a), &heap.export(b))
                );
            }
        }
        for word in words {
            if word.is_rc() {
                heap.dec(word);
            }
        }
    }

    #[test]
    fn concatenation_preserves_binary_bytes_and_owns_its_result() {
        let mut heap = Heap::default();
        let short = Aot2Val::small_str(b"a\0").unwrap();
        let interned = heap.import(Value::interned(b"xyz"));
        let five = heap.concat_strings(short, interned);
        assert_eq!(five, Aot2Val::small_str(b"a\0xyz").unwrap());
        assert_eq!(heap.live(), 0);

        let long = heap.concat_strings(five, short);
        let copy = heap.concat_strings(Aot2Val::EMPTY_STR, long);
        assert!(!heap.append_string(long, short));
        assert_eq!(heap.take(copy), string("a\0xyza\0"));
        assert!(!heap.append_string(long, long));
        assert!(heap.append_string(long, short));
        assert!(heap.append_string(long, interned));
        assert_eq!(heap.take(long), string("a\0xyza\0a\0xyz"));
        assert_eq!(heap.live(), 0);
    }

    #[test]
    fn appending_borrows_a_distinct_cell_even_when_the_php_strings_are_shared() {
        let mut heap = Heap::default();
        let pinned = heap.import_constant(string("suffix"));
        let original = string("shared");
        let target = heap.import(original.clone());
        let source = heap.import(original.clone());
        let wide = heap.import(Value::Int(i64::MIN));
        assert!(heap.append_string(target, source));
        assert!(heap.append_string(target, pinned));
        assert!(heap.append_string(target, wide));
        assert!(heap.append_string(target, Aot2Val::small(-17)));
        assert!(heap.append_string(target, Aot2Val::EMPTY_STR));
        assert!(!heap.append_string(target, Aot2Val::TRUE));
        assert_eq!(
            heap.take(target),
            string("sharedsharedsuffix-9223372036854775808-17")
        );
        assert_eq!(heap.take(source), original);
        assert_eq!(heap.take(wide), Value::Int(i64::MIN));
        assert_eq!(heap.export(pinned), string("suffix"));
    }

    #[test]
    fn inline_bytes_and_pinned_strings_have_distinct_owners() {
        let mut heap = Heap::default();
        for bytes in [b"".as_slice(), b"\0", b"\xff\0abc"] {
            let value = Value::String(phera_value::PhpString::from(bytes));
            let word = heap.import(value.clone());
            assert!(word.is_small_str() && !word.is_pinned_str());
            assert_eq!(word, Aot2Val::small_str(bytes).unwrap());
            assert!(crate::fast_values::identical(&heap.take(word), &value));
        }
        assert_eq!(heap.live(), 0);
        let pinned = heap.import_constant(string("longer"));
        assert!(pinned.is_pinned_str() && !pinned.is_interned_str());
        assert_ne!(pinned, Aot2Val::interned_str(pinned.handle()));
        assert!(crate::fast_values::identical(
            &heap.export(pinned),
            &string("longer")
        ));
    }

    #[test]
    fn the_iterator_and_value_tables_can_issue_the_same_handle() {
        let mut heap = Heap::default();
        let cell = Shared::new(RefCell::new(Value::Int(12)));
        let reference = heap.import_reference(cell.clone());
        let iterator = heap.add_iter(Shared::new(PhpArray::from_values([Value::Null], 1)));
        assert_eq!(reference.handle(), iterator.handle());
        assert!(reference.is_ref() && !reference.is_iterator());
        assert!(iterator.is_iterator() && !iterator.is_ref());
        heap.dec(iterator);
        assert_eq!(Shared::strong_count(&cell), 2);
        heap.dec(reference);
        assert_eq!(Shared::strong_count(&cell), 1);
        let wide = heap.import(Value::Int(i64::MIN));
        assert!(wide.is_int() && !wide.is_ref() && !wide.is_iterator());
        assert!(matches!(heap.take(wide), Value::Int(i64::MIN)));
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
        let array = Shared::new(PhpArray::from_values([Value::Int(1)], 1));
        let kept = heap.import_scratch(Value::Array(array.clone()));
        heap.import_scratch(Value::Array(array.clone()));
        heap.inc(kept);
        assert_eq!(Shared::strong_count(&array), 3);
        heap.settle();
        assert_eq!(Shared::strong_count(&array), 2);
        heap.dec(kept);
        assert_eq!(Shared::strong_count(&array), 1);
        // More than the ring holds.
        for _ in 0..40 {
            heap.import_scratch(Value::Array(array.clone()));
        }
        assert_eq!(Shared::strong_count(&array), 1 + RING);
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
