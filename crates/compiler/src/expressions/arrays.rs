//! Array construction and match/interpolation expression lowering.

use std::collections::HashSet;

use phera_ast as ast;
use phera_bytecode::{ConstantKey, Reg, UNRESERVED_ARRAY_CAPACITY};
use phera_source::{CompileDiagnostic, CompileDiagnosticKind};
use phera_value::ArrayKey;

use crate::ir::{Binary, Constant, Instruction};
use crate::{CompileError, Compiler};

/// The array of a literal whose keys are all known, with null for each value
/// that is not, and for each element whether it is one of those.
///
/// ```php
/// ['id' => $id, 'type' => 'text']   // ['id' => null, 'type' => 'text']
/// ```
///
/// `None` for a list, which has no keys to save, and for a key that comes
/// twice: the first gives the place and the last the value.
fn prepared_array(items: &[ast::ArrayItem]) -> Option<(Constant, Vec<Option<u16>>)> {
    if items.iter().all(|item| item.key.is_none()) || u16::try_from(items.len()).is_err() {
        return None;
    }
    let mut places = Vec::with_capacity(items.len());
    let entries = literal_keys(items, |value| {
        let known = match &value.kind {
            ast::ExpressionKind::Array(items) if !items.is_empty() => constant_array(items, 1),
            _ => crate::constant(value),
        };
        let place = u16::try_from(places.len()).ok()?;
        places.push(known.is_none().then_some(place));
        Some(known.unwrap_or(Constant::Null))
    })?;
    is_distinct(&entries).then_some((Constant::Array(entries), places))
}

/// Whether no key comes twice.
fn is_distinct(entries: &[(ConstantKey, Constant)]) -> bool {
    let mut names = HashSet::new();
    let mut numbers = HashSet::new();
    let mut next = None;
    entries.iter().all(|(key, _)| {
        let number = match key {
            ConstantKey::String(name) => return names.insert(name.as_slice()),
            ConstantKey::Next => next.unwrap_or(0),
            ConstantKey::Int(number) => *number,
        };
        if next.is_none_or(|next| number >= next) {
            next = Some(number.saturating_add(1));
        }
        numbers.insert(number)
    })
}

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
        if let Some((array, places)) = prepared_array(items) {
            return self.fill_array(items, (array, &places), line);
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

    /// Loads `array` and gives the elements with a place their values, in
    /// the order in which they are written.
    fn fill_array(
        &mut self,
        items: &[ast::ArrayItem],
        (array, places): (Constant, &[Option<u16>]),
        line: usize,
    ) -> Result<Reg, CompileError> {
        let dst = self.allocate_register()?;
        let constant = self.function.constants.len();
        self.function.constants.push(array);
        self.emit(Instruction::PreparedArray(dst, constant), line);
        for (item, place) in items.iter().zip(places) {
            let Some(position) = *place else {
                continue;
            };
            let mark = self.mark_temporaries();
            let start = self.temporaries_start();
            let local = self.compiled_variable(&item.value)?;
            let value = match local {
                Some(local) => local,
                None => self.compile_expression(&item.value)?,
            };
            self.emit(
                Instruction::ArrayFill {
                    array: dst,
                    position,
                    value,
                },
                // The instruction says that a variable has no value.
                if local.is_some() {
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
