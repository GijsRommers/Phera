//! `memory_limit`, for a recursion that has no other end.
//!
//! ```php
//! class E extends Exception { function __toString(): string { return (string) new E; } }
//! echo new E; // Allowed memory size of 134217728 bytes exhausted
//! ```
//!
//! Each of these exceptions holds a trace of all calls so far, so they need
//! gigabytes before the calls are too deep. PHP counts everything that a
//! script allocates. Phera counts the things that pile up with the depth
//! of a recursion, whatever the script does in it: long traces, the code of
//! nested `eval()` and `include`, and the text that `print_r()` or
//! `json_encode()` makes of objects whose methods return more objects. They
//! belong to one request, so that no request ends because of what another
//! one takes.

use std::cell::Cell;
use std::rc::Rc;

/// `memory_limit` where nothing sets it.
const DEFAULT_LIMIT: u64 = 128 * 1024 * 1024;

/// The traces of ordinary code are shorter, and not counted.
pub(crate) const LONG_TRACE: usize = 256;

pub(crate) struct RecursionMemory {
    /// `u64::MAX` for no limit.
    limit: Cell<u64>,
    /// What the long traces take that exist now.
    traces: Rc<Cell<u64>>,
    /// How many bytes of code may start before the running code is measured
    /// again.
    code_allowance: Cell<u64>,
}

/// A long trace, counted until it is dropped.
pub(crate) struct HeldTrace {
    traces: Rc<Cell<u64>>,
    bytes: Cell<u64>,
}

impl HeldTrace {
    /// The trace has another form now, and takes `bytes`.
    pub(crate) fn resize(&self, bytes: usize) {
        let before = self.bytes.replace(bytes as u64);
        self.traces.set(self.traces.get() - before + bytes as u64);
    }
}

impl Drop for HeldTrace {
    fn drop(&mut self) {
        self.traces.set(self.traces.get() - self.bytes.get());
    }
}

impl RecursionMemory {
    pub(crate) fn new() -> Self {
        Self {
            limit: Cell::new(DEFAULT_LIMIT),
            traces: Rc::default(),
            code_allowance: Cell::new(0),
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
        self.limit.set(u64::try_from(bytes).unwrap_or(u64::MAX));
        self.code_allowance.set(0);
    }

    /// Counts a trace of `bytes`.
    pub(crate) fn hold_trace(&self, bytes: usize) -> HeldTrace {
        let held = HeldTrace {
            traces: self.traces.clone(),
            bytes: Cell::new(0),
        };
        held.resize(bytes);
        held
    }

    /// Whether the traces take more than the limit.
    #[inline]
    pub(crate) fn traces_exceed_limit(&self) -> bool {
        self.traces.get() > self.limit.get()
    }

    /// Whether the text of a walk through nested values, such as that of
    /// `print_r()`, takes more than the limit.
    pub(crate) fn is_less_than(&self, text: usize) -> bool {
        self.limit.get() < text as u64
    }

    /// Whether `bytes` of code more would take more than the limit.
    /// `running` measures the code that runs now, and is asked only when
    /// enough has started since the last time.
    pub(crate) fn code_exceeds_limit(&self, bytes: u64, running: impl FnOnce() -> u64) -> bool {
        if let Some(left) = self.code_allowance.get().checked_sub(bytes) {
            self.code_allowance.set(left);
            return false;
        }
        let limit = self.limit.get();
        let Some(left) = limit.checked_sub(running() + bytes) else {
            self.code_allowance.set(0);
            return true;
        };
        // Close to the limit, not again for each file.
        self.code_allowance.set(left.max(limit / 16));
        false
    }

    /// The message of the fatal error.
    #[cold]
    pub(crate) fn message(&self) -> String {
        // PHP asks the system for memory in pieces of this size.
        format!(
            "Allowed memory size of {} bytes exhausted (tried to allocate 2097152 bytes)",
            self.limit.get()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traces_count_while_they_exist() {
        let memory = RecursionMemory::new();
        memory.set_limit(1000);
        let first = memory.hold_trace(600);
        assert!(!memory.traces_exceed_limit());
        let second = memory.hold_trace(300);
        second.resize(500);
        assert!(memory.traces_exceed_limit());
        drop(first);
        assert!(!memory.traces_exceed_limit());
        drop(second);
        assert_eq!(memory.traces.get(), 0);
        assert_eq!(memory.fresh().limit.get(), 1000);
    }

    #[test]
    fn code_counts_while_it_runs() {
        let memory = RecursionMemory::new();
        memory.set_limit(1000);
        // One file after another, each at an end before the next.
        for _ in 0..100 {
            assert!(!memory.code_exceeds_limit(400, || 0));
        }
        let mut running = 0;
        while !memory.code_exceeds_limit(100, || running) {
            running += 100;
        }
        assert!((900..=1100).contains(&running), "{running}");
        memory.set_limit(-1);
        assert!(!memory.code_exceeds_limit(100, || running));
    }
}
