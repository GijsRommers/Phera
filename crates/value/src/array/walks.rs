//! The positions of running `foreach` loops by reference.
//!
//! ```php
//! $queue = [1, 2, 3];
//! foreach ($queue as $key => &$job) {   // stands at a slot of $queue
//!     unset($queue[$key]);              // leaves a hole; no slot moves
//!     $queue[] = next_job();            // may close the holes: slots move
//! }
//! ```
//!
//! A loop by value holds the array it walks, so nothing can change it. A
//! loop by reference stands at a slot of an array that the body changes, so
//! whatever moves slots (closing holes, `array_shift()`, `array_unshift()`,
//! `array_splice()`) has to move the loop along, as php-src does with
//! `EG(ht_iterators)`.
//!
//! An array that such a loop walks carries a *mark*, a number that no other
//! array has. A loop notes the mark of the array it stands in, with its
//! position. A [`Walk`] is that note, and [`RUNNING`] lists all of them, so
//! that the rare operation that moves slots finds the loops to move. Every
//! other array has no mark and finds that out from one field.
//!
//! A copy of a marked array gets a mark of its own, and each loop notes the
//! same position in the copy. Whichever of the two the variable ends up
//! with, the loop goes on where it was:
//!
//! ```php
//! foreach ($list as &$entry) {
//!     $before = $list;                  // the next write separates $list
//!     $list[] = 'new';                  // written to a copy
//! }
//! ```
//!
//! In any other array the variable gets, the loop starts at that array's
//! internal pointer.
//!
//! PHP makes each element a reference when the loop gets to it, also in an
//! array that has other owners by then: they all see what the loop writes.
//!
//! ```php
//! $list = [1, 2, 3];
//! foreach ($list as &$entry) {
//!     $copy ??= $list;                  // shares the array with $list
//!     $entry *= 10;                     // $copy is [10, 20, 30] too
//! }
//! ```
//!
//! A shared [`PhpArray`] does not change here. The compiler finds the loops
//! whose body can copy the array, and [`LiveWalk::copied`] makes the elements
//! such a loop still has to visit references before its body runs. PHP code
//! may not notice: to it, an element is a reference only once the loop got
//! there. `ahead.rs` lists those it did not get to. Every other loop makes a
//! reference of the element it is at and of no other.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::ahead::{end_ahead, make_ahead, reference_taken};
use super::storage::Storage;
use super::{ArrayKey, PhpArray};
use crate::{Shared, Value};

thread_local! {
    /// Every loop by reference that runs in this thread, oldest first.
    pub(super) static RUNNING: RefCell<Vec<Rc<Walk>>> = const { RefCell::new(Vec::new()) };
    /// How many marks were handed out.
    pub(super) static HANDED_OUT: Cell<u32> = const { Cell::new(0) };
}

/// The mark of an array that a loop by reference walks, or walked: 24 bits,
/// so that it fits in the bytes [`PhpArray`] leaves unused. Zero is no mark.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Mark([u8; 3]);

/// Marks are below this.
pub(super) const MARKS: u32 = 1 << 24;

/// In [`Walk::stands_in`], an object's id has this bit; a mark has not.
const OBJECT: u32 = 1 << 31;

impl Mark {
    const NONE: Self = Self([0; 3]);

    #[inline(always)]
    fn number(self) -> u32 {
        let [low, middle, high] = self.0;
        u32::from_le_bytes([low, middle, high, 0])
    }

    fn from_number(number: u32) -> Self {
        let [low, middle, high, _] = number.to_le_bytes();
        Self([low, middle, high])
    }

    /// A mark no array has. After 16 million of them the numbers start
    /// again, without those that running loops know. An array that kept its
    /// mark after its loop ended can then have the mark of another.
    fn new(running: &[Rc<Walk>]) -> Self {
        loop {
            let count = HANDED_OUT.get().checked_add(1).unwrap_or(MARKS);
            HANDED_OUT.set(count);
            let number = count % MARKS;
            let reused = count >= MARKS;
            if number != 0 && !(reused && running.iter().any(|walk| walk.knows(number))) {
                return Self::from_number(number);
            }
        }
    }

    /// The mark for a copy of the array that has this one.
    #[inline(always)]
    pub(super) fn of_copy(self) -> Self {
        if self == Self::NONE {
            return self;
        }
        self.note_copy()
    }

    /// Notes the position of every loop in the array also for its copy.
    #[cold]
    #[inline(never)]
    fn note_copy(self) -> Self {
        with_running(|running| {
            let mut copy = Self::NONE;
            for walk in running {
                let Some(next) = walk.position_in(self.number()) else {
                    continue;
                };
                if copy == Self::NONE {
                    copy = Self::new(running);
                }
                walk.copies.borrow_mut().push((copy.number(), next));
            }
            copy
        })
        .unwrap_or_default()
    }

    /// Moves the loops that stand in the array with this mark, or in a copy
    /// they may go on in, from each position to `moved(position)`.
    #[inline(always)]
    fn move_loops(self, moved: impl Fn(usize) -> usize) {
        if self != Self::NONE {
            self.move_loops_in_marked(moved);
        }
    }

    #[cold]
    #[inline(never)]
    fn move_loops_in_marked(self, moved: impl Fn(usize) -> usize) {
        let mark = self.number();
        with_running(|running| {
            for walk in running {
                if walk.stands_in.get() == mark {
                    walk.next.set(moved(walk.next.get()));
                    walk.prepared.set(false);
                }
                for (copy, next) in walk.copies.borrow_mut().iter_mut() {
                    if *copy == mark {
                        *next = moved(*next);
                    }
                }
            }
        });
    }
}

/// `None` while the thread ends and has no list any more.
fn with_running<R>(read: impl FnOnce(&[Rc<Walk>]) -> R) -> Option<R> {
    RUNNING.try_with(|running| read(&running.borrow())).ok()
}

/// Makes the values in `slots` references. When all but the last ones are,
/// `some_are` says so.
fn make_references<'a>(
    slots: impl DoubleEndedIterator<Item = &'a mut Option<Value>>,
    some_are: bool,
) {
    let is_reference = |slot: &Value| matches!(slot, Value::Reference(_));
    if some_are {
        return make_ahead(slots.rev().flatten().take_while(|slot| !is_reference(slot)));
    }
    // A loop over the same array before this one can have made them all.
    make_ahead(slots.flatten().filter(|slot| !is_reference(slot)));
}

/// Where one loop stands.
#[derive(Default)]
pub(super) struct Walk {
    /// The mark of the array, or the id of the object with [`OBJECT`]; zero
    /// before the first round.
    stands_in: Cell<u32>,
    /// The slot at which the next round starts to look for an element.
    next: Cell<usize>,
    /// The mark of each copy made of the array since the loop entered it,
    /// with the loop's position there.
    copies: RefCell<Vec<(u32, usize)>>,
    /// Whether the body can copy the array: see [`LiveWalk::copied`].
    copied: Cell<bool>,
    /// Whether the elements from `next` on were made references. Some that
    /// came at the end since can still be plain.
    prepared: Cell<bool>,
}

/// What a round of a loop by reference finds.
pub enum LiveRound {
    /// The key of the next element, and another handle on its reference.
    Element(ArrayKey, Value),
    /// The array has no more elements.
    End,
    /// The next element is no reference yet and the array has other owners,
    /// which PHP would let see the loop's writes: the body replaced elements
    /// before it shared the array, or it was not expected to share it.
    /// [`LiveWalk::next_in_copy`] goes on.
    Shared,
}

impl Walk {
    fn position_in(&self, mark: u32) -> Option<usize> {
        if self.stands_in.get() == mark {
            return Some(self.next.get());
        }
        let copies = self.copies.borrow();
        let (_, next) = copies.iter().rev().find(|(copy, _)| *copy == mark)?;
        Some(*next)
    }

    fn stand_in(&self, mark: u32, next: usize) {
        self.copies.borrow_mut().clear();
        self.stands_in.set(mark);
        self.next.set(next);
        self.prepared.set(false);
    }

    fn knows(&self, mark: u32) -> bool {
        self.position_in(mark).is_some()
    }

    /// Whether another loop still has to come to elements that this one made
    /// references, in the array with `mark`.
    fn leaves_to_another(&self, mark: u32) -> bool {
        with_running(|running| {
            running
                .iter()
                .any(|walk| walk.copied.get() && !std::ptr::eq(&**walk, self) && walk.knows(mark))
        })
        .unwrap_or(true)
    }
}

/// A running `foreach` over something that can change under it; dropping it
/// ends the loop.
pub struct LiveWalk(Rc<Walk>);

impl LiveWalk {
    /// A loop before its first round.
    pub fn start() -> Self {
        Self::running(Walk::default())
    }

    fn running(walk: Walk) -> Self {
        let walk = Rc::new(walk);
        // The list is gone only while the thread ends.
        let _ = RUNNING.try_with(|running| running.borrow_mut().push(walk.clone()));
        Self(walk)
    }

    /// The slot at which a loop over the undeclared properties in `array`
    /// looks for the next one. The loop is their only owner.
    #[inline(always)]
    pub fn position_in(&self, array: &mut PhpArray) -> usize {
        let mark = array.mark.number();
        if mark != 0 && mark == self.0.stands_in.get() {
            return self.0.next.get();
        }
        self.enter(array)
    }

    /// One round of the loop over `array`, which its subject holds now. The
    /// array is separated only when the loop does not stand in it yet, so
    /// not when there are no more elements either.
    #[inline]
    pub fn next_element(&self, array: &mut Shared<PhpArray>) -> LiveRound {
        let next = match self.position_known(array) {
            Some(next) => next,
            None => self.enter(PhpArray::separate(array)),
        };
        let Some(position) = array.live_from(next) else {
            // It left nothing behind.
            self.0.copied.set(false);
            return LiveRound::End;
        };
        if let Some(array) = Shared::get_mut(array) {
            match self.0.copied.get() {
                true => self.prepare(array, next),
                false => array.make_reference_at(position),
            }
        }
        match array.entry_at(position) {
            Some((key, Value::Reference(cell))) => {
                reference_taken(cell);
                self.go_to(position + 1);
                LiveRound::Element(key, Value::Reference(cell.clone()))
            }
            _ => LiveRound::Shared,
        }
    }

    /// The same round after [`LiveRound::Shared`], in an array of its own.
    #[cold]
    #[inline(never)]
    pub fn next_in_copy(&self, array: &mut Shared<PhpArray>) -> LiveRound {
        self.enter(PhpArray::separate(array));
        self.next_element(array)
    }

    /// The loop's position in `array`, when it stands in it or in the array
    /// that this one is a copy of.
    #[inline(always)]
    fn position_known(&self, array: &PhpArray) -> Option<usize> {
        let mark = array.mark.number();
        if mark != 0 && mark == self.0.stands_in.get() {
            return Some(self.0.next.get());
        }
        self.enter_copy(mark)
    }

    #[cold]
    #[inline(never)]
    fn enter_copy(&self, mark: u32) -> Option<usize> {
        let walk = &*self.0;
        let next = match mark {
            0 => return None,
            mark => walk.position_in(mark)?,
        };
        walk.stand_in(mark, next);
        Some(next)
    }

    /// Makes the elements from slot `next` on references.
    #[inline(always)]
    fn prepare(&self, array: &mut PhpArray, next: usize) {
        let last = array.storage.len().checked_sub(1);
        let done = self.0.prepared.get()
            && last.is_none_or(|last| {
                matches!(array.value_at(last), Some(Value::Reference(_))) || last < next
            });
        if !done {
            self.prepare_elements(array, next);
        }
    }

    #[cold]
    #[inline(never)]
    fn prepare_elements(&self, array: &mut PhpArray, next: usize) {
        let prepared = self.0.prepared.replace(true);
        match &mut array.storage {
            Storage::List(values) => {
                make_references(
                    values.get_mut(next..).unwrap_or_default().iter_mut(),
                    prepared,
                );
            }
            Storage::Map(map) => {
                let entries = map.entries.get_mut(next..).unwrap_or_default();
                make_references(entries.iter_mut().map(|entry| &mut entry.value), prepared);
            }
        }
    }

    /// Finds the position in an array the loop did not stand in before.
    #[cold]
    #[inline(never)]
    fn enter(&self, array: &mut PhpArray) -> usize {
        let walk = &*self.0;
        let known = match array.mark {
            Mark::NONE => None,
            mark => walk.position_in(mark.number()),
        };
        let next = known.unwrap_or(match walk.stands_in.get() {
            0 => 0,
            _ => array.pos as usize,
        });
        if array.mark == Mark::NONE {
            array.mark = with_running(Mark::new).unwrap_or_default();
        }
        walk.stand_in(array.mark.number(), next);
        next
    }

    /// The body of this loop can copy the array. PHP makes an element a
    /// reference in all owners of the array, so here they are references
    /// before there are other owners.
    pub fn copied(&self) {
        self.0.copied.set(true);
    }

    /// Ends the loop before the last element of `array`. The elements it did
    /// not get to are plain again, as they always were in PHP. In an array
    /// with other owners they cannot be, and a loop that is only dropped, as
    /// by a `return`, has no array at hand: they stay on the list of
    /// `ahead.rs`.
    pub fn end(self, array: &mut Shared<PhpArray>) {
        let walk = &*self.0;
        let mark = array.mark.number();
        if walk.copied.get()
            && let Some(next) = walk.position_in(mark)
            && !walk.leaves_to_another(mark)
            && let Some(array) = Shared::get_mut(array)
        {
            array.end_ahead_from(next);
        }
    }

    /// Takes the mark off an array in which the loop found no more elements,
    /// so that later copies of it need not look for the loops in it.
    pub fn leave(self, array: &mut PhpArray) {
        let mark = array.mark;
        drop(self);
        let others = with_running(|running| running.iter().any(|walk| walk.knows(mark.number())));
        if others == Some(false) {
            array.mark = Mark::NONE;
        }
    }

    /// [`LiveWalk::position_in`] for an object, by its id: the loop starts again in another.
    pub fn position_in_object(&self, id: u32) -> usize {
        let walk = &*self.0;
        if walk.stands_in.replace(id | OBJECT) != id | OBJECT {
            walk.copies.borrow_mut().clear();
            walk.next.set(0);
        }
        walk.next.get()
    }

    /// The next round looks from slot `next`.
    #[inline(always)]
    pub fn go_to(&self, next: usize) {
        self.0.next.set(next);
    }

    /// The loop of a snapshot's copy. `mark` answers which mark the copy has
    /// of the array with the given one.
    pub(crate) fn fork(&self, mut mark: impl FnMut(u32) -> u32) -> Self {
        let walk = &*self.0;
        let stands_in = match walk.stands_in.get() {
            array @ 1..MARKS => mark(array),
            unstarted_or_object => unstarted_or_object,
        };
        let copies = walk.copies.borrow();
        Self::running(Walk {
            copied: Cell::new(walk.copied.get()),
            prepared: Cell::new(walk.prepared.get()),
            stands_in: Cell::new(stands_in),
            next: Cell::new(walk.next.get()),
            copies: RefCell::new(
                copies
                    .iter()
                    .map(|&(copy, next)| (mark(copy), next))
                    .collect(),
            ),
        })
    }
}

impl Drop for LiveWalk {
    fn drop(&mut self) {
        let _ = RUNNING.try_with(|running| {
            let mut running = running.borrow_mut();
            // Loops mostly end in the opposite order of their start.
            if let Some(index) = running.iter().rposition(|walk| Rc::ptr_eq(walk, &self.0)) {
                running.remove(index);
            }
        });
    }
}

impl PhpArray {
    /// Makes the elements from slot `next` on plain that are no references in
    /// PHP.
    fn end_ahead_from(&mut self, next: usize) {
        match &mut self.storage {
            Storage::List(values) => {
                let slots = values.get_mut(next..).unwrap_or_default();
                slots.iter_mut().flatten().for_each(end_ahead);
            }
            Storage::Map(map) => {
                let entries = map.entries.get_mut(next..).unwrap_or_default();
                let slots = entries.iter_mut().filter_map(|entry| entry.value.as_mut());
                slots.for_each(end_ahead);
            }
        }
    }

    /// Makes the element at `position` a reference.
    #[inline(always)]
    fn make_reference_at(&mut self, position: usize) {
        let slot = match &mut self.storage {
            Storage::List(values) => values.get_mut(position),
            Storage::Map(map) => map.entries.get_mut(position).map(|entry| &mut entry.value),
        };
        if let Some(Some(slot)) = slot
            && !matches!(slot, Value::Reference(_))
        {
            let value = std::mem::take(slot);
            *slot = Value::Reference(Shared::new(RefCell::new(value)));
        }
    }

    /// Moves the loops along when the holes go: each keeps the number of
    /// elements it has behind it.
    pub(super) fn move_loops_past_holes(&self) {
        self.mark.move_loops(|next| self.live_before(next));
    }

    /// Moves the loops along for `array_shift()`. `renumbers` says whether
    /// a remaining integer key changes.
    pub(super) fn move_loops_for_shift(&self, renumbers: impl Fn() -> bool) {
        self.mark.move_loops(|next| {
            let passed = self.live_before(next);
            // A loop past the last element stays at that slot number, so it
            // does not see what is appended to the slots that came free.
            if passed == self.len() && passed > 1 && renumbers() {
                // PHP's slot number of a list's element is its key.
                let first_slot = usize::try_from(self.list_start).unwrap_or(0);
                return first_slot + next.min(self.slots_in_use());
            }
            passed.saturating_sub(1)
        });
    }

    /// Moves the loops along for `array_unshift()` of `count` values.
    pub fn move_loops_for_unshift(&self, count: usize) {
        self.mark
            .move_loops(|next| next.min(self.slots_in_use()) + count);
    }

    /// Moves the loops along for `array_splice()`: the elements in `removed`,
    /// counted from the first, make place for `inserted` others.
    ///
    /// PHP copies the elements one by one, and at each moves the loops that
    /// are at its old slot to its new one. When elements move up, a loop is
    /// moved again at the slot it got, and so passes elements without
    /// visiting them.
    pub fn move_loops_for_splice(&self, removed: std::ops::Range<usize>, inserted: usize) {
        self.mark.move_loops(|next| {
            // PHP's slot number of a list's element is its key.
            let (is_list, first_slot) = match &self.storage {
                Storage::List(_) => (true, usize::try_from(self.list_start).unwrap_or(0)),
                Storage::Map(_) => (false, 0),
            };
            let used = first_slot + self.slots_in_use();
            let mut at = first_slot.saturating_add(next).min(used);
            let mut kept_slots = 0;
            let mut from = 0;
            for element in 0..self.len() {
                let Some(position) = self.live_from(from) else {
                    break;
                };
                from = position + 1;
                let slot = first_slot + position;
                let is_here = at == slot;
                if element < removed.start {
                    kept_slots = slot + 1;
                    if is_here {
                        at = element;
                    }
                } else if element < removed.end {
                    // The slots behind the last element go with it.
                    if slot + 1 == used {
                        at = at.min(kept_slots);
                    }
                    if is_list && is_here && at == slot {
                        at = removed.end;
                    }
                } else if is_here {
                    at = element - removed.len() + inserted;
                }
            }
            at
        });
    }

    /// `sorted`, the elements of this array in another order, as the array
    /// that takes its place in a variable. PHP sorts in place: a loop by
    /// reference goes on at the same slot number.
    pub fn sorted_into(&self, sorted: Self) -> Self {
        self.mark_in_place();
        self.continued_by(sorted)
    }

    /// The mark of this array, for its elements in another order.
    pub(super) fn mark_in_place(&self) -> Mark {
        self.mark.move_loops(|next| next.min(self.slots_in_use()));
        self.mark
    }

    /// `contents` as the array that takes the place of this one in a
    /// variable where PHP changes the array itself, so that loops by
    /// reference over this one go on there.
    pub fn continued_by(&self, mut contents: Self) -> Self {
        contents.mark = self.mark.of_copy();
        contents
    }

    /// The slots up to the last element.
    fn slots_in_use(&self) -> usize {
        self.last_position().map_or(0, |last| last + 1)
    }

    /// The mark, when a running loop knows it: a snapshot has to copy the
    /// array, and give the copy a mark of its own.
    pub(crate) fn walked_mark(&self) -> Option<u32> {
        if self.mark == Mark::NONE {
            return None;
        }
        let mark = self.mark.number();
        with_running(|running| running.iter().any(|walk| walk.knows(mark)))?.then_some(mark)
    }

    pub(crate) fn set_mark(&mut self, mark: u32) {
        self.mark = Mark::from_number(mark);
    }
}

/// A mark for the snapshot's copy of a walked array.
pub(crate) fn new_mark() -> u32 {
    with_running(Mark::new).unwrap_or_default().number()
}
