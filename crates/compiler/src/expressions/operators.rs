//! Lower AST expression constructs to IR while preserving PHP evaluation order.

use phera_ast as ast;
use phera_bytecode::Reg;

use crate::ir::{Argument, Constant, Instruction, Target, Unary};
use crate::{CompileError, Compiler};

impl Compiler<'_> {
    /// Preserve the value selected by prefix or postfix increment.
    pub(crate) fn compile_increment(
        &mut self,
        target: &ast::Expression,
        mode: phera_bytecode::IncDec,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let place = self.place(target)?;
        let dst = self.allocate_register()?;
        self.emit(
            Instruction::IncPlace {
                destination: dst,
                place,
                mode,
            },
            line,
        );
        Ok(dst)
    }

    /// Evaluate the pipe input before its callable.
    pub(crate) fn compile_pipe(
        &mut self,
        left: &ast::Expression,
        right: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let value = self.compile_expression(left)?;
        if self.start_scope_pipe(value, right, line) {
            return self.finish_call(Vec::new(), line);
        }
        let name = self.compile_expression(right)?;
        let dst = self.allocate_register()?;
        self.emit(
            Instruction::Call {
                result: phera_bytecode::CallResult::Used,
                destination: dst,
                name,
                fallback: None,
                arguments: vec![Argument {
                    source: crate::ir::ArgumentSource::Value(value),
                    name: None,
                    spread: false,
                    of_call: false,
                }],
            },
            line,
        );
        Ok(dst)
    }

    /// Skip the right operand according to PHP short-circuit rules.
    pub(crate) fn compile_short_circuit(
        &mut self,
        operator: &ast::BinaryOperator,
        left: &ast::Expression,
        right: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let lhs = if *operator == ast::BinaryOperator::NullCoalesce {
            self.quiet(left)?
        } else {
            self.compile_expression(left)?
        };
        self.compile_short_circuit_step(*operator, lhs, right, line)
    }

    /// Evaluate one deferred chain operand without recursing down the left spine.
    pub(super) fn compile_short_circuit_step(
        &mut self,
        operator: ast::BinaryOperator,
        dst: Reg,
        right: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let branch = if operator == ast::BinaryOperator::NullCoalesce {
            Instruction::BranchNotNull {
                value: dst,
                target: Target(0),
            }
        } else {
            Instruction::Branch {
                value: dst,
                target: Target(0),
                when: operator == ast::BinaryOperator::Or,
            }
        };
        let jump = self.emit(branch, line);
        let (source, move_line) = if operator == ast::BinaryOperator::NullCoalesce
            && let Some(local) = self.compiled_variable(right)?
        {
            // The previous branch proved the destination null. Read the
            // fallback local straight into it, with the local's warning line.
            (local, self.lines.line(right.span.start))
        } else {
            (self.compile_expression(right)?, line)
        };
        self.emit(
            Instruction::Move {
                destination: dst,
                source,
            },
            move_line,
        );
        self.patch(jump, self.position());
        if operator != ast::BinaryOperator::NullCoalesce {
            self.emit(
                Instruction::Unary {
                    destination: dst,
                    operator: Unary::Bool,
                    source: dst,
                },
                line,
            );
        }
        Ok(dst)
    }

    /// A boolean result uses the same short-circuit branches as a condition.
    pub(super) fn compile_boolean_value(
        &mut self,
        expression: &ast::Expression,
        short_circuit_value: bool,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let dst = self.literal(Constant::Bool(short_circuit_value), line)?;
        let branches = self.compile_consumed_condition(expression, short_circuit_value, line)?;
        self.load_literal(dst, Constant::Bool(!short_circuit_value), line);
        for branch in branches {
            self.patch(branch, self.position());
        }
        Ok(dst)
    }

    /// Bracket suppressed expressions with silence instructions.
    pub(crate) fn compile_unary(
        &mut self,
        operator: &ast::UnaryOperator,
        operand: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        if *operator == ast::UnaryOperator::ErrorSuppress {
            self.emit(Instruction::Suppress(true), line);
            let register = self.compile_expression(operand)?;
            self.emit(Instruction::Suppress(false), line);
            return Ok(register);
        }
        let src = self.compile_expression(operand)?;
        let dst = self.allocate_register()?;
        let operator = match operator {
            ast::UnaryOperator::Plus => Unary::Plus,
            ast::UnaryOperator::Minus => Unary::Minus,
            ast::UnaryOperator::Not => Unary::Not,
            _ => Unary::BitwiseNot,
        };
        self.emit(
            Instruction::Unary {
                destination: dst,
                operator,
                source: src,
            },
            line,
        );
        Ok(dst)
    }
}
