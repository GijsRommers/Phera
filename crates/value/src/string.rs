use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use crate::array::hash_string_key;
use crate::intern::InternedStr;

/// A PHP string: an arbitrary byte string (need not be UTF-8), cheap to clone
/// and copy-on-write, with amortised O(1) append for `.=`.
///
/// Short strings keep their bytes inside the one shared allocation, so
/// making one costs a single `malloc` and dropping it a single `free`;
/// longer ones keep a `Vec` there. The string also remembers what its bytes
/// are as text (ASCII, UTF-8 or neither) once someone has asked, so
/// `mb_substr` and friends do not validate the same bytes again. Array
/// lookups share a lazily computed hash of the bytes.
#[derive(Default, Clone)]
pub struct PhpString(Rc<StringData>);

const _: () = assert!(std::mem::size_of::<PhpString>() == 8);
// With the two reference counts the allocation is 64 bytes, a whole
// allocator size class.
const _: () = assert!(std::mem::size_of::<StringData>() == 48);

/// What a string's bytes are as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextKind {
    /// Every byte is below 0x80: one byte is one character in UTF-8.
    Ascii,
    /// Valid UTF-8, not known to be all ASCII.
    Utf8,
    /// Not valid UTF-8.
    Binary,
}

impl TextKind {
    pub fn of(bytes: &[u8]) -> Self {
        if bytes.is_ascii() {
            TextKind::Ascii
        } else if std::str::from_utf8(bytes).is_ok() {
            TextKind::Utf8
        } else {
            TextKind::Binary
        }
    }

    #[inline]
    pub fn is_utf8(self) -> bool {
        self != TextKind::Binary
    }
}

/// Strings up to this many bytes live inside the shared allocation.
pub const INLINE_CAPACITY: usize = 38;

#[derive(Clone)]
struct StringData {
    bytes: Bytes,
    /// The array index's 32-bit hash, or zero before hashing. Fits in the
    /// padding after `Bytes` without reducing the inline capacity.
    hash: Cell<u32>,
    /// `None` until someone asks, and again after the bytes change.
    text: Cell<Option<TextKind>>,
}

struct HeapBytes {
    data: Vec<u8>,
    /// Non-zero id of the request charged for `data.capacity()`.
    owner: u64,
}

impl HeapBytes {
    #[inline]
    fn from_vec(data: Vec<u8>) -> Self {
        let owner = crate::memory::charge(data.capacity());
        Self { data, owner }
    }

    #[inline]
    fn into_vec(mut self) -> Vec<u8> {
        let cap = self.data.capacity();
        let owner = std::mem::replace(&mut self.owner, 0);
        crate::memory::release_for(owner, cap);
        std::mem::take(&mut self.data)
    }

    #[cold]
    #[inline(never)]
    fn extend_slow(&mut self, extra: &[u8]) -> bool {
        let old_cap = self.data.capacity();
        let Some(needed) = self.data.len().checked_add(extra.len()) else {
            return false;
        };
        if !crate::memory::can_grow(self.owner, old_cap, needed) {
            return false;
        }
        self.data.extend_from_slice(extra);
        let new_cap = self.data.capacity();
        if new_cap != old_cap {
            crate::memory::record_resize(&mut self.owner, old_cap, new_cap);
        }
        true
    }
}

impl Clone for HeapBytes {
    fn clone(&self) -> Self {
        Self::from_vec(self.data.clone())
    }
}

impl Drop for HeapBytes {
    #[inline]
    fn drop(&mut self) {
        if self.owner != 0 {
            crate::memory::release_for(self.owner, self.data.capacity());
        }
    }
}

const _: () = assert!(std::mem::size_of::<HeapBytes>() == 32);

#[derive(Clone)]
enum Bytes {
    Inline {
        len: u8,
        buffer: [u8; INLINE_CAPACITY],
    },
    Heap(HeapBytes),
}

impl Default for StringData {
    fn default() -> Self {
        StringData {
            bytes: Bytes::EMPTY,
            hash: Cell::new(0),
            text: Cell::new(None),
        }
    }
}

impl Bytes {
    const EMPTY: Bytes = Bytes::Inline {
        len: 0,
        buffer: [0; INLINE_CAPACITY],
    };

    /// A copy of `bytes`, inline when it fits.
    #[inline]
    fn copied(bytes: &[u8]) -> Bytes {
        if bytes.len() <= INLINE_CAPACITY {
            let mut buffer = [0; INLINE_CAPACITY];
            buffer[..bytes.len()].copy_from_slice(bytes);
            Bytes::Inline {
                len: bytes.len() as u8,
                buffer,
            }
        } else {
            let Ok(owner) = crate::memory::try_reserve(bytes.len()) else {
                return Bytes::EMPTY;
            };
            let mut data = Vec::new();
            if data.try_reserve_exact(bytes.len()).is_err() {
                crate::memory::release_for(owner, bytes.len());
                return Bytes::EMPTY;
            }
            data.extend_from_slice(bytes);
            let mut owner = owner;
            if data.capacity() != bytes.len() {
                crate::memory::record_resize(&mut owner, bytes.len(), data.capacity());
            }
            Bytes::Heap(HeapBytes { data, owner })
        }
    }

    /// The bytes of `parts` one after another, inline when they fit.
    #[inline]
    fn joined(parts: &[&[u8]]) -> Bytes {
        let total: usize = parts.iter().map(|part| part.len()).sum();
        if total <= INLINE_CAPACITY {
            let mut buffer = [0; INLINE_CAPACITY];
            let mut len = 0;
            for part in parts {
                buffer[len..len + part.len()].copy_from_slice(part);
                len += part.len();
            }
            Bytes::Inline {
                len: len as u8,
                buffer,
            }
        } else {
            let Ok(owner) = crate::memory::try_reserve(total) else {
                return Bytes::EMPTY;
            };
            let mut data = Vec::new();
            if data.try_reserve_exact(total).is_err() {
                crate::memory::release_for(owner, total);
                return Bytes::EMPTY;
            }
            for part in parts {
                data.extend_from_slice(part);
            }
            let mut owner = owner;
            if data.capacity() != total {
                crate::memory::record_resize(&mut owner, total, data.capacity());
            }
            Bytes::Heap(HeapBytes { data, owner })
        }
    }

    /// `left` then `right`, inline when they fit, and otherwise in a buffer
    /// with room for as much again, for a string that is appended to.
    #[inline]
    fn grown(left: &[u8], right: &[u8]) -> Bytes {
        let total = left.len().saturating_add(right.len());
        if total <= INLINE_CAPACITY {
            return Bytes::joined(&[left, right]);
        }
        let target = total.saturating_mul(2);
        let (capacity, owner) = match crate::memory::try_reserve_soft(target) {
            Ok(owner) => (target, owner),
            Err(()) => match crate::memory::try_reserve(total) {
                Ok(owner) => {
                    // Exact size fits even though 2x growth would exceed limit.
                    (total, owner)
                }
                Err(()) => return Bytes::EMPTY,
            },
        };
        let mut data = Vec::new();
        if data.try_reserve_exact(capacity).is_err() {
            crate::memory::release_for(owner, capacity);
            return Bytes::EMPTY;
        }
        data.extend_from_slice(left);
        data.extend_from_slice(right);
        let mut owner = owner;
        if data.capacity() != capacity {
            crate::memory::record_resize(&mut owner, capacity, data.capacity());
        }
        Bytes::Heap(HeapBytes { data, owner })
    }

    #[inline(always)]
    fn as_slice(&self) -> &[u8] {
        match self {
            // `min` instead of indexing by `len` alone keeps a panic branch
            // out of every read; `len` never exceeds the capacity.
            Bytes::Inline { len, buffer } => &buffer[..usize::from(*len).min(INLINE_CAPACITY)],
            Bytes::Heap(heap) => &heap.data,
        }
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        match self {
            Bytes::Inline { len, buffer } => &mut buffer[..usize::from(*len).min(INLINE_CAPACITY)],
            Bytes::Heap(heap) => &mut heap.data,
        }
    }

    // Inlined into every caller: `.=` appends through it on each round of a
    // loop, and as an out-of-line call it cost `Zend/bench.php`'s `strcat`
    // 4% more instructions.
    #[inline(always)]
    fn extend(&mut self, extra: &[u8]) {
        match self {
            Bytes::Inline { len, buffer } => {
                let old = usize::from(*len);
                let new = old + extra.len();
                if new <= INLINE_CAPACITY {
                    buffer[old..new].copy_from_slice(extra);
                    *len = new as u8;
                } else {
                    // Room to grow, so a `.=` loop does not reallocate on
                    // every step after leaving the inline buffer.
                    let capacity = new.max(2 * INLINE_CAPACITY);
                    let Ok(owner) = crate::memory::try_reserve(capacity) else {
                        return;
                    };
                    let mut data = Vec::new();
                    if data.try_reserve_exact(capacity).is_err() {
                        crate::memory::release_for(owner, capacity);
                        return;
                    }
                    data.extend_from_slice(&buffer[..old]);
                    data.extend_from_slice(extra);
                    let mut owner = owner;
                    if data.capacity() != capacity {
                        crate::memory::record_resize(&mut owner, capacity, data.capacity());
                    }
                    *self = Bytes::Heap(HeapBytes { data, owner });
                }
            }
            Bytes::Heap(heap) => {
                if extra.len() > heap.data.capacity() - heap.data.len() {
                    heap.extend_slow(extra);
                } else {
                    heap.data.extend_from_slice(extra);
                }
            }
        }
    }

    fn into_vec(self) -> Vec<u8> {
        match self {
            Bytes::Inline { .. } => self.as_slice().to_vec(),
            Bytes::Heap(heap) => heap.into_vec(),
        }
    }
}

impl PhpString {
    /// Stores short data inline and takes ownership of a longer buffer.
    pub fn from_compact_vec(bytes: Vec<u8>) -> Self {
        if bytes.len() <= INLINE_CAPACITY {
            Self::from(bytes.as_slice())
        } else {
            Self::from(bytes)
        }
    }

    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    fn from_bytes(bytes: Bytes) -> Self {
        PhpString(Rc::new(StringData {
            bytes,
            hash: Cell::new(0),
            text: Cell::new(None),
        }))
    }

    /// A string of `bytes` that the caller knows to be `text` already, such
    /// as a slice of an ASCII string at any place or of a UTF-8 string at
    /// character boundaries.
    pub fn with_text(bytes: &[u8], text: TextKind) -> Self {
        debug_assert!(match text {
            TextKind::Ascii => bytes.is_ascii(),
            TextKind::Utf8 => std::str::from_utf8(bytes).is_ok(),
            TextKind::Binary => true,
        });
        PhpString(Rc::new(StringData {
            bytes: Bytes::copied(bytes),
            hash: Cell::new(0),
            text: Cell::new(Some(text)),
        }))
    }

    /// Converts an ASCII string in a single backing buffer, inline when it
    /// fits. The caller has already checked that a letter changes case.
    pub fn from_ascii_case(bytes: &[u8], uppercase: bool) -> Self {
        debug_assert!(bytes.is_ascii());
        let mut bytes = Bytes::copied(bytes);
        let slice = match &mut bytes {
            Bytes::Inline { buffer, len } => &mut buffer[..usize::from(*len)],
            Bytes::Heap(heap) => heap.data.as_mut_slice(),
        };
        if uppercase {
            slice.make_ascii_uppercase();
        } else {
            slice.make_ascii_lowercase();
        }
        Self(Rc::new(StringData {
            bytes,
            hash: Cell::new(0),
            text: Cell::new(Some(TextKind::Ascii)),
        }))
    }

    /// A string of `length` bytes that `fill` writes, starting from zeros:
    /// the bytes go straight to where the string keeps them. `None` when the
    /// memory for it cannot be had.
    ///
    /// ```
    /// use phera_value::PhpString;
    ///
    /// let text = PhpString::filled(3, |bytes| bytes.copy_from_slice(b"abc"));
    /// assert_eq!(text.unwrap().as_bytes(), b"abc");
    /// ```
    #[inline]
    pub fn filled(length: usize, fill: impl FnOnce(&mut [u8])) -> Option<Self> {
        let bytes = if length <= INLINE_CAPACITY {
            let mut buffer = [0; INLINE_CAPACITY];
            fill(&mut buffer[..length]);
            Bytes::Inline {
                len: length as u8,
                buffer,
            }
        } else {
            let owner = crate::memory::try_reserve(length).ok()?;
            let mut data = Vec::new();
            if data.try_reserve_exact(length).is_err() {
                crate::memory::release_for(owner, length);
                return None;
            }
            data.resize(length, 0);
            fill(&mut data);
            let mut owner = owner;
            if data.capacity() != length {
                crate::memory::record_resize(&mut owner, length, data.capacity());
            }
            Bytes::Heap(HeapBytes { data, owner })
        };
        Some(Self::from_bytes(bytes))
    }

    /// `left` followed by `right`, in one allocation when they fit inline.
    #[inline]
    pub fn concat(left: &[u8], right: &[u8]) -> Self {
        Self::from_bytes(Bytes::joined(&[left, right]))
    }

    /// [`PhpString::concat`] for a string that is appended to next: a
    /// result too long to be inline gets room to grow.
    pub fn concat_growing(left: &[u8], right: &[u8]) -> Self {
        Self::from_bytes(Bytes::grown(left, right))
    }

    /// Appends bytes, cloning the backing buffer only when shared.
    pub fn push_bytes(&mut self, extra: &[u8]) {
        let Some(data) = Rc::get_mut(&mut self.0) else {
            // Shared: build the joined string at once instead of copying the
            // old bytes and then growing the copy.
            *self = Self::concat(self.as_bytes(), extra);
            return;
        };
        data.bytes.extend(extra);
        data.hash.set(0);
        // ASCII stays ASCII when ASCII is appended; anything else is found
        // again when asked.
        if data.text.get() != Some(TextKind::Ascii) || !extra.is_ascii() {
            data.text.set(None);
        }
    }

    /// Appends `more` for a concatenation that keeps its result in place,
    /// `$text = $text . $more` as string interpolation compiles: into the
    /// buffer itself when this handle owns it, otherwise into a copy. A
    /// result that fits stays inline, which costs no buffer of its own; a
    /// longer one gets room to grow, so that the appends after it need no
    /// new buffer.
    pub fn append_growing(&mut self, more: &[u8]) {
        let _ = self.try_append_growing(more);
    }

    /// Like [`Self::append_growing`], returning `false` when `memory_limit`
    /// prevented allocating the grown buffer.
    #[inline]
    pub fn try_append_growing(&mut self, more: &[u8]) -> bool {
        if let Some(data) = Rc::get_mut(&mut self.0) {
            data.text.set(None);
            data.hash.set(0);
            match &mut data.bytes {
                Bytes::Heap(heap) => {
                    if more.len() > heap.data.capacity() - heap.data.len() {
                        return heap.extend_slow(more);
                    }
                    heap.data.extend_from_slice(more);
                }
                Bytes::Inline { len, buffer } => {
                    let old = usize::from(*len).min(INLINE_CAPACITY);
                    let new = old.saturating_add(more.len());
                    if new <= INLINE_CAPACITY {
                        buffer[old..new].copy_from_slice(more);
                        *len = new as u8;
                    } else {
                        let capacity = new.saturating_mul(2).max(2 * INLINE_CAPACITY);
                        let Ok(owner) = crate::memory::try_reserve(capacity) else {
                            return false;
                        };
                        let mut vec = Vec::new();
                        if vec.try_reserve_exact(capacity).is_err() {
                            crate::memory::release_for(owner, capacity);
                            return false;
                        }
                        vec.extend_from_slice(&buffer[..old]);
                        vec.extend_from_slice(more);
                        let mut owner = owner;
                        if vec.capacity() != capacity {
                            crate::memory::record_resize(&mut owner, capacity, vec.capacity());
                        }
                        data.bytes = Bytes::Heap(HeapBytes { data: vec, owner });
                    }
                }
            }
            return true;
        }
        let grown = Bytes::grown(self.as_bytes(), more);
        if matches!(&grown, Bytes::Inline { len: 0, .. }) && !more.is_empty() {
            return false;
        }
        *self = Self::from_bytes(grown);
        true
    }

    /// Borrows mutable bytes only when this PHP string owns its buffer.
    /// A secure erase can preserve the bytes visible to other PHP values.
    pub fn as_unique_bytes_mut(&mut self) -> Option<&mut [u8]> {
        let data = Rc::get_mut(&mut self.0)?;
        data.text.set(None);
        data.hash.set(0);
        Some(data.bytes.as_mut_slice())
    }

    /// Mutate the bytes, preserving other PHP values that share this buffer.
    pub fn make_mut_bytes(&mut self) -> &mut [u8] {
        let data = Rc::make_mut(&mut self.0);
        data.text.set(None);
        data.hash.set(0);
        data.bytes.as_mut_slice()
    }

    /// The bytes as an owned buffer: moved out when this is the only
    /// handle on them, copied otherwise.
    pub fn into_bytes(self) -> Vec<u8> {
        match Rc::try_unwrap(self.0) {
            Ok(data) => data.bytes.into_vec(),
            Err(shared) => shared.bytes.as_slice().to_vec(),
        }
    }

    #[inline(always)]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.bytes.as_slice()
    }

    #[inline]
    pub(crate) fn array_hash(&self) -> u32 {
        let hash = self.0.hash.get();
        if hash != 0 {
            hash
        } else {
            self.cache_array_hash()
        }
    }

    #[cold]
    fn cache_array_hash(&self) -> u32 {
        let hash = hash_string_key(self.as_bytes());
        self.0.hash.set(hash);
        hash
    }

    #[inline]
    pub(crate) fn eq_interned(&self, other: &InternedStr) -> bool {
        let hash = self.0.hash.get();
        (hash == 0 || hash == other.array_hash()) && self.as_bytes() == other.as_bytes()
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.as_bytes().len()
    }

    /// Number of values sharing the backing storage, for `debug_zval_dump()`.
    pub fn storage_owners(&self) -> usize {
        Rc::strong_count(&self.0)
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.as_bytes().is_empty()
    }

    /// What the bytes are as text, scanned on the first call and remembered
    /// until the bytes change.
    #[inline]
    pub fn text(&self) -> TextKind {
        match self.0.text.get() {
            Some(kind) => kind,
            None => self.find_text(),
        }
    }

    /// What the bytes are as text if that is already known, without a scan.
    #[inline]
    pub fn known_text(&self) -> Option<TextKind> {
        self.0.text.get()
    }

    #[cold]
    fn find_text(&self) -> TextKind {
        let kind = TextKind::of(self.as_bytes());
        self.0.text.set(Some(kind));
        kind
    }

    pub fn to_string_lossy(&self) -> String {
        String::from_utf8_lossy(self.as_bytes()).into_owned()
    }
}

/// A string written piece by piece, such as the result of `implode()`.
///
/// The bytes go into the inline buffer of the string it becomes while they
/// fit, and move to a `Vec` when they no longer do, so a short result costs
/// the one allocation of its string and no buffer besides.
///
/// ```
/// use phera_value::StringBuilder;
///
/// let mut text = StringBuilder::new();
/// text.push(b"id-");
/// text.push_integer(42);
/// assert_eq!(text.finish().as_bytes(), b"id-42");
/// ```
pub struct StringBuilder {
    bytes: Bytes,
}

impl Default for StringBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl StringBuilder {
    pub const fn new() -> Self {
        StringBuilder {
            bytes: Bytes::EMPTY,
        }
    }

    /// A builder for a result of `length` bytes, known in advance: inline
    /// when it fits, otherwise a `Vec` of that size made at once. `None`
    /// when the memory for it cannot be had.
    pub fn for_length(length: usize) -> Option<Self> {
        if length <= INLINE_CAPACITY {
            return Some(Self::new());
        }
        let owner = crate::memory::try_reserve(length).ok()?;
        let mut data = Vec::new();
        if data.try_reserve_exact(length).is_err() {
            crate::memory::release_for(owner, length);
            return None;
        }
        let mut owner = owner;
        if data.capacity() != length {
            crate::memory::record_resize(&mut owner, length, data.capacity());
        }
        Some(StringBuilder {
            bytes: Bytes::Heap(HeapBytes { data, owner }),
        })
    }

    #[inline]
    pub fn push(&mut self, bytes: &[u8]) {
        self.bytes.extend(bytes);
    }

    /// Appends `number` in decimal, as `(string) $number` writes it.
    #[inline]
    pub fn push_integer(&mut self, number: i64) {
        let (digits, at) = crate::integer_text::integer_digits(number);
        self.push(&digits[at..]);
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.bytes.as_slice().len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub fn finish(self) -> PhpString {
        PhpString::from_bytes(self.bytes)
    }
}

impl From<&str> for PhpString {
    fn from(s: &str) -> Self {
        PhpString::from(s.as_bytes())
    }
}

impl From<String> for PhpString {
    fn from(s: String) -> Self {
        PhpString::from(s.into_bytes())
    }
}

impl From<Vec<u8>> for PhpString {
    /// The buffer is kept as it is, however short: copying a short one
    /// inline and freeing it measured slower than keeping it. Code that
    /// builds a short string should build it with [`PhpString::concat`] or
    /// from a slice instead.
    fn from(bytes: Vec<u8>) -> Self {
        Self::from_bytes(Bytes::Heap(HeapBytes::from_vec(bytes)))
    }
}

impl From<&[u8]> for PhpString {
    fn from(bytes: &[u8]) -> Self {
        Self::from_bytes(Bytes::copied(bytes))
    }
}

impl PartialEq for PhpString {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        if Rc::ptr_eq(&self.0, &other.0) {
            return true;
        }
        let a = self.0.hash.get();
        let b = other.0.hash.get();
        (a == b || a == 0 || b == 0) && self.as_bytes() == other.as_bytes()
    }
}

impl Eq for PhpString {}

impl std::borrow::Borrow<[u8]> for PhpString {
    fn borrow(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl Ord for PhpString {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_bytes().cmp(other.as_bytes())
    }
}

impl PartialOrd for PhpString {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::hash::Hash for PhpString {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_bytes().hash(state);
    }
}

impl std::ops::Deref for PhpString {
    type Target = [u8];
    #[inline(always)]
    fn deref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl fmt::Debug for PhpString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.to_string_lossy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_inline(text: &PhpString) -> bool {
        matches!(text.0.bytes, Bytes::Inline { .. })
    }

    #[test]
    fn append_growing_stays_inline_while_it_fits() {
        let mut text = PhpString::from(b"ab".as_slice());
        let hash = text.array_hash();
        text.append_growing(b"cd");
        assert_eq!(text.as_bytes(), b"abcd");
        assert!(is_inline(&text));
        assert_ne!(text.array_hash(), hash);
        // A copy that shares the buffer keeps its bytes.
        let shared = text.clone();
        text.append_growing(b"ef");
        assert_eq!(shared.as_bytes(), b"abcd");
        assert_eq!(text.as_bytes(), b"abcdef");
        assert!(is_inline(&text));
        // Past the inline capacity: a buffer with room to grow.
        let long = [b'x'; INLINE_CAPACITY];
        text.append_growing(&long);
        assert_eq!(text.len(), 6 + INLINE_CAPACITY);
        let Bytes::Heap(buffer) = &text.0.bytes else {
            panic!("expected a heap buffer");
        };
        assert!(buffer.data.capacity() >= 2 * (6 + INLINE_CAPACITY));
        let grown = PhpString::concat_growing(&long, b"yz");
        assert_eq!(grown.len(), INLINE_CAPACITY + 2);
        assert!(!is_inline(&grown));
        assert!(is_inline(&PhpString::concat_growing(b"a", b"b")));
    }

    #[test]
    fn copy_on_write() {
        let a = PhpString::from("hello");
        let mut b = a.clone();
        b.push_bytes(b" world");
        assert_eq!(&*a, b"hello");
        assert_eq!(&*b, b"hello world");
    }

    #[test]
    fn append_amortised() {
        let mut s = PhpString::new();
        for i in 0..10_000u32 {
            s.push_bytes(i.to_string().as_bytes());
        }
        assert_eq!(s.len(), 38890);
    }

    fn pattern(len: usize) -> Vec<u8> {
        (0..len).map(|i| (i * 7 % 251) as u8).collect()
    }

    #[test]
    fn every_length_round_trips_through_each_constructor() {
        for len in [0, 1, 16, 24, 31, 32, 33, 37, 38, 39, 64, 1024] {
            let bytes = pattern(len);
            let from_slice = PhpString::from(bytes.as_slice());
            let from_vec = PhpString::from(bytes.clone());
            assert_eq!(from_slice.as_bytes(), bytes.as_slice(), "slice {len}");
            assert_eq!(from_vec.as_bytes(), bytes.as_slice(), "vec {len}");
            assert_eq!(from_slice, from_vec);
            assert_eq!(from_vec.into_bytes(), bytes);
            let (left, right) = bytes.split_at(len / 3);
            assert_eq!(PhpString::concat(left, right).as_bytes(), bytes.as_slice());
        }
    }

    #[test]
    fn growing_past_the_inline_buffer_keeps_every_byte() {
        let target = pattern(1024);
        for step in [1, 5, 13, 38, 39, 100] {
            let mut grown = PhpString::new();
            let mut snapshots = Vec::new();
            for chunk in target.chunks(step) {
                snapshots.push((grown.clone(), grown.len()));
                grown.push_bytes(chunk);
            }
            assert_eq!(grown.as_bytes(), target.as_slice(), "step {step}");
            // Every earlier copy kept the bytes it had: copy on write.
            for (copy, len) in snapshots {
                assert_eq!(copy.as_bytes(), &target[..len]);
            }
        }
    }

    #[test]
    fn writing_through_a_shared_copy_leaves_the_other_alone() {
        for len in [1, 38, 39, 64] {
            let original = PhpString::from(pattern(len));
            let mut changed = original.clone();
            assert_eq!(original.storage_owners(), 2);
            assert!(changed.as_unique_bytes_mut().is_none());
            changed.make_mut_bytes()[0] = 0xFF;
            assert_eq!(original.as_bytes(), pattern(len).as_slice());
            assert_eq!(changed.as_bytes()[0], 0xFF);
            assert_eq!(original.storage_owners(), 1);
            assert_eq!(changed.storage_owners(), 1);
        }
    }

    #[test]
    fn hashes_like_the_bytes() {
        use std::hash::{BuildHasher, BuildHasherDefault};
        type Hasher = BuildHasherDefault<std::collections::hash_map::DefaultHasher>;
        for len in [0, 5, 38, 39, 200] {
            let bytes = pattern(len);
            assert_eq!(
                Hasher::default().hash_one(PhpString::from(bytes.as_slice())),
                Hasher::default().hash_one(bytes.as_slice())
            );
        }
    }

    #[test]
    fn hash_cache_preserves_the_allocation_and_inline_capacity() {
        assert_eq!(std::mem::size_of::<StringData>(), 48);
        assert_eq!(
            std::mem::size_of::<StringData>() + 2 * size_of::<usize>(),
            64
        );
        assert!(matches!(Bytes::copied(&[0; 38]), Bytes::Inline { .. }));
        assert!(matches!(Bytes::copied(&[0; 39]), Bytes::Heap(_)));
    }

    #[test]
    fn array_hash_is_shared_and_matches_interned_and_borrowed_keys() {
        for len in [0, 1, 5, 38, 39, 200] {
            let bytes = pattern(len);
            let inline_or_heap = PhpString::from(bytes.as_slice());
            let heap = PhpString::from(bytes.clone());
            let interned = InternedStr::try_intern(&bytes).unwrap();
            let shared = inline_or_heap.clone();
            assert_eq!(shared.0.hash.get(), 0);
            let hash = inline_or_heap.array_hash();
            assert_ne!(hash, 0);
            assert_eq!(shared.0.hash.get(), hash);
            assert_eq!(hash, heap.array_hash());
            assert_eq!(hash, interned.array_hash());
            assert_eq!(hash, hash_string_key(&bytes));
            assert_eq!(inline_or_heap, heap);
            assert!(heap.eq_interned(interned));
        }
        assert_eq!(crate::array::string_index_hash(0), 1);
        assert_eq!(crate::array::string_index_hash(u64::from(u32::MAX)), 1);
    }

    #[test]
    fn equality_uses_cached_hashes_without_requiring_them() {
        let a = PhpString::from("first");
        let b = PhpString::from("first");
        let other = InternedStr::try_intern(b"other").unwrap();
        assert_eq!(a, b);
        assert!(!b.eq_interned(other));
        assert_eq!(a.0.hash.get(), 0);
        assert_eq!(b.0.hash.get(), 0);

        let hash = a.array_hash();
        assert_eq!(a, b);
        assert_eq!(b.0.hash.get(), 0);
        let collision = PhpString::from("other");
        collision.0.hash.set(hash);
        assert_ne!(a, collision);
        assert!(!collision.eq_interned(InternedStr::try_intern(b"first").unwrap()));
    }

    #[test]
    fn every_byte_mutator_invalidates_only_the_changed_strings_hash() {
        let mutations: [fn(&mut PhpString); 3] = [
            |s| s.push_bytes(b"suffix"),
            |s| s.append_growing(b"x"),
            |s| s.make_mut_bytes()[0] = 0xff,
        ];
        for len in [1, 38, 39, 200] {
            let bytes = pattern(len);
            for mutate in mutations {
                for shared in [false, true] {
                    let mut string = PhpString::from(bytes.as_slice());
                    let before = string.array_hash();
                    let alias = shared.then(|| string.clone());
                    mutate(&mut string);
                    assert_eq!(string.0.hash.get(), 0);
                    assert_ne!(string.as_bytes(), bytes);
                    assert_eq!(string.array_hash(), hash_string_key(string.as_bytes()));
                    if let Some(alias) = alias {
                        assert_eq!(alias.as_bytes(), bytes);
                        assert_eq!(alias.0.hash.get(), before);
                    }
                }
            }

            let mut string = PhpString::from(bytes.as_slice());
            let before = string.array_hash();
            let shared = string.clone();
            assert!(string.as_unique_bytes_mut().is_none());
            assert_eq!(string.0.hash.get(), before);
            drop(shared);
            string.as_unique_bytes_mut().unwrap()[0] = 0xff;
            assert_eq!(string.0.hash.get(), 0);
            assert_eq!(string.array_hash(), hash_string_key(string.as_bytes()));
        }
    }

    #[test]
    fn text_kind_is_found_once_and_forgotten_on_change() {
        let mut s = PhpString::from("hello");
        assert_eq!(s.text(), TextKind::Ascii);
        s.push_bytes(b" world");
        assert_eq!(s.text(), TextKind::Ascii);
        s.push_bytes("é".as_bytes());
        assert_eq!(s.text(), TextKind::Utf8);
        s.push_bytes(b"\xFF");
        assert_eq!(s.text(), TextKind::Binary);

        let mut t = PhpString::from("abc");
        assert_eq!(t.text(), TextKind::Ascii);
        t.make_mut_bytes()[0] = 0xFF;
        assert_eq!(t.text(), TextKind::Binary);
        t.make_mut_bytes()[0] = b'a';
        assert_eq!(t.text(), TextKind::Ascii);

        let mut u = PhpString::from("abc");
        assert_eq!(u.text(), TextKind::Ascii);
        u.as_unique_bytes_mut().unwrap()[1] = 0xC3;
        assert_eq!(u.text(), TextKind::Binary);

        // A shared copy keeps its own answer when the other one changes.
        let shared = PhpString::from("plain");
        assert_eq!(shared.text(), TextKind::Ascii);
        let mut other = shared.clone();
        other.push_bytes(b"\x80");
        assert_eq!(shared.text(), TextKind::Ascii);
        assert_eq!(other.text(), TextKind::Binary);
    }
}
