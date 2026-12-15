//! String bytes: interned ones by id, and the heap's own by handle.

use std::cell::Cell;
use std::ops::Deref;

use foldhash::fast::FixedState;
use hashbrown::HashMap;

use super::array::{ArrayKey8, Key, Probe};
use super::val::Val;
use crate::array::{hash_str_bytes, numeric_string_key};
use crate::intern::InternedStr;
use crate::string::PhpString;

/// The bytes of a string value: copied out of the word when it is an inline
/// string, borrowed from the tables otherwise.
#[derive(Clone, Copy)]
pub enum StrView<'a> {
    Small([u8; Val::SMALL_STR_MAX], u8),
    Table(&'a [u8]),
}

impl Deref for StrView<'_> {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &[u8] {
        match self {
            // `min` keeps a panic branch out of every read.
            Self::Small(bytes, len) => &bytes[..usize::from(*len).min(Val::SMALL_STR_MAX)],
            Self::Table(bytes) => bytes,
        }
    }
}

/// Uncounted strings by a dense id: literals, names and the single bytes.
///
/// The strings are the process's immortal [`InternedStr`]s; the id is this
/// table's own. What an array lookup needs (is it an integer key, and what is
/// its hash) is computed once here and kept apart from the bytes.
pub struct InternTable {
    strs: Vec<&'static InternedStr>,
    /// The key each string is and its hash, which every lookup needs
    /// together.
    keys: Vec<(ArrayKey8, u64)>,
    /// An [`InternedStr`] is unique for its bytes, so its address finds it.
    ids: HashMap<usize, u32, FixedState>,
}

impl Default for InternTable {
    /// Holds the empty string as 0 and the string of byte `b` as `1 + b`.
    fn default() -> Self {
        let mut table = Self {
            strs: Vec::new(),
            keys: Vec::new(),
            ids: HashMap::default(),
        };
        table.adopt(InternedStr::empty());
        for byte in 0..=u8::MAX {
            table.adopt(InternedStr::byte(byte));
        }
        table
    }
}

impl InternTable {
    /// The id of an interned string, giving it one when it is new here.
    pub fn adopt(&mut self, string: &'static InternedStr) -> u32 {
        let address = std::ptr::from_ref(string).addr();
        if let Some(&id) = self.ids.get(&address) {
            return id;
        }
        let id = self.strs.len() as u32;
        let probe = Probe::of_bytes(string.as_bytes());
        let key = match probe.key() {
            ArrayKey8::BYTES => ArrayKey8::from_val(Val::interned_str(id)),
            key => key,
        };
        self.strs.push(string);
        self.keys.push((key, probe.hash()));
        self.ids.insert(address, id);
        id
    }

    /// The id for `bytes`, or `None` when the process's interner is full or
    /// the string is too long for it.
    pub fn intern(&mut self, bytes: &[u8]) -> Option<u32> {
        InternedStr::try_intern(bytes).map(|string| self.adopt(string))
    }

    #[inline]
    pub fn get(&self, id: u32) -> &'static InternedStr {
        self.strs[id as usize]
    }

    pub fn len(&self) -> usize {
        self.strs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.strs.is_empty()
    }
}

/// Strings up to this many bytes live inside their cell.
const INLINE: usize = 54;

/// A counted string: one cache line, with the bytes of all but long strings
/// in it, so that making one allocates nothing.
#[repr(align(64))]
pub(super) struct StrCell {
    /// The hash of the key this string is. Zero while nobody asked, and for
    /// good when that key is an integer.
    key_hash: Cell<u64>,
    data: StrData,
}

const _: () = assert!(size_of::<StrCell>() == 64);

enum StrData {
    Inline {
        len: u8,
        buffer: [u8; INLINE],
    },
    /// A long string is a `PhpString`, so that handing it to code that
    /// works with [`Value`](crate::Value) copies no bytes.
    Long(PhpString),
}

impl StrCell {
    pub(super) const fn empty() -> Self {
        Self {
            key_hash: Cell::new(0),
            data: StrData::Inline {
                len: 0,
                buffer: [0; INLINE],
            },
        }
    }

    fn new(data: StrData) -> Self {
        Self {
            key_hash: Cell::new(0),
            data,
        }
    }

    /// `left` followed by `right`.
    #[inline]
    pub(super) fn joined(left: &[u8], right: &[u8]) -> Self {
        let len = left.len() + right.len();
        if len > INLINE {
            return Self::new(StrData::Long(PhpString::concat(left, right)));
        }
        let mut buffer = [0; INLINE];
        buffer[..left.len()].copy_from_slice(left);
        buffer[left.len()..len].copy_from_slice(right);
        Self::new(StrData::Inline {
            len: len as u8,
            buffer,
        })
    }

    pub(super) fn from_php(string: &PhpString) -> Self {
        if string.len() > INLINE {
            Self::new(StrData::Long(string.clone()))
        } else {
            Self::joined(string.as_bytes(), b"")
        }
    }

    pub(super) fn to_php(&self) -> PhpString {
        match &self.data {
            StrData::Inline { .. } => PhpString::from(self.bytes()),
            StrData::Long(string) => string.clone(),
        }
    }

    #[inline]
    pub(super) fn bytes(&self) -> &[u8] {
        match &self.data {
            StrData::Inline { len, buffer } => &buffer[..usize::from(*len).min(INLINE)],
            StrData::Long(string) => string.as_bytes(),
        }
    }

    /// Writes these bytes over a freed cell.
    #[inline]
    pub(super) fn fill(&mut self, bytes: &[u8]) {
        self.key_hash.set(0);
        match &mut self.data {
            StrData::Inline { len, buffer } if bytes.len() <= INLINE => {
                copy_short(buffer, bytes);
                *len = bytes.len() as u8;
            }
            data => *data = StrData::Long(PhpString::from(bytes)),
        }
    }

    /// Appends in place. A string that outgrows its cell gets room to grow,
    /// so a `.=` loop copies it only now and then.
    pub(super) fn append(&mut self, more: &[u8]) {
        self.key_hash.set(0);
        match &mut self.data {
            StrData::Inline { len, buffer } => {
                let old = usize::from(*len).min(INLINE);
                if let Some(space) = buffer[old..].get_mut(..more.len()) {
                    space.copy_from_slice(more);
                    *len = (old + more.len()) as u8;
                } else {
                    let grown = PhpString::concat_growing(&buffer[..old], more);
                    self.data = StrData::Long(grown);
                }
            }
            StrData::Long(string) => string.append_growing(more),
        }
    }

    /// Frees a long string's bytes; an inline one has nothing to free.
    #[inline]
    pub(super) fn clear(&mut self) {
        if matches!(self.data, StrData::Long(_)) {
            *self = Self::empty();
        }
    }

    /// Finds out which key this string is, which is `string`, and keeps the
    /// hash if it is not an integer.
    #[cold]
    #[inline(never)]
    fn classify(&self, string: Val) -> Probe<'static> {
        let bytes = self.bytes();
        if let Some(index) = numeric_string_key(bytes) {
            return Probe::int(index);
        }
        if let Some(small) = Val::small_str(bytes) {
            return Probe::small(small);
        }
        let hash = long_key_hash(bytes);
        self.key_hash.set(hash);
        Probe::exact(ArrayKey8::from_val(string), hash)
    }
}

/// Copies up to [`INLINE`] bytes to the start of a cell. Two overlapping
/// moves of a fixed size save the call that a variable length costs.
#[inline(always)]
fn copy_short(buffer: &mut [u8; INLINE], bytes: &[u8]) {
    let len = bytes.len();
    if let (Some(first), Some(last)) = (bytes.first_chunk::<16>(), bytes.last_chunk::<16>())
        && len <= 32
    {
        buffer[..16].copy_from_slice(first);
        buffer[len - 16..len].copy_from_slice(last);
    } else if let (Some(first), Some(last)) = (bytes.first_chunk::<8>(), bytes.last_chunk::<8>())
        && len < 16
    {
        buffer[..8].copy_from_slice(first);
        buffer[len - 8..len].copy_from_slice(last);
    } else {
        buffer[..len].copy_from_slice(bytes);
    }
}

/// The hash of a string key too long for a word. Never zero.
#[inline]
pub(super) fn long_key_hash(bytes: &[u8]) -> u64 {
    hash_str_bytes(bytes).max(1)
}

/// Everything that turns a string value into its bytes.
#[derive(Default)]
pub struct StrTable {
    pub(super) interns: InternTable,
    pub(super) cells: Vec<StrCell>,
}

impl StrTable {
    pub fn interns(&self) -> &InternTable {
        &self.interns
    }

    pub(super) fn cell(&self, handle: u32) -> &StrCell {
        &self.cells[handle as usize]
    }

    /// The bytes of a string value; empty for any other value.
    #[inline]
    pub fn view(&self, val: Val) -> StrView<'_> {
        if val.is_small_str() {
            let (bytes, len) = val.small_str_bytes();
            StrView::Small(bytes, len as u8)
        } else if val.is_interned_str() {
            StrView::Table(self.interns.get(val.handle()).as_bytes())
        } else if val.is_heap_str() {
            StrView::Table(self.cells[val.handle() as usize].bytes())
        } else {
            debug_assert!(false, "not a string: {val:?}");
            StrView::Table(&[])
        }
    }

    /// The array key a string value stands for: `"42"` is the integer 42,
    /// `"042"` is a string.
    #[inline]
    pub fn key_of(&self, string: Val) -> Key {
        let probe = self.offset_probe(string);
        match probe.key().as_str() {
            Some(_) => Key::Str(string),
            None => Key::Int(probe.hash() as i64),
        }
    }

    /// What a lookup of `$array[$string]` compares with. One load from the
    /// tables answers it, except the first time for a counted string.
    #[inline]
    pub(super) fn offset_probe(&self, string: Val) -> Probe<'static> {
        if string.is_interned_str() {
            let (key, hash) = self.interns.keys[string.handle() as usize];
            return Probe::exact(key, hash);
        }
        if string.is_heap_str() {
            let cell = &self.cells[string.handle() as usize];
            return match cell.key_hash.get() {
                0 => cell.classify(string),
                hash => Probe::exact(ArrayKey8::from_val(string), hash),
            };
        }
        debug_assert!(string.is_small_str(), "not a string: {string:?}");
        // Only a digit or a minus can start an integer.
        if matches!(string.0 as u8, b'0'..=b'9' | b'-') {
            let (bytes, len) = string.small_str_bytes();
            if let Some(index) = numeric_string_key(&bytes[..len]) {
                return Probe::int(index);
            }
        }
        Probe::small(string)
    }

    /// What a lookup of a string key (one that [`StrTable::key_of`] left a
    /// string, or the name of a property) compares with.
    #[inline]
    pub(super) fn probe(&self, string: Val) -> Probe<'static> {
        let probe = if string.is_small_str() {
            Probe::small(string)
        } else {
            self.offset_probe(string)
        };
        match probe.key().as_str() {
            Some(_) => probe,
            None => self.numeric_name(string),
        }
    }

    /// The name of a property that looks like an integer.
    #[cold]
    #[inline(never)]
    fn numeric_name(&self, string: Val) -> Probe<'static> {
        let bytes = self.view(string);
        match Val::small_str(&bytes) {
            Some(small) => Probe::small(small),
            None => Probe::exact(ArrayKey8::from_val(string), long_key_hash(&bytes)),
        }
    }
}
