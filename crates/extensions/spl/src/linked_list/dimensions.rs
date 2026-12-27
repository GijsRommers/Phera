//! List dimensions follow the active direction and accept PHP's weak integer coercions.
//!
//! ```php
//! $stack[0]; // top of the stack
//! ```

use phera_extension_api::{
    Context, DirectDimensions, NativeDimensions, NativeError, NativeResult, Object, Param,
    ParamType, Value, prepare_call,
};

use super::{read, update};
use crate::{This, receiver};

pub(super) const OPERATIONS: NativeDimensions = NativeDimensions {
    direct: Some(DirectDimensions {
        read: direct_get,
        write: direct_set,
        exists: Some(direct_exists),
        unset: None,
        update: None,
    }),
    reference: None,
    bind: None,
    fallback_if_overridden: &[],
    get,
    exists,
    set,
    unset,
};

// Other offsets may coerce, warn or throw. Let the contextual handlers
// report those cases before changing the container.
fn direct_index(key: &Value) -> Option<usize> {
    let Value::Int(index) = key else { return None };
    usize::try_from(*index).ok()
}

pub(super) fn direct_get(object: &Object, key: &Value) -> Option<Value> {
    let index = direct_index(key)?;
    read(object, |list| {
        let slot = list.slot(index, list.mode(object).order)?;
        Some(list.entries.get(slot)?.value.deref().duplicate())
    })
    .ok()?
}

pub(super) fn direct_exists(object: &Object, key: &Value) -> Option<bool> {
    let index = direct_index(key)?;
    // A linked list tests the position, including positions holding null.
    read(object, |list| index < list.entries.len()).ok()
}

fn direct_set(object: &Object, key: &Value, value: &Value) -> bool {
    if matches!(key, Value::Null) {
        return super::methods::push_value(object, value.deref().duplicate()).is_ok();
    }
    let Some(index) = direct_index(key) else {
        return false;
    };
    update(object, |list| {
        let Some(slot) = list.slot(index, list.mode(object).order) else {
            return false;
        };
        list.entries[slot].value = value.deref().duplicate();
        true
    })
    .unwrap_or(false)
}

fn offset(context: &mut dyn Context, value: Value, method: &str) -> Result<i64, NativeError> {
    if let Value::Int(index) = value {
        return Ok(index);
    }
    let mut values = [value];
    let parameter = Param::new("index", ParamType::Int);
    let parameter = if method == "offsetSet" {
        parameter.nullable()
    } else {
        parameter
    };
    prepare_call(
        &format!("{}::{method}", super::CLASS),
        &[parameter],
        &mut values,
        context,
    )?;
    Ok(match values.first() {
        Some(Value::Int(index)) => *index,
        _ => 0,
    })
}

fn get(context: &mut dyn Context, object: &Object, index: Value) -> NativeResult {
    let index = offset(context, index, "offsetGet")?;
    read(object, |list| {
        let slot = list.slot(usize::try_from(index).ok()?, list.mode(object).order)?;
        list.entries
            .get(slot)
            .map(|entry| entry.value.deref().clone())
    })?
    .ok_or_else(|| super::range("offsetGet"))
}

fn exists(context: &mut dyn Context, object: &Object, index: Value) -> Result<bool, NativeError> {
    let index = offset(context, index, "offsetExists")?;
    read(object, |list| {
        usize::try_from(index).is_ok_and(|index| index < list.entries.len())
    })
}

fn set(
    context: &mut dyn Context,
    object: &Object,
    index: Value,
    value: Value,
) -> Result<(), NativeError> {
    let index = if index.is_null() {
        None
    } else {
        Some(offset(context, index, "offsetSet")?)
    };
    update(object, |list| {
        if let Some(index) = index {
            let slot = usize::try_from(index)
                .ok()
                .and_then(|index| list.slot(index, list.mode(object).order));
            let entry = slot
                .and_then(|slot| list.entries.get_mut(slot))
                .ok_or_else(|| super::range("offsetSet"))?;
            entry.value = value;
        } else {
            let entry = list.entry(value);
            list.entries.push_back(entry);
        }
        Ok(())
    })?
}

fn unset(context: &mut dyn Context, object: &Object, index: Value) -> Result<(), NativeError> {
    let index = offset(context, index, "offsetUnset")?;
    update(object, |list| {
        let slot = usize::try_from(index)
            .ok()
            .and_then(|index| list.slot(index, list.mode(object).order))
            .ok_or_else(|| super::range("offsetUnset"))?;
        list.entries.remove(slot);
        Ok(())
    })?
}

pub(super) fn offset_get(
    context: &mut dyn Context,
    this: This<'_>,
    args: &[Value],
) -> NativeResult {
    get(context, receiver(this)?, arg(args, 0))
}

pub(super) fn offset_exists(
    context: &mut dyn Context,
    this: This<'_>,
    args: &[Value],
) -> NativeResult {
    exists(context, receiver(this)?, arg(args, 0)).map(Value::Bool)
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

pub(super) fn arg(args: &[Value], index: usize) -> Value {
    args.get(index)
        .map_or(Value::Null, |value| value.deref().clone())
}
