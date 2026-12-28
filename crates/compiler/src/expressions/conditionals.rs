//! Lower AST expression constructs to IR while preserving PHP evaluation order.

use phera_ast as ast;
use phera_bytecode::Reg;

use crate::ir::{Constant, Instruction, Target, Unary};
use crate::{CompileError, Compiler};

impl Compiler<'_> {
    /// Convert the evaluated operand using PHP cast semantics.
    pub(crate) fn compile_cast(
        &mut self,
        kind: &ast::CastKind,
        operand: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let operator = match kind {
            ast::CastKind::Int => Unary::Int,
            ast::CastKind::Float => Unary::Float,
            ast::CastKind::String => Unary::String,
            ast::CastKind::Bool => Unary::Bool,
            ast::CastKind::Array => Unary::Array,
            ast::CastKind::Object => Unary::Object,
            _ => return Err(self.error("Cast not supported yet", line)),
        };
        let mark = self.temporaries_start();
        let start = self.position();
        let src = self.compile_expression(operand)?;
        if operator == Unary::Int
            && let [
                Instruction::Load {
                    destination,
                    constant,
                },
            ] = &self.function.instructions[start..]
            && *destination == src
            && let Some(value) = self.function.constants.get_mut(*constant)
            && let Constant::Bool(boolean) = value
        {
            *value = Constant::Int(i64::from(*boolean));
            let _ = self.temporaries_since(mark);
            return Ok(src);
        }
        let dst = self.operator_destination(mark, src)?;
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

    /// Evaluate only the selected branch, retaining shorthand ternary values.
    pub(crate) fn compile_ternary(
        &mut self,
        condition: &ast::Expression,
        then: &Option<Box<ast::Expression>>,
        otherwise: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        if let Some(then_expression) = then {
            let dst = self.allocate_register()?;
            // Both branches write `dst`, so the condition branches directly.
            let mark = self.temporaries_start();
            let jumps = self.compile_condition(condition, false, line)?;
            let decided = self.temporaries_since(mark);
            let frees = super::conditions::makes_a_value(condition);
            if frees {
                self.release_condition(&decided, line);
            }
            self.compile_arm(dst, then_expression, line)?;
            let end = self.emit(Instruction::Jump(Target(0)), line);
            for jump in &jumps {
                self.patch(*jump, self.position());
            }
            if frees {
                self.release_condition(&decided, line);
            }
            self.compile_arm(dst, otherwise, line)?;
            self.patch(end, self.position());
            return Ok(dst);
        }
        // `$condition ?: $otherwise` keeps the condition's own value, in the
        // register that got it: a second copy would keep an object alive.
        let dst = self.compile_expression(condition)?;
        let jump = self.emit(
            Instruction::Branch {
                value: dst,
                target: Target(0),
                when: true,
            },
            line,
        );
        self.compile_arm(dst, otherwise, line)?;
        self.patch(jump, self.position());
        Ok(dst)
    }

    /// One arm of `?:` or `??`: its value goes to `dst`, and nothing keeps
    /// another copy of an object that the arm made.
    pub(super) fn compile_arm(
        &mut self,
        dst: Reg,
        arm: &ast::Expression,
        line: usize,
    ) -> Result<(), CompileError> {
        // A literal has no operands to release. Load it directly into
        // the register shared by the arms, even across a branch target.
        if matches!(arm.kind, ast::ExpressionKind::Literal(_))
            && let Some(value) = crate::helpers::constant(arm)
        {
            self.load_literal(dst, value, self.lines.line(arm.span.start));
            return Ok(());
        }
        let mark = self.temporaries_start();
        let (source, line) = if let Some(local) = self.compiled_variable(arm)? {
            // Read the variable straight into `dst`, on its own line.
            (local, self.lines.line(arm.span.start))
        } else {
            (self.compile_expression(arm)?, line)
        };
        self.emit(
            Instruction::Move {
                destination: dst,
                source,
            },
            line,
        );
        if super::conditions::makes_a_value(arm) {
            self.release_call_operands(mark, dst, line);
        } else {
            let _ = self.temporaries_since(mark);
        }
        Ok(())
    }

    /// Where an operator that replaces its operand puts its result. When the
    /// operand may be the last copy of an object it goes to the same register,
    /// so that `$b = !new A;` destroys the `A` before it assigns `$b`.
    pub(crate) fn operator_destination(
        &mut self,
        start: super::operand_release::TemporariesStart,
        operand: Reg,
    ) -> Result<Reg, CompileError> {
        if self.result_may_own(start, operand) {
            return Ok(operand);
        }
        self.allocate_register()
    }

    /// An evaluated string can observe and modify any caller variable.
    pub(crate) fn compile_eval(&mut self, code: &ast::Expression) -> Result<Reg, CompileError> {
        self.function.dynamic_scope = true;
        let source = self.compile_expression(code)?;
        let destination = self.allocate_register()?;
        // Zend emits eval after visiting its operand. Heredoc's first string
        // token starts after the opener, unlike an ordinary quoted literal.
        let text = self
            .source
            .get(code.span.start..code.span.end)
            .unwrap_or_default();
        let content = text
            .strip_prefix(b"b")
            .or_else(|| text.strip_prefix(b"B"))
            .unwrap_or(text);
        let line = self.lines.line(code.span.start) + usize::from(content.starts_with(b"<<<"));
        self.emit(
            Instruction::Eval {
                destination,
                source,
            },
            line,
        );
        Ok(destination)
    }

    /// Includes need dynamic scope because included code sees local variables.
    pub(crate) fn compile_include(
        &mut self,
        kind: &ast::IncludeKind,
        path: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        self.function.dynamic_scope = true;
        let path = self.compiled_operand(path)?;
        let dst = self.allocate_register()?;
        self.emit(
            Instruction::Include {
                destination: dst,
                path,
                once: matches!(
                    kind,
                    ast::IncludeKind::IncludeOnce | ast::IncludeKind::RequireOnce
                ),
                required: matches!(
                    kind,
                    ast::IncludeKind::Require | ast::IncludeKind::RequireOnce
                ),
            },
            line,
        );
        Ok(dst)
    }

    /// Print the expression and produce PHP print's integer result.
    pub(crate) fn compile_print(
        &mut self,
        expression: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let register = self.compile_expression(expression)?;
        self.emit(Instruction::Echo(register), line);
        self.literal(Constant::Int(1), line)
    }
}
