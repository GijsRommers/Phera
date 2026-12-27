//! A retained property receiver can be written after a compound read or clone.
//! `$proxy->child->count++` keeps the object returned by `__get('child')`.

use phera_value::Shared;

use phera_extension_api::{NativeError, NativePropertyMutation};
use phera_value::{ArrayKey, Object, Value};

use crate::Vm;
use crate::access_mode::Mutation;
use crate::code_table::FunctionIndex;
use crate::held_places::HeldPlace;
use crate::inline_stack::InlineStack;
use crate::magic_properties::PropertyHook;
use crate::path_update::{PathKey, property_name};
use crate::types::{converted, own_type};

/// How a write to a property that has been found goes.
pub(crate) enum SelectedWrite {
    /// A hook is to run.
    Setter(SelectedSetter),
    /// It is made. With the value, when the property's type converted it.
    Written(Option<Value>),
}

pub(crate) struct SelectedSetter {
    pub(crate) function: FunctionIndex,
    pub(crate) object: Shared<Object>,
    pub(crate) argument: Value,
}

impl Vm {
    pub(crate) async fn plan_selected_property_write(
        &mut self,
        object: Shared<Object>,
        name: ArrayKey,
        value: Value,
    ) -> Result<SelectedWrite, NativeError> {
        let object = crate::lazy_objects::resolved_lazy_instance(object);
        let class = self
            .classes
            .for_object(&object)
            .ok_or_else(|| internal_error!("property class"))?;
        let display = property_name(&name);
        if let Some(access) = class.property_access {
            let converted = self
                .native_string_assignment(access, &object, &display, &value)
                .await?;
            let assigned = converted.as_ref().unwrap_or(&value);
            if (access.mutate)(
                self,
                &object,
                &display,
                NativePropertyMutation::Assign(assigned),
            )? {
                return Ok(SelectedWrite::Written(converted));
            }
        }
        let (stored, slot) = self.property_slot(&object, &display);
        let declared = slot
            .as_ref()
            .and_then(|key| crate::classes::property_hooks::for_key(&class, key));
        if let Some(property) = declared
            && let Some(hooks) = &property.hooks
            && let crate::classes::property_hooks::HookWrite::Setter(setter) =
                self.declared_hook_write(&object, property, hooks)?
        {
            return Ok(SelectedWrite::Setter(SelectedSetter {
                function: setter,
                object,
                argument: value,
            }));
        }
        // PHP writes the result of an update of a hooked property without
        // looking at what became of it.
        let hooked = declared.is_some_and(|property| property.hooks.is_some());
        if declared.is_none()
            && stored.is_none()
            && !slot
                .as_ref()
                .is_some_and(|slot| self.typed_property_uninitialized(&class, &object, slot))
            && let Some(method) = self.property_hook(&class, &object, &name, PropertyHook::Set)
        {
            self.invoke_property_hook(class, object, PropertyHook::Set, name, method, Some(value))
                .await?;
            return Ok(SelectedWrite::Written(None));
        }
        let key = match slot {
            Some(key) => key,
            None => self.property_key(&object, &display)?,
        };
        let mut keys = InlineStack::new();
        keys.push(PathKey::Property(key));
        // Called for updates, and for a clone, whose object has an owner.
        self.update_detached_place(Value::Object(object), &keys, value)
            .await
            .map(|converted| SelectedWrite::Written(converted.filter(|_| !hooked)))
    }

    pub(crate) async fn write_detached_place(
        &mut self,
        root: Value,
        keys: &InlineStack<PathKey>,
        value: Value,
        mutation: Mutation,
    ) -> Result<Option<Value>, NativeError> {
        self.change_detached_place(root, keys, value, mutation, false)
            .await
    }

    /// Writes the result of an update such as `$box->int += 2.5`.
    pub(crate) async fn update_detached_place(
        &mut self,
        root: Value,
        keys: &InlineStack<PathKey>,
        value: Value,
    ) -> Result<Option<Value>, NativeError> {
        self.change_detached_place(root, keys, value, Mutation::Assign, true)
            .await
    }

    async fn change_detached_place(
        &mut self,
        mut root: Value,
        keys: &InlineStack<PathKey>,
        mut value: Value,
        mutation: Mutation,
        updates: bool,
    ) -> Result<Option<Value>, NativeError> {
        let given = own_type(&value);
        if mutation == Mutation::Assign
            && let Value::Object(object) = root.deref().clone()
            && let Some(PathKey::Property(key)) = keys.iter().next()
            && keys.iter().nth(1).is_none()
        {
            value = self.property_string(&object, key, value).await?;
        }
        let raised = self.error_handlers.pending.len();
        if self.validate_property_mutation(root.deref().clone(), keys, &mut value, mutation)? {
            return Ok(converted(given, &value));
        }
        if mutation == Mutation::Assign {
            value = self.check_path_reference_assignment(&root, keys, value)?;
        }
        let converted = converted(given, &value);
        if self.reports_first(raised, &converted) {
            if let Some(mut held) = HeldPlace::find(&root, keys) {
                held.updates = updates;
                drop(root);
                self.drain_error_handlers().await?;
                self.write_held(held, value)?;
                return Ok(converted);
            }
            self.drain_error_handlers().await?;
        }
        if mutation == Mutation::Unset
            && matches!(keys.iter().next(), Some(PathKey::Index(_)))
            && !root.is_array()
        {
            if root.is_null() {
                return Ok(None);
            }
            return Err(NativeError::error(
                "Cannot unset offset in a non-array variable",
            ));
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        crate::path_update::update(
            &mut root,
            keys,
            value,
            mutation,
            &mut diagnostics.buffer,
            &diagnostics.vm.property_references,
        )?;
        Ok(converted)
    }

    pub(crate) fn warn_indirect_magic_property(
        &mut self,
        object: &phera_value::Object,
        name: &str,
        value: &Value,
    ) {
        if !value.is_reference() && !value.is_object() {
            self.diagnostic(
                "Notice",
                format!(
                    "Indirect modification of overloaded property {}::${name} has no effect",
                    object.class.display_name()
                ),
            );
        }
    }
}
