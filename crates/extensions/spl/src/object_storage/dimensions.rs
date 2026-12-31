//! Dimension reads and writes use a native handle unless getHash is overridden.
//!
//! ```php
//! isset($storage[$object]); // true even when the stored value is null
//! ```

use phera_extension_api::value::Shared;

use phera_extension_api::{
    Context, LocalFuture, NativeDimensions, NativeError, NativeResult, Object, Value,
};

use super::{CLASS, Key, attach, detach, hash, read};
use crate::receiver;

pub(super) const HANDLERS: NativeDimensions = NativeDimensions {
    direct: Some(phera_extension_api::DirectDimensions {
        read: direct_get,
        write: direct_set,
        exists: Some(direct_exists),
        unset: Some(|storage, offset| direct_unset(storage, offset, false)),
        update: None,
    }),
    reference: None,
    bind: None,
    fallback_if_overridden: &["gethash"],
    get: |_, storage, value| lookup(storage, &Key::Handle(object(value, "offsetGet")?.id)),
    exists: |_, storage, value| contains(storage, &Key::Handle(object(value, "offsetExists")?.id)),
    set: |_, storage, value, info| {
        let object = object(value, "offsetSet")?;
        attach(storage, Key::Handle(object.id), object, info)
    },
    unset: |_, storage, value| {
        detach(
            storage,
            &Key::Handle(object(value, "offsetUnset")?.id),
            false,
        )
    },
};

/// The information of an object by its handle. A storage that orders by a
/// `getHash()` of its own has no handles, so that these find nothing in it.
fn direct_get(storage: &Object, offset: &Value) -> Option<Value> {
    let Value::Object(object) = offset else {
        return None;
    };
    crate::native_state::read_present(storage, |data: &super::Storage| {
        data.entries
            .get_handle(object.id)
            .map(|entry| crate::native_state::copy_value(&entry.info))
    })
}

fn direct_exists(storage: &Object, offset: &Value) -> Option<bool> {
    let Value::Object(object) = offset else {
        return None;
    };
    read(storage, |data| data.entries.get_handle(object.id).is_some()).ok()
}

fn direct_set(storage: &Object, offset: &Value, info: &Value) -> bool {
    let Value::Object(object) = offset else {
        return false;
    };
    crate::native_state::update_or_start(storage, |data: &mut super::Storage| {
        data.entries
            .attach_handle(object, crate::native_state::copy_value(info));
        Some(())
    })
    .is_some()
}

/// The entry is dropped after the storage is free again, since that can be
/// the end of the object or its information.
fn direct_unset(storage: &Object, offset: &Value, rewind: bool) -> bool {
    let Value::Object(object) = offset else {
        return false;
    };
    detach(storage, &Key::Handle(object.id), rewind).is_ok()
}

/// The methods ask `getHash()`, which only a subclass can replace.
fn has_native_hash(storage: &Object) -> bool {
    storage.class.name() == CLASS
}

pub(super) fn direct_offset_exists(storage: &Object, args: &[Option<Value>]) -> Option<Value> {
    if !has_native_hash(storage) {
        return None;
    }
    direct_exists(storage, args.first()?.as_ref()?).map(Value::Bool)
}

pub(super) fn direct_offset_get(storage: &Object, args: &[Option<Value>]) -> Option<Value> {
    if !has_native_hash(storage) {
        return None;
    }
    direct_get(storage, args.first()?.as_ref()?)
}

pub(super) fn direct_offset_set(storage: &Object, args: &[Option<Value>]) -> Option<Value> {
    let (object, info) = match args {
        [Some(object)] => (object, &Value::Null),
        [Some(object), Some(info)] => (object, info),
        _ => return None,
    };
    (has_native_hash(storage) && direct_set(storage, object, info)).then_some(Value::Null)
}

pub(super) fn direct_offset_unset(storage: &Object, args: &[Option<Value>]) -> Option<Value> {
    (has_native_hash(storage) && direct_unset(storage, args.first()?.as_ref()?, true))
        .then_some(Value::Null)
}

fn object(value: Value, method: &str) -> Result<Shared<Object>, NativeError> {
    let value = value.deref();
    match &*value {
        Value::Object(object) => Ok(object.clone()),
        value => {
            let given = match value {
                Value::Boolean(value) => value.get().to_string(),
                value => value.type_name(),
            };
            Err(NativeError::type_error(format!(
                "{CLASS}::{method}(): Argument #1 ($object) must be of type object, {given} given"
            )))
        }
    }
}

fn lookup(storage: &Object, key: &Key) -> NativeResult {
    read(storage, |data| {
        data.entries.get(key).map(|e| e.info.deref().clone())
    })?
    .ok_or_else(|| NativeError::throw("UnexpectedValueException", "Object not found"))
}

fn contains(storage: &Object, key: &Key) -> Result<bool, NativeError> {
    read(storage, |data| data.entries.get(key).is_some())
}

#[derive(Clone, Copy)]
enum Operation {
    Set,
    Get,
    Unset,
    Exists,
}

fn invoke<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
    operation: Operation,
    method: &'static str,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let storage = receiver(this.as_ref())?;
        let mut arguments = arguments.into_iter();
        let object = object(arguments.next().unwrap_or(Value::Null), method)?;
        let key = hash(context, storage, &object).await?;
        match operation {
            Operation::Get => lookup(storage, &key),
            Operation::Exists => contains(storage, &key).map(Value::Bool),
            Operation::Set => {
                attach(
                    storage,
                    key,
                    object,
                    arguments.next().unwrap_or(Value::Null),
                )?;
                Ok(Value::Null)
            }
            Operation::Unset => {
                detach(storage, &key, true)?;
                Ok(Value::Null)
            }
        }
    })
}

pub(super) fn offset_set(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    invoke(context, this, args, Operation::Set, "offsetSet")
}

pub(super) fn offset_get(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    invoke(context, this, args, Operation::Get, "offsetGet")
}

pub(super) fn offset_exists(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    invoke(context, this, args, Operation::Exists, "offsetExists")
}

pub(super) fn offset_unset(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    invoke(context, this, args, Operation::Unset, "offsetUnset")
}

pub(super) fn attach_old(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    invoke(context, this, args, Operation::Set, "attach")
}

pub(super) fn detach_old(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    invoke(context, this, args, Operation::Unset, "detach")
}

pub(super) fn contains_old(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    invoke(context, this, args, Operation::Exists, "contains")
}
