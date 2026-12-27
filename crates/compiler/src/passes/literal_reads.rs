//! Marks the literals that only the next instruction reads.
//!
//! ```text
//! LoadConst r5, 'name', once        the key goes from the literal table
//! FetchIndex r6 = r4[r5]            to the read, and never through r5
//! ```
//!
//! The mark is about the load alone. The instruction after it stays as it
//! is, so that a jump may land between the two, and so that whoever does not
//! look at the mark runs both as before (see `Instruction::LoadConst`).
//!
//! Run while every reader of a temporary is an instruction of its own:
//! before method sites are formed, whose tables read registers too.

use phera_bytecode::{BinaryOp, Function, Instruction as I};

use super::{
    integer_operands::{dead_after, dead_after_jump},
    operand_regs,
};

pub(super) fn mark(function: &mut Function) {
    for index in 1..function.instructions.len() {
        let I::LoadConst { dst, constant, .. } = function.instructions[index - 1] else {
            continue;
        };
        if dst.index() < function.locals.len() {
            continue;
        }
        let next = function.instructions[index];
        let dead = match next {
            I::Return { .. } => true,
            I::BinaryBranch { target, .. } | I::BinaryBranchIf { target, .. } => {
                reads(function, next, dst) && dead_after_jump(function, index, dst, target)
            }
            // Arithmetic copies its operands anyway, and a number costs no
            // more to copy than to borrow.
            I::Binary {
                op:
                    BinaryOp::Concat
                    | BinaryOp::Identical
                    | BinaryOp::NotIdentical
                    | BinaryOp::Equal
                    | BinaryOp::NotEqual,
                ..
            }
            | I::AssignOp {
                op: BinaryOp::Concat,
                ..
            }
            | I::AssignOpTake {
                op: BinaryOp::Concat,
                ..
            }
            | I::FetchIndex { .. }
            | I::Move { .. } => reads(function, next, dst) && dead_after(function, index, dst),
            _ => false,
        };
        if dead && reads(function, next, dst) {
            function.instructions[index - 1] = I::LoadConst {
                dst,
                constant,
                once: true,
            };
        }
    }
}

fn reads(function: &Function, instruction: I, register: phera_bytecode::Reg) -> bool {
    let mut found = false;
    operand_regs::visit(
        function,
        instruction,
        |read| found |= read == register,
        |_| {},
    ) && found
}

#[cfg(test)]
mod tests {
    use super::*;
    use phera_bytecode::{ConstId, Reg, Target};

    fn marked(rest: Vec<I>) -> bool {
        let mut instructions = vec![I::LoadConst {
            dst: Reg(2),
            constant: ConstId(0),
            once: false,
        }];
        instructions.extend(rest);
        let mut function = Function {
            registers: 6,
            lines: vec![1; instructions.len()],
            instructions: instructions.into(),
            ..Function::default()
        };
        mark(&mut function);
        matches!(function.instructions[0], I::LoadConst { once: true, .. })
    }

    #[test]
    fn a_literal_is_marked_only_when_nothing_else_reads_it() {
        let concat = |lhs, rhs| I::Binary {
            op: BinaryOp::Concat,
            dst: Reg(3),
            lhs: Reg(lhs),
            rhs: Reg(rhs),
        };
        let end = I::Return { src: Reg(3) };
        assert!(marked(vec![concat(1, 2), end]));
        assert!(marked(vec![concat(2, 1), end]));
        assert!(marked(vec![I::Return { src: Reg(2) }]));
        // Not read by the next instruction, or read again later.
        assert!(!marked(vec![concat(1, 4), end]));
        assert!(!marked(vec![concat(1, 2), I::Return { src: Reg(2) }]));
        assert!(!marked(vec![concat(1, 2), concat(3, 2), end]));
    }

    #[test]
    fn both_ways_out_of_a_branch_count() {
        let branch = |fall, jump| {
            marked(vec![
                I::BinaryBranch {
                    op: BinaryOp::Identical,
                    lhs: Reg(1),
                    rhs: Reg(2),
                    target: Target(3),
                },
                I::Return { src: Reg(fall) },
                I::Return { src: Reg(jump) },
            ])
        };
        assert!(branch(1, 1));
        assert!(!branch(2, 1));
        assert!(!branch(1, 2));
    }
}
