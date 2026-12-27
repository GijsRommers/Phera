//! An integer guard can lead straight to a return on one path. For example,
//! `if ($n < 0) throw new RangeException; return $n;` needs a frame only on
//! the exceptional path. Leave the other arm entirely to the interpreter.

use phera_bytecode::Instruction as I;
use phera_value::Value;

use crate::fast::{integer_arithmetic, integer_condition};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GuardedReturn {
    pub(crate) parameter: u16,
    branch: u8,
    when: bool,
    result: u16,
}

impl GuardedReturn {
    pub(super) fn classify(body: &[I], parameters: u16) -> Option<Self> {
        // The guard reads a parameter directly or combines it with an integer
        // literal. Neither the literal nor the result may overwrite an argument.
        let (branch, input) = match body {
            [I::BinaryInt { dst, lhs, .. }, ..] => (1, Some((*dst, *lhs))),
            [
                I::LoadInt { dst: literal, .. },
                I::Binary { dst, lhs, rhs, .. },
                ..,
            ] if literal == rhs && literal.0 >= parameters => (2, Some((*dst, *lhs))),
            _ => (0, None),
        };
        let (tested, target, jump) = match *body.get(branch)? {
            I::BinaryIntBranch { lhs, target, .. } => (lhs, target.index(), false),
            I::BinaryIntBranchIf { lhs, target, .. } => (lhs, target.index(), true),
            _ => return None,
        };
        let parameter = match input {
            Some((dst, lhs)) if dst == tested && dst.0 >= parameters => lhs,
            Some(_) => return None,
            None => tested,
        };
        if parameter.0 >= parameters {
            return None;
        }
        let returns = |ip| match body.get(ip..) {
            Some([I::Return { src }, ..]) => *src == parameter,
            Some(
                [
                    I::LoadInt { dst, .. } | I::LoadBool { dst, .. } | I::LoadNull { dst },
                    I::Return { src },
                    ..,
                ],
            ) => dst == src && dst.0 >= parameters,
            _ => false,
        };
        let (result, when) = if returns(target) {
            (target, jump)
        } else if returns(branch + 1) {
            (branch + 1, !jump)
        } else {
            return None;
        };
        Some(Self {
            parameter: parameter.0,
            branch: branch as u8,
            when,
            result: u16::try_from(result).ok()?,
        })
    }

    /// Read literals from the original code. No effects are committed, so a
    /// failed check, overflow or arithmetic error can start at instruction zero.
    #[inline(never)]
    pub(crate) fn evaluate(self, code: &[I], argument: &Value) -> Option<Value> {
        let Value::Int(n) = *argument else {
            return None;
        };
        let (prefix, rest) = code.split_at(usize::from(self.branch));
        let tested = match prefix {
            [] => n,
            [I::BinaryInt { op, rhs, .. }] => integer_arithmetic(*op, n, i64::from(*rhs))?,
            [I::LoadInt { value, .. }, I::Binary { op, .. }] => {
                integer_arithmetic(*op, n, i64::from(*value))?
            }
            _ => return None,
        };
        let (I::BinaryIntBranch { op, rhs, .. } | I::BinaryIntBranchIf { op, rhs, .. }) = rest[0]
        else {
            return None;
        };
        if integer_condition(op, tested, i64::from(rhs))? != self.when {
            return None;
        }
        Some(match code[usize::from(self.result)] {
            I::Return { .. } => Value::Int(n),
            I::LoadInt { value, .. } => Value::Int(i64::from(value)),
            I::LoadBool { value, .. } => Value::Bool(value),
            I::LoadNull { .. } => Value::Null,
            _ => return None,
        })
    }
}
