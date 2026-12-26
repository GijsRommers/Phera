//! Lower PHP switch cases into ordered comparisons and fallthrough targets.

use phera_ast as ast;
use phera_bytecode::Reg;

use crate::expressions::operand_order::chosen_arm;
use crate::policies::DeclarationTiming;
use crate::{
    CompileError, Compiler, Loop,
    ir::{Binary, Instruction, Target},
};

/// A comparison branch waiting for its case body's instruction position.
struct CaseJump {
    case_index: usize,
    instruction: usize,
}

impl Compiler<'_> {
    /// Comparisons run in source order, then bodies retain PHP fallthrough.
    pub(crate) fn compile_switch(
        &mut self,
        subject: &ast::Expression,
        cases: &[ast::SwitchCase],
        line: usize,
    ) -> Result<(), CompileError> {
        // PHP compares a variable itself with every case, and frees any other
        // subject when it leaves the switch.
        let local = self.compiled_variable(subject)?;
        let value = match local {
            Some(local) => local,
            None => {
                let mark = self.temporaries_start();
                let value = self.compile_expression(subject)?;
                let operands = self.temporaries_since(mark);
                self.release_all_but(&operands, value, line);
                value
            }
        };
        let mut jumps = vec![];
        let mut default = None;
        // What the test of a case leaves to clear where its body starts.
        let mut owned: Vec<(usize, Reg)> = vec![];
        let mut looks_for_constants = true;
        for (i, case) in cases.iter().enumerate() {
            if let Some(expression) = &case.condition {
                let expression = match looks_for_constants {
                    true => chosen_arm(expression),
                    false => expression,
                };
                looks_for_constants &= matches!(
                    expression.kind,
                    ast::ExpressionKind::Literal(ast::Literal::Int(_) | ast::Literal::String(_))
                );
                let mark = self.mark_temporaries();
                // A boolean switch compares two booleans exactly when its case
                // is isset/empty. Branch on the quiet read in the case itself.
                if let ast::ExpressionKind::Literal(ast::Literal::Bool(when)) = subject.kind
                    && matches!(
                        expression.kind,
                        ast::ExpressionKind::Isset(_) | ast::ExpressionKind::Empty(_)
                    )
                {
                    let case_line = self.lines.line(expression.span.start);
                    let start = self.temporaries_start();
                    for instruction in self.compile_condition(expression, when, case_line)? {
                        jumps.push(CaseJump {
                            case_index: i,
                            instruction,
                        });
                    }
                    let tested = self.temporaries_since(start);
                    let tested = self.condition_owning_temporaries(&tested);
                    self.clear_registers(&tested, line);
                    owned.extend(tested.into_iter().map(|register| (i, register)));
                    self.release_temporaries(mark);
                    continue;
                }
                let operands = self.temporaries_start();
                let rhs = self.compiled_operand(expression)?;
                let dst = self.allocate_register()?;
                self.emit(
                    Instruction::Binary {
                        destination: dst,
                        operator: Binary::Equal,
                        left: value,
                        right: rhs,
                    },
                    self.operand_line(expression),
                );
                let operands = self.temporaries_since(operands);
                self.release_all_but(&operands, dst, line);
                jumps.push(CaseJump {
                    case_index: i,
                    instruction: self.emit(
                        Instruction::Branch {
                            value: dst,
                            target: Target(0),
                            when: true,
                        },
                        line,
                    ),
                });
                self.release_temporaries(mark);
            } else {
                default = Some(i)
            }
        }
        let miss = self.emit(Instruction::Jump(Target(0)), line);
        self.loops.push(Loop {
            start: self.position(),
            cleanup: Some(super::exits::LoopCleanup::Switch(
                local.is_none().then_some(value),
            )),
            breaks: vec![],
            continues: vec![],
        });
        // `jumps` is in case order, so one pass over it patches every case.
        let mut pending = jumps.iter().peekable();
        let mut owned = owned.into_iter().peekable();
        for (i, case) in cases.iter().enumerate() {
            while let Some(jump) = pending.next_if(|jump| jump.case_index == i) {
                self.patch(jump.instruction, self.position())
            }
            if default == Some(i) {
                self.patch(miss, self.position())
            }
            while let Some((_, register)) = owned.next_if(|&(index, _)| index == i) {
                self.emit(Instruction::Clear { register }, line);
            }
            self.block(&case.body, DeclarationTiming::AtExecution)?
        }
        if default.is_none() {
            self.patch(miss, self.position());
        }
        if local.is_none() {
            // `break` has cleared it already.
            self.emit(Instruction::Clear { register: value }, line);
        }
        self.loop_end(self.position());
        Ok(())
    }
}
