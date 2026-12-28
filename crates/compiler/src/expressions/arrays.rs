//! Array construction and match/interpolation expression lowering.

use phera_ast as ast;
use phera_bytecode::{ConstantKey, Reg, UNRESERVED_ARRAY_CAPACITY};
use phera_source::{CompileDiagnostic, CompileDiagnosticKind};
use phera_value::ArrayKey;

use crate::ir::{Binary, Constant, Instruction};
use crate::{CompileError, Compiler};

fn constant_array(items: &[ast::ArrayItem], depth: usize) -> Option<Constant> {
    // The AOT decoder accepts constants at depths up to 256, including leaves.
    if depth == 256 {
        return None;
    }
    literal_keys(items, |value| match &value.kind {
        ast::ExpressionKind::Array(items) if !items.is_empty() => constant_array(items, depth + 1),
        _ => crate::constant(value),
    })
    .map(Constant::Array)
}

/// The entries of an array with literal keys, if `value` accepts every
/// element. Keep potentially diagnostic keys and appends on the ordinary
/// runtime path.
pub(crate) fn literal_keys<T>(
    items: &[ast::ArrayItem],
    mut value: impl FnMut(&ast::Expression) -> Option<T>,
) -> Option<Vec<(ConstantKey, T)>> {
    let mut entries = Vec::with_capacity(items.len());
    let mut next = None;
    let mut max_occupied = false;
    for item in items {
        if item.spread || item.by_reference {
            return None;
        }
        let key = match &item.key {
            None => ConstantKey::Next,
            Some(key) => match crate::constant(key)? {
                Constant::Int(key) => ConstantKey::Int(key),
                Constant::Bytes(key) => match ArrayKey::from_string(key.as_slice().into()) {
                    ArrayKey::Int(key) => ConstantKey::Int(key),
                    _ => ConstantKey::String(key),
                },
                _ => return None,
            },
        };
        if let Some(index) = match key {
            ConstantKey::Next if max_occupied => return None,
            ConstantKey::Next => Some(next.unwrap_or(0)),
            ConstantKey::Int(index) => Some(index),
            ConstantKey::String(_) => None,
        } {
            max_occupied |= index == i64::MAX;
            if next.is_none_or(|next| index >= next) {
                next = Some(index.saturating_add(1));
            }
        }
        entries.push((key, value(&item.value)?));
    }
    Some(entries)
}

impl Compiler<'_> {
    /// Evaluate each key before its value, retaining explicit reference elements.
    pub(crate) fn compile_array(
        &mut self,
        items: &[ast::ArrayItem],
        line: usize,
    ) -> Result<Reg, CompileError> {
        for item in items {
            if let ast::ExpressionKind::List(target) = &item.value.kind
                && target.syntax == ast::ListSyntax::List
            {
                let line = self.lines.line(items[0].span.start);
                return Err(self.error(super::places::value_error(target), line));
            }
        }
        if !items.is_empty()
            && let Some(value) = constant_array(items, 0)
        {
            return self.literal(value, line);
        }
        let dst = self.allocate_register()?;
        let list_capacity = if items.is_empty() {
            0
        } else if items.iter().all(|item| item.key.is_none() && !item.spread) {
            items.len().min(usize::from(UNRESERVED_ARRAY_CAPACITY - 1)) as u16
        } else {
            UNRESERVED_ARRAY_CAPACITY
        };
        self.emit(Instruction::Array(dst, list_capacity), line);
        for item in items {
            let mark = self.mark_temporaries();
            let start = self.temporaries_start();
            let local_key = item
                .key
                .as_ref()
                .map(|key| self.compiled_variable(key))
                .transpose()?
                .flatten();
            let key = match (&item.key, local_key) {
                (_, Some(local)) => Some(local),
                (Some(key), None) => Some(self.compile_expression(key)?),
                (None, None) => None,
            };
            let value = if item.by_reference {
                let place = self.reference_source(&item.value, line)?;
                let dst = self.allocate_register()?;
                self.emit(
                    Instruction::Reference {
                        destination: dst,
                        place,
                    },
                    line,
                );
                dst
            } else if (local_key.is_some() || item.spread)
                && let Some(value) = self.compiled_variable(&item.value)?
            {
                value
            } else {
                self.compile_expression(&item.value)?
            };
            self.emit(
                Instruction::ArrayPush {
                    array: dst,
                    key,
                    value,
                    spread: item.spread,
                    by_reference: item.by_reference,
                },
                if local_key.is_some() {
                    self.operand_line(&item.value)
                } else {
                    line
                },
            );
            self.release_consumed(start, line);
            self.release_temporaries(mark);
        }
        Ok(dst)
    }
}

impl Compiler<'_> {
    /// Concatenate literal and expression parts in source order.
    pub(crate) fn compile_interpolation(
        &mut self,
        parts: &[ast::StringPart],
        line: usize,
    ) -> Result<Reg, CompileError> {
        // One register accumulates the string; each part's temporaries are
        // handed back once it has been appended.
        // A leading literal already has the required string type. Keep
        // the empty prefix for expressions that still need coercion.
        let (prefix, rest) = match parts {
            [ast::StringPart::Literal(value, _), rest @ ..] => (value.clone(), rest),
            _ => (Vec::new(), parts),
        };
        let dst = self.literal(Constant::Bytes(prefix), line)?;
        // Zend starts with the list's first part and reports the notice
        // before compiling the current part updates its source line.
        let mut diagnostic_line = parts
            .first()
            .map_or(line, |part| self.interpolation_line(part));
        for part in rest {
            let mark = self.mark_temporaries();
            let rhs = match part {
                ast::StringPart::Literal(value, _) => {
                    self.literal(Constant::Bytes(value.clone()), line)?
                }
                ast::StringPart::Expression(expression) => self.compile_expression(expression)?,
                ast::StringPart::DollarCurly(expression, form) => {
                    let message = match form {
                        ast::DollarCurlyForm::Name => {
                            "Using ${var} in strings is deprecated, use {$var} instead"
                        }
                        ast::DollarCurlyForm::Expression => {
                            "Using ${expr} (variable variables) in strings is deprecated, use {${expr}} instead"
                        }
                    };
                    self.compile_diagnostics
                        .borrow_mut()
                        .push(CompileDiagnostic {
                            kind: CompileDiagnosticKind::Deprecated,
                            message: message.into(),
                            line: diagnostic_line,
                        });
                    self.compile_expression(expression)?
                }
            };
            diagnostic_line = self.interpolation_line(part);
            // Each part is read and converted on its own line.
            let line = match part {
                ast::StringPart::Literal(..) => line,
                ast::StringPart::Expression(expression)
                | ast::StringPart::DollarCurly(expression, _) => self.operand_line(expression),
            };
            self.emit(
                Instruction::Binary {
                    destination: dst,
                    operator: Binary::Concat,
                    left: dst,
                    right: rhs,
                },
                line,
            );
            self.release_temporaries(mark);
        }
        Ok(dst)
    }

    fn interpolation_line(&self, part: &ast::StringPart) -> usize {
        let span = match part {
            ast::StringPart::Literal(_, span) => *span,
            ast::StringPart::Expression(expression)
            | ast::StringPart::DollarCurly(expression, _) => expression.span,
        };
        self.lines.line(span.start)
    }
}
