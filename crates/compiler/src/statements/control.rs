//! Compile statement constructs into ordered IR and patch their control-flow exits.

use phera_ast as ast;

use crate::expressions::nullsafe::contains_nullsafe;
use crate::ir::{Constant, Instruction, Target};
use crate::policies::DeclarationTiming;
use crate::{CompileError, Compiler, Loop};

impl Compiler<'_> {
    /// Release discarded temporaries after evaluating the expression.
    pub(crate) fn compile_expression_statement(
        &mut self,
        expression: &ast::Expression,
        line: usize,
    ) -> Result<(), CompileError> {
        self.clear_temporaries_after(line, |compiler| {
            // `(void) f();` evaluates the operand and discards it outright.
            if let ast::ExpressionKind::Cast {
                kind: ast::CastKind::Void,
                operand,
            } = &expression.kind
            {
                return compiler.compile_expression(operand).map(drop);
            }
            // A plain local already holds the result. Do not copy it out
            // just to clear it again, including inside try/finally.
            if let ast::ExpressionKind::CompoundAssign {
                operator,
                target,
                value,
            } = &expression.kind
                && matches!(target.kind, ast::ExpressionKind::Variable(_))
                && *operator != ast::BinaryOperator::NullCoalesce
            {
                return compiler
                    .compile_compound_assignment(
                        operator,
                        target,
                        value,
                        compiler.lines.line(expression.span.start),
                        false,
                    )
                    .map(drop);
            }
            compiler.compile_unused_expression(expression)
        })
    }

    /// Evaluates an expression whose value nobody reads: `f();`, or the
    /// steps of a `for`. A call learns that its result is not used.
    pub(crate) fn compile_unused_expression(
        &mut self,
        expression: &ast::Expression,
    ) -> Result<(), CompileError> {
        if matches!(expression.kind, ast::ExpressionKind::MethodCall { .. })
            && contains_nullsafe(expression)
        {
            let line = self.lines.line(expression.span.start);
            return self.compile_unused_nullsafe_call(expression, line);
        }
        if let ast::ExpressionKind::Unary {
            operator: ast::UnaryOperator::ErrorSuppress,
            operand,
        } = &expression.kind
        {
            let line = self.lines.line(expression.span.start);
            self.emit(Instruction::Suppress(true), line);
            self.compile_unused_expression(operand)?;
            self.emit(Instruction::Suppress(false), line);
            return Ok(());
        }
        let result = self.compile_expression(expression)?;
        self.discard_call_result(result);
        Ok(())
    }

    /// Marks the call that has just been compiled, if `result` is a call's.
    pub(crate) fn discard_call_result(&mut self, result: phera_bytecode::Reg) {
        // The call is the last instruction but for the clears of its
        // operands (`expressions::operand_release`).
        let call =
            self.function
                .instructions
                .iter_mut()
                .rev()
                .find(|instruction| match instruction {
                    Instruction::Clear { register } => *register == result,
                    _ => true,
                });
        if let Some(
            Instruction::FinishCall {
                destination,
                result: use_of_result,
            }
            | Instruction::Call {
                destination,
                result: use_of_result,
                ..
            },
        ) = call
            && *destination == result
        {
            *use_of_result = phera_bytecode::CallResult::Discarded;
        }
    }

    /// Evaluate and print each argument in source order.
    pub(crate) fn compile_echo(
        &mut self,
        expressions: &[ast::Expression],
        line: usize,
    ) -> Result<(), CompileError> {
        for expression in expressions {
            // Each item's temporaries are freed once it is printed, as in PHP.
            self.clear_temporaries_after(line, |compiler| {
                let register = compiler.compile_expression(expression)?;
                compiler.emit(Instruction::Echo(register), line);
                Ok(())
            })?;
        }

        Ok(())
    }

    /// Emit literal output outside PHP tags.
    pub(crate) fn compile_inline_html(
        &mut self,
        value: &[u8],
        line: usize,
    ) -> Result<(), CompileError> {
        let register = self.literal(Constant::Bytes(value.to_vec()), line)?;
        self.emit(Instruction::Echo(register), line);

        Ok(())
    }

    /// Test each condition in turn and run the first branch that holds;
    /// every branch then jumps past the rest of the ladder.
    pub(crate) fn compile_if(
        &mut self,
        condition: &ast::Expression,
        then: &[ast::Statement],
        elseifs: &[ast::ElseIf],
        otherwise: &Option<Vec<ast::Statement>>,
        line: usize,
    ) -> Result<(), CompileError> {
        // `if (cond) continue;` as the only branch: the condition branches
        // straight to the loop's continue edge, one instruction per round
        // instead of a branch plus two jumps. Only when a bare `continue`
        // would compile to a bare jump: no running finally between the `if`
        // and the loop, and the innermost context is a loop, not a switch.
        if elseifs.is_empty()
            && otherwise.is_none()
            && let [only] = then
            && let ast::StatementKind::Continue(depth) = &only.kind
            && (*depth == 0 || *depth == 1)
            && let Some(loop_state) = self.loops.last()
            && !matches!(
                loop_state.cleanup,
                Some(crate::statements::exits::LoopCleanup::Switch(_))
            )
            && self
                .finalies
                .iter()
                .all(|scope| scope.loop_depth < self.loops.len())
        {
            let patches = self.compile_condition(condition, true, line)?;
            if let Some(loop_state) = self.loops.last_mut() {
                loop_state.continues.extend(patches);
            }
            return Ok(());
        }
        let branches =
            std::iter::once((condition, then, line)).chain(elseifs.iter().map(|elseif| {
                (
                    &elseif.condition,
                    &elseif.body[..],
                    self.lines.line(elseif.span.start),
                )
            }));
        let mut ends = Vec::new();
        for (condition, body, line) in branches {
            let mark = self.mark_temporaries();
            let start = self.temporaries_start();
            let skips = self.compile_condition(condition, false, line)?;
            let temporaries = self.temporaries_since(start);
            // The condition's values are freed on both ways out, as in PHP.
            self.clear_condition_temporaries(&temporaries, line);
            self.release_temporaries(mark);
            self.block(body, DeclarationTiming::AtExecution)?;
            ends.push(self.emit(Instruction::Jump(Target(0)), line));
            for skip in &skips {
                self.patch(*skip, self.position());
            }
            self.clear_condition_temporaries(&temporaries, line);
        }
        if let Some(body) = otherwise {
            self.block(body, DeclarationTiming::AtExecution)?
        }
        let end = self.position();
        for jump in ends {
            self.patch(jump, end);
        }

        Ok(())
    }

    /// Continue returns to the condition; break exits the body.
    pub(crate) fn compile_while(
        &mut self,
        condition: &ast::Expression,
        body: &[ast::Statement],
        line: usize,
    ) -> Result<(), CompileError> {
        // Bottom-tested rotated loop: one Jump before entry instead of per iteration.
        let jump_to_cond = self.emit(Instruction::Jump(Target(0)), line);
        let body_start = self.position();
        self.loops.push(Loop {
            start: body_start,
            cleanup: None,
            breaks: vec![],
            continues: vec![],
        });
        self.block(body, DeclarationTiming::AtExecution)?;
        let cond_start = self.position();
        self.patch(jump_to_cond, cond_start);
        self.fresh_temporaries();
        let mark = self.temporaries_start();
        let back = self.compile_condition(condition, true, line)?;
        let temporaries = self.temporaries_since(mark);
        let owning = self.condition_owning_temporaries(&temporaries);
        if owning.is_empty() {
            for patch in &back {
                self.patch(*patch, body_start);
            }
        } else {
            for &register in &owning {
                self.emit(Instruction::Clear { register }, line);
            }
            let exit_jump = self.emit(Instruction::Jump(Target(0)), line);
            let taken_clear = self.position();
            for patch in &back {
                self.patch(*patch, taken_clear);
            }
            for &register in &owning {
                self.emit(Instruction::Clear { register }, line);
            }
            self.emit(Instruction::Jump(Target(body_start)), line);
            self.patch(exit_jump, self.position());
        }
        self.loop_end(cond_start);

        Ok(())
    }
}
