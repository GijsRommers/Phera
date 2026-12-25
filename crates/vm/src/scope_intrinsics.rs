//! Native scope intrinsics copy values while preserving the caller's variable names.

use std::rc::Rc;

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
                array.insert(ArrayKey::str(name.as_str()), value.deref().clone());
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
                        Value::Reference(cell) if !global && Rc::strong_count(cell) > 1 => {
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
        Ok(Value::Array(Rc::new(array)))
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
        // What is left to read: a value with the position of the argument it
        // came in, or the end of the innermost array in `open`.
        let mut names: Vec<_> = (1_usize..).zip(arguments.into_iter().map(Some)).collect();
        names.reverse();
        let mut open: Vec<Rc<PhpArray>> = Vec::new();
        let mut array = PhpArray::new();
        while let Some((position, value)) = names.pop() {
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
                    if open.iter().any(|outer| Rc::ptr_eq(outer, &values)) {
                        return Err(NativeError::error("Recursion detected"));
                    }
                    names.push((position, None));
                    let start = names.len();
                    names.extend(values.values().map(|value| (position, Some(value.clone()))));
                    names[start..].reverse();
                    open.push(values);
                }
                Value::InternedStr(_) | Value::String(_) => {
                    let s = value.str_ref().expect("checked string");
                    let name = s.to_string_lossy();
                    let found = if name == "this" {
                        let Some(this) = self.current().and_then(|frame| frame.this()) else {
                            continue;
                        };
                        Some(Value::Object(this.clone()))
                    } else if self.in_global_scope() {
                        self.request_global_value(&name)
                            .map(|value| value.deref().clone())
                    } else {
                        self.current()
                            .and_then(|frame| frame.named_register(&name))
                            .and_then(|register| self.read_defined_local(register))
                    };
                    if let Some(found) = found {
                        let key = match value {
                            Value::InternedStr(s) => ArrayKey::Interned(s),
                            Value::String(s) => ArrayKey::String(s),
                            _ => unreachable!(),
                        };
                        array.insert(key, found);
                    } else {
                        self.warn(format!("compact(): Undefined variable ${name}"));
                    }
                }
                other => self.warn(format!(
                    "compact(): Argument #{position} must be string or array of strings, {} given",
                    other.value_name()
                )),
            }
        }
        Ok(Value::Array(Rc::new(array)))
    }
}
