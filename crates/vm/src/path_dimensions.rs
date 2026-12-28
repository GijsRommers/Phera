//! Indexed property paths validate the container before converting an offset.
//! `$object->items[1.5]++` converts the key once for both the read and the write.

use phera_bytecode::{Reg, Step};
use phera_extension_api::{NativeError, NativeResult};
use phera_value::Flag;
use phera_value::{ArrayKey, Diagnostics, Value};

use crate::{
    Vm,
    access_mode::{Missing, Mutation},
    path_update::PropertyWrite,
    places::display_key,
    property_set_visibility::PropertyChange,
};

impl Vm {
    pub(crate) fn path_index_key(&mut self, register: Reg) -> Result<ArrayKey, NativeError> {
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        Ok(ArrayKey::from_value_diag(
            &diagnostics.vm.operand(register),
            &mut diagnostics.buffer,
        )?)
    }

    /// String offsets cast bool, null and float keys with PHP's
    /// `String offset cast occurred` warning on a plain read, silently for
    /// `??`, and with the array-key float diagnostics for isset/empty.
    /// Array, object and resource keys are a TypeError on a read but simply
    /// absent for isset/empty.
    pub(crate) fn path_string_index_key(
        &mut self,
        register: Reg,
        missing: Missing,
    ) -> Result<ArrayKey, NativeError> {
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let value = diagnostics.vm.operand(register);
        let key = match &*value.deref() {
            Value::Int(i) => ArrayKey::Int(*i),
            Value::Boolean(b) => {
                if missing == Missing::Warn {
                    diagnostics
                        .buffer
                        .warning("String offset cast occurred".to_string());
                }
                ArrayKey::Int(b.get() as i64)
            }
            Value::Null => {
                if missing == Missing::Warn {
                    diagnostics
                        .buffer
                        .warning("String offset cast occurred".to_string());
                }
                ArrayKey::Int(0)
            }
            Value::Double(f) => {
                if missing == Missing::Isset {
                    // isset/empty warn of a float that is no integer at all,
                    // and then of every one that loses precision.
                    let index = phera_value::float_to_int_cast(f.get(), &mut diagnostics.buffer);
                    if index as f64 != f.get() {
                        diagnostics.buffer.deprecated(format!(
                            "Implicit conversion from float {} to int loses precision",
                            phera_value::float_repr(f.get())
                        ));
                    }
                    ArrayKey::Int(index)
                } else {
                    if missing == Missing::Warn {
                        diagnostics
                            .buffer
                            .warning("String offset cast occurred".to_string());
                    }
                    // A plain read and `??` cast like `(int)` but without the
                    // "not representable" warning: NAN/INF give 0, out-of-range
                    // wraps modulo 2^64.
                    let mut silent = phera_value::NoDiagnostics;
                    ArrayKey::Int(phera_value::float_to_int_cast(f.get(), &mut silent))
                }
            }
            Value::InternedStr(s) => {
                string_position(s.to_array_key(), missing, &mut diagnostics.buffer)
            }
            Value::String(s) => string_position(
                ArrayKey::from_string(s.clone()),
                missing,
                &mut diagnostics.buffer,
            ),
            Value::Array(_) => {
                if missing == Missing::Isset {
                    return Ok(ArrayKey::Int(i64::MIN));
                }
                return Err(NativeError::type_error(
                    "Cannot access offset of type array on string",
                ));
            }
            Value::Object(o) => {
                if missing == Missing::Isset {
                    return Ok(ArrayKey::Int(i64::MIN));
                }
                return Err(NativeError::type_error(format!(
                    "Cannot access offset of type {} on string",
                    o.class.display_name()
                )));
            }
            Value::Resource(_) => {
                if missing == Missing::Isset {
                    return Ok(ArrayKey::Int(i64::MIN));
                }
                return Err(NativeError::type_error(
                    "Cannot access offset of type resource on string",
                ));
            }
            Value::Reference(_) => unreachable!("deref returns non-reference values"),
        };
        Ok(key)
    }

    pub(crate) fn read_index_key(
        &mut self,
        register: Reg,
        missing: Missing,
    ) -> Result<ArrayKey, NativeError> {
        self.path_index_key(register).map_err(|error| {
            if missing == Missing::Isset {
                let kind = self.operand(register).type_name();
                NativeError::type_error(format!(
                    "Cannot access offset of type {kind} in isset or empty"
                ))
            } else {
                error
            }
        })
    }

    /// PHP validates the container before converting a write's offset.
    pub(crate) fn write_index_key(
        &mut self,
        current: &Value,
        index: Reg,
    ) -> Result<ArrayKey, NativeError> {
        self.check_write_container(current)?;
        if matches!(current, Value::InternedStr(_) | Value::String(_)) {
            self.path_string_index_key(index, Missing::Warn)
        } else {
            self.path_index_key(index)
        }
    }

    /// The check of a level a write indexes, before its offset is converted:
    /// `false` becomes an array with PHP's deprecation, a scalar or an object
    /// without `ArrayAccess` cannot be indexed.
    pub(crate) fn check_write_container(&mut self, current: &Value) -> Result<(), NativeError> {
        match current {
            Value::Array(_) | Value::Null | Value::InternedStr(_) | Value::String(_) => {}
            Value::Boolean(Flag::False) => self.diagnostic(
                "Deprecated",
                "Automatic conversion of false to array is deprecated".into(),
            ),
            Value::Object(object) => {
                return Err(NativeError::error(format!(
                    "Cannot use object of type {} as array",
                    object.class.display_name()
                )));
            }
            _ => return Err(NativeError::error("Cannot use a scalar value as an array")),
        }
        Ok(())
    }

    /// `$list[] .= "x"` reads the element it is about to append as null.
    pub(crate) fn check_append_update(&mut self, current: &Value) -> Result<(), NativeError> {
        if matches!(current, Value::InternedStr(_) | Value::String(_)) {
            return Err(NativeError::error("[] operator not supported for strings"));
        }
        self.check_write_container(current)
    }

    /// The keys of a write to a path of `[...]` steps, converted level by
    /// level as PHP does: each level is checked first
    /// ([`Vm::check_write_container`]), then its offset converted, so a
    /// `false` level is reported before its key's own diagnostics.
    pub(crate) fn write_keys_of(
        &mut self,
        place: &crate::AccessPath,
        register: Reg,
        source: Option<Reg>,
    ) -> Result<crate::inline_stack::InlineStack<crate::path_update::PathKey>, NativeError> {
        use crate::path_update::PathKey;
        let mut current = self.read_root(register, Missing::Silent);
        let mut keys = crate::inline_stack::InlineStack::new();
        let mut steps = place.steps()?.peekable();
        while let Some(step) = steps.next() {
            // An object refuses the value only when it gets it.
            if current.is_object()
                && steps.peek().is_none()
                && let Some(source) = source
            {
                self.read_local(source);
            }
            match step {
                phera_bytecode::Step::Index(index) => {
                    let key = match self.write_index_key(&current, index) {
                        Ok(key) => key,
                        Err(refused) => {
                            drop(current);
                            self.separate_walked_place(register, &keys);
                            return Err(refused);
                        }
                    };
                    current = match &current {
                        Value::Array(array) => array
                            .get(&key)
                            .map(|value| value.deref().clone())
                            .unwrap_or_default(),
                        _ => Value::Null,
                    };
                    keys.push(PathKey::Index(Some(key)));
                }
                phera_bytecode::Step::Append => {
                    self.check_write_container(&current)?;
                    current = Value::Null;
                    keys.push(PathKey::Index(None));
                }
                _ => return Err(internal_error!("index path")),
            }
        }
        Ok(keys)
    }

    /// During read-modify-write, a missing parent dimension becomes an array.
    /// `next` is the step after this one, and `write` what follows the last.
    pub(crate) fn read_writable_index(
        &mut self,
        current: Value,
        key: &ArrayKey,
        next: Option<Step>,
        write: PropertyWrite,
    ) -> NativeResult {
        if let (Value::InternedStr(_) | Value::String(_), ArrayKey::Int(_)) = (&current, key) {
            return Err(match (next, write) {
                (Some(step), _) => crate::path_update::string_offset_parent(matches!(
                    step,
                    Step::Property(_) | Step::DynamicProperty(_)
                )),
                (None, PropertyWrite::Increment) => {
                    NativeError::error("Cannot increment/decrement string offsets")
                }
                (None, _) => {
                    NativeError::error("Cannot use assign-op operators with string offsets")
                }
            });
        }
        if matches!(current, Value::Null | Value::Boolean(Flag::False)) {
            self.warn(format!("Undefined array key {}", display_key(key)));
            return Ok(Value::Null);
        }
        self.read_path_index(current, key, Missing::Warn)
    }

    /// The key `unset()` removes or walks through in `current`, the element
    /// as it is stored; None when there is nothing to remove. Unset accepts a
    /// null key without the diagnostic used by reads and writes.
    pub(crate) fn unset_index_key(
        &mut self,
        current: &Value,
        register: Reg,
        next: Option<Step>,
    ) -> Result<Option<ArrayKey>, NativeError> {
        match &*current.deref() {
            Value::Array(_) => {}
            Value::Null => return Ok(None),
            Value::Boolean(Flag::False) => {
                // PHP reports `unset($x['a']['b'])` for a `false` in `$x`,
                // but not for one behind a reference.
                if next.is_none() || !current.is_reference() {
                    self.diagnostic(
                        "Deprecated",
                        "Automatic conversion of false to array is deprecated".into(),
                    );
                }
                return Ok(None);
            }
            Value::InternedStr(_) | Value::String(_) => {
                let parent = match next {
                    Some(step) => match self.path_string_index_key(register, Missing::Warn)? {
                        ArrayKey::Int(_) => {
                            Some(matches!(step, Step::Property(_) | Step::DynamicProperty(_)))
                        }
                        _ => None,
                    },
                    None => None,
                };
                return Err(match parent {
                    Some(property) => crate::path_update::string_offset_parent(property),
                    None => NativeError::error("Cannot unset string offsets"),
                });
            }
            Value::Object(object) => {
                return Err(NativeError::error(format!(
                    "Cannot use object of type {} as array",
                    object.class.display_name()
                )));
            }
            _ => {
                return Err(NativeError::error(
                    "Cannot unset offset in a non-array variable",
                ));
            }
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let key = diagnostics.vm.operand(register);
        if key.is_null() {
            Ok(Some(ArrayKey::str("")))
        } else {
            ArrayKey::from_value_diag(&key, &mut diagnostics.buffer)
                .map(Some)
                .map_err(|_| {
                    NativeError::type_error(format!(
                        "Cannot unset offset of type {} on array",
                        key.type_name()
                    ))
                })
        }
    }

    /// A writable dimension first acquires its property slot, then converts its key.
    pub(crate) fn prepare_property_dimension(
        &mut self,
        object: &phera_value::Object,
        key: &phera_value::ArrayKey,
        mutation: Mutation,
    ) -> Result<Value, NativeError> {
        let class = self
            .classes
            .for_object(object)
            .ok_or_else(|| internal_error!("property class"))?;
        let stored = crate::property_storage::read(object, key);
        let property = class.default_keyed(key, |_| true);
        if let Some(property) = property.filter(|property| property.is_readonly)
            && !stored.as_ref().is_some_and(Value::is_object)
        {
            self.check_readonly_property_write(object, property, true, mutation)?;
        }
        if let Some(property) =
            property.filter(|property| !property.is_readonly && property.set_visibility.is_some())
            && stored
                .as_ref()
                .map_or(mutation != Mutation::Unset, |value| {
                    !value.deref().is_object()
                })
        {
            self.check_set_visibility(property, PropertyChange::Indirect)?;
        }
        let name = crate::path_update::property_name(key);
        if let Some(property) = property
            && mutation != Mutation::Unset
            && stored.as_ref().is_none_or(|value| {
                matches!(&*value.deref(), Value::Null | Value::Boolean(Flag::False))
            })
        {
            check_property_array_promotion(property)?;
        }
        if let Some(value) = stored {
            return Ok(value);
        }
        if property.is_some() {
            if mutation == Mutation::Unset && property.is_some_and(|property| property.ty.is_some())
            {
                return Ok(Value::Null);
            }
        } else {
            self.notice_static_instance_access(&class, &name);
            self.announce_dynamic_property(&class, object, &name)?;
        }
        let value = if mutation == Mutation::Unset {
            Value::Null
        } else {
            Value::from(phera_value::PhpArray::new())
        };
        crate::property_storage::write(object, key.clone(), value.clone());
        Ok(value)
    }

    /// A write is about to create a property its class does not declare.
    pub(crate) fn announce_dynamic_property(
        &mut self,
        class: &crate::classes::Class,
        object: &phera_value::Object,
        name: &str,
    ) -> Result<(), NativeError> {
        if class.is_readonly
            || class.kind == phera_bytecode::ClassKind::Enum
            || class.origin == crate::classes::class::ClassOrigin::Closure
            || crate::generators::generator_object(object)
        {
            return Err(NativeError::error(format!(
                "Cannot create dynamic property {}::${name}",
                phera_value::class_display_name(&class.name)
            )));
        }
        if !class.allows_dynamic_properties {
            self.diagnostic(
                "Deprecated",
                format!(
                    "Creation of dynamic property {}::${name} is deprecated",
                    phera_value::class_display_name(&class.name)
                ),
            );
        }
        Ok(())
    }

    /// `$object->count++` of a property that is not there. PHP creates it as
    /// null, and only then warns that it was undefined.
    #[cold]
    pub(crate) fn create_updated_property(
        &mut self,
        object: &phera_value::Object,
        class: &crate::classes::Class,
        key: &ArrayKey,
        name: &str,
    ) -> NativeResult {
        self.notice_static_instance_access(class, name);
        if class.default_keyed(key, |_| true).is_none() {
            self.announce_dynamic_property(class, object, name)?;
        }
        crate::property_storage::write(object, key.clone(), Value::Null);
        self.warn(format!(
            "Undefined property: {}::${name}",
            object.class.display_name()
        ));
        Ok(Value::Null)
    }

    pub(crate) fn read_path_index(
        &mut self,
        value: Value,
        key: &ArrayKey,
        missing: Missing,
    ) -> NativeResult {
        let value = match value {
            Value::Array(array) => {
                if let Some(value) = array.get(key) {
                    value.deref().clone()
                } else {
                    if missing == Missing::Warn {
                        self.warn(format!(
                            "Undefined array key {}",
                            crate::places::display_key(key)
                        ));
                    }
                    Value::Null
                }
            }
            Value::InternedStr(string) => {
                self.read_string_offset(string.as_bytes(), key.clone(), missing)?
            }
            Value::String(string) => {
                self.read_string_offset(string.as_bytes(), key.clone(), missing)?
            }
            other => return self.read_nonarray_offset(other, missing),
        };
        Ok(value)
    }

    /// Scalar or absent containers have no offset to convert.
    pub(crate) fn read_nonarray_offset(&mut self, value: Value, missing: Missing) -> NativeResult {
        if let Value::Object(object) = value {
            return Err(NativeError::error(format!(
                "Cannot use object of type {} as array",
                object.class.display_name()
            )));
        }
        if missing == Missing::Warn {
            self.warn(format!(
                "Trying to access array offset on {}",
                value.value_name()
            ));
        }
        Ok(Value::Null)
    }
}

/// `$string["1"]` and `$string[" 1"]` are byte 1, and so is `$string["1x"]`
/// with a warning, except to isset and empty. Any other string names no byte.
fn string_position(key: ArrayKey, missing: Missing, diagnostics: &mut dyn Diagnostics) -> ArrayKey {
    let Some(bytes) = key.as_str_bytes() else {
        return key;
    };
    let parsed = phera_value::parse_numeric(bytes);
    let Some(phera_value::NumVal::Int(index)) = parsed.value else {
        return key;
    };
    if !parsed.exact {
        if missing == Missing::Isset {
            return key;
        }
        diagnostics.warning(format!(
            "Illegal string offset \"{}\"",
            String::from_utf8_lossy(bytes)
        ));
    }
    ArrayKey::Int(index)
}

pub(crate) fn accepts_promoted_array(ty: &phera_bytecode::Type) -> bool {
    ty.mask
        .intersects(phera_bytecode::TypeMask::ARRAY.union(phera_bytecode::TypeMask::ITERABLE))
}

pub(crate) fn check_property_array_promotion(
    property: &crate::classes::class::PropertyDefault,
) -> Result<(), NativeError> {
    if let Some(ty) = &property.ty
        && !accepts_promoted_array(ty)
    {
        return Err(NativeError::type_error(format!(
            "Cannot auto-initialize an array inside property {}::${} of type {}",
            phera_value::class_display_name(&property.declaring),
            property.name,
            crate::types::php_type_display(ty)
        )));
    }
    Ok(())
}
