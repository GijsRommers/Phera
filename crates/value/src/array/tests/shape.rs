//! Rows made from one `RowShape` behave like arrays that were filled one key
//! at a time, whatever is done to one of them.

use super::super::RowShape;
use super::{k, ks, vi};
use crate::array::{ArrayKey, PhpArray};
use crate::value::Value;

fn names(count: usize) -> Vec<ArrayKey> {
    (0..count).map(|i| ks(&format!("c{i}"))).collect()
}

fn inserted(keys: &[ArrayKey], from: i64) -> PhpArray {
    let mut array = PhpArray::new();
    for (key, value) in keys.iter().zip(from..) {
        array.insert(key.clone(), vi(value));
    }
    array
}

fn pairs(array: &PhpArray) -> Vec<(ArrayKey, Option<i64>)> {
    let number = |value: &Value| match value {
        Value::Int(number) => Some(*number),
        _ => None,
    };
    array
        .iter()
        .map(|(key, value)| (key, number(value)))
        .collect()
}

/// Every key is found where it is, and no other.
fn check(row: &PhpArray, plain: &PhpArray, keys: &[ArrayKey]) {
    assert_eq!(pairs(row), pairs(plain));
    assert_eq!(row.len(), plain.len());
    assert_eq!(row.is_list(), plain.is_list());
    assert_eq!(row.next_free_index(), plain.next_free_index());
    for key in keys {
        assert_eq!(row.get(key).is_some(), plain.get(key).is_some(), "{key:?}");
    }
}

fn change(array: &mut PhpArray, what: usize, keys: &[ArrayKey]) {
    let middle = &keys[keys.len() / 2];
    match what {
        0 => {}
        1 => {
            array.insert(ks("new"), vi(-1));
        }
        2 => {
            array.remove(middle);
        }
        3 => {
            array.insert(middle.clone(), vi(-2));
        }
        4 => {
            array.push(vi(-3)).expect("a free number");
        }
        5 => {
            array.remove(&keys[0]);
            array.insert(keys[0].clone(), vi(-4));
        }
        6 => {
            for key in keys {
                array.remove(key);
            }
            array.insert(ks("only"), vi(-5));
        }
        _ => {
            for number in 0..100 {
                array.insert(ks(&format!("more{number}")), vi(number));
                array.remove(&ks(&format!("more{}", number / 2)));
            }
        }
    }
}

#[test]
fn a_change_to_one_row_leaves_the_others_alone() {
    let odd = [
        vec![ks("1"), ks("0"), ks("a")],
        vec![k(5), k(6), k(7)],
        vec![k(0), k(1), k(2)],
        vec![k(-3), ks("x"), k(i64::MAX - 1)],
        names(12)
            .into_iter()
            .zip(0..)
            .flat_map(|(name, number)| [name, k(number)])
            .collect(),
    ];
    let widths = [1, 2, 7, 8, 9, 16, 17, 100].map(names);
    for keys in widths.iter().chain(&odd) {
        let shape = RowShape::new(keys.iter().cloned()).expect("no key comes twice");
        assert_eq!(shape.len(), keys.len());
        let row = |from: i64| shape.row((from..).take(keys.len()).map(vi));
        for what in 0..8 {
            let (mut first, second) = (row(1000), row(2000));
            let mut plain = inserted(keys, 1000);
            let copy = first.clone();
            change(&mut first, what, keys);
            change(&mut plain, what, keys);
            check(&first, &plain, keys);
            check(&second, &inserted(keys, 2000), keys);
            check(&copy, &inserted(keys, 1000), keys);
            check(&row(3000), &inserted(keys, 3000), keys);
        }
    }
}

#[test]
fn a_key_that_comes_twice_has_no_shape() {
    for count in [2, 8, 9, 40] {
        let mut keys = names(count);
        assert!(RowShape::new(keys.iter().cloned()).is_some());
        keys.push(keys[0].clone());
        assert!(RowShape::new(keys).is_none(), "{count}");
    }
    assert!(RowShape::new([ks("1"), k(1)]).is_none());
}

#[test]
fn a_row_with_other_than_as_many_values_is_still_an_array() {
    for keys in [names(12), names(3), vec![k(0), k(1), k(2)]] {
        let shape = RowShape::new(keys.iter().cloned()).expect("no key comes twice");
        check(&shape.row((0..2).map(vi)), &inserted(&keys[..2], 0), &keys);
        check(&shape.row((0..20).map(vi)), &inserted(&keys, 0), &keys);
    }
    let empty = RowShape::new([]).expect("no key comes twice");
    assert!(empty.is_empty() && empty.row(std::iter::empty()).is_empty());
}

#[test]
fn each_row_counts_the_memory_of_its_keys() {
    use crate::memory::{ActiveGuard, BudgetSnapshot, active_used};
    use std::cell::Cell;
    use std::rc::Rc;

    let _guard = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::new(u64::MAX))));
    for keys in [names(3), names(20), vec![k(0), k(1)]] {
        let shape = RowShape::new(keys.iter().cloned()).expect("no key comes twice");
        let before = active_used();
        let used = || active_used() - before;
        let row = || shape.row((0..).take(keys.len()).map(vi));
        let (mut first, second) = (row(), row());
        assert_eq!(used(), (first.heap_bytes() + second.heap_bytes()) as u64);
        for number in 0..100 {
            first.insert(ks(&format!("more{number}")), vi(number));
            first.remove(&keys[0]);
            assert_eq!(used(), (first.heap_bytes() + second.heap_bytes()) as u64);
        }
        drop(first);
        assert_eq!(used(), second.heap_bytes() as u64);
        drop(second);
        assert_eq!(used(), 0);
    }
}
