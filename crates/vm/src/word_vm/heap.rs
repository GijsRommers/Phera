//! Where counted values live: one slab per kind of value, each made of three
//! flat columns.
//!
//! A [`WordVal`] holds a 32-bit index into one of these slabs. Copying a
//! value is copying eight bytes and adding one to a counter in a dense
//! `Vec<u32>`; no `Rc`, no pointer and no Rust destructor is involved, which
//! is why the interpreter loop contains no drop code.
//!
//! The heap counts and stores. It does not decide what happens when a count
//! reaches zero, because that can run PHP code (`__destruct`): see
//! `WordVm::release_dead`.

use foldhash::HashMap;

use super::array::{WordArray, WordKey};
use super::val::WordVal;

/// Counts, data and free slots of one kind of value, each in a column of its
/// own: counting touches no data, and a freed slot keeps its buffers for the
/// next value.
#[derive(Debug)]
pub struct TypedSlab<T> {
    pub(super) rc: Vec<u32>,
    pub(super) data: Vec<T>,
    free: Vec<u32>,
    /// Slots that are empty but not given out again.
    retired: usize,
    /// Whether the slot of a freed value goes to the next one.
    reuses: bool,
}

impl<T> Default for TypedSlab<T> {
    fn default() -> Self {
        Self {
            rc: Vec::new(),
            data: Vec::new(),
            free: Vec::new(),
            retired: 0,
            reuses: true,
        }
    }
}

impl<T: Default> TypedSlab<T> {
    /// A slot with a count of one. Its data is what the last owner left
    /// there, which `free` requires to be empty.
    #[inline]
    pub fn alloc(&mut self) -> u32 {
        if let Some(handle) = self.free.pop() {
            self.rc[handle as usize] = 1;
            return handle;
        }
        self.grow()
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self) -> u32 {
        let handle = u32::try_from(self.data.len()).expect("fewer than 2^32 live values");
        self.data.push(T::default());
        self.rc.push(1);
        handle
    }

    /// Gives a slot back. The caller emptied its data.
    #[inline]
    pub fn free(&mut self, handle: u32) {
        self.rc[handle as usize] = 0;
        if self.reuses {
            self.free.push(handle);
        } else {
            self.retired += 1;
        }
    }

    /// The buffers of the slot `alloc` gives out next, to fill outside the
    /// slab and put back there.
    pub fn take_spare(&mut self) -> T {
        match self.free.last() {
            Some(&handle) => std::mem::take(&mut self.data[handle as usize]),
            None => T::default(),
        }
    }

    /// Gives every new value a slot behind all others from now on, as PHP
    /// does with objects once the program has ended.
    pub fn stop_reuse(&mut self) {
        self.retired += self.free.len();
        self.free.clear();
        self.reuses = false;
    }

    pub fn live(&self) -> usize {
        self.data.len() - self.free.len() - self.retired
    }
}

/// The bytes of a string: copied out of the word when it is an inline one,
/// borrowed from the heap otherwise.
pub enum WordStr<'a> {
    Inline([u8; 8], usize),
    Heap(&'a [u8]),
}

impl std::ops::Deref for WordStr<'_> {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &[u8] {
        match self {
            Self::Inline(bytes, length) => &bytes[..*length],
            Self::Heap(bytes) => bytes,
        }
    }
}

/// A string that lives as long as the program: a literal, a name.
#[derive(Debug)]
struct Interned {
    bytes: Box<[u8]>,
    /// What it is as an array key: `"123"` is the integer 123.
    key: WordKey,
}

#[derive(Debug, Default)]
pub struct StringStore {
    interned: Vec<Interned>,
    numbers: HashMap<Box<[u8]>, u32>,
    pub(super) heap: TypedSlab<Vec<u8>>,
}

/// A freed string keeps a buffer of at most this size.
const KEPT_BUFFER: usize = 1024;

impl StringStore {
    /// The one word that stands for `bytes` for the rest of the program.
    pub fn intern(&mut self, bytes: &[u8]) -> WordVal {
        if let Some(word) = WordVal::inline_str(bytes) {
            return word;
        }
        if let Some(&number) = self.numbers.get(bytes) {
            return WordVal::interned(number);
        }
        let number = self.interned.len() as u32;
        let word = WordVal::interned(number);
        let key = match integer_key(bytes) {
            Some(integer) => WordKey::int(integer),
            None => WordKey::string(word, WordKey::hash_bytes(bytes)),
        };
        self.interned.push(Interned {
            bytes: bytes.into(),
            key,
        });
        self.numbers.insert(bytes.into(), number);
        word
    }

    /// The interned word of `bytes`, if there is one already.
    pub fn find_interned(&self, bytes: &[u8]) -> Option<WordVal> {
        WordVal::inline_str(bytes)
            .or_else(|| self.numbers.get(bytes).map(|&n| WordVal::interned(n)))
    }

    /// A string value the caller owns.
    #[inline]
    pub fn create(&mut self, bytes: &[u8]) -> WordVal {
        match WordVal::inline_str(bytes) {
            Some(word) => word,
            None => self.create_long(&[bytes]),
        }
    }

    /// The bytes as a string value, without copying them.
    pub fn adopt(&mut self, bytes: Vec<u8>) -> WordVal {
        if let Some(short) = WordVal::inline_str(&bytes) {
            return short;
        }
        let handle = self.heap.alloc();
        self.heap.data[handle as usize] = bytes;
        WordVal(WordVal::TAG_STRING | u64::from(handle))
    }

    /// A part of a string, as a value the caller owns.
    #[inline]
    pub fn slice(&mut self, word: WordVal, range: std::ops::Range<usize>) -> WordVal {
        if let Some(short) = WordVal::inline_str(&self.bytes(word)[range.clone()]) {
            return short;
        }
        let handle = self.heap.alloc();
        // Out of the slab while the other string in it is read.
        let mut buffer = std::mem::take(&mut self.heap.data[handle as usize]);
        buffer.extend_from_slice(&self.bytes(word)[range]);
        self.heap.data[handle as usize] = buffer;
        WordVal(WordVal::TAG_STRING | u64::from(handle))
    }

    /// A string too long for the word, made of `parts`.
    fn create_long(&mut self, parts: &[&[u8]]) -> WordVal {
        let handle = self.heap.alloc();
        let buffer = &mut self.heap.data[handle as usize];
        for part in parts {
            buffer.extend_from_slice(part);
        }
        WordVal(WordVal::TAG_STRING | u64::from(handle))
    }

    /// `$a . $b` for two strings. The operands keep their owners.
    #[inline]
    pub fn concat(&mut self, left: WordVal, right: WordVal) -> WordVal {
        let length = self.len(left) + self.len(right);
        if length <= super::val::INLINE_STRING {
            let mut bytes = [0; super::val::INLINE_STRING];
            let split = self.len(left);
            bytes[..split].copy_from_slice(&self.bytes(left));
            bytes[split..length].copy_from_slice(&self.bytes(right));
            return WordVal::inline_str(&bytes[..length]).unwrap_or(WordVal::EMPTY_STR);
        }
        let handle = self.heap.alloc();
        let mut buffer = std::mem::take(&mut self.heap.data[handle as usize]);
        buffer.reserve(length);
        buffer.extend_from_slice(&self.bytes(left));
        buffer.extend_from_slice(&self.bytes(right));
        self.heap.data[handle as usize] = buffer;
        WordVal(WordVal::TAG_STRING | u64::from(handle))
    }

    /// `left . word . right`, where one side is a number's digits.
    pub(super) fn join_bytes(&mut self, left: &[u8], word: WordVal, right: &[u8]) -> WordVal {
        let length = left.len() + self.len(word) + right.len();
        if length <= super::val::INLINE_STRING {
            let mut bytes = [0; super::val::INLINE_STRING];
            let middle = left.len() + self.len(word);
            bytes[..left.len()].copy_from_slice(left);
            bytes[left.len()..middle].copy_from_slice(&self.bytes(word));
            bytes[middle..length].copy_from_slice(right);
            return WordVal::inline_str(&bytes[..length]).unwrap_or(WordVal::EMPTY_STR);
        }
        let handle = self.heap.alloc();
        let mut buffer = std::mem::take(&mut self.heap.data[handle as usize]);
        buffer.reserve(length);
        buffer.extend_from_slice(left);
        buffer.extend_from_slice(&self.bytes(word));
        buffer.extend_from_slice(right);
        self.heap.data[handle as usize] = buffer;
        WordVal(WordVal::TAG_STRING | u64::from(handle))
    }

    /// `$target .= $more`: extends the target in place when nothing else
    /// holds it, and takes over its reference either way.
    #[inline]
    pub fn append(&mut self, target: WordVal, more: WordVal) -> WordVal {
        if target.is_heap_string() && self.heap.rc[target.handle() as usize] == 1 {
            let at = target.handle() as usize;
            if more.is_heap_string() && more.handle() as usize != at {
                // Two slots of one column, so one leaves it for the copy.
                let mut buffer = std::mem::take(&mut self.heap.data[at]);
                buffer.extend_from_slice(&self.heap.data[more.handle() as usize]);
                self.heap.data[at] = buffer;
            } else if more == target {
                self.heap.data[at].extend_from_within(..);
            } else if more.is_inline_string() {
                let (bytes, length) = more.inline_bytes();
                self.heap.data[at].extend_from_slice(&bytes[..length]);
            } else {
                let literal = &self.interned[more.handle() as usize].bytes;
                self.heap.data[at].extend_from_slice(literal);
            }
            return target;
        }
        let joined = self.concat(target, more);
        if target.is_rc() {
            // Shared, so this cannot be the last reference.
            self.heap.rc[target.handle() as usize] -= 1;
        }
        joined
    }

    #[inline(always)]
    pub fn bytes(&self, word: WordVal) -> WordStr<'_> {
        if word.is_inline_string() {
            let (bytes, length) = word.inline_bytes();
            WordStr::Inline(bytes, length)
        } else if word.is_heap_string() {
            WordStr::Heap(&self.heap.data[word.handle() as usize])
        } else {
            WordStr::Heap(&self.interned[word.handle() as usize].bytes)
        }
    }

    #[inline(always)]
    pub fn len(&self, word: WordVal) -> usize {
        self.bytes(word).len()
    }

    /// Whether two strings have the same bytes. Two strings without a count
    /// are equal exactly when their words are: short ones are always inline
    /// and interned ones exist once.
    #[inline(always)]
    pub fn equal(&self, left: WordVal, right: WordVal) -> bool {
        left == right || (left.is_rc() || right.is_rc()) && self.equal_bytes(left, right)
    }

    #[inline(never)]
    fn equal_bytes(&self, left: WordVal, right: WordVal) -> bool {
        *self.bytes(left) == *self.bytes(right)
    }

    /// The array key a string means. The key borrows the string.
    #[inline(always)]
    pub fn key(&self, word: WordVal) -> WordKey {
        if !word.is_rc() && !word.is_inline_string() {
            return self.interned[word.handle() as usize].key;
        }
        self.key_general(word)
    }

    #[inline(never)]
    fn key_general(&self, word: WordVal) -> WordKey {
        let bytes = self.bytes(word);
        match integer_key(&bytes) {
            Some(integer) => WordKey::int(integer),
            None => WordKey::string(word, WordKey::hash_bytes(&bytes)),
        }
    }

    /// A property name as a key: `$o->{'1'}` stays the string "1".
    pub fn name_key(&self, word: WordVal) -> WordKey {
        WordKey::string(word, WordKey::hash_bytes(&self.bytes(word)))
    }

    pub(super) fn free(&mut self, handle: u32) {
        let buffer = &mut self.heap.data[handle as usize];
        if buffer.capacity() > KEPT_BUFFER {
            *buffer = Vec::new();
        } else {
            buffer.clear();
        }
        self.heap.free(handle);
    }
}

/// The integer a string key means, when it is written as PHP would print that
/// integer: `"12"` and `"-3"`, but not `"012"`, `"+3"` or `"-0"`.
pub fn integer_key(bytes: &[u8]) -> Option<i64> {
    let digits = bytes.strip_prefix(b"-").unwrap_or(bytes);
    match digits {
        [b'0'] => return (digits.len() == bytes.len()).then_some(0),
        [b'1'..=b'9', rest @ ..] if rest.len() < 19 && rest.iter().all(u8::is_ascii_digit) => {}
        _ => return None,
    }
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

/// An object. Declared properties are a flat row in the order the class
/// declares them; a class's `layout` maps names to positions once per site.
#[derive(Default)]
pub struct WordObject {
    pub class: u32,
    pub flags: u32,
    /// `UNDEF` where a property was unset or is not initialized yet.
    pub slots: Vec<WordVal>,
    /// Properties the class does not declare.
    pub dynamic: Option<Box<WordArray>>,
    pub payload: Payload,
}

/// `__destruct` ran, or must not run because the constructor threw.
pub const OBJECT_DESTRUCTED: u32 = 1;
/// `clone ... with` and `__clone` may write readonly properties.
pub const OBJECT_CLONING: u32 = 1 << 5;
/// `unset()` removed a typed property. Only then do the magic methods stand
/// in for one: before its first value it is an error to read.
pub const OBJECT_UNSET_TYPED: u32 = 1 << 6;

/// What an object holds besides properties.
#[derive(Default)]
pub enum Payload {
    #[default]
    None,
    Closure(Box<WordClosure>),
    /// The array of an `ArrayIterator`.
    Array(WordVal),
    /// State of a class the host supplies, such as `DateTimeImmutable`.
    Host(std::rc::Rc<dyn std::any::Any>),
}

/// A closure: a function of the program with what it captured, or the
/// callable `strlen(...)` names.
#[derive(Clone, Default)]
pub struct WordClosure {
    pub callee: super::calls::Callee,
    /// The bound `$this`, or `UNDEF`.
    pub this: WordVal,
    pub called_class: u32,
    /// The class whose private members its code may use.
    pub scope: u32,
    /// `static fn`, which cannot be given a `$this`.
    pub is_static: bool,
    /// Made from a function that has a name: `strlen(...)`.
    pub of_callable: bool,
    pub captures: Vec<WordVal>,
}

impl Default for WordVal {
    fn default() -> Self {
        Self::UNDEF
    }
}

/// A `foreach` in progress. The register the compiler reserved for the loop
/// holds its index, so leaving a frame releases it like any other value.
#[derive(Clone, Copy, Debug)]
pub struct WordIter {
    /// The array being read, the reference being written through, or the
    /// `Iterator` object.
    pub subject: WordVal,
    pub position: u32,
    /// [`IterKind::ByReference`]: the bit of this loop in
    /// `WordArray::walks`, by its number.
    pub walk: u32,
    pub kind: IterKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IterKind {
    /// By value over a snapshot.
    Array,
    /// `foreach ($a as &$v)`: `subject` is the reference to the array.
    ByReference,
    /// Over the properties the running scope may see.
    Properties,
    /// `Iterator`: whether `next()` is due before the next element.
    Iterator { started: bool },
}

/// What may be written to a reference; see [`super::typed_refs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefType {
    /// No typed property ever held it.
    Any,
    /// Every typed property that held it has this type.
    One(u32),
    Several,
}

/// The values that need a counted slot but are not strings, arrays or
/// objects.
#[derive(Default)]
pub enum Other {
    #[default]
    Free,
    /// An integer outside 48 bits.
    Int(i64),
    /// What a PHP `&` reference refers to. Never itself a reference.
    Ref(WordVal, RefType),
    Iter(WordIter),
    /// A resource or another value only the host understands.
    Host(std::rc::Rc<dyn std::any::Any>),
}

#[derive(Default)]
pub struct Heap {
    pub strings: StringStore,
    pub arrays: TypedSlab<WordArray>,
    pub objects: TypedSlab<WordObject>,
    pub others: TypedSlab<Other>,
}

impl Heap {
    /// How many counted values exist, literals included.
    pub fn live_count(&self) -> usize {
        self.strings.heap.live() + self.arrays.live() + self.objects.live() + self.others.live()
    }

    #[inline(always)]
    fn count_mut(&mut self, value: WordVal) -> &mut u32 {
        let counts = match value.kind() {
            0 => &mut self.objects.rc,
            1 => &mut self.arrays.rc,
            2 => &mut self.strings.heap.rc,
            _ => &mut self.others.rc,
        };
        &mut counts[value.handle() as usize]
    }

    /// How many references a counted value has.
    pub fn count(&self, value: WordVal) -> u32 {
        let counts = match value.kind() {
            0 => &self.objects.rc,
            1 => &self.arrays.rc,
            2 => &self.strings.heap.rc,
            _ => &self.others.rc,
        };
        counts[value.handle() as usize]
    }

    /// One more owner, and the value again for that owner.
    #[inline(always)]
    pub fn own(&mut self, value: WordVal) -> WordVal {
        if value.is_rc() {
            *self.count_mut(value) += 1;
        }
        value
    }

    /// One owner less. `true` when that was the last: the caller passes the
    /// value to `WordVm::release_dead`.
    #[inline(always)]
    #[must_use]
    pub fn disown(&mut self, value: WordVal) -> bool {
        if !value.is_rc() {
            return false;
        }
        let count = self.count_mut(value);
        debug_assert!(*count > 0, "{value:?} was released too often");
        *count -= 1;
        *count == 0
    }

    #[inline(always)]
    pub fn int(&mut self, value: i64) -> WordVal {
        match WordVal::int48(value) {
            Some(word) => word,
            None => self.wide_int(value),
        }
    }

    #[cold]
    #[inline(never)]
    fn wide_int(&mut self, value: i64) -> WordVal {
        let handle = self.others.alloc();
        self.others.data[handle as usize] = Other::Int(value);
        WordVal(WordVal::TAG_OTHER | u64::from(handle))
    }

    /// The integer a value is, whichever way it is stored.
    #[inline(always)]
    pub fn as_int(&self, value: WordVal) -> Option<i64> {
        if value.is_int48() {
            return Some(value.small_int());
        }
        self.as_wide_int(value)
    }

    #[inline(never)]
    fn as_wide_int(&self, value: WordVal) -> Option<i64> {
        if !value.is_wide_int() {
            return None;
        }
        match self.others.data[value.handle() as usize] {
            Other::Int(integer) => Some(integer),
            _ => None,
        }
    }

    pub fn reference_type(&self, reference: WordVal) -> RefType {
        match self.others.data[reference.handle() as usize] {
            Other::Ref(_, ty) => ty,
            _ => RefType::Any,
        }
    }

    pub fn set_reference_type(&mut self, reference: WordVal, noted: RefType) {
        if let Other::Ref(_, ty) = &mut self.others.data[reference.handle() as usize] {
            *ty = noted;
        }
    }

    /// A reference cell that owns `value`.
    pub fn reference(&mut self, value: WordVal) -> WordVal {
        debug_assert!(!value.is_ref());
        let handle = self.others.alloc();
        self.others.data[handle as usize] = Other::Ref(value, RefType::Any);
        WordVal(WordVal::OTHER_REF | u64::from(handle))
    }

    /// What a value is when a reference is looked through. It still belongs
    /// to the reference.
    #[inline(always)]
    pub fn deref(&self, value: WordVal) -> WordVal {
        if value.is_ref() {
            return self.referent(value);
        }
        value
    }

    #[inline(always)]
    pub fn referent(&self, reference: WordVal) -> WordVal {
        match self.others.data[reference.handle() as usize] {
            Other::Ref(value, _) => value,
            _ => WordVal::NULL,
        }
    }

    pub fn referent_mut(&mut self, reference: WordVal) -> &mut WordVal {
        match &mut self.others.data[reference.handle() as usize] {
            Other::Ref(value, _) => value,
            _ => unreachable!("a reference word names a reference"),
        }
    }

    pub fn iterator(&mut self, iterator: WordIter) -> WordVal {
        let handle = self.others.alloc();
        self.others.data[handle as usize] = Other::Iter(iterator);
        WordVal(WordVal::OTHER_ITER | u64::from(handle))
    }

    /// The loop a register stands for, if it has started.
    #[inline(always)]
    pub fn iter_mut(&mut self, word: WordVal) -> Option<&mut WordIter> {
        if word.0 >> 46 != WordVal::OTHER_ITER >> 46 {
            return None;
        }
        match &mut self.others.data[word.handle() as usize] {
            Other::Iter(iterator) => Some(iterator),
            _ => None,
        }
    }

    pub fn host_value(&mut self, value: std::rc::Rc<dyn std::any::Any>) -> WordVal {
        let handle = self.others.alloc();
        self.others.data[handle as usize] = Other::Host(value);
        WordVal(WordVal::OTHER_RESOURCE | u64::from(handle))
    }

    /// The resource a value is, such as an open file.
    pub fn resource(&self, value: WordVal) -> Option<&phera_value::Resource> {
        if !value.is_resource() {
            return None;
        }
        match &self.others.data[value.handle() as usize] {
            Other::Host(resource) => resource.downcast_ref(),
            _ => None,
        }
    }

    /// An array value that owns what `array` holds.
    #[inline]
    pub fn array(&mut self, array: WordArray) -> WordVal {
        if array.end() == 0 && array.is_pristine() {
            return WordVal::EMPTY_ARR;
        }
        let handle = self.arrays.alloc();
        self.arrays.data[handle as usize] = array;
        WordVal(WordVal::TAG_ARRAY | u64::from(handle))
    }

    /// An empty array of its own, about to be filled.
    #[inline]
    pub fn empty_array(&mut self, capacity: usize) -> WordVal {
        let handle = self.arrays.alloc();
        self.arrays.data[handle as usize].reserve(capacity);
        WordVal(WordVal::TAG_ARRAY | u64::from(handle))
    }

    /// The array a value is. `[]` has no slot, so it answers `None`.
    #[inline(always)]
    pub fn array_ref(&self, value: WordVal) -> Option<&WordArray> {
        value
            .is_heap_array()
            .then(|| &self.arrays.data[value.handle() as usize])
    }

    /// The array a value is, to change. The caller made sure with
    /// [`Self::separate`] that nothing else holds it.
    pub fn array_mut(&mut self, value: WordVal) -> Option<&mut WordArray> {
        value
            .is_heap_array()
            .then(|| &mut self.arrays.data[value.handle() as usize])
    }

    pub fn array_len(&self, value: WordVal) -> usize {
        self.array_ref(value).map_or(0, WordArray::len)
    }

    /// Turns an owned array value into one nothing else holds, copying it
    /// when it is shared.
    #[inline(always)]
    pub fn separate(&mut self, value: WordVal) -> WordVal {
        if value.is_heap_array() && self.arrays.rc[value.handle() as usize] == 1 {
            return value;
        }
        self.separate_copy(value)
    }

    #[inline(never)]
    fn separate_copy(&mut self, value: WordVal) -> WordVal {
        let handle = self.arrays.alloc();
        if value.is_heap_array() {
            let copy = self.copy_array(value);
            self.arrays.data[handle as usize] = copy;
            // Shared, so this cannot be the last reference.
            self.arrays.rc[value.handle() as usize] -= 1;
        }
        WordVal(WordVal::TAG_ARRAY | u64::from(handle))
    }

    /// The elements of an array again, each with one more owner.
    pub fn copy_array(&mut self, value: WordVal) -> WordArray {
        let mut copy = self.arrays.take_spare();
        if let Some(source) = self.array_ref(value) {
            copy.copy_from(source);
        }
        self.own_copied(&mut copy, value);
        copy
    }

    /// Gives a bitwise copy of an array its own references.
    pub fn own_elements(&mut self, copy: &mut WordArray) {
        self.own_copied(copy, WordVal::UNDEF);
    }

    fn own_copied(&mut self, copy: &mut WordArray, source: WordVal) {
        if copy.has_heap_keys() {
            for (key, _) in copy.iter() {
                if let Some(key) = key.owned() {
                    self.own(key);
                }
            }
        }
        if copy.has_refs {
            for element in copy.values_mut() {
                // A reference only the source still holds is a plain value,
                // unless it leads back to the source itself.
                if element.is_ref()
                    && self.count(*element) == 1
                    && self.referent(*element) != source
                {
                    *element = self.referent(*element);
                }
            }
        }
        for &element in copy.values() {
            self.own(element);
        }
    }

    pub fn object(&self, value: WordVal) -> &WordObject {
        &self.objects.data[value.handle() as usize]
    }

    pub fn object_mut(&mut self, value: WordVal) -> &mut WordObject {
        &mut self.objects.data[value.handle() as usize]
    }

    /// Frees a dead string, number or other value without elements: what
    /// most releases are. `false` leaves the value to the general release.
    #[inline(always)]
    pub(super) fn free_simple(&mut self, value: WordVal) -> bool {
        if value.is_heap_string() {
            self.strings.free(value.handle());
            return true;
        }
        if value.is_wide_int() {
            self.others.data[value.handle() as usize] = Other::Free;
            self.others.free(value.handle());
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_reused_last_freed_first() {
        let mut slab = TypedSlab::<Vec<u8>>::default();
        let handles: Vec<u32> = (0..3).map(|_| slab.alloc()).collect();
        assert_eq!(handles, [0, 1, 2]);
        slab.free(0);
        slab.free(1);
        assert_eq!((slab.alloc(), slab.alloc(), slab.alloc()), (1, 0, 3));
        assert_eq!(slab.live(), 4);
    }

    #[test]
    fn string_keys_are_integers_only_in_canonical_form() {
        for (text, key) in [
            ("0", Some(0)),
            ("12", Some(12)),
            ("-3", Some(-3)),
            ("9223372036854775807", Some(i64::MAX)),
            ("-9223372036854775808", Some(i64::MIN)),
            ("9223372036854775808", None),
            ("-0", None),
            ("012", None),
            ("+1", None),
            ("1 ", None),
            ("", None),
            ("-", None),
            ("1.5", None),
        ] {
            assert_eq!(integer_key(text.as_bytes()), key, "{text}");
        }
    }

    #[test]
    fn equal_strings_are_equal_however_they_are_stored() {
        let mut strings = StringStore::default();
        let literal = strings.intern(b"framework");
        let made = strings.create(b"framework");
        assert!(made.is_rc() && !literal.is_rc());
        assert!(strings.equal(literal, made));
        assert_eq!(strings.key(literal).as_int(), None);
        assert!(!strings.equal(literal, strings.find_interned(b"frame").expect("inline")));
        let joined = {
            let left = strings.create(b"frame");
            let right = strings.create(b"work");
            strings.concat(left, right)
        };
        assert!(strings.equal(joined, literal));
        assert_eq!(strings.intern(b"framework"), literal);
    }

    #[test]
    fn append_extends_in_place_unless_shared() {
        let mut heap = Heap::default();
        let text = heap.strings.create(b"abcdef");
        let longer = heap
            .strings
            .append(text, WordVal::inline_str(b"gh").expect("short"));
        assert_eq!(longer, text);
        let shared = heap.own(longer);
        let copy = heap.strings.append(longer, shared);
        assert_ne!(copy, shared);
        assert_eq!(&*heap.strings.bytes(copy), b"abcdefghabcdefgh");
        assert_eq!(&*heap.strings.bytes(shared), b"abcdefgh");
        assert_eq!(heap.count(shared), 1);
    }
}
