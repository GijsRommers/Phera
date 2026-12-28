//! WeakReference and WeakMap keep object keys without extending their lifetime.
//!
//! ```php
//! $reference = WeakReference::create($object);
//! unset($object);
//! var_dump($reference->get()); // null
//! ```

mod cursor;
mod entries;
mod references;

use phera_extension_api::value::{Shared, WeakValue};
use std::collections::HashMap;

use phera_extension_api::value::WeakObject;
use phera_extension_api::{
    ArrayKey, ClassEntry, ClassHooks, ClassKind, Context, DirectDimensions, MethodEntry as Method,
    NativeClone, NativeDimensions, NativeError, NativePropertyAccess, NativePropertyMutation,
    NativeResult, Object, Param, ParamType, PhpArray, PropertyPurpose, Registry, Value, args,
};

use crate::{This, make, read_state, receiver, store, update_state};

/// The WeakReference of each object, by the object's id and identity
/// (which stay the same while it waits for its destructor; see
/// `WeakObject`): `WeakReference::create()` twice gives the same reference.
#[derive(Default)]
struct References(HashMap<(u32, usize), WeakValue<Object>>);

fn construct(_: &mut dyn Context, _: This<'_>, _: &[Value]) -> NativeResult {
    Err(NativeError::error(
        "Direct instantiation of WeakReference is not allowed, use WeakReference::create instead",
    ))
}

fn create(context: &mut dyn Context, _: This<'_>, arguments: &[Value]) -> NativeResult {
    let target = args::object(arguments, 0)
        .ok_or_else(|| NativeError::error("Missing WeakReference target"))?;
    let key = (target.id, target.identity());
    if let Some(existing) = context
        .state()
        .get_or_default::<References>()
        .0
        .get(&key)
        .and_then(WeakValue::upgrade)
    {
        return Ok(Value::Object(existing));
    }
    let reference = make(context, "WeakReference", WeakObject::new(target))?;
    context
        .state()
        .get_or_default::<References>()
        .0
        .insert(key, Shared::downgrade(&reference));
    Ok(Value::Object(reference))
}

fn get_reference(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    target_value(receiver(this)?)
}

fn target_value(reference: &Object) -> NativeResult {
    read_state(reference, |target: &WeakObject| {
        target.upgrade().map_or(Value::Null, Value::Object)
    })
}

fn reference_view(
    _: &mut dyn Context,
    reference: &Object,
    purpose: PropertyPurpose,
) -> Result<PhpArray, NativeError> {
    if purpose == PropertyPurpose::Debug {
        Ok([(ArrayKey::str("object"), target_value(reference)?)]
            .into_iter()
            .collect())
    } else {
        Ok(reference.to_array())
    }
}

type Map = entries::Entries;

fn key(offset: Value, append: bool) -> Result<Shared<Object>, NativeError> {
    match &*offset.deref() {
        Value::Object(object) => Ok(object.clone()),
        Value::Null if append => Err(NativeError::error("Cannot append to WeakMap")),
        _ => Err(NativeError::type_error("WeakMap key must be an object")),
    }
}

// The attachment on the key is the entry. A lookup needs only the map's
// identity, never its insertion order or the cursor state.
fn lookup(map: &Object, key: &Object) -> Option<Value> {
    key.read_attachment(map.identity(), |entry| entry.value.deref().duplicate())
}

fn contains(map: &Object, key: &Object) -> bool {
    // PHP tests the stored slot itself. A reference to null is still present.
    key.read_attachment(map.identity(), |entry| !matches!(entry.value, Value::Null))
        .unwrap_or(false)
}

fn get(_: &mut dyn Context, map: &Object, offset: Value) -> NativeResult {
    let key = key(offset, false)?;
    lookup(map, &key).ok_or_else(|| missing_key(&key))
}

fn missing_key(key: &Object) -> NativeError {
    NativeError::error(format!(
        "Object {}#{} not contained in WeakMap",
        key.class.display_name(),
        key.id,
    ))
}

fn exists(_: &mut dyn Context, map: &Object, offset: Value) -> Result<bool, NativeError> {
    let key = key(offset, false)?;
    Ok(contains(map, &key))
}

fn set(_: &mut dyn Context, map: &Object, offset: Value, value: Value) -> Result<(), NativeError> {
    let key = key(offset, true)?;
    let owner = map.identity();
    let replaced = update_state(map, |state: &mut Map| {
        state.set(owner, &key, value.deref().clone())
    })?;
    drop(replaced);
    Ok(())
}

fn unset(_: &mut dyn Context, map: &Object, offset: Value) -> Result<(), NativeError> {
    let key = key(offset, false)?;
    let removed = update_state(map, |state: &mut Map| state.unset(&key))?;
    drop(removed);
    Ok(())
}

/// `$map[$key]`, `$map[$key] = $value`, `isset($map[$key])` and
/// `unset($map[$key])` from the interpreter loop, without a context, as
/// PHP's own WeakMap handlers do instead of calling `offsetGet()` and the
/// rest, and writes below an entry (`$map[$key][] = $value`) change the
/// entry in place. Every case with an error to throw (a key that is not an
/// object, a key not in the map, `$map[] = ...`) declines and takes the
/// handlers above.
const DIRECT: DirectDimensions = DirectDimensions {
    read: |map, offset| {
        let Value::Object(key) = offset else {
            return None;
        };
        lookup(map, key)
    },
    write: |map, offset, value| {
        let Value::Object(key) = offset else {
            return false;
        };
        let owner = map.identity();
        let value = value.deref().clone();
        let Ok(replaced) = update_state(map, |state: &mut Map| state.set(owner, key, value)) else {
            return false;
        };
        drop(replaced);
        true
    },
    exists: Some(|map, offset| {
        let Value::Object(key) = offset else {
            return None;
        };
        Some(contains(map, key))
    }),
    unset: Some(|map, offset| {
        let Value::Object(key) = offset else {
            return false;
        };
        let Ok(removed) = update_state(map, |state: &mut Map| state.unset(key)) else {
            return false;
        };
        drop(removed);
        true
    }),
    // `$map[$key][$index] = $value`: the entry is changed where it is
    // attached, as PHP writes through the zval its read handler returns.
    update: Some(|map, offset, change| {
        let Value::Object(key) = offset else {
            return None;
        };
        read_state(map, |state: &Map| state.update(key, change))
            .ok()
            .flatten()
            .flatten()
    }),
};

fn offset_get(context: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    get(context, receiver(this)?, args::value(args, 0).clone())
}

fn offset_exists(context: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    exists(context, receiver(this)?, args::value(args, 0).clone()).map(Value::Bool)
}

fn offset_set(context: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    if args::value(args, 0).is_null() {
        return Err(NativeError::type_error("WeakMap key must be an object"));
    }
    set(
        context,
        receiver(this)?,
        args::value(args, 0).clone(),
        args::value(args, 1).clone(),
    )?;
    Ok(Value::Null)
}

fn offset_unset(context: &mut dyn Context, this: This<'_>, args: &[Value]) -> NativeResult {
    unset(context, receiver(this)?, args::value(args, 0).clone())?;
    Ok(Value::Null)
}

fn native_count(_: &mut dyn Context, map: &Object) -> Result<i64, NativeError> {
    read_state(map, |state: &Map| state.count() as i64)
}

fn count(context: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    native_count(context, receiver(this)?).map(Value::Int)
}

fn clone_map(original: &Shared<Object>, copy: &Object) -> Result<(), NativeError> {
    let owner = copy.identity();
    store(
        copy,
        read_state(original, |state: &Map| state.copy_for(owner))?,
    )
}

fn view(
    _: &mut dyn Context,
    map: &Object,
    purpose: PropertyPurpose,
) -> Result<PhpArray, NativeError> {
    match purpose {
        PropertyPurpose::Debug => read_state(map, |state: &Map| {
            state
                .live()
                .enumerate()
                .map(|(index, (key, value))| {
                    let pair = [
                        (ArrayKey::str("key"), Value::Object(key)),
                        (ArrayKey::str("value"), value),
                    ]
                    .into_iter()
                    .collect::<PhpArray>();
                    (ArrayKey::Int(index as i64), Value::from(pair))
                })
                .collect()
        }),
        PropertyPurpose::Comparison => read_state(map, |state: &Map| {
            state
                .live()
                .map(|(key, value)| (ArrayKey::Int(i64::from(key.id)), value))
                .collect()
        }),
        _ => Ok(map.to_array()),
    }
}

const KEY: Param = Param::new("object", ParamType::Mixed);
const VALUE: Param = Param::new("value", ParamType::Mixed);
const TARGET: Param = Param::new("object", ParamType::Object);

const NO_DYNAMIC_PROPERTIES: NativePropertyAccess = NativePropertyAccess {
    string_property: None,
    is_element: None,
    read: |_, _, _, _| Ok(None),
    mutate: |_, object, name, mutation| match mutation {
        NativePropertyMutation::Unset => Ok(false),
        _ => Err(NativeError::error(format!(
            "Cannot create dynamic property {}::${name}",
            object.class.display_name(),
        ))),
    },
};

const MAP_HOOKS: ClassHooks = ClassHooks {
    trace_native: Some(|_, _| true),
    fork: Some(crate::native_state::fork_spl),
    keep: Some(crate::native_state::keep_spl),
    clone: Some(NativeClone::Copy(clone_map)),
    properties: Some(view),
    property_access: Some(&NO_DYNAMIC_PROPERTIES),
    iterator: Some(cursor::by_value),
    iterator_by_reference: Some(cursor::by_reference),
    dimensions: Some(NativeDimensions {
        direct: Some(DIRECT),
        reference: Some(references::reference),
        bind: Some(references::bind),
        fallback_if_overridden: &[],
        get,
        exists,
        set,
        unset,
    }),
    count: Some(native_count),
    ..ClassHooks::EMPTY
};

const REFERENCE_HOOKS: ClassHooks = ClassHooks {
    trace_native: Some(|_, _| true),
    fork: Some(crate::native_state::fork_spl),
    keep: Some(crate::native_state::keep_spl),
    clone: Some(NativeClone::Forbidden),
    properties: Some(reference_view),
    property_access: Some(&NO_DYNAMIC_PROPERTIES),
    ..ClassHooks::EMPTY
};

pub(crate) fn register(registry: &mut Registry) {
    registry.fork_state::<References>(fork_references);
    registry.class(ClassEntry {
        kind: ClassKind::FinalClass,
        hooks: Some(&REFERENCE_HOOKS),
        methods: const {
            &[
                Method::public("__construct", &[], construct),
                Method::public("create", &[TARGET], create)
                    .static_()
                    .returning("WeakReference"),
                Method::public("get", &[], get_reference).returning("?object"),
            ]
        },
        ..ClassEntry::class("WeakReference")
    });
    registry.class(ClassEntry {
        kind: ClassKind::FinalClass,
        interfaces: &["ArrayAccess", "Countable", "IteratorAggregate"],
        hooks: Some(&MAP_HOOKS),
        methods: const {
            &[
                Method::public("offsetGet", &[KEY], offset_get)
                    .returning("mixed")
                    .with_reading_direct(|map, args| (DIRECT.read)(map, args.first()?.as_ref()?)),
                Method::public("offsetExists", &[KEY], offset_exists)
                    .returning("bool")
                    .with_reading_direct(|map, args| {
                        (DIRECT.exists?)(map, args.first()?.as_ref()?).map(Value::Bool)
                    }),
                Method::public("offsetSet", &[KEY, VALUE], offset_set)
                    .with_direct(|map, args| {
                        let [Some(key), Some(value)] = args else {
                            return None;
                        };
                        (DIRECT.write)(map, key, value).then_some(Value::Null)
                    })
                    .returning("void"),
                Method::public("offsetUnset", &[KEY], offset_unset)
                    .with_direct(|map, args| {
                        let [Some(key)] = args else {
                            return None;
                        };
                        (DIRECT.unset?)(map, key).then_some(Value::Null)
                    })
                    .returning("void"),
                Method::public("count", &[], count).returning("int"),
                Method::public("getIterator", &[], cursor::get_iterator).returning("Iterator"),
            ]
        },
        ..ClassEntry::class("WeakMap")
    });
}

/// In a fork, `WeakReference::create($object)` still returns the reference
/// the boot made for that object: the copy of the reference, under the
/// copy of the object.
fn fork_references(
    state: &dyn std::any::Any,
    fork: &mut phera_extension_api::value::Fork<'_>,
) -> Option<Box<dyn std::any::Any>> {
    let references = state.downcast_ref::<References>()?;
    let mut copies = HashMap::new();
    for ((id, identity), reference) in &references.0 {
        let (Some(reference), Some(identity)) = (reference.upgrade(), fork.identity(*identity))
        else {
            continue;
        };
        copies.insert((*id, identity), Shared::downgrade(&fork.object(&reference)));
    }
    Some(Box::new(References(copies)))
}

pub(crate) const FORK: crate::native_state::StoredFork = crate::native_state::stored::<Map>();

/// A `WeakReference` in a fork refers to the fork's copy of its object.
impl crate::native_state::ForkValues for phera_extension_api::value::WeakObject {
    fn fork_values(
        &mut self,
        fork: &mut phera_extension_api::value::Fork<'_>,
    ) -> Result<(), String> {
        *self = fork.weak(self);
        Ok(())
    }

    fn trace_kept(&self, visit: crate::native_state::Visit<'_>) -> bool {
        visit(crate::native_state::Held::Weak(self))
    }
}

pub(crate) const REFERENCE_FORK: crate::native_state::StoredFork =
    crate::native_state::stored::<phera_extension_api::value::WeakObject>();
