//! Fixed arrays iterate by index and expose each null slot.
//!
//! ```php
//! foreach (new SplFixedArray(2) as $index => $value) {}
//! ```

use phera_extension_api::value::Shared;
use phera_extension_api::{Context, NativeError, NativeIterator, NativeResult, Object, Value};

use super::read;
use crate::{This, receiver};

pub(super) fn cursor(
    _: &mut dyn Context,
    object: Shared<Object>,
) -> Result<Box<dyn NativeIterator>, NativeError> {
    Ok(Box::new(Cursor {
        object,
        index: 0,
        started: false,
    }))
}

pub(super) fn get_iterator(context: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let cursor = cursor(context, receiver(this)?.clone())?;
    context.create_iterator(cursor)
}

struct Cursor {
    object: Shared<Object>,
    index: usize,
    started: bool,
}

impl NativeIterator for Cursor {
    fn rewind(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        self.started = false;
        self.index = 0;
        Ok(())
    }

    fn advance(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        self.index = self.index.saturating_add(1);
        Ok(())
    }

    fn valid(&mut self, _: &mut dyn Context) -> Result<bool, NativeError> {
        read(&self.object, |fixed| self.index < fixed.slots.len())
    }

    fn next_entry(&mut self, with_key: bool) -> Option<(Value, Option<Value>)> {
        let index = self.index.checked_add(usize::from(self.started))?;
        let value = read(&self.object, |fixed| fixed.slots.get(index).cloned()).ok()??;
        self.index = index;
        self.started = true;
        Some((value, with_key.then_some(Value::Int(index as i64))))
    }

    fn current(&mut self, _: &mut dyn Context) -> NativeResult {
        self.started = true;
        read(&self.object, |fixed| {
            fixed.slots.get(self.index).cloned().unwrap_or(Value::Null)
        })
    }

    fn key(&mut self, _: &mut dyn Context) -> NativeResult {
        Ok(Value::Int(self.index as i64))
    }
}
