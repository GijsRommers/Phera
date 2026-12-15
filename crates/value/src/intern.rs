//! Immortal deduplicated PHP strings with pre-computed array hash and
//! numeric-key classification.
//!
//! Compile-time literals, file names, class/method/property/constant names,
//! and constant array keys are interned once per process (up to a fixed memory
//! cap, matching Zend's `opcache.interned_strings_buffer`). Because every
//! `&'static InternedStr` comes from the single deduplicating table, pointer
//! equality (`std::ptr::eq`) is exact byte equality, cloning and dropping
//! `Value::InternedStr` and `ArrayKey::Interned` do no reference counting, and
//! array lookups reuse the pre-computed hash and numeric-key classification.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::{Mutex, OnceLock};

use hashbrown::HashTable;

use crate::array::{ArrayKey, hash_str_bytes, numeric_string_key, string_index_hash};
use crate::string::{PhpString, TextKind};
use crate::value::Value;

/// Maximum number of unique strings held in the process-wide interner.
const MAX_INTERNED_STRINGS: usize = 131_072;
/// Maximum total byte payload held in the process-wide interner (16 MiB).
const MAX_INTERNED_BYTES: usize = 16 * 1024 * 1024;
/// Maximum length of a single string eligible for interning.
const MAX_SINGLE_INTERN_LEN: usize = 4_096;

/// Lock-free O(1) lookup table backing [`InternId::resolve`].
/// 129 chunks * 1024 slots = 132,096 slots, comfortably covering
/// `MAX_INTERNED_STRINGS` plus the 257 canonical empty/single-byte strings.
const CHUNK_SHIFT: usize = 10;
const CHUNK_SIZE: usize = 1 << CHUNK_SHIFT;
const CHUNK_MASK: usize = CHUNK_SIZE - 1;
const NUM_CHUNKS: usize = (MAX_INTERNED_STRINGS + 257).div_ceil(CHUNK_SIZE);

type InternChunk = Box<[OnceLock<&'static InternedStr>; CHUNK_SIZE]>;
static INTERNED_SLOTS: [OnceLock<InternChunk>; NUM_CHUNKS] =
    [const { OnceLock::new() }; NUM_CHUNKS];

/// Dense process-wide identifier for an [`InternedStr`].
///
/// Fits in 32 bits so NaN-boxed `VmVal` can reference interned strings with
/// zero refcounting and O(1) equality (`id_a == id_b`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InternId(pub u32);

impl InternId {
    /// Identifier of the canonical empty interned string `""`.
    pub const EMPTY: Self = Self(0);

    #[inline(always)]
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// Resolves this dense identifier back to its canonical `&'static InternedStr`
    /// in O(1) without locking.
    #[inline(always)]
    pub fn resolve(self) -> &'static InternedStr {
        let idx = self.0 as usize;
        let chunk = INTERNED_SLOTS[idx >> CHUNK_SHIFT]
            .get()
            .expect("invalid InternId chunk");
        chunk[idx & CHUNK_MASK]
            .get()
            .expect("invalid InternId slot")
    }

    /// Checked version of [`Self::resolve`].
    #[inline]
    pub fn try_resolve(self) -> Option<&'static InternedStr> {
        let idx = self.0 as usize;
        let chunk = INTERNED_SLOTS.get(idx >> CHUNK_SHIFT)?.get()?;
        chunk[idx & CHUNK_MASK].get().copied()
    }
}

/// An immutable, deduplicated PHP byte string with pre-computed metadata.
pub struct InternedStr {
    hash: u64,
    numeric: i64,
    bytes: &'static [u8],
    id: InternId,
    is_numeric: bool,
    truthy: bool,
    text: TextKind,
}

impl InternedStr {
    /// Interns `bytes` in the process-wide table, returning a canonical
    /// `&'static InternedStr`, or `None` if `bytes` is too long or the table
    /// cap has been reached.
    #[inline]
    pub fn try_intern(bytes: &[u8]) -> Option<&'static InternedStr> {
        match bytes {
            [] => return Some(Self::empty()),
            [byte] => return Some(Self::byte(*byte)),
            _ => {}
        }
        if bytes.len() > MAX_SINGLE_INTERN_LEN {
            return None;
        }
        intern_non_empty(bytes)
    }

    /// The interned string with these bytes if there is one, never adding
    /// one: for bytes that may come from a request (a dynamic property
    /// name), which must not fill the process table. Looks in this
    /// thread's table, then in the process table if its lock is free at
    /// once (a busy lock answers `None`, which costs only a missed
    /// shortcut).
    #[inline]
    pub fn find(bytes: &[u8]) -> Option<&'static InternedStr> {
        match bytes {
            [] => return Some(Self::empty()),
            [byte] => return Some(Self::byte(*byte)),
            _ => {}
        }
        if bytes.len() > MAX_SINGLE_INTERN_LEN {
            return None;
        }
        let hash = hash_str_bytes(bytes);
        SEEN.with_borrow_mut(|seen| {
            if let Some(&existing) = seen.find(hash, |entry| entry.bytes == bytes) {
                return Some(existing);
            }
            let found = find_shared(hash, bytes)?;
            seen.insert_unique(hash, found, |entry| entry.hash);
            Some(found)
        })
    }

    /// The canonical empty interned string, available without locking.
    #[inline]
    pub fn empty() -> &'static InternedStr {
        static EMPTY: OnceLock<&'static InternedStr> = OnceLock::new();
        EMPTY.get_or_init(|| {
            let table = interner().lock().expect("interner poisoned");
            debug_assert!(!table.entries.is_empty());
            InternId::EMPTY.resolve()
        })
    }

    /// The canonical one-byte string for `byte`, from a table filled once:
    /// an index, no hashing and no lock.
    #[inline]
    pub fn byte(byte: u8) -> &'static InternedStr {
        static BYTES: OnceLock<[&'static InternedStr; 256]> = OnceLock::new();
        BYTES.get_or_init(|| {
            let mut table = interner().lock().expect("interner poisoned");
            std::array::from_fn(|index| {
                let bytes = [index as u8];
                let hash = hash_str_bytes(&bytes);
                match table.entries.find(hash, |entry| entry.bytes == bytes) {
                    Some(&existing) => existing,
                    None => table.intern_unchecked(hash, &bytes),
                }
            })
        })[usize::from(byte)]
    }

    #[inline(always)]
    pub fn id(&self) -> InternId {
        self.id
    }

    #[inline(always)]
    pub fn as_bytes(&self) -> &'static [u8] {
        self.bytes
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Pre-computed hash under the process-wide array hash seed.
    #[inline(always)]
    pub(crate) fn array_hash(&self) -> u32 {
        string_index_hash(self.hash)
    }

    /// Canonical PHP decimal integer key if this string normalises to one.
    #[inline(always)]
    pub fn numeric_key(&self) -> Option<i64> {
        self.is_numeric.then_some(self.numeric)
    }

    /// What the bytes are as text, found when the string was interned.
    #[inline(always)]
    pub fn text(&self) -> TextKind {
        self.text
    }

    /// Pre-computed PHP truthiness (`!(empty || "0")`).
    #[inline(always)]
    pub fn is_truthy(&self) -> bool {
        self.truthy
    }

    /// Normalises this string into a PHP array key with no digit scan or
    /// allocation.
    #[inline(always)]
    pub fn to_array_key(&'static self) -> ArrayKey {
        if self.is_numeric {
            ArrayKey::Int(self.numeric)
        } else {
            ArrayKey::Interned(self)
        }
    }

    /// Materialises an owned `PhpString` with the same bytes (only for callers
    /// that require a mutable/owned `PhpString`).
    pub fn to_php_string(&self) -> PhpString {
        PhpString::from(self.bytes)
    }

    pub fn to_string_lossy(&self) -> String {
        String::from_utf8_lossy(self.bytes).into_owned()
    }
}

impl PartialEq for InternedStr {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for InternedStr {}

impl PartialOrd for InternedStr {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for InternedStr {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        if std::ptr::eq(self, other) {
            Ordering::Equal
        } else {
            self.bytes.cmp(other.bytes)
        }
    }
}

impl Hash for InternedStr {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl AsRef<[u8]> for InternedStr {
    #[inline(always)]
    fn as_ref(&self) -> &[u8] {
        self.bytes
    }
}

impl Deref for InternedStr {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &[u8] {
        self.bytes
    }
}

impl fmt::Debug for InternedStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", String::from_utf8_lossy(self.bytes))
    }
}

impl fmt::Display for InternedStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&String::from_utf8_lossy(self.bytes))
    }
}

/// Borrowed view of either an interned or dynamic PHP string.
#[derive(Clone, Copy)]
pub enum StrRef<'a> {
    Interned(&'static InternedStr),
    Dynamic(&'a PhpString),
}

impl<'a> StrRef<'a> {
    #[inline(always)]
    pub fn as_bytes(self) -> &'a [u8] {
        match self {
            Self::Interned(s) => s.as_bytes(),
            Self::Dynamic(s) => s.as_bytes(),
        }
    }

    #[inline(always)]
    pub fn len(self) -> usize {
        self.as_bytes().len()
    }

    #[inline(always)]
    pub fn is_empty(self) -> bool {
        self.as_bytes().is_empty()
    }

    pub fn to_string_lossy(self) -> String {
        String::from_utf8_lossy(self.as_bytes()).into_owned()
    }

    /// What the bytes are as text, remembered by both kinds of string.
    #[inline]
    pub fn text(self) -> TextKind {
        match self {
            Self::Interned(s) => s.text(),
            Self::Dynamic(s) => s.text(),
        }
    }

    /// What the bytes are as text if that is known without a scan: always
    /// for an interned string, once asked for a dynamic one.
    #[inline]
    pub fn known_text(self) -> Option<TextKind> {
        match self {
            Self::Interned(s) => Some(s.text()),
            Self::Dynamic(s) => s.known_text(),
        }
    }

    pub fn to_php_string(self) -> PhpString {
        match self {
            Self::Interned(s) => s.to_php_string(),
            Self::Dynamic(s) => s.clone(),
        }
    }

    #[inline]
    pub fn to_value(self) -> Value {
        match self {
            Self::Interned(s) => Value::InternedStr(s),
            Self::Dynamic(s) => Value::String(s.clone()),
        }
    }

    #[inline]
    pub fn to_array_key(self) -> ArrayKey {
        match self {
            Self::Interned(s) => s.to_array_key(),
            Self::Dynamic(s) => ArrayKey::from_string(s.clone()),
        }
    }
}

impl Deref for StrRef<'_> {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl AsRef<[u8]> for StrRef<'_> {
    #[inline(always)]
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl PartialEq for StrRef<'_> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        match (*self, *other) {
            (Self::Interned(a), Self::Interned(b)) => std::ptr::eq(a, b),
            (Self::Dynamic(a), Self::Dynamic(b)) => a == b,
            (Self::Interned(a), Self::Dynamic(b)) | (Self::Dynamic(b), Self::Interned(a)) => {
                b.eq_interned(a)
            }
        }
    }
}

impl Eq for StrRef<'_> {}

impl PartialEq<&[u8]> for StrRef<'_> {
    #[inline]
    fn eq(&self, other: &&[u8]) -> bool {
        self.as_bytes() == *other
    }
}

impl PartialEq<[u8]> for StrRef<'_> {
    #[inline]
    fn eq(&self, other: &[u8]) -> bool {
        self.as_bytes() == other
    }
}

impl PartialEq<&str> for StrRef<'_> {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl PartialOrd for StrRef<'_> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for StrRef<'_> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        match (*self, *other) {
            (Self::Interned(a), Self::Interned(b)) if std::ptr::eq(a, b) => Ordering::Equal,
            (a, b) => a.as_bytes().cmp(b.as_bytes()),
        }
    }
}

impl fmt::Debug for StrRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", String::from_utf8_lossy(self.as_bytes()))
    }
}

impl fmt::Display for StrRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&String::from_utf8_lossy(self.as_bytes()))
    }
}

struct InternTable {
    entries: HashTable<&'static InternedStr>,
    total_bytes: usize,
    next_id: u32,
}

impl InternTable {
    fn new() -> Self {
        let mut table = Self {
            entries: HashTable::with_capacity(4_096),
            total_bytes: 0,
            next_id: 0,
        };
        // Reserve InternId(0) for the canonical empty string.
        let empty = table.intern_unchecked(hash_str_bytes(b""), b"");
        debug_assert_eq!(empty.id(), InternId::EMPTY);
        table
    }

    /// Adds `bytes`, which hash to `hash` and are not in the table yet.
    fn intern_unchecked(&mut self, hash: u64, bytes: &[u8]) -> &'static InternedStr {
        let leaked_bytes: &'static [u8] = if bytes.is_empty() {
            b""
        } else {
            Box::leak(bytes.to_vec().into_boxed_slice())
        };
        let numeric = numeric_string_key(leaked_bytes);
        let truthy = !(leaked_bytes.is_empty() || leaked_bytes == b"0");
        let id = InternId(self.next_id);
        self.next_id += 1;
        let entry: &'static InternedStr = Box::leak(Box::new(InternedStr {
            hash,
            numeric: numeric.unwrap_or(0),
            bytes: leaked_bytes,
            id,
            is_numeric: numeric.is_some(),
            truthy,
            text: TextKind::of(leaked_bytes),
        }));
        let idx = id.0 as usize;
        let chunk = INTERNED_SLOTS[idx >> CHUNK_SHIFT]
            .get_or_init(|| Box::new(std::array::from_fn(|_| OnceLock::new())));
        let _ = chunk[idx & CHUNK_MASK].set(entry);
        self.total_bytes += leaked_bytes.len();
        self.entries.insert_unique(hash, entry, |other| other.hash);
        entry
    }
}

fn interner() -> &'static Mutex<InternTable> {
    static TABLE: OnceLock<Mutex<InternTable>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(InternTable::new()))
}

thread_local! {
    /// The strings this thread has interned or found so far, as pointers
    /// into the process table. Entries are immortal and never change, so a
    /// thread that interns a name it saw before (a PDO column of the next
    /// query, a unit's literals in the next request) finds it here without
    /// taking the process lock that every worker thread shares.
    static SEEN: RefCell<HashTable<&'static InternedStr>> =
        RefCell::new(HashTable::with_capacity(1_024));
}

fn intern_non_empty(bytes: &[u8]) -> Option<&'static InternedStr> {
    let hash = hash_str_bytes(bytes);
    SEEN.with_borrow_mut(|seen| {
        if let Some(&existing) = seen.find(hash, |entry| entry.bytes == bytes) {
            return Some(existing);
        }
        let interned = intern_shared(hash, bytes)?;
        seen.insert_unique(hash, interned, |entry| entry.hash);
        Some(interned)
    })
}

/// Finds or adds `bytes` in the process table, under its lock.
#[cold]
#[inline(never)]
fn intern_shared(hash: u64, bytes: &[u8]) -> Option<&'static InternedStr> {
    let mut table = interner().lock().expect("interner poisoned");
    if let Some(&existing) = table.entries.find(hash, |entry| entry.bytes == bytes) {
        return Some(existing);
    }
    if table.entries.len() >= MAX_INTERNED_STRINGS
        || table.total_bytes.saturating_add(bytes.len()) > MAX_INTERNED_BYTES
    {
        return None;
    }
    Some(table.intern_unchecked(hash, bytes))
}

/// Finds `bytes` in the process table without adding them, if its lock
/// is free.
#[cold]
#[inline(never)]
fn find_shared(hash: u64, bytes: &[u8]) -> Option<&'static InternedStr> {
    let table = interner().try_lock().ok()?;
    table
        .entries
        .find(hash, |entry| entry.bytes == bytes)
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finding_never_interns() {
        let made = InternedStr::try_intern(b"finding_never_interns_present").unwrap();
        let found = InternedStr::find(b"finding_never_interns_present").unwrap();
        assert!(std::ptr::eq(made, found));
        assert!(InternedStr::find(b"finding_never_interns_absent").is_none());
        assert!(InternedStr::find(b"finding_never_interns_absent").is_none());
    }

    #[test]
    fn interning_deduplicates_and_classifies_numeric_keys() {
        let a = InternedStr::try_intern(b"status").unwrap();
        let b = InternedStr::try_intern(b"status").unwrap();
        assert!(std::ptr::eq(a, b));
        assert_eq!(a, b);
        assert_eq!(a.numeric_key(), None);
        assert!(a.is_truthy());

        let zero = InternedStr::try_intern(b"0").unwrap();
        assert_eq!(zero.numeric_key(), Some(0));
        assert!(!zero.is_truthy());
        assert_eq!(zero.to_array_key(), ArrayKey::Int(0));

        let leading = InternedStr::try_intern(b"05").unwrap();
        assert_eq!(leading.numeric_key(), None);
        assert!(leading.is_truthy());
        assert_eq!(leading.to_array_key(), ArrayKey::Interned(leading));

        let empty = InternedStr::try_intern(b"").unwrap();
        assert!(std::ptr::eq(empty, InternedStr::empty()));
        assert!(!empty.is_truthy());
    }

    #[test]
    fn one_byte_strings_are_the_canonical_interned_ones() {
        // Interned before the byte table exists, then found by it.
        let early = InternedStr::try_intern(b"Q").unwrap();
        for byte in 0..=255u8 {
            let fast = InternedStr::byte(byte);
            assert_eq!(fast.as_bytes(), &[byte]);
            assert!(std::ptr::eq(
                fast,
                InternedStr::try_intern(&[byte]).unwrap()
            ));
            assert_eq!(fast.text(), TextKind::of(&[byte]));
        }
        assert!(std::ptr::eq(early, InternedStr::byte(b'Q')));
        assert_eq!(InternedStr::byte(b'7').to_array_key(), ArrayKey::Int(7));
        assert_eq!(
            InternedStr::byte(b'a').to_array_key(),
            ArrayKey::from_string(PhpString::from("a"))
        );
        assert!(!InternedStr::byte(b'0').is_truthy());
        assert!(InternedStr::byte(b'1').is_truthy());
        assert_eq!(InternedStr::byte(0xFF).text(), TextKind::Binary);
        let other_thread =
            std::thread::spawn(|| InternedStr::byte(b'z') as *const InternedStr as usize)
                .join()
                .unwrap();
        assert_eq!(other_thread, InternedStr::byte(b'z') as *const _ as usize);
    }

    #[test]
    fn threads_share_one_canonical_string_through_their_own_tables() {
        let here = InternedStr::try_intern(b"phera_intern_two_threads").unwrap();
        let there = std::thread::spawn(|| {
            let first = InternedStr::try_intern(b"phera_intern_two_threads").unwrap();
            let again = InternedStr::try_intern(b"phera_intern_two_threads").unwrap();
            assert!(std::ptr::eq(first, again));
            first as *const InternedStr as usize
        })
        .join()
        .unwrap();
        assert_eq!(here as *const InternedStr as usize, there);
        let only_there = std::thread::spawn(|| {
            InternedStr::try_intern(b"phera_intern_made_elsewhere").unwrap() as *const InternedStr
                as usize
        })
        .join()
        .unwrap();
        let seen_here = InternedStr::try_intern(b"phera_intern_made_elsewhere").unwrap();
        assert_eq!(seen_here as *const InternedStr as usize, only_there);
    }

    #[test]
    fn intern_ids_round_trip_and_deduplicate() {
        let empty = InternedStr::empty();
        assert_eq!(empty.id(), InternId::EMPTY);
        assert!(std::ptr::eq(InternId::EMPTY.resolve(), empty));

        let a = InternedStr::try_intern(b"phera_intern_id_alpha").unwrap();
        let b = InternedStr::try_intern(b"phera_intern_id_alpha").unwrap();
        let c = InternedStr::try_intern(b"phera_intern_id_beta").unwrap();
        assert_eq!(a.id(), b.id());
        assert_ne!(a.id(), c.id());
        assert!(std::ptr::eq(a.id().resolve(), a));
        assert!(std::ptr::eq(c.id().resolve(), c));
        assert_eq!(InternId::try_resolve(a.id()), Some(a));

        for byte in 0..=255u8 {
            let s = InternedStr::byte(byte);
            assert!(std::ptr::eq(s.id().resolve(), s));
        }
    }
}
