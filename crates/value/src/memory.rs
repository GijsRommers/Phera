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

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Default PHP `memory_limit` (128 MiB).
pub const DEFAULT_LIMIT: u64 = 128 * 1024 * 1024;

/// Zend allocates its heap in 2 MiB segments and reports at least one segment
/// as current usage when rejecting `ini_set('memory_limit', ...)`.
pub const MIN_REAL_USAGE: u64 = 2 * 1024 * 1024;

/// Estimated heap bytes per live [`crate::Object`] (`RcBox<Object>` + inline
/// slots + typical overhead). Checked lazily from `ObjectIds::live()` so
/// object allocation and drop pay zero per-object tracking cost.
pub const OBJECT_BYTES: u64 = 224;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Allocates a globally unique non-zero request id.
#[inline]
pub fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// Maps a non-zero request id into `1..=127` (preserving `0` as untracked).
#[inline(always)]
pub const fn id_to_tag(id: u64) -> u8 {
    if id == 0 {
        0
    } else {
        (((id - 1) % 127) + 1) as u8
    }
}

/// Snapshot of one request's tracked memory state.
#[derive(Clone, Copy, Debug)]
pub struct BudgetSnapshot {
    /// Non-zero request id, or `0` when no request budget is active.
    pub id: u64,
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
        limit: u64::MAX,
        used: 0,
        peak: 0,
        exceeded: 0,
    };

    pub fn new(limit: u64) -> Self {
        Self {
            id: next_id(),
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
        let current = state.get();
        let previous = ACTIVE.replace(current);
        Self { state, previous }
    }
}

impl Drop for ActiveGuard {
    #[inline]
    fn drop(&mut self) {
        let updated = ACTIVE.replace(self.previous);
        self.state.set(updated);
    }
}

/// Syncs a new `memory_limit` into `state` and, if currently active, into TLS.
pub fn set_limit(state: &Cell<BudgetSnapshot>, limit: u64) {
    let mut snapshot = state.get();
    snapshot.limit = limit;
    if limit == u64::MAX {
        snapshot.exceeded = 0;
    }
    state.set(snapshot);
    let mut active = ACTIVE.get();
    if active.id != 0 && active.id == snapshot.id {
        active.limit = limit;
        if limit == u64::MAX {
            active.exceeded = 0;
        }
        ACTIVE.set(active);
    }
}

/// Reads the freshest budget snapshot (from TLS when active, else `state`).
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

/// Clears the exceeded flag once a fatal error has been reported.
pub fn clear_exceeded_for(state: &Cell<BudgetSnapshot>) {
    let mut snapshot = state.get();
    snapshot.exceeded = 0;
    state.set(snapshot);
    let mut active = ACTIVE.get();
    if active.id != 0 && active.id == snapshot.id {
        active.exceeded = 0;
        ACTIVE.set(active);
    }
}

/// Resets `peak` to the current `used` for `memory_reset_peak_usage()`.
pub fn reset_peak_for(state: &Cell<BudgetSnapshot>, extra: u64) {
    let mut snapshot = current_for(state);
    snapshot.peak = snapshot.used.saturating_add(extra);
    state.set(snapshot);
    let mut active = ACTIVE.get();
    if active.id != 0 && active.id == snapshot.id {
        active.peak = active.used.saturating_add(extra);
        ACTIVE.set(active);
    }
}

/// Records `extra` bytes (e.g. live objects + traces) into `peak` if higher.
#[inline]
pub fn note_peak_for(state: &Cell<BudgetSnapshot>, total: u64) {
    let mut snapshot = current_for(state);
    if total > snapshot.peak {
        snapshot.peak = total;
        state.set(snapshot);
        let mut active = ACTIVE.get();
        if active.id != 0 && active.id == snapshot.id {
            if total > active.peak {
                active.peak = total;
            }
            ACTIVE.set(active);
        }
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

/// Charges `bytes` to the active request without failing allocation, returning
/// the owner id to record (`0` when untracked or `bytes == 0`).
/// If the new usage exceeds `limit`, records `exceeded = bytes`.
#[inline]
pub fn charge(bytes: usize) -> u64 {
    if bytes == 0 {
        return 0;
    }
    let mut b = ACTIVE.get();
    if b.id == 0 {
        return 0;
    }
    let amount = bytes as u64;
    let next = b.used.saturating_add(amount);
    b.used = next;
    if next > b.peak {
        b.peak = next;
    }
    if b.limit != u64::MAX && next > b.limit && b.exceeded == 0 {
        b.exceeded = amount.max(1);
    }
    ACTIVE.set(b);
    b.id
}

/// Checks whether the active request can accommodate `bytes` MORE **before**
/// allocating. On success, reserves `bytes` and returns `Ok(owner_id)` (which
/// is `0` when untracked or `bytes == 0`). On failure, marks `exceeded = bytes`
/// and returns `Err(())` without mutating `used`.
#[inline]
pub fn try_reserve(bytes: usize) -> Result<u64, ()> {
    if bytes == 0 {
        return Ok(0);
    }
    let mut b = ACTIVE.get();
    if b.id == 0 {
        return Ok(0);
    }
    let amount = bytes as u64;
    if b.limit != u64::MAX {
        match b.used.checked_add(amount) {
            Some(next) if next <= b.limit => {
                b.used = next;
                if next > b.peak {
                    b.peak = next;
                }
                ACTIVE.set(b);
                Ok(b.id)
            }
            _ => {
                b.exceeded = amount.max(1);
                ACTIVE.set(b);
                Err(())
            }
        }
    } else {
        let next = b.used.saturating_add(amount);
        b.used = next;
        if next > b.peak {
            b.peak = next;
        }
        ACTIVE.set(b);
        Ok(b.id)
    }
}

/// Like [`try_reserve`], but does not mark `exceeded` on failure so a caller
/// can fall back to a smaller exact reservation before failing.
#[inline]
pub fn try_reserve_soft(bytes: usize) -> Result<u64, ()> {
    if bytes == 0 {
        return Ok(0);
    }
    let mut b = ACTIVE.get();
    if b.id == 0 {
        return Ok(0);
    }
    let amount = bytes as u64;
    if b.limit != u64::MAX {
        match b.used.checked_add(amount) {
            Some(next) if next <= b.limit => {
                b.used = next;
                if next > b.peak {
                    b.peak = next;
                }
                ACTIVE.set(b);
                Ok(b.id)
            }
            _ => Err(()),
        }
    } else {
        let next = b.used.saturating_add(amount);
        b.used = next;
        if next > b.peak {
            b.peak = next;
        }
        ACTIVE.set(b);
        Ok(b.id)
    }
}

/// Checks whether growing an allocation owned by `owner` from `old_cap` to
/// `needed` bytes fits within `memory_limit`, without changing `used`.
/// Used as a pre-flight check before `Vec` reallocates/doubles.
#[inline]
pub fn can_grow(owner: u64, old_cap: usize, needed: usize) -> bool {
    let mut b = ACTIVE.get();
    if b.id == 0 || b.limit == u64::MAX {
        return true;
    }
    let base = if owner != 0 && owner == b.id {
        b.used.saturating_sub(old_cap as u64)
    } else {
        b.used
    };
    let delta = if owner != 0 && owner == b.id {
        needed.saturating_sub(old_cap) as u64
    } else {
        needed as u64
    };
    match base.checked_add(needed as u64) {
        Some(next) if next <= b.limit => true,
        _ => {
            b.exceeded = delta.max(1);
            ACTIVE.set(b);
            false
        }
    }
}

/// Adjusts accounting after a heap allocation owned by `owner` changed from
/// `old_cap` to `new_cap` bytes. Updates `*owner` when ownership transfers to
/// the active request.
#[inline]
pub fn record_resize(owner: &mut u64, old_cap: usize, new_cap: usize) {
    let mut b = ACTIVE.get();
    if b.id == 0 {
        return;
    }
    let old_owner = *owner;
    if old_owner != 0 && old_owner == b.id {
        if new_cap >= old_cap {
            let delta = (new_cap - old_cap) as u64;
            let next = b.used.saturating_add(delta);
            b.used = next;
            if next > b.peak {
                b.peak = next;
            }
            if b.limit != u64::MAX && next > b.limit && b.exceeded == 0 {
                b.exceeded = delta.max(1);
            }
        } else {
            b.used = b.used.saturating_sub((old_cap - new_cap) as u64);
        }
        if new_cap == 0 {
            *owner = 0;
        }
        ACTIVE.set(b);
    } else if new_cap != 0 {
        let amount = new_cap as u64;
        let next = b.used.saturating_add(amount);
        b.used = next;
        if next > b.peak {
            b.peak = next;
        }
        if b.limit != u64::MAX && next > b.limit && b.exceeded == 0 {
            b.exceeded = amount.max(1);
        }
        *owner = b.id;
        ACTIVE.set(b);
    }
}

/// Same as [`record_resize`] using a 7-bit request tag (for [`crate::PhpArray`]).
#[inline]
pub fn record_resize_tag(tag: &mut u8, old_bytes: usize, new_bytes: usize) {
    let mut b = ACTIVE.get();
    if b.id == 0 {
        return;
    }
    let active_tag = id_to_tag(b.id);
    if *tag != 0 && *tag == active_tag {
        if new_bytes >= old_bytes {
            let delta = (new_bytes - old_bytes) as u64;
            let next = b.used.saturating_add(delta);
            b.used = next;
            if next > b.peak {
                b.peak = next;
            }
            if b.limit != u64::MAX && next > b.limit && b.exceeded == 0 {
                b.exceeded = delta.max(1);
            }
        } else {
            b.used = b.used.saturating_sub((old_bytes - new_bytes) as u64);
        }
        if new_bytes == 0 {
            *tag = 0;
        }
        ACTIVE.set(b);
    } else if new_bytes != 0 {
        let amount = new_bytes as u64;
        let next = b.used.saturating_add(amount);
        b.used = next;
        if next > b.peak {
            b.peak = next;
        }
        if b.limit != u64::MAX && next > b.limit && b.exceeded == 0 {
            b.exceeded = amount.max(1);
        }
        *tag = active_tag;
        ACTIVE.set(b);
    }
}

/// Pre-flight check for growing an array allocation tagged with `tag`.
#[inline]
pub fn can_grow_tag(tag: u8, old_bytes: usize, needed_bytes: usize) -> bool {
    let mut b = ACTIVE.get();
    if b.id == 0 || b.limit == u64::MAX {
        return true;
    }
    let active_tag = id_to_tag(b.id);
    let owned = tag != 0 && tag == active_tag;
    let base = if owned {
        b.used.saturating_sub(old_bytes as u64)
    } else {
        b.used
    };
    let delta = if owned {
        needed_bytes.saturating_sub(old_bytes) as u64
    } else {
        needed_bytes as u64
    };
    match base.checked_add(needed_bytes as u64) {
        Some(next) if next <= b.limit => true,
        _ => {
            b.exceeded = delta.max(1);
            ACTIVE.set(b);
            false
        }
    }
}

/// Releases `bytes` if `owner` matches the active request.
#[inline]
pub fn release_for(owner: u64, bytes: usize) {
    if owner == 0 || bytes == 0 {
        return;
    }
    let _ = ACTIVE.try_with(|cell| {
        let mut b = cell.get();
        if b.id != 0 && b.id == owner {
            b.used = b.used.saturating_sub(bytes as u64);
            cell.set(b);
        }
    });
}

/// Releases `bytes` if `tag` matches the active request's 7-bit tag.
#[inline]
pub fn release_for_tag(tag: u8, bytes: usize) {
    if tag == 0 || bytes == 0 {
        return;
    }
    let _ = ACTIVE.try_with(|cell| {
        let mut b = cell.get();
        if b.id != 0 && id_to_tag(b.id) == tag {
            b.used = b.used.saturating_sub(bytes as u64);
            cell.set(b);
        }
    });
}

/// Charges `bytes` for a newly allocated [`crate::PhpArray`], returning its tag.
#[inline]
pub fn charge_tag(bytes: usize) -> u8 {
    id_to_tag(charge(bytes))
}

/// Pre-flight reserve for a new [`crate::PhpArray`], returning its tag on success.
#[inline]
pub fn try_reserve_tag(bytes: usize) -> Result<u8, ()> {
    try_reserve(bytes).map(id_to_tag)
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
            assert!(try_reserve(600).is_err());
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
    fn id_to_tag_never_zero() {
        assert_eq!(id_to_tag(0), 0);
        assert_eq!(id_to_tag(1), 1);
        assert_eq!(id_to_tag(127), 127);
        assert_eq!(id_to_tag(128), 1);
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
