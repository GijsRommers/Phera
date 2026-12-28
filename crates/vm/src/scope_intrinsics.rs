//! Native scope intrinsics copy values while preserving the caller's variable names.

use phera_value::Shared;

use phera_extension_api::{NativeError, NativeResult};
use phera_value::{ArrayKey, PhpArray, Value};

use crate::Vm;

impl Vm {
    /// Copy defined locals and dynamic variables. As in PHP, a variable that
    /// shares its value with another stays a reference in the array.
    pub(crate) fn defined_variables(
        &mut self,
        mut arguments: Vec<Value>,
        dynamic: bool,
    ) -> NativeResult {
        if let Err(error) = self.prepare_call_with_trace("get_defined_vars", &[], &mut arguments) {
            self.failed_native = Some(crate::error_traces::NativeTrace::new(
                "get_defined_vars",
                &arguments,
            ));
            return Err(error);
        }
        if dynamic {
            self.failed_native = Some(crate::error_traces::NativeTrace::new(
                "get_defined_vars",
                &arguments,
            ));
            return Err(NativeError::error(
                "Cannot call get_defined_vars() dynamically",
            ));
        }
        let mut array = PhpArray::new();
        let global = self.in_global_scope();
        if global {
            for (name, value) in self.globals.iter() {
                array.insert(ArrayKey::str(&**name), value.deref().clone());
            }
        }
        if let Some(frame) = self.current() {
            for (name, register) in frame.named_registers() {
                if let Some(Some(value)) = frame
                    .slots(&self.registers)
                    .get(register.index())
                    .as_deref()
                {
                    // The global table holds the cell of a global as well.
                    let value = match value {
                        Value::Reference(cell) if !global && Shared::strong_count(cell) > 1 => {
                            value.clone()
                        }
                        value => value.deref().clone(),
                    };
                    array.insert(ArrayKey::str(name.as_str()), value);
                }
            }
        }
        for value in array.values() {
            if let Value::Reference(cell) = value {
                self.state.track_cycle_reference(cell);
            }
        }
        Ok(Value::Array(Shared::new(array)))
    }

    /// Walk compact names iteratively so nested arrays do not consume the Rust stack.
    pub(crate) fn compact_variables(
        &mut self,
        arguments: Vec<Value>,
        dynamic: bool,
    ) -> NativeResult {
        if arguments.is_empty() {
            self.failed_native = Some(crate::error_traces::NativeTrace::new("compact", &arguments));
            return Err(NativeError::argument_count_error(
                "compact() expects at least 1 argument, 0 given",
            ));
        }
        if dynamic {
            self.failed_native = Some(crate::error_traces::NativeTrace::new("compact", &arguments));
            return Err(NativeError::error("Cannot call compact() dynamically"));
        }
        let global = self.in_global_scope();
        let mut array = PhpArray::with_capacity_for_key(arguments.len(), arguments.first());
        for (position, argument) in (1_usize..).zip(arguments) {
            match argument {
                Value::InternedStr(_) | Value::String(_) => {
                    self.compact_name(argument, global, &mut array);
                }
                argument => self.compact_nested(position, argument, global, &mut array)?,
            }
        }
        Ok(Value::Array(Shared::new(array)))
    }

    /// Adds the variable that the string `name` names to `array`.
    fn compact_name(&mut self, name: Value, global: bool, array: &mut PhpArray) {
        let text = name.str_ref().expect("checked string").to_string_lossy();
        let found = if text == "this" {
            let Some(this) = self.current().and_then(|frame| frame.this()) else {
                return;
            };
            Some(Value::Object(this.clone()))
        } else if global {
            self.request_global_value(&text)
                .map(|value| value.deref().clone())
        } else {
            self.current().and_then(|frame| {
                let register = frame.named_register(&text)?;
                let slots = frame.slots(&self.registers);
                let value = slots.get(register.index())?;
                Some(value.as_ref().as_ref()?.deref().clone())
            })
        };
        let Some(found) = found else {
            self.warn(format!("compact(): Undefined variable ${text}"));
            return;
        };
        let key = match name {
            Value::InternedStr(name) => ArrayKey::Interned(name),
            Value::String(name) => ArrayKey::String(name),
            _ => unreachable!("checked string"),
        };
        array.insert(key, found);
    }

    /// Adds the variables named in the arrays inside `value`, the argument
    /// at `position`.
    fn compact_nested(
        &mut self,
        position: usize,
        value: Value,
        global: bool,
        array: &mut PhpArray,
    ) -> Result<(), NativeError> {
        // What is left to read: a value, or the end of the innermost array
        // in `open`.
        let mut names = vec![Some(value)];
        let mut open: Vec<Shared<PhpArray>> = Vec::new();
        while let Some(value) = names.pop() {
            let Some(value) = value else {
                open.pop();
                continue;
            };
            let value = match value {
                Value::Reference(shared) => shared.borrow().clone(),
                value => value,
            };
            match value {
                Value::Array(values) => {
                    if open.iter().any(|outer| Shared::ptr_eq(outer, &values)) {
                        return Err(NativeError::error("Recursion detected"));
                    }
                    names.push(None);
                    let start = names.len();
                    names.extend(values.values().cloned().map(Some));
                    names[start..].reverse();
                    open.push(values);
                }
                Value::InternedStr(_) | Value::String(_) => {
                    self.compact_name(value, global, array);
                }
                other => self.warn(format!(
                    "compact(): Argument #{position} must be string or array of strings, {} given",
                    other.value_name()
                )),
            }
        }
        Ok(())
    }
}
