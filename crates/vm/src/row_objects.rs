//! `$s->fetchAll(PDO::FETCH_CLASS, User::class)`: the columns of a row become
//! properties, as an assignment in the class itself would make them.

use phera_value::Shared;
use std::rc::Rc;

use phera_extension_api::{NativeError, NativeResult};
use phera_value::{ArrayKey, Object, Value};

use crate::Vm;
use crate::classes::property_facts::PropertyFacts;
use crate::classes::property_hooks::property_error;
use crate::classes::{Class, class::PropertyDefault};
use crate::magic_properties::PropertyHook;

impl Vm {
    pub(crate) fn create_row(
        &mut self,
        class: Rc<Class>,
        row: &mut dyn Iterator<Item = (ArrayKey, Value)>,
        whole: bool,
    ) -> NativeResult {
        let object = self.allocate_linked_object(&class)?;
        self.fill_row(&class, &object, row, whole)?;
        if class.is_throwable {
            self.initialize_throwable(&object, crate::exceptions::TraceOrigin::Construction)?;
        }
        Ok(Value::Object(object))
    }

    /// Sets the columns as properties. When that can run PHP code, they stay
    /// in `row` for [`Vm::set_column`].
    pub(crate) fn fill_row(
        &mut self,
        class: &Class,
        object: &Object,
        row: &mut dyn Iterator<Item = (ArrayKey, Value)>,
        whole: bool,
    ) -> Result<(), NativeError> {
        let facts = class
            .property_facts
            .get_or_init(|| PropertyFacts::of(class));
        let magic = facts.has_any(PropertyFacts::MAGIC_SET);
        let hooked = facts.has_any(PropertyFacts::HOOKS);
        // A virtual property has no storage, so it does not count.
        let adopts = whole
            && !magic
            && (class.defaults.is_empty() || hooked && class.defaults.iter().all(is_virtual));
        if magic || hooked && !adopts {
            return Ok(());
        }
        let quiet = adopts || facts.has(PropertyFacts::DYNAMIC);
        self.fill_plain(class, object, row, adopts, quiet)
    }

    fn fill_plain(
        &mut self,
        class: &Class,
        object: &Object,
        row: &mut dyn Iterator<Item = (ArrayKey, Value)>,
        adopts: bool,
        quiet: bool,
    ) -> Result<(), NativeError> {
        for (place, (key, value)) in row.enumerate() {
            // Only `pg_fetch_object` gives such keys, for a column "1".
            if !adopts && matches!(key, ArrayKey::Int(_)) {
                continue;
            }
            let Some((slot, property)) = declared(class, place, &key) else {
                if !quiet
                    && object.get(&key).is_none()
                    && let Some(name) = key.as_str_bytes()
                {
                    let name = String::from_utf8_lossy(name);
                    self.announce_dynamic_property(class, object, &name)?;
                }
                object.set(key, value);
                continue;
            };
            if property.is_readonly && object.has(&property.key) {
                return Err(property_error(
                    object,
                    &property.name,
                    "Cannot modify readonly property ",
                    "",
                ));
            }
            let value = match &property.ty {
                Some(ty) => self.coerce_property_in_mode(value, property, ty, Some(false))?,
                None => value,
            };
            object.update(|storage| {
                storage.insert_at(property.key.clone(), Some(slot), value);
            });
        }
        Ok(())
    }

    /// Sets one column in a class with `__set()` or hooks. The class itself
    /// does so: `private $id` is set directly, and `__set()` gets what the
    /// class does not declare and what the constructor has unset.
    pub(crate) async fn set_column(
        &mut self,
        object: &Shared<Object>,
        key: ArrayKey,
        value: Value,
    ) -> Result<(), NativeError> {
        if matches!(key, ArrayKey::Int(_)) {
            return Ok(());
        }
        let class = self
            .classes
            .for_object(object)
            .ok_or_else(|| internal_error!("row object class"))?;
        let mut stored = object.has(&key);
        if let Some((_, property)) = declared(&class, 0, &key) {
            stored = object.has(&property.key)
                || self.typed_property_uninitialized(&class, object, &property.key);
            if let Some(hooks) = &property.hooks {
                if let Some(setter) = &hooks.hooks.set {
                    let setter = setter.function;
                    return self
                        .invoke_declared_hook(setter, object.clone(), Some(value))
                        .await
                        .map(drop);
                }
                if hooks.hooks.is_virtual {
                    let name = &property.name;
                    return Err(property_error(object, name, "Property ", " is read-only"));
                }
            }
        }
        let hook = PropertyHook::Set;
        if !stored && let Some(method) = self.property_hook(&class, object, &key, hook) {
            return self
                .invoke_property_hook(class, object.clone(), hook, key, method, Some(value))
                .await
                .map(drop);
        }
        let quiet = class
            .property_facts
            .get_or_init(|| PropertyFacts::of(&class))
            .has(PropertyFacts::DYNAMIC);
        let mut column = std::iter::once((key, value));
        self.fill_plain(&class, object, &mut column, false, quiet)
    }
}

/// Whether setting the columns of a row can call `__set()` or a hook.
pub(crate) fn runs_code(class: &Class) -> bool {
    class
        .property_facts
        .get_or_init(|| PropertyFacts::of(class))
        .has_any(PropertyFacts::MAGIC_SET.with(PropertyFacts::HOOKS))
}

fn is_virtual(property: &PropertyDefault) -> bool {
    let hooks = property.hooks.as_ref();
    hooks.is_some_and(|hooks| hooks.hooks.is_virtual)
}

/// The property that `$this->$key = 1` means in the class itself. Mostly a
/// class declares its properties in the order of the columns.
fn declared<'c>(
    class: &'c Class,
    place: usize,
    key: &ArrayKey,
) -> Option<(usize, &'c PropertyDefault)> {
    let usual = class.defaults.get(place);
    let position = match usual {
        Some(property) if property.key == *key => place,
        _ => {
            let name = std::str::from_utf8(key.as_str_bytes()?).ok()?;
            class.instance_property_named(name, Some(&class.name))?
        }
    };
    let property = class.defaults.get(position)?;
    let hidden = property.visibility == phera_bytecode::Visibility::Private
        && property.declaring != class.name;
    (!hidden).then_some((position, property))
}
