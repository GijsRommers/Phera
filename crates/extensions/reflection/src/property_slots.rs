//! `ReflectionProperty`'s reads and writes of an object's property, run by
//! the interpreter where the call is (direct methods, no call frame).
//!
//! ```php
//! $rp = new ReflectionProperty(Product::class, 'name');
//! $rp->setRawValueWithoutLazyInitialization($product, 'Desk');  // ORM hydration
//! $rp->isInitialized($product);
//! ```
//!
//! The reflected member carries where an object keeps the property
//! ([`SlotAccess`]: its slot in the class's layout). A handler here
//! reads or writes that slot when the call is the plain case:
//! - the object has the layout of the class the reflector was made for;
//! - the object is not lazy;
//! - a write stores a value of a type the declaration accepts as it is,
//!   into a slot that holds no PHP reference, and a property that is unset
//!   only when the class has no property magic (`__set`);
//! - the call runs no hook. `getRawValue()` and `setRawValue()` never do,
//!   `getValue()` and `setValue()` do for a property that has one.
//!
//! Every other case answers `None`, and the method runs as before, with
//! PHP's errors, conversions, hooks and lazy initialization.

use phera_extension_api::value::Shared;
use std::rc::Rc;

use phera_extension_api::reflection::{MemberInfo, SlotAccess};
use phera_extension_api::{Object, Value};

/// Runs `run` with the property a `ReflectionProperty` object reflects, if
/// it is one an object keeps in a slot. The member stays borrowed from the
/// reflector, not copied out of it: a call spends a few instructions here.
fn with_slot<R>(reflection: &Object, run: impl FnOnce(&SlotAccess) -> Option<R>) -> Option<R> {
    let native = reflection.native.try_borrow().ok()?;
    let member = &**native.as_ref()?.downcast_ref::<Rc<MemberInfo>>()?;
    run(member.slot_access.as_ref()?)
}

/// The object a call is about: its first argument, when it is one that is
/// not lazy.
fn target(arguments: &[Option<Value>]) -> Option<&Shared<Object>> {
    match arguments.first()? {
        Some(Value::Object(object)) if object.lazy().is_none() => Some(object),
        _ => None,
    }
}

fn read<R>(
    slot: &SlotAccess,
    object: &Object,
    answer: impl FnOnce(Option<&Value>) -> Option<R>,
) -> Option<R> {
    object
        .with_properties(|properties| answer(slot.read(properties)?))
        .flatten()
}

fn write(slot: &SlotAccess, object: &Object, value: &Value) -> Option<Value> {
    if !slot.accepts(value) {
        return None;
    }
    let is_readonly = slot.writes.as_ref()?.is_readonly;
    object
        .update(|properties| {
            if !slot.is_own_layout(properties) {
                return None;
            }
            let entry = properties.slot_entry_mut_fast(slot.slot)?;
            match entry {
                Some(Value::Reference(_)) => return None,
                Some(_) if is_readonly => return None,
                // An unset property of a class with `__set` asks it.
                None if object.class.has_property_magic() => return None,
                _ => {}
            }
            *entry = Some(value.duplicate());
            Some(Value::Null)
        })
        .flatten()
}

/// `isInitialized($object)`.
pub(crate) fn is_initialized(reflection: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    let [_] = arguments else {
        return None;
    };
    let object = target(arguments)?;
    with_slot(reflection, |slot| {
        read(slot, object, |value| {
            // An unset property of a class with `__isset` asks it.
            (value.is_some() || !object.class.has_property_magic())
                .then(|| Value::Bool(value.is_some()))
        })
    })
}

/// `getValue($object)`: a property with a value and without a `get` hook.
pub(crate) fn get_value(reflection: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    get(reflection, arguments, |slot| !slot.has_get_hook)
}

/// `getRawValue($object)`: a property with a value.
pub(crate) fn get_raw_value(reflection: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    get(reflection, arguments, |_| true)
}

fn get(
    reflection: &Object,
    arguments: &[Option<Value>],
    allowed: impl FnOnce(&SlotAccess) -> bool,
) -> Option<Value> {
    let [_] = arguments else {
        return None;
    };
    let object = target(arguments)?;
    with_slot(reflection, |slot| {
        if !allowed(slot) {
            return None;
        }
        read(slot, object, |value| {
            let value = value?;
            if value.is_reference() {
                return Some(value.try_deref().ok()?.duplicate());
            }
            Some(value.duplicate())
        })
    })
}

/// `isLazy($object)`: `false` for an object that is not lazy.
pub(crate) fn is_lazy(reflection: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    let [_] = arguments else {
        return None;
    };
    let object = target(arguments)?;
    with_slot(reflection, |slot| {
        read(slot, object, |_| Some(Value::Bool(false)))
    })
}

/// `setValue($object, $value)` for a property without a `set` hook.
pub(crate) fn set_value(reflection: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    set(reflection, arguments, |slot| !slot.has_set_hook)
}

/// `setRawValue($object, $value)` and
/// `setRawValueWithoutLazyInitialization($object, $value)`, which are the
/// same write for an object that is not lazy.
pub(crate) fn set_raw_value(reflection: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    set(reflection, arguments, |_| true)
}

fn set(
    reflection: &Object,
    arguments: &[Option<Value>],
    allowed: impl FnOnce(&SlotAccess) -> bool,
) -> Option<Value> {
    let [_, Some(value)] = arguments else {
        return None;
    };
    let object = target(arguments)?;
    with_slot(reflection, |slot| {
        if !allowed(slot) {
            return None;
        }
        write(slot, object, value)
    })
}
