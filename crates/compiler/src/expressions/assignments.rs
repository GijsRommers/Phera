//! Lower AST expression constructs to IR while preserving PHP evaluation order.

use phera_ast as ast;
use phera_bytecode::Reg;

use crate::ir::{Instruction, PlaceScope, Target};
use crate::{CompileError, Compiler, binary, writable};

impl Compiler<'_> {
    /// Evaluate property receivers and keys before the source. A simple local
    /// source is read only when the destination is ready to be written.
    pub(crate) fn compile_assignment(
        &mut self,
        target: &ast::Expression,
        value: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        if contains_property(target) {
            let mut indexes = Vec::new();
            let place = self.assignment_place(target, &mut indexes)?;
            if matches!(
                value.kind,
                ast::ExpressionKind::Variable(ast::Variable::Named(_))
            ) {
                let source = self.readable_place(value)?;
                if source.scope == crate::ir::PlaceScope::Local && source.path.is_empty() {
                    self.read_deferred_indexes(&indexes);
                    let destination = self.allocate_register()?;
                    self.emit(
                        Instruction::WriteFromLocal {
                            place,
                            source: source.base,
                            destination,
                        },
                        line,
                    );
                    return Ok(destination);
                }
            }
            let source = self.compile_expression(value)?;
            self.read_deferred_indexes(&indexes);
            self.emit(Instruction::Write { place, source }, line);
            return Ok(source);
        }
        if matches!(target.kind, ast::ExpressionKind::Index { .. }) {
            return self.compile_index_assignment(target, value, line);
        }
        if let ast::ExpressionKind::Variable(ast::Variable::Named(name)) = &target.kind {
            self.declare_symbol(name);
        }
        let references = super::places::contains_reference(target);
        if references && !super::places::is_variable_or_call(value) {
            return Err(self.error("Cannot assign reference to non referenceable value", line));
        }
        let src = if references && (writable(value) || crate::helpers::is_this(value)) {
            let place = self.reference_source(value, line)?;
            let dst = self.allocate_register()?;
            self.emit(
                Instruction::Reference {
                    destination: dst,
                    place,
                },
                line,
            );
            dst
        } else if matches!(target.kind, ast::ExpressionKind::List(_)) {
            self.compile_subject(value)?
        } else {
            self.compile_expression(value)?
        };
        // PHP goes on from the line of the value.
        let line = match target.kind {
            ast::ExpressionKind::List(_) => self.lines.line(value.span.start),
            _ => line,
        };
        self.assign(target, src, line)?;
        Ok(src)
    }

    /// Index expressions run before the right-hand side. A compiled local
    /// key is looked up by the write, after that side has run.
    fn compile_index_assignment(
        &mut self,
        target: &ast::Expression,
        value: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let mut indexes = Vec::new();
        let place = self.assignment_place(target, &mut indexes)?;
        let source = self.compile_assigned_value(&place, &indexes, value)?;
        self.emit(Instruction::Write { place, source }, line);
        Ok(source)
    }

    /// The value of `$a[$i] = $value`, and the variables among the keys. The
    /// assignment reads its keys and then a variable that it assigns; any
    /// other value comes before both, also `$a[$i] = $a`, which PHP copies.
    fn compile_assigned_value(
        &mut self,
        place: &crate::ir::Place,
        indexes: &[super::paths::DeferredIndex],
        value: &ast::Expression,
    ) -> Result<Reg, CompileError> {
        if self
            .compiled_variable(value)?
            .is_some_and(|variable| place.scope != PlaceScope::Local || variable != place.base)
        {
            self.read_deferred_indexes(indexes);
            return self.compile_expression(value);
        }
        let source = self.compile_expression(value)?;
        self.read_deferred_indexes(indexes);
        Ok(source)
    }

    pub(super) fn read_deferred_indexes(&mut self, indexes: &[super::paths::DeferredIndex]) {
        for index in indexes {
            self.emit(
                Instruction::Read {
                    destination: index.destination,
                    place: index.source.clone(),
                    mode: phera_bytecode::FetchMode::Read,
                },
                index.line,
            );
        }
    }

    /// Bind references while retaining the original target evaluation order.
    pub(crate) fn compile_reference_assignment(
        &mut self,
        target: &ast::Expression,
        value: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let place = self.place(target)?;
        if matches!(
            value.kind,
            ast::ExpressionKind::Call { .. }
                | ast::ExpressionKind::MethodCall { .. }
                | ast::ExpressionKind::StaticCall { .. }
        ) {
            let src = self.compile_expression(value)?;
            self.emit(Instruction::Rebind { place, source: src }, line);
            return Ok(src);
        }
        self.refuse_temporary(value)?;
        let source = self.readable_place(value)?;
        if !place.path.is_empty() {
            // Binding leaves the expression's result in the shared cell.
            // Reading the target again would convert its keys a second time.
            let reference = self.allocate_register()?;
            self.emit(
                Instruction::Reference {
                    destination: reference,
                    place: source,
                },
                line,
            );
            self.emit(
                Instruction::Rebind {
                    place,
                    source: reference,
                },
                line,
            );
            let destination = self.allocate_register()?;
            self.emit(
                Instruction::Move {
                    destination,
                    source: reference,
                },
                line,
            );
            self.emit(
                Instruction::Clear {
                    register: reference,
                },
                line,
            );
            return Ok(destination);
        }
        self.emit(
            Instruction::Bind {
                place: place.clone(),
                source,
            },
            line,
        );
        let dst = self.allocate_register()?;
        self.emit(
            Instruction::Read {
                destination: dst,
                place,
                mode: phera_bytecode::FetchMode::Read,
            },
            line,
        );
        Ok(dst)
    }

    /// Evaluate the place once before applying a compound assignment.
    pub(crate) fn compile_compound_assignment(
        &mut self,
        operator: &ast::BinaryOperator,
        target: &ast::Expression,
        value: &ast::Expression,
        line: usize,
        used: bool,
    ) -> Result<Reg, CompileError> {
        if *operator != ast::BinaryOperator::NullCoalesce {
            let mut indexes = Vec::new();
            let place = self.assignment_place(target, &mut indexes)?;
            // `$a[$i] += $b` reports a missing `$b` after the element, and
            // `$a[1] .= $a` appends what `$a` was before it got the element.
            let operand = match self.compiled_variable(value)? {
                Some(variable)
                    if place.scope != PlaceScope::Local
                        || (!place.path.is_empty() && variable != place.base) =>
                {
                    Some(variable)
                }
                _ => None,
            };
            let source = match operand {
                Some(variable) => {
                    self.read_deferred_indexes(&indexes);
                    variable
                }
                None => self.compile_assigned_value(&place, &indexes, value)?,
            };
            let dst =
                if !used && place.scope == crate::ir::PlaceScope::Local && place.path.is_empty() {
                    place.base
                } else {
                    self.allocate_register()?
                };
            let operator =
                binary(*operator).ok_or_else(|| self.error("Operator not supported yet", line))?;
            self.emit(
                Instruction::Compound {
                    destination: dst,
                    place,
                    operator,
                    source,
                },
                line,
            );
            return Ok(dst);
        }
        self.compile_coalescing_assignment(target, value, line)
    }

    /// Read the target quietly and evaluate the right side only when it is null.
    fn compile_coalescing_assignment(
        &mut self,
        target: &ast::Expression,
        value: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let mut indexes = Vec::new();
        let place = self.assignment_place(target, &mut indexes)?;
        self.read_deferred_indexes(&indexes);
        let lhs = self.allocate_register()?;
        let end = if place.scope == PlaceScope::Local && place.path.is_empty() {
            self.read_unless_null(lhs, place.base, line)
        } else {
            self.emit(
                Instruction::Read {
                    destination: lhs,
                    place: place.clone(),
                    mode: phera_bytecode::FetchMode::Quiet,
                },
                line,
            );
            let jump = self.emit(
                Instruction::BranchNull {
                    value: lhs,
                    target: Target(0),
                    quiet: false,
                },
                line,
            );
            let end = self.emit(Instruction::Jump(Target(0)), line);
            self.patch(jump, self.position());
            end
        };
        if !place.path.is_empty()
            && let Some(source) = self.compiled_variable(value)?
            && (place.scope != PlaceScope::Local || source != place.base)
        {
            self.read_deferred_indexes(&indexes);
            self.emit(
                Instruction::WriteFromLocal {
                    place,
                    source,
                    destination: lhs,
                },
                line,
            );
            self.patch(end, self.position());
            return Ok(lhs);
        }
        let rhs = self.compile_expression(value)?;
        self.read_deferred_indexes(&indexes);
        self.emit(Instruction::Write { place, source: rhs }, line);
        self.emit(
            Instruction::Move {
                destination: lhs,
                source: rhs,
            },
            line,
        );
        self.patch(end, self.position());
        Ok(lhs)
    }
}

fn contains_property(mut target: &ast::Expression) -> bool {
    while let ast::ExpressionKind::Index { target: inner, .. } = &target.kind {
        target = inner;
    }
    matches!(target.kind, ast::ExpressionKind::Property { .. })
}
