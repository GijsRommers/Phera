//! Function prologues implement defaults and promotion: `function f($n = 1) { return $n; }`.

use phera_ast as ast;

use crate::ir::{Constant, Instruction, Place, Target};
use crate::{CompileError, Compiler};

/// Where the optional parameters begin. A default before a required
/// parameter is checked and then ignored: `function f($a = 1, $b) {}` cannot
/// be called without `$a`.
pub(super) fn optional_from(parameters: &[ast::Parameter]) -> usize {
    parameters
        .iter()
        .rposition(|parameter| parameter.default.is_none() && !parameter.variadic)
        .map_or(0, |last| last + 1)
}

/// Whether PHP leaves the declared type as it is for a `null` default.
fn declares_null(declared: &str) -> bool {
    declared.starts_with('?')
        || declared
            .split('|')
            .any(|member| matches!(member, "null" | "mixed" | "void" | "never"))
}

impl Compiler<'_> {
    /// Literal null defaults on ordinary parameters also accept an explicit null argument.
    pub(super) fn parameter_type(&self, parameter: &ast::Parameter) -> Option<String> {
        let mut declared = self.declaration_type(parameter.ty.as_ref()?);
        if parameter.is_promoted()
            || !matches!(
                parameter.default.as_ref().map(|default| &default.kind),
                Some(ast::ExpressionKind::Literal(ast::Literal::Null))
            )
            || declares_null(&declared)
        {
            return Some(declared);
        }
        self.compile_diagnostics.borrow_mut().push(phera_source::CompileDiagnostic {
            kind: phera_source::CompileDiagnosticKind::Deprecated,
            message: format!(
                "{}(): Implicitly marking parameter ${} as nullable is deprecated, the explicit nullable type must be used instead",
                self.function.name, parameter.name
            ),
            line: self.lines.line(parameter.span.start),
        });
        if declared.contains(['|', '&']) {
            declared.push_str("|null");
        } else {
            declared.insert(0, '?');
        }
        Some(declared)
    }

    /// Unsupported declaration metadata must fail before any body is emitted.
    pub(crate) fn validate_parameter_features(
        &self,
        declaration: &super::functions::FunctionSource<'_>,
    ) -> Result<(), CompileError> {
        for parameter in declaration.parameters {
            if parameter.modifiers.is_static {
                return Err(self.error(
                    "Cannot use the static modifier on a parameter",
                    self.lines.line(parameter.span.start),
                ));
            }
            if parameter.is_promoted()
                && !declaration
                    .name
                    .rsplit_once("::")
                    .is_some_and(|(_, method)| method.eq_ignore_ascii_case("__construct"))
            {
                return Err(self.error(
                    "Cannot declare promoted property outside a constructor",
                    self.lines.line(parameter.span.start),
                ));
            }
        }
        Ok(())
    }

    /// Promoted constructor properties are initialized before the user-written body.
    pub(crate) fn compile_promoted_properties(
        &mut self,
        parameters: &[ast::Parameter],
        line: usize,
    ) -> Result<(), CompileError> {
        for parameter in parameters {
            if parameter.is_promoted() {
                let scratch = self.allocate_register()?;
                let source = self.local(&parameter.name)?;
                let place = Place {
                    base: scratch,
                    scope: crate::ir::PlaceScope::This,
                    path: vec![crate::ir::PathStep::Property(parameter.name.clone())],
                };
                let instruction = if parameter.by_reference {
                    Instruction::Bind {
                        place,
                        source: Place {
                            base: source,
                            scope: crate::ir::PlaceScope::Local,
                            path: vec![],
                        },
                    }
                } else {
                    Instruction::Write { place, source }
                };
                self.emit(instruction, line);
            }
        }
        Ok(())
    }

    /// `int $a = null` before a required parameter is the old way to write
    /// `?int $a`, which has a message of its own.
    fn report_ignored_default(&self, parameter: &ast::Parameter, required: &ast::Parameter) {
        let is_null = matches!(
            parameter.default.as_ref().map(|default| &default.kind),
            Some(ast::ExpressionKind::Literal(ast::Literal::Null))
        );
        let is_marked = parameter
            .ty
            .as_ref()
            .is_none_or(|ty| declares_null(&self.declaration_type(ty)));
        if is_null && !is_marked {
            return;
        }
        self.compile_diagnostics
            .borrow_mut()
            .push(phera_source::CompileDiagnostic {
                kind: phera_source::CompileDiagnosticKind::Deprecated,
                message: format!(
                    "{}(): Optional parameter ${} declared before required parameter ${} is implicitly treated as a required parameter",
                    self.function.name, parameter.name, required.name
                ),
                line: self.lines.line(parameter.span.start),
            });
    }

    /// Defaults run only for omitted arguments and are checked against their declared type.
    pub(crate) fn compile_parameter_defaults(
        &mut self,
        parameters: &[ast::Parameter],
        line: usize,
    ) -> Result<(), CompileError> {
        let optional_from = optional_from(parameters);
        for (index, parameter) in parameters.iter().enumerate() {
            if let Some(default) = &parameter.default {
                self.validate_parameter_default(parameter, default, line)?;
                if index < optional_from {
                    self.report_ignored_default(parameter, &parameters[optional_from - 1]);
                    continue;
                }
                let received_at = self.lines.line(parameter.declared_at);
                let param = self.local(&parameter.name)?;
                let check = self.emit(
                    Instruction::DefaultCheck {
                        parameter: param,
                        passed: Target(0),
                    },
                    received_at,
                );
                let decl = self
                    .function
                    .parameters
                    .get(index)
                    .and_then(|parameter| parameter.declaration_type.clone());
                let literal = crate::constant(default);
                let fits = literal.as_ref().is_some_and(|literal| {
                    decl.as_deref().is_none_or(|ty| literal_fits(literal, ty))
                });
                if let Some(literal) = literal {
                    // The preceding check established that the parameter slot
                    // is empty, so loading into it needs no assignment.
                    self.load_literal(param, literal, self.lines.line(default.span.start));
                } else {
                    let src = self.compile_default_expression(default)?;
                    self.emit(
                        Instruction::Write {
                            place: Place {
                                base: param,
                                scope: crate::ir::PlaceScope::Local,
                                path: vec![],
                            },
                            source: src,
                        },
                        received_at,
                    );
                }
                if let Some(declaration_type) = decl
                    && !fits
                {
                    self.emit(
                        Instruction::Check {
                            local: param,
                            declaration_type,
                        },
                        received_at,
                    );
                }
                self.patch(check, self.position());
            }
        }
        Ok(())
    }
}

/// Only omit checks when the literal already has the declared primitive type.
/// A widening (for example an integer default for a float) still runs CheckType.
fn literal_fits(literal: &Constant, declaration: &str) -> bool {
    let exact = match literal {
        Constant::Null => {
            return declaration.starts_with('?')
                || declaration
                    .split('|')
                    .any(|ty| matches!(ty, "null" | "mixed"));
        }
        Constant::Bool(value) => {
            return declaration.trim_start_matches('?').split('|').any(|ty| {
                matches!(ty, "bool" | "mixed") || ty == if *value { "true" } else { "false" }
            });
        }
        Constant::Int(_) => "int",
        Constant::Float(_) => "float",
        Constant::Bytes(_) => "string",
        Constant::EmptyArray | Constant::Array(_) => "array",
    };
    declaration
        .trim_start_matches('?')
        .split('|')
        .any(|ty| ty == exact || ty == "mixed")
}
