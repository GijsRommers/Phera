//! Push and pop use the back of the list; unshift and shift use the front.
//!
//! ```php
//! $queue->enqueue($job);
//! $job = $queue->dequeue();
//! ```

use phera_extension_api::value::Shared;
use phera_extension_api::{
    ArrayKey, Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, PropertyPurpose,
    Value, args,
};

use super::{CLASS, List, Mode, dimensions::arg, range, read, update};
use crate::{
    This,
    legacy::{self, PayloadKind, Writer},
    receiver,
};

pub(super) fn push(_: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    push_value(receiver(this)?, arg(args, 0))
}

#[inline]
pub(super) fn push_value(object: &Object, value: Value) -> NativeResult {
    update(object, |list| {
        list.push(value);
        Value::Null
    })
}

pub(super) fn push_direct(object: &Object, args: &[Option<Value>]) -> Option<Value> {
    // The VM only sends defined by-value operands to direct methods.
    let [Some(value)] = args else {
        return None;
    };
    crate::native_state::update_or_start(object, |list: &mut List| {
        list.push(value.duplicate());
        Some(Value::Null)
    })
}

pub(super) fn pop_direct(object: &Object, _: &[Option<Value>]) -> Option<Value> {
    crate::native_state::update_present(object, |list| take(list, End::Back))
}

pub(super) fn shift_direct(object: &Object, _: &[Option<Value>]) -> Option<Value> {
    crate::native_state::update_present(object, |list| take(list, End::Front))
}

#[derive(Clone, Copy)]
enum End {
    Front,
    Back,
}

#[inline]
fn take(list: &mut List, end: End) -> Option<Value> {
    match end {
        End::Front if list.ids.is_none() => list.entries.pop_front(),
        End::Back if list.ids.is_none() => list.entries.pop_back(),
        End::Front => list.remove(0),
        End::Back => list.remove(list.entries.len().checked_sub(1)?),
    }
}

pub(super) fn unshift(_: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    update(receiver(this)?, |list| {
        list.insert(0, arg(args, 0));
        Value::Null
    })
}

pub(super) fn pop(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    crate::native_state::update_present_state(receiver(this)?, |list| take(list, End::Back))?
        .flatten()
        .ok_or_else(|| empty("pop from"))
}

pub(super) fn shift(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    crate::native_state::update_present_state(receiver(this)?, |list| take(list, End::Front))?
        .flatten()
        .ok_or_else(|| empty("shift from"))
}

pub(super) fn top(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    last(receiver(this)?).ok_or_else(|| empty("peek at"))
}

pub(super) fn last(object: &Object) -> Option<Value> {
    read(object, |list| list.entries.back().cloned()).ok()?
}

pub(super) fn bottom(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    first(receiver(this)?).ok_or_else(|| empty("peek at"))
}

pub(super) fn first(object: &Object) -> Option<Value> {
    read(object, |list| list.entries.front().cloned()).ok()?
}

fn empty(action: &str) -> NativeError {
    NativeError::throw(
        "RuntimeException",
        format!("Can't {action} an empty datastructure"),
    )
}

pub(super) fn add(_: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let index = usize::try_from(args::int(args, 0).unwrap_or(-1)).map_err(|_| range("add"))?;
    update(object, |list| {
        let slot = if index == list.entries.len() {
            index
        } else {
            list.slot(index, list.mode(object).order)
                .ok_or_else(|| range("add"))?
        };
        list.insert(slot, arg(args, 1));
        Ok(Value::Null)
    })?
}

pub(super) fn native_count(_: &mut dyn Context, object: &Object) -> Result<i64, NativeError> {
    stored_count(object)
}

pub(super) fn stored_count(object: &Object) -> Result<i64, NativeError> {
    read(object, |list| list.entries.len() as i64)
}

pub(super) fn count(context: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    native_count(context, receiver(this)?).map(Value::Int)
}

pub(super) fn is_empty(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    stored_count(receiver(this)?).map(|count| Value::Bool(count == 0))
}

pub(super) fn get_mode(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    read(object, |list| Value::Int(list.mode(object).raw()))
}

pub(super) fn set_mode(_: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let requested = args::int(args, 0).unwrap_or_default();
    update(object, |list| {
        let mode = list.mode(object);
        if mode.raw() & 4 != 0 && mode.order != Mode::parse(requested).order {
            return Err(NativeError::throw(
                "RuntimeException",
                "Iterators' LIFO/FIFO modes for SplStack/SplQueue objects are frozen",
            ));
        }
        let mode = Mode::parse((requested & 3) | (mode.raw() & 4));
        list.mode = Some(mode);
        Ok(Value::Int(mode.raw()))
    })?
}

pub(super) fn clone_list(original: &Shared<Object>, copy: &Object) -> Result<(), NativeError> {
    let list = read(original, |list| List {
        entries: list.entries.clone(),
        mode: list.mode,
        cursor: super::Position::default(),
        ids: None,
    })?;
    crate::store(copy, list)
}

fn elements(list: &List) -> Value {
    crate::list(list.entries.iter().cloned())
}

fn debug(object: &Object) -> Result<PhpArray, NativeError> {
    let mut output = object.to_array();
    read(object, |list| {
        output.insert(
            Object::private_key(CLASS, "flags"),
            Value::Int(list.mode(object).raw()),
        );
        output.insert(Object::private_key(CLASS, "dllist"), elements(list));
    })?;
    Ok(output)
}

pub(super) fn view(
    _: &mut dyn Context,
    object: &Object,
    purpose: PropertyPurpose,
) -> Result<PhpArray, NativeError> {
    if purpose == PropertyPurpose::Debug {
        debug(object)
    } else {
        Ok(object.to_array())
    }
}

pub(super) fn debug_info(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    debug(receiver(this)?).map(Value::from)
}

pub(super) fn serialize(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    read(object, |list| {
        crate::list([
            Value::Int(list.mode(object).raw()),
            elements(list),
            Value::from(object.to_array()),
        ])
    })
}

pub(super) fn unserialize(_: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let field = |index| args::array(args, 0).and_then(|data| data.get(&ArrayKey::Int(index)));
    let (Some(Value::Int(flags)), Some(Value::Array(items)), Some(Value::Array(members))) =
        (field(0), field(1), field(2))
    else {
        return Err(NativeError::throw(
            "UnexpectedValueException",
            "Incomplete or ill-typed serialization data",
        ));
    };
    update(object, |list| {
        list.mode = Some(Mode::parse(i64::from(*flags as i32)));
        for value in items.values() {
            list.push(value.clone());
        }
    })?;
    object
        .update(|props| {
            for (key, value) in members.iter() {
                props.insert(key, value.clone());
            }
        })
        .ok_or_else(crate::busy)?;
    Ok(Value::Null)
}

pub(super) fn legacy_serialize(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let mut writer = Writer::default();
    read(object, |list| {
        writer.value(Value::Int(list.mode(object).raw()))?;
        for entry in &list.entries {
            writer.bytes(b":");
            writer.value(entry.clone())?;
        }
        Ok::<_, NativeError>(())
    })??;
    Ok(writer.finish())
}

pub(super) fn legacy_unserialize(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let object = receiver(this.as_ref())?;
        let input = args::string(&args, 0)
            .ok_or_else(|| NativeError::error("Missing serialized list data"))?;
        decode_legacy_payload(context, object.clone(), input.as_bytes()).await
    })
}

pub(super) fn decode_legacy_payload<'a>(
    context: &'a mut dyn Context,
    object: Shared<Object>,
    bytes: &'a [u8],
) -> LocalFuture<'a, NativeResult> {
    Box::pin(legacy::decode(
        context,
        object,
        bytes,
        PayloadKind::LinkedList,
    ))
}

pub(crate) fn legacy_clear(object: &Object) -> Result<(), NativeError> {
    update(object, |list| {
        list.entries.clear();
        if let Some(ids) = &mut list.ids {
            ids.explicit = None;
            ids.first = ids.next;
        }
    })
}

pub(crate) fn legacy_set_mode(object: &Object, flags: i64) -> Result<(), NativeError> {
    update(object, |list| {
        list.mode = Some(Mode::parse(i64::from(flags as i32)))
    })
}

pub(crate) fn legacy_push(object: &Object, value: Value) -> Result<(), NativeError> {
    push_value(object, value).map(|_| ())
}
