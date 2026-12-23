//! How much of the native stack PHP code may use.
//!
//! ```php
//! class Node { function __destruct() { $next = new Node; } }
//! new Node; // Error: Maximum call stack size of ... bytes ... reached.
//! ```
//!
//! A PHP function that calls a PHP function takes no native stack. A
//! built-in function that calls one does (`usort`), and so do magic methods,
//! destructors and everything that walks nested data. Each of these asks
//! [`exhausted`] before it goes one level deeper, and reports what PHP
//! reports there. An overflow would end the process instead, with every
//! other request in it.
//!
//! The position is the address of a local variable, so the frames count for
//! what they really take. A thread that runs PHP is made with
//! [`PHP_STACK_BYTES`] and says so with [`prepare`]. On another thread the
//! first question measures from where it was asked, and assumes the size
//! that Rust gives a thread.

use std::cell::Cell;

/// The stack of a thread that runs PHP. Only the part that was used gets
/// backed by memory.
pub const PHP_STACK_BYTES: usize = 64 * 1024 * 1024;

/// What Rust gives a thread when nobody asks for more.
const DEFAULT_STACK_BYTES: usize = 2 * 1024 * 1024;

/// What the code between two questions may use: one level of the largest
/// recursion, and everything that does not recurse.
const RESERVED_BYTES: usize = 512 * 1024;

/// What PHP keeps free of its stack when `zend.reserved_stack_size` is 0.
const PHP_RESERVED_BYTES: usize = 48 * 1024;

/// Hundreds of levels. Code that is not a recursion without end does not
/// come this far.
const DEEP_BYTES: usize = 4 * 1024 * 1024;

/// What PHP uses of its stack for a built-in function that calls a PHP
/// function which calls the built-in again, or for a magic method.
const PHP_CALL_BYTES: usize = 512;

/// How many of those fit PHP's stack of 8 MB.
const NESTED_CALLS: usize = 16_384;

/// The stack of this thread, which grows down from `base`.
#[derive(Clone, Copy)]
struct Bounds {
    base: usize,
    /// PHP code stops here, or never asked yet when this is 0.
    limit: usize,
    /// How far down `limit` may be put.
    lowest: usize,
    /// See [`nested_calls`].
    nested_calls: usize,
}

thread_local! {
    static BOUNDS: Cell<Bounds> = const {
        Cell::new(Bounds { base: 0, limit: 0, lowest: 0, nested_calls: NESTED_CALLS })
    };
}

/// An address in the frame of the caller.
#[inline(always)]
fn position() -> usize {
    let marker = 0u8;
    std::ptr::from_ref(std::hint::black_box(&marker)).addr()
}

/// Says that this thread was made with a stack of `bytes`. Call it before
/// the thread uses much of it.
pub fn prepare(bytes: usize) {
    let base = position();
    let lowest = base.saturating_sub(bytes.saturating_sub(RESERVED_BYTES));
    BOUNDS.set(Bounds {
        base,
        limit: lowest,
        lowest,
        nested_calls: NESTED_CALLS,
    });
}

#[inline]
fn bounds() -> Bounds {
    let bounds = BOUNDS.get();
    if bounds.limit == 0 {
        return measure();
    }
    bounds
}

#[cold]
fn measure() -> Bounds {
    prepare(DEFAULT_STACK_BYTES);
    BOUNDS.get()
}

/// Whether PHP code may go no deeper here.
#[inline]
pub fn exhausted() -> bool {
    position() <= bounds().limit
}

/// How far down the stack is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Room {
    Plenty,
    /// So deep that it can be a recursion without end.
    Deep,
    /// [`exhausted`].
    None,
}

/// The room there is here.
#[inline]
pub fn room() -> Room {
    let bounds = bounds();
    let position = position();
    if position > bounds.base.saturating_sub(DEEP_BYTES).max(bounds.limit) {
        Room::Plenty
    } else if position > bounds.limit {
        Room::Deep
    } else {
        Room::None
    }
}

/// Whether PHP code may use `bytes` more, for a suspended call that goes on
/// at another depth than the one it started from.
pub fn has_room_for(bytes: usize) -> bool {
    position().saturating_sub(bytes) > bounds().limit
}

/// How many bytes of the stack are in use here.
pub fn used() -> usize {
    let bounds = bounds();
    bounds.base.saturating_sub(position())
}

/// How many calls of PHP code by native code may be nested where Phera keeps
/// them on the heap, and PHP on its stack.
#[inline]
pub fn nested_calls() -> usize {
    bounds().nested_calls
}

/// Follows `zend.max_allowed_stack_size` and `zend.reserved_stack_size`. A
/// size of 0 or -1 allows what the thread has. PHP stops looking at -1, and
/// so does Phera for calls it keeps on the heap. The stack it keeps looking
/// at, as the process outlives the script.
pub fn allow(maximum: i64, reserved: i64) {
    let bounds = bounds();
    let limit = match usize::try_from(maximum) {
        Ok(maximum) if maximum > 0 => {
            let reserved = match usize::try_from(reserved) {
                Ok(reserved) if reserved > 0 => reserved,
                _ => PHP_RESERVED_BYTES,
            };
            let limit = bounds.base.saturating_sub(maximum.saturating_sub(reserved));
            limit.max(bounds.lowest)
        }
        _ => bounds.lowest,
    };
    let nested_calls = match maximum {
        ..0 => usize::MAX,
        _ => ((bounds.base - limit) / PHP_CALL_BYTES).clamp(1, NESTED_CALLS),
    };
    BOUNDS.set(Bounds {
        limit,
        nested_calls,
        ..bounds
    });
}

/// The message of the `Error` for code that would go deeper.
pub fn overflow_message() -> String {
    let bounds = bounds();
    format!(
        "Maximum call stack size of {} bytes (zend.max_allowed_stack_size - \
         zend.reserved_stack_size) reached. Infinite recursion?",
        bounds.base.saturating_sub(bounds.limit)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn depth(level: usize) -> usize {
        if exhausted() {
            return level;
        }
        std::hint::black_box(depth(level + 1))
    }

    #[test]
    fn a_recursion_stops_before_the_thread_ends_it() {
        assert!(depth(0) > 1000);
        let deeper = std::thread::Builder::new()
            .stack_size(PHP_STACK_BYTES)
            .spawn(|| {
                prepare(PHP_STACK_BYTES);
                let whole = depth(0);
                allow(256 * 1024, 0);
                assert!(overflow_message().contains(" 212992 bytes "));
                assert!(depth(0) < whole / 100);
                allow(0, 0);
                assert!(!has_room_for(PHP_STACK_BYTES));
                assert!(has_room_for(PHP_STACK_BYTES / 2));
                (whole, depth(0))
            })
            .unwrap()
            .join()
            .unwrap();
        assert!(deeper.0 > depth(0) * 10);
        assert_eq!(deeper.0, deeper.1);
    }
}
