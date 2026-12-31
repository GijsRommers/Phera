//! PHP introspection, such as `(new ReflectionClass(Service::class))->getConstructor()`.

pub mod frameless;

use phera_extension_api::value::Shared;
use std::any::Any;

use phera_extension_api::reflection::ReflectionContext;
use phera_extension_api::{
    ArrayKey, ClassEntry, Context, Extension, NativeClone, NativeError, NativeResult, Object,
    PhpArray, Registry, Value,
};

// Both entry points read the same native state. The direct path can decline
// before doing any work, leaving arity and uninitialized objects to the VM.
macro_rules! getter {
    ($name:expr, |$state:ident: &$ty:ty| $body:expr $(,)?) => {{
        MethodEntry::public($name, &[], |_, this, _| {
            $crate::inspect(this, |$state: &$ty| $body)
        })
        .with_reading_direct(|object, args| {
            if !args.is_empty() {
                return None;
            }
            let native = object.native.try_borrow().ok()?;
            let $state = native.as_ref()?.downcast_ref::<$ty>()?;
            Some($body)
        })
    }};
}

/// A getter over the metadata its module's `data` and `direct` read, for
/// the ordinary call and for the interpreter loop.
macro_rules! shared_getter {
    ($name:expr, |$state:ident| $body:expr $(,)?) => {
        MethodEntry::public($name, &[], |_, this, _| data(this, |$state| $body))
            .with_direct(|object, args| direct(object, args, |$state| $body))
    };
}

mod attribute;
mod builtins;
mod class;
mod class_members;
mod constant;
mod enum_reflection;
mod extension;
mod fork;
mod function;
mod generator;
mod lazy;
mod member;
mod method;
mod modifiers;
mod parameter;
mod property;
mod property_slots;
mod reference;
#[cfg(test)]
mod tests;
mod types;

pub struct Reflection;

impl Extension for Reflection {
    fn name(&self) -> &'static str {
        "Reflection"
    }

    fn register(&self, registry: &mut Registry) {
        // How a fork of a snapshot gets this extension's request state.
        registry.fork_state::<crate::reference::ReferenceIds>(phera_extension_api::fresh_state);
        builtins::register(registry);
        registry.class(ClassEntry {
            parent: Some("Exception"),
            ..ClassEntry::class("ReflectionException")
        });
        registry.class(ClassEntry {
            interfaces: &["Stringable"],
            ..ClassEntry::interface("Reflector")
        });
        registry.class(ClassEntry {
            kind: phera_extension_api::ClassKind::UnitEnum(&["Get", "Set"]),
            ..ClassEntry::class("PropertyHookType")
        });
        modifiers::register(registry);
        class::register(registry);
        member::register(registry);
        enum_reflection::register(registry);
        function::register(registry);
        generator::register(registry);
        parameter::register(registry);
        types::register(registry);
        extension::register(registry);
        attribute::register(registry);
        reference::register(registry);
        constant::register(registry);
    }
}

static UNCLONEABLE: phera_extension_api::ClassHooks = phera_extension_api::ClassHooks {
    clone: Some(NativeClone::Forbidden),
    properties: Some(reflected_properties),
    fork: Some(fork::fork_state),
    keep: Some(fork::keep_state),
    ..phera_extension_api::ClassHooks::EMPTY
};

// PHP values live in normal object storage so iterative object teardown can reach them.
const RETAINED: &[u8] = b"\0Reflection\0retained";

fn keep(object: &Object, value: Value) {
    object.set(ArrayKey::str(RETAINED), value);
}

fn reflected_properties(
    _: &mut dyn Context,
    object: &Object,
    _: phera_extension_api::PropertyPurpose,
) -> Result<PhpArray, NativeError> {
    let mut properties = object.to_array();
    properties.remove(&ArrayKey::str(RETAINED));
    Ok(properties)
}

fn engine(context: &mut dyn Context) -> Result<&mut dyn ReflectionContext, NativeError> {
    context
        .reflection()
        .ok_or_else(|| NativeError::error("Reflection requires the PHP runtime"))
}

fn exception(message: impl Into<String>) -> NativeError {
    NativeError::throw("ReflectionException", message)
}

fn receiver(this: Option<&Shared<Object>>) -> Result<&Shared<Object>, NativeError> {
    this.ok_or_else(|| NativeError::error("Reflection requires an object"))
}

fn load<T: Any + Clone>(this: Option<&Shared<Object>>) -> Result<T, NativeError> {
    inspect(this, T::clone)
}

/// Quiet methods can borrow the state across MethodEnv operations because
/// they cannot call PHP. A missing or busy receiver takes the normal path.
fn quiet_state<T: Any>(this: Option<&Shared<Object>>) -> Option<std::cell::Ref<'_, T>> {
    std::cell::Ref::filter_map(this?.native.try_borrow().ok()?, |state| {
        state.as_ref()?.downcast_ref::<T>()
    })
    .ok()
}

/// Read native reflector data without taking an owned copy. The reader
/// works on the data only, since the reflector stays borrowed until it returns.
fn inspect<T: Any, R>(
    this: Option<&Shared<Object>>,
    read: impl FnOnce(&T) -> R,
) -> Result<R, NativeError> {
    receiver(this)?
        .native
        .try_borrow()
        .map_err(|_| NativeError::error("Reflection object is already in use"))?
        .as_ref()
        .and_then(|state| state.downcast_ref::<T>())
        .map(read)
        .ok_or_else(|| {
            NativeError::error("Internal error: Failed to retrieve the reflection object")
        })
}

fn bind<T: Any>(object: &Object, name: Option<&str>, value: T) -> NativeResult {
    bind_value(object, name.map(Value::from), value)
}

/// Install native state and a PHP string, for example the name of `new ReflectionClass(Foo::class)`.
fn bind_value<T: Any>(object: &Object, name: Option<Value>, value: T) -> NativeResult {
    if let Some(name) = name {
        object.update(|properties| {
            if properties
                .layout()
                .and_then(|layout| layout.keys().first())
                .and_then(ArrayKey::as_str_bytes)
                == Some(b"name")
            {
                properties.set_slot(0, name);
            } else {
                properties.insert(ArrayKey::str("name"), name);
            }
        });
    }
    object.note_native_write();
    *object
        .native
        .try_borrow_mut()
        .map_err(|_| NativeError::error("Reflection object is already in use"))? =
        Some(Box::new(value));
    Ok(Value::Null)
}

/// [`bind_value`] for a reflector with a name and a class: the values of
/// both properties.
fn bind_names<T: Any>(object: &Object, names: &[Value], value: T) -> NativeResult {
    const KEYS: [&str; 2] = ["name", "class"];
    object.update(|properties| {
        let leading = properties.layout().is_some_and(|layout| {
            layout.keys().len() >= KEYS.len()
                && layout
                    .keys()
                    .iter()
                    .zip(KEYS)
                    .all(|(key, name)| key.as_str_bytes() == Some(name.as_bytes()))
        });
        for (slot, (name, key)) in names.iter().zip(KEYS).enumerate() {
            if leading {
                properties.set_slot(slot, name.clone());
            } else {
                properties.insert(ArrayKey::str(key), name.clone());
            }
        }
    });
    bind_value(object, None, value)
}

fn allocate<T: Any>(
    context: &mut dyn Context,
    class: &str,
    name: Option<&str>,
    state: T,
) -> NativeResult {
    let value = context.create_object(class, PhpArray::new())?;
    let Value::Object(object) = &value else {
        return Err(NativeError::error("Reflection object allocation failed"));
    };
    bind(object, name, state)?;
    Ok(value)
}

fn allocate_reflector<T: Any>(
    context: &mut dyn Context,
    kind: phera_extension_api::reflection::ReflectorKind,
    names: &[Value],
    state: T,
) -> NativeResult {
    let allocated = engine(context)
        .ok()
        .and_then(|engine| engine.reflect_allocate(kind, names));
    if let Some(object) = allocated {
        bind_value(&object, None, state)?;
        return Ok(Value::Object(object));
    }
    let value = context.create_object(kind.class_name(), PhpArray::new())?;
    let Value::Object(object) = &value else {
        return Err(NativeError::error("Reflection object allocation failed"));
    };
    bind_value(object, names.first().cloned(), state)?;
    if let Some(class) = names.get(1) {
        object.set(ArrayKey::str("class"), class.clone());
    }
    Ok(value)
}

/// [`allocate_reflector`] from a quiet method.
#[inline]
fn quiet_reflector<T: Any>(
    env: &mut dyn phera_extension_api::MethodEnv,
    kind: phera_extension_api::reflection::ReflectorKind,
    names: &[Value],
    state: T,
) -> Option<Value> {
    let object = env.reflector(kind, names)?;
    *object.native.try_borrow_mut().ok()? = Some(Box::new(state));
    Some(Value::Object(object))
}

/// Size the packed vector once from the remaining declaration slice. A
/// filter that finds nothing never allocates a vector or an array.
fn collect_reflectors<T>(
    mut items: impl Iterator<Item = T>,
    mut make: impl FnMut(T) -> Option<Value>,
) -> Option<Value> {
    let Some(first) = items.next() else {
        return Some(Value::empty_array());
    };
    let mut slots = Vec::with_capacity(1 + items.size_hint().1.unwrap_or(0));
    slots.push(Some(make(first)?));
    for item in items {
        slots.push(Some(make(item)?));
    }
    Some(PhpArray::from_list_slots(slots).into())
}

/// Packed reflector results are dense. Empty selections can share the
/// immutable empty array until a PHP write separates it.
fn reflector_list(slots: Vec<Option<Value>>) -> Value {
    if slots.is_empty() {
        Value::empty_array()
    } else {
        PhpArray::from_list_slots(slots).into()
    }
}

fn values(items: impl IntoIterator<Item = Value>) -> NativeResult {
    let mut result = PhpArray::new();
    for item in items {
        result.push(item)?;
    }
    Ok(Value::from(result))
}
