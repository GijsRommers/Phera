//! Per-request memory accounting and `memory_limit` enforcement in safe Rust.
//!
//! Each running request installs its [`BudgetSnapshot`] into a thread-local
//! cell for the duration of a single Tokio `poll`. Concurrent async requests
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

thread_local! {
    static ACTIVE: Cell<BudgetSnapshot> = const { Cell::new(BudgetSnapshot::UNTRACKED) };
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
        let previous = ACTIVE.get();
        if previous.id != current.id {
            current.array_tag = acquire_tag(current.id, current.array_tag);
            ACTIVE.set(current);
        }
        Self { state, previous }
    }
}

impl Drop for ActiveGuard {
    #[inline]
    fn drop(&mut self) {
        // Re-entering the same request must not roll back its allocations.
        if self.previous.id != self.state.get().id {
            let updated = ACTIVE.replace(self.previous);
            unpin_tag(updated.array_tag);
            self.state.set(updated);
        }
    }
}

/// Keep the inactive copy in sync on configuration changes. During a poll
/// allocations update only the thread-local copy.
fn update(state: &Cell<BudgetSnapshot>, change: impl FnOnce(&mut BudgetSnapshot)) {
    let mut snapshot = current_for(state);
    change(&mut snapshot);
    state.set(snapshot);
    if snapshot.id != 0 && snapshot.id == active_id() {
        ACTIVE.set(snapshot);
    }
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
    let active = ACTIVE.get();
    let stored = state.get();
    if active.id != 0 && active.id == stored.id {
        active
    } else {
        stored
    }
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
    ACTIVE.get().id
}

/// Returns whether the active request has exceeded `memory_limit`.
#[inline(always)]
pub fn is_exceeded() -> bool {
    ACTIVE.get().exceeded != 0
}

/// Returns the failed allocation size if the active request exceeded its limit.
#[inline(always)]
pub fn exceeded_alloc() -> Option<u64> {
    let alloc = ACTIVE.get().exceeded;
    (alloc != 0).then_some(alloc)
}

/// Returns the active request's current tracked usage in bytes.
#[inline]
pub fn active_used() -> u64 {
    ACTIVE.get().used
}

impl BudgetSnapshot {
    #[inline]
    fn fail(&mut self, bytes: u64) {
        if self.exceeded == 0 {
            self.exceeded = bytes.max(1);
        }
    }

    #[inline]
    fn add(&mut self, bytes: u64) {
        self.used = self.used.saturating_add(bytes);
        self.peak = self.peak.max(self.used);
        if self.used > self.limit {
            self.fail(bytes);
        }
    }

    #[inline]
    fn resize(&mut self, owned: bool, old: usize, new: usize) {
        let old = if owned { old } else { 0 };
        if new > old {
            self.add((new - old) as u64);
        } else {
            self.used = self.used.saturating_sub((old - new) as u64);
        }
    }
}

/// Even unlimited requests need the live count for memory_get_usage and
/// a subsequent ini_set. Their limit comparison never needs a special case.
#[inline]
pub(crate) fn charge(bytes: usize) -> u64 {
    let mut b = ACTIVE.get();
    if b.id == 0 || bytes == 0 {
        return 0;
    }
    b.add(bytes as u64);
    ACTIVE.set(b);
    b.id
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
    let mut b = ACTIVE.get();
    if b.limit == u64::MAX {
        return Some(preferred);
    }
    let credit = if owner == b.id { old } else { 0 };
    let available = b.limit.saturating_sub(b.used.saturating_sub(credit as u64));
    if preferred as u64 <= available {
        Some(preferred)
    } else if needed as u64 <= available {
        Some(needed)
    } else {
        b.fail(needed.saturating_sub(credit) as u64);
        ACTIVE.set(b);
        None
    }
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
    let mut b = ACTIVE.get();
    if b.id != 0 {
        b.resize(*owner == b.id, old, data.capacity());
        *owner = b.id;
        ACTIVE.set(b);
    }
    true
}

#[inline]
pub fn release_for(owner: u64, bytes: usize) {
    if owner != 0 && bytes != 0 && active_id() == owner {
        let mut b = ACTIVE.get();
        b.used = b.used.saturating_sub(bytes as u64);
        ACTIVE.set(b);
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
        let mut b = ACTIVE.get();
        if b.id != 0 {
            b.resize(self.owner == b.id, self.bytes, bytes);
            self.owner = b.id;
            self.bytes = bytes;
            ACTIVE.set(b);
        }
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
    static TAGS: [Cell<(u64, usize)>; 127] = const { [const { Cell::new((0, 0)) }; 127] };
    static FREE: Cell<u128> = const { Cell::new((1_u128 << 127) - 2) };
    static EXTRA: RefCell<HashMap<usize, u64>> = RefCell::default();
}

fn acquire_tag(id: u64, previous: u8) -> u8 {
    if id == 0 || previous == OVERFLOW {
        return previous;
    }
    TAGS.with(|slots| {
        let slot = &slots[previous as usize];
        let (owner, count) = slot.get();
        if owner == id && count != 0 {
            slot.set((id, count + 1));
            return previous;
        }
        let free = FREE.get();
        if free == 0 {
            return OVERFLOW;
        }
        let tag = free.trailing_zeros() as u8;
        FREE.set(free & (free - 1));
        slots[tag as usize].set((id, 1));
        tag
    })
}

#[inline]
fn unpin_tag(tag: u8) {
    if tag != 0 && tag != OVERFLOW {
        TAGS.with(|slots| {
            let slot = &slots[tag as usize];
            let (id, count) = slot.get();
            slot.set((id, count - 1));
            if count == 1 {
                FREE.set(FREE.get() | (1_u128 << tag));
            }
        });
    }
}

#[inline]
pub(crate) fn charge_array(bytes: usize, address: usize) -> u8 {
    let owner = charge(bytes);
    if owner == 0 {
        return 0;
    }
    let tag = ACTIVE.get().array_tag;
    if tag == OVERFLOW {
        EXTRA.with_borrow_mut(|extra| extra.insert(address, owner));
    } else {
        TAGS.with(|slots| {
            let slot = &slots[tag as usize];
            slot.set((owner, slot.get().1 + 1));
        });
    }
    tag
}

#[inline]
pub(crate) fn release_array(tag: u8, bytes: usize, address: usize) {
    let active = ACTIVE.get();
    let owned = if tag == OVERFLOW {
        EXTRA
            .try_with(|extra| extra.borrow_mut().remove(&address))
            .ok()
            .flatten()
            == Some(active.id)
    } else {
        unpin_tag(tag);
        tag != 0 && tag == active.array_tag
    };
    if owned {
        ACTIVE.set(BudgetSnapshot {
            used: active.used.saturating_sub(bytes as u64),
            ..active
        });
    }
}

/// A backing store moved or changed capacity. No ownership work is
/// necessary for a resize by the request holding the tag.
pub(crate) fn resize_array(tag: u8, old: (usize, usize), new: (usize, usize)) -> u8 {
    let mut b = ACTIVE.get();
    if tag != 0 && tag != OVERFLOW && tag == b.array_tag && new.0 != 0 {
        b.resize(true, old.0, new.0);
        ACTIVE.set(b);
        tag
    } else {
        if tag != 0 {
            release_array(tag, old.0, old.1);
        }
        charge_array(new.0, new.1)
    }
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
        let source = Rc::new(source);
        let mut copy = Rc::clone(&source);
        assert_eq!(active_used(), source.heap_bytes() as u64);
        for i in 256..2048 {
            let (slot, added) = copy.separate().element_or_null(KeyRef::Int(i));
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
        let mut s = ACTIVE.get();
        s.exceeded = 0;
        ACTIVE.set(s);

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
