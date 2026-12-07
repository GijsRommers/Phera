//! Lower PHP switch cases into ordered comparisons and fallthrough targets.

use phera_ast as ast;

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
        let mark = self.temporaries_start();
        let value = self.compile_expression(subject)?;
        let mut jumps = vec![];
        let mut default = None;
        for (i, case) in cases.iter().enumerate() {
            if let Some(expression) = &case.condition {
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
                    for instruction in self.compile_condition(expression, when, case_line)? {
                        jumps.push(CaseJump {
                            case_index: i,
                            instruction,
                        });
                    }
                    self.release_temporaries(mark);
                    continue;
                }
                let rhs = self.compile_expression(expression)?;
                let dst = self.allocate_register()?;
                self.emit(
                    Instruction::Binary {
                        destination: dst,
                        operator: Binary::Equal,
                        left: value,
                        right: rhs,
                    },
                    line,
                );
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
        let comparisons = self.temporaries_since(mark);
        // Found once: a switch may have thousands of cases.
        let owned = self.owning_temporaries(&comparisons);
        let miss = self.emit(Instruction::Jump(Target(0)), line);
        self.loops.push(Loop {
            start: self.position(),
            cleanup: Some(super::exits::LoopCleanup::Switch(value)),
            breaks: vec![],
            continues: vec![],
        });
        // `jumps` is in case order, so one pass over it patches every case.
        let mut pending = jumps.iter().peekable();
        for (i, case) in cases.iter().enumerate() {
            while let Some(jump) = pending.next_if(|jump| jump.case_index == i) {
                self.patch(jump.instruction, self.position())
            }
            if default == Some(i) {
                self.patch(miss, self.position())
            }
            // The subject and the case values are dead in every body.
            self.clear_registers(&owned, line);
            self.block(&case.body, DeclarationTiming::AtExecution)?
        }
        if default.is_none() {
            self.patch(miss, self.position());
            self.clear_registers(&owned, line);
        }
        self.loop_end(self.position());
        Ok(())
    }
}
