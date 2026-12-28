//! Function declarations, parameter prologues, and nested declarations.

use super::builtin_attributes::AttributePlacement;
use super::type_declarations::{TypeScope, TypeSite};
use phera_ast as ast;
use phera_source::attributes::AttributeTarget;

use crate::ir::{Constant, Instruction, Parameter};
use crate::policies::DeclarationTiming;
use crate::{CompileError, Compiler};

/// PHP has no functions of its own in `Phera\`, so a program may declare them.
pub(crate) fn is_phera_name(lowercase_name: &str) -> bool {
    lowercase_name.starts_with("phera\\")
}

/// Borrow AST nodes while lowering so long expression trees are never cloned.
pub(crate) struct FunctionSource<'a> {
    pub(crate) span: phera_source::Span,
    pub(crate) doc_comment: Option<phera_source::Span>,
    pub(crate) attributes: &'a [ast::Attribute],
    pub(crate) name: &'a str,
    pub(crate) by_reference: bool,
    pub(crate) is_generator: bool,
    pub(crate) parameters: &'a [ast::Parameter],
    pub(crate) return_type: Option<&'a ast::Type>,
    pub(crate) body: FunctionBody<'a>,
}

pub(crate) enum FunctionBody<'a> {
    Statements(&'a [ast::Statement]),
    /// `end` is where the token after the value starts.
    Arrow {
        value: &'a ast::Expression,
        end: usize,
    },
}

impl<'ast> Compiler<'ast> {
    /// Build a separate frame, then relocate declarations nested within its body.
    pub(crate) fn compile_function(
        &mut self,
        declaration: &ast::FunctionDeclaration,
        timing: DeclarationTiming,
        line: usize,
    ) -> Result<(), CompileError> {
        if declaration.name.name.eq_ignore_ascii_case("assert") {
            return Err(self.error(
                "Defining a custom assert() function is not allowed, as the function has special semantics",
                line,
            ));
        }
        self.compile_captured_function(
            &FunctionSource {
                span: declaration.span,
                doc_comment: declaration.doc_comment,
                attributes: &declaration.attributes,
                name: &declaration.name.name,
                by_reference: declaration.by_reference,
                is_generator: declaration.is_generator,
                parameters: &declaration.parameters,
                return_type: declaration.return_type.as_ref(),
                body: FunctionBody::Statements(&declaration.body),
            },
            timing,
            line,
            &[],
        )
    }

    /// Captures must be allocated before default expressions introduce other locals.
    pub(crate) fn compile_captured_function(
        &mut self,
        declaration: &FunctionSource<'_>,
        timing: DeclarationTiming,
        line: usize,
        captures: &[String],
    ) -> Result<(), CompileError> {
        self.validate_parameter_features(declaration)?;
        let name = if self.namespace.is_empty()
            || declaration.name.contains("::")
            || declaration.name.starts_with("{closure:")
        {
            declaration.name.to_owned()
        } else {
            format!("{}\\{}", self.namespace, declaration.name)
        };
        if timing == DeclarationTiming::Hoisted {
            self.check_redeclaration(&name, line)?;
        }
        let mut builder = self.function_builder(declaration, &name, captures, line)?;
        let is_closure = declaration.name.starts_with("{closure:");
        if !declaration.name.contains("::") || is_closure {
            let scope = if is_closure {
                TypeScope::Deferred
            } else {
                TypeScope::Global
            };
            for parameter in declaration.parameters {
                if let Some(ty) = &parameter.ty {
                    builder.validate_declared_type(ty, TypeSite::Parameter, scope)?;
                }
            }
            if let Some(ty) = declaration.return_type {
                builder.validate_declared_type(ty, TypeSite::Return, scope)?;
            }
        }
        if builder.has_builtin(declaration.attributes, "Deprecated")
            || builder.has_builtin(declaration.attributes, "NoDiscard")
        {
            builder.emit(Instruction::AttributeDiagnostics, line);
        }
        builder.compile_parameter_defaults(declaration.parameters, line)?;
        // self:: in a parameter default is resolved when the argument is omitted.
        // In the method body, PHP can already fold earlier class constants.
        // Closure names can contain the enclosing method's "::", but bindTo
        // can still replace the scope used to resolve self:: in the closure.
        if !is_closure && declaration.name.contains("::") {
            builder.literal_members.clone_from(&self.literal_members);
        }
        if declaration.is_generator {
            let entry = declaration
                .parameters
                .first()
                .map_or(declaration.span.start, |p| p.span.start);
            builder.emit(Instruction::GeneratorStart, self.lines.line(entry));
        }
        let scope = builder.class_scope.clone();
        builder.function.metadata.declaration = builder.declaration_metadata(
            declaration.attributes,
            declaration.span,
            declaration.doc_comment,
            scope.as_deref(),
            AttributePlacement::Declaration(
                if declaration.name.contains("::") && !declaration.name.starts_with("{closure:") {
                    AttributeTarget::Method
                } else {
                    AttributeTarget::Function
                },
            ),
        )?;
        builder.validate_nodiscard(declaration, line)?;
        let optional_from = super::function_parameters::optional_from(declaration.parameters);
        if declaration.parameters.iter().any(|parameter| {
            parameter.default.is_some()
                || !parameter.attributes.is_empty()
                || parameter.is_promoted()
        }) {
            builder.function.metadata.parameters = declaration
                .parameters
                .iter()
                .enumerate()
                .map(|(index, parameter)| {
                    builder.reflected_parameter(parameter, index >= optional_from)
                })
                .collect::<Result<_, _>>()?;
        }
        builder.compile_promoted_properties(declaration.parameters, line)?;
        builder.function.return_type = declaration
            .return_type
            .map(|declared_type| self.declaration_type(declared_type));
        builder.validate_generator_type()?;
        let never_returns = builder.function.return_type.as_deref() == Some("never");
        let mut end_line = line;
        match declaration.body {
            FunctionBody::Statements(body) => {
                builder.block(body, DeclarationTiming::AtExecution)?
            }
            // `fn(): never => throw $error` has nothing to return: PHP runs
            // the body as a statement and complains if it ends.
            FunctionBody::Arrow { value, end } if never_returns => {
                end_line = self.lines.line(end);
                builder.compile_expression_statement(value, self.lines.line(value.span.start))?
            }
            FunctionBody::Arrow { value, .. } => builder.compile_return(Some(value), line)?,
        }
        // Falling off the end differs from explicitly returning null, even
        // for ?T and mixed. Keep the usual unreachable epilogue for bodies
        // ending in a return, which the leaf and AOT passes recognize.
        let needs_value = builder
            .function
            .return_type
            .as_deref()
            .is_some_and(|ty| ty != "void")
            && match declaration.body {
                FunctionBody::Statements(body) => !matches!(
                    body.last().map(|s| &s.kind),
                    Some(ast::StatementKind::Return(_))
                ),
                FunctionBody::Arrow { .. } => never_returns,
            };
        let string_method = declaration
            .name
            .rsplit_once("::")
            .is_some_and(|(_, method)| method.eq_ignore_ascii_case("__toString"));
        let implicit_return = if !declaration.is_generator && (needs_value || string_method) {
            Instruction::ReturnMissing
        } else if !declaration.is_generator && !declaration.by_reference {
            Instruction::ReturnNull
        } else {
            let register = builder.literal(Constant::Null, line)?;
            if declaration.by_reference && !declaration.is_generator {
                Instruction::ReturnReference(register)
            } else {
                Instruction::Return(register)
            }
        };
        builder.emit(implicit_return, end_line);
        self.append_function(builder, timing, line)
    }

    /// A function that is declared before the file runs cannot have the name
    /// of an earlier one in the file or of a built-in function.
    fn check_redeclaration(&self, name: &str, line: usize) -> Result<(), CompileError> {
        let lower = name.to_ascii_lowercase();
        let previous = if let Some(previous) = self.hoisted_names.get(&lower) {
            format!(" (previously declared in {}:{previous})", self.file)
        } else if self
            .native_functions
            .is_some_and(|natives| !is_phera_name(&lower) && (natives.lookup)(&lower).is_some())
        {
            String::new()
        } else {
            return Ok(());
        };
        Err(self.error(
            format!("Cannot redeclare function {name}(){previous}"),
            line,
        ))
    }

    /// Nested declarations use indices relative to their builder until attached to the unit.
    pub(super) fn append_function(
        &mut self,
        mut builder: Compiler<'_>,
        timing: DeclarationTiming,
        line: usize,
    ) -> Result<(), CompileError> {
        let id = self.append_function_body(&mut builder)?;
        if timing == DeclarationTiming::Hoisted {
            self.hoisted.push(id);
            if let Some(function) = self.functions.get(id) {
                self.hoisted_names
                    .insert(function.name.to_ascii_lowercase(), line);
            }
        } else if timing == DeclarationTiming::AtExecution {
            self.emit(Instruction::Declare(id), line);
        }
        Ok(())
    }

    /// Finalize the lexical frame and relocate its code and metadata.
    pub(crate) fn append_function_body(
        &mut self,
        builder: &mut Compiler<'_>,
    ) -> Result<usize, CompileError> {
        let id = self.functions.len();
        let class_offset = self.classes.len();
        let mut function = builder.finish()?;
        for instruction in function.instructions.iter_mut().chain(
            builder
                .functions
                .iter_mut()
                .flat_map(|declaration| declaration.instructions.iter_mut()),
        ) {
            match instruction {
                Instruction::Declare(index)
                | Instruction::Closure {
                    function: index, ..
                } => {
                    *index += id + 1;
                }
                Instruction::DeclareClass(index) => *index += class_offset,
                _ => {}
            }
        }
        for class in &mut builder.classes {
            for method in &mut class.methods {
                method.function += id + 1;
            }
            for constant in &mut class.constants {
                constant.initializer += id + 1;
            }
            for property in &mut class.properties {
                if let Some(hooks) = &mut property.hooks {
                    for hook in hooks.get.iter_mut().chain(hooks.set.iter_mut()) {
                        hook.function += id + 1;
                    }
                }
                if let Some(default) = &mut property.default {
                    *default += id + 1;
                }
            }
            for (_, backing, _) in &mut class.enum_cases {
                if let Some(initializer) = backing {
                    *initializer += id + 1;
                }
            }
        }
        self.functions.push(function);
        self.functions.append(&mut builder.functions);
        self.classes.append(&mut builder.classes);
        self.declaration_warnings
            .append(&mut builder.declaration_warnings);
        Ok(id)
    }

    /// Independent builders keep captured locals ahead of ordinary body temporaries.
    pub(super) fn function_builder(
        &self,
        declaration: &FunctionSource<'_>,
        name: &str,
        captures: &[String],
        line: usize,
    ) -> Result<Compiler<'ast>, CompileError> {
        let mut builder = Compiler::new(
            self.file,
            self.source,
            self.lines,
            name,
            &self.namespace,
            self.compile_diagnostics,
            self.reflection,
        );
        builder.anonymous_classes = self.anonymous_classes.clone();
        builder.native_functions = self.native_functions;
        if name.starts_with("{closure:") || name.contains("::") {
            builder.trait_scope = self.trait_scope.clone();
        }
        builder.class_scope = if !name.starts_with("{closure:") {
            name.split_once("::")
                .map(|(class, _)| class.to_owned())
                .or_else(|| self.class_scope.clone())
        } else {
            self.class_scope.clone()
        };
        builder.parent_scope = self.parent_scope.clone();
        builder.function.definition_line = line;
        builder.function.returns_reference = declaration.by_reference;
        builder.function.is_generator = declaration.is_generator;
        builder.imports = self.imports.clone();
        builder.function.strict_types = self.function.strict_types;
        let optional_from = super::function_parameters::optional_from(declaration.parameters);
        for (index, parameter) in declaration.parameters.iter().enumerate() {
            builder.local(&parameter.name)?;
            let declaration_type = builder.parameter_type(parameter);
            let default = parameter
                .default
                .as_ref()
                .filter(|_| index >= optional_from);
            builder.function.parameters.push(Parameter {
                default_display: default.map(crate::helpers::default_display),
                name: parameter.name.clone(),
                has_default: default.is_some(),
                declaration_type,
                by_reference: parameter.by_reference,
                variadic: parameter.variadic,
                line: self.lines.line(parameter.declared_at),
            });
        }
        for name in captures {
            builder.local(name)?;
        }
        builder.function.captures = captures.len();
        Ok(builder)
    }
}
