//! Per-request memory accounting and `memory_limit` enforcement in safe Rust.
//!
//! Each running request installs its [`BudgetSnapshot`] into a thread-local
//! budget for the duration of a single Tokio `poll`. Concurrent async requests
//! on the same worker thread swap their budgets cleanly without sharing state.
//!
//! Every heap allocation records a non-zero request owner (`u64` for heap
//! strings and VM buffers, or a non-zero 7-bit tag for [`PhpArray`]). Drops
//! only release memory from the matching active request, so snapshot boot
//! allocations (`owner == 0`) or values outliving their request never corrupt
//! another request's counter.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Default PHP `memory_limit` (128 MiB).
pub const DEFAULT_LIMIT: u64 = 128 * 1024 * 1024;

/// Zend allocates its heap in 2 MiB segments and reports at least one segment
/// as current usage when rejecting `ini_set('memory_limit', ...)`.
pub const MIN_REAL_USAGE: u64 = 2 * 1024 * 1024;

/// Estimate the PHP object header and handle separately from its payload.
/// ObjectIds already tracks their lifetime, including references in SPL
/// containers. Counting Rust's entire Object here would also include
/// implementation-specific fields that Zend does not allocate per object.
pub const OBJECT_BYTES: u64 = 64;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Allocates a globally unique non-zero request id.
#[inline]
pub fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// Snapshot of one request's tracked memory state.
#[derive(Clone, Copy, Debug)]
pub struct BudgetSnapshot {
    /// Non-zero request id, or `0` when no request budget is active.
    pub id: u64,
    array_tag: u8,
    /// Configured `memory_limit` in bytes (`u64::MAX` for unlimited / `-1`).
    pub limit: u64,
    /// Live bytes currently charged by heap strings, arrays, and buffers.
    pub used: u64,
    /// Peak `used` observed since start or the last reset.
    pub peak: u64,
    /// Non-zero attempted allocation size when `memory_limit` was exceeded.
    pub exceeded: u64,
}

impl BudgetSnapshot {
    pub const UNTRACKED: Self = Self {
        id: 0,
        array_tag: 0,
        limit: u64::MAX,
        used: 0,
        peak: 0,
        exceeded: 0,
    };

    pub fn new(limit: u64) -> Self {
        Self {
            id: next_id(),
            array_tag: 0,
            limit,
            used: 0,
            peak: 0,
            exceeded: 0,
        }
    }
}

// Copy a snapshot at poll boundaries. Allocation and drop touch individual
// fields in place, including the pin count for an array's tag.
struct ActiveBudget {
    id: Cell<u64>,
    array_tag: Cell<u8>,
    limit: Cell<u64>,
    used: Cell<u64>,
    peak: Cell<u64>,
    exceeded: Cell<u64>,
    pins: [Cell<usize>; OVERFLOW as usize],
    owners: [Cell<u64>; OVERFLOW as usize],
    free: Cell<u128>,
}

thread_local! {
    static ACTIVE: ActiveBudget = const { ActiveBudget::new(BudgetSnapshot::UNTRACKED) };
}

impl ActiveBudget {
    const fn new(initial: BudgetSnapshot) -> Self {
        Self {
            id: Cell::new(initial.id),
            array_tag: Cell::new(initial.array_tag),
            limit: Cell::new(initial.limit),
            used: Cell::new(initial.used),
            peak: Cell::new(initial.peak),
            exceeded: Cell::new(initial.exceeded),
            pins: [const { Cell::new(0) }; OVERFLOW as usize],
            owners: [const { Cell::new(0) }; OVERFLOW as usize],
            // Zero is untracked. Tags 1 through 126 are initially free.
            free: Cell::new((1_u128 << OVERFLOW) - 2),
        }
    }

    fn snapshot(&self) -> BudgetSnapshot {
        BudgetSnapshot {
            id: self.id.get(),
            array_tag: self.array_tag.get(),
            limit: self.limit.get(),
            used: self.used.get(),
            peak: self.peak.get(),
            exceeded: self.exceeded.get(),
        }
    }

    fn install(&self, snapshot: BudgetSnapshot) {
        self.id.set(snapshot.id);
        self.array_tag.set(snapshot.array_tag);
        self.limit.set(snapshot.limit);
        self.used.set(snapshot.used);
        self.peak.set(snapshot.peak);
        self.exceeded.set(snapshot.exceeded);
    }
}

/// Restores the previous thread-local budget and saves the updated one back
/// into the request's shared `Cell` when leaving a poll (including on panic).
pub struct ActiveGuard {
    state: Rc<Cell<BudgetSnapshot>>,
    previous: BudgetSnapshot,
}

impl ActiveGuard {
    #[inline]
    pub fn enter(state: Rc<Cell<BudgetSnapshot>>) -> Self {
        let mut current = state.get();
        let previous = ACTIVE.with(|b| {
            let previous = b.snapshot();
            if previous.id != current.id {
                current.array_tag = b.acquire_tag(current.id, current.array_tag);
                b.install(current);
            }
            previous
        });
        Self { state, previous }
    }
}

impl Drop for ActiveGuard {
    #[inline]
    fn drop(&mut self) {
        // Re-entering the same request must not roll back its allocations.
        if self.previous.id != self.state.get().id {
            ACTIVE.with(|b| {
                self.state.set(b.snapshot());
                b.unpin_tag(b.array_tag.get());
                b.install(self.previous);
            });
        }
    }
}

/// Keep the inactive copy in sync on configuration changes. During a poll
/// allocations update only the thread-local copy.
fn update(state: &Cell<BudgetSnapshot>, change: impl FnOnce(&mut BudgetSnapshot)) {
    ACTIVE.with(|b| {
        let stored = state.get();
        let active = stored.id != 0 && b.id.get() == stored.id;
        let mut snapshot = if active { b.snapshot() } else { stored };
        change(&mut snapshot);
        state.set(snapshot);
        if active {
            b.install(snapshot);
        }
    });
}

pub fn set_limit(state: &Cell<BudgetSnapshot>, limit: u64) {
    update(state, |snapshot| {
        snapshot.limit = limit;
        if limit == u64::MAX {
            snapshot.exceeded = 0;
        }
    });
}

#[inline]
pub fn current_for(state: &Cell<BudgetSnapshot>) -> BudgetSnapshot {
    let stored = state.get();
    ACTIVE.with(|b| {
        if stored.id != 0 && b.id.get() == stored.id {
            b.snapshot()
        } else {
            stored
        }
    })
}

pub fn clear_exceeded_for(state: &Cell<BudgetSnapshot>) {
    update(state, |snapshot| snapshot.exceeded = 0);
}

pub fn reset_peak_for(state: &Cell<BudgetSnapshot>, extra: u64) {
    update(state, |snapshot| {
        snapshot.peak = snapshot.used.saturating_add(extra)
    });
}

pub fn note_peak_for(state: &Cell<BudgetSnapshot>, total: u64) {
    if total > current_for(state).peak {
        update(state, |snapshot| snapshot.peak = total);
    }
}

/// Returns the non-zero active request id, or `0` if untracked.
#[inline(always)]
pub fn active_id() -> u64 {
    ACTIVE.with(|b| b.id.get())
}

/// Returns whether the active request has exceeded `memory_limit`.
#[inline(always)]
pub fn is_exceeded() -> bool {
    ACTIVE.with(|b| b.exceeded.get()) != 0
}

/// Returns the failed allocation size if the active request exceeded its limit.
#[inline(always)]
pub fn exceeded_alloc() -> Option<u64> {
    let alloc = ACTIVE.with(|b| b.exceeded.get());
    (alloc != 0).then_some(alloc)
}

/// Returns the active request's current tracked usage in bytes.
#[inline]
pub fn active_used() -> u64 {
    ACTIVE.with(|b| b.used.get())
}

impl ActiveBudget {
    #[cold]
    fn fail(&self, bytes: u64) {
        if self.exceeded.get() == 0 {
            self.exceeded.set(bytes.max(1));
        }
    }

    #[inline]
    fn add(&self, bytes: u64) {
        let used = self.used.get().saturating_add(bytes);
        self.used.set(used);
        if used > self.peak.get() {
            self.peak.set(used);
        }
        // Unlimited requests still expose usage and can enable a limit.
        // No used count can exceed the u64::MAX sentinel.
        if used > self.limit.get() {
            self.fail(bytes);
        }
    }

    #[inline]
    fn release(&self, bytes: usize) {
        self.used.set(self.used.get().saturating_sub(bytes as u64));
    }

    #[inline]
    fn resize(&self, owned: bool, old: usize, new: usize) {
        let old = if owned { old } else { 0 };
        if new > old {
            self.add((new - old) as u64);
        } else {
            self.release(old - new);
        }
    }
}

#[inline]
pub(crate) fn charge(bytes: usize) -> u64 {
    if bytes == 0 {
        return 0;
    }
    ACTIVE.with(|b| {
        let id = b.id.get();
        if id != 0 {
            b.add(bytes as u64);
        }
        id
    })
}

#[cfg(test)]
fn try_reserve(bytes: usize) -> Option<u64> {
    growth_capacity(0, 0, bytes, bytes)?;
    Some(charge(bytes))
}

/// Use the preferred growth policy when possible, but fall back to the
/// exact size if the spare capacity alone would cross the limit.
#[inline]
pub(crate) fn growth_capacity(
    owner: u64,
    old: usize,
    needed: usize,
    preferred: usize,
) -> Option<usize> {
    ACTIVE.with(|b| {
        let limit = b.limit.get();
        if limit == u64::MAX {
            return Some(preferred);
        }
        let credit = if owner == b.id.get() { old } else { 0 };
        let available = limit.saturating_sub(b.used.get().saturating_sub(credit as u64));
        if preferred as u64 <= available {
            Some(preferred)
        } else if needed as u64 <= available {
            Some(needed)
        } else {
            b.fail(needed.saturating_sub(credit) as u64);
            None
        }
    })
}

/// Called only when a string or output buffer has exhausted its capacity.
pub fn reserve_bytes(data: &mut Vec<u8>, owner: &mut u64, extra: usize) -> bool {
    let old = data.capacity();
    let needed = data.len().saturating_add(extra);
    let preferred = needed.max(old.saturating_mul(2)).max(8);
    let Some(target) = growth_capacity(*owner, old, needed, preferred) else {
        return false;
    };
    if data.try_reserve_exact(target - data.len()).is_err() {
        return false;
    }
    ACTIVE.with(|b| {
        let id = b.id.get();
        if id != 0 {
            b.resize(*owner == id, old, data.capacity());
            *owner = id;
        }
    });
    true
}

#[inline]
pub fn release_for(owner: u64, bytes: usize) {
    if owner != 0 && bytes != 0 {
        ACTIVE.with(|b| {
            if b.id.get() == owner {
                b.release(bytes);
            }
        });
    }
}

/// A native container's own backing allocation. The values in it account
/// for their own storage, so this covers only the container's capacity.
#[derive(Default)]
pub struct CapacityCharge {
    owner: u64,
    bytes: usize,
}

impl CapacityCharge {
    pub fn resize(&mut self, bytes: usize) {
        ACTIVE.with(|b| {
            let id = b.id.get();
            if id != 0 {
                b.resize(self.owner == id, self.bytes, bytes);
                self.owner = id;
                self.bytes = bytes;
            }
        });
    }
}

impl Drop for CapacityCharge {
    fn drop(&mut self) {
        release_for(self.owner, self.bytes);
    }
}

// A tag is leased while its request is polling or any array still
// holds it. Request numbers modulo 127 would let a late snapshot drop
// subtract another request's allocation. Only exceptionally crowded
// workers need the overflow table, keyed by the backing allocation.
const OVERFLOW: u8 = 127;
thread_local! {
    static EXTRA: RefCell<HashMap<usize, u64>> = RefCell::default();
}

impl ActiveBudget {
    fn acquire_tag(&self, id: u64, previous: u8) -> u8 {
        if id == 0 || previous == OVERFLOW {
            return previous;
        }
        let pins = &self.pins[previous as usize];
        if self.owners[previous as usize].get() == id && pins.get() != 0 {
            pins.set(pins.get() + 1);
            return previous;
        }
        let free = self.free.get();
        if free == 0 {
            return OVERFLOW;
        }
        let tag = free.trailing_zeros() as u8;
        self.free.set(free & (free - 1));
        self.owners[tag as usize].set(id);
        self.pins[tag as usize].set(1);
        tag
    }

    #[inline]
    fn unpin_tag(&self, tag: u8) {
        if tag != 0 && tag != OVERFLOW {
            let pins = &self.pins[tag as usize];
            let count = pins.get() - 1;
            pins.set(count);
            if count == 0 {
                self.free.set(self.free.get() | (1_u128 << tag));
            }
        }
    }

    #[inline]
    fn charge_array(&self, bytes: usize, address: usize) -> u8 {
        let tag = self.array_tag.get();
        if tag == 0 || bytes == 0 {
            return 0;
        }
        self.add(bytes as u64);
        if tag == OVERFLOW {
            track_overflow(address, self.id.get());
        } else {
            let pins = &self.pins[tag as usize];
            pins.set(pins.get() + 1);
        }
        tag
    }

    #[inline]
    fn release_array(&self, tag: u8, bytes: usize, address: usize) {
        let owned = if tag == OVERFLOW {
            release_overflow(address, self.id.get())
        } else {
            self.unpin_tag(tag);
            tag != 0 && tag == self.array_tag.get()
        };
        if owned {
            self.release(bytes);
        }
    }
}

#[cold]
fn track_overflow(address: usize, owner: u64) {
    EXTRA.with_borrow_mut(|extra| extra.insert(address, owner));
}

#[cold]
fn release_overflow(address: usize, owner: u64) -> bool {
    EXTRA
        .try_with(|extra| extra.borrow_mut().remove(&address))
        .ok()
        .flatten()
        == Some(owner)
}

#[inline]
pub(crate) fn charge_array(bytes: usize, address: usize) -> u8 {
    ACTIVE.with(|b| b.charge_array(bytes, address))
}

#[inline]
pub(crate) fn release_array(tag: u8, bytes: usize, address: usize) {
    ACTIVE.with(|b| b.release_array(tag, bytes, address));
}

/// A backing store moved or changed capacity. No ownership work is
/// necessary for a resize by the request holding the tag.
pub(crate) fn resize_array(tag: u8, old: (usize, usize), new: (usize, usize)) -> u8 {
    ACTIVE.with(|b| {
        if tag != 0 && tag != OVERFLOW && tag == b.array_tag.get() && new.0 != 0 {
            b.resize(true, old.0, new.0);
            tag
        } else {
            if tag != 0 {
                b.release_array(tag, old.0, old.1);
            }
            b.charge_array(new.0, new.1)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_isolates_nested_and_swapped_budgets() {
        let a = Rc::new(Cell::new(BudgetSnapshot::new(1000)));
        let b = Rc::new(Cell::new(BudgetSnapshot::new(500)));

        let ga = ActiveGuard::enter(a.clone());
        let oa = try_reserve(600).unwrap();
        assert_ne!(oa, 0);
        assert_eq!(active_used(), 600);

        {
            let gb = ActiveGuard::enter(b.clone());
            assert_eq!(active_used(), 0);
            assert!(try_reserve(600).is_none());
            assert_eq!(exceeded_alloc(), Some(600));
            drop(gb);
        }

        // Back in A: unaffected by B.
        assert_eq!(active_used(), 600);
        assert_eq!(exceeded_alloc(), None);
        // Releasing B's owner while A is active does nothing.
        release_for(b.get().id, 600);
        assert_eq!(active_used(), 600);
        release_for(oa, 600);
        assert_eq!(active_used(), 0);
        drop(ga);
        assert_eq!(active_id(), 0);
    }

    #[test]
    fn array_charge_and_failure_survive_poll_boundaries() {
        use crate::PhpArray;

        let budget = Rc::new(Cell::new(BudgetSnapshot::new(u64::MAX)));
        let array = {
            let _guard = ActiveGuard::enter(budget.clone());
            let array = PhpArray::with_capacity(2);
            let bytes = array.heap_bytes() as u64;
            set_limit(&budget, bytes);
            assert!(try_reserve(1).is_none());
            array
        };
        let saved = budget.get();
        assert_eq!(saved.used, array.heap_bytes() as u64);
        assert_eq!(saved.peak, saved.used);
        assert_eq!(saved.limit, saved.used);
        assert_eq!(saved.exceeded, 1);
        assert_eq!(active_used(), 0);

        let _guard = ActiveGuard::enter(budget.clone());
        assert_eq!(exceeded_alloc(), Some(1));
        set_limit(&budget, u64::MAX);
        assert!(!is_exceeded());
        drop(array);
        assert_eq!(active_used(), 0);
        assert_eq!(current_for(&budget).peak, saved.peak);
    }

    #[test]
    fn retained_arrays_do_not_alias_another_request_after_tag_exhaustion() {
        use crate::{PhpArray, Value};

        let mut retained = Vec::new();
        for _ in 0..140 {
            let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(65536))));
            retained.push(PhpArray::with_capacity(64));
        }
        let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(65536))));
        let mut current = PhpArray::with_capacity(64);
        for i in 0..100 {
            current.push(Value::Int(i)).unwrap();
        }
        drop(retained);
        assert_eq!(active_used(), current.heap_bytes() as u64);
        drop(current);
        assert_eq!(active_used(), 0);
    }

    #[test]
    fn growth_at_the_limit_uses_only_the_required_capacity() {
        use crate::PhpString;

        let budget = Rc::new(Cell::new(BudgetSnapshot::new(1536)));
        let _guard = ActiveGuard::enter(budget);
        let mut text = PhpString::filled(1024, |b| b.fill(b'x')).unwrap();
        assert!(text.try_append_growing(&[b'y'; 512]));
        assert_eq!(text.len(), 1536);
        assert_eq!(active_used(), 1536);
        assert!(!is_exceeded());
        assert!(!text.try_append_growing(b"z"));
        assert_eq!(text.len(), 1536);
        assert_eq!(exceeded_alloc(), Some(1));
        drop(text);
        assert_eq!(active_used(), 0);
    }

    #[test]
    fn unlimited_usage_is_live_when_a_limit_is_enabled() {
        use crate::PhpString;

        let budget = Rc::new(Cell::new(BudgetSnapshot::new(u64::MAX)));
        let _guard = ActiveGuard::enter(budget.clone());
        let text = PhpString::filled(1024, |_| {}).unwrap();
        set_limit(&budget, 1536);
        assert!(PhpString::filled(1024, |_| {}).is_none());
        assert_eq!(active_used(), 1024);
        drop(text);
        assert_eq!(active_used(), 0);
    }

    #[test]
    fn array_separation_and_nested_writes_balance_capacity() {
        use crate::{ArrayKey, KeyRef, PhpArray, Value};

        let budget = Rc::new(Cell::new(BudgetSnapshot::new(1024 * 1024)));
        let _guard = ActiveGuard::enter(budget);
        let mut source = PhpArray::from_values((0..256).map(Value::Int), 256);
        source.insert(ArrayKey::str("key"), Value::Int(0));
        let source = crate::Shared::new(source);
        let mut copy = crate::Shared::clone(&source);
        assert_eq!(active_used(), source.heap_bytes() as u64);
        for i in 256..2048 {
            let (slot, added) =
                crate::PhpArray::separate(&mut copy).element_or_null(KeyRef::Int(i));
            assert!(added);
            *slot = Value::Int(i);
            assert_eq!(
                active_used(),
                (source.heap_bytes() + copy.heap_bytes()) as u64
            );
        }
        drop(copy);
        assert_eq!(active_used(), source.heap_bytes() as u64);
        drop(source);
        assert_eq!(active_used(), 0);
    }

    #[test]
    fn strings_and_arrays_balance_on_drop_and_block_oversized() {
        use crate::{ArrayKey, PhpArray, PhpString, Value};

        let budget = Rc::new(Cell::new(BudgetSnapshot::new(64 * 1024)));
        let _guard = ActiveGuard::enter(budget);

        // Oversized string is rejected before allocating.
        assert!(PhpString::filled(128 * 1024, |_| {}).is_none());
        assert_eq!(exceeded_alloc(), Some(128 * 1024));
        assert_eq!(active_used(), 0);
        ACTIVE.with(|b| b.exceeded.set(0));

        // Normal heap string grows and releases back to 0.
        let mut text = PhpString::filled(1024, |b| b.fill(b'a')).unwrap();
        assert!(active_used() >= 1024);
        text.push_bytes(&[b'b'; 2048]);
        assert!(active_used() >= 3072);
        drop(text);
        assert_eq!(active_used(), 0);

        // Arrays grow from list to map with index and release back to 0.
        let mut array = PhpArray::new();
        for i in 0..32i64 {
            array.push(Value::Int(i)).unwrap();
        }
        assert!(active_used() > 0);
        array.insert(ArrayKey::str("key"), Value::Int(1));
        assert!(active_used() > 0);
        drop(array);
        assert_eq!(active_used(), 0);
    }
}
