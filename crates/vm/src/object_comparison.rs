//! Native objects compare at any depth in PHP arrays or object properties.
//!
//! ```php
//! [$date] == [$sameInstant]; // the native comparison still applies
//! ```

use std::rc::Rc;

use phera_bytecode::{BinaryOp, ClassKind};
use phera_extension_api::{
    ClassHooks, Context, NativeCompare, NativeComparison, NativeError, PropertyPurpose,
};
use phera_value::{Diagnostics, Object, ObjectComparison, ObjectOperands, OpError, Shared, Value};

use crate::Vm;
use crate::classes::{Class, class::ClassOrigin, property_facts::PropertyFacts};

fn hooks(object: &Object) -> Option<&ClassHooks> {
    object
        .class
        .as_any()
        .downcast_ref::<Class>()?
        .hooks
        .as_deref()
}

/// Compare ordinary records or two objects with native comparison hooks
/// without leaving the register window.
///
/// `None` leaves everything to the general comparison: any other object, a
/// class with operators of its own, and a hook that declines or throws. A hook
/// only reads its operands, so asking it again changes nothing. The caller also
/// drops the answer when `diagnostics` received anything.
#[inline(never)]
pub(crate) fn quiet_order(
    operator: BinaryOp,
    left: &Shared<Object>,
    right: &Shared<Object>,
    diagnostics: &mut dyn Diagnostics,
) -> Option<Value> {
    if !is_comparison(operator) {
        return None;
    }
    // `$a > $b` is `$b < $a`, also for the hook that gets asked first.
    let (left, right) = match operator {
        BinaryOp::Greater | BinaryOp::GreaterEqual => (right, left),
        _ => (left, right),
    };
    let class = left.class.as_any().downcast_ref::<Class>()?;
    let order = if Shared::ptr_eq(left, right) {
        if class
            .hooks
            .as_ref()
            .is_some_and(|hooks| hooks.binary.is_some())
        {
            return None;
        }
        0
    } else if let Some(left_hooks) = class.hooks.as_deref() {
        let right_hooks = hooks(right)?;
        let (a, b) = (left_hooks.compare?, right_hooks.compare?);
        if left_hooks.binary.is_some() || right_hooks.binary.is_some() {
            return None;
        }
        let ObjectComparison::Compared(order) =
            ask_hooks(left, right, Some(a), Some(b), diagnostics).ok()?
        else {
            return None;
        };
        order
    } else {
        if !Rc::ptr_eq(&left.class, &right.class)
            || class.origin != ClassOrigin::User
            || class.kind != ClassKind::Class
            || class.has_native_layout
            || class.property_facts().has(PropertyFacts::HOOKS)
        {
            return None;
        }
        property_order(left, right, diagnostics)?
    };
    Some(crate::string_comparison::comparison_value(operator, order))
}

/// Borrow matching declared slots in PHP order. Check the entire layout even
/// after a difference: the general walker compares table sizes first. Never
/// materialize deferred values or enter PHP while either table is borrowed.
fn property_order(left: &Object, right: &Object, diagnostics: &mut dyn Diagnostics) -> Option<i8> {
    // Lazy ghosts and proxies carry their state in the native payload.
    if left.native.try_borrow().ok()?.is_some() || right.native.try_borrow().ok()?.is_some() {
        return None;
    }
    left.with_properties(|a| {
        right.with_properties(|b| {
            let slots = match (a.layout(), b.layout()) {
                (Some(x), Some(y)) if Rc::ptr_eq(x, y) => x.len(),
                (None, None) => 0,
                _ => return None,
            };
            // Dynamic properties follow the declared slots. Their insertion
            // order may differ, so walk the left table and look up each key.
            let dynamic = match (a.others(), b.others()) {
                (None, None) => None,
                (Some(x), Some(y)) if x.len() == y.len() => Some((x, y)),
                _ => return None,
            };
            let mut order = 0;
            for slot in 0..slots {
                let x = a.slot_entry_fast(slot)?.as_ref()?;
                let y = b.slot_entry_fast(slot)?.as_ref()?;
                if order == 0 {
                    order = scalar_order(x, y, diagnostics)?;
                }
            }
            if order == 0
                && let Some((x, y)) = dynamic
            {
                for (key, value) in x.iter() {
                    order = scalar_order(value, y.get(&key)?, diagnostics)?;
                    if order != 0 {
                        break;
                    }
                }
            }
            Some(order)
        })?
    })?
}

fn scalar_order(x: &Value, y: &Value, diagnostics: &mut dyn Diagnostics) -> Option<i8> {
    let scalar = |v: &Value| {
        matches!(
            v,
            Value::Null
                | Value::Boolean(_)
                | Value::Int(_)
                | Value::Double(_)
                | Value::String(_)
                | Value::InternedStr(_)
        )
    };
    match (x, y) {
        (Value::Int(x), Value::Int(y)) => Some(x.cmp(y) as i8),
        _ if scalar(x) && scalar(y) => phera_value::compare(x, y, diagnostics).ok(),
        _ => None,
    }
}

/// Shared object dispatch for VM operators and the iterative container walker.
pub(crate) fn compare_objects(
    left: &Object,
    right: &Object,
    diagnostics: &mut dyn Diagnostics,
) -> Result<ObjectComparison, OpError> {
    if left.class.name() == "Closure" && right.class.name() == "Closure" {
        return Ok(ObjectComparison::Compared(i8::from(
            !crate::closure_equality::same_callable(left, right),
        )));
    }
    let left_compare = hooks(left).and_then(|hook| hook.compare);
    let right_compare = hooks(right).and_then(|hook| hook.compare);
    ask_hooks(left, right, left_compare, right_compare, diagnostics)
}

/// The left operand's hook decides, or else the right operand's.
#[inline]
fn ask_hooks(
    left: &Object,
    right: &Object,
    left_compare: Option<NativeCompare>,
    right_compare: Option<NativeCompare>,
    diagnostics: &mut dyn Diagnostics,
) -> Result<ObjectComparison, OpError> {
    let mut result = match left_compare {
        Some(compare) => compare(left, right, diagnostics)?,
        None => NativeComparison::Default,
    };
    if result == NativeComparison::Default
        && let Some(compare) = right_compare
    {
        result = match compare(right, left, diagnostics)? {
            NativeComparison::Ordered(order) => NativeComparison::Ordered(order.reverse()),
            other => other,
        };
    }
    Ok(match result {
        NativeComparison::Default => ObjectComparison::Default,
        NativeComparison::Ordered(order) => ObjectComparison::Compared(order as i8),
        NativeComparison::Uncomparable => ObjectComparison::Compared(1),
    })
}

/// The immediate operator path has object hooks but no runtime context.
pub(crate) fn compare_objects_without_context(
    operands: ObjectOperands<'_>,
    diagnostics: &mut dyn Diagnostics,
) -> Result<ObjectComparison, OpError> {
    match operands {
        ObjectOperands::Pair(left, right) => compare_objects(left, right, diagnostics),
        ObjectOperands::Mixed(_, _) => Ok(ObjectComparison::Default),
    }
}

#[cold]
fn compare_lazy_objects(left: &Object, right: &Object) -> Option<ObjectComparison> {
    let effective_left = left
        .lazy_instance()
        .map(crate::lazy_objects::resolved_lazy_instance);
    let effective_right = right
        .lazy_instance()
        .map(crate::lazy_objects::resolved_lazy_instance);
    let left = effective_left.as_deref().unwrap_or(left);
    let right = effective_right.as_deref().unwrap_or(right);
    if std::ptr::eq(left, right) {
        return Some(ObjectComparison::Compared(0));
    }
    if left.is_uninitialized_lazy() || right.is_uninitialized_lazy() {
        return Some(ObjectComparison::InitializeLazy);
    }
    (effective_left.is_some() || effective_right.is_some())
        .then(|| ObjectComparison::Projected(left.to_array(), right.to_array()))
}

pub(crate) fn is_comparison(operator: BinaryOp) -> bool {
    matches!(
        operator,
        BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::Less
            | BinaryOp::LessEqual
            | BinaryOp::Greater
            | BinaryOp::GreaterEqual
            | BinaryOp::Spaceship
    )
}

pub(crate) fn compare(
    operator: BinaryOp,
    left: &Value,
    right: &Value,
    diagnostics: &mut dyn Diagnostics,
    objects: &mut phera_value::ObjectComparator<'_>,
) -> Result<Value, OpError> {
    use BinaryOp as Op;
    let (left, right) = if matches!(operator, Op::Greater | Op::GreaterEqual) {
        (right, left)
    } else {
        (left, right)
    };
    let order = phera_value::compare_with_objects(left, right, diagnostics, objects)?;
    Ok(match operator {
        Op::Equal => Value::Bool(order == 0),
        Op::NotEqual => Value::Bool(order != 0),
        Op::Less | Op::Greater => Value::Bool(order < 0),
        Op::LessEqual | Op::GreaterEqual => Value::Bool(order <= 0),
        Op::Spaceship => Value::Int(order.into()),
        _ => return Err(OpError::error("Phera internal error: comparison operator")),
    })
}

impl Vm {
    /// Views may allocate linked objects, so run them only after releasing register borrows.
    pub(crate) fn step_comparison<T>(
        &mut self,
        step: impl FnOnce(
            &mut dyn Diagnostics,
            &mut phera_value::ObjectComparator<'_>,
        ) -> Result<T, OpError>,
    ) -> Result<T, NativeError> {
        let mut diagnostics = self.diagnostic_reporter.take_operator();
        let mut hook_error = None;
        let result = step(&mut diagnostics, &mut |operands, diagnostics| {
            let (left, right) = match operands {
                ObjectOperands::Pair(left, right) => (left, right),
                ObjectOperands::Mixed(left, right) => {
                    return self
                        .native_binary(BinaryOp::Spaceship, left, right)
                        .and_then(|value| match value {
                            Some(Value::Int(order)) => {
                                Ok(ObjectComparison::Compared(order.signum() as i8))
                            }
                            None => Ok(ObjectComparison::Default),
                            Some(_) => Err(internal_error!("native comparison result")),
                        })
                        .map_err(|error| {
                            hook_error = Some(error);
                            OpError::error("Native object comparison failed")
                        });
                }
            };
            let result = compare_objects(left, right, diagnostics)?;
            if self.classes.has_lazy_objects
                && matches!(result, ObjectComparison::Default)
                && left.class.name() == right.class.name()
                && let Some(result) = compare_lazy_objects(left, right)
            {
                return Ok(result);
            }
            if matches!(result, ObjectComparison::Default)
                && left.class.name() == right.class.name()
                && hooks(left).is_some_and(|hooks| hooks.properties.is_some())
            {
                let views = (|| {
                    Ok(ObjectComparison::Projected(
                        self.object_properties(left, PropertyPurpose::Comparison)?,
                        self.object_properties(right, PropertyPurpose::Comparison)?,
                    ))
                })();
                return views.map_err(|error| {
                    hook_error = Some(error);
                    OpError::error("Failed to project native properties")
                });
            }
            Ok(result)
        });
        self.diagnostics_flush_reuse(&mut diagnostics);
        self.diagnostic_reporter.restore_operator(diagnostics);
        match hook_error {
            Some(error) => Err(error),
            None => Ok(result?),
        }
    }
}
