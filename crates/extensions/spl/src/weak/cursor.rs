//! WeakMap traversal skips released keys and may give foreach a value reference.
//!
//! ```php
//! foreach ($map as $key => &$value) $value++;
//! ```

use phera_extension_api::value::Shared;

use phera_extension_api::{Context, NativeError, NativeIterator, NativeResult, Object, Value};

use super::{Map, references::current_reference};
use crate::{This, read_state, receiver, update_state};

pub(super) fn by_value(
    _: &mut dyn Context,
    map: Shared<Object>,
) -> Result<Box<dyn NativeIterator>, NativeError> {
    Ok(Box::new(Cursor::new(map, Mode::Value)?))
}

pub(super) fn by_reference(
    _: &mut dyn Context,
    map: Shared<Object>,
) -> Result<Box<dyn NativeIterator>, NativeError> {
    Ok(Box::new(Cursor::new(map, Mode::Reference)?))
}

pub(super) fn get_iterator(context: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let iterator = by_value(context, receiver(this)?.clone())?;
    context.create_iterator(iterator)
}

enum Mode {
    Value,
    Reference,
}

struct Cursor {
    map: Shared<Object>,
    index: usize,
    mode: Mode,
}

impl Cursor {
    /// A cursor at the start of `map`, which keeps its positions in place
    /// until the cursor is dropped (see `Entries::walk`).
    fn new(map: Shared<Object>, mode: Mode) -> Result<Cursor, NativeError> {
        update_state(&map, |state: &mut Map| state.walk(true))?;
        Ok(Cursor {
            map,
            index: 0,
            mode,
        })
    }

    fn entry(&self) -> Result<Option<(Shared<Object>, Value)>, NativeError> {
        read_state(&self.map, |state: &Map| state.at(self.index))
    }
}

impl Drop for Cursor {
    fn drop(&mut self) {
        // A map busy at this moment keeps its positions a little longer.
        let _ = update_state(&self.map, |state: &mut Map| state.walk(false));
    }
}

impl NativeIterator for Cursor {
    fn rewind(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        self.index = 0;
        Ok(())
    }
    /// PHP moves a loop off an entry as the entry is removed (by `unset`,
    /// or with its key), onto the next one; the loop's own step then goes
    /// one further, past that next entry.
    fn advance(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        let index = self.index;
        self.index = read_state(&self.map, |state: &Map| {
            if state.is_live(index) {
                index
            } else {
                state.next_live(index + 1)
            }
        })?
        .saturating_add(1);
        Ok(())
    }
    fn valid(&mut self, _: &mut dyn Context) -> Result<bool, NativeError> {
        let len = read_state(&self.map, |state: &Map| state.positions())?;
        while self.index < len {
            if self.entry()?.is_some() {
                return Ok(true);
            }
            self.index += 1;
        }
        Ok(false)
    }
    fn current(&mut self, _: &mut dyn Context) -> NativeResult {
        let Some((key, value)) = self.entry()? else {
            return Ok(Value::Null);
        };
        match self.mode {
            Mode::Value => Ok(value.deref().clone()),
            Mode::Reference => current_reference(&self.map, &key),
        }
    }
    fn key(&mut self, _: &mut dyn Context) -> NativeResult {
        Ok(self
            .entry()?
            .map_or(Value::Null, |(object, _)| Value::Object(object)))
    }
}
