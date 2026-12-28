//! What stays behind when the operator of `$place += $value` throws.
//!
//! PHP makes the place before it calculates. A place with a type is given
//! the result that never came, converted to the type.
//!
//! ```php
//! class Count { public int $number = 3; }
//! $count = new Count;
//! try { $count->number += []; } catch (TypeError) { } // it is 0 now
//! try { $list['key'] += []; } catch (TypeError) { }   // ['key' => null]
//! ```

use phera_value::Shared;
use std::{cell::RefCell, rc::Rc};

use phera_bytecode::{BinaryOp, Reg, Type, TypeMask};
use phera_extension_api::NativeError;
use phera_value::{Object, Value};

use crate::access_mode::{Binding, Mutation};
use crate::classes::class::PropertyDefault;
use crate::inline_stack::InlineStack;
use crate::magic_places::UpdateTarget;
use crate::path_update::{PathKey, property_name};
use crate::property_set_visibility::PropertyChange;
use crate::typed_references::{conflicting_reference_types, reference_type_error};
use crate::{AccessPath, Vm};

/// A missing result as a value of the type, when there is one: PHP tries
/// `int` and `float`, and no other type takes it.
fn missing_result(ty: &Type) -> Option<Value> {
    if ty.mask.intersects(TypeMask::INT) {
        Some(Value::Int(0))
    } else if ty.mask.intersects(TypeMask::FLOAT) {
        Some(Value::from(0.0))
    } else {
        None
    }
}

/// `$text .= $value` appends to the string itself, so nothing is stored.
fn appends(operator: BinaryOp, left: &Value) -> bool {
    operator == BinaryOp::Concat && left.deref().str_ref().is_some()
}

/// The value stored at `keys` inside `root`, as the slot has it.
fn stored_at(root: &Value, keys: &InlineStack<PathKey>) -> Option<Value> {
    let mut found = root.clone();
    for key in keys.iter() {
        let next = match (&*found.deref(), key) {
            (Value::Object(object), PathKey::Property(key)) => {
                crate::property_storage::read(object, key)?
            }
            (Value::Array(array), PathKey::Index(Some(key))) => array.get(key)?.clone(),
            _ => return None,
        };
        found = next;
    }
    Some(found)
}

impl Vm {
    fn converts_scalars(&self) -> bool {
        self.current()
            .is_none_or(|frame| !frame.function().strict_types)
    }

    /// `$object->list['key'] += $value`, whose operator threw `error`.
    /// Returns the error to throw.
    #[cold]
    #[inline(never)]
    pub(crate) async fn failed_place_update(
        &mut self,
        place: &AccessPath,
        target: Option<UpdateTarget>,
        operator: BinaryOp,
        error: NativeError,
    ) -> NativeError {
        match target {
            Some(UpdateTarget::Property { object, key }) => {
                self.failed_property_update(&object, &property_name(&key), operator, error)
            }
            Some(UpdateTarget::Resolved { register, keys }) => {
                self.failed_indexed_update(place, Some(register), *keys, operator, error)
            }
            Some(UpdateTarget::Indirect { root, keys }) => match stored_at(&root, &keys) {
                Some(stored) => self.failed_element_update(&stored, operator, error),
                None => {
                    let made = self
                        .write_detached_place(root, &keys, Value::Null, Mutation::Assign)
                        .await;
                    made.err().unwrap_or(error)
                }
            },
            Some(UpdateTarget::Dimension(..)) | None => error,
        }
    }

    /// The same for a place without properties.
    #[cold]
    #[inline(never)]
    pub(crate) fn failed_indexed_update(
        &mut self,
        place: &AccessPath,
        register: Option<Reg>,
        keys: InlineStack<PathKey>,
        operator: BinaryOp,
        error: NativeError,
    ) -> NativeError {
        let root = register.map(|register| self.raw_local(register));
        if keys.is_empty() {
            let Some(root) = root else {
                return error;
            };
            return match self.static_property_type(place) {
                Some(ty) if self.held_by_type(&root).is_none() => {
                    if !appends(operator, &root)
                        && self.converts_scalars()
                        && let Some(value) = missing_result(&ty)
                        && let Err(refused) = self.write_place(place, value, Binding::ByValue)
                    {
                        return refused;
                    }
                    error
                }
                _ => self.failed_element_update(&root, operator, error),
            };
        }
        match root.and_then(|root| stored_at(&root, &keys)) {
            Some(stored) => self.failed_element_update(&stored, operator, error),
            None => {
                let made = self.finish_indexed_update(place, register, keys, Value::Null);
                made.err().unwrap_or(error)
            }
        }
    }

    /// The same for a variable or an element that is there: only a reference
    /// to a typed property has a type.
    #[cold]
    pub(crate) fn failed_element_update(
        &mut self,
        stored: &Value,
        operator: BinaryOp,
        error: NativeError,
    ) -> NativeError {
        match stored {
            Value::Reference(cell) if !appends(operator, stored) => {
                self.failed_reference_update(cell, error)
            }
            _ => error,
        }
    }

    fn failed_property_update(
        &mut self,
        object: &Shared<Object>,
        name: &str,
        operator: BinaryOp,
        error: NativeError,
    ) -> NativeError {
        let (Some(stored), Some(slot)) = self.property_slot(object, name) else {
            return error;
        };
        let Some(property) = self.classes.for_object(object).and_then(|class| {
            class
                .default_keyed(&slot, |property| property.ty.is_some())
                .cloned()
        }) else {
            return self.failed_element_update(&stored, operator, error);
        };
        // PHP calculates with a copy where code may not hold the property.
        if property.is_readonly
            || property.hooks.is_some()
            || self
                .check_set_visibility(&property, PropertyChange::Direct)
                .is_err()
            || appends(operator, &stored)
        {
            return error;
        }
        if let Value::Reference(cell) = &stored {
            return self.failed_reference_update(cell, error);
        }
        if self.converts_scalars()
            && let Some(value) = property.ty.as_ref().and_then(missing_result)
        {
            crate::property_storage::write(object, slot, value);
        }
        error
    }

    /// Every property that holds the reference has to take the value.
    fn failed_reference_update(
        &mut self,
        cell: &Shared<RefCell<Value>>,
        error: NativeError,
    ) -> NativeError {
        let holders: Vec<Rc<PropertyDefault>> = {
            let index = self.property_references.borrow();
            match index.constraints.get(&(Shared::as_ptr(cell) as usize)) {
                Some(holders) => holders.values().cloned().collect(),
                None => return error,
            }
        };
        let converts = self.converts_scalars();
        let mut result: Option<(&PropertyDefault, Value)> = None;
        for property in &holders {
            let Some(ty) = &property.ty else {
                continue;
            };
            let Some(value) = missing_result(ty).filter(|_| converts) else {
                return self.with_previous(reference_type_error("null", property), error);
            };
            match &result {
                Some((first, chosen))
                    if std::mem::discriminant(chosen) != std::mem::discriminant(&value) =>
                {
                    let conflict = conflicting_reference_types(&Value::Null, first, property);
                    return self.with_previous(conflict, error);
                }
                Some(_) => {}
                None => result = Some((property, value)),
            }
        }
        if let Some((_, value)) = result
            && let Ok(mut held) = cell.try_borrow_mut()
        {
            *held = value;
        }
        error
    }

    /// `$object->name++` on a value that cannot be counted: where code may
    /// not write the property, PHP says so after it has tried to count.
    #[cold]
    #[inline(never)]
    pub(crate) fn failed_increment(
        &mut self,
        target: Option<&UpdateTarget>,
        error: NativeError,
    ) -> NativeError {
        let Some(UpdateTarget::Property { object, key }) = target else {
            return error;
        };
        let (Some(_), Some(slot)) = self.property_slot(object, &property_name(key)) else {
            return error;
        };
        let Some(class) = self.classes.for_object(object) else {
            return error;
        };
        let Some(property) = class.default_keyed(&slot, |_| true) else {
            return error;
        };
        let written = if property.is_readonly {
            self.check_readonly_property_write(object, property, false, Mutation::Assign)
        } else {
            self.check_set_visibility(property, PropertyChange::Direct)
        };
        match written {
            Ok(()) => error,
            Err(refused) => self.with_previous(refused, error),
        }
    }

    /// The error for a result that the type of its place does not take.
    /// `$object->name .= 'x'` writes through the reference when the property
    /// is `held` by one, and PHP's message names the reference then.
    #[cold]
    #[inline(never)]
    pub(crate) fn refused_update(
        &mut self,
        held: &Shared<RefCell<Value>>,
        value: Value,
        error: NativeError,
    ) -> NativeError {
        match error {
            NativeError::Throw {
                class: "TypeError", ..
            } => match self.check_reference_assignment(held, value) {
                Err(refused) => refused,
                Ok(_) => error,
            },
            error => error,
        }
    }

    /// The result of `$object->name += 1` goes through the reference `held`
    /// when the property has one: what holds that reference converts it, each
    /// from the same value. One that they do not take stays as it is, for the
    /// write to refuse.
    pub(crate) fn convert_for_reference(
        &mut self,
        held: &Shared<RefCell<Value>>,
        value: &mut Value,
    ) {
        if let Ok(converted) = self.check_reference_assignment(held, value.clone()) {
            *value = converted;
        }
    }

    pub(crate) fn has_typed_references(&self) -> bool {
        !self.property_references.borrow().constraints.is_empty()
    }

    /// The reference in a slot, when a typed property holds it.
    pub(crate) fn held_by_type(&self, stored: &Value) -> Option<Shared<RefCell<Value>>> {
        let Value::Reference(cell) = stored else {
            return None;
        };
        let holders = self.property_references.borrow();
        holders
            .constraints
            .contains_key(&(Shared::as_ptr(cell) as usize))
            .then(|| cell.clone())
    }

    /// The type of `Name::$property`, for a place that is one.
    fn static_property_type(&mut self, place: &AccessPath) -> Option<Type> {
        let (class, name) = crate::static_places::static_base(place.base().ok()?)?;
        let (class, name) = self.static_property_names(class, name).ok()?;
        let class = self.classes.get(&class)?;
        class
            .static_properties
            .iter()
            .rev()
            .find(|property| property.name == name)?
            .ty
            .clone()
    }
}
