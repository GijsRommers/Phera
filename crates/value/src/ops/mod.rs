//! PHP operators over [`Value`]. Each function sees through
//! [`Value::Reference`] and reports PHP's warnings to `&mut dyn Diagnostics`.

pub mod arithmetic;
pub mod bitwise;
pub mod compare;
pub mod concat;
pub mod incdec;

pub use arithmetic::{add, div, modulo, mul, negate, pow, sub, unary_plus};
pub use bitwise::{bitwise_and, bitwise_not, bitwise_or, bitwise_xor, shift_left, shift_right};
pub use compare::{
    LazyComparison, ObjectComparator, ObjectComparison, ObjectOperands, StringComparison,
    StringComparisonStep, compare, compare_after_error, compare_op, compare_with_objects,
    compare_with_string_objects, less, less_equal, loose_equals, loose_equals_with_objects,
    strict_equals, try_identical_leaf,
};
pub use concat::concat;
pub use incdec::{decrement, increment};

use crate::convert::{NumVal, parse_numeric};
use crate::error::{Diagnostics, OpError};
use crate::value::Value;

/// Take an owned copy, resolving a PHP reference once.
pub(crate) fn deref_clone(v: &Value) -> Value {
    match v {
        Value::Reference(r) => r.borrow().clone(),
        other => other.clone(),
    }
}

/// The VM normally passes direct operands. Only the reference path
/// needs owned values to release cell borrows before conversion.
#[inline]
fn with_operands<T>(a: &Value, b: &Value, op: impl FnOnce(&Value, &Value) -> T) -> T {
    #[cold]
    fn referenced<T>(a: &Value, b: &Value, op: impl FnOnce(&Value, &Value) -> T) -> T {
        let a = deref_clone(a);
        let b = deref_clone(b);
        op(&a, &b)
    }

    if a.is_reference() || b.is_reference() {
        referenced(a, b, op)
    } else {
        op(a, b)
    }
}

/// `zend_binop_error`: PHP's TypeError for mismatched operand types.
pub fn binop_type_error(sigil: &str, a: &Value, b: &Value) -> OpError {
    OpError::type_error(format!(
        "Unsupported operand types: {} {} {}",
        a.type_name(),
        sigil,
        b.type_name()
    ))
}

/// Conversion failure marker: the caller builds PHP's TypeError, naming the
/// original operands which it alone knows in the right order.
pub struct ConvFail;

/// `_zendi_try_convert_scalar_to_number`: null/bool become ints, strings
/// become numbers (warning on trailing data), everything else fails.
pub(crate) fn to_number(v: &Value, diag: &mut dyn Diagnostics) -> Result<NumVal, ConvFail> {
    match &v {
        Value::Int(i) => Ok(NumVal::Int(*i)),
        Value::Double(f) => Ok(NumVal::Float(f.get())),
        Value::Boolean(b) => Ok(NumVal::Int(b.get() as i64)),
        Value::Null => Ok(NumVal::Int(0)),
        Value::InternedStr(_) | Value::String(_) => {
            let bytes = v.as_str_bytes().expect("checked string");
            let p = parse_numeric(bytes);
            match p.value {
                None => Err(ConvFail),
                Some(val) => {
                    if !p.exact {
                        diag.warning("A non-numeric value encountered".to_string());
                    }
                    Ok(val)
                }
            }
        }
        _ => Err(ConvFail),
    }
}

/// Converts both operands, raising PHP's TypeError with the original
/// operand order when either side fails (left side first, like PHP).
pub(crate) fn to_number2(
    a: &Value,
    b: &Value,
    sigil: &str,
    diag: &mut dyn Diagnostics,
) -> Result<(NumVal, NumVal), OpError> {
    // Sequential: PHP stops at the first failing side.
    let x = to_number(a, diag).map_err(|_| binop_type_error(sigil, a, b))?;
    let y = to_number(b, diag).map_err(|_| binop_type_error(sigil, a, b))?;
    Ok((x, y))
}

/// `zendi_try_get_long`: int-like coercion used by `%`, shifts and bitwise
/// ops. `Err` means PHP's TypeError path.
pub fn try_get_long(v: &Value, diag: &mut dyn Diagnostics) -> Result<i64, ConvFail> {
    match &v {
        Value::Int(i) => Ok(*i),
        Value::Boolean(b) => Ok(b.get() as i64),
        Value::Null => Ok(0),
        Value::Double(f) => Ok(crate::convert::float_to_key_int(f.get(), diag)),
        Value::InternedStr(_) | Value::String(_) => {
            let bytes = v.as_str_bytes().expect("checked string");
            let p = parse_numeric(bytes);
            match p.value {
                None => Err(ConvFail),
                Some(NumVal::Int(i)) => {
                    if !p.exact {
                        diag.warning("A non-numeric value encountered".to_string());
                    }
                    Ok(i)
                }
                Some(NumVal::Float(f)) => {
                    if !p.exact {
                        diag.warning("A non-numeric value encountered".to_string());
                    }
                    let l = float_string_cap(f);
                    if l as f64 != f {
                        diag.deprecated(format!(
                            "Implicit conversion from float-string \"{}\" to int loses precision",
                            String::from_utf8_lossy(bytes)
                        ));
                    }
                    Ok(l)
                }
            }
        }
        _ => Err(ConvFail),
    }
}

/// Both operands through `zendi_try_get_long`, PHP's TypeError on failure
/// with the original operand order.
pub(crate) fn try_get_long2(
    a: &Value,
    b: &Value,
    sigil: &str,
    diag: &mut dyn Diagnostics,
) -> Result<(i64, i64), OpError> {
    let x = try_get_long(a, diag).map_err(|_| binop_type_error(sigil, a, b))?;
    let y = try_get_long(b, diag).map_err(|_| binop_type_error(sigil, a, b))?;
    Ok((x, y))
}

/// `zend_dval_to_lval_cap`: string-float to int silently clamps.
pub(crate) fn float_string_cap(d: f64) -> i64 {
    match d {
        d if !d.is_finite() => 0,
        d if d >= 9223372036854775808.0 => i64::MAX,
        d if d < -9223372036854775808.0 => i64::MIN,
        d => d as i64,
    }
}

/// Overflowing int product: returns `(low_bits, exact_product_as_double,
/// overflowed)` like `ZEND_SIGNED_MULTIPLY_LONG`.
pub(crate) fn signed_mul(a: i64, b: i64) -> (i64, f64, bool) {
    match a.checked_mul(b) {
        Some(p) => (p, p as f64, false),
        None => (a.wrapping_mul(b), a as f64 * b as f64, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::array::PhpArray;
    use crate::error::{CollectDiagnostics, NoDiagnostics};
    use std::cell::RefCell;

    fn r(v: Value) -> Value {
        Value::Reference(crate::Shared::new(RefCell::new(v)))
    }

    #[test]
    fn operators_see_through_references() {
        let mut d = CollectDiagnostics::default();
        let a = r(Value::Int(2));
        let b = Value::Int(3);
        assert_eq!(add(&a, &b, &mut d), Ok(Value::Int(5)));
        assert_eq!(
            loose_equals(&a, &Value::Int(2), &mut d),
            Ok(Value::Bool(true))
        );
        assert_eq!(concat(&a, &b, &mut d), Ok(Value::String("23".into())));
        assert_eq!(increment(&a, &mut d), Ok(Value::Int(3)));
        assert_eq!(compare(&a, &b, &mut d), Ok(-1));
        assert_eq!(d.entries.len(), 0);
    }

    #[test]
    fn arithmetic_accepts_direct_and_referenced_numeric_strings() {
        for a in [Value::from("12"), r(Value::from("12"))] {
            for b in [Value::from("3"), r(Value::from("3"))] {
                let mut d = CollectDiagnostics::default();
                assert_eq!(add(&a, &b, &mut d), Ok(Value::Int(15)));
                assert_eq!(sub(&a, &b, &mut d), Ok(Value::Int(9)));
                assert_eq!(mul(&a, &b, &mut d), Ok(Value::Int(36)));
                assert_eq!(div(&a, &b, &mut d), Ok(Value::Int(4)));
                assert_eq!(modulo(&a, &b, &mut d), Ok(Value::Int(0)));
                assert_eq!(pow(&a, &b, &mut d), Ok(Value::Int(1728)));
                assert_eq!(negate(&a, &mut d), Ok(Value::Int(-12)));
                assert_eq!(unary_plus(&a, &mut d), Ok(Value::Int(12)));
                assert!(d.entries.is_empty());
            }
        }
    }

    #[test]
    fn empty_concat_keeps_conversions_and_separates_on_write() {
        let mut d = CollectDiagnostics::default();
        for empty in [Value::from(""), Value::Null, r(Value::Bool(false))] {
            let source = Value::from(&b"a\0\xff"[..]);
            for (a, b) in [(&empty, &source), (&source, &empty)] {
                let Value::String(mut result) = concat(a, b, &mut d).unwrap() else {
                    panic!("expected dynamic string");
                };
                result.push_bytes(b"!");
                assert_eq!(result.as_bytes(), b"a\0\xff!");
                assert_eq!(source.as_str_bytes().unwrap(), b"a\0\xff");
            }
            assert!(d.entries.is_empty());
            assert_eq!(
                concat(&empty, &Value::empty_array(), &mut d),
                Ok(Value::from("Array"))
            );
            assert_eq!(d.entries.len(), 1);
            assert_eq!(d.entries[0].1, "Array to string conversion");
            d.entries.clear();
        }
    }

    #[test]
    fn concatenating_integers_preserves_signs_and_full_width() {
        let mut d = NoDiagnostics;
        for left in [i64::MIN, -1, 0, 9, 10, i64::MAX] {
            for right in [i64::MIN, -10, 0, 1, i64::MAX] {
                assert_eq!(
                    concat(&Value::Int(left), &Value::Int(right), &mut d),
                    Ok(Value::from(format!("{left}{right}")))
                );
            }
        }
    }

    #[test]
    fn only_bitwise_or_keeps_the_longer_string_suffix() {
        let mut d = NoDiagnostics;
        for len in [0, 1, 2, 37, 38, 39, 64] {
            let short = Value::from(vec![0xf0; len]);
            let long = r(Value::from(vec![0x33; len + 1]));
            let mut or = vec![0xf3; len];
            or.push(0x33);
            for (a, b) in [(&short, &long), (&long, &short)] {
                assert_eq!(bitwise_and(a, b, &mut d), Ok(Value::from(vec![0x30; len])));
                assert_eq!(bitwise_xor(a, b, &mut d), Ok(Value::from(vec![0xc3; len])));
                assert_eq!(bitwise_or(a, b, &mut d), Ok(Value::from(or.as_slice())));
            }
            assert_eq!(
                bitwise_not(&short, &mut d),
                Ok(Value::from(vec![0x0f; len]))
            );
            assert_eq!(
                bitwise_not(&long, &mut d),
                Ok(Value::from(vec![0xcc; len + 1]))
            );
        }
    }

    #[test]
    fn bitwise_interning_depends_on_operand_lengths() {
        let mut d = NoDiagnostics;
        let byte = Value::from("a");
        let pair = Value::from("bc");
        let empty = Value::from("");
        assert!(matches!(
            bitwise_not(&byte, &mut d),
            Ok(Value::InternedStr(_))
        ));
        assert!(matches!(bitwise_not(&empty, &mut d), Ok(Value::String(_))));
        for op in [bitwise_and, bitwise_or, bitwise_xor] {
            assert!(matches!(
                op(&byte, &byte, &mut d),
                Ok(Value::InternedStr(_))
            ));
            assert!(matches!(op(&byte, &pair, &mut d), Ok(Value::String(_))));
            assert!(matches!(op(&byte, &empty, &mut d), Ok(Value::String(_))));
        }
    }

    #[test]
    fn bitwise_conversion_snapshots_references_before_warnings() {
        struct ChangeRight(Value);
        impl Diagnostics for ChangeRight {
            fn warning(&mut self, _: String) {
                let Value::Reference(cell) = &self.0 else {
                    unreachable!()
                };
                *cell.borrow_mut() = Value::Int(1);
            }
            fn notice(&mut self, _: String) {
                unreachable!()
            }
            fn deprecated(&mut self, _: String) {
                unreachable!()
            }
        }

        let left = Value::from("12x");
        let right = r(Value::Int(3));
        let mut d = ChangeRight(right.clone());
        assert_eq!(shift_left(&left, &right, &mut d), Ok(Value::Int(96)));
        assert_eq!(*right.deref(), Value::Int(1));
        assert_eq!(bitwise_or(&left, &right, &mut d), Ok(Value::Int(13)));
    }

    #[test]
    fn deep_nesting_does_not_overflow_the_stack() {
        // 50_000 nested arrays, compare and identity through them.
        let mut d = CollectDiagnostics::default();
        let inner = Value::Array(crate::Shared::new(PhpArray::new()));
        let mut v = inner.clone();
        for _ in 0..50_000 {
            let mut a = PhpArray::new();
            a.push(v).unwrap();
            v = Value::Array(crate::Shared::new(a));
        }
        let w = v.clone();
        assert_eq!(compare(&v, &w, &mut d), Ok(0));
        assert_eq!(strict_equals(&v, &w, &mut d), Ok(Value::Bool(true)));
    }

    #[test]
    fn no_diagnostics_ignores_and_collect_records() {
        let mut n = NoDiagnostics;
        n.warning("x".into());
        let mut c = CollectDiagnostics::default();
        c.warning("w".into());
        c.deprecated("d".into());
        c.notice("n".into());
        assert_eq!(c.messages(), vec!["w", "d", "n"]);
    }
}
