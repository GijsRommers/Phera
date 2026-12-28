//! Sifting keeps the better child above its siblings. Equal priorities keep
//! their place during insertion but extraction moves the last element to the root.
//!
//! ```php
//! $queue->insert('first', 1);
//! $queue->insert('second', 1);
//! echo $queue->extract(); // first
//! ```

use phera_extension_api::value::Shared;
use std::{cmp::Ordering, convert::Infallible};

use phera_extension_api::{Context, NativeError, Object, Value, value};

use super::{Entry, Heap, Status, read, update};

#[derive(Clone, Copy)]
enum Sift {
    Up(usize),
    ChooseChild(usize),
    Descend { root: usize, child: usize },
    Complete,
}

impl Sift {
    fn pair(&self, length: usize) -> Option<(usize, usize)> {
        match *self {
            Self::Up(position) if position != 0 => Some(((position - 1) / 2, position)),
            Self::ChooseChild(root) => {
                let left = root.checked_mul(2)?.checked_add(1)?;
                if left >= length {
                    return None;
                }
                let right = left + 1;
                // PHP still compares the old bottom against the left child
                // when the right slot is the one just removed. That bottom
                // travels at the root of our current subtree.
                Some((if right < length { right } else { root }, left))
            }
            Self::Descend { root, child } => Some((root, child)),
            _ => None,
        }
    }

    fn ordered(
        self,
        items: &mut [Entry],
        pair: (usize, usize),
        ordering: Ordering,
    ) -> Result<Self, NativeError> {
        let (left, right) = pair;
        let swap = |items: &mut [Entry]| {
            if left >= items.len() || right >= items.len() {
                return Err(NativeError::error("Heap changed during comparison"));
            }
            items.swap(left, right);
            Ok(())
        };
        Ok(match self {
            Self::ChooseChild(root) => Self::Descend {
                root,
                child: if ordering.is_gt() { left } else { right },
            },
            Self::Up(_) if ordering.is_lt() => {
                swap(items)?;
                Self::Up(left)
            }
            Self::Descend { .. } if left != right && ordering.is_lt() => {
                swap(items)?;
                Self::ChooseChild(right)
            }
            _ => Self::Complete,
        })
    }
}

pub(super) enum Change {
    Insert(Entry),
    Remove,
}

impl Change {
    fn begin(self, heap: &mut Heap) -> Result<(Sift, Option<Entry>), NativeError> {
        heap.validate(true)?;
        let change = match self {
            Self::Insert(entry) => {
                let position = heap.items.len();
                match entry.weight() {
                    Value::Int(_) => {}
                    Value::String(_) | Value::InternedStr(_) => heap.string_weights += 1,
                    _ => heap.other_weights += 1,
                }
                heap.items.push(entry);
                (Sift::Up(position), None)
            }
            Self::Remove if heap.items.is_empty() => return Ok((Sift::Complete, None)),
            Self::Remove => {
                let removed = heap.items.swap_remove(0);
                match removed.weight() {
                    Value::Int(_) => {}
                    Value::String(_) | Value::InternedStr(_) => heap.string_weights -= 1,
                    _ => heap.other_weights -= 1,
                }
                (Sift::ChooseChild(0), Some(removed))
            }
        };
        heap.status = Status::Modifying;
        Ok(change)
    }
}

fn finish(heap: &mut Heap, failed: bool) {
    heap.status = if failed {
        Status::Corrupted
    } else {
        Status::Ready
    };
}

fn native_order(
    context: &mut dyn Context,
    left: &Value,
    right: &Value,
    reverse: bool,
) -> Result<Ordering, NativeError> {
    let (left, right) = if reverse {
        (right, left)
    } else {
        (left, right)
    };
    if let (Value::Int(left), Value::Int(right)) = (left, right) {
        return Ok(left.cmp(right));
    }
    Ok(value::compare(left, right, context.diagnostics())?.cmp(&0))
}

pub(super) fn apply_native(
    context: &mut dyn Context,
    object: &Object,
    change: Change,
) -> Result<Option<Entry>, NativeError> {
    let reverse = object.class.is_instance_of("SplMinHeap");
    update(object, |heap| {
        let (sift, removed) = change.begin(heap)?;
        let result = sift_native(&mut heap.items, sift, |left, right| {
            native_order(context, left, right, reverse)
        });
        finish(heap, result.is_err());
        result.map(|()| removed)
    })?
}

/// Native comparisons run with the entries already borrowed. Compare the
/// right child first and favor the left on ties, as PHP does.
fn sift_native<E>(
    items: &mut [Entry],
    sift: Sift,
    mut order: impl FnMut(&Value, &Value) -> Result<Ordering, E>,
) -> Result<(), E> {
    match sift {
        Sift::Up(mut slot) => {
            while slot > 0 {
                let parent = (slot - 1) / 2;
                if !order(items[parent].weight(), items[slot].weight())?.is_lt() {
                    break;
                }
                items.swap(parent, slot);
                slot = parent;
            }
        }
        Sift::ChooseChild(mut slot) => {
            while slot < items.len() / 2 {
                let left = 2 * slot + 1;
                let right = left + 1;
                let child = if right < items.len()
                    && order(items[right].weight(), items[left].weight())?.is_gt()
                {
                    right
                } else {
                    left
                };
                if !order(items[slot].weight(), items[child].weight())?.is_lt() {
                    break;
                }
                items.swap(slot, child);
                slot = child;
            }
        }
        Sift::Complete | Sift::Descend { .. } => {}
    }
    Ok(())
}

pub(super) fn direct_weight(value: &Value) -> bool {
    matches!(
        value,
        Value::Int(_) | Value::String(_) | Value::InternedStr(_)
    )
}

pub(super) fn apply_direct(
    heap: &mut Heap,
    change: Change,
    reverse: bool,
) -> Option<Option<Entry>> {
    // insert_direct checks the raw tag before copying an argument. Decline
    // before changing a heap that already contains any other kind of weight.
    debug_assert!(!matches!(&change, Change::Insert(entry) if !direct_weight(entry.weight())));
    if heap.other_weights != 0 {
        return None;
    }
    let (sift, removed) = change.begin(heap).ok()?;
    // Choose the comparison once, outside the sift loop.
    if heap.string_weights != 0 {
        let Ok(()) = sift_native(&mut heap.items, sift, |a, b| {
            let (a, b) = if reverse { (b, a) } else { (a, b) };
            let order = match (a.as_str_bytes(), b.as_str_bytes()) {
                (Some(a), Some(b)) => value::smart_strcmp(a, b),
                _ => value::compare(a, b, &mut value::NoDiagnostics)
                    .expect("integer and string comparisons are infallible"),
            };
            Ok::<_, Infallible>(order.cmp(&0))
        });
    } else {
        sift_integers(&mut heap.items, sift, reverse);
    }
    finish(heap, false);
    Some(removed)
}

/// The inserted entry (or former bottom) is the same at every level.
/// Read its weight once. Complementing the signed key orders a min-heap
/// without negating PHP_INT_MIN. No PHP callback can run in this path.
fn sift_integers(items: &mut [Entry], sift: Sift, reverse: bool) {
    let mask = if reverse { -1 } else { 0 };
    let rank = |entry: &Entry| {
        let Value::Int(number) = entry.weight() else {
            unreachable!("integer heap must contain only integer weights");
        };
        *number ^ mask
    };
    match sift {
        Sift::Up(mut slot) => {
            let inserted = rank(&items[slot]);
            while slot > 0 {
                let parent = (slot - 1) / 2;
                if rank(&items[parent]) >= inserted {
                    break;
                }
                items.swap(parent, slot);
                slot = parent;
            }
        }
        Sift::ChooseChild(mut slot) if items.len() > 1 => {
            let bottom = rank(&items[slot]);
            while slot < items.len() / 2 {
                let left = slot * 2 + 1;
                let right = left + 1;
                let left_rank = rank(&items[left]);
                // A missing second child or a tie selects the left.
                let right_rank = items.get(right).map_or(i64::MIN, rank);
                if bottom >= left_rank.max(right_rank) {
                    break;
                }
                let child = left + usize::from(right_rank > left_rank);
                items.swap(slot, child);
                slot = child;
            }
        }
        _ => {}
    }
}

pub(super) async fn apply_user(
    context: &mut dyn Context,
    object: &Shared<Object>,
    change: Change,
) -> Result<Option<Entry>, NativeError> {
    let (mut sift, removed) = update(object, |heap| change.begin(heap))??;
    let result = async {
        while let Some(pair) = sift.pair(read(object, |heap| heap.items.len())?) {
            let values = read(object, |heap| {
                let left = heap.items.get(pair.0).ok_or_else(missing)?.weight();
                let right = heap.items.get(pair.1).ok_or_else(missing)?.weight();
                Ok::<_, NativeError>(vec![left.clone(), right.clone()])
            })??;
            let result = context
                .call_protected_method(object.clone(), "compare", values)
                .await?;
            let order = value::to_int(&result, context.diagnostics())?.cmp(&0);
            sift = update(object, |heap| sift.ordered(&mut heap.items, pair, order))??;
        }
        Ok(removed)
    }
    .await;
    update(object, |heap| finish(heap, result.is_err()))?;
    result
}

fn missing() -> NativeError {
    NativeError::error("Heap changed during comparison")
}

pub(super) fn compare_values(
    context: &mut dyn Context,
    left: &Value,
    right: &Value,
    reverse: bool,
) -> Result<Value, NativeError> {
    Ok(Value::Int(
        native_order(context, left, right, reverse)? as i64
    ))
}
