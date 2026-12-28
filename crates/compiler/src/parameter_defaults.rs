//! Reject invalid parameter defaults before any PHP code executes.

use phera_ast::{Expression, ExpressionKind, Parameter};

use crate::{CompileError, Compiler, constant, ir::Constant, type_name};

impl Compiler<'_> {
    /// PHP diagnoses scalar unpacking when the whole array folds. A nested
    /// literal may still fold when one of its outer siblings is unresolved.
    pub(crate) fn validate_literal_unpack(
        &self,
        expression: &Expression,
        line: usize,
    ) -> Result<(), CompileError> {
        let expression = crate::expressions::operand_order::chosen_arm(expression);
        if let ExpressionKind::Array(items) = &expression.kind {
            self.fold_unpack_array(items, line, 0)?;
        }
        Ok(())
    }

    fn fold_unpack_array(
        &self,
        items: &[phera_ast::ArrayItem],
        line: usize,
        depth: usize,
    ) -> Result<bool, CompileError> {
        // Same bound as constant_array. Deeper expressions keep runtime checks.
        if depth == 256 {
            return Ok(false);
        }
        let mut literal = true;
        let mut invalid = None;
        for item in items {
            literal &= !item.by_reference
                && item.key.as_ref().is_none_or(|key| {
                    matches!(key.kind, ExpressionKind::Literal(_)) || constant(key).is_some()
                });
            let value = crate::expressions::operand_order::chosen_arm(&item.value);
            if let ExpressionKind::Array(nested) = &value.kind {
                literal &= self.fold_unpack_array(nested, line, depth + 1)?;
            } else if literal {
                match self.literal_kind(value) {
                    None => literal = false,
                    Some(kind) if item.spread && kind != "array" && invalid.is_none() => {
                        invalid = Some(kind);
                    }
                    _ => {}
                }
            }
        }
        if literal && let Some(kind) = invalid {
            return Err(self.error(
                format!("Only arrays and Traversables can be unpacked, {kind} given"),
                line,
            ));
        }
        Ok(literal)
    }

    /// Keep a type name only, without retaining initializer values or IR.
    pub(crate) fn remember_literal_member(
        &mut self,
        name: &str,
        expression: &Expression,
        ty: Option<&str>,
        line: usize,
    ) -> Result<(), CompileError> {
        let value = crate::expressions::operand_order::chosen_arm(expression);
        let kind = if let ExpressionKind::Array(items) = &value.kind {
            self.fold_unpack_array(items, line, 0)?.then_some("array")
        } else {
            self.literal_kind(value)
        };
        if let Some(mut kind) = kind {
            if kind == "int" && ty == Some("float") {
                kind = "float";
            }
            let members = self.literal_members.get_or_insert_with(Default::default);
            std::rc::Rc::make_mut(members).insert(name.to_owned(), kind);
        }
        Ok(())
    }

    fn literal_kind(&self, value: &Expression) -> Option<&'static str> {
        use phera_ast::{MemberName, NameKind};
        match &value.kind {
            ExpressionKind::ClassConstant {
                class,
                name: MemberName::Identifier(name),
            } if matches!(&class.kind, ExpressionKind::Name(n)
                    if n.kind == NameKind::Unqualified && n.text.eq_ignore_ascii_case("self")) =>
            {
                self.literal_members.as_ref()?.get(&name.name).copied()
            }
            ExpressionKind::Literal(phera_ast::Literal::String(_)) => Some("string"),
            ExpressionKind::Unary { .. } | ExpressionKind::Binary { .. } => {
                let folded = crate::expressions::match_constants::match_constant(value)?;
                Some(if folded.is_bool() {
                    if phera_value::to_bool(&folded) {
                        "true"
                    } else {
                        "false"
                    }
                } else {
                    folded.plain_type_name()
                })
            }
            _ => constant(value).as_ref().map(constant_kind),
        }
    }

    /// The caller has already checked the selected arms of this initializer.
    /// Lowering can emit both arms, including an unreachable invalid spread.
    pub(crate) fn compile_default_expression(
        &mut self,
        expression: &Expression,
    ) -> Result<phera_bytecode::Reg, CompileError> {
        let previous = std::mem::replace(&mut self.in_initializer, true);
        let result = self.compile_expression(expression);
        self.in_initializer = previous;
        result
    }

    /// PHP checks literal default types at declaration time even if the function is never called.
    pub(crate) fn validate_parameter_default(
        &self,
        parameter: &Parameter,
        default: &Expression,
        line: usize,
    ) -> Result<(), CompileError> {
        if let Some(message) = crate::constant_callables::callable_constant_error(default) {
            return Err(self.error(message, line));
        }
        if let Some(message) = initializer_error(default, true) {
            return Err(self.error(message, line));
        }
        self.validate_literal_unpack(default, self.lines.line(parameter.declared_at))?;
        let Some(declaration) = &parameter.ty else {
            return Ok(());
        };
        let declared = type_name(declaration);
        let actual = match constant(default) {
            Some(Constant::Null) if !parameter.is_promoted() => return Ok(()),
            Some(value) => constant_kind(&value),
            None if matches!(default.kind, ExpressionKind::Array(_)) => "array",
            None => return Ok(()),
        };
        let accepted = actual == "null" && declared.starts_with('?')
            || declared
                .trim_start_matches('?')
                .split('|')
                .any(|candidate| {
                    candidate == actual
                        || candidate == "mixed"
                        || candidate == "float" && actual == "int"
                        || candidate == "bool" && matches!(actual, "true" | "false")
                        || candidate == "iterable" && actual == "array"
                });
        if accepted {
            return Ok(());
        }
        let actual = if matches!(actual, "true" | "false") {
            "bool"
        } else {
            actual
        };
        Err(self.error(
            format!(
                "Cannot use {actual} as default value for parameter ${} of type {declared}",
                parameter.name
            ),
            line,
        ))
    }
}

fn constant_kind(value: &Constant) -> &'static str {
    match value {
        Constant::Null => "null",
        Constant::Bool(true) => "true",
        Constant::Bool(false) => "false",
        Constant::Int(_) => "int",
        Constant::Float(_) => "float",
        Constant::Bytes(_) => "string",
        Constant::Array(_) | Constant::EmptyArray => "array",
    }
}

/// Visit every initializer operand without recursing through long PHP expressions.
pub(crate) fn constant_expression(expression: &Expression) -> bool {
    initializer_error(expression, false).is_none()
}

/// Constructors are allowed in defaults for parameters and in attribute arguments.
pub(crate) fn initializer_error(
    expression: &Expression,
    allow_dynamic: bool,
) -> Option<&'static str> {
    use ExpressionKind::*;
    use phera_ast::{Arguments, MemberName, NewTarget};

    let mut pending = vec![expression];
    while let Some(expression) = pending.pop() {
        match &expression.kind {
            Literal(_) | Name(_) | MagicConstant(_) => {}
            ClassConstant { class, name } => {
                match &class.kind {
                    Name(class) if class.text.eq_ignore_ascii_case("static") => {
                        return Some(
                            if matches!(name, MemberName::Identifier(member) if member.name.eq_ignore_ascii_case("class"))
                            {
                                "static::class cannot be used for compile-time class name resolution"
                            } else {
                                "\"static::\" is not allowed in compile-time constants"
                            },
                        );
                    }
                    Name(_) => {}
                    _ => return Some("Cannot use dynamic class name in constant expression"),
                }
                if let MemberName::Expression(name) = name {
                    pending.push(name);
                }
            }
            Property {
                target,
                name,
                nullsafe: false,
            } => {
                pending.push(target);
                if let MemberName::Expression(name) = name {
                    pending.push(name);
                }
            }
            Call {
                callee,
                arguments: Arguments::FirstClassCallable,
                ..
            } if matches!(
                callee.kind,
                Name(_) | Literal(phera_ast::Literal::String(_))
            ) => {}
            StaticCall {
                class,
                name: MemberName::Identifier(_),
                arguments: Arguments::FirstClassCallable,
                ..
            } if matches!(class.kind, Name(_)) => {}
            Closure(closure) if closure.is_static && closure.uses.is_empty() => {}
            New {
                class: NewTarget::Class(class),
                arguments: Arguments::List(arguments),
            } if allow_dynamic && matches!(class.kind, Name(_)) => {
                if matches!(&class.kind, Name(name) if name.text.eq_ignore_ascii_case("static")) {
                    return Some("\"static\" is not allowed in compile-time constants");
                }
                for argument in arguments.iter().rev() {
                    if argument.spread {
                        return Some("Argument unpacking in constant expressions is not supported");
                    }
                    pending.push(&argument.value);
                }
            }
            Array(items) => {
                for item in items.iter().rev() {
                    if item.by_reference {
                        return Some("Cannot use references in constant expression");
                    }
                    pending.push(&item.value);
                    pending.extend(item.key.as_ref());
                }
            }
            Unary { operator, operand } if *operator != phera_ast::UnaryOperator::ErrorSuppress => {
                pending.push(operand)
            }
            Cast { kind, operand } => {
                if !allow_dynamic && *kind == phera_ast::CastKind::Object {
                    return Some("Object casts are not supported in this context");
                }
                pending.push(operand);
            }
            Ternary {
                condition,
                then,
                otherwise,
            } => {
                pending.push(otherwise);
                pending.extend(then.as_deref());
                pending.push(condition);
            }
            Index {
                target,
                index: Some(index),
            }
            | Binary {
                left: target,
                right: index,
                ..
            } => {
                pending.push(index);
                pending.push(target);
            }
            _ => return Some("Constant expression contains invalid operations"),
        }
    }
    None
}
