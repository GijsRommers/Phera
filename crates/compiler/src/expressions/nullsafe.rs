//! Nullsafe chains branch before evaluating subsequent names, indices, or arguments.

use crate::ir::PathStep as Step;
use crate::{
    CompileError, Compiler,
    ir::{Constant, Instruction, Place, PlaceScope, Target},
};
use phera_ast as ast;
use phera_bytecode::{FetchMode, Reg};

/// Only postfix receivers propagate nullsafe short-circuiting to their enclosing chain.
pub(crate) fn contains_nullsafe(mut expression: &ast::Expression) -> bool {
    loop {
        match &expression.kind {
            ast::ExpressionKind::Property { nullsafe: true, .. }
            | ast::ExpressionKind::MethodCall { nullsafe: true, .. } => return true,
            ast::ExpressionKind::Property { target, .. }
            | ast::ExpressionKind::MethodCall { target, .. }
            | ast::ExpressionKind::Index { target, .. } => expression = target,
            _ => return false,
        }
    }
}

impl Compiler<'_> {
    /// Each chain has one null result and one shared exit after all ordinary operations.
    pub(crate) fn compile_nullsafe_chain(
        &mut self,
        expression: &ast::Expression,
        line: usize,
    ) -> Result<Reg, CompileError> {
        let destination = self.literal(Constant::Null, line)?;
        let (current, exits) = self.compile_nullsafe_steps(expression, line)?;
        self.emit(
            Instruction::Move {
                destination,
                source: current,
            },
            line,
        );
        self.end_nullsafe_chain(exits);
        Ok(destination)
    }

    /// `$a?->b()->c();` as a statement: the chain ends in a call and nobody
    /// reads its result.
    pub(crate) fn compile_unused_nullsafe_call(
        &mut self,
        expression: &ast::Expression,
        line: usize,
    ) -> Result<(), CompileError> {
        let (result, exits) = self.compile_nullsafe_steps(expression, line)?;
        self.discard_call_result(result);
        self.end_nullsafe_chain(exits);
        Ok(())
    }

    fn end_nullsafe_chain(&mut self, exits: Vec<usize>) {
        let end = self.function.instructions.len();
        for branch in exits {
            self.patch(branch, end);
        }
    }

    /// Returns the last step's value and the branches to the chain's end.
    fn compile_nullsafe_steps(
        &mut self,
        expression: &ast::Expression,
        line: usize,
    ) -> Result<(Reg, Vec<usize>), CompileError> {
        let mut chain = Vec::new();
        let mut root = expression;
        while let ast::ExpressionKind::Property { target, .. }
        | ast::ExpressionKind::MethodCall { target, .. }
        | ast::ExpressionKind::Index { target, .. } = &root.kind
        {
            self.note_hook_backing(root);
            chain.push(root);
            root = target;
        }
        if chain.iter().any(|expression| {
            matches!(
                &expression.kind,
                ast::ExpressionKind::MethodCall {
                    arguments: ast::Arguments::FirstClassCallable,
                    ..
                }
            )
        }) {
            return Err(self.error(
                "Cannot combine nullsafe operator with Closure creation",
                line,
            ));
        }
        let mut current = self.compile_expression(root)?;
        let mut exits = Vec::new();
        // A long chain carries its value in one register and hands each
        // step's temporaries back (see `chains`); a short one needs no moves.
        let carrier = if chain.len() >= crate::expressions::chains::LONG_CHAIN {
            let carrier = self.allocate_register()?;
            self.emit(
                Instruction::Move {
                    destination: carrier,
                    source: current,
                },
                line,
            );
            current = carrier;
            Some((carrier, self.mark_temporaries()))
        } else {
            None
        };
        for access in chain.into_iter().rev() {
            if let Some((carrier, mark)) = carrier
                && current != carrier
            {
                self.emit(
                    Instruction::Move {
                        destination: carrier,
                        source: current,
                    },
                    line,
                );
                current = carrier;
                self.release_temporaries(mark);
            }
            if matches!(
                access.kind,
                ast::ExpressionKind::Property { nullsafe: true, .. }
                    | ast::ExpressionKind::MethodCall { nullsafe: true, .. }
            ) {
                exits.push(self.emit(
                    Instruction::BranchNull {
                        value: current,
                        target: Target(0),
                        quiet: false,
                    },
                    line,
                ));
            }
            if let ast::ExpressionKind::MethodCall {
                name, arguments, ..
            } = &access.kind
            {
                let line = self.member_line(name);
                match name {
                    ast::MemberName::Identifier(name) => self.emit(
                        Instruction::MethodCall {
                            receiver: current,
                            method: name.name.clone(),
                        },
                        line,
                    ),
                    ast::MemberName::Expression(name) => {
                        let method = self.compile_method_name(name, line)?;
                        self.emit(
                            Instruction::DynamicMethodCall {
                                receiver: current,
                                method,
                            },
                            line,
                        )
                    }
                };
                current = self.compile_arguments(arguments, line)?;
                continue;
            }
            let line = self.access_line(access);
            let step = match &access.kind {
                // A written-out name is a named step, so that the loop reads
                // it, and enters a `__get` for it, as it does `$a->name`.
                ast::ExpressionKind::Property { name, .. } => match name {
                    ast::MemberName::Identifier(name) => Step::Property(name.name.clone()),
                    ast::MemberName::Expression(name) => {
                        Step::DynamicProperty(self.compile_expression(name)?)
                    }
                },
                ast::ExpressionKind::Index {
                    index: Some(index), ..
                } => Step::Index(self.compile_expression(index)?),
                _ => return Err(self.error("Invalid nullsafe chain", line)),
            };
            let next = self.allocate_register()?;
            self.emit(
                Instruction::Read {
                    destination: next,
                    place: Place {
                        base: current,
                        scope: PlaceScope::Local,
                        path: vec![step],
                    },
                    mode: FetchMode::Read,
                },
                line,
            );
            current = next;
        }
        Ok((current, exits))
    }
}
