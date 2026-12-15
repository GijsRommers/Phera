//! Normal array count and the type predicate on a dereferenced operand.
use phera_extension_api::{PhpArray, Value};
pub fn count(array: &PhpArray) -> i64 {
    array.len() as i64
}

pub fn is_array(value: &Value) -> bool {
    matches!(value, Value::Array(_))
}
