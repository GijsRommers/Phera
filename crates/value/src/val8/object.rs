//! A PHP object of 8-byte property slots.

use super::val::Val;

/// What the heap stores for an object.
///
/// Declared properties are words in the class's slot order, and
/// [`Val::UNDEF`] is one that is unset or not initialized yet. Properties the
/// class does not declare are in an array of their own, which exists only
/// once one was written.
#[derive(Default)]
pub struct ValObject {
    pub class_id: u32,
    /// What `spl_object_id()` and `var_dump` show.
    pub object_id: u32,
    pub(super) flags: u32,
    /// Handle of the [`ValArray`](super::ValArray) with the undeclared ones.
    pub(super) dynamic_props: Option<u32>,
    pub(super) props: Vec<Val>,
}

const _: () = assert!(size_of::<ValObject>() == 48);

impl ValObject {
    /// The class declares `__destruct`.
    pub const HAS_DTOR: u32 = 1;
    /// `__destruct` was called, or must not be called any more.
    pub const DTOR_DONE: u32 = 1 << 1;
    /// The object is lazy and not initialized: a property access has to go
    /// through the interpreter.
    pub const LAZY: u32 = 1 << 2;

    #[inline(always)]
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// The declared slots as stored: a slot bound by `&` holds the reference.
    #[inline(always)]
    pub fn props(&self) -> &[Val] {
        &self.props
    }

    /// The handle of the array of undeclared properties.
    #[inline(always)]
    pub fn dynamic_props(&self) -> Option<u32> {
        self.dynamic_props
    }

    #[inline(always)]
    pub(super) fn owes_dtor(&self) -> bool {
        self.flags & (Self::HAS_DTOR | Self::DTOR_DONE) == Self::HAS_DTOR
    }
}
