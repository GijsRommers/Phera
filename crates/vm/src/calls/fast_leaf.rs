//! A leaf expression can return without a frame if its operands and result
//! need no coercion, diagnostics, or user code.

use phera_bytecode::{BinaryOp, Reg};
use phera_value::Value;

use crate::function_facts::{FunctionFacts, FunctionLeaf};

#[derive(Clone, Copy)]
pub(super) struct BinaryLeaf {
    op: BinaryOp,
    lhs: Reg,
    rhs: Reg,
    parameters: usize,
    return_mask: Option<phera_bytecode::TypeMask>,
}

impl BinaryLeaf {
    pub(super) fn of(facts: &FunctionFacts) -> Option<Self> {
        let FunctionLeaf::ReturnBinary(op, lhs, rhs) = facts.leaf else {
            return None;
        };
        Some(Self {
            op,
            lhs,
            rhs,
            parameters: usize::from(facts.parameters),
            return_mask: facts.return_mask,
        })
    }

    #[inline]
    pub(super) fn evaluate<'a>(
        self,
        argument: impl Fn(usize) -> Option<&'a Value>,
        captures: &'a [Option<Value>],
    ) -> Option<Value> {
        let operand = |reg: Reg| {
            let index = reg.index();
            if index < self.parameters {
                argument(index)
            } else {
                captures.get(index - self.parameters)?.as_ref()
            }
        };
        let left = operand(self.lhs)?;
        let right = operand(self.rhs)?;
        evaluate_binary(self.op, self.return_mask, left, right)
    }
}

#[inline]
pub(super) fn evaluate_binary(
    op: BinaryOp,
    return_mask: Option<phera_bytecode::TypeMask>,
    left: &Value,
    right: &Value,
) -> Option<Value> {
    let result = crate::operators::fast_binary(op, left, right)?;
    return_mask
        .is_none_or(|mask| super::fast_calls::return_fits(mask, &result))
        .then_some(result)
}
