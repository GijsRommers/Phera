//! SPL objects can own other native objects without recursing when they are freed.
//!
//! ```php
//! $value = 0;
//! for ($i = 0; $i < 100000; $i++) $value = new ArrayObject([$value]);
//! unset($value);
//! ```

use std::{any::Any, cell::RefCell};

use phera_extension_api::value::Fork;
pub(crate) use phera_extension_api::value::Held;
use phera_extension_api::{NativeError, Object, Value};

use crate::busy;

struct Stored<T: 'static>(Option<T>);

thread_local! {
    static DROPPING: RefCell<Option<Vec<Box<dyn Any>>>> = const { RefCell::new(None) };
}

impl<T: 'static> Drop for Stored<T> {
    fn drop(&mut self) {
        let mut value = self.0.take();
        let outermost = DROPPING.try_with(|pending| {
            let mut pending = pending.borrow_mut();
            if let Some(queue) = pending.as_mut() {
                if let Some(value) = value.take() {
                    queue.push(Box::new(value));
                }
                false
            } else {
                *pending = Some(Vec::new());
                true
            }
        });
        if !matches!(outermost, Ok(true)) {
            return;
        }

        drop(value);
        loop {
            let next = DROPPING.with(|pending| {
                let mut pending = pending.borrow_mut();
                let next = pending.as_mut().and_then(Vec::pop);
                if next.is_none() {
                    *pending = None;
                }
                next
            });
            let Some(next) = next else { break };
            drop(next);
        }
    }
}

pub(crate) fn store<T: 'static>(object: &Object, value: T) -> Result<(), NativeError> {
    object.note_native_write();
    *object.native.try_borrow_mut().map_err(|_| busy())? = Some(Box::new(Stored(Some(value))));
    Ok(())
}

pub(crate) fn read_state<T: Default + 'static, R>(
    object: &Object,
    read: impl FnOnce(&T) -> R,
) -> Result<R, NativeError> {
    let data = object.native.try_borrow().map_err(|_| busy())?;
    Ok(
        match data
            .as_ref()
            .and_then(|state| state.downcast_ref::<Stored<T>>())
            .and_then(|state| state.0.as_ref())
        {
            Some(state) => read(state),
            None => read(&T::default()),
        },
    )
}

pub(crate) fn update_state<T: Default + 'static, R>(
    object: &Object,
    change: impl FnOnce(&mut T) -> R,
) -> Result<R, NativeError> {
    object.note_native_write();
    let mut data = object.native.try_borrow_mut().map_err(|_| busy())?;
    let state = data
        .get_or_insert_with(|| Box::new(Stored(Some(T::default()))))
        .downcast_mut::<Stored<T>>()
        .and_then(|state| state.0.as_mut())
        .ok_or_else(|| NativeError::error("Invalid SPL object state"))?;
    Ok(change(state))
}

/// Copy an element by value. Only a PHP reference requires a cell borrow.
#[inline(always)]
pub(crate) fn copy_value(value: &Value) -> Value {
    match value {
        Value::Reference(cell) => cell.borrow().duplicate(),
        value => value.duplicate(),
    }
}

/// Direct handlers can decline when the object has no state yet. In
/// particular a missing state need not construct a default container to
/// discover that its first element is absent.
#[inline]
pub(crate) fn read_present<T: 'static, R>(
    object: &Object,
    read: impl FnOnce(&T) -> Option<R>,
) -> Option<R> {
    let data = object.native.try_borrow().ok()?;
    let state = data.as_deref()?.downcast_ref::<Stored<T>>()?;
    read(state.0.as_ref()?)
}

#[inline]
pub(crate) fn update_present_state<T: 'static, R>(
    object: &Object,
    change: impl FnOnce(&mut T) -> R,
) -> Result<Option<R>, NativeError> {
    object.note_native_write();
    let mut data = object.native.try_borrow_mut().map_err(|_| busy())?;
    let Some(stored) = data.as_deref_mut() else {
        return Ok(None);
    };
    let state = stored
        .downcast_mut::<Stored<T>>()
        .and_then(|state| state.0.as_mut())
        .ok_or_else(|| NativeError::error("Invalid SPL object state"))?;
    Ok(Some(change(state)))
}

/// A direct write declines before entering the handler if storage isn't
/// initialized or borrowed elsewhere. The contextual path handles both.
#[inline]
pub(crate) fn update_present<T: 'static, R>(
    object: &Object,
    change: impl FnOnce(&mut T) -> Option<R>,
) -> Option<R> {
    let mut data = object.native.try_borrow_mut().ok()?;
    let state = data.as_deref_mut()?.downcast_mut::<Stored<T>>()?;
    object.note_native_write();
    change(state.0.as_mut()?)
}

/// [`update_present`] that starts with the default state, for the first
/// write to a new container.
#[inline]
pub(crate) fn update_or_start<T: Default + 'static, R>(
    object: &Object,
    change: impl FnOnce(&mut T) -> Option<R>,
) -> Option<R> {
    let mut data = object.native.try_borrow_mut().ok()?;
    let state = data
        .get_or_insert_with(|| Box::new(Stored(Some(T::default()))))
        .downcast_mut::<Stored<T>>()?;
    object.note_native_write();
    change(state.0.as_mut()?)
}

/// How a fork of a snapshot copies one kind of SPL state: a clone, with
/// every PHP value inside replaced by the fork's copy.
///
/// ```php
/// $queue = new SplQueue;
/// $queue->enqueue(new Job);
/// Phera\snapshot();   // each request's queue holds its own Job
/// ```
pub(crate) trait ForkValues: Clone + 'static {
    /// Replaces the values of this clone by the fork's; an error says why
    /// the state cannot be copied (an iteration in progress).
    fn fork_values(&mut self, fork: &mut Fork<'_>) -> Result<(), String>;

    /// Passes all it holds to `visit`, for a fork that a request left
    /// unchanged; `false` when something is refused, or by a state that is
    /// always copied.
    fn trace_kept(&self, _visit: Visit<'_>) -> bool {
        false
    }
}

pub(crate) type Visit<'a> = &'a mut dyn FnMut(Held<'_>) -> bool;

type Forked = Result<Box<dyn Any>, String>;

/// What a snapshot does with one kind of state; each answers `None` for a
/// state of another kind.
pub(crate) struct StoredFork {
    fork: fn(&dyn Any, &mut Fork<'_>) -> Option<Forked>,
    keep: fn(&dyn Any, Visit<'_>) -> Option<bool>,
}

pub(crate) const fn stored<T: ForkValues>() -> StoredFork {
    StoredFork {
        fork: fork_as::<T>,
        keep: keep_as::<T>,
    }
}

fn keep_as<T: ForkValues>(state: &dyn Any, visit: Visit<'_>) -> Option<bool> {
    let stored = state.downcast_ref::<Stored<T>>()?;
    Some(
        stored
            .0
            .as_ref()
            .is_some_and(|state| state.trace_kept(visit)),
    )
}

fn fork_as<T: ForkValues>(state: &dyn Any, fork: &mut Fork<'_>) -> Option<Forked> {
    let stored = state.downcast_ref::<Stored<T>>()?;
    let mut copy = stored.0.clone();
    if let Some(copy) = &mut copy
        && let Err(reason) = copy.fork_values(fork)
    {
        return Some(Err(reason));
    }
    Some(Ok(Box::new(Stored(copy))))
}

/// Every SPL state kind a fork can copy.
const FORKS: &[StoredFork] = &[
    crate::arrays::FORK,
    crate::linked_list::FORK,
    crate::heap::FORK,
    crate::fixed_array::FORK,
    crate::object_storage::FORK,
    crate::multiple_iterator::FORK,
    crate::weak::FORK,
    crate::weak::REFERENCE_FORK,
];

/// The fork hook of every SPL class with native state.
pub(crate) fn fork_spl(
    _object: &Object,
    state: &dyn Any,
    fork: &mut Fork<'_>,
) -> Result<Box<dyn Any>, String> {
    FORKS
        .iter()
        .find_map(|kind| (kind.fork)(state, fork))
        .unwrap_or_else(|| Err("it is iterating, or its state cannot be copied".into()))
}

/// The keep hook of every SPL class with native state: all writes go through
/// the functions above.
pub(crate) fn keep_spl(state: &dyn Any, visit: Visit<'_>) -> bool {
    FORKS
        .iter()
        .find_map(|kind| (kind.keep)(state, visit))
        .unwrap_or(false)
}

/// Maps a value in place.
pub(crate) fn fork_value(value: &mut Value, fork: &mut Fork<'_>) {
    *value = fork.value(value);
}
