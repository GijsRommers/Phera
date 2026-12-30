//! Single-threaded PHP value storage. See SAFETY.md for the invariants.
//!
//! The owning crate implements [Family] with its own payload types. An
//! allocation carries the same tag throughout its lifetime, even after the
//! last strong owner leaves and only [WeakWord]s remain.
//!
//! ```
//! use phera_value_repr::{Family, TaggedWord};
//! fn copy_array<F: Family>(items: F::Array) -> TaggedWord<F> {
//!     let array = TaggedWord::new(TaggedWord::<F>::ARRAY, items);
//!     let copy = array.duplicate();
//!     assert!(array.ptr_eq(&copy));
//!     copy
//! }
//! ```
//!
//! The safe interface cannot turn an object tag into an array projection.
//!
//! ```compile_fail
//! use phera_value_repr::{Family, Kind, TaggedWord};
//! fn confuse<F: Family>() -> Kind<F, F::Array> {
//!     TaggedWord::<F>::OBJECT
//! }
//! ```
//!
//! A caller cannot supply a pointer or a discriminant.
//!
//! ```compile_fail
//! use phera_value_repr::{Family, Tag, TaggedWord};
//! fn forge<F: Family>() -> TaggedWord<F> {
//!     TaggedWord::word(Tag::Array, std::ptr::null_mut())
//! }
//! ```
//!
//! Even a family with thread-safe payloads cannot move a count to a worker.
//!
//! ```compile_fail
//! use phera_value_repr::{Family, TaggedWord};
//! fn cross_thread<F: Family + Send>(v: TaggedWord<F>) {
//!     std::thread::spawn(move || drop(v));
//! }
//! ```
#![deny(unsafe_op_in_unsafe_fn)]
#![forbid(missing_docs)]

#[cfg(not(target_pointer_width = "64"))]
compile_error!("phera-value-repr requires 64-bit pointers");

mod shared;
pub use shared::{Payload, Shared, Weak};

use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::{self, MaybeUninit, offset_of};
use std::ptr::{self, NonNull};

/// The payload types of one runtime. No user-supplied code implements
/// allocation, projection, counting, or destruction of the backing storage.
pub trait Family: 'static {
    /// An immortal string record, addressed by a thin pointer.
    type Interned: 'static;
    /// The contents of a dynamic string.
    type String: 'static;
    /// Array storage.
    type Array: 'static;
    /// A shared object.
    type Object: 'static;
    /// A resource handle.
    type Resource: 'static;
    /// A PHP reference cell.
    type Reference: 'static;
}

/// Stable word discriminants. Readable by generated code, never accepted
/// from the caller to construct a value.
#[repr(u64)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tag {
    /// No payload.
    Null = 0,
    /// Zero or one.
    Boolean = 1,
    /// Signed 64-bit integer.
    Int = 2,
    /// IEEE 754 bits.
    Double = 3,
    /// Non-owning pointer to a static record.
    InternedStr = 4,
    /// Owned string.
    String = 5,
    /// PHP array.
    Array = 6,
    /// PHP object.
    Object = 7,
    /// PHP resource.
    Resource = 8,
    /// PHP reference.
    Reference = 9,
}

/// An unsigned tag at or above this value owns one strong count.
pub const FIRST_RC: u64 = Tag::String as u64;

type Invariant<T> = PhantomData<fn(T) -> T>;

/// A typed tag. Its only constructors are the five constants on [TaggedWord].
/// Invariance prevents a change of family or payload by lifetime subtyping.
pub struct Kind<F, T>(Tag, Invariant<(F, T)>);

impl<F, T> Copy for Kind<F, T> {}
impl<F, T> Clone for Kind<F, T> {
    fn clone(&self) -> Self {
        *self
    }
}

#[repr(C)]
struct Header {
    strong: Cell<u32>,
    kind: u32,
    weak: Cell<u32>, // Includes one implicit weak through payload destruction.
}

#[repr(C)]
struct Allocation<T> {
    header: Header,
    value: MaybeUninit<T>,
}

/// One owning value. The private pointer also stores immediate bits without
/// provenance. It makes both strong and weak handles !Send and !Sync.
#[repr(C)]
pub struct TaggedWord<F: Family> {
    tag: Tag,
    data: *mut Header,
    family: Invariant<F>,
}

/// A non-owning observer of a counted value. It keeps the allocation and
/// its identity alive, even after the payload has gone.
pub struct WeakWord<F: Family> {
    tag: Tag,
    data: *mut Header,
    family: Invariant<F>,
}

/// Byte offset of the tag within a live word.
pub const TAG_OFFSET: usize = 0;
/// Byte offset of the immediate bits or header pointer within a live word.
pub const DATA_OFFSET: usize = 8;
/// Byte offset of the strong count from the allocation base.
pub const STRONG_OFFSET: usize = offset_of!(Header, strong);
/// Byte offset of the immutable kind word from the allocation base.
pub const KIND_OFFSET: usize = offset_of!(Header, kind);
/// Byte offset of the weak count from the allocation base.
pub const WEAK_OFFSET: usize = offset_of!(Header, weak);
/// Number of bytes before payload alignment padding.
pub const HEADER_SIZE: usize = size_of::<Header>();

const _: () = {
    assert!(HEADER_SIZE == 12);
    assert!(STRONG_OFFSET == 0 && KIND_OFFSET == 4 && WEAK_OFFSET == 8);
    assert!(offset_of!(Allocation<u64>, header) == 0);
};

#[inline(always)]
fn retain(count: &Cell<u32>) {
    let next = count.get().wrapping_add(1);
    if next == 0 {
        std::process::abort();
    }
    count.set(next);
}

impl<F: Family> TaggedWord<F> {
    /// Dynamic string type.
    pub const STRING: Kind<F, F::String> = Kind(Tag::String, PhantomData);
    /// Array type.
    pub const ARRAY: Kind<F, F::Array> = Kind(Tag::Array, PhantomData);
    /// Object type.
    pub const OBJECT: Kind<F, F::Object> = Kind(Tag::Object, PhantomData);
    /// Resource type.
    pub const RESOURCE: Kind<F, F::Resource> = Kind(Tag::Resource, PhantomData);
    /// Reference type.
    pub const REFERENCE: Kind<F, F::Reference> = Kind(Tag::Reference, PhantomData);

    // Every call must preserve the association between tag and data (I1).
    const fn word(tag: Tag, data: *mut Header) -> Self {
        const {
            assert!(size_of::<Self>() == 16 && size_of::<Option<Self>>() == 16);
            assert!(offset_of!(Self, tag) == TAG_OFFSET && offset_of!(Self, data) == DATA_OFFSET);
        }
        Self {
            tag,
            data,
            family: PhantomData,
        }
    }

    /// The PHP null value.
    pub const fn null() -> Self {
        Self::word(Tag::Null, ptr::null_mut())
    }

    /// A boolean, stored as a whole word.
    pub const fn boolean(value: bool) -> Self {
        Self::word(Tag::Boolean, ptr::without_provenance_mut(value as usize))
    }

    /// An integer, preserving every bit.
    pub const fn int(value: i64) -> Self {
        Self::word(Tag::Int, ptr::without_provenance_mut(value as usize))
    }

    /// A double, preserving signed zero and NaN payloads.
    pub const fn double(value: f64) -> Self {
        Self::word(
            Tag::Double,
            ptr::without_provenance_mut(value.to_bits() as usize),
        )
    }

    /// An interned string with no counting or allocation.
    pub fn interned(value: &'static F::Interned) -> Self {
        Self::word(Tag::InternedStr, ptr::from_ref(value).cast_mut().cast())
    }

    /// Allocate a new value with one strong owner.
    pub fn new<T>(kind: Kind<F, T>, value: T) -> Self {
        let mut block = Self::reserve(kind);
        block.value.write(value);
        Self::word(kind.0, Box::into_raw(block).cast())
    }

    fn reserve<T>(kind: Kind<F, T>) -> Box<Allocation<T>> {
        let block = Box::new(Allocation {
            header: Header {
                strong: Cell::new(1),
                kind: kind.0 as u32,
                weak: Cell::new(1),
            },
            value: MaybeUninit::uninit(),
        });
        #[cfg(test)]
        tests::allocated();
        block
    }

    /// Read the immutable kind.
    pub const fn tag(&self) -> Tag {
        self.tag
    }

    /// Read a boolean without coercion.
    pub fn as_bool(&self) -> Option<bool> {
        (self.tag == Tag::Boolean).then(|| self.data.addr() != 0)
    }

    /// Read an integer without coercion.
    pub fn as_int(&self) -> Option<i64> {
        (self.tag == Tag::Int).then(|| self.data.addr() as i64)
    }

    /// Read a double without coercion.
    pub fn as_double(&self) -> Option<f64> {
        (self.tag == Tag::Double).then(|| f64::from_bits(self.data.addr() as u64))
    }

    /// Recover the original static string record.
    pub fn as_interned(&self) -> Option<&'static F::Interned> {
        (self.tag == Tag::InternedStr).then(|| {
            // SAFETY: I1 and I2. Only interned() creates this tag, from a static shared reference of precisely this family's type.
            unsafe { &*self.data.cast::<F::Interned>() }
        })
    }

    #[inline(always)]
    fn header(&self) -> Option<&Header> {
        if (self.tag as u64) < FIRST_RC {
            return None;
        }
        // SAFETY: I1–I3. Every counted word owns a live allocation whose first field is Header. Borrow only that field.
        Some(unsafe { &*self.data })
    }

    /// Duplicate one owner. There is no dispatch among the counted kinds.
    #[inline(always)]
    pub fn duplicate(&self) -> Self {
        if let Some(header) = self.header() {
            retain(&header.strong);
        }
        Self::word(self.tag, self.data)
    }

    /// Count of strong owners, or None for an immediate or static string.
    pub fn strong_count(&self) -> Option<usize> {
        self.header().map(|h| h.strong.get() as usize)
    }

    /// Count of explicit weak observers, excluding the implicit guard.
    pub fn weak_count(&self) -> Option<usize> {
        self.header().map(|h| (h.weak.get() - 1) as usize)
    }

    /// Live allocation identity for graph traversal. Never used to recreate
    /// a pointer. The address can be reused after all owners and observers die.
    pub fn identity(&self) -> Option<usize> {
        self.header().map(|_| self.data.addr())
    }

    /// Whether both words own the same counted allocation.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.header().is_some() && self.tag == other.tag && self.data == other.data
    }

    /// Make a weak observer, if this is a counted value.
    pub fn downgrade(&self) -> Option<WeakWord<F>> {
        retain(&self.header()?.weak);
        Some(self.observer())
    }

    // Only after taking a weak count, or transferring the implicit one.
    fn observer(&self) -> WeakWord<F> {
        WeakWord {
            tag: self.tag,
            data: self.data,
            family: PhantomData,
        }
    }

    /// Borrow the payload of the requested kind, without taking a count.
    pub fn get<T>(&self, kind: Kind<F, T>) -> Option<&T> {
        if self.tag != kind.0 {
            return None;
        }
        // SAFETY: I1–I4. The typed tag proves the allocation type. This strong borrow keeps the initialized payload shared for its lifetime.
        Some(unsafe { &*payload::<T>(self.data) })
    }

    /// Borrow uniquely only when no other owner or observer can reach T.
    pub fn get_mut<T>(&mut self, kind: Kind<F, T>) -> Option<&mut T> {
        if self.tag != kind.0 || self.strong_count() != Some(1) || self.weak_count() != Some(0) {
            return None;
        }
        // SAFETY: I1 and I4. Exclusive word borrow and both uniqueness tests preclude another strong borrow or a concurrent upgrade.
        Some(unsafe { &mut *payload::<T>(self.data) })
    }

    /// Split shared data on write. With just weak observers, move the
    /// payload to a fresh allocation and invalidate those observers.
    pub fn make_mut<T: Clone>(&mut self, kind: Kind<F, T>) -> Option<&mut T> {
        if self.tag != kind.0 {
            return None;
        }
        if self.strong_count() == Some(1) {
            if self.weak_count() == Some(0) {
                return self.get_mut(kind);
            }
            if let Some((fresh, guard)) = Self::detach(kind, self.data) {
                self.data = fresh.as_ptr();
                drop(guard);
                return self.get_mut(kind);
            }
        }
        let copy = self.get(kind)?.clone();
        drop(mem::replace(self, Self::new(kind, copy)));
        self.get_mut(kind)
    }

    // Both callers exclusively borrow the owner of the matching kind. Publish
    // the replacement before releasing the old implicit weak on their behalf.
    fn detach<T>(kind: Kind<F, T>, data: *mut Header) -> Option<(NonNull<Header>, WeakWord<F>)> {
        let mut block = Self::reserve(kind);
        // An allocator can reenter through a weak observer. Check *after*
        // allocation, with no callbacks between the check and closing upgrades.
        // SAFETY: I1–I3. The caller still owns one strong count on data.
        let strong = &unsafe { &*data }.strong;
        if strong.get() != 1 {
            #[cfg(test)]
            tests::deallocated();
            return None;
        }
        strong.set(0);
        let guard = WeakWord {
            tag: kind.0,
            data,
            family: PhantomData,
        };
        // SAFETY: I1, I4 and I5. Move the only live T after closing upgrades.
        let moved = unsafe { payload::<T>(guard.data).read() };
        block.value.write(moved);
        let fresh = NonNull::new(Box::into_raw(block).cast()).expect("Box is non-null");
        Some((fresh, guard))
    }

    /// Move the matching payload out of a sole owner, invalidating observers.
    /// On a mismatch or multiple owners return the unchanged word.
    pub fn try_unwrap<T>(self, kind: Kind<F, T>) -> Result<T, Self> {
        if self.tag != kind.0 || self.strong_count() != Some(1) {
            return Err(self);
        }
        let guard = self.observer();
        mem::forget(self);
        guard.header().strong.set(0);
        // SAFETY: I1, I3–I5. The sole owner was consumed and can't drop. Upgrade is closed. The guard keeps the allocation until after read.
        Ok(unsafe { payload::<T>(guard.data).read() })
    }
}

impl<F: Family> Clone for TaggedWord<F> {
    #[inline(always)]
    fn clone(&self) -> Self {
        self.duplicate()
    }
}

impl<F: Family> Drop for TaggedWord<F> {
    #[inline(always)]
    fn drop(&mut self) {
        if let Some(h) = self.header() {
            let next = h.strong.get() - 1;
            h.strong.set(next);
            if next == 0 {
                destroy_last::<F>(self.data);
            }
        }
    }
}

// Address calculation alone needs no dereference. The caller proves the
// type and lifetime before using the resulting pointer.
fn payload<T>(data: *mut Header) -> *mut T {
    data.cast::<u8>()
        .wrapping_add(offset_of!(Allocation<T>, value))
        .cast()
}

// Only instantiated at the last strong release. A single cold entry keeps
// the typed owner drops identical even when inlined into a larger enum.
#[cold]
#[inline(never)]
fn destroy_last<F: Family>(data: *mut Header) {
    // SAFETY: I2, I5. The transferred implicit weak keeps the header live.
    let kind = unsafe { (*data).kind } & 0xff;
    let tag = match kind {
        5 => Tag::String,
        6 => Tag::Array,
        7 => Tag::Object,
        8 => Tag::Resource,
        9 => Tag::Reference,
        _ => unreachable!("only counted words have a header"),
    };
    WeakWord::<F> {
        tag,
        data,
        family: PhantomData,
    }
    .dispose(true);
}

impl<F: Family> WeakWord<F> {
    fn header(&self) -> &Header {
        // SAFETY: I2 and I3. This weak count keeps the header allocated.
        unsafe { &*self.data }
    }

    /// Original allocation identity, including after the payload dies.
    pub fn identity(&self) -> usize {
        self.data.addr()
    }

    /// Upgrade only while a strong owner still exists.
    pub fn upgrade(&self) -> Option<TaggedWord<F>> {
        let h = self.header();
        if h.strong.get() == 0 {
            return None;
        }
        retain(&h.strong);
        Some(TaggedWord::word(self.tag, self.data))
    }

    // Both callers know whether they are destroying the payload or freeing
    // its storage. Specialize the tag dispatch for each phase.
    #[inline(always)]
    fn dispose(&self, destroy: bool) {
        type Word<F> = TaggedWord<F>;
        match self.tag {
            Tag::String => self.dispose_as(Word::STRING, destroy),
            Tag::Array => self.dispose_as(Word::ARRAY, destroy),
            Tag::Object => self.dispose_as(Word::OBJECT, destroy),
            Tag::Resource => self.dispose_as(Word::RESOURCE, destroy),
            Tag::Reference => self.dispose_as(Word::REFERENCE, destroy),
            _ => unreachable!("only counted words have weak owners"),
        }
    }

    fn dispose_as<T>(&self, kind: Kind<F, T>, destroy: bool) {
        assert_eq!(self.tag, kind.0);
        if destroy {
            // SAFETY: I1, I5. Zero strong, implicit weak held through unwind, T still initialized.
            unsafe { ptr::drop_in_place(payload::<T>(self.data)) }
        } else {
            // SAFETY: I1–I5. The final weak recovers the original Box once, with a dead MaybeUninit payload.
            drop(unsafe { Box::from_raw(self.data.cast::<Allocation<T>>()) });
            #[cfg(test)]
            tests::deallocated();
        }
    }
}

impl<F: Family> Clone for WeakWord<F> {
    fn clone(&self) -> Self {
        retain(&self.header().weak);
        Self {
            tag: self.tag,
            data: self.data,
            family: PhantomData,
        }
    }
}

impl<F: Family> Drop for WeakWord<F> {
    fn drop(&mut self) {
        let h = self.header();
        let next = h.weak.get() - 1;
        h.weak.set(next);
        if next == 0 {
            debug_assert_eq!(h.strong.get(), 0);
            debug_assert_eq!(h.kind, self.tag as u32);
            self.dispose(false);
        }
    }
}

#[cfg(test)]
mod tests;
