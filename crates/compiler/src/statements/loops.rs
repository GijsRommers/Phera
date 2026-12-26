//! Compile statement constructs into ordered IR and patch their control-flow exits.

use phera_ast as ast;
use phera_ast::StatementKind;

use crate::ir::{Constant, Instruction, Target};
use crate::policies::DeclarationTiming;
use crate::{CompileError, Compiler, Loop};

impl Compiler<'_> {
    /// Run the body before testing, with continue targeting the test.
    pub(crate) fn compile_do_while(
        &mut self,
        body: &[ast::Statement],
        condition: &ast::Expression,
        line: usize,
    ) -> Result<(), CompileError> {
        let start = self.position();
        self.loops.push(Loop {
            start: self.position(),
            cleanup: None,
            breaks: vec![],
            continues: vec![],
        });
        self.block(body, DeclarationTiming::AtExecution)?;
        let continue_at = self.position();
        self.fresh_temporaries();
        self.compile_loop_test(&[], condition, start, line)?;
        self.loop_end(continue_at);

        Ok(())
    }

    /// Only the last condition controls the loop; continue runs the step.
    pub(crate) fn compile_for(
        &mut self,
        init: &[ast::Expression],
        condition: &[ast::Expression],
        step: &[ast::Expression],
        body: &[ast::Statement],
        line: usize,
    ) -> Result<(), CompileError> {
        for expression in init {
            let mark = self.temporaries_start();
            self.compile_unused_expression(expression)?;
            let temporaries = self.temporaries_since(mark);
            self.clear_owning_temporaries(&temporaries, line);
        }
        if let Some(last_condition) = condition.last() {
            // Bottom-tested rotated loop: pay one Jump before entry instead of
            // an unconditional Jump on every iteration.
            let jump_to_cond = self.emit(Instruction::Jump(Target(0)), line);
            let body_start = self.position();
            self.loops.push(Loop {
                start: body_start,
                cleanup: None,
                breaks: vec![],
                continues: vec![],
            });
            self.block(body, DeclarationTiming::AtExecution)?;
            let continue_at = self.position();
            self.fresh_temporaries();
            for expression in step {
                let mark = self.temporaries_start();
                self.compile_unused_expression(expression)?;
                let temporaries = self.temporaries_since(mark);
                self.clear_owning_temporaries(&temporaries, line);
            }
            let cond_start = self.position();
            self.patch(jump_to_cond, cond_start);
            self.fresh_temporaries();
            // Only the last condition controls the loop; earlier ones still run.
            let unused = &condition[..condition.len() - 1];
            self.compile_loop_test(unused, last_condition, body_start, line)?;
            self.loop_end(continue_at);
            return Ok(());
        }
        let start = self.position();
        self.loops.push(Loop {
            start,
            cleanup: None,
            breaks: vec![],
            continues: vec![],
        });
        self.block(body, DeclarationTiming::AtExecution)?;
        let continue_at = self.position();
        self.fresh_temporaries();
        for expression in step {
            let mark = self.temporaries_start();
            self.compile_unused_expression(expression)?;
            let temporaries = self.temporaries_since(mark);
            self.clear_owning_temporaries(&temporaries, line);
        }
        self.emit(Instruction::Jump(Target(start)), line);
        self.loop_end(continue_at);

        Ok(())
    }

    /// The test at the bottom of a loop: jump back to `start` when `condition`
    /// holds, and free what it was computed from on both ways.
    pub(super) fn compile_loop_test(
        &mut self,
        unused: &[ast::Expression],
        condition: &ast::Expression,
        start: usize,
        line: usize,
    ) -> Result<(), CompileError> {
        let mark = self.temporaries_start();
        for expression in unused {
            self.compile_unused_expression(expression)?;
        }
        let back = self.compile_condition(condition, true, line)?;
        let temporaries = self.temporaries_since(mark);
        let owning = self.condition_owning_temporaries(&temporaries);
        if owning.is_empty() {
            for patch in &back {
                self.patch(*patch, start);
            }
            return Ok(());
        }
        self.clear_registers(&owning, line);
        let exit_jump = self.emit(Instruction::Jump(Target(0)), line);
        let taken_clear = self.position();
        for patch in &back {
            self.patch(*patch, taken_clear);
        }
        self.clear_registers(&owning, line);
        self.emit(Instruction::Jump(Target(start)), line);
        self.patch(exit_jump, self.position());
        Ok(())
    }

    /// Count outward through loop contexts to implement break and continue levels.
    pub(crate) fn compile_loop_jump(
        &mut self,
        statement: &ast::Statement,
        name: &u32,
        line: usize,
    ) -> Result<(), CompileError> {
        let is_break = matches!(statement.kind, StatementKind::Break(_));
        let depth = *name as usize;
        if depth == 0 || depth > self.loops.len() {
            return Err(self.error(
                if self.loops.is_empty() {
                    format!(
                        "'{}' not in the 'loop' or 'switch' context",
                        if is_break { "break" } else { "continue" }
                    )
                } else {
                    format!("Cannot 'break' {name} levels")
                },
                line,
            ));
        }
        let at = self.loops.len() - depth;
        if self.finalies.iter().any(|scope| {
            matches!(
                scope.phase,
                crate::statements::exceptions::FinallyPhase::Running
            ) && scope.loop_depth > at
        }) {
            return Err(self.error("jump out of a finally block is disallowed", line));
        }
        let targets_switch = matches!(
            self.loops[at].cleanup,
            Some(super::exits::LoopCleanup::Switch(_))
        );
        if targets_switch && !is_break {
            self.warn_continue_of_switch(depth, at, line);
        }
        let leaves_target = is_break || targets_switch;
        let retained = super::exits::ExitDepth {
            loops: if leaves_target { at } else { at + 1 },
            finally_blocks: self
                .finalies
                .partition_point(|scope| scope.loop_depth <= at),
        };
        self.emit_control_exits(
            retained,
            if is_break {
                phera_bytecode::FinallyEntry::Break
            } else {
                phera_bytecode::FinallyEntry::Continue
            },
            line,
            |_, _| {},
        );
        let jump = self.emit(Instruction::Jump(Target(0)), line);
        if let Some(loop_state) = self.loops.get_mut(at) {
            if is_break {
                loop_state.breaks.push(jump)
            } else {
                loop_state.continues.push(jump)
            }
        }

        Ok(())
    }

    /// `continue` in a `switch` ends it as `break` does, which PHP warns about
    /// while it compiles. It suggests one more level when there is one.
    fn warn_continue_of_switch(&self, depth: usize, at: usize, line: usize) {
        let levels = match depth {
            1 => String::new(),
            _ => format!(" {depth}"),
        };
        let mut message =
            format!("\"continue{levels}\" targeting switch is equivalent to \"break{levels}\"");
        if at > 0 {
            message.push_str(&format!(
                ". Did you mean to use \"continue {}\"?",
                depth + 1
            ));
        }
        self.compile_diagnostics
            .borrow_mut()
            .push(phera_source::CompileDiagnostic {
                kind: phera_source::CompileDiagnosticKind::HandledWarning,
                message,
                line,
            });
    }

    /// Return a reference only when the function declaration requires one.
    pub(crate) fn compile_return(
        &mut self,
        expression: Option<&ast::Expression>,
        line: usize,
    ) -> Result<(), CompileError> {
        let returns_reference = self.function.returns_reference && !self.function.is_generator;
        if !self.function.is_generator
            && let Some(return_type) = &self.function.return_type
        {
            let message = match (return_type.as_str(), expression.is_some()) {
                ("never", _) => Some("A never-returning function must not return"),
                ("void", true)
                    if expression.is_some_and(|expression| {
                        matches!(
                            expression.kind,
                            ast::ExpressionKind::Literal(ast::Literal::Null)
                        )
                    }) =>
                {
                    Some(
                        "A void function must not return a value (did you mean \"return;\" instead of \"return null;\"?)",
                    )
                }
                ("void", true) => Some("A void function must not return a value"),
                ("void", false) | (_, true) => None,
                ("mixed", false) => Some(
                    "A function with return type must return a value (did you mean \"return null;\" instead of \"return;\"?)",
                ),
                (name, false) if name.contains("null") || name.starts_with('?') => Some(
                    "A function with return type must return a value (did you mean \"return null;\" instead of \"return;\"?)",
                ),
                (_, false) => Some("A function with return type must return a value"),
            };
            if let Some(message) = message {
                let message = if self.hooked_property.is_some()
                    || self
                        .function
                        .name
                        .rsplit_once("::")
                        .is_some_and(|(_, method)| method.eq_ignore_ascii_case("__toString"))
                {
                    message.replace("function", "method")
                } else {
                    message.into()
                };
                return Err(self.error(message, line));
            }
        }
        if expression.is_none()
            && !returns_reference
            && !self.function.is_generator
            && self.finalies.is_empty()
        {
            self.emit_control_exits(
                self.return_exits(),
                phera_bytecode::FinallyEntry::Return,
                line,
                |_, _| {},
            );
            self.emit(Instruction::ReturnNull, line);
            return Ok(());
        }
        if !returns_reference
            && !self.function.is_generator
            && self.finalies.is_empty()
            && let Some(ast::Expression {
                kind:
                    ast::ExpressionKind::Ternary {
                        condition,
                        then: Some(then_expression),
                        otherwise,
                    },
                ..
            }) = expression
        {
            let mark = self.temporaries_start();
            let jumps = self.compile_condition(condition, false, line)?;
            let temporaries = self.temporaries_since(mark);
            self.clear_condition_temporaries(&temporaries, line);
            self.compile_return(Some(then_expression), line)?;
            for jump in &jumps {
                self.patch(*jump, self.position());
            }
            self.clear_condition_temporaries(&temporaries, line);
            return self.compile_return(Some(otherwise), line);
        }
        // PHP goes on from the line that the value ends on.
        let line = expression.map_or(line, |expression| self.operand_line(expression));
        let source = if let Some(expression) = expression {
            if returns_reference {
                self.check_returned_place(expression)?;
            }
            if !returns_reference
                && self.finalies.is_empty()
                && let ast::ExpressionKind::Variable(ast::Variable::Named(name)) = &expression.kind
                && name != "this"
            {
                self.local(name)?
            } else if returns_reference && crate::helpers::reference_capable(expression) {
                let place = self.readable_place(expression)?;
                let dst = self.allocate_register()?;
                // Type verification reads a named local before binding it.
                // Binding first would silently initialize a missing variable
                // to null, suppressing the warning inside the current try.
                if place.scope == crate::ir::PlaceScope::Local
                    && place.path.is_empty()
                    && self
                        .function
                        .return_type
                        .as_deref()
                        .is_some_and(|ty| ty != "mixed")
                {
                    self.emit(
                        Instruction::Move {
                            destination: dst,
                            source: place.base,
                        },
                        line,
                    );
                }
                self.emit(
                    Instruction::Reference {
                        destination: dst,
                        place,
                    },
                    line,
                );
                dst
            } else {
                self.compile_expression(expression)?
            }
        } else {
            self.literal(Constant::Null, line)?
        };
        let source = if !self.finalies.is_empty() && !returns_reference {
            let destination = self.allocate_register()?;
            self.emit(
                Instruction::Move {
                    destination,
                    source,
                },
                line,
            );
            destination
        } else {
            source
        };
        if !self.finalies.is_empty() {
            self.emit(Instruction::CheckReturn { source }, line);
        }
        self.emit_control_exits(
            self.return_exits(),
            phera_bytecode::FinallyEntry::Return,
            line,
            |_, _| {},
        );
        self.emit(
            if !self.finalies.is_empty() {
                Instruction::ReturnChecked { source }
            } else if returns_reference {
                Instruction::ReturnReference(source)
            } else {
                Instruction::Return(source)
            },
            line,
        );

        Ok(())
    }

    /// Restore the enclosing namespace after compiling its body.
    pub(crate) fn compile_namespace(
        &mut self,
        name: &Option<ast::Name>,
        statements: &[ast::Statement],
        timing: DeclarationTiming,
    ) -> Result<(), CompileError> {
        let old = self.namespace.clone();
        self.namespace = name
            .as_ref()
            .map(|name| name.text.clone())
            .unwrap_or_default();
        self.block(statements, timing)?;
        self.namespace = old;

        Ok(())
    }
}
