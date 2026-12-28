//! `$object->name` calls __get only when normal lookup cannot read the slot.
//! A hook can access the same name again without calling itself recursively.

use phera_value::{Shared, WeakValue};
use std::rc::Rc;

use foldhash::{HashSet, HashSetExt};

use phera_extension_api::NativeResult;
use phera_value::{ArrayKey, Object, Value, to_bool};

use crate::Vm;
use crate::access_mode::Missing;
use crate::calls::callback_binding::ArgumentOrigin;
use crate::classes::property_hooks::HookRead;
use crate::classes::{Class, Method};
use crate::code_table::FunctionIndex;
use crate::path_update::property_name;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PropertyHook {
    Get,
    Set,
    Isset,
    Unset,
}

pub(crate) struct UnsetProperties {
    object: WeakValue<Object>,
    keys: HashSet<ArrayKey>,
}

pub(crate) struct PropertyGuard {
    pub(crate) object: WeakValue<Object>,
    pub(crate) name: ArrayKey,
    pub(crate) hook: PropertyHook,
}

impl PropertyGuard {
    fn matches(&self, target: &Object) -> bool {
        let Some(mut receiver) = self.object.upgrade() else {
            return false;
        };
        loop {
            if std::ptr::eq(&*receiver, target) {
                return true;
            }
            let Some(instance) = receiver.lazy_instance() else {
                return false;
            };
            receiver = instance;
        }
    }
}

/// Whether a `hook` of `object` for `name` is running, so that the same
/// access inside it reads or writes the property itself instead of calling
/// the hook again. Only with `proxies`, when the request has lazy objects,
/// can the guard of another object, a proxy for this one, count.
pub(crate) fn guarded(
    guards: &[PropertyGuard],
    object: &Object,
    name: &ArrayKey,
    hook: PropertyHook,
    proxies: bool,
) -> bool {
    // A recursion has thousands of them, of as many objects: the address
    // says the most and is compared first.
    guards.iter().any(|guard| {
        (proxies || std::ptr::eq(guard.object.as_ptr(), object))
            && guard.hook == hook
            && guard.name == *name
            && guard.matches(object)
    })
}

/// Whether `object` had a typed property `unset()`, which its clone keeps
/// (see [`Vm::copy_unset_properties`]).
pub(crate) fn has_unset_properties(
    unset: &foldhash::HashMap<u32, UnsetProperties>,
    object: &Shared<Object>,
) -> bool {
    unset
        .get(&object.id)
        .is_some_and(|entry| std::ptr::eq(entry.object.as_ptr(), Shared::as_ptr(object)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PropertyRead {
    Read,
    Update,
    Coalesce,
    Isset,
    Empty,
}

pub(crate) struct ReadProperty {
    pub(crate) value: Value,
    pub(crate) source: PropertyReadSource,
}

pub(crate) enum PropertyReadStep {
    Value(ReadProperty),
    Hook(FunctionIndex, Shared<Object>),
}

impl From<ReadProperty> for PropertyReadStep {
    fn from(value: ReadProperty) -> Self {
        Self::Value(value)
    }
}

#[derive(PartialEq, Eq)]
pub(crate) enum PropertyReadSource {
    Storage,
    Getter,
}

impl ReadProperty {
    fn stored(value: Value) -> Self {
        Self {
            value,
            source: PropertyReadSource::Storage,
        }
    }

    fn from_getter(value: Value) -> Self {
        Self {
            value,
            source: PropertyReadSource::Getter,
        }
    }
}

impl Vm {
    /// Returns the ordinary slot when present, or the accessible declaration
    /// governing a missing slot. Inaccessible declarations use the magic path.
    pub(crate) fn property_slot(
        &self,
        object: &Object,
        name: &str,
    ) -> (Option<Value>, Option<ArrayKey>) {
        match self.property_key(object, name) {
            Ok(key) => (crate::property_storage::read(object, &key), Some(key)),
            Err(_) => (None, None),
        }
    }

    /// A typed slot begins uninitialized, but explicit unset enables overloading.
    pub(crate) fn typed_property_uninitialized(
        &self,
        class: &Class,
        object: &Object,
        key: &ArrayKey,
    ) -> bool {
        class
            .default_keyed(key, |property| property.ty.is_some())
            .is_some()
            && !self
                .unset_typed_properties
                .get(&object.id)
                .is_some_and(|entry| {
                    std::ptr::eq(entry.object.as_ptr(), object) && entry.keys.contains(key)
                })
    }

    pub(crate) fn mark_typed_property_unset(&mut self, object: &Shared<Object>, key: ArrayKey) {
        let entry = self
            .unset_typed_properties
            .entry(object.id)
            .or_insert_with(|| UnsetProperties {
                object: Shared::downgrade(object),
                keys: HashSet::new(),
            });
        if !std::ptr::eq(entry.object.as_ptr(), &**object) {
            entry.object = Shared::downgrade(object);
            entry.keys.clear();
        }
        entry.keys.insert(key);
    }

    pub(crate) fn copy_unset_properties(
        &mut self,
        original: &Shared<Object>,
        cloned: &Shared<Object>,
    ) {
        if let Some(entry) = self.unset_typed_properties.get(&original.id)
            && std::ptr::eq(entry.object.as_ptr(), &**original)
        {
            let copy = UnsetProperties {
                object: Shared::downgrade(cloned),
                keys: entry.keys.clone(),
            };
            self.unset_typed_properties.insert(cloned.id, copy);
        }
    }

    pub(crate) fn property_guarded(
        &self,
        object: &Object,
        name: &ArrayKey,
        hook: PropertyHook,
    ) -> bool {
        guarded(
            &self.property_guards,
            object,
            name,
            hook,
            self.classes.has_lazy_objects,
        )
    }

    pub(crate) fn property_guarded_locally(
        &self,
        object: &Shared<Object>,
        name: &ArrayKey,
        hook: PropertyHook,
    ) -> bool {
        self.property_guards.iter().any(|guard| {
            std::ptr::eq(guard.object.as_ptr(), Shared::as_ptr(object))
                && guard.hook == hook
                && guard.name == *name
        })
    }

    pub(crate) fn property_hook(
        &self,
        class: &Class,
        object: &Object,
        key: &ArrayKey,
        hook: PropertyHook,
    ) -> Option<Rc<Method>> {
        let magic = class.magic.as_ref()?;
        let method = match hook {
            PropertyHook::Get => &magic.get,
            PropertyHook::Set => &magic.set,
            PropertyHook::Isset => &magic.isset,
            PropertyHook::Unset => &magic.unset,
        };
        method
            .as_ref()
            .filter(|_| !self.property_guarded(object, key, hook))
            .cloned()
    }

    pub(crate) async fn invoke_property_hook(
        &mut self,
        class: Rc<Class>,
        object: Shared<Object>,
        hook: PropertyHook,
        key: ArrayKey,
        method: Rc<Method>,
        value: Option<Value>,
    ) -> NativeResult {
        let name = match &key {
            ArrayKey::Interned(name) => Value::InternedStr(name),
            ArrayKey::String(name) => Value::String(name.clone()),
            ArrayKey::Int(index) => Value::from(index.to_string()),
        };
        self.property_guards.push(PropertyGuard {
            object: Shared::downgrade(&object),
            name: key,
            hook,
        });
        // `function __set($name, int $value)`: the file with the assignment
        // says whether `'5'` will do, and the error names its line. A
        // built-in that writes the property has neither.
        let origin = match self.in_native_callback(self.call_stack.depth()) {
            true => ArgumentOrigin::Callback,
            false => ArgumentOrigin::Php,
        };
        let result = self
            .invoke_magic_method_from(
                origin,
                method,
                class,
                object,
                [Some(name), value].into_iter().flatten(),
            )
            .await;
        self.property_guards.pop();
        result
    }

    /// The element that `$list->name += 1` reads and writes when a property
    /// is an element: a reference to it, unless the class overrides
    /// `offsetGet()`.
    pub(crate) async fn element_for_update(
        &mut self,
        object: &Shared<Object>,
        name: &str,
    ) -> NativeResult {
        let offset = Value::from(name);
        let read_write = phera_extension_api::DimensionReferenceMode::ReadWrite;
        match self.dimension_reference(object, offset.clone(), read_write) {
            Some(element) => element,
            None => self.dimension_get(object.clone(), offset).await,
        }
    }

    pub(crate) async fn plan_property_read(
        &mut self,
        value: Value,
        key: ArrayKey,
        mode: PropertyRead,
    ) -> Result<PropertyReadStep, phera_extension_api::NativeError> {
        let missing = match mode {
            PropertyRead::Read | PropertyRead::Update => Missing::Warn,
            PropertyRead::Coalesce => Missing::Silent,
            PropertyRead::Isset | PropertyRead::Empty => Missing::Isset,
        };
        let Value::Object(object) = &value else {
            return self
                .read_property(value, key, missing)
                .map(|value| ReadProperty::stored(value).into());
        };
        let name = property_name(&key);
        let native = if mode == PropertyRead::Update && self.is_element_property(object, &name)? {
            Some(
                self.element_for_update(object, &name)
                    .await?
                    .deref()
                    .clone(),
            )
        } else if mode == PropertyRead::Update {
            crate::properties::native_property_access(object)
                .map(|access| {
                    (access.read)(
                        self,
                        object,
                        &name,
                        phera_extension_api::NativePropertyRead::Update,
                    )
                })
                .transpose()?
                .flatten()
        } else {
            self.native_property_read(object, &name, missing)?
        };
        if let Some(value) = native {
            return Ok(ReadProperty::stored(value).into());
        }
        let class = self.classes.for_object(object);
        let (stored, accessible) = self.property_slot(object, &name);
        if let Some(class) = &class
            && let Some(property) = accessible
                .as_ref()
                .and_then(|key| crate::classes::property_hooks::for_key(class, key))
            && let Some(hooks) = &property.hooks
        {
            match self.declared_hook_read(object, property, hooks, false)? {
                HookRead::Value(value) => return Ok(ReadProperty::stored(value).into()),
                HookRead::Getter(function) => {
                    return Ok(PropertyReadStep::Hook(function, object.clone()));
                }
                HookRead::Storage => {}
            }
            return self
                .read_declared_property(object, &name, missing)
                .map(|value| ReadProperty::stored(value).into());
        }
        if mode == PropertyRead::Update
            && stored.is_none()
            && let (Some(class), Some(slot)) = (&class, &accessible)
            && !self.typed_property_uninitialized(class, object, slot)
            && self
                .property_hook(class, object, &key, PropertyHook::Get)
                .is_none()
        {
            return self
                .create_updated_property(object, class, slot, &name)
                .map(|value| ReadProperty::stored(value).into());
        }
        let Some(class) = class.filter(|class| {
            class
                .magic
                .as_ref()
                .is_some_and(|hooks| hooks.has_properties())
        }) else {
            return self
                .read_declared_property(object, &name, missing)
                .map(|value| ReadProperty::stored(value).into());
        };
        if let Some(stored) = stored {
            if mode == PropertyRead::Update
                && class
                    .magic
                    .as_ref()
                    .is_some_and(|magic| magic.get.is_none())
            {
                self.notice_static_instance_access(&class, &name);
            }
            return Ok(ReadProperty::stored(stored).into());
        }
        if accessible
            .as_ref()
            .is_some_and(|slot| self.typed_property_uninitialized(&class, object, slot))
        {
            return self
                .read_declared_property(object, &name, missing)
                .map(|value| ReadProperty::stored(value).into());
        }
        let mut asked_isset = false;
        if !matches!(mode, PropertyRead::Read | PropertyRead::Update) {
            if let Some(method) = self.property_hook(&class, object, &key, PropertyHook::Isset) {
                asked_isset = true;
                let exists = self
                    .invoke_property_hook(
                        class.clone(),
                        object.clone(),
                        PropertyHook::Isset,
                        key.clone(),
                        method,
                        None,
                    )
                    .await?;
                if !to_bool(&exists) {
                    return Ok(ReadProperty::stored(Value::Null).into());
                }
                if mode == PropertyRead::Isset {
                    return Ok(ReadProperty::stored(Value::Bool(true)).into());
                }
            } else if mode != PropertyRead::Coalesce {
                return Ok(ReadProperty::stored(Value::Null).into());
            }
        }
        let Some(method) = self.property_hook(&class, object, &key, PropertyHook::Get) else {
            return self
                .read_declared_property(object, &name, missing)
                .map(|value| ReadProperty::stored(value).into());
        };
        // `empty()` asks `__get` while its `__isset` guard is still set, so
        // an `isset()` of the same name inside `__get` does not call
        // `__isset` again; `??` asks it once that guard is gone.
        let held = asked_isset && mode == PropertyRead::Empty;
        if held {
            self.property_guards.push(PropertyGuard {
                object: Shared::downgrade(object),
                name: key.clone(),
                hook: PropertyHook::Isset,
            });
        }
        let result = self
            .invoke_property_hook(
                class.clone(),
                object.clone(),
                PropertyHook::Get,
                key,
                method,
                None,
            )
            .await;
        if held {
            self.property_guards.pop();
        }
        let result = result?;
        self.validate_getter_value(&class, accessible.as_ref(), result)
            .await
            .map(|value| ReadProperty::from_getter(value).into())
    }
}

/// Which typed properties an object had unset, for the fork's copy of it.
impl crate::snapshot::ForkCopy for UnsetProperties {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        UnsetProperties {
            object: self.object.upgrade().map_or_else(WeakValue::new, |object| {
                Shared::downgrade(&fork.object(&object))
            }),
            keys: self.keys.clone(),
        }
    }
}
