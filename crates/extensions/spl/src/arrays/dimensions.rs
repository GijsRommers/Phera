//! A direct offsetExists call detects null entries; isset answers false for those entries.
//!
//! ```php
//! $a = new ArrayObject(['x' => null]);
//! var_dump($a->offsetExists('x'), isset($a['x'])); // true, false
//! ```

use std::cell::RefCell;

use phera_extension_api::{
    ArrayKey, Context, DimensionReferenceMode, DirectDimensions, NativeDimensions, NativeError,
    NativeResult, Object, Value,
};

use super::state::{self, Target};
use crate::{This, receiver};

pub(super) const HANDLERS: NativeDimensions = NativeDimensions {
    direct: Some(DirectDimensions {
        read: direct_get,
        write: direct_set,
        exists: Some(|object, key| {
            direct_lookup(object, key, |slot| {
                slot.is_some_and(|v| !matches!(v, Value::Null))
            })
        }),
        unset: Some(direct_unset),
        update: None,
    }),
    fallback_if_overridden: &[],
    get,
    exists,
    set,
    unset,
    reference: Some(reference),
    bind: Some(bind),
};

fn direct_lookup<T>(
    object: &Object,
    offset: &Value,
    read: impl FnOnce(Option<&Value>) -> T,
) -> Option<T> {
    crate::native_state::read_present(object, |state: &state::State| {
        let state::Storage::Array(array) = &state.storage else {
            return None;
        };
        let value = match offset {
            Value::Int(index) => array.get_int(*index),
            Value::InternedStr(name) => array.get_interned(name),
            Value::String(name) => array.get_str(name),
            _ => return None,
        };
        Some(read(value))
    })
}

pub(super) fn direct_get(object: &Object, offset: &Value) -> Option<Value> {
    direct_lookup(object, offset, |slot| {
        slot.map(crate::native_state::copy_value)
    })?
}

pub(super) fn direct_offset_exists(object: &Object, args: &[Option<Value>]) -> Option<Value> {
    direct_lookup(object, args.first()?.as_ref()?, |slot| {
        Value::Bool(slot.is_some())
    })
}

pub(super) fn direct_set(object: &Object, offset: &Value, value: &Value) -> bool {
    let key = match offset {
        Value::Null => None,
        _ => {
            let Some(key) = direct_key(offset) else {
                return false;
            };
            Some(key)
        }
    };
    crate::native_state::update_or_start(object, |state: &mut state::State| {
        if state.sorting {
            return None;
        }
        let state::Storage::Array(array) = &mut state.storage else {
            return None;
        };
        let array = phera_extension_api::value::PhpArray::separate(array);
        let value = crate::native_state::copy_value(value);
        if let Some(key) = key {
            array.insert(key, value);
        } else {
            // This operation has the same silent overflow behavior as offsetSet.
            let _ = array.push(value);
        }
        Some(())
    })
    .is_some()
}

/// Only of an array that already has an element there: a missing one, as any
/// other offset, is the ordinary call's.
fn direct_unset(object: &Object, offset: &Value) -> bool {
    let Some(key) = direct_key(offset) else {
        return false;
    };
    let removed = crate::native_state::update_present(object, |state: &mut state::State| {
        if state.sorting {
            return None;
        }
        let state::Storage::Array(array) = &mut state.storage else {
            return None;
        };
        array
            .contains_key(&key)
            .then(|| phera_extension_api::value::PhpArray::separate(array).remove(&key))
    });
    // The removed value is dropped here, with nothing borrowed.
    removed.is_some()
}

pub(super) fn direct_offset_set(object: &Object, args: &[Option<Value>]) -> Option<Value> {
    let [Some(offset), Some(value)] = args else {
        return None;
    };
    direct_set(object, offset, value).then_some(Value::Null)
}

pub(super) fn direct_offset_unset(object: &Object, args: &[Option<Value>]) -> Option<Value> {
    direct_unset(object, args.first()?.as_ref()?).then_some(Value::Null)
}

fn direct_key(value: &Value) -> Option<ArrayKey> {
    match value {
        Value::Int(index) => Some(ArrayKey::Int(*index)),
        Value::InternedStr(_) | Value::String(_) => ArrayKey::from_value(value).ok(),
        _ => None,
    }
}

enum Access {
    Read,
    Exists,
    Unset,
}

fn key(
    context: &mut dyn Context,
    object: &Object,
    offset: &Value,
    access: Access,
    properties: bool,
) -> Result<ArrayKey, NativeError> {
    let value = offset.deref();
    if matches!(&*value, Value::Object(_) | Value::Array(_)) {
        let kind = value.type_name();
        let class = object.class.name();
        return Err(NativeError::type_error(match access {
            Access::Read => format!("Cannot access offset of type {kind} on {class}"),
            Access::Exists => format!("Cannot access offset of type {kind} in isset or empty"),
            Access::Unset => format!("Cannot unset offset of type {kind} on {class}"),
        }));
    }
    let key = ArrayKey::from_value_diag(&value, context.diagnostics())?;
    Ok(match key {
        ArrayKey::Int(key) if properties => ArrayKey::str(key.to_string()),
        _ => key,
    })
}

pub(super) fn get(context: &mut dyn Context, object: &Object, offset: Value) -> NativeResult {
    let target = Target::of(object)?;
    let key = key(
        context,
        object,
        &offset,
        Access::Read,
        target.is_properties(),
    )?;
    let found = target.read(|array| array.get(&key).cloned())?;
    Ok(match found {
        Some(value) => value.deref().clone(),
        None => {
            warn_missing(context, &key);
            Value::Null
        }
    })
}

fn warn_missing(context: &mut dyn Context, key: &ArrayKey) {
    match key {
        ArrayKey::Int(key) => context.warning(format!("Undefined array key {key}")),
        ArrayKey::Interned(key) => crate::warn_string_key(context, key.as_bytes()),
        ArrayKey::String(key) => crate::warn_string_key(context, key.as_bytes()),
    }
}

fn exists(context: &mut dyn Context, object: &Object, offset: Value) -> Result<bool, NativeError> {
    let target = Target::of(object)?;
    let key = key(
        context,
        object,
        &offset,
        Access::Exists,
        target.is_properties(),
    )?;
    target.read(|array| {
        array
            .get(&key)
            .is_some_and(|value| !matches!(value, Value::Null))
    })
}

pub(super) fn set(
    context: &mut dyn Context,
    object: &Object,
    offset: Value,
    value: Value,
) -> Result<(), NativeError> {
    state::check_mutable(object)?;
    let target = Target::of(object)?;
    let key = if matches!(&*offset.deref(), Value::Null) {
        None
    } else {
        Some(key(
            context,
            object,
            &offset,
            Access::Read,
            target.is_properties(),
        )?)
    };
    target.update(|array| {
        let value = value.deref().clone();
        if let Some(key) = key {
            array.insert(key, value);
        } else {
            // SPL silently ignores an append when PHP_INT_MAX is already occupied.
            let _ = array.push(value);
        }
        Ok(())
    })
}

pub(super) fn unset(
    context: &mut dyn Context,
    object: &Object,
    offset: Value,
) -> Result<(), NativeError> {
    state::check_mutable(object)?;
    let target = Target::of(object)?;
    let key = key(
        context,
        object,
        &offset,
        Access::Unset,
        target.is_properties(),
    )?;
    target.update(|array| {
        array.remove(&key);
        Ok(())
    })
}

pub(super) fn element_reference(context: &mut dyn Context, slot: &mut Value) -> Value {
    if !slot.is_reference() {
        let cell = phera_extension_api::value::Shared::new(RefCell::new(std::mem::take(slot)));
        context.state().track_cycle_reference(&cell);
        *slot = Value::Reference(cell);
    }
    slot.clone()
}

fn reference(
    context: &mut dyn Context,
    object: &Object,
    offset: Value,
    mode: DimensionReferenceMode,
) -> NativeResult {
    let target = Target::of(object)?;
    let key = key(
        context,
        object,
        &offset,
        Access::Read,
        target.is_properties(),
    )?;
    let found = target.read(|array| array.contains_key(&key))?;
    if !found {
        if mode == DimensionReferenceMode::Unset {
            return Ok(Value::Null);
        }
        if mode == DimensionReferenceMode::ReadWrite {
            warn_missing(context, &key);
        }
    }
    target.update(|array| {
        if !found {
            array.insert(key.clone(), Value::Null);
        }
        array
            .get_mut(&key)
            .map(|slot| element_reference(context, slot))
            .ok_or_else(|| NativeError::error("SPL array entry vanished"))
    })
}

fn bind(
    context: &mut dyn Context,
    object: &Object,
    offset: Value,
    value: Value,
) -> Result<(), NativeError> {
    let target = Target::of(object)?;
    let append = offset.is_null();
    let key = (!append)
        .then(|| {
            key(
                context,
                object,
                &offset,
                Access::Read,
                target.is_properties(),
            )
        })
        .transpose()?;
    target.update(|array| {
        let mut value = value;
        let value = element_reference(context, &mut value);
        if let Value::Reference(cell) = &value {
            context.state().track_cycle_reference(cell);
        }
        if let Some(key) = key {
            array.insert(key, value);
        } else {
            let _ = array.push(value);
        }
        Ok(())
    })
}

pub(super) fn offset_exists(
    context: &mut dyn Context,
    this: This<'_>,
    args: &[Value],
) -> NativeResult {
    let object = receiver(this)?;
    let target = Target::of(object)?;
    let key = key(
        context,
        object,
        &arg(args, 0),
        Access::Exists,
        target.is_properties(),
    )?;
    Ok(Value::Bool(target.read(|array| array.contains_key(&key))?))
}

pub(super) fn offset_get(
    context: &mut dyn Context,
    this: This<'_>,
    args: &[Value],
) -> NativeResult {
    get(context, receiver(this)?, arg(args, 0))
}

pub(super) fn offset_set(
    context: &mut dyn Context,
    this: This<'_>,
    args: &[Value],
) -> NativeResult {
    set(context, receiver(this)?, arg(args, 0), arg(args, 1))?;
    Ok(Value::Null)
}

pub(super) fn offset_unset(
    context: &mut dyn Context,
    this: This<'_>,
    args: &[Value],
) -> NativeResult {
    unset(context, receiver(this)?, arg(args, 0))?;
    Ok(Value::Null)
}

pub(super) fn arg(arguments: &[Value], index: usize) -> Value {
    arguments
        .get(index)
        .map_or(Value::Null, |value| value.deref().clone())
}
