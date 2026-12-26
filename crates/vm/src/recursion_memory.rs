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

use phera_value::memory::{self, BudgetSnapshot, DEFAULT_LIMIT, MIN_REAL_USAGE, OBJECT_BYTES};

/// The traces of ordinary code are shorter, and not counted.
pub(crate) const LONG_TRACE: usize = 256;

/// Default allocation size reported when no specific allocation size triggered exhaustion.
const DEFAULT_EXHAUSTED_ALLOC: u64 = 2_097_152;

pub(crate) struct RecursionMemory {
    /// `u64::MAX` for no limit.
    limit: Cell<u64>,
    /// Shared per-request allocation ledger activated during each async poll.
    budget: Rc<Cell<BudgetSnapshot>>,
    /// What the long traces take that exist now.
    traces: Rc<Cell<u64>>,
    /// How many bytes of code may start before the running code is measured
    /// again.
    code_allowance: Cell<u64>,
    /// Whether this request ended due to `memory_limit` exhaustion.
    exhausted: Cell<bool>,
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
            budget: Rc::new(Cell::new(BudgetSnapshot::new(DEFAULT_LIMIT))),
            traces: Rc::default(),
            code_allowance: Cell::new(0),
            exhausted: Cell::new(false),
        }
    }

    /// The same limit, for another request.
    pub(crate) fn fresh(&self) -> Self {
        let limit = self.limit.get();
        let fresh = Self::new();
        fresh.set_limit_u64(limit);
        fresh
    }

    /// Shared budget handle activated during request polling.
    pub(crate) fn budget(&self) -> Rc<Cell<BudgetSnapshot>> {
        self.budget.clone()
    }

    /// `ini_set('memory_limit', ...)`; -1 is no limit.
    pub(crate) fn set_limit(&self, bytes: i64) {
        self.set_limit_u64(u64::try_from(bytes).unwrap_or(u64::MAX));
    }

    fn set_limit_u64(&self, limit: u64) {
        self.limit.set(limit);
        memory::set_limit(&self.budget, limit);
        self.code_allowance.set(0);
    }

    /// Current limit in bytes (`u64::MAX` for unlimited).
    #[inline]
    pub(crate) fn limit(&self) -> u64 {
        self.limit.get()
    }

    /// Tracked live bytes including long traces, live objects, and VM buffers.
    #[inline]
    pub(crate) fn used_bytes(&self, live_objects: usize, extra_bytes: u64) -> u64 {
        let snapshot = memory::current_for(&self.budget);
        snapshot
            .used
            .saturating_add(self.traces.get())
            .saturating_add((live_objects as u64).saturating_mul(OBJECT_BYTES))
            .saturating_add(extra_bytes)
    }

    /// Current usage as PHP reports it when rejecting `ini_set('memory_limit', ...)`.
    pub(crate) fn real_usage_bytes(&self, live_objects: usize, extra_bytes: u64) -> u64 {
        self.used_bytes(live_objects, extra_bytes)
            .max(MIN_REAL_USAGE)
    }

    /// Peak tracked bytes observed in this request.
    pub(crate) fn peak_bytes(&self, live_objects: usize, extra_bytes: u64) -> u64 {
        let total = self.used_bytes(live_objects, extra_bytes);
        memory::note_peak_for(&self.budget, total);
        memory::current_for(&self.budget).peak.max(total)
    }

    /// Resets the peak usage high-water mark to the current usage.
    pub(crate) fn reset_peak(&self, live_objects: usize, extra_bytes: u64) {
        let extra = self
            .traces
            .get()
            .saturating_add((live_objects as u64).saturating_mul(OBJECT_BYTES))
            .saturating_add(extra_bytes);
        memory::reset_peak_for(&self.budget, extra);
    }

    /// Whether a tracked allocation already crossed `memory_limit`.
    #[inline]
    pub(crate) fn is_exceeded(&self) -> bool {
        if self.limit.get() == u64::MAX {
            return false;
        }
        memory::current_for(&self.budget).exceeded != 0
    }

    /// Whether total tracked memory (including objects, traces, and buffers) exceeds `limit`.
    #[inline]
    pub(crate) fn exceeds_limit(&self, live_objects: usize, extra_bytes: u64) -> bool {
        let limit = self.limit.get();
        if limit == u64::MAX {
            return false;
        }
        memory::current_for(&self.budget).exceeded != 0
            || self.used_bytes(live_objects, extra_bytes) > limit
    }

    /// Marks that this request terminated with a `memory_limit` fatal error.
    pub(crate) fn mark_exhausted(&self) {
        self.exhausted.set(true);
    }

    /// Whether this request terminated with a `memory_limit` fatal error.
    pub(crate) fn was_exhausted(&self) -> bool {
        self.exhausted.get()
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
        let alloc = match memory::current_for(&self.budget).exceeded {
            0 => DEFAULT_EXHAUSTED_ALLOC,
            bytes => bytes,
        };
        format!(
            "Allowed memory size of {} bytes exhausted (tried to allocate {alloc} bytes)",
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
