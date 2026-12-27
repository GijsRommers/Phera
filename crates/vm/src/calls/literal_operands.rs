//! A literal used where it is loaded.
//!
//! ```php
//! if ($row['kind'] === 'a') { $line .= ', '; }
//! ```
//!
//! Each of the three literals here is loaded into a temporary that only the
//! next instruction reads, which the compiler marks (`LoadConst`'s `once`).
//! The loops then run that instruction together with the load, on the
//! literal in the file's table: no copy of it, no register to write and
//! overwrite, and one dispatch for the two.
//!
//! What this cannot finish without the VM is a plain load, and the next
//! instruction then runs at its own place, with nothing done before.

use phera_bytecode::{BinaryOp, Instruction, Reg, Target};
use phera_value::{KeyRef, Value};

use crate::calls::registers::Tail;
use crate::fast::{
    ScalarStep, assign_literal, duplicate, holds_plain, null_test, read_element, store,
};
use crate::fast_values::{append_operand, binary_condition, plain_binary};

/// `LoadConst` of `literal` into `register`, or `AssignConst` when it is a
/// variable. `ip` is the next instruction of `code`.
#[inline(always)]
pub(super) fn literal_step<const GUARDED: bool, const FIXED: bool>(
    literal: &Value,
    (register, once): (Reg, bool),
    code: &[Instruction],
    slots: &mut Tail<'_, FIXED>,
    ip: &mut usize,
) -> ScalarStep {
    if once {
        let (step, next) =
            with_reader::<GUARDED, _>(literal, register, code, &mut slots.lent(), *ip);
        *ip = next;
        return step;
    }
    assign_literal::<GUARDED, _>(slots, register, literal)
}

/// Runs the instruction at `ip`, the only reader of `register`, on
/// `literal`, and says where the loop goes on.
#[inline(never)]
fn with_reader<const GUARDED: bool, const FIXED: bool>(
    literal: &Value,
    register: Reg,
    code: &[Instruction],
    slots: &mut Tail<'_, FIXED>,
    ip: usize,
) -> (ScalarStep, usize) {
    // The load would release what the register holds: only a value that has
    // nothing to release can stay in it.
    let stays = slots.slot(register).is_some_and(|slot| holds_plain(&slot));
    if stays && let Some(instruction) = code.get(ip) {
        let step = match *instruction {
            Instruction::FetchIndex {
                dst,
                base,
                index,
                mode,
                ..
            } if index == register && base != register => {
                if !mode.warns() {
                    let read = quiet_read::<GUARDED, _>(literal, (dst, base), code, slots, ip + 1);
                    if let Some(done) = read {
                        return done;
                    }
                    ScalarStep::Fallback
                } else {
                    read::<GUARDED, _>(literal, (dst, base), slots)
                }
            }
            Instruction::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            } => match condition(literal, register, (op, lhs, rhs), slots) {
                Some(holds) => return (ScalarStep::Complete, branch(!holds, target, ip + 1)),
                None => ScalarStep::Fallback,
            },
            Instruction::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => match condition(literal, register, (op, lhs, rhs), slots) {
                Some(holds) => return (ScalarStep::Complete, branch(holds, target, ip + 1)),
                None => ScalarStep::Fallback,
            },
            Instruction::Binary { op, dst, lhs, rhs } => {
                binary::<GUARDED, _>(literal, register, (op, dst, lhs, rhs), slots)
            }
            Instruction::AssignOp { op, local, src }
            | Instruction::AssignOpTake { op, local, src }
                if src == register && local != register =>
            {
                assign_operator::<GUARDED, _>(literal, (op, local), slots)
            }
            Instruction::Move { dst, src } if src == register && dst != register => {
                store::<GUARDED, _>(slots, dst, duplicate(literal))
            }
            _ => ScalarStep::Fallback,
        };
        if step != ScalarStep::Fallback {
            return (step, ip + 1);
        }
    }
    let step = store::<GUARDED, _>(slots, register, duplicate(literal));
    (step, ip)
}

#[inline(always)]
fn branch(jumps: bool, target: Target, next: usize) -> usize {
    match jumps {
        true => target.index(),
        false => next,
    }
}

/// `$base[literal]` of an element that is there.
#[inline(always)]
fn read<const GUARDED: bool, const FIXED: bool>(
    literal: &Value,
    (destination, base): (Reg, Reg),
    slots: &mut Tail<'_, FIXED>,
) -> ScalarStep {
    let value = {
        let (Some(Value::Array(array)), Some(key)) = (slots.stored(base), KeyRef::of(literal))
        else {
            return ScalarStep::Fallback;
        };
        match key.get(array) {
            None => return ScalarStep::Fallback,
            Some(Value::Reference(cell)) => duplicate(&cell.borrow()),
            Some(value) => duplicate(value),
        }
    };
    store::<GUARDED, _>(slots, destination, value)
}

/// `isset($base[literal])` or `$base[literal] ?? $other`, with the null test
/// after it (see `crate::fast::quiet_index_step`).
#[inline(always)]
fn quiet_read<const GUARDED: bool, const FIXED: bool>(
    literal: &Value,
    (destination, base): (Reg, Reg),
    code: &[Instruction],
    slots: &mut Tail<'_, FIXED>,
    after: usize,
) -> Option<(ScalarStep, usize)> {
    let test = null_test(code, after, destination, slots);
    let (value, next) = read_element(slots, (base, literal), test, code, after)?;
    let step = match value {
        Some(value) => store::<GUARDED, _>(slots, destination, value),
        None => ScalarStep::Complete,
    };
    Some((step, next))
}

/// Whether a comparison with the literal on one side holds. A string is the
/// same as an interned literal at the same address, or with the same text.
#[inline(always)]
fn condition<const FIXED: bool>(
    literal: &Value,
    register: Reg,
    (operator, lhs, rhs): (BinaryOp, Reg, Reg),
    slots: &Tail<'_, FIXED>,
) -> Option<bool> {
    let (left, right) = operands(literal, register, (lhs, rhs), slots)?;
    let same = match (left, right) {
        (Value::InternedStr(left), Value::InternedStr(right)) => std::ptr::eq(*left, *right),
        _ => return binary_condition(operator, left, right),
    };
    match operator {
        BinaryOp::Identical => Some(same),
        BinaryOp::NotIdentical => Some(!same),
        _ => binary_condition(operator, left, right),
    }
}

/// The two operands of an instruction that reads the literal's register
/// once. `None` for a PHP reference and a variable without a value.
#[inline(always)]
fn operands<'v, const FIXED: bool>(
    literal: &'v Value,
    register: Reg,
    (lhs, rhs): (Reg, Reg),
    slots: &'v Tail<'_, FIXED>,
) -> Option<(&'v Value, &'v Value)> {
    let (other, first) = match (lhs == register, rhs == register) {
        (false, true) => (lhs, false),
        (true, false) => (rhs, true),
        _ => return None,
    };
    let other = slots.stored(other)?;
    if other.is_reference() {
        return None;
    }
    Some(match first {
        true => (literal, other),
        false => (other, literal),
    })
}

/// `$a . 'literal'`, `'literal' . $a`, `$x * 0.5`.
#[inline(never)]
fn binary<const GUARDED: bool, const FIXED: bool>(
    literal: &Value,
    register: Reg,
    (operator, dst, lhs, rhs): (BinaryOp, Reg, Reg, Reg),
    slots: &mut Tail<'_, FIXED>,
) -> ScalarStep {
    // The text so far, in the register the result goes to.
    if operator == BinaryOp::Concat
        && dst == lhs
        && rhs == register
        && lhs != register
        && let Some(Some(text)) = slots.slot_mut(dst)
        && append_operand(text, literal)
    {
        return ScalarStep::Complete;
    }
    let result = operands(literal, register, (lhs, rhs), slots)
        .and_then(|(left, right)| plain_binary(operator, left, right));
    match result {
        Some(value) => store::<GUARDED, _>(slots, dst, value),
        None => ScalarStep::Fallback,
    }
}

/// `$text .= 'literal'`, `$x *= 0.5`.
#[inline(never)]
fn assign_operator<const GUARDED: bool, const FIXED: bool>(
    literal: &Value,
    (operator, local): (BinaryOp, Reg),
    slots: &mut Tail<'_, FIXED>,
) -> ScalarStep {
    let Some(Some(target)) = slots.slot_mut(local) else {
        return ScalarStep::Fallback;
    };
    // An array's `+=` keeps the array where it is.
    if matches!(target, Value::Reference(_) | Value::Array(_)) {
        return ScalarStep::Fallback;
    }
    if operator == BinaryOp::Concat {
        return match append_operand(target, literal) {
            true => ScalarStep::Complete,
            false => ScalarStep::Fallback,
        };
    }
    match plain_binary(operator, target, literal) {
        Some(value) => store::<GUARDED, _>(slots, local, value),
        None => ScalarStep::Fallback,
    }
}
