//! References that a `foreach` by reference made before PHP does.
//!
//! PHP makes an element a reference when the loop gets to it. A loop whose
//! body can copy the array makes all of them at its start here, see
//! `walks.rs`. Until the loop gets there, PHP code has to find a plain value:
//!
//! ```php
//! $list = [1, 2];
//! foreach ($list as &$entry) {
//!     $padded = array_pad($list, 3, 0); // takes references as they are
//!     break;
//! }
//! $list[1] = 9;                         // $padded[1] is still 2
//! ```
//!
//! Only `$list[0]` is a reference in PHP. [`AHEAD`] lists each reference of
//! this kind by its address, from the moment the loop makes it until the loop
//! or `&$list[1]` gets to it. The list holds the cell weakly: that keeps the
//! address from being used again, and no value alive. It does not matter
//! which arrays hold the reference, or how the loop ended.
//!
//! A reference with no weak handle is in no list, which is all that is asked
//! of nearly every one.

use std::cell::RefCell;

use foldhash::{HashMap, HashMapExt};

use super::PhpArray;
use crate::{Shared, Value, WeakValue};

type Cell = RefCell<Value>;

thread_local! {
    static AHEAD: RefCell<Option<Ahead>> = const { RefCell::new(None) };
}

struct Ahead {
    cells: HashMap<usize, WeakValue<Cell>>,
    /// At this size the cells that are gone leave the list.
    sweep_at: usize,
}

/// The smallest list worth a sweep.
const SMALL: usize = 64;

impl Ahead {
    fn add(&mut self, cell: &Shared<Cell>) {
        if self.cells.len() >= self.sweep_at {
            self.sweep();
        }
        self.cells.insert(address(cell), Shared::downgrade(cell));
    }

    fn sweep(&mut self) {
        self.cells.retain(|_, cell| cell.strong_count() != 0);
        self.sweep_at = SMALL.max(self.cells.len() * 2);
    }
}

fn address(cell: &Shared<Cell>) -> usize {
    Shared::as_ptr(cell) as usize
}

/// `None` while the thread ends and has no list any more, or when it never
/// had one.
fn with_list<R>(use_: impl FnOnce(&mut Ahead) -> R) -> Option<R> {
    AHEAD
        .try_with(|list| list.borrow_mut().as_mut().map(use_))
        .ok()
        .flatten()
}

/// Makes the values that `slots` gives references which PHP does not have yet.
pub(super) fn make_ahead<'a>(slots: impl Iterator<Item = &'a mut Value>) {
    let _ = AHEAD.try_with(|list| {
        let mut list = list.borrow_mut();
        let list = list.get_or_insert_with(|| Ahead {
            cells: HashMap::new(),
            sweep_at: SMALL,
        });
        for slot in slots {
            let cell = Shared::new(RefCell::new(std::mem::take(slot)));
            list.add(&cell);
            *slot = Value::Reference(cell);
        }
    });
}

/// Whether PHP has a plain value where this reference is.
#[inline(always)]
pub(super) fn is_ahead(cell: &Shared<Cell>) -> bool {
    Shared::weak_count(cell) != 0 && is_listed(cell)
}

#[cold]
#[inline(never)]
fn is_listed(cell: &Shared<Cell>) -> bool {
    Shared::strong_count(cell) == 1
        && with_list(|list| list.cells.contains_key(&address(cell))) == Some(true)
}

/// From here on PHP has this reference too: a loop got to the element, or
/// `&` took it. It stays one when nothing else holds it any more.
#[inline(always)]
pub fn reference_taken(cell: &Shared<Cell>) {
    if Shared::weak_count(cell) != 0 {
        leave_list(cell);
    }
}

#[cold]
#[inline(never)]
fn leave_list(cell: &Shared<Cell>) {
    with_list(|list| list.cells.remove(&address(cell)));
}

/// Frees what the list still has of references that are gone. Called at the
/// end of a request, whose large arrays may have been on it.
pub fn forget_dead_references() {
    let _ = AHEAD.try_with(|list| {
        let mut list = list.borrow_mut();
        if let Some(ahead) = list.as_mut() {
            ahead.sweep();
            match ahead.cells.is_empty() {
                true => *list = None,
                false => ahead.cells.shrink_to_fit(),
            }
        }
    });
}

/// Makes the element plain again when PHP has no reference there.
pub(super) fn end_ahead(slot: &mut Value) {
    let Value::Reference(cell) = slot else {
        return;
    };
    if is_ahead(cell)
        && let Ok(value) = cell
            .try_borrow_mut()
            .map(|mut cell| std::mem::take(&mut *cell))
    {
        *slot = value;
    }
}

/// `copy`, which a snapshot made of `original`, stands for the same.
pub(crate) fn copy_ahead(original: &Shared<Cell>, copy: &Shared<Cell>) {
    if Shared::weak_count(original) != 0 {
        with_list(|list| {
            if list.cells.contains_key(&address(original)) {
                list.add(copy);
            }
        });
    }
}

impl PhpArray {
    /// An element for a function that PHP lets copy the reference itself,
    /// also when nothing else holds it. [`PhpArray::copy_element`] is for all
    /// others.
    ///
    /// ```php
    /// $list = [1, 2];
    /// foreach ($list as &$entry) {}
    /// unset($entry);
    /// $padded = array_pad($list, 3, 0);
    /// $list[0] = 9;                     // $padded[0] is 9 too
    /// ```
    #[inline(always)]
    pub fn raw_element(value: &Value) -> Value {
        match value {
            Value::Reference(cell) if is_ahead(cell) => value.deref().clone(),
            value => value.clone(),
        }
    }
}
