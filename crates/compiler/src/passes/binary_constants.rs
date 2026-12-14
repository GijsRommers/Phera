//! A comparison with a literal of the file reads the literal where it is,
//! instead of a load into a temporary just before it.
//!
//! ```php
//! if ($char === '[') { ... }
//! ```
//!
//! ```text
//! before                              after
//! LoadConst r7, const#3               BinaryConstBranch === $char, const#3 (r7), @x
//! BinaryBranch === $char, r7, @x
//! ```
//!
//! The literals left at this point are strings, floats and integers too
//! wide for an immediate (see `use_immediate_literals`). The temporary is
//! read nowhere after the comparison, on either way out of it; the general
//! handler still loads the literal into it and compares as `BinaryBranch`
//! does. A literal on the left of an equality is compared from the right,
//! which is the same comparison: reading the register is the one thing the
//! two operands do that a program could see.

use phera_bytecode::{BinaryOp, Function, Instruction};

use crate::passes::integer_operands::dead_after_jump;

/// Fold the literal loads of one function's comparison branches.
pub(crate) fn rewrite(function: &mut Function) {
    if !function
        .instructions
        .iter()
        .any(|instruction| matches!(instruction, Instruction::LoadConst { .. }))
    {
        return;
    }
    let entries = crate::passes::native_sites::entries(function);
    let locals = function.locals.len();
    let mut changed = false;
    for branch in 1..function.instructions.len() {
        let Instruction::LoadConst { dst, constant } = function.instructions[branch - 1] else {
            continue;
        };
        let (op, lhs, rhs, target, when) = match function.instructions[branch] {
            Instruction::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            } => (op, lhs, rhs, target, false),
            Instruction::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => (op, lhs, rhs, target, true),
            _ => continue,
        };
        let symmetric = matches!(
            op,
            BinaryOp::Equal | BinaryOp::NotEqual | BinaryOp::Identical | BinaryOp::NotIdentical
        );
        let lhs = match (lhs == dst, rhs == dst) {
            (false, true) => lhs,
            (true, false) if symmetric => rhs,
            _ => continue,
        };
        if dst.index() < locals
            || entries.contains(&branch)
            || function.lines.get(branch - 1) != function.lines.get(branch)
            || !dead_after_jump(function, branch, dst, target)
        {
            continue;
        }
        function.instructions[branch - 1] = Instruction::Nop;
        function.instructions[branch] = if when {
            Instruction::BinaryConstBranchIf {
                op,
                lhs,
                rhs: dst,
                constant,
                target,
            }
        } else {
            Instruction::BinaryConstBranch {
                op,
                lhs,
                rhs: dst,
                constant,
                target,
            }
        };
        changed = true;
    }
    if changed {
        crate::passes::takes::remove_nops(function);
    }
}

#[cfg(test)]
mod tests {
    use phera_bytecode::{BinaryOp, Instruction};

    fn function(source: &str) -> phera_bytecode::Function {
        crate::compile_bytes(source.as_bytes(), "constants.php")
            .expect("compiles")
            .functions
            .into_iter()
            .find(|function| function.name == "f")
            .expect("function")
    }

    #[test]
    fn a_string_literal_is_compared_where_it_is() {
        let function = function(
            "<?php function f($c) { if ($c === '[') { return 1; } if ('x' == $c) { return 2; } return 3; }",
        );
        let branches: Vec<_> = function
            .instructions
            .iter()
            .filter_map(|instruction| match *instruction {
                Instruction::BinaryConstBranch { op, lhs, .. } => Some((op, lhs.0)),
                _ => None,
            })
            .collect();
        assert_eq!(
            branches,
            vec![(BinaryOp::Identical, 0), (BinaryOp::Equal, 0)]
        );
        assert!(
            !function
                .instructions
                .iter()
                .any(|instruction| matches!(instruction, Instruction::LoadConst { .. }))
        );
    }

    #[test]
    fn an_ordering_with_the_literal_on_the_left_keeps_its_load() {
        let function = function("<?php function f($c) { if ('m' < $c) { return 1; } return 2; }");
        assert!(
            !function
                .instructions
                .iter()
                .any(|instruction| matches!(instruction, Instruction::BinaryConstBranch { .. }))
        );
    }
}
