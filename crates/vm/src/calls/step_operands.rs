//! The values that a [`MethodStep`](super::method_steps::MethodStep) works on,
//! and what PHP does with them where that takes no conversion, no warning, no
//! exception and no PHP code. For anything else the answer is `None`, and the
//! call gets its frame.

use phera_bytecode::{BinaryOp, TypeMask};
use phera_value::{Object, SlotRead, Value};

use crate::classes::{Class, ClassTable};
use crate::code_table::{CodeTable, FunctionIndex};

/// A value in a small method, which owns none.
#[derive(Clone, Copy)]
pub(crate) enum Operand<'v> {
    /// No value, or one that only a frame can use.
    Unset,
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    /// Any other value, of the caller or a literal of the method.
    Value(&'v Value),
    /// Such a value in the declared property slot of `$this` with this number.
    Property(u16),
    This,
}

impl<'v> Operand<'v> {
    #[inline(always)]
    pub(crate) fn of(value: &'v Value) -> Self {
        match value {
            Value::Null => Self::Null,
            Value::Boolean(flag) => Self::Bool(flag.get()),
            Value::Int(integer) => Self::Int(*integer),
            Value::Double(float) => Self::Float(float.get()),
            Value::Reference(_) => Self::Unset,
            other => Self::Value(other),
        }
    }

    /// The built-in types that take it. None for what this cannot tell.
    #[inline(always)]
    fn types(self) -> TypeMask {
        match self {
            Self::Null => TypeMask::NULL,
            Self::Bool(true) => TypeMask::TRUE,
            Self::Bool(false) => TypeMask::FALSE,
            Self::Int(_) => TypeMask::INT,
            Self::Float(_) => TypeMask::FLOAT,
            Self::Value(value) => crate::types::own_type(value),
            Self::Unset | Self::Property(_) | Self::This => TypeMask(0),
        }
    }
}

/// Whether [`compute`] knows the operator at all.
pub(super) fn computes(operator: BinaryOp) -> bool {
    !matches!(
        operator,
        BinaryOp::Power
            | BinaryOp::Concat
            | BinaryOp::LogicalXor
            | BinaryOp::Spaceship
            | BinaryOp::Coalesce
    )
}

/// `left operator right` without a conversion, a warning or an exception.
#[inline(always)]
pub(super) fn compute<'v>(
    operator: BinaryOp,
    left: Operand<'v>,
    right: Operand<'v>,
) -> Option<Operand<'v>> {
    match (left, right) {
        (Operand::Int(left), Operand::Int(right)) => {
            if let Some(result) = crate::fast::integer_arithmetic(operator, left, right) {
                return Some(Operand::Int(result));
            }
            if operator == BinaryOp::Divide {
                return quotient(left, right);
            }
            crate::fast::integer_condition(operator, left, right).map(Operand::Bool)
        }
        (Operand::Float(left), Operand::Float(right)) => floats(operator, left, right),
        _ => mixed(operator, left, right),
    }
}

/// `left / right`: an integer where that is exact.
#[inline(never)]
fn quotient<'v>(left: i64, right: i64) -> Option<Operand<'v>> {
    if right == 0 {
        return None;
    }
    Some(if left.checked_rem(right)? == 0 {
        Operand::Int(left / right)
    } else {
        Operand::Float(left as f64 / right as f64)
    })
}

#[inline(always)]
fn floats<'v>(operator: BinaryOp, left: f64, right: f64) -> Option<Operand<'v>> {
    Some(match operator {
        BinaryOp::Add => Operand::Float(left + right),
        BinaryOp::Subtract => Operand::Float(left - right),
        BinaryOp::Multiply => Operand::Float(left * right),
        BinaryOp::Divide if right != 0.0 => Operand::Float(left / right),
        BinaryOp::Less => Operand::Bool(left < right),
        BinaryOp::LessEqual => Operand::Bool(left <= right),
        BinaryOp::Greater => Operand::Bool(left > right),
        BinaryOp::GreaterEqual => Operand::Bool(left >= right),
        #[expect(clippy::float_cmp, reason = "PHP compares floats exactly")]
        BinaryOp::Equal | BinaryOp::Identical => Operand::Bool(left == right),
        #[expect(clippy::float_cmp, reason = "PHP compares floats exactly")]
        BinaryOp::NotEqual | BinaryOp::NotIdentical => Operand::Bool(left != right),
        _ => return None,
    })
}

/// An integer with a float, and `===` of values of different types.
#[inline(never)]
fn mixed<'v>(operator: BinaryOp, left: Operand<'v>, right: Operand<'v>) -> Option<Operand<'v>> {
    let same = match operator {
        BinaryOp::Identical => true,
        BinaryOp::NotIdentical => false,
        _ => {
            return match (left, right) {
                (Operand::Int(left), Operand::Float(right)) => floats(operator, left as f64, right),
                (Operand::Float(left), Operand::Int(right)) => floats(operator, left, right as f64),
                _ => None,
            };
        }
    };
    let identical = match (left, right) {
        (Operand::Unset, _) | (_, Operand::Unset) => return None,
        (Operand::Null, Operand::Null) => true,
        (Operand::Bool(left), Operand::Bool(right)) => left == right,
        (Operand::Value(_) | Operand::Property(_) | Operand::This, other)
        | (other, Operand::Value(_) | Operand::Property(_) | Operand::This) => {
            if matches!(
                other,
                Operand::Value(_) | Operand::Property(_) | Operand::This
            ) {
                return None;
            }
            false
        }
        _ => false,
    };
    Some(Operand::Bool(identical == same))
}

/// What typed parameter `index` of `function` receives for `value`.
#[inline(always)]
pub(super) fn receive<'v>(
    (code, classes): (&CodeTable, &ClassTable),
    function: FunctionIndex,
    index: usize,
    value: Operand<'v>,
) -> Option<Operand<'v>> {
    let mask = *code.parameter_masks(function).get(index)?;
    if mask.intersects(value.types()) {
        return Some(value);
    }
    receive_other((code, classes), function, (index, mask), value)
}

#[inline(never)]
fn receive_other<'v>(
    (code, classes): (&CodeTable, &ClassTable),
    function: FunctionIndex,
    (index, mask): (usize, TypeMask),
    value: Operand<'v>,
) -> Option<Operand<'v>> {
    match value {
        Operand::Int(integer) if mask.intersects(TypeMask::FLOAT) => {
            Some(Operand::Float(integer as f64))
        }
        Operand::Value(object @ Value::Object(_)) => {
            let declared = code.function(function).parameters.get(index)?.ty?;
            crate::class_types::fast_class_type_matches(code, classes, function, declared, object)
                .then_some(value)
        }
        _ => None,
    }
}

/// A method's answer for `return value;` when it declares the return type
/// `mask`.
#[inline(always)]
pub(super) fn returned<'v>(mask: Option<TypeMask>, value: Operand<'v>) -> Option<Operand<'v>> {
    if matches!(value, Operand::Unset) {
        return None;
    }
    let Some(mask) = mask else {
        return Some(value);
    };
    match value {
        // `may_return_this` and `property` look at these.
        Operand::This | Operand::Property(_) => Some(value),
        _ if mask.intersects(value.types()) => Some(value),
        Operand::Int(integer) if mask.intersects(TypeMask::FLOAT) => {
            Some(Operand::Float(integer as f64))
        }
        _ => None,
    }
}

/// The same for `return;` and for the end of the body.
#[inline(always)]
pub(super) fn returned_nothing<'v>(mask: Option<TypeMask>) -> Option<Operand<'v>> {
    mask.is_none_or(takes_nothing).then_some(Operand::Null)
}

/// Whether `function`, called on an object of `class`, may return `$this`.
#[cold]
pub(super) fn may_return_this(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    class: &Class,
) -> bool {
    let Some(mask) = code.facts(function).return_mask() else {
        return true;
    };
    mask.intersects(TypeMask::OBJECT)
        || code.function(function).return_type.is_some_and(|declared| {
            crate::class_types::fast_class_type_matches_class(
                code,
                classes,
                function,
                declared,
                class,
                Some(class.index),
            )
        })
}

/// The value of declared slot `slot`, if it has one that is no reference.
#[inline(always)]
pub(super) fn read<'v>(object: &Object, slot: u16) -> Option<Operand<'v>> {
    match object.read_slot_copy_fast(usize::from(slot)) {
        (crate::fast_tier::TAG_INT, bits) => Some(Operand::Int(bits as i64)),
        (crate::fast_tier::TAG_FLOAT, bits) => Some(Operand::Float(f64::from_bits(bits))),
        (crate::fast_tier::TAG_BOOL, bits) => Some(Operand::Bool(bits != 0)),
        (crate::fast_tier::TAG_NULL, _) => Some(Operand::Null),
        _ => {
            let is_value = object.with_properties(|properties| {
                matches!(
                    properties.slot_entry_fast(usize::from(slot)),
                    Some(Some(value)) if !value.is_reference()
                )
            });
            (is_value == Some(true)).then_some(Operand::Property(slot))
        }
    }
}

/// The value in declared slot `slot` of `object`, which `return` gives, if
/// `function` may return it.
pub(crate) fn property(
    code: &CodeTable,
    function: FunctionIndex,
    object: &Object,
    slot: u16,
) -> Option<Value> {
    let SlotRead::Value(value) = object.read_slot_fast(usize::from(slot)) else {
        return None;
    };
    code.facts(function)
        .return_mask()
        .is_none_or(|mask| mask.intersects(crate::types::own_type(&value)))
        .then_some(value)
}

fn takes_nothing(mask: TypeMask) -> bool {
    mask.intersects(TypeMask::NULL) || mask.intersects(TypeMask::VOID)
}
