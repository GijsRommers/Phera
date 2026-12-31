//! Destructuring, writable paths, and quiet reads.

use phera_ast as ast;
use phera_bytecode::Reg;

use crate::ir::{Constant, Instruction, Place};
use crate::{CompileError, Compiler};

impl Compiler<'_> {
    pub(crate) fn assign(
        &mut self,
        target: &ast::Expression,
        src: Reg,
        line: usize,
    ) -> Result<(), CompileError> {
        if let ast::ExpressionKind::List(target) = &target.kind {
            let mut line = line;
            return self.destructure(target, src, &mut line);
        }
        let place = self.place(target)?;
        self.emit(Instruction::Write { place, source: src }, line);
        Ok(())
    }

    /// Destructure in item order, binding references only for reference list elements.
    ///
    /// `line` is where PHP reports what comes next: the line of the last key
    /// or variable it compiled, so it moves along with a target of several
    /// lines.
    fn destructure(
        &mut self,
        target: &ast::ListTarget,
        src: Reg,
        line: &mut usize,
    ) -> Result<(), CompileError> {
        self.declare_list_locals(target)?;
        let keyed = target
            .iter()
            .flatten()
            .next()
            .is_some_and(|item| item.key.is_some());
        for (i, item) in target.iter().enumerate() {
            let Some(item) = item else {
                if keyed {
                    return Err(self.error(
                        "Cannot use empty array entries in keyed array assignment",
                        *line,
                    ));
                }
                continue;
            };
            if item.spread {
                return Err(self.error("Spread operator is not supported in assignments", *line));
            }
            if item.key.is_some() != keyed {
                return Err(self.error(
                    "Cannot mix keyed and unkeyed array entries in assignments",
                    *line,
                ));
            }
            let mark = self.mark_temporaries();
            let key = if let Some(key) = &item.key {
                *line = self.lines.line(key.span.start);
                self.compile_expression(key)?
            } else {
                self.literal(Constant::Int(i as i64), *line)?
            };
            if let Some(message) = target_error(target.syntax, &item.value) {
                return Err(self.error(message, *line));
            }
            let dst = self.allocate_register()?;
            let place = Place {
                base: src,
                scope: crate::ir::PlaceScope::Local,
                path: vec![crate::ir::PathStep::Index(key)],
            };
            let by_reference = item.by_reference || contains_reference(&item.value);
            self.emit(
                if by_reference {
                    Instruction::Reference {
                        destination: dst,
                        place,
                    }
                } else {
                    Instruction::Read {
                        destination: dst,
                        place,
                        mode: phera_bytecode::FetchMode::Destructure,
                    }
                },
                *line,
            );
            if let ast::ExpressionKind::List(nested) = &item.value.kind {
                self.destructure(nested, dst, line)?;
                if by_reference {
                    self.emit(Instruction::Clear { register: dst }, *line);
                }
            } else if item.by_reference {
                let target = self.place(&item.value)?;
                self.emit(
                    Instruction::Rebind {
                        place: target,
                        source: dst,
                    },
                    *line,
                );
                // PHP frees the reference with the assignment. A handle left
                // here would make a copy of the array share the element.
                self.emit(Instruction::Clear { register: dst }, *line);
            } else {
                if matches!(item.value.kind, ast::ExpressionKind::Variable(_)) {
                    *line = self.lines.line(item.value.span.start);
                }
                self.assign(&item.value, dst, *line)?;
            }
            self.release_temporaries(mark);
        }
        if target.iter().flatten().next().is_none() {
            return Err(self.error("Cannot use empty list", *line));
        }
        Ok(())
    }

    /// Read variables and indexes without undefined-value warnings; evaluate other expressions normally.
    pub(crate) fn quiet(&mut self, expression: &ast::Expression) -> Result<Reg, CompileError> {
        self.quiet_access(expression, phera_bytecode::FetchMode::Quiet)
    }

    pub(crate) fn quiet_access(
        &mut self,
        expression: &ast::Expression,
        mode: phera_bytecode::FetchMode,
    ) -> Result<Reg, CompileError> {
        if crate::helpers::is_this(expression) {
            // `isset($this)` and `empty($this)` ask whether there is an
            // object. `$this ?? $other` reads `$this`, which throws without
            // one.
            if mode == phera_bytecode::FetchMode::Quiet {
                return self.compile_expression(expression);
            }
            let destination = self.allocate_register()?;
            self.emit(
                Instruction::ThisOrNull { destination },
                self.lines.line(expression.span.start),
            );
            return Ok(destination);
        }
        if matches!(
            expression.kind,
            ast::ExpressionKind::Variable(_)
                | ast::ExpressionKind::Index { .. }
                | ast::ExpressionKind::Property { .. }
                | ast::ExpressionKind::StaticProperty { .. }
        ) {
            let start = self.temporaries_start();
            let line = self.lines.line(expression.span.start);
            let place = self.readable_place(expression)?;
            if place
                .path
                .iter()
                .any(|step| matches!(step, crate::ir::PathStep::Append))
            {
                return Err(self.error("Cannot use [] for reading", line));
            }
            let line = self.access_line(expression);
            let result = self.emit_property_reads(place, mode, line)?;
            self.release_call_operands(start, result, line);
            Ok(result)
        } else {
            self.compile_expression(expression)
        }
    }
}

impl Compiler<'_> {
    /// Gives every variable of a destructuring target its register before
    /// any item is compiled, in source order:
    ///
    /// ```php
    /// [[$a0, $b0], [$a1, $b1] /* ... */] = $rows;
    /// ```
    ///
    /// A new local always takes a register no earlier code used (see
    /// [`Compiler::local`]), so declaring each one between the items'
    /// temporaries would leave those temporaries' registers unused for good,
    /// and a wide target would run out of registers. Only for targets made of
    /// plain variables with literal keys or none: anything else may mention a
    /// variable of its own first, and the order of first mentions is the
    /// order `get_defined_vars()` reports.
    fn declare_list_locals(
        &mut self,
        items: &[Option<ast::ArrayItem>],
    ) -> Result<(), CompileError> {
        if !is_plain_target(items) {
            return Ok(());
        }
        let mut names = Vec::new();
        collect_in_source_order(items, &mut names);
        for name in names {
            self.local(name)?;
        }
        Ok(())
    }
}

/// Why `item` cannot stand in a target written with `syntax`.
fn target_error(syntax: ast::ListSyntax, item: &ast::Expression) -> Option<&'static str> {
    use ast::ExpressionKind as E;
    if let E::List(nested) = &item.kind {
        return match nested.syntax {
            ast::ListSyntax::Array => Some("Cannot assign to array(), use [] instead"),
            nested if nested != syntax => Some("Cannot mix [] and list()"),
            _ => None,
        };
    }
    let mut node = item;
    while let E::Index { target, .. }
    | E::Property {
        target,
        nullsafe: false,
        ..
    } = &node.kind
    {
        node = target;
    }
    let writable =
        is_variable_or_call(node) && !crate::expressions::nullsafe::contains_nullsafe(node);
    (!writable).then_some("Assignments can only happen to writable values")
}

/// Whether PHP's grammar calls the expression a variable, a call included.
pub(super) fn is_variable_or_call(expression: &ast::Expression) -> bool {
    use ast::ExpressionKind as E;
    matches!(
        expression.kind,
        E::Variable(_)
            | E::Index { .. }
            | E::Property { .. }
            | E::StaticProperty { .. }
            | E::Call { .. }
            | E::StaticCall { .. }
            | E::MethodCall { .. }
    )
}

/// The error for a target where PHP expects a value.
pub(crate) fn value_error(target: &ast::ListTarget) -> &'static str {
    match target.syntax {
        ast::ListSyntax::List => "Cannot use list() as standalone expression",
        _ => "Cannot use empty array elements in arrays",
    }
}

/// Whether a destructuring target holds only plain variables (not `$this`)
/// and nested targets, with literal keys or none.
fn is_plain_target(items: &[Option<ast::ArrayItem>]) -> bool {
    let mut pending = vec![items];
    while let Some(items) = pending.pop() {
        for item in items.iter().flatten() {
            if item
                .key
                .as_ref()
                .is_some_and(|key| crate::constant(key).is_none())
            {
                return false;
            }
            match &item.value.kind {
                ast::ExpressionKind::Variable(ast::Variable::Named(name)) if name != "this" => {}
                ast::ExpressionKind::List(inner) => pending.push(inner),
                _ => return false,
            }
        }
    }
    true
}

/// The variables of a destructuring target, left to right.
fn collect_in_source_order<'a>(items: &'a [Option<ast::ArrayItem>], names: &mut Vec<&'a String>) {
    let mut pending: Vec<std::slice::Iter<'a, Option<ast::ArrayItem>>> = vec![items.iter()];
    while let Some(iterator) = pending.last_mut() {
        let Some(item) = iterator.next() else {
            pending.pop();
            continue;
        };
        let Some(item) = item else { continue };
        match &item.value.kind {
            ast::ExpressionKind::Variable(ast::Variable::Named(name)) => names.push(name),
            ast::ExpressionKind::List(inner) => pending.push(inner.iter()),
            _ => {}
        }
    }
}

/// A nested reference requires every ancestor array to retain its original writable cell.
pub(crate) fn contains_reference(expression: &ast::Expression) -> bool {
    let ast::ExpressionKind::List(items) = &expression.kind else {
        return false;
    };
    items
        .iter()
        .flatten()
        .any(|item| item.by_reference || contains_reference(&item.value))
}
