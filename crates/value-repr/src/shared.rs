//! Typed, pointer-sized owners for code that already carries the discriminant.

use super::{Family, Header, Invariant, Kind, TaggedWord, WeakWord, destroy_last, payload, retain};
use std::fmt;
use std::marker::PhantomData;
use std::mem::{self, ManuallyDrop};
use std::ops::Deref;
use std::ptr::NonNull;

/// A fixed projection into a family. Only the typed constants on
/// [TaggedWord] can witness the association between T and its variant.
pub trait Payload<F: Family>: Sized + 'static {
    /// The tag corresponding to this payload type.
    const KIND: Kind<F, Self>;
}

/// A [TaggedWord] whose tag is carried by the surrounding enum or type.
/// This owner and the full word use the same allocation and counts.
#[repr(transparent)]
pub struct Shared<F: Family, T: Payload<F>> {
    data: NonNull<Header>,
    marker: Invariant<(F, T)>,
}

/// A pointer-sized optional weak observer of a typed allocation.
#[repr(transparent)]
pub struct Weak<F: Family, T: Payload<F>> {
    data: Option<NonNull<Header>>,
    marker: Invariant<(F, T)>,
}

impl<F: Family, T: Payload<F>> Shared<F, T> {
    /// Allocate a new typed owner.
    pub fn new(value: T) -> Self {
        Self::from_word(TaggedWord::new(T::KIND, value))
            .ok()
            .expect("matching kind")
    }

    /// Take ownership of a matching tagged word without another retain.
    pub fn from_word(word: TaggedWord<F>) -> Result<Self, TaggedWord<F>> {
        if word.tag != T::KIND.0 {
            return Err(word);
        }
        let data = NonNull::new(word.data).expect("counted pointer");
        mem::forget(word);
        Ok(Self {
            data,
            marker: PhantomData,
        })
    }

    /// Transfer the strong count into a full word.
    pub fn into_word(this: Self) -> TaggedWord<F> {
        let data = this.data.as_ptr();
        mem::forget(this);
        TaggedWord::word(T::KIND.0, data)
    }

    #[inline(always)]
    fn header(&self) -> &Header {
        // SAFETY: I1–I3. A typed owner holds one strong count on this allocation.
        unsafe { self.data.as_ref() }
    }

    /// Size of one backing allocation, including header and alignment padding.
    pub const fn allocation_size() -> usize {
        size_of::<super::Allocation<T>>()
    }

    /// Number of strong owners, including full words.
    pub fn strong_count(this: &Self) -> usize {
        this.header().strong.get() as usize
    }

    /// Release this owner if the payload stays alive. Return the final
    /// owner intact so the caller can arrange non-recursive teardown.
    #[inline]
    pub fn release_unless_last(this: Self) -> Result<(), Self> {
        let strong = &this.header().strong;
        let count = strong.get();
        if count == 1 {
            return Err(this);
        }
        strong.set(count - 1);
        // This consumes exactly this handle's count (I3). At least one
        // owner remains and no callback can intervene.
        mem::forget(this);
        Ok(())
    }

    /// Number of external weak observers.
    pub fn weak_count(this: &Self) -> usize {
        (this.header().weak.get() - 1) as usize
    }

    /// Payload address for identity checks while an owner is alive.
    pub fn as_ptr(this: &Self) -> *const T {
        payload(this.data.as_ptr())
    }

    /// Compare allocation identity.
    pub fn ptr_eq(a: &Self, b: &Self) -> bool {
        a.data == b.data
    }

    /// Observe this allocation without keeping the payload alive.
    pub fn downgrade(this: &Self) -> Weak<F, T> {
        retain(&this.header().weak);
        Weak {
            data: Some(this.data),
            marker: PhantomData,
        }
    }

    /// Exclusive access requires a sole strong owner and no weak observers.
    pub fn get_mut(this: &mut Self) -> Option<&mut T> {
        if Self::strong_count(this) != 1 || Self::weak_count(this) != 0 {
            return None;
        }
        // SAFETY: I1 and I4. Exclusive handle borrow, sole strong, no possible upgrade.
        Some(unsafe { &mut *payload(this.data.as_ptr()) })
    }

    /// Separate shared storage, or move away from weak observers.
    #[inline]
    pub fn make_mut(this: &mut Self) -> &mut T
    where
        T: Clone,
    {
        if Self::strong_count(this) == 1 && Self::weak_count(this) == 0 {
            return Self::get_mut(this).expect("only owner");
        }
        Self::make_mut_slow(this)
    }

    #[cold]
    #[inline(never)]
    fn make_mut_slow(this: &mut Self) -> &mut T
    where
        T: Clone,
    {
        if Self::strong_count(this) == 1
            && let Some((fresh, guard)) = TaggedWord::detach(T::KIND, this.data.as_ptr())
        {
            this.data = fresh;
            drop(guard);
            return Self::get_mut(this).expect("fresh allocation");
        }
        let copy = Self::new((**this).clone());
        drop(mem::replace(this, copy));
        Self::get_mut(this).expect("unique after separation")
    }

    /// Extract the payload if the strong owner is unique.
    pub fn try_unwrap(this: Self) -> Result<T, Self> {
        Self::into_word(this)
            .try_unwrap(T::KIND)
            .map_err(|word| Self::from_word(word).ok().expect("matching kind"))
    }
}

impl<F: Family, T: Payload<F>> Clone for Shared<F, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        retain(&self.header().strong);
        Self {
            data: self.data,
            marker: PhantomData,
        }
    }
}
impl<F: Family, T: Payload<F>> Drop for Shared<F, T> {
    #[inline(always)]
    fn drop(&mut self) {
        release::<F>(self.data)
    }
}

// One function per family so every typed drop in Value has the same target.
#[inline(never)]
fn release<F: Family>(data: NonNull<Header>) {
    // SAFETY: I1–I3. The typed owner holds one strong count here.
    let count = &unsafe { data.as_ref() }.strong;
    let next = count.get() - 1;
    count.set(next);
    if next == 0 {
        destroy_last::<F>(data.as_ptr());
    }
}

impl<F: Family, T: Payload<F>> Deref for Shared<F, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: I1–I4. The typed owner keeps the initialized T live for this borrow.
        unsafe { &*Self::as_ptr(self) }
    }
}
impl<F: Family, T: Payload<F>> AsRef<T> for Shared<F, T> {
    fn as_ref(&self) -> &T {
        self
    }
}
impl<F: Family, T: Payload<F>> From<T> for Shared<F, T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}
impl<F: Family, T: Payload<F> + Default> Default for Shared<F, T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}
impl<F: Family, T: Payload<F> + fmt::Debug> fmt::Debug for Shared<F, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

impl<F: Family, T: Payload<F>> Weak<F, T> {
    /// An empty observer.
    pub const fn new() -> Self {
        Self {
            data: None,
            marker: PhantomData,
        }
    }
    fn word(&self) -> Option<ManuallyDrop<WeakWord<F>>> {
        Some(ManuallyDrop::new(WeakWord {
            data: self.data?.as_ptr(),
            tag: T::KIND.0,
            family: PhantomData,
        }))
    }
    /// Strong owners still alive at this allocation.
    pub fn strong_count(&self) -> usize {
        self.word().map_or(0, |w| w.header().strong.get() as usize)
    }
    /// Try to obtain a strong owner.
    pub fn upgrade(&self) -> Option<Shared<F, T>> {
        Shared::from_word(self.word()?.upgrade()?).ok()
    }
    /// Original payload address for identity checks, possibly expired.
    pub fn as_ptr(&self) -> *const T {
        self.data.map_or(std::ptr::null(), |p| payload(p.as_ptr()))
    }
    /// Compare observers by allocation identity.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}
impl<F: Family, T: Payload<F>> Default for Weak<F, T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<F: Family, T: Payload<F>> fmt::Debug for Weak<F, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(Weak)")
    }
}
impl<F: Family, T: Payload<F>> Clone for Weak<F, T> {
    fn clone(&self) -> Self {
        if let Some(word) = self.word() {
            retain(&word.header().weak);
        }
        Self {
            data: self.data,
            marker: PhantomData,
        }
    }
}
impl<F: Family, T: Payload<F>> Drop for Weak<F, T> {
    fn drop(&mut self) {
        if let Some(word) = self.word() {
            drop(ManuallyDrop::into_inner(word));
        }
    }
}
