//! Concatenation (`.`).

use crate::error::{Diagnostics, OpError};
use crate::integer_text::integer_digits;
use crate::string::PhpString;
use crate::value::Value;

/// `concat_function`: both sides through string conversion; arrays give
/// `"Array"` with a warning, objects without `__toString` throw (returned
/// here as an OpError).
///
/// An empty side gives the other side back without a copy; otherwise the
/// result is written once, into a string sized for both sides.
pub fn concat(a: &Value, b: &Value, d: &mut dyn Diagnostics) -> Result<Value, OpError> {
    if let (Some(sa), Some(sb)) = (a.as_str_bytes(), b.as_str_bytes()) {
        if sa.is_empty() {
            return Ok(b.duplicate());
        }
        if sb.is_empty() {
            return Ok(a.duplicate());
        }
        return Ok(Value::String(PhpString::concat(sa, sb)));
    }
    // An integer is written into the result, not into a string of its own.
    if let (Some(left), Value::Int(number)) = (a.as_str_bytes(), b) {
        if left.is_empty() {
            return crate::convert::to_string_value(b, d);
        }
        let (digits, at) = integer_digits(*number);
        return Ok(Value::String(PhpString::concat(left, &digits[at..])));
    }
    if let (Value::Int(number), Some(right)) = (a, b.as_str_bytes()) {
        if right.is_empty() {
            return crate::convert::to_string_value(a, d);
        }
        let (digits, at) = integer_digits(*number);
        return Ok(Value::String(PhpString::concat(&digits[at..], right)));
    }
    if let (Value::Int(left), Value::Int(right)) = (a, b) {
        let (left, start) = integer_digits(*left);
        let (right, offset) = integer_digits(*right);
        return Ok(Value::String(PhpString::concat(
            &left[start..],
            &right[offset..],
        )));
    }
    concat_converted(a, b, d)
}

/// Convert both operands in order, even when the first is empty. The
/// converted values belong to this call so an empty join can move one out.
#[inline(never)]
fn concat_converted(a: &Value, b: &Value, d: &mut dyn Diagnostics) -> Result<Value, OpError> {
    let a_val = crate::convert::to_string_value(a, d)?;
    let b_val = crate::convert::to_string_value(b, d)?;
    let sa = a_val.as_str_bytes().expect("string value");
    let sb = b_val.as_str_bytes().expect("string value");
    if sa.is_empty() {
        return Ok(b_val);
    }
    if sb.is_empty() {
        return Ok(a_val);
    }
    Ok(Value::String(PhpString::concat(sa, sb)))
}
