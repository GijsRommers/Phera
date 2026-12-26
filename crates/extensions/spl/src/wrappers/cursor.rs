//! `foreach` over an iterator adapter.
//!
//! ```php
//! foreach (new LimitIterator(new ArrayIterator($rows), 0, 10) as $row) { ... }
//! ```
//!
//! PHP walks an adapter by calling its methods, which show in a backtrace
//! when the inner iterator is PHP code. Where the inner iterator is a cursor
//! that gives its next entry at once, nothing can see those calls, and the
//! adapter's state takes over the entry directly.

use std::rc::Rc;

use phera_extension_api::{
    Context, NativeError, NativeIterator, NativeResult, Object, Value, traversal::IteratorStep,
};

use super::{uninitialized, update};

/// The adapters that do more with an entry than keep it.
const OTHERS: [&str; 5] = [
    "FilterIterator",
    "InfiniteIterator",
    "NoRewindIterator",
    "AppendIterator",
    "CachingIterator",
];

pub(super) fn create(
    _: &mut dyn Context,
    object: Rc<Object>,
) -> Result<Box<dyn NativeIterator>, NativeError> {
    let passes_entries = !OTHERS.iter().any(|name| object.class.is_instance_of(name));
    Ok(Box::new(Cursor {
        object,
        passes_entries,
        started: false,
    }))
}

struct Cursor {
    object: Rc<Object>,
    /// Whether an entry of the inner iterator is an entry of this one.
    passes_entries: bool,
    /// Whether the loop has had the entry the adapter holds.
    started: bool,
}

impl NativeIterator for Cursor {
    fn by_method(&mut self, operation: IteratorStep) -> Option<Rc<Object>> {
        match operation {
            IteratorStep::Rewind => self.started = false,
            IteratorStep::Current => self.started = true,
            IteratorStep::Advance | IteratorStep::Valid | IteratorStep::Key => {}
        }
        Some(self.object.clone())
    }

    fn next_entry(&mut self, with_key: bool) -> Option<(Value, Option<Value>)> {
        if !self.passes_entries {
            return None;
        }
        let advances = self.started;
        let entry = update(&self.object, |state| {
            if advances {
                let position = state.position.saturating_add(1);
                if state.limit.is_some_and(|limit| limit.beyond(position)) {
                    return None;
                }
                let (value, key) = state.cursor.as_mut()?.next_entry(true)?;
                state.value = Some(value);
                state.key = key.unwrap_or(Value::Null);
                state.position = position;
            }
            let value = state.value.clone()?;
            Some((value, with_key.then(|| state.key.clone())))
        })
        .ok()??;
        self.started = true;
        Some(entry)
    }

    fn needs_input(&self, _: IteratorStep) -> bool {
        true
    }

    // Every step is a method call (`by_method`).
    fn rewind(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        Err(uninitialized())
    }

    fn advance(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        Err(uninitialized())
    }

    fn valid(&mut self, _: &mut dyn Context) -> Result<bool, NativeError> {
        Err(uninitialized())
    }

    fn current(&mut self, _: &mut dyn Context) -> NativeResult {
        Err(uninitialized())
    }

    fn key(&mut self, _: &mut dyn Context) -> NativeResult {
        Err(uninitialized())
    }
}
