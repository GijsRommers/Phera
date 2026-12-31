//! The storage iterator exposes objects as values and positions as integer keys.
//!
//! ```php
//! foreach ($storage as $index => $object) echo $storage->getInfo();
//! ```

use phera_extension_api::value::Shared;

use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeIterator, NativeResult, Object, Value, args,
};

use super::{CLASS, Entries, Storage, attach, detach, hash, read, update};
use crate::{This, receiver};

pub(super) fn rewind_cursor(object: &Object) -> Result<(), NativeError> {
    update(object, |state| {
        state.index = 0;
        state.slot = 0;
    })
}

pub(super) fn advance_cursor(object: &Object) -> Result<(), NativeError> {
    update(object, |state| {
        state.slot = state.slot.saturating_add(1);
        state.index = state.index.saturating_add(1);
    })
}

pub(super) fn current_object(object: &Object) -> NativeResult {
    read(object, |state| {
        state
            .entries
            .at(state.slot)
            .map(|entry| Value::Object(entry.object.clone()))
    })?
    .ok_or_else(|| NativeError::throw("RuntimeException", "Called current() on invalid iterator"))
}

pub(super) fn is_valid(object: &Object) -> Result<bool, NativeError> {
    read(object, |state| state.slot < state.entries.len())
}

pub(super) fn current_key(object: &Object) -> NativeResult {
    read(object, |state| Value::Int(state.index))
}

pub(super) fn create(
    _: &mut dyn Context,
    object: Shared<Object>,
) -> Result<Box<dyn NativeIterator>, NativeError> {
    Ok(Box::new(Cursor {
        object,
        started: false,
    }))
}

struct Cursor {
    object: Shared<Object>,
    started: bool,
}

impl NativeIterator for Cursor {
    fn rewind(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        self.started = false;
        rewind_cursor(&self.object)
    }
    fn advance(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        advance_cursor(&self.object)
    }
    fn valid(&mut self, _: &mut dyn Context) -> Result<bool, NativeError> {
        is_valid(&self.object)
    }
    fn current(&mut self, _: &mut dyn Context) -> NativeResult {
        self.started = true;
        current_object(&self.object)
    }
    fn key(&mut self, _: &mut dyn Context) -> NativeResult {
        current_key(&self.object)
    }

    fn next_entry(&mut self, with_key: bool) -> Option<(Value, Option<Value>)> {
        let result = crate::native_state::update_present(&self.object, |storage: &mut Storage| {
            let slot = storage.slot.saturating_add(usize::from(self.started));
            let entry = storage.entries.at(slot)?;
            let value = Value::Object(entry.object.clone());
            storage.slot = slot;
            storage.index = storage.index.saturating_add(i64::from(self.started));
            let key = with_key.then_some(Value::Int(storage.index));
            Some((value, key))
        })?;
        self.started = true;
        Some(result)
    }
}

pub(super) fn rewind(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    rewind_cursor(receiver(this)?)?;
    Ok(Value::Null)
}

pub(super) fn next(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    advance_cursor(receiver(this)?)?;
    Ok(Value::Null)
}

pub(super) fn valid(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    is_valid(receiver(this)?).map(Value::Bool)
}

pub(super) fn current(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    current_object(receiver(this)?)
}

pub(super) fn key(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    current_key(receiver(this)?)
}

pub(super) fn seek(_: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    let offset = args::int(args, 0).unwrap_or_default();
    update(receiver(this)?, |state| {
        let slot = usize::try_from(offset)
            .ok()
            .filter(|slot| *slot < state.entries.len());
        let Some(slot) = slot else {
            return Err(NativeError::throw(
                "OutOfBoundsException",
                format!("Seek position {offset} is out of range"),
            ));
        };
        state.slot = slot;
        state.index = offset;
        Ok(Value::Null)
    })?
}

pub(super) fn get_info(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    current_info(receiver(this)?)
}

pub(super) fn current_info(object: &Object) -> NativeResult {
    read(object, |state| {
        state
            .entries
            .at(state.slot)
            .map_or(Value::Null, |entry| entry.info.deref().clone())
    })
}

pub(super) fn set_info(_: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    update(receiver(this)?, |state| {
        if let Some(entry) = state.entries.at_mut(state.slot) {
            entry.info = args::value(args, 0).deref().clone();
        }
        Value::Null
    })
}

pub(super) fn native_count(_: &mut dyn Context, object: &Object) -> Result<i64, NativeError> {
    stored_count(object)
}

pub(super) fn stored_count(object: &Object) -> Result<i64, NativeError> {
    read(object, |state| state.entries.len() as i64)
}

pub(super) fn count(context: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    native_count(context, receiver(this)?).map(Value::Int)
}

pub(super) fn get_hash(_: &mut dyn Context, _: This<'_>, args: &[Value]) -> NativeResult {
    let object =
        args::object(args, 0).ok_or_else(|| NativeError::error("Missing object to hash"))?;
    Ok(Value::from_bytes(&crate::frameless::spl_object_hash(
        object,
    )))
}

pub(super) fn clone_storage(original: &Shared<Object>, copy: &Object) -> Result<(), NativeError> {
    let entries = read(original, |state| state.entries.clone())?;
    crate::store(
        copy,
        Storage {
            entries,
            ..Storage::default()
        },
    )
}

#[derive(Clone, Copy)]
enum Bulk {
    Add,
    Remove,
    Keep,
}

/// Native handle sets can borrow the other storage throughout the operation.
/// Keep the callback path for aliases, user hashes and any entry whose release
/// could run PHP while the two containers are borrowed.
fn bulk_handles(
    object: &Object,
    other: &Object,
    operation: Bulk,
) -> Result<Option<Value>, NativeError> {
    if object.class.name() != CLASS || other.class.name() != CLASS || std::ptr::eq(object, other) {
        return Ok(None);
    }
    read(other, |source| {
        let Entries::Handles(source) = &source.entries else {
            return Ok(None);
        };
        update(object, |target| {
            let Entries::Handles(dest) = &mut target.entries else {
                return None;
            };
            let may_release = |entry: &super::Entry| {
                matches!(
                    entry.info,
                    Value::Array(_) | Value::Object(_) | Value::Resource(_) | Value::Reference(_)
                )
            };
            match operation {
                Bulk::Add | Bulk::Remove => {
                    // Only overlapping entries can lose their info. In removeAll
                    // the source also keeps every removed object alive.
                    let mut common = source
                        .entries
                        .iter()
                        .filter_map(|entry| dest.get(entry.object.id));
                    let first = common.next();
                    if first.is_some_and(may_release) || common.any(may_release) {
                        return None;
                    }
                    if matches!(operation, Bulk::Add) {
                        for entry in &source.entries {
                            dest.attach(&entry.object, entry.info.duplicate());
                        }
                    } else {
                        // Do not scan a large destination for a disjoint source.
                        if first.is_some() {
                            dest.retain_keys(source, false);
                        }
                        target.slot = 0;
                    }
                }
                Bulk::Keep => {
                    // The destination may be the last owner of a removed object.
                    if dest
                        .entries
                        .iter()
                        .any(|entry| may_release(entry) || Shared::strong_count(&entry.object) == 1)
                    {
                        return None;
                    }
                    dest.retain_keys(source, true);
                    target.slot = 0;
                }
            }
            target.index = 0;
            Some(Value::Int(dest.entries.len() as i64))
        })
    })?
}

fn bulk<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
    operation: Bulk,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let object = receiver(this.as_ref())?;
        let other = receiver(args::object(&args, 0))?;
        if let Some(count) = bulk_handles(object, other, operation)? {
            return Ok(count);
        }
        let source = if matches!(operation, Bulk::Keep) {
            object
        } else {
            other
        };
        let entries = read(source, |state| {
            state.entries.values().cloned().collect::<Vec<_>>()
        })?;
        for entry in entries {
            let item = &entry.object;
            match operation {
                Bulk::Add => {
                    let key = hash(context, object, item).await?;
                    attach(object, key, item.clone(), entry.info)?;
                }
                Bulk::Remove => {
                    // PHP advances the source only after a failed deletion.
                    // A custom hash can observe the retry on the same key.
                    loop {
                        let key = hash(context, object, item).await?;
                        if !read(object, |state| state.entries.get(&key).is_some())? {
                            break;
                        }
                        detach(object, &key, false)?;
                        if Shared::ptr_eq(object, other) || matches!(key, super::Key::Handle(_)) {
                            break;
                        }
                    }
                }
                Bulk::Keep => {
                    let other_key = hash(context, other, item).await?;
                    if !read(other, |state| state.entries.get(&other_key).is_some())? {
                        let key = hash(context, object, item).await?;
                        detach(object, &key, false)?;
                    }
                }
            }
        }
        if matches!(operation, Bulk::Add) {
            // addAll resets key() but leaves current() in place.
            update(object, |state| state.index = 0)?;
        } else {
            rewind_cursor(object)?;
        }
        native_count(context, object).map(Value::Int)
    })
}

pub(super) fn add_all(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    bulk(context, this, args, Bulk::Add)
}

pub(super) fn remove_all(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    bulk(context, this, args, Bulk::Remove)
}

pub(super) fn remove_all_except(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    bulk(context, this, args, Bulk::Keep)
}
