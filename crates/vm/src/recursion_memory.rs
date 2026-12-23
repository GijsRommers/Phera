//! `memory_limit`, for a recursion that has no other end.
//!
//! ```php
//! class E extends Exception { function __toString(): string { return (string) new E; } }
//! echo new E; // Allowed memory size of 134217728 bytes exhausted
//! ```
//!
//! Each of these exceptions holds a trace of all calls so far, so they need
//! gigabytes before the calls are too deep. PHP counts what a script
//! allocates. Phera has no allocator of its own to ask, and does not count.
//! It looks at the memory of the process, but only inside a recursion that
//! is deeper than sensible code goes, and compares it with what the process
//! had when that recursion got so deep.

use std::cell::Cell;

/// `memory_limit` where nothing sets it.
const DEFAULT_LIMIT: u64 = 128 * 1024 * 1024;

/// For a recursion that asks at each level, one question in this many reads
/// the memory of the process.
const SAMPLE_EVERY: u8 = 32;

/// The kinds of recursion, by what limits them otherwise.
#[derive(Clone, Copy)]
pub(crate) enum Recursion {
    /// The native stack.
    Native,
    /// How many calls PHP nests on it ([`super::calls::call_stack`]), which
    /// asks only once in many levels.
    Nested,
    /// Only the number of frames: `eval()` and `include`.
    Included,
}

/// One recursion, for as long as it stays deep.
#[derive(Default)]
struct Watch {
    /// The memory where the recursion got deep.
    before: Cell<Option<u64>>,
    skipped: Cell<u8>,
}

pub(crate) struct RecursionMemory {
    /// `None` for no limit.
    limit: Cell<Option<u64>>,
    watches: [Watch; 3],
    exhausted: Cell<bool>,
}

impl RecursionMemory {
    pub(crate) fn new() -> Self {
        Self {
            limit: Cell::new(Some(DEFAULT_LIMIT)),
            watches: Default::default(),
            exhausted: Cell::new(false),
        }
    }

    /// The same limit, for another request.
    pub(crate) fn fresh(&self) -> Self {
        let fresh = Self::new();
        fresh.limit.set(self.limit.get());
        fresh
    }

    /// `ini_set('memory_limit', ...)`; -1 is no limit.
    pub(crate) fn set_limit(&self, bytes: i64) {
        self.limit.set(u64::try_from(bytes).ok());
    }

    /// The recursion is not deep, or not any more.
    #[inline]
    pub(crate) fn shallow(&self, recursion: Recursion) {
        self.watches[recursion as usize].before.set(None);
    }

    /// Whether a recursion that is deep took more than the limit since it
    /// got so deep.
    #[cold]
    pub(crate) fn is_exhausted_by(&self, recursion: Recursion) -> bool {
        let Some(limit) = self.limit.get() else {
            return false;
        };
        let watch = &self.watches[recursion as usize];
        let before = watch.before.get();
        if before.is_some() && !matches!(recursion, Recursion::Nested) {
            let skipped = watch.skipped.get();
            watch.skipped.set((skipped + 1) % SAMPLE_EVERY);
            if skipped != 0 {
                return false;
            }
        }
        let Some(now) = process_memory() else {
            return false;
        };
        let Some(before) = before else {
            watch.before.set(Some(now));
            return false;
        };
        let exhausted = now.saturating_sub(before) > limit;
        self.exhausted.set(exhausted);
        exhausted
    }

    /// The message of the fatal error, once: what runs after it, such as
    /// shutdown functions, starts from here.
    #[cold]
    pub(crate) fn take_message(&self) -> Option<String> {
        if !self.exhausted.replace(false) {
            return None;
        }
        for watch in &self.watches {
            watch.before.set(None);
        }
        // PHP asks the system for memory in pieces of this size.
        Some(format!(
            "Allowed memory size of {} bytes exhausted (tried to allocate 2097152 bytes)",
            self.limit.get().unwrap_or_default()
        ))
    }
}

/// What the process has in memory, without the native stack, which has a
/// limit of its own and is not given back.
#[cfg(target_os = "linux")]
fn process_memory() -> Option<u64> {
    let pages = std::fs::read_to_string("/proc/self/statm").ok()?;
    let resident: u64 = pages.split_ascii_whitespace().nth(1)?.parse().ok()?;
    let bytes = resident.checked_mul(rustix::param::page_size() as u64)?;
    Some(bytes.saturating_sub(phera_value::stack::used() as u64))
}

#[cfg(not(target_os = "linux"))]
fn process_memory() -> Option<u64> {
    None
}
