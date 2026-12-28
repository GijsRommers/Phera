//! Compile a condition directly as the jumps that decide it.
//!
//! ```php
//! if ($a === $b) { ... }          // BinaryBranch { Identical, $a, $b, else, when: false }
//! while ($k < $n) { ... }         // BinaryIntBranch { Less, $k, $n, end, when: false }
//! if ($a !== null) { ... }        // JumpIfNull { $a, else }
//! if (!$a) { ... }                // JumpIf { $a, else }: no Move, no Unary Not
//! do { ... } while ($a && $b);    // two jumps, no boolean temporaries
//! ```
//!
//! A comparison whose value is used (not only branched on) still compiles to
//! `Binary` as before; this module only runs where the result decides a jump.
//! Operands are evaluated in PHP's order, left to right, whatever form the
//! branch takes, and an undefined variable still warns on the line PHP puts
//! the warning on.

use phera_ast as ast;
use phera_bytecode::{FetchMode, Reg};

use crate::ir::{Constant, Instruction, Target, Unary};
use crate::{CompileError, Compiler, binary, constant};

/// The comparison operators: their result is the boolean a branch tests.
fn is_comparison(operator: ast::BinaryOperator) -> bool {
    use ast::BinaryOperator::*;
    matches!(
        operator,
        Equal | NotEqual | Identical | NotIdentical | Less | LessEqual | Greater | GreaterEqual
    )
}

/// The same comparison with its operands swapped: `5 > $a` tests `$a < 5`.
/// Equality and identity are symmetric; the orderings pair up.
fn swapped(operator: ast::BinaryOperator) -> ast::BinaryOperator {
    use ast::BinaryOperator::*;
    match operator {
        Less => Greater,
        LessEqual => GreaterEqual,
        Greater => Less,
        GreaterEqual => LessEqual,
        other => other,
    }
}

/// What becomes of the values that a condition, or one operand of its `&&`
/// and `||`, was computed from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Operand {
    /// Whoever branches clears them on both ways out.
    Last,
    /// Another operand follows: `if (new A && f())` destroys the `A` before
    /// it calls `f()`. A way out that skips the clear leaves them to whoever
    /// branches.
    Before,
    /// The condition gives a boolean value; nobody clears after it.
    Consumed,
}

/// `!`, `&&` and `||`, which hand the condition on to their operands.
fn is_logical(expression: &ast::Expression) -> bool {
    matches!(
        expression.kind,
        ast::ExpressionKind::Binary {
            operator: ast::BinaryOperator::And | ast::BinaryOperator::Or,
            ..
        } | ast::ExpressionKind::Unary {
            operator: ast::UnaryOperator::Not,
            ..
        }
    )
}

/// Whether evaluating `expression` may leave a value that nothing else
/// holds, as a call or `new` does. A variable keeps its own value, and a
/// container keeps the element read from it.
pub(crate) fn makes_a_value(expression: &ast::Expression) -> bool {
    let mut pending = vec![expression];
    while let Some(node) = pending.pop() {
        match &node.kind {
            ast::ExpressionKind::Literal(_)
            | ast::ExpressionKind::Name(_)
            | ast::ExpressionKind::Variable(_)
            | ast::ExpressionKind::ClassConstant { .. }
            | ast::ExpressionKind::StaticProperty { .. }
            | ast::ExpressionKind::MagicConstant(_)
            | ast::ExpressionKind::Assign { .. }
            | ast::ExpressionKind::AssignReference { .. }
            | ast::ExpressionKind::CompoundAssign { .. }
            | ast::ExpressionKind::IncDec { .. } => {}
            ast::ExpressionKind::Index { target, .. }
            | ast::ExpressionKind::Property { target, .. } => pending.push(target),
            ast::ExpressionKind::Unary { operand, .. }
            | ast::ExpressionKind::Cast { operand, .. } => pending.push(operand),
            ast::ExpressionKind::Empty(value) => pending.push(value),
            ast::ExpressionKind::InstanceOf { value, .. } => pending.push(value),
            ast::ExpressionKind::Isset(values) => pending.extend(values),
            ast::ExpressionKind::Binary { left, right, .. } => {
                pending.push(left);
                pending.push(right);
            }
            _ => return true,
        }
    }
    false
}

/// Whether a branch on `expression` reads only variables and literals, so
/// that it leaves no temporary to free.
pub(crate) fn leaves_nothing(expression: &ast::Expression) -> bool {
    let mut pending = vec![expression];
    while let Some(node) = pending.pop() {
        match &node.kind {
            ast::ExpressionKind::Literal(_) | ast::ExpressionKind::Variable(_) => {}
            ast::ExpressionKind::Unary {
                operator: ast::UnaryOperator::Not,
                operand,
            } => pending.push(operand),
            ast::ExpressionKind::Binary {
                operator,
                left,
                right,
            } if is_comparison(*operator)
                || matches!(operator, ast::BinaryOperator::And | ast::BinaryOperator::Or) =>
            {
                pending.push(left);
                pending.push(right);
            }
            ast::ExpressionKind::Binary {
                operator:
                    ast::BinaryOperator::Modulo
                    | ast::BinaryOperator::Subtract
                    | ast::BinaryOperator::Multiply
                    | ast::BinaryOperator::BitwiseAnd,
                left,
                right,
            } => {
                pending.push(left);
                pending.push(right);
            }
            _ => return false,
        }
    }
    true
}

impl Compiler<'_> {
    /// Compile `expression` as the jumps that decide a branch. Every returned
    /// patch position jumps to the caller's target when the expression's
    /// truthiness equals `when`. An operand that short-circuits the other way
    /// is patched past the expression here, so callers only patch what they
    /// were given.
    pub(crate) fn compile_condition(
        &mut self,
        expression: &ast::Expression,
        when: bool,
        line: usize,
    ) -> Result<Vec<usize>, CompileError> {
        self.compile_condition_impl(expression, when, line, Operand::Last)
    }

    pub(super) fn compile_consumed_condition(
        &mut self,
        expression: &ast::Expression,
        when: bool,
        line: usize,
    ) -> Result<Vec<usize>, CompileError> {
        self.compile_condition_impl(expression, when, line, Operand::Consumed)
    }

    fn compile_condition_impl(
        &mut self,
        expression: &ast::Expression,
        when: bool,
        line: usize,
        role: Operand,
    ) -> Result<Vec<usize>, CompileError> {
        if role == Operand::Last || is_logical(expression) || !makes_a_value(expression) {
            return self.compile_decision(expression, when, line, role);
        }
        let start = self.temporaries_start();
        let patches = self.compile_decision(expression, when, line, role)?;
        let temporaries = self.temporaries_since(start);
        self.release_decided(&temporaries, line);
        Ok(patches)
    }

    fn compile_decision(
        &mut self,
        expression: &ast::Expression,
        when: bool,
        line: usize,
        role: Operand,
    ) -> Result<Vec<usize>, CompileError> {
        // What the left operand of `&&` or `||` made dies before the right
        // one runs.
        let before = match role {
            Operand::Consumed => Operand::Consumed,
            Operand::Before | Operand::Last => Operand::Before,
        };
        match &expression.kind {
            ast::ExpressionKind::Binary {
                operator,
                left,
                right,
            } => match operator {
                ast::BinaryOperator::And => {
                    if when {
                        // Jump when both operands hold: a false left one ends it.
                        let left = self.compile_condition_impl(left, false, line, before)?;
                        let right = self.compile_condition_impl(right, true, line, role)?;
                        let after = self.position();
                        for patch in left {
                            self.patch(patch, after);
                        }
                        Ok(right)
                    } else {
                        let mut patches = self.compile_condition_impl(left, false, line, before)?;
                        patches.extend(self.compile_condition_impl(right, false, line, role)?);
                        Ok(patches)
                    }
                }
                ast::BinaryOperator::Or => {
                    if when {
                        let mut patches = self.compile_condition_impl(left, true, line, before)?;
                        patches.extend(self.compile_condition_impl(right, true, line, role)?);
                        Ok(patches)
                    } else {
                        // Jump when neither holds: a true left one ends it.
                        let left = self.compile_condition_impl(left, true, line, before)?;
                        let right = self.compile_condition_impl(right, false, line, role)?;
                        let after = self.position();
                        for patch in left {
                            self.patch(patch, after);
                        }
                        Ok(right)
                    }
                }
                ast::BinaryOperator::NullCoalesce => {
                    if role == Operand::Consumed {
                        self.compile_value_condition(expression, when, line, role)
                    } else {
                        self.compile_coalesce_condition(left, right, when, line)
                    }
                }
                operator
                    if is_comparison(*operator)
                        && !(constant(left).is_some() && constant(right).is_some()) =>
                {
                    self.compile_comparison(*operator, left, right, when, line)
                }
                _ => self.compile_value_condition(expression, when, line, role),
            },
            ast::ExpressionKind::Unary {
                operator: ast::UnaryOperator::Not,
                operand,
            } => self.compile_condition_impl(operand, !when, line, role),
            ast::ExpressionKind::InstanceOf { value, class } => {
                self.compile_instanceof_condition(value, class, when, line)
            }
            ast::ExpressionKind::Isset(values) => self.compile_isset_condition(values, when, line),
            ast::ExpressionKind::Empty(value) => self.compile_empty_condition(value, when, line),
            _ => self.compile_value_condition(expression, when, line, role),
        }
    }

    /// Any other condition: evaluate it, then branch on the value. A plain
    /// local branches on its own register, without the copy a read makes.
    fn compile_value_condition(
        &mut self,
        expression: &ast::Expression,
        when: bool,
        line: usize,
        role: Operand,
    ) -> Result<Vec<usize>, CompileError> {
        if let Some(patches) = self.compile_builtin_condition(expression, when, line)? {
            return Ok(patches);
        }
        let value = if let Some(local) = self.compiled_variable(expression)? {
            // The warning for an undefined local belongs to the variable's
            // own line, where the read that used to precede the branch was.
            let variable_line = self.lines.line(expression.span.start);
            return Ok(vec![self.emit(
                Instruction::Branch {
                    value: local,
                    target: Target(0),
                    when,
                },
                variable_line,
            )]);
        } else {
            let start = (role == Operand::Consumed).then(|| self.temporaries_start());
            let value = self.compile_expression(expression)?;
            if let Some(start) = start {
                let temporaries = self.temporaries_since(start);
                let owning = self.owning_temporaries(&temporaries);
                if owning.contains(&value) {
                    // A boolean operand dies before the next operand runs.
                    self.emit(
                        Instruction::Unary {
                            destination: value,
                            operator: Unary::Bool,
                            source: value,
                        },
                        line,
                    );
                }
                for register in owning.into_iter().filter(|&register| register != value) {
                    self.emit(Instruction::Clear { register }, line);
                }
            }
            value
        };
        Ok(vec![self.emit(
            Instruction::Branch {
                value,
                target: Target(0),
                when,
            },
            line,
        )])
    }

    /// One comparison as a branch: the literal forms ride inside the
    /// instruction, the rest compare two registers.
    fn compile_comparison(
        &mut self,
        operator: ast::BinaryOperator,
        left: &ast::Expression,
        right: &ast::Expression,
        when: bool,
        line: usize,
    ) -> Result<Vec<usize>, CompileError> {
        let left_literal = constant(left);
        let right_literal = constant(right);
        // A plain local on either side reads its own register; the operator's
        // line follows the right operand, as in the expression spine.
        let left_local = self.compiled_variable(left)?;
        let right_local = self.compiled_variable(right)?;
        let operation_line = if left_local.is_some() || right_local.is_some() {
            self.operand_line(right)
        } else {
            line
        };
        // A small integer literal on the right carries inside the instruction.
        if left_literal.is_none()
            && let Some(Constant::Int(value)) = right_literal
            && let Ok(rhs) = i32::try_from(value)
        {
            let lhs = self.condition_operand(left, left_local)?;
            return Ok(vec![
                self.emit(
                    Instruction::BranchCompareInt {
                        operator: binary(operator)
                            .ok_or_else(|| self.error("Operator not supported yet", line))?,
                        left: lhs,
                        rhs,
                        target: Target(0),
                        when,
                    },
                    operation_line,
                ),
            ]);
        }
        // The same literal on the left: compare with the operands swapped.
        if right_literal.is_none()
            && let Some(Constant::Int(value)) = left_literal
            && let Ok(rhs) = i32::try_from(value)
        {
            let operand = self.condition_operand(right, right_local)?;
            return Ok(vec![
                self.emit(
                    Instruction::BranchCompareInt {
                        operator: binary(swapped(operator))
                            .ok_or_else(|| self.error("Operator not supported yet", line))?,
                        left: operand,
                        rhs,
                        target: Target(0),
                        when,
                    },
                    operation_line,
                ),
            ]);
        }
        // `=== null` and `!== null` reuse the null test itself.
        if matches!(
            operator,
            ast::BinaryOperator::Identical | ast::BinaryOperator::NotIdentical
        ) {
            let null_on_right =
                left_literal.is_none() && matches!(right_literal, Some(Constant::Null));
            let null_on_left =
                right_literal.is_none() && matches!(left_literal, Some(Constant::Null));
            if null_on_right || null_on_left {
                let (operand_expression, operand_local) = if null_on_right {
                    (left, left_local)
                } else {
                    (right, right_local)
                };
                let value = self.condition_operand(operand_expression, operand_local)?;
                // `$x === null` jumps when null exactly when `when` holds;
                // `!==` is its negation.
                let jump_when_null = (operator == ast::BinaryOperator::Identical) == when;
                let instruction = if jump_when_null {
                    Instruction::BranchNull {
                        value,
                        target: Target(0),
                        quiet: false,
                    }
                } else {
                    Instruction::BranchNotNull {
                        value,
                        target: Target(0),
                        quiet: false,
                    }
                };
                return Ok(vec![self.emit(instruction, operation_line)]);
            }
        }
        // Any other comparison reads both operands in source order.
        let lhs = self.condition_operand(left, left_local)?;
        let rhs = self.condition_operand(right, right_local)?;
        Ok(vec![
            self.emit(
                Instruction::BranchCompare {
                    operator: binary(operator)
                        .ok_or_else(|| self.error("Operator not supported yet", line))?,
                    left: lhs,
                    right: rhs,
                    target: Target(0),
                    when,
                },
                operation_line,
            ),
        ])
    }

    /// `instanceof` as a condition: one branch instruction, no boolean
    /// temporary. A plain local on the left reads its own register.
    fn compile_instanceof_condition(
        &mut self,
        value: &ast::Expression,
        class: &ast::Expression,
        when: bool,
        line: usize,
    ) -> Result<Vec<usize>, CompileError> {
        let source = if let Some(local) = self.compiled_variable(value)? {
            local
        } else {
            self.compile_expression(value)?
        };
        if matches!(class.kind, ast::ExpressionKind::Name(_)) {
            let class = self.object_class_name(class, line)?;
            Ok(vec![self.emit(
                Instruction::BranchInstanceOf {
                    source,
                    class,
                    target: Target(0),
                    when,
                },
                line,
            )])
        } else {
            let class = self.compile_expression(class)?;
            Ok(vec![self.emit(
                Instruction::BranchDynamicInstanceOf {
                    source,
                    class,
                    target: Target(0),
                    when,
                },
                line,
            )])
        }
    }

    /// `isset(...)` as a condition: the quiet isset reads branch directly;
    /// no boolean is materialized. `when == false` jumps when any value is
    /// null (not set); `when == true` jumps when all are set.
    fn compile_isset_condition(
        &mut self,
        values: &[ast::Expression],
        when: bool,
        line: usize,
    ) -> Result<Vec<usize>, CompileError> {
        if !when {
            let mut patches = Vec::with_capacity(values.len());
            for value in values {
                let mark = self.mark_temporaries();
                let (value, quiet) = self.null_tested(value, FetchMode::Isset)?;
                patches.push(self.emit(
                    Instruction::BranchNull {
                        value,
                        target: Target(0),
                        quiet,
                    },
                    line,
                ));
                self.release_temporaries(mark);
            }
            return Ok(patches);
        }
        if let [value] = values {
            let mark = self.mark_temporaries();
            let (value, quiet) = self.null_tested(value, FetchMode::Isset)?;
            let branch = self.emit(
                Instruction::BranchNotNull {
                    value,
                    target: Target(0),
                    quiet,
                },
                line,
            );
            self.release_temporaries(mark);
            return Ok(vec![branch]);
        }
        let mut ends = Vec::with_capacity(values.len());
        for value in values {
            let mark = self.mark_temporaries();
            let (value, quiet) = self.null_tested(value, FetchMode::Isset)?;
            ends.push(self.emit(
                Instruction::BranchNull {
                    value,
                    target: Target(0),
                    quiet,
                },
                line,
            ));
            self.release_temporaries(mark);
        }
        let jump = self.emit(Instruction::Jump(Target(0)), line);
        let after = self.position();
        for end in ends {
            self.patch(end, after);
        }
        Ok(vec![jump])
    }

    /// What a null test of `isset()` or `??` reads: a variable where it is,
    /// and anything else in a temporary, from a quiet read. Also says whether
    /// the test itself has to be quiet, about a variable without a value.
    pub(super) fn null_tested(
        &mut self,
        expression: &ast::Expression,
        mode: FetchMode,
    ) -> Result<(Reg, bool), CompileError> {
        match self.compiled_variable(expression)? {
            Some(local) => Ok((local, true)),
            None => Ok((self.quiet_access(expression, mode)?, false)),
        }
    }

    /// `empty(...)` as a condition: the quiet empty read branches on the
    /// inverted truthiness directly, without the `Unary Not`. A variable is
    /// tested where it is: for null first, which does not warn when it has no
    /// value.
    fn compile_empty_condition(
        &mut self,
        value: &ast::Expression,
        when: bool,
        line: usize,
    ) -> Result<Vec<usize>, CompileError> {
        let (value, is_local) = self.null_tested(value, FetchMode::Empty)?;
        let null = is_local.then(|| {
            self.emit(
                Instruction::BranchNull {
                    value,
                    target: Target(0),
                    quiet: true,
                },
                line,
            )
        });
        let decided = self.emit(
            Instruction::Branch {
                value,
                target: Target(0),
                when: !when,
            },
            line,
        );
        match null {
            Some(null) if when => Ok(vec![null, decided]),
            Some(null) => {
                self.patch(null, self.position());
                Ok(vec![decided])
            }
            None => Ok(vec![decided]),
        }
    }

    /// `??` as a condition: when the left is set and not null, its truthiness
    /// decides and the right side is not evaluated; otherwise the right side
    /// is the condition.
    fn compile_coalesce_condition(
        &mut self,
        left: &ast::Expression,
        right: &ast::Expression,
        when: bool,
        line: usize,
    ) -> Result<Vec<usize>, CompileError> {
        let (value, quiet) = self.null_tested(left, FetchMode::Quiet)?;
        let to_right = self.emit(
            Instruction::BranchNull {
                value,
                target: Target(0),
                quiet,
            },
            line,
        );
        let mut patches = vec![self.emit(
            Instruction::Branch {
                value,
                target: Target(0),
                when,
            },
            line,
        )];
        // A set left side that did not branch decides the condition too:
        // the right side is not evaluated.
        let decided = self.emit(Instruction::Jump(Target(0)), line);
        self.patch(to_right, self.position());
        patches.extend(self.compile_condition(right, when, line)?);
        self.patch(decided, self.position());
        Ok(patches)
    }

    /// One comparison operand: a plain local's register, a literal's load, or
    /// the expression's own code, in PHP's evaluation order.
    fn condition_operand(
        &mut self,
        expression: &ast::Expression,
        local: Option<Reg>,
    ) -> Result<Reg, CompileError> {
        if let Some(local) = local {
            return Ok(local);
        }
        if let Some(value) = constant(expression) {
            let line = self.lines.line(expression.span.start);
            return self.literal(value, line);
        }
        self.compile_expression(expression)
    }
}
