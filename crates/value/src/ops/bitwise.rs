//! Bitwise operators: `&`, `|`, `^`, `~`, `<<`, `>>`.

use crate::error::{Diagnostics, ErrorKind, OpError};
use crate::ops::{deref_clone, try_get_long2, with_operands};
use crate::string::PhpString;
use crate::value::Value;

/// Write the result directly into PHP string storage.
#[inline]
fn string_result(len: usize, fill: impl FnOnce(&mut [u8])) -> Result<Value, OpError> {
    PhpString::filled(len, fill)
        .map(Value::String)
        .ok_or_else(|| OpError::error("Could not allocate string"))
}

fn strwise(
    x: &[u8],
    y: &[u8],
    g: impl Fn(u8, u8) -> u8,
    copy_rest: bool,
) -> Result<Value, OpError> {
    // PHP interns the result only when both inputs are single bytes.
    // Even a one-byte prefix of a longer operand stays refcounted.
    if let ([x], [y]) = (x, y) {
        return Ok(Value::from_bytes(&[g(*x, *y)]));
    }
    let (long, short) = if x.len() >= y.len() { (x, y) } else { (y, x) };
    let len = if copy_rest { long.len() } else { short.len() };
    string_result(len, |out| {
        let (prefix, tail) = out.split_at_mut(short.len());
        for ((dst, &x), &y) in prefix.iter_mut().zip(short).zip(long) {
            *dst = g(x, y);
        }
        if copy_rest {
            tail.copy_from_slice(&long[short.len()..]);
        }
    })
}

fn bitwise(
    a: &Value,
    b: &Value,
    sigil: &str,
    copy_rest: bool,
    f: impl Fn(i64, i64) -> i64,
    g: impl Fn(u8, u8) -> u8,
    d: &mut dyn Diagnostics,
) -> Result<Value, OpError> {
    with_operands(a, b, |a, b| {
        if let (Value::Int(x), Value::Int(y)) = (a, b) {
            return Ok(Value::Int(f(*x, *y)));
        }
        if let (Some(x), Some(y)) = (a.as_str_bytes(), b.as_str_bytes()) {
            return strwise(x, y, g, copy_rest);
        }
        let (x, y) = try_get_long2(a, b, sigil, d)?;
        Ok(Value::Int(f(x, y)))
    })
}

pub fn bitwise_and(a: &Value, b: &Value, d: &mut dyn Diagnostics) -> Result<Value, OpError> {
    bitwise(a, b, "&", false, |x, y| x & y, |x, y| x & y, d)
}

/// `|` keeps the trailing bytes of the longer string (zend copies them).
pub fn bitwise_or(a: &Value, b: &Value, d: &mut dyn Diagnostics) -> Result<Value, OpError> {
    bitwise(a, b, "|", true, |x, y| x | y, |x, y| x | y, d)
}

pub fn bitwise_xor(a: &Value, b: &Value, d: &mut dyn Diagnostics) -> Result<Value, OpError> {
    bitwise(a, b, "^", false, |x, y| x ^ y, |x, y| x ^ y, d)
}

/// `~`: ints by complement, strings bytewise; other types (including bool
/// and null) are a TypeError.
pub fn bitwise_not(a: &Value, d: &mut dyn Diagnostics) -> Result<Value, OpError> {
    let owned;
    let a = if a.is_reference() {
        owned = deref_clone(a);
        &owned
    } else {
        a
    };
    match a {
        Value::Int(x) => Ok(Value::Int(!x)),
        Value::Double(f) => {
            let l = crate::convert::float_to_key_int(f.get(), d);
            Ok(Value::Int(!l))
        }
        Value::InternedStr(_) | Value::String(_) => {
            let bytes = a.as_str_bytes().expect("checked string");
            if let [byte] = bytes {
                return Ok(Value::from_bytes(&[!byte]));
            }
            string_result(bytes.len(), |out| {
                for (dst, &byte) in out.iter_mut().zip(bytes) {
                    *dst = !byte;
                }
            })
        }
        _ => Err(OpError::type_error(format!(
            "Cannot perform bitwise not on {}",
            a.value_name()
        ))),
    }
}

fn shift(
    a: &Value,
    b: &Value,
    sigil: &str,
    left: bool,
    d: &mut dyn Diagnostics,
) -> Result<Value, OpError> {
    let (x, y) = with_operands(a, b, |a, b| try_get_long2(a, b, sigil, d))?;
    if (y as u64) >= 64 {
        if y < 0 {
            return Err(OpError::new(
                ErrorKind::ArithmeticError,
                "Bit shift by negative number",
            ));
        }
        return Ok(Value::Int(if left {
            0
        } else if x < 0 {
            -1
        } else {
            0
        }));
    }
    Ok(Value::Int(if left {
        (x as u64).wrapping_shl(y as u32) as i64
    } else {
        x.wrapping_shr(y as u32)
    }))
}

pub fn shift_left(a: &Value, b: &Value, d: &mut dyn Diagnostics) -> Result<Value, OpError> {
    shift(a, b, "<<", true, d)
}

pub fn shift_right(a: &Value, b: &Value, d: &mut dyn Diagnostics) -> Result<Value, OpError> {
    shift(a, b, ">>", false, d)
}
