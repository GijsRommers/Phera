//! Call frames: forty bytes of plain data over one contiguous register stack.
//!
//! ```text
//! stack:  ... | caller's registers | callee's registers | free ...
//!              ^ caller.base        ^ callee.base = first free slot
//! ```
//!
//! Arguments are evaluated straight into the first slots of the window the
//! callee will run in, so entering a function moves no prepared call around:
//! it pushes a [`WordFrame`] and clears the callee's other variables.

use super::val::WordVal;

/// No object, or no class.
pub const NONE: u32 = u32::MAX;

/// How many registers an operand byte can name.
pub const WINDOW: usize = 256;

#[derive(Clone, Copy, Debug)]
pub struct WordFrame {
    /// Bit `r & 63` is set when register `r` may hold a counted value, so
    /// that leaving the frame visits only those.
    pub rc_mask: u64,
    pub func_id: u32,
    /// Where the registers start in the stack.
    pub base: u32,
    /// The next word to run.
    pub ip: u32,
    /// The object `$this` is, or [`NONE`].
    pub this_handle: u32,
    /// The class `static` means, or [`NONE`].
    pub called_class: u32,
    /// The caller's register for the result.
    pub dst: u16,
    pub flags: u16,
    /// How many arguments were passed.
    pub argc: u16,
    /// Which instruction of a fused word runs, for the line of an error.
    pub step: u8,
    /// How many `@` were open when the function was entered.
    pub silence: u8,
}

const _: () = assert!(size_of::<WordFrame>() == 40 && !std::mem::needs_drop::<WordFrame>());

/// Returning from this frame ends the interpreter loop that entered it: PHP
/// code called from Rust, such as a destructor or a callback.
pub const FRAME_STOP: u16 = 1;
/// The frame owns a reference to `$this`. A call on the caller's own `$this`
/// borrows the caller's.
pub const FRAME_OWNS_THIS: u16 = 1 << 1;
/// A constructor: the result of the call is the object.
pub const FRAME_CONSTRUCTS: u16 = 1 << 2;
/// The statement does not use the result.
pub const FRAME_DISCARDS: u16 = 1 << 3;
/// More than 64 registers, so `rc_mask` bits are shared.
pub const FRAME_WIDE: u16 = 1 << 4;

/// The flag of a frame with this many registers.
pub const fn width(registers: u32) -> u16 {
    if registers > u64::BITS { FRAME_WIDE } else { 0 }
}

/// Arguments past the parameters are kept in `WordVm::extra_arguments`.
pub const FRAME_EXTRA_ARGUMENTS: u16 = 1 << 5;
/// A closure's frame, for `debug_backtrace`.
pub const FRAME_CLOSURE: u16 = 1 << 6;

/// The registers an operand byte can name, as an array: indexing it with a
/// `u8` needs no bounds check.
#[inline(always)]
pub fn window(stack: &mut [WordVal], base: usize) -> &mut [WordVal; WINDOW] {
    stack
        .get_mut(base..)
        .and_then(|rest| rest.first_chunk_mut())
        .expect("the stack keeps one window of headroom")
}
