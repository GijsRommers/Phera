//! SQLite binds `PARAM_BOOL` floats as integers; PDO converts integer inputs while registering them.

use crate::parameters::{Binding, ParameterType};
use phera_extension_api::Flag;
use phera_extension_api::value::{to_int, to_php_string};
use phera_extension_api::{Context, NativeError, Value};
use phera_sqlite::{CellRef, Values};

/// Sets a parameter of `bindValue()` or `bindParam()`.
pub fn set(
    context: &mut dyn Context,
    values: &mut Values,
    index: usize,
    binding: &Binding,
) -> Result<(), NativeError> {
    let value = binding.value.deref();
    if value.is_null() || matches!(binding.kind, ParameterType::Null) {
        return put(values, index, CellRef::Null);
    }
    let converted = match binding.kind {
        ParameterType::Null => return put(values, index, CellRef::Null),
        ParameterType::Int | ParameterType::Bool => {
            let value = to_int(&value, context.diagnostics())?;
            put(values, index, CellRef::Integer(value))?;
            Value::Int(value)
        }
        ParameterType::String | ParameterType::Blob => {
            if let Some(text) = value.as_str_bytes() {
                return put(values, index, cell(text, binding.kind));
            }
            let text = to_php_string(&value, context.diagnostics())?;
            put(values, index, cell(text.as_bytes(), binding.kind))?;
            Value::String(text)
        }
    };
    drop(value);
    if let Value::Reference(reference) = &binding.value {
        *reference.borrow_mut() = converted;
    }
    Ok(())
}

fn cell(bytes: &[u8], kind: ParameterType) -> CellRef<'_> {
    match kind {
        ParameterType::Blob => CellRef::Blob(bytes),
        _ => CellRef::Text(bytes),
    }
}

/// Sets a parameter of `execute([...])`, which is text.
pub fn set_execute_value(
    context: &mut dyn Context,
    values: &mut Values,
    index: usize,
    value: &Value,
) -> Result<(), NativeError> {
    use phera_extension_api::value::{float_repr_with_precision, integer_digits};

    // Leave conversions with observable diagnostics (including NaN) and
    // object casts to the normal PHP path.
    let value = value.deref();
    let mut text = |bytes: &[u8]| put(values, index, CellRef::Text(bytes));
    match &*value {
        Value::Null => put(values, index, CellRef::Null),
        Value::String(value) => text(value.as_bytes()),
        Value::InternedStr(value) => text(value.as_bytes()),
        Value::Int(number) => {
            let (digits, start) = integer_digits(*number);
            text(&digits[start..])
        }
        Value::Double(number) if !number.get().is_nan() => text(
            float_repr_with_precision(number.get(), context.diagnostics().float_precision())
                .as_bytes(),
        ),
        Value::Boolean(Flag::True) => text(b"1"),
        Value::Boolean(Flag::False) => text(b""),
        _ => text(to_php_string(&value, context.diagnostics())?.as_bytes()),
    }
}

/// The caller checked the index.
fn put(values: &mut Values, index: usize, cell: CellRef<'_>) -> Result<(), NativeError> {
    values
        .set(index, cell)
        .map_err(|error| NativeError::error(error.message))
}
