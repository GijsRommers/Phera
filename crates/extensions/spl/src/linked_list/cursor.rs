//! Foreach has its own linked list cursor and snapshots the selected iterator mode.
//!
//! ```php
//! foreach ($queue as $value) { echo $value; }
//! var_dump($queue->current()); // unchanged by foreach
//! ```

use phera_extension_api::value::Shared;

use phera_extension_api::{Context, NativeError, NativeIterator, NativeResult, Object, Value};

use super::{Consumption, List, Mode, Order, Position, read, update};
use crate::{This, receiver};

impl Position {
    fn rewind(list: &mut List, order: Order) -> Self {
        let len = list.entries.len();
        list.ids
            .get_or_insert_with(|| Box::new(super::Identities::new(len)));
        let (index, key) = match order {
            Order::Fifo => (Some(0), 0),
            Order::Lifo => (len.checked_sub(1), len as i64 - 1),
        };
        let entry = index.and_then(|slot| Self::entry(list, slot));
        Self { entry, key }
    }

    fn entry(list: &List, slot: usize) -> Option<(usize, u64)> {
        list.entries.get(slot)?;
        Some((slot, list.ids.as_ref()?.at(slot)))
    }

    fn locate(self, list: &List) -> Option<usize> {
        let (hint, identity) = self.entry?;
        let ids = list.ids.as_ref()?;
        if let Some(explicit) = &ids.explicit {
            if explicit.get(hint) == Some(&identity) {
                return Some(hint);
            }
            return explicit.iter().position(|&id| id == identity);
        }
        let slot = usize::try_from(identity.wrapping_sub(ids.first)).ok()?;
        (slot < list.entries.len()).then_some(slot)
    }

    fn advance(&mut self, list: &mut List, mode: Mode) {
        let Some(position) = self.locate(list) else {
            self.entry = None;
            return;
        };
        let next = match mode.order {
            Order::Fifo => position.checked_add(1),
            Order::Lifo => position.checked_sub(1),
        };
        let entry = next.and_then(|slot| Self::entry(list, slot));
        self.entry = match (mode.order, mode.consumption) {
            (Order::Fifo, Consumption::Delete) => {
                list.remove(0);
                entry.map(|(slot, id)| (slot.saturating_sub(1), id))
            }
            (Order::Fifo, Consumption::Keep) => {
                self.key = self.key.saturating_add(1);
                entry
            }
            (Order::Lifo, consumption) => {
                self.key = self.key.saturating_sub(1);
                if matches!(consumption, Consumption::Delete) {
                    list.remove(list.entries.len() - 1);
                }
                entry
            }
        };
    }

    fn value(self, list: &List) -> Value {
        self.locate(list)
            .and_then(|slot| list.entries.get(slot))
            .map_or(Value::Null, crate::native_state::copy_value)
    }
}

pub(super) fn create(
    _: &mut dyn Context,
    object: Shared<Object>,
) -> Result<Box<dyn NativeIterator>, NativeError> {
    let mode = read(&object, |list| list.mode(&object))?;
    Ok(Box::new(Cursor {
        object,
        mode,
        position: Position::default(),
        started: false,
    }))
}

struct Cursor {
    object: Shared<Object>,
    mode: Mode,
    position: Position,
    started: bool,
}

impl NativeIterator for Cursor {
    fn rewind(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        self.started = false;
        self.position = update(&self.object, |list| Position::rewind(list, self.mode.order))?;
        Ok(())
    }
    fn advance(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        update(&self.object, |list| self.position.advance(list, self.mode))
    }
    fn valid(&mut self, _: &mut dyn Context) -> Result<bool, NativeError> {
        read(&self.object, |list| self.position.locate(list).is_some())
    }
    fn current(&mut self, _: &mut dyn Context) -> NativeResult {
        self.started = true;
        read(&self.object, |list| self.position.value(list))
    }
    fn key(&mut self, _: &mut dyn Context) -> NativeResult {
        Ok(Value::Int(self.position.key))
    }

    fn next_entry(&mut self, with_key: bool) -> Option<(Value, Option<Value>)> {
        if matches!(self.mode.consumption, Consumption::Delete) {
            return None;
        }
        let (position, value) = read(&self.object, |list| {
            let slot = self.position.locate(list)?;
            let (slot, key) = if self.started {
                match self.mode.order {
                    Order::Fifo => (slot + 1, self.position.key.saturating_add(1)),
                    Order::Lifo => (slot.checked_sub(1)?, self.position.key.saturating_sub(1)),
                }
            } else {
                (slot, self.position.key)
            };
            let entry = list.entries.get(slot)?;
            Some((
                Position {
                    entry: Position::entry(list, slot),
                    key,
                },
                crate::native_state::copy_value(entry),
            ))
        })
        .ok()??;
        self.position = position;
        self.started = true;
        Some((value, with_key.then_some(Value::Int(position.key))))
    }
}

pub(super) fn rewind(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    update(object, |list| {
        let order = list.mode(object).order;
        list.cursor = Position::rewind(list, order);
        Value::Null
    })
}

fn advance(this: This<'_>, reverse: bool) -> NativeResult {
    let object = receiver(this)?;
    update(object, |list| {
        let mut position = list.cursor;
        let mut mode = list.mode(object);
        if reverse {
            mode.order = mode.order.reversed();
        }
        position.advance(list, mode);
        list.cursor = position;
        Value::Null
    })
}

pub(super) fn next(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    advance(this, false)
}

pub(super) fn prev(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    advance(this, true)
}

pub(super) fn current(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    read(receiver(this)?, |list| list.cursor.value(list))
}

pub(super) fn key(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    read(receiver(this)?, |list| Value::Int(list.cursor.key))
}

pub(super) fn valid(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    read(receiver(this)?, |list| {
        Value::Bool(list.cursor.locate(list).is_some())
    })
}
