//! Which storage shape an array has, and when it changes.

use super::{k, ks, vi};
use crate::Shared;
use crate::array::PhpArray;
use crate::array::storage::{SCAN_LIMIT, Storage};
use crate::value::Value;

/// Which lookup an array uses is invisible from outside, so these tests
/// look inside.
fn lookup_name(array: &PhpArray) -> &'static str {
    match &array.storage {
        Storage::List(_) => "packed",
        Storage::Map(map) if map.entries.len() <= SCAN_LIMIT => "scan",
        Storage::Map(_) => "hashed",
    }
}

/// A list needs no table until a key breaks positional lookup, even after unset.
#[test]
fn a_list_needs_no_index_however_long() {
    let mut list = PhpArray::new();
    for value in 0..10_000 {
        list.push(vi(value)).unwrap();
    }
    assert_eq!(lookup_name(&list), "packed");
    assert_eq!(list.get(&k(9_999)), Some(&vi(9_999)));
    assert_eq!(list.get(&k(10_000)), None);
    assert_eq!(list.get(&k(-1)), None);
    assert_eq!(list.get(&ks("five")), None);

    // Removing entries leaves holes, not an index.
    assert_eq!(list.pop(), Some(vi(9_999)));
    assert_eq!(list.remove(&k(5)), Some(vi(5)));
    assert_eq!(lookup_name(&list), "packed");
    assert_eq!(list.get(&k(5)), None);
    assert_eq!(list.get(&k(6)), Some(&vi(6)));
    assert!(!list.is_list());

    // Shifting renumbers everything, which makes it a list again.
    assert_eq!(list.shift(), Some(vi(0)));
    assert_eq!(lookup_name(&list), "packed");
    assert!(list.is_list());
    assert_eq!(list.get(&k(0)), Some(&vi(1)));
    assert_eq!(list.get(&k(4)), Some(&vi(6)));

    // A key out of order ends it: PHP appends it, it does not slot in.
    list.remove(&k(2));
    list.insert(k(2), vi(-1));
    assert_eq!(lookup_name(&list), "hashed");
    assert_eq!(list.last(), Some((k(2), &vi(-1))));
}

/// The measured scan threshold must switch to a table without losing any key.
#[test]
fn small_maps_are_scanned_and_large_ones_hashed() {
    let mut map = PhpArray::new();
    for name in ["a", "b", "c", "d", "e", "f", "g", "h"] {
        map.insert(ks(name), Value::from(name));
    }
    assert_eq!(lookup_name(&map), "scan");
    assert_eq!(map.get(&ks("h")), Some(&Value::from("h")));

    map.insert(ks("i"), Value::from("i"));
    assert_eq!(lookup_name(&map), "hashed");
    for name in ["a", "e", "i"] {
        assert_eq!(map.get(&ks(name)), Some(&Value::from(name)));
    }
    assert_eq!(map.get(&ks("z")), None);
}

/// A list slot is as small as a value: `Option<Value>` uses a spare tag of `Value`.
#[test]
fn storage_sizes() {
    use crate::array::storage::Entry;
    assert_eq!(size_of::<Value>(), 16);
    assert_eq!(size_of::<Option<Value>>(), 16);
    assert_eq!(size_of::<Entry>(), 32);
    assert_eq!(size_of::<PhpArray>(), 56);
}

/// Mutating through either mutable API must not bypass the iterative-drop check.
#[test]
fn mutable_slots_can_introduce_deep_ownership() {
    let mut nested = Value::Null;
    for _ in 0..200_000 {
        let mut array = PhpArray::new();
        array.push(nested).unwrap();
        nested = Value::Array(Shared::new(array));
    }
    let mut holder = PhpArray::from_iter([(ks("nested"), Value::Null)]);
    *holder.iter_mut().next().unwrap().1 = nested;
    let mut list = PhpArray::from_iter([(k(0), Value::Null)]);
    *list.entry_at_mut(0).unwrap().1 = Value::Array(Shared::new(holder));
    drop(list);
}

/// Shift renumbers integer maps into lists, including maps with deleted string keys.
#[test]
fn shift_demotes_maps_without_changing_live_order() {
    for entries in [
        vec![(k(9), vi(1)), (k(-5), vi(2)), (k(8), vi(3))],
        vec![(ks("name"), vi(1)), (k(5), vi(2)), (k(1), vi(3))],
    ] {
        let mut array = PhpArray::from_iter(entries);
        assert!(matches!(array.storage, Storage::Map(_)));
        assert_eq!(array.shift(), Some(vi(1)));
        assert!(matches!(array.storage, Storage::List(_)) && array.list_start == 0);
        assert_eq!(
            array.iter().collect::<Vec<_>>(),
            vec![(k(0), &vi(2)), (k(1), &vi(3))]
        );
        assert_eq!(array.push(vi(4)).unwrap(), k(2));
    }
}

/// A trailing unset must not reuse a foreach position (php-src gh13178_5).
#[test]
fn deleting_the_last_slot_keeps_its_position_until_append() {
    let mut array = PhpArray::from_iter([(k(0), vi(0)), (k(1), vi(1)), (k(2), vi(2))]);
    array.remove(&k(2));
    assert_eq!(array.storage.len(), 3);
    assert_eq!(array.push(vi(3)).unwrap(), k(3));
    assert!(array.entry_at(2).is_none());
    assert_eq!(array.entry_at(3), Some((k(3), &vi(3))));
    assert_eq!(array.next_position(1), Some(3));
}

#[test]
fn distinct_string_entries_preserve_order_and_append_from_zero() {
    for size in [1, 8, 9] {
        let mut map = PhpArray::build_distinct(size, |entries| {
            for i in 0..size {
                entries.push(ks(&format!("field{i}")), vi(i as i64));
            }
        });
        assert_eq!(map.next_free_index(), None);
        for (i, (key, value)) in map.iter().enumerate() {
            assert_eq!(key, ks(&format!("field{i}")));
            assert_eq!(value, &vi(i as i64));
            assert_eq!(map.get(&key), Some(value));
        }
        map.push(vi(42)).unwrap();
        assert_eq!(map.get_int(0), Some(&vi(42)));
    }
}

/// Entries pushed in order, with their keys distinct, become the array as
/// they are: a map in their order, a list when the keys are 0, 1, 2, and the
/// next free key after the largest integer key.
#[test]
fn distinct_entries_build_the_array_as_pushed() {
    let map = PhpArray::build_distinct(3, |entries| {
        entries.push(ks("name"), vi(1));
        entries.push(k(7), vi(2));
        entries.push(ks("price"), vi(3));
    });
    assert_eq!(map.len(), 3);
    assert_eq!(
        map.keys().collect::<Vec<_>>(),
        vec![ks("name"), k(7), ks("price")]
    );
    assert_eq!(map.get(&ks("price")), Some(&vi(3)));
    assert_eq!(map.next_free_index(), Some(8));
    assert!(!map.is_list());

    let list = PhpArray::build_distinct(0, |entries| {
        entries.push(k(0), vi(5));
        entries.push(k(1), vi(6));
    });
    assert_eq!(lookup_name(&list), "packed");
    assert!(list.is_list());
    assert_eq!(list.next_free_index(), Some(2));

    assert!(PhpArray::build_distinct(4, |_| {}).is_empty());
}

/// 1-indexed, 2-indexed, and negative-offset sequential arrays stay packed
/// with zero `PhpArray` size increase and accurate `array_is_list()` semantics.
#[test]
fn offset_lists_stay_packed_without_hashing() {
    let mut one_based = PhpArray::new();
    for i in 1..=200 {
        assert_eq!(one_based.insert_int(i, vi(i * 10)), None);
    }
    assert_eq!(lookup_name(&one_based), "packed");
    assert!(!one_based.is_list());
    assert_eq!(one_based.get_int(0), None);
    assert_eq!(one_based.get_int(1), Some(&vi(10)));
    assert_eq!(one_based.get_int(200), Some(&vi(2000)));
    assert_eq!(one_based.push(vi(2010)).unwrap(), k(201));
    assert_eq!(lookup_name(&one_based), "packed");
    assert_eq!(one_based.pop(), Some(vi(2010)));
    assert_eq!(one_based.next_free_index(), Some(201));

    let neg = PhpArray::from_indexed_values(-3, [0, 1, 2, 3, 4].into_iter().map(vi)).unwrap();
    assert_eq!(lookup_name(&neg), "packed");
    assert!(!neg.is_list());
    assert_eq!(neg.get_int(-3), Some(&vi(0)));
    assert_eq!(neg.get_int(1), Some(&vi(4)));
    assert_eq!(neg.next_free_index(), Some(2));
}

#[test]
fn promoting_an_offset_list_indexes_the_new_key_and_skips_holes() {
    for len in [SCAN_LIMIT, SCAN_LIMIT + 1, 2 * SCAN_LIMIT] {
        let mut array = PhpArray::from_indexed_values(-2, (0..len).map(|i| vi(i as i64))).unwrap();
        assert_eq!(array.remove(&k(-1)), Some(vi(1)));

        array.insert(ks("name"), vi(99));
        assert_eq!(array.get(&ks("name")), Some(&vi(99)));
        assert_eq!(array.get_int(-2), Some(&vi(0)));
        assert_eq!(array.get_int(-1), None);
        assert!(array.entry_at(1).is_none());
        assert_eq!(array.entry_at(len), Some((ks("name"), &vi(99))));

        assert_eq!(array.insert_int(-1, vi(42)), None);
        assert_eq!(array.entry_at(len + 1), Some((k(-1), &vi(42))));
        assert_eq!(array.push(vi(100)).unwrap(), k(len as i64 - 2));
    }
}

#[test]
fn small_map_union_keeps_left_values_and_appends_in_source_order() {
    let mut left = PhpArray::new();
    left.insert(ks("name"), vi(1));
    let mut right = PhpArray::new();
    right.insert(ks("name"), vi(2));
    right.insert(k(-3), vi(3));
    right.insert(ks("removed"), vi(4));
    right.insert(k(-8), vi(5));
    right.remove(&ks("removed"));
    right.insert(ks("last"), vi(6));

    left.merge_missing(&right);
    assert_eq!(lookup_name(&left), "scan");
    assert_eq!(left.get(&ks("name")), Some(&vi(1)));
    assert_eq!(
        left.keys().collect::<Vec<_>>(),
        [ks("name"), k(-3), k(-8), ks("last")]
    );
    assert_eq!(left.push(vi(7)), Ok(k(-2)));

    let mut reserved = PhpArray::with_map_capacity(SCAN_LIMIT + 1);
    reserved.merge_missing(&right);
    assert_eq!(reserved.get(&ks("last")), Some(&vi(6)));
    assert_eq!(reserved.push(vi(7)), Ok(k(-2)));
}

#[test]
fn small_map_union_charges_growth_and_releases_it_on_drop() {
    use crate::memory::{ActiveGuard, BudgetSnapshot, active_used};
    use std::{cell::Cell, rc::Rc};

    let mut right = PhpArray::new();
    right.insert(ks("y"), vi(2));
    let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(65536))));
    let mut left = PhpArray::with_map_capacity(1);
    left.insert(ks("x"), vi(1));
    let before = active_used();
    left.merge_missing(&right);
    assert!(active_used() > before);
    assert_eq!(active_used(), left.heap_bytes() as u64);
    drop(left);
    assert_eq!(active_used(), 0);
}

#[test]
fn small_map_union_retains_aliases_and_unwraps_lone_references() {
    use std::cell::RefCell;

    let shared = Shared::new(RefCell::new(vi(2)));
    let mut left = PhpArray::new();
    left.insert(ks("keep"), vi(1));
    let mut right = PhpArray::new();
    right.insert(ks("keep"), Value::Reference(shared.clone()));
    right.insert(ks("alias"), Value::Reference(shared.clone()));
    right.insert(
        ks("lone"),
        Value::Reference(Shared::new(RefCell::new(vi(3)))),
    );

    left.merge_missing(&right);
    assert!(matches!(left.get(&ks("keep")), Some(Value::Int(1))));
    assert!(
        matches!(left.get(&ks("alias")), Some(Value::Reference(r)) if Shared::ptr_eq(r, &shared))
    );
    assert!(matches!(left.get(&ks("lone")), Some(Value::Int(3))));
}

#[test]
fn fresh_arrays_distinguish_no_integer_key_from_next_key_zero() {
    use crate::memory::{ActiveGuard, BudgetSnapshot, active_used};
    use std::{cell::Cell, rc::Rc};

    let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(65536))));
    let mut names = PhpArray::with_map_capacity(2);
    names.insert(ks("name"), vi(1));
    assert_eq!(names.next_free_index(), None);
    names.insert(k(-3), vi(2));
    assert_eq!(names.push(vi(3)), Ok(k(-2)));
    drop(names);
    assert_eq!(active_used(), 0);

    let list = PhpArray::from_indexed_values(-2, [vi(1), vi(2)].into_iter()).unwrap();
    assert_eq!(list.next_free_index(), Some(0));
    let mut reordered = list.reordered([1, 0].into_iter());
    assert_eq!(reordered.key(), Some(k(-1)));
    assert_eq!(reordered.next_free_index(), Some(0));
    reordered.insert(k(-4), vi(3));
    assert_eq!(reordered.push(vi(4)), Ok(k(0)));
    assert_eq!(
        active_used(),
        (list.heap_bytes() + reordered.heap_bytes()) as u64
    );
    drop((list, reordered));
    assert_eq!(active_used(), 0);
}

/// Merges with an indexed array take several paths: a shared index, an index
/// of their own, a few keys against many. Each gives what inserting one key
/// after another gives, and leaves the operands as they were.
#[test]
fn merges_with_indexed_arrays_equal_inserting_key_by_key() {
    use crate::memory::{ActiveGuard, BudgetSnapshot, active_used};
    use std::{cell::Cell, rc::Rc};

    fn build(keys: &[i64], text: bool, base: i64, hole: Option<usize>) -> PhpArray {
        let mut array = PhpArray::new();
        // A string key first: always a map.
        for (at, &key) in keys.iter().enumerate() {
            let key = match text || at == 0 {
                true => ks(&format!("k{key}")),
                false => k(key * 3 - 9),
            };
            array.insert(key, vi(base + at as i64));
        }
        let hole = hole.and_then(|hole| array.keys().nth(hole));
        if let Some(key) = hole {
            array.remove(&key);
        }
        array
    }
    let entries = |array: &PhpArray| {
        let pairs = array.iter().map(|(key, value)| (key, value.clone()));
        pairs.collect::<Vec<_>>()
    };
    let orders: [Vec<i64>; 9] = [
        vec![],
        vec![0],
        vec![0, 1, 2],
        vec![2, 0, 1],
        vec![40, 3, 41],
        (0..8).collect(),
        (0..12).collect(),
        (0..12).rev().collect(),
        (6..40).collect(),
    ];
    let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(1 << 24))));
    for (a, b) in orders
        .iter()
        .flat_map(|a| orders.iter().map(move |b| (a, b)))
    {
        for case in 0..16 {
            let hole = |on: bool| on.then_some(1);
            let left = Shared::new(build(a, case & 1 == 0, 100, hole(case & 2 != 0)));
            let right = Shared::new(build(b, case & 4 == 0, 500, hole(case & 8 != 0)));
            let before = (entries(&left), entries(&right));

            let mut expected = PhpArray::clone(&left);
            for (key, value) in right.iter() {
                if !expected.contains_key(&key) {
                    expected.insert(key, value.clone());
                }
            }
            let mut union = PhpArray::union(&left, &right);
            assert_eq!(entries(&union), entries(&expected), "{a:?} + {b:?}, {case}");
            assert_eq!(union.next_free_index(), expected.next_free_index());

            let mut in_order = PhpArray::new();
            for (key, value) in left.iter().chain(right.iter()) {
                match key {
                    crate::ArrayKey::Int(_) => drop(in_order.push(value.clone())),
                    key => drop(in_order.insert(key, value.clone())),
                }
            }
            let mut merged = PhpArray::merged([&left, &right].into_iter());
            assert_eq!(entries(&merged), entries(&in_order), "{a:?}, {b:?}, {case}");

            // Every key is found, and a write does not reach an operand.
            for result in [&mut union, &mut merged] {
                let result = PhpArray::separate(result);
                for key in result.keys().collect::<Vec<_>>() {
                    assert!(result.contains_key(&key));
                    assert!(result.insert(key, vi(-1)).is_some());
                }
                result.insert(ks("new"), vi(-2));
                assert_eq!(result.get(&ks("new")), Some(&vi(-2)));
            }
            assert!(!left.contains_key(&ks("new")) && !right.contains_key(&ks("new")));
            assert_eq!((entries(&left), entries(&right)), before);
            for (key, _) in &before.0 {
                assert!(left.contains_key(key));
            }
        }
    }
    assert_eq!(active_used(), 0);
}

/// `array_pop` leaves an index as large as the array once was. A merge does
/// not hand that on: each result would be charged for it.
#[test]
fn merges_do_not_share_an_index_that_is_far_too_large() {
    let build = |count: usize| {
        let mut array = PhpArray::new();
        for at in 0..count {
            array.insert(ks(&format!("k{at}")), vi(at as i64));
        }
        array
    };
    let mut popped = build(32_768);
    while popped.len() > 9 {
        popped.pop();
    }
    let popped = Shared::new(popped);
    let mut row = PhpArray::new();
    row.insert(ks("k0"), vi(-1));
    let row = Shared::new(row);
    let mut added = PhpArray::new();
    added.insert(ks("new"), vi(-2));
    let mut assigned = PhpArray::clone(&row);
    assigned.merge_missing(&popped);
    let limit = 4 * build(9).heap_bytes();
    for (result, count) in [
        (PhpArray::merged([&popped, &row].into_iter()), 9),
        (
            PhpArray::merged([&popped, &row, &Shared::new(added)].into_iter()),
            10,
        ),
        (PhpArray::union(&row, &popped), 9),
        (Shared::new(assigned), 9),
    ] {
        assert_eq!(result.len(), count);
        assert_eq!(result.get(&ks("k0")), Some(&vi(-1)));
        assert_eq!(result.get(&ks("k8")), Some(&vi(8)));
        assert!(result.heap_bytes() <= limit, "{}", result.heap_bytes());
    }
    // An index of the usual size is still shared, however it grew.
    for count in 9..200 {
        let Storage::Map(map) = &build(count).storage else {
            panic!("string keys make a map");
        };
        assert!(map.index_to_share().is_some(), "{count}");
    }
}
