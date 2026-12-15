//! Execute compact instructions against a live PHP frame. Register ownership
//! stays with the request, so a call into an extension, a class loader or
//! compiled code sees exactly the same locals. A decline leaves both the
//! registers and source PC unchanged.

use phera_bytecode::{ConstId, RegisterSet, WordOp};
use phera_value::{Value, to_bool};

use crate::calls::registers::Window;
use crate::fast::{self, ScalarStep};

use super::*;

/// A counted handle is local to its heap. Only immediate values can cross
/// from the request's registers to the word arithmetic kernels directly.
#[inline(always)]
fn number(slot: &Option<Value>) -> Option<WordVal> {
    match slot {
        Some(Value::Int(n)) => WordVal::int48(*n),
        Some(Value::Float(n)) if !n.is_nan() => Some(WordVal::float(*n)),
        _ => None,
    }
}

impl WordVm<'_> {
    /// Keep the full scalar match out of the compact loop. This covers
    /// wide instructions and scalar operations the word kernels declined.
    /// The request loop handles guards and indexed reads separately.
    #[inline(never)]
    pub(crate) fn remaining_scalar<const GUARDED: bool>(
        instruction: &I,
        regs: &mut Window,
        ip: &mut usize,
    ) -> ScalarStep {
        fast::scalar_step::<GUARDED, _>(instruction, regs, ip)
    }

    /// The hosted mode uses the original instruction offsets, including at
    /// a resume in the middle of a method call. The host handles everything
    /// that can suspend or needs a PHP diagnostic. `None` asks the original
    /// scalar handler to try, `Fallback` goes directly to the host step.
    #[inline(always)]
    pub(crate) fn hosted_step<const GUARDED: bool>(
        op: &WordOp,
        regs: &mut Window,
        ip: &mut usize,
        receiver: impl FnOnce() -> Option<Value>,
        literal: impl FnOnce(ConstId) -> Option<Value>,
    ) -> Option<ScalarStep> {
        const THIS_OR_NULL: u8 = W::ThisOrNull as u8;
        const GUARD_BUILTIN: u8 = W::GuardBuiltin as u8;
        let dst = Reg(u16::from(op.a));
        let a = usize::from(op.a);
        let b = usize::from(op.b);
        let value = match op.op {
            NOP => return Some(ScalarStep::Complete),
            LOAD_INT => return Some(fast::store_integer::<GUARDED, _>(regs, dst, op.imm.into())),
            FETCH_THIS | THIS_OR_NULL => receiver()?,
            LOAD_NULL => Value::Null,
            LOAD_BOOL => Value::Bool(op.b != 0),
            LOAD_CONST | ASSIGN_CONST => {
                if op.op == ASSIGN_CONST && matches!(regs[a], Some(Value::Reference(_))) {
                    return Some(ScalarStep::Fallback);
                }
                literal(ConstId(op.imm as u32))?
            }
            CLEAR_SET => {
                let set = RegisterSet {
                    first: Reg((op.imm >> 8) as u16),
                    others: u32::from_le_bytes([op.a, op.b, op.c, op.imm as u8]),
                };
                return Some(fast::clear_set::<GUARDED, _>(set, regs, ip));
            }
            MOVE | ASSIGN => {
                if op.op == ASSIGN && matches!(regs[a], Some(Value::Reference(_))) {
                    return None;
                }
                fast::duplicate(&regs[b].as_ref()?.deref())
            }
            ASSIGN_TAKE => {
                if matches!(regs[a], Some(Value::Reference(_)))
                    || matches!(regs[b], Some(Value::Reference(_)))
                {
                    return None;
                }
                regs[b].take()?
            }
            CLEAR => {
                let slot = &mut regs[a];
                if GUARDED && fast::owns_heap_values(slot) {
                    return Some(fast::clear(slot));
                }
                fast::write_slot(slot, None);
                return Some(ScalarStep::Complete);
            }
            JUMP => {
                *ip = op.imm as u32 as usize;
                return Some(ScalarStep::Complete);
            }
            JUMP_IF | JUMP_IF_NOT | JUMP_IF_NULL | JUMP_IF_NOT_NULL => {
                let condition = regs[a].as_ref()?;
                let take = if matches!(op.op, JUMP_IF | JUMP_IF_NOT) {
                    to_bool(condition) == (op.op == JUMP_IF)
                } else {
                    condition.deref().is_null() == (op.op == JUMP_IF_NULL)
                };
                if take {
                    *ip = op.imm as u32 as usize;
                }
                return Some(ScalarStep::Complete);
            }
            BINARY | BINARY_INT => {
                let left = number(&regs[b])?;
                let (operator, right) = if op.op == BINARY_INT {
                    (op.c, WordVal::small(op.imm))
                } else {
                    (op.imm as u8, number(&regs[usize::from(op.c)])?)
                };
                let result = arithmetic(operator, left, right);
                if result.is_int48() {
                    return Some(fast::store_integer::<GUARDED, _>(
                        regs,
                        dst,
                        result.small_int(),
                    ));
                }
                if result.is_float() && !result.is_nan() {
                    Value::Float(result.as_float())
                } else if left.both_int48(right) && HOLDS[operator as usize] != 0 {
                    Value::Bool(HOLDS[operator as usize] & order_small(left, right) != 0)
                } else {
                    return None;
                }
            }
            // Only these opcodes still have work in the scalar loop.
            // Wide is deliberately conservative, including large jumps.
            WIDE | GUARD_BUILTIN | FETCH_INDEX | UNSET_LOCAL | APPEND_LOCAL | BUILTIN_UNARY
            | NAMESPACED_BUILTIN | UNARY | BINARY_INT_BRANCH | BINARY_INT_BRANCH_IF
            | BINARY_BRANCH | BINARY_BRANCH_IF | ASSIGN_OP | ASSIGN_OP_TAKE | INC_DEC_LOCAL
            | INC_LOCAL_JUMP => return None,
            // Calls, returns and all other non-scalar operations go directly
            // to the request handler, including future non-scalar opcodes.
            _ => return Some(ScalarStep::Fallback),
        };
        Some(fast::store::<GUARDED, _>(regs, dst, value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phera_bytecode::{BinaryOp, Instruction, Target};

    #[test]
    fn arithmetic_declines_before_an_overflowing_write() {
        let mut regs: Window = [const { None }; 256];
        let mut ip = 7;
        let op = WordOp::encode(
            Instruction::BinaryInt {
                op: BinaryOp::Add,
                dst: Reg(0),
                lhs: Reg(0),
                rhs: 1,
            },
            &mut Vec::new(),
        );
        let max = (1_i64 << 47) - 1;
        regs[0] = Some(Value::Int(max - 1));
        assert!(matches!(
            WordVm::hosted_step::<false>(&op, &mut regs, &mut ip, || None, |_| None),
            Some(ScalarStep::Complete)
        ));
        assert!(matches!(regs[0], Some(Value::Int(n)) if n == max));
        assert!(WordVm::hosted_step::<false>(&op, &mut regs, &mut ip, || None, |_| None).is_none());
        assert!(matches!(regs[0], Some(Value::Int(n)) if n == max));
        assert_eq!(ip, 7);
    }

    #[test]
    fn a_branch_resumes_at_the_original_pc_or_declines_undefined() {
        let mut regs: Window = [const { None }; 256];
        let mut ip = 91;
        let op = WordOp::encode(
            Instruction::JumpIfNotNull {
                value: Reg(255),
                target: Target(42),
            },
            &mut Vec::new(),
        );
        assert!(WordVm::hosted_step::<true>(&op, &mut regs, &mut ip, || None, |_| None).is_none());
        assert_eq!(ip, 91);
        regs[255] = Some(Value::Bool(false));
        assert!(matches!(
            WordVm::hosted_step::<true>(&op, &mut regs, &mut ip, || None, |_| None),
            Some(ScalarStep::Complete)
        ));
        assert_eq!(ip, 42);
    }
}
