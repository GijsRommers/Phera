//! `array_column($models, 'id')` reads a property of each object as code
//! that is written in place of the call would, with `__isset()` and
//! `__get()`, hooks, and the private properties of the calling class.

use phera_value::Shared;

use phera_extension_api::{ColumnProperty, NativeError};
use phera_value::{Object, Value, to_bool};

use crate::Vm;
use crate::access_mode::Missing;
use crate::magic_properties::{PropertyHook, PropertyRead, PropertyReadStep};
use crate::path_update::property_name;

impl Vm {
    pub(crate) fn column_property_of(
        &mut self,
        object: &Shared<Object>,
        name: &phera_value::ArrayKey,
    ) -> ColumnProperty<'_> {
        let plain = self.classes.for_object(object).is_some_and(|class| {
            object.lazy().is_none()
                && class
                    .magic
                    .as_ref()
                    .is_none_or(|magic| !magic.has_properties())
                && crate::properties::native_property_access(object).is_none()
        }) && self.hooked_property_class(object).is_none();
        if plain {
            let name = property_name(name);
            return ColumnProperty::Stored(self.property_slot(object, &name).0);
        }
        let (object, name) = (object.clone(), name.clone());
        ColumnProperty::Code(Box::pin(self.read_column_property(object, name)))
    }

    async fn read_column_property(
        &mut self,
        object: Shared<Object>,
        key: phera_value::ArrayKey,
    ) -> Result<Option<Value>, NativeError> {
        let object = if object.lazy().is_some() {
            self.initialize_lazy_via_callback(object).await?
        } else {
            object
        };
        let name = property_name(&key);
        if let Some(value) = self.native_property_read(&object, &name, Missing::Silent)? {
            return Ok((!value.is_null()).then_some(value));
        }
        let class = self
            .classes
            .for_object(&object)
            .ok_or_else(|| internal_error!("column property class"))?;
        let (stored, accessible) = self.property_slot(&object, &name);
        let hooked = accessible.as_ref().is_some_and(|key| {
            crate::classes::property_hooks::for_key(&class, key)
                .and_then(|property| property.hooks.as_ref())
                .is_some_and(|hooks| hooks.hooks.get.is_some())
        });
        if stored.is_none() && !hooked {
            let uninitialized = accessible
                .as_ref()
                .is_some_and(|slot| self.typed_property_uninitialized(&class, &object, slot));
            if uninitialized {
                return Ok(None);
            }
            let Some(method) = self.property_hook(&class, &object, &key, PropertyHook::Isset)
            else {
                return Ok(None);
            };
            let hook = PropertyHook::Isset;
            let exists = self
                .invoke_property_hook(class, object.clone(), hook, key.clone(), method, None)
                .await?;
            if !to_bool(&exists) {
                return Ok(None);
            }
        }
        let value = Value::Object(object);
        match self
            .plan_property_read(value, key, PropertyRead::Read)
            .await?
        {
            PropertyReadStep::Value(read) => Ok(Some(read.value.deref().clone())),
            PropertyReadStep::Hook(getter, object) => {
                let value = self.invoke_declared_hook(getter, object, None).await?;
                Ok(Some(value.deref().clone()))
            }
        }
    }
}
