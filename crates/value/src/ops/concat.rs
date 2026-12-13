//! Concatenation (`.`).

use crate::error::{Diagnostics, OpError};
use crate::integer_text::integer_digits;
use crate::value::Value;

/// `concat_function`: both sides through string conversion; arrays give
/// `"Array"` with a warning, objects without `__toString` throw (returned
/// here as an OpError).
///
/// An empty side gives the other side back without a copy; otherwise the
/// result is written once, inline when <= 14 bytes or into a `PhpString`.
pub fn concat(a: &Value, b: &Value, d: &mut dyn Diagnostics) -> Result<Value, OpError> {
    if let (Some(sa), Some(sb)) = (a.as_str_bytes(), b.as_str_bytes()) {
        return Ok(joined(a, sa, b, sb));
    }
    // An integer is written into the result, not into a string of its own.
    if let (Some(left), Value::Int(number)) = (a.as_str_bytes(), b) {
        if left.is_empty() {
            return crate::convert::to_string_value(b, d);
        }
        let (digits, at) = integer_digits(*number);
        return Ok(Value::concat_bytes(left, &digits[at..]));
    }
    if let (Value::Int(number), Some(right)) = (a, b.as_str_bytes()) {
        if right.is_empty() {
            return crate::convert::to_string_value(a, d);
        }
        let (digits, at) = integer_digits(*number);
        return Ok(Value::concat_bytes(&digits[at..], right));
    }
    let a_val = crate::convert::to_string_value(a, d)?;
    let b_val = crate::convert::to_string_value(b, d)?;
    let sa = a_val.as_str_bytes().expect("string value");
    let sb = b_val.as_str_bytes().expect("string value");
    Ok(joined(&a_val, sa, &b_val, sb))
}

/// The string values `a` (bytes `sa`) and `b` (bytes `sb`) joined.
#[inline]
fn joined(a: &Value, sa: &[u8], b: &Value, sb: &[u8]) -> Value {
    if sa.is_empty() {
        return b.clone();
    }
    if sb.is_empty() {
        return a.clone();
    }
    Value::concat_bytes(sa, sb)
}
