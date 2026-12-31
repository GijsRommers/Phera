//! Keep one cleared entry buffer per small-map capacity on this thread.
//! Exact capacities preserve allocation charges and growth behavior. The
//! eight sizes together retain at most 36 entries (1,152 bytes). No key,
//! value, request charge, array identity or index stays in the pool.

use super::storage::{Entry, SCAN_LIMIT};
use std::cell::Cell;

thread_local! {
    static BUFFERS: [Cell<Vec<Entry>>; SCAN_LIMIT] =
        const { [const { Cell::new(Vec::new()) }; SCAN_LIMIT] };
}

#[inline]
pub(super) fn entries(capacity: usize) -> Vec<Entry> {
    if (1..=SCAN_LIMIT).contains(&capacity)
        && let Ok(entries) = BUFFERS.try_with(|pool| pool[capacity - 1].take())
        && entries.capacity() == capacity
    {
        return entries;
    }
    Vec::with_capacity(capacity)
}

/// A small map copy often grows during a union. Move the entries
/// to an idle buffer of the same size Vec would grow to, if one is ready.
/// The caller tracks the change of capacity and address as for Vec::push.
#[inline]
pub(super) fn push(entries: &mut Vec<Entry>, entry: Entry) {
    if entries.len() == entries.capacity() {
        grow(entries);
    }
    entries.push(entry);
}

#[inline(never)]
fn grow(entries: &mut Vec<Entry>) {
    // Entry vectors double from a minimum nonempty capacity of four.
    let old = entries.capacity();
    if (2..=SCAN_LIMIT / 2).contains(&old) {
        let next = old * 2;
        if let Ok(mut larger) = BUFFERS.try_with(|pool| pool[next - 1].take())
            && larger.capacity() == next
        {
            larger.append(entries);
            std::mem::swap(entries, &mut larger);
            save(&mut larger);
        }
    }
}

// Keep buffer management off the drop path for packed lists.
#[inline(never)]
pub(super) fn save(entries: &mut Vec<Entry>) {
    let capacity = entries.capacity();
    if (1..=SCAN_LIMIT).contains(&capacity) {
        // Release keys and values in insertion order before touching TLS.
        entries.clear();
        let _ = BUFFERS.try_with(|pool| pool[capacity - 1].set(std::mem::take(entries)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{ActiveGuard, BudgetSnapshot, active_used};
    use crate::{ArrayKey, PhpArray, Value};
    use std::rc::Rc;

    #[test]
    fn map_capacity_is_charged_again_when_reused_by_another_request() {
        let address;
        {
            let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(65536))));
            let mut map = PhpArray::with_map_capacity(2);
            map.insert(ArrayKey::str("a"), Value::Int(1));
            map.insert(ArrayKey::str("b"), Value::Int(2));
            address = map.address();
            assert_eq!(active_used(), map.heap_bytes() as u64);
            drop(map);
            assert_eq!(active_used(), 0);
            // The allocator could return the same address even without reuse.
            BUFFERS.with(|pool| {
                let buffer = pool[1].take();
                assert!(buffer.is_empty());
                assert_eq!(buffer.as_ptr() as usize, address);
                pool[1].set(buffer);
            });
        }

        let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(65536))));
        let smaller = PhpArray::with_map_capacity(1);
        assert_eq!(smaller.heap_bytes(), size_of::<Entry>());
        drop(smaller);
        let mut next = PhpArray::with_map_capacity(2);
        assert_eq!(next.address(), address);
        assert!(next.is_empty());
        assert_eq!(next.next_free_index(), None);
        assert_eq!(active_used(), next.heap_bytes() as u64);
        next.push(Value::Int(3)).unwrap();
        assert_eq!(next.get_int(0), Some(&Value::Int(3)));
        drop(next);
        assert_eq!(active_used(), 0);
    }

    #[test]
    fn reused_map_buffer_contains_no_old_keys_or_values() {
        let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(65536))));
        let mut map = PhpArray::new();
        map.insert(
            ArrayKey::str("a long heap-allocated key"),
            Value::from("a long heap-allocated string that must be dropped"),
        );
        map.insert(ArrayKey::Int(77), Value::Int(2));
        map.remove_int(77);
        let address = map.address();
        drop(map);
        assert_eq!(active_used(), 0);
        let mut next = PhpArray::new();
        next.insert(ArrayKey::str("b"), Value::Int(3));
        assert_eq!(next.address(), address);
        assert_eq!(next.len(), 1);
        assert_eq!(next.key(), Some(ArrayKey::str("b")));
        assert!(
            next.get(&ArrayKey::str("a long heap-allocated key"))
                .is_none()
        );
        assert_eq!(next.next_free_index(), None);
        assert_eq!(active_used(), next.heap_bytes() as u64);
        drop(next);
        assert_eq!(active_used(), 0);
    }

    #[test]
    fn growing_a_separated_map_moves_entries_and_charges_the_new_capacity() {
        let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(65536))));
        let mut original = PhpArray::new();
        original.insert(ArrayKey::str("a"), Value::Int(1));
        original.insert(ArrayKey::str("b"), Value::Int(2));
        original.insert(ArrayKey::str("c"), Value::Int(3));
        let mut copy = original.clone();
        let mut more = PhpArray::new();
        more.insert(ArrayKey::str("d"), Value::Int(4));
        more.insert(ArrayKey::Int(1), Value::Int(5));
        let spare = PhpArray::with_map_capacity(SCAN_LIMIT);
        let address = spare.address();
        drop(spare);
        copy.merge_missing(&more);
        drop(more);
        assert_eq!(copy.address(), address);
        assert_eq!(original.len(), 3);
        assert_eq!(copy.get(&ArrayKey::str("a")), Some(&Value::Int(1)));
        assert_eq!(copy.get_int(1), Some(&Value::Int(5)));
        assert_eq!(
            active_used(),
            (original.heap_bytes() + copy.heap_bytes()) as u64
        );
        drop((original, copy));
        assert_eq!(active_used(), 0);
    }

    #[test]
    fn small_union_charges_each_growth_once_and_skips_duplicate_keys() {
        let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(65536))));
        let mut dst = PhpArray::with_map_capacity(1);
        dst.insert(ArrayKey::str("a"), Value::Int(42));
        let mut src = PhpArray::with_map_capacity(SCAN_LIMIT);
        src.insert(ArrayKey::str("a"), Value::Int(0));
        for key in 1..SCAN_LIMIT as i64 {
            src.insert(ArrayKey::Int(key), Value::Int(key));
        }
        dst.merge_missing(&src);
        assert_eq!(dst.len(), SCAN_LIMIT);
        assert_eq!(dst.get(&ArrayKey::str("a")), Some(&Value::Int(42)));
        assert_eq!(dst.next_free_index(), Some(SCAN_LIMIT as i64));
        assert_eq!(active_used(), (src.heap_bytes() + dst.heap_bytes()) as u64);
        drop((src, dst));
        assert_eq!(active_used(), 0);
    }

    #[test]
    fn releasing_a_small_array_does_not_keep_nested_owners_alive() {
        let child = crate::Shared::new(PhpArray::new());
        let weak = crate::Shared::downgrade(&child);
        let mut parent = PhpArray::with_map_capacity(1);
        parent.push(Value::Array(child)).unwrap();
        drop(parent);
        assert!(weak.upgrade().is_none());
    }
}
