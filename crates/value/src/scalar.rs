//! The payloads of the two scalar kinds that are not a machine word by
//! themselves.
//!
//! rustc passes an enum in two registers, and copies it with two plain moves,
//! only when every variant holds one integer or pointer of the same size. A
//! `bool` or `f64` payload makes the whole enum travel through memory: a tag
//! byte and then fifteen payload bytes, written and read back at other
//! widths, which the processor cannot forward from its store buffer. So
//! [`Value`](crate::Value) keeps both as a word.

use crate::Shared;
use std::fmt;

use crate::PhpString;

/// A `bool` as wide as a register.
#[repr(u64)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flag {
    False = 0,
    True = 1,
}

impl Flag {
    #[inline(always)]
    pub const fn new(value: bool) -> Self {
        if value { Self::True } else { Self::False }
    }

    #[inline(always)]
    pub const fn get(self) -> bool {
        matches!(self, Self::True)
    }
}

/// An `f64` held as its bits. It has no comparison of its own, so that
/// nothing compares bits where PHP compares numbers.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Double(u64);

impl Double {
    #[inline(always)]
    pub const fn new(value: f64) -> Self {
        Self(value.to_bits())
    }

    #[inline(always)]
    pub const fn get(self) -> f64 {
        f64::from_bits(self.0)
    }
}

/// What a [`Value`](crate::Value) may hold: one integer or one pointer of
/// eight bytes. Not `bool`, and not `f64`, which rustc passes in a register
/// of the other kind.
pub(crate) trait Word {}

impl Word for Flag {}
impl Word for Double {}
impl Word for i64 {}
impl Word for PhpString {}
impl<T: phera_value_repr::Payload<crate::shared::Php>> Word for Shared<T> {}
impl<T> Word for &T {}

const _: () = assert!(size_of::<Flag>() == 8);
const _: () = assert!(size_of::<Double>() == 8);

impl fmt::Debug for Flag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.get(), f)
    }
}

impl fmt::Debug for Double {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.get(), f)
    }
}
