//! `$result->num_rows` and other properties reflect the current row cursor.

use phera_extension_api::{
    Context, NativeError, NativePropertyAccess, NativePropertyMutation, NativePropertyRead, Object,
    Value,
};

use super::{closed, handle};

pub static ACCESS: NativePropertyAccess = NativePropertyAccess::new(read, mutate);

fn read(
    _: &mut dyn Context,
    object: &Object,
    name: &str,
    how: NativePropertyRead,
) -> Result<Option<Value>, NativeError> {
    if !matches!(
        name,
        "current_field" | "field_count" | "lengths" | "num_rows" | "type"
    ) {
        return Ok(None);
    }
    if matches!(how, NativePropertyRead::Exists) {
        return Ok(Some(Value::Bool(true)));
    }
    let handle = handle(object).ok();
    let state = handle.as_ref().map(|handle| handle.borrow());
    let Some(results) = state.as_ref().and_then(|state| state.as_ref()) else {
        return match how {
            NativePropertyRead::Isset | NativePropertyRead::Quiet => Ok(Some(Value::Null)),
            _ if matches!(name, "lengths" | "type") => {
                Err(NativeError::error("Property access is not allowed yet"))
            }
            _ => Err(closed()),
        };
    };
    Ok(Some(match name {
        "current_field" => Value::Int(results.field as i64),
        "field_count" => Value::Int(results.rows.columns.len() as i64),
        "lengths" => results.lengths(),
        "num_rows" => results.num_rows(),
        _ => Value::Int(i64::from(results.unbuffered)),
    }))
}

fn mutate(
    _: &mut dyn Context,
    _: &Object,
    name: &str,
    how: NativePropertyMutation<'_>,
) -> Result<bool, NativeError> {
    if matches!(
        name,
        "current_field" | "field_count" | "lengths" | "num_rows" | "type"
    ) {
        if matches!(how, NativePropertyMutation::Unset) {
            return Ok(true);
        }
        return Err(NativeError::error(format!(
            "Cannot write read-only property mysqli_result::${name}"
        )));
    }
    Ok(false)
}
