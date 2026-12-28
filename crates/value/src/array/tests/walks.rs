//! Loops by reference keep their place while the array changes.

use super::vi;
use crate::Shared;
use crate::array::walks::{HANDED_OUT, MARKS, RUNNING};
use crate::array::{ArrayKey, LiveWalk, PhpArray};

/// One round of the loop: the key it visits.
fn round(walk: &LiveWalk, array: &mut Shared<PhpArray>) -> Option<ArrayKey> {
    let array = Shared::make_mut(array);
    let from = walk.position_in(array);
    let position = array.live_from(from)?;
    walk.go_to(position + 1);
    array.entry_at(position).map(|(key, _)| key)
}

fn int_round(walk: &LiveWalk, array: &mut Shared<PhpArray>) -> Option<i64> {
    round(walk, array).map(|key| match key {
        ArrayKey::Int(key) => key,
        other => panic!("not an integer key: {other:?}"),
    })
}

fn numbers(count: i64) -> Shared<PhpArray> {
    Shared::new((0..count).map(|n| (ArrayKey::Int(n), vi(n))).collect())
}

/// Leaves more holes than elements and appends, which closes them.
fn close_holes(array: &mut Shared<PhpArray>, below: i64) {
    let array = Shared::make_mut(array);
    for key in 0..below {
        array.remove(&ArrayKey::Int(key));
    }
    array.push(vi(-1)).unwrap();
    assert_eq!(array.end_position(), array.len(), "the holes are closed");
}

fn rest(walk: &LiveWalk, array: &mut Shared<PhpArray>) -> Vec<i64> {
    std::iter::from_fn(|| int_round(walk, array)).collect()
}

#[test]
fn a_loop_moves_along_when_holes_close() {
    let mut array = numbers(12);
    let walk = LiveWalk::start();
    for key in 0..8 {
        assert_eq!(int_round(&walk, &mut array), Some(key));
    }
    close_holes(&mut array, 7);
    assert_eq!(rest(&walk, &mut array), [8, 9, 10, 11, 12]);
}

#[test]
fn every_loop_over_the_array_moves_and_no_other() {
    let (mut array, mut other) = (numbers(12), numbers(12));
    // More loops than a byte counts.
    let walks: Vec<_> = (0..300).map(|_| LiveWalk::start()).collect();
    let elsewhere = LiveWalk::start();
    for walk in &walks {
        assert_eq!(int_round(walk, &mut array), Some(0));
    }
    for _ in 0..8 {
        int_round(&walks[299], &mut array);
        int_round(&elsewhere, &mut other);
    }
    close_holes(&mut array, 7);
    assert_eq!(int_round(&walks[0], &mut array), Some(7));
    assert_eq!(int_round(&walks[299], &mut array), Some(9));
    assert_eq!(int_round(&elsewhere, &mut other), Some(8));
}

#[test]
fn a_copy_continues_the_loop_and_the_original_too() {
    for in_copy in [false, true] {
        let mut array = numbers(12);
        let walk = LiveWalk::start();
        for _ in 0..8 {
            int_round(&walk, &mut array);
        }
        let mut copy = array.clone();
        close_holes(&mut copy, 7);
        let mut goes_on = if in_copy { copy } else { array };
        let last = if in_copy { 12 } else { 11 };
        assert_eq!(rest(&walk, &mut goes_on), Vec::from_iter(8..=last));
    }
}

#[test]
fn another_array_starts_at_its_internal_pointer() {
    let mut array = numbers(5);
    let walk = LiveWalk::start();
    int_round(&walk, &mut array);
    int_round(&walk, &mut array);
    let mut other = numbers(5);
    Shared::make_mut(&mut other).advance();
    Shared::make_mut(&mut other).advance();
    Shared::make_mut(&mut other).advance();
    assert_eq!(rest(&walk, &mut other), [3, 4]);
}

#[test]
fn ended_loops_leave_the_list_in_any_order() {
    let running = || RUNNING.with(|running| running.borrow().len());
    let before = running();
    let (first, second) = (LiveWalk::start(), LiveWalk::start());
    let mut array = numbers(3);
    int_round(&first, &mut array);
    drop(first);
    drop(second);
    assert_eq!(running(), before);
    // The mark stays, but a copy that no loop can go on in gets none.
    assert!(array.walked_mark().is_none());
    assert!((*array).clone().mark == Default::default());
}

#[test]
fn numbers_of_running_loops_are_not_given_twice() {
    let mut array = numbers(3);
    let walk = LiveWalk::start();
    int_round(&walk, &mut array);
    let mark = array.walked_mark().unwrap();
    HANDED_OUT.set(MARKS + mark - 1);
    let (mut other, second) = (numbers(3), LiveWalk::start());
    int_round(&second, &mut other);
    assert_eq!(other.walked_mark(), Some(mark + 1));
    // Zero is no mark.
    HANDED_OUT.set(u32::MAX);
    let (mut third, walk) = (numbers(3), LiveWalk::start());
    int_round(&walk, &mut third);
    assert!(third.walked_mark().is_some_and(|mark| mark != 0));
}

#[test]
fn an_array_that_no_loop_is_in_loses_its_mark() {
    let mut array = numbers(2);
    let (inner, outer) = (LiveWalk::start(), LiveWalk::start());
    int_round(&outer, &mut array);
    assert_eq!(rest(&inner, &mut array), [0, 1]);
    inner.leave(Shared::make_mut(&mut array));
    assert!(
        array.walked_mark().is_some(),
        "the outer loop is still there"
    );
    outer.leave(Shared::make_mut(&mut array));
    assert!(array.mark == Default::default());
}
