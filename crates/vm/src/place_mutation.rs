//! Property and array mutations share iterative path reconstruction and PHP reference binding.

use crate::access_mode::{Binding, Creation, Missing, Mutation};
use crate::deferred_stores::{DeferredStore, StaticStore};
use crate::held_places::HeldPlace;
use crate::property_set_visibility::PropertyChange;
use crate::types::{converted, own_type};
use crate::{
    AccessPath, Vm,
    path_update::{PathKey, separate_walked, update},
};
use phera_bytecode::{PathBase, Step};
use phera_extension_api::{NativeError, NativeResult};
use phera_value::Shared;
use phera_value::Value;
use phera_value::{ArrayKey, Flag};
use std::cell::RefCell;

impl Vm {
    /// Separate shared arrays on writes while preserving reference-cell identity.
    /// Answers the value as it is stored, when a declared type converted it.
    pub(crate) fn write_place(
        &mut self,
        place: &AccessPath,
        mut value: Value,
        binding: Binding,
    ) -> Result<Option<Value>, NativeError> {
        let given = own_type(&value);
        let raised = self.error_handlers.pending.len();
        let register = self
            .base_register(place, Creation::Create, Missing::Silent)?
            .ok_or_else(|| internal_error!("missing place"))?;
        // Appending to an existing array needs neither key conversion nor a
        // parent reconstruction stack. References retain the general handler.
        let mut steps = place.steps()?;
        if matches!(steps.next(), Some(Step::Append))
            && steps.next().is_none()
            && let Some(Value::Array(array)) =
                self.current_slot_mut(register).and_then(Option::as_mut)
        {
            let reference = match &value {
                Value::Reference(cell) => Some(cell.clone()),
                _ => None,
            };
            Shared::make_mut(array).push(value)?;
            if let Some(reference) = reference {
                self.state.track_cycle_reference(&reference);
            }
            return Ok(None);
        }
        if let Some((class, name)) = crate::static_places::static_base(place.base()?)
            && place.steps()?.next().is_none()
        {
            let change = match binding {
                Binding::ByValue => PropertyChange::Direct,
                Binding::ByReference => PropertyChange::Bind,
            };
            self.validate_static_mutation(class, name, &mut value, change)?;
            if binding == Binding::ByReference {
                self.bind_static_property_reference(class, name, value)?;
                return Ok(None);
            }
        }
        // Mirrors property_keys and validation: index-only paths cannot cross an
        // object property boundary, so retain the original array-only key path.
        let keys = if place
            .steps()?
            .all(|step| matches!(step, Step::Index(_) | Step::Append))
        {
            self.write_keys_of(place, register, None)?
        } else {
            let root_value = self.read_root(register, Missing::Silent);
            let keys = self.property_keys(place, root_value.clone())?;
            if self.validate_property_mutation(root_value, &keys, &mut value, binding.into())? {
                return Ok(None);
            }
            keys
        };
        let checked = converted(given, &value);
        if self.reports_first(raised, &checked) {
            let root = self.raw_local(register);
            self.write_converted(place, (&root, register), keys, value);
            return Ok(checked);
        }
        let written = self.write_resolved_place(place, register, keys, value, binding)?;
        Ok(written.or(checked))
    }

    /// Writes at the place that `register` and `keys` have found. The answer
    /// is as that of [`Self::write_place`].
    pub(crate) fn write_resolved_place(
        &mut self,
        place: &AccessPath,
        register: phera_bytecode::Reg,
        keys: crate::inline_stack::InlineStack<PathKey>,
        mut value: Value,
        binding: Binding,
    ) -> Result<Option<Value>, NativeError> {
        if let Some((class, name)) = crate::static_places::static_base(place.base()?)
            && !keys.is_empty()
        {
            let current = self.get(register);
            let promote_array =
                matches!(&*current.deref(), Value::Null | Value::Boolean(Flag::False))
                    && matches!(keys.iter().next(), Some(PathKey::Index(_)));
            if promote_array {
                drop(current);
                let storage = self.prepare_static_array_promotion(class, name)?;
                let converted =
                    self.write_validated_place(place, register, keys, value, binding)?;
                storage.value_initialized.set(true);
                return Ok(converted);
            }
            if !current.is_object() {
                self.validate_static_mutation(class, name, &mut value, PropertyChange::Indirect)?;
            }
        }
        self.write_validated_place(place, register, keys, value, binding)
    }

    fn write_validated_place(
        &mut self,
        place: &AccessPath,
        register: phera_bytecode::Reg,
        keys: crate::inline_stack::InlineStack<PathKey>,
        mut value: Value,
        binding: Binding,
    ) -> Result<Option<Value>, NativeError> {
        let given = own_type(&value);
        if binding == Binding::ByReference
            && matches!(keys.iter().last(), Some(PathKey::Index(_)))
            && let Value::Reference(reference) = &value
        {
            self.state.track_cycle_reference(reference);
        }
        let mut root = self
            .current_slot_mut(register)
            .and_then(Option::take)
            .unwrap_or_default();
        if binding == Binding::ByValue {
            let raised = self.error_handlers.pending.len();
            match self.check_path_reference_assignment(&root, &keys, value) {
                Ok(checked) => {
                    let converted = converted(given, &checked);
                    if self.reports_first(raised, &converted) {
                        self.write_converted(place, (&root, register), keys, checked);
                        self.set(register, root);
                        return Ok(converted);
                    }
                    value = checked;
                }
                Err(error) => {
                    self.set(register, root);
                    return Err(error);
                }
            }
        }
        let converted = converted(given, &value);
        let previous_reference = if keys.iter().next().is_none() && binding == Binding::ByReference
        {
            match &root {
                Value::Reference(reference) => Some(reference.clone()),
                _ => None,
            }
        } else {
            None
        };
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let result = update(
            &mut root,
            &keys,
            value,
            binding.into(),
            &mut diagnostics.buffer,
            &diagnostics.vm.property_references,
        );
        drop(diagnostics);
        if let Err(error) = result {
            self.set(register, root);
            return Err(error);
        }
        let updated = root;
        if let PathBase::GlobalNamed { name, .. } = place.base()? {
            let name = self.get(name);
            if let Some(name) = name.str_ref() {
                self.publish_global(&name.to_string_lossy(), updated.clone());
            }
        }
        self.set(register, updated);
        if let Some(reference) = previous_reference {
            self.release_property_reference(reference);
        }
        Ok(converted)
    }

    /// Queues the write of a value that a declared type has converted behind
    /// the handlers of what it raised, to what `keys` name below `root` now.
    /// `register` is the variable that `place` starts from.
    #[cold]
    pub(crate) fn write_converted(
        &mut self,
        place: &AccessPath,
        (root, register): (&Value, phera_bytecode::Reg),
        keys: crate::inline_stack::InlineStack<PathKey>,
        value: Value,
    ) {
        let is_static = keys.is_empty()
            && matches!(place.base(), Ok(base) if crate::static_places::static_base(base).is_some());
        if !is_static && let Some(held) = HeldPlace::find(root, &keys) {
            return self.write_after_handlers(held, value);
        }
        let store = StaticStore {
            place: place.clone(),
            register,
            keys,
            value,
        };
        self.error_handlers
            .stores
            .push(DeferredStore::Static(Box::new(store)));
    }

    /// Promote a slot to a shared reference cell only when an alias is requested.
    pub(crate) fn reference(&mut self, place: &AccessPath) -> NativeResult {
        let register = self
            .base_register(place, Creation::Create, Missing::Silent)?
            .ok_or_else(|| internal_error!("reference missing"))?;
        let keys = if place
            .steps()?
            .all(|step| matches!(step, Step::Index(_) | Step::Append))
        {
            self.write_keys_of(place, register, None)?
        } else {
            self.property_keys(place, self.raw_local(register).deref().clone())?
        };
        self.reference_resolved(place, register, keys)
    }

    pub(crate) fn reference_resolved(
        &mut self,
        place: &AccessPath,
        register: phera_bytecode::Reg,
        keys: crate::inline_stack::InlineStack<PathKey>,
    ) -> NativeResult {
        if let Some((class, name)) = crate::static_places::static_base(place.base()?) {
            self.validate_static_mutation(class, name, &mut Value::Null, PropertyChange::Indirect)?;
        }
        let mut raw = self.raw_local(register);
        let mut steps = keys.iter().cloned().peekable();
        while let Some(key) = steps.next() {
            let plain = raw.deref().clone();
            raw = match (plain, key) {
                (Value::Array(array), PathKey::Index(Some(key))) => {
                    if steps.peek().is_none() {
                        array.get_for_reference_binding(&key).unwrap_or_default()
                    } else {
                        array.get(&key).cloned().unwrap_or_default()
                    }
                }
                (Value::Object(object), PathKey::Property(key)) => {
                    if steps.peek().is_none()
                        && let Some(access) = crate::properties::native_property_access(&object)
                        && (access.mutate)(
                            self,
                            &object,
                            &crate::path_update::property_name(&key),
                            phera_extension_api::NativePropertyMutation::Reference,
                        )?
                    {
                        let value = self
                            .native_property_read(
                                &object,
                                &crate::path_update::property_name(&key),
                                Missing::Silent,
                            )?
                            .unwrap_or_default();
                        return Ok(Value::Reference(Shared::new(RefCell::new(value))));
                    }
                    let stored = crate::property_storage::read(&object, &key);
                    let uninitialized = stored.is_none();
                    let value = stored.unwrap_or_default();
                    if (steps.peek().is_none() || !value.deref().is_object())
                        && let Some(class) = object
                            .class
                            .as_any()
                            .downcast_ref::<crate::classes::Class>()
                        && let Some(property) = class.default_keyed(&key, |_| true)
                    {
                        if property.is_readonly || property.set_visibility.is_some() {
                            let access =
                                self.check_set_visibility(property, PropertyChange::Indirect);
                            // A detached alias can change the object without replacing the slot.
                            if value.deref().is_object()
                                && (property.is_readonly || access.is_err())
                            {
                                return Ok(Value::Reference(Shared::new(RefCell::new(
                                    value.deref().clone(),
                                ))));
                            }
                            if !property.is_readonly {
                                access?;
                            }
                        }
                        if steps.peek().is_none()
                            && uninitialized
                            && !property.is_readonly
                            && property.ty.as_ref().is_some_and(|ty| {
                                !ty.mask.intersects(phera_bytecode::TypeMask::NULL)
                            })
                        {
                            return Err(crate::typed_references::uninitialized_reference_error(
                                property,
                            ));
                        }
                    }
                    value
                }
                _ => Value::Null,
            };
        }
        drop(steps);
        if matches!(raw, Value::Reference(_)) {
            if let Some((class, name)) = crate::static_places::static_base(place.base()?)
                && place.steps()?.next().is_none()
            {
                self.acquire_static_property_reference(class, name)?;
            }
            return Ok(raw);
        }
        let reference = Value::Reference(Shared::new(RefCell::new(raw)));
        if keys.iter().next().is_none() {
            self.write_place(place, reference.clone(), Binding::ByReference)?;
        } else {
            let current = self.read_root(register, Missing::Silent);
            let mut pending = reference.clone();
            if !self.validate_property_mutation(current, &keys, &mut pending, Mutation::Bind)? {
                self.write_resolved_place(place, register, keys, pending, Binding::ByReference)?;
            }
        }
        Ok(reference)
    }

    /// Remove the slot itself without assigning null through an existing alias.
    pub(crate) fn unset_place(&mut self, place: &AccessPath) -> Result<(), NativeError> {
        if let Some((class, name)) = crate::static_places::static_base(place.base()?)
            && place.steps()?.next().is_none()
        {
            let (class, name) = self.static_property_names(class, name)?;
            let class = self
                .classes
                .get(&class)
                .ok_or_else(|| Self::class_miss(&class, "Class"))?;
            return Err(NativeError::error(format!(
                "Attempt to unset static property {}::${name}",
                class.display_name()
            )));
        }
        let creation = crate::static_places::unset_root(place.base()?);
        let Some(register) = self.base_register(place, creation, Missing::Silent)? else {
            return Ok(());
        };
        if let Some((class, name)) = crate::static_places::static_base(place.base()?) {
            self.validate_static_mutation(class, name, &mut Value::Null, PropertyChange::Indirect)?;
        }
        if place.steps()?.next().is_none() {
            if let PathBase::GlobalNamed { name, .. } = place.base()? {
                let name = self.get(name).deref().clone();
                if let Some(name) = name.str_ref() {
                    self.remove_global(&name.to_string_lossy());
                }
            }
            self.clear_local(register)?;
            return Ok(());
        }
        let mut current = self.read_unset_root(place, register)?;
        let mut keys = crate::inline_stack::InlineStack::new();
        let mut steps = place.steps()?.peekable();
        while let Some(step) = steps.next() {
            let Step::Index(index) = step else {
                return Err(internal_error!("unset dimension path"));
            };
            let key = match self.unset_index_key(&current, index, steps.peek().copied()) {
                Ok(Some(key)) => key,
                ended => {
                    drop(current);
                    self.separate_walked_place(register, &keys);
                    return ended.map(|_| ());
                }
            };
            current = stored_element(&current, &key);
            keys.push(PathKey::Index(Some(key)));
        }
        self.unset_resolved_place(register, &keys)
    }

    /// [`separate_walked`] for a path that starts at `register`.
    pub(crate) fn separate_walked_place(
        &mut self,
        register: phera_bytecode::Reg,
        keys: &crate::inline_stack::InlineStack<PathKey>,
    ) {
        if let Some(Some(root)) = self.current_slot_mut(register) {
            separate_walked(root, keys.iter());
        }
    }

    pub(crate) fn unset_resolved_place(
        &mut self,
        register: phera_bytecode::Reg,
        keys: &crate::inline_stack::InlineStack<PathKey>,
    ) -> Result<(), NativeError> {
        let current = self.read_root(register, Missing::Silent);
        if self.validate_property_mutation(current, keys, &mut Value::Null, Mutation::Unset)? {
            return Ok(());
        }
        let mut root = self
            .current_slot_mut(register)
            .and_then(Option::take)
            .unwrap_or_default();
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let result = update(
            &mut root,
            keys,
            Value::Null,
            Mutation::Unset,
            &mut diagnostics.buffer,
            &diagnostics.vm.property_references,
        );
        drop(diagnostics);
        if let Err(error) = result {
            self.set(register, root);
            return Err(error);
        }
        let updated = root;
        self.set(register, updated);
        Ok(())
    }
}

/// The element of an array as it is stored, a reference included.
pub(crate) fn stored_element(array: &Value, key: &ArrayKey) -> Value {
    match &*array.deref() {
        Value::Array(array) => array.get(key).cloned().unwrap_or_default(),
        _ => Value::Null,
    }
}
