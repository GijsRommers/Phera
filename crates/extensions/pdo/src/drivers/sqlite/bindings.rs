//! SQLite binds `PARAM_BOOL` floats as integers; PDO normalizes integer inputs first.

use crate::parameters::{Binding, ParameterType};
use phera_extension_api::Flag;
use phera_extension_api::value::{to_bool, to_int, to_php_string};
use phera_extension_api::{Context, NativeError, Value};
use phera_sqlite::Cell;

pub fn normalize(context: &mut dyn Context, binding: &mut Binding) -> Result<(), NativeError> {
    let value = binding.value.deref().clone();
    let normalized = match (binding.kind, &value) {
        (ParameterType::String, value) if !value.is_null() => {
            Value::String(to_php_string(value, context.diagnostics())?)
        }
        (ParameterType::Int, Value::Boolean(value)) => Value::Int(i64::from(value.get())),
        (ParameterType::Bool, Value::Int(_)) => Value::Bool(to_bool(&value)),
        _ => value,
    };
    if let Value::Reference(reference) = &binding.value {
        *reference.borrow_mut() = normalized;
    } else {
        binding.value = normalized;
    }
    Ok(())
}

pub fn read(context: &mut dyn Context, binding: &Binding) -> Result<Cell, NativeError> {
    let value = binding.value.deref().clone();
    if value.is_null() || matches!(binding.kind, ParameterType::Null) {
        return Ok(Cell::Null);
    }
    let (cell, converted) = match binding.kind {
        ParameterType::Null => return Ok(Cell::Null),
        ParameterType::Int | ParameterType::Bool => {
            let value = to_int(&value, context.diagnostics())?;
            (Cell::Integer(value), Value::Int(value))
        }
        ParameterType::String | ParameterType::Blob => {
            let value = to_php_string(&value, context.diagnostics())?;
            let bytes = value.as_bytes().to_vec();
            let cell = if matches!(binding.kind, ParameterType::Blob) {
                Cell::Blob(bytes)
            } else {
                Cell::Text(bytes)
            };
            (cell, Value::String(value))
        }
    };
    if let Value::Reference(reference) = &binding.value {
        *reference.borrow_mut() = converted;
    }
    Ok(cell)
}

/// Converts one positional `execute([...])` parameter directly into a SQLite
/// `Cell` without allocating a `HashMap` or `Binding` wrapper.
pub fn read_execute_value(context: &mut dyn Context, value: &Value) -> Result<Cell, NativeError> {
    use phera_extension_api::value::{float_repr_with_precision, integer_digits};

    // Positional execute parameters use PARAM_STR. Format scalars directly
    // into the bytes sent to SQLite. Leave conversions with observable
    // diagnostics (including NaN) and object casts to the normal PHP path.
    let value = value.deref();
    let bytes = match &*value {
        Value::Null => return Ok(Cell::Null),
        Value::String(text) => text.as_bytes().to_vec(),
        Value::InternedStr(text) => text.as_bytes().to_vec(),
        Value::Int(number) => {
            let (digits, start) = integer_digits(*number);
            digits[start..].to_vec()
        }
        Value::Double(number) if !number.get().is_nan() => {
            float_repr_with_precision(number.get(), context.diagnostics().float_precision())
                .into_bytes()
        }
        Value::Boolean(Flag::True) => vec![b'1'],
        Value::Boolean(Flag::False) => Vec::new(),
        _ => to_php_string(&value, context.diagnostics())?.into_bytes(),
    };
    Ok(Cell::Text(bytes))
}
