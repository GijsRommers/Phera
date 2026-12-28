//! A call on the same receiver can read a plain property in place. Resolve
//! both the property and method in the wrapper's scope. A constant that
//! participates in the result must be ready before either read is attempted.

use super::{
    Class, CodeTable, Expr, ForwardedMethod, FunctionIndex, I, Machine, Object, SlotRead, Value,
    plain_signature, property_slot,
};
use crate::classes::ClassTable;
use crate::function_facts::FunctionFacts;
use phera_bytecode::CallResult;

/// `return $this->convert($this->amount);` or a binary operation combining
/// that result with a literal or class constant. Only a value read is safe
/// here. A by-reference parameter could turn the property into a reference.
pub(super) fn resolve(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    class: &Class,
) -> Option<Expr> {
    let instructions = code.instructions(function);
    let (constant, body) = match instructions {
        [
            I::LoadConst { dst, .. }
            | I::LoadInt { dst, .. }
            | I::FetchNamedClassConstant { dst, .. },
            rest @ ..,
        ] => (Some(*dst), rest),
        _ => (None, instructions),
    };
    let [
        I::FetchThis { dst: this },
        I::InitMethodCall { receiver, method },
        I::SendPath { path },
        I::Call {
            dst: value,
            result: CallResult::Used,
        },
        I::Clear { reg },
        tail @ ..,
        I::Return { src },
        I::ReturnNull,
    ] = body
    else {
        return None;
    };
    if this != receiver || this != reg || this == value || !plain_signature(code, function) {
        return None;
    }
    match (constant, tail) {
        (None, []) if value == src => {}
        (Some(c), [I::Binary { dst, lhs, rhs, .. }])
            if c != *this
                && c != *value
                && dst == src
                && ((*lhs == c && rhs == value) || (*rhs == c && lhs == value)) => {}
        _ => return None,
    }
    let slot = u8::try_from(property_slot(code, classes, function, class, *path)?).ok()?;
    let target = Machine::named_method_on(code, classes, function, *method, class)?;
    let facts = code.facts(target);
    if facts.parameters != 1
        || facts.required != 1
        || facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF == 0
        || !plain_signature(code, target)
    {
        return None;
    }
    Some(Expr::Forward {
        target,
        plan: ForwardedMethod::Apply(slot),
    })
}

impl Machine<'_> {
    pub(super) fn apply_to_property(
        &self,
        receiver: &Object,
        wrapper: FunctionIndex,
        target: FunctionIndex,
        slot: u8,
    ) -> Option<Value> {
        let facts = self.code.facts(wrapper);
        let body = facts.instructions.as_ref();
        let constant = match *body.first()? {
            I::FetchThis { .. } => None,
            I::FetchNamedClassConstant { dst, class, name } => Some((
                dst,
                self.direct_named_class_constant(
                    wrapper,
                    (class, name),
                    facts.class(),
                    Some(self.classes.borrow_for_object(receiver)?.index),
                )?,
            )),
            I::LoadConst { dst, constant } => Some((
                dst,
                self.code
                    .cache(wrapper)
                    .constants
                    .get(constant.index())?
                    .clone(),
            )),
            I::LoadInt { dst, value } => Some((dst, Value::Int(i64::from(value)))),
            _ => return None,
        };
        let input = match receiver.read_slot_fast(usize::from(slot)) {
            SlotRead::Int(n) => Value::Int(n),
            SlotRead::Float(f) => Value::Float(f),
            SlotRead::Value(v) => v,
            _ => return None,
        };
        if !self.accepts_argument(target, 0, &input) {
            return None;
        }
        let value = self.leaf_value(target, self.code.facts(target), 1, |_| Some(&input), &[])?;
        if let Some((reg, constant)) = constant {
            let I::Binary { op, lhs, .. } = body[body.len() - 3] else {
                return None;
            };
            let (left, right) = if lhs == reg {
                (&constant, &value)
            } else {
                (&value, &constant)
            };
            return super::super::fast_leaf::evaluate_binary(op, facts.return_mask, left, right);
        }
        facts
            .return_mask
            .is_none_or(|mask| super::super::fast_calls::return_fits(mask, &value))
            .then_some(value)
    }
}
