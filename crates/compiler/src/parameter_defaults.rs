//! Reject invalid parameter defaults before any PHP code executes.

use phera_ast::{Expression, ExpressionKind, Parameter};

use crate::context::LiteralMember;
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

    /// Return an upper bound on the number of integer keys a spread of
    /// this array appends. Duplicate keys can only reduce that number.
    fn fold_unpack_array(
        &self,
        items: &[phera_ast::ArrayItem],
        line: usize,
        depth: usize,
    ) -> Result<Option<u32>, CompileError> {
        // Same bound as constant_array. Deeper expressions keep runtime checks.
        if depth == 256 {
            return Ok(None);
        }
        let mut keys = LiteralKeys::default();
        let mut literal = true;
        let mut invalid = None;
        for item in items {
            // PHP checks *all* child expressions before building the array.
            // Nested literals can therefore fail even after an unknown sibling.
            let value = crate::expressions::operand_order::chosen_arm(&item.value);
            let (kind, numeric) = if let ExpressionKind::Array(nested) = &value.kind {
                let count = self.fold_unpack_array(nested, line, depth + 1)?;
                (count.map(|_| "array"), count.unwrap_or_default())
            } else {
                // For self:: arrays we know the kind but not the key count.
                (self.literal_kind(value), u32::MAX)
            };
            let Some(kind) = kind.filter(|_| !item.by_reference) else {
                literal = false;
                continue;
            };
            if !literal {
                continue;
            }
            if let Some(key) = &item.key {
                let Some(key) = crate::expressions::match_constants::match_constant(key) else {
                    literal = false;
                    continue;
                };
                // A later key must be constant, but its conversion cannot
                // suppress an earlier invalid spread.
                if invalid.is_none() {
                    literal = keys.insert(&key);
                }
            } else if invalid.is_none() {
                if item.spread && kind != "array" {
                    invalid = Some(kind);
                } else {
                    literal = keys.append(if item.spread { numeric } else { 1 });
                }
            }
        }
        if !literal {
            return Ok(None);
        }
        if let Some(kind) = invalid {
            return Err(self.error(
                format!("Only arrays and Traversables can be unpacked, {kind} given"),
                line,
            ));
        }
        Ok(Some(keys.numeric))
    }

    /// Keep the kind of a constant, and its value when that is one scalar.
    /// Reading a deprecated constant warns, so its value stays out.
    pub(crate) fn remember_literal_member(
        &mut self,
        name: &str,
        expression: &Expression,
        ty: Option<&str>,
        deprecated: bool,
        line: usize,
    ) -> Result<(), CompileError> {
        let value = crate::expressions::operand_order::chosen_arm(expression);
        let kind = if let ExpressionKind::Array(items) = &value.kind {
            self.fold_unpack_array(items, line, 0)?.map(|_| "array")
        } else {
            self.literal_kind(value)
        };
        if let Some(mut kind) = kind {
            let mut scalar = crate::expressions::match_constants::match_constant(value)
                .filter(|_| !deprecated)
                .and_then(own_scalar);
            if kind == "int"
                && let Some(ty) = ty
            {
                // Strict declarations still widen integers to float, except
                // when the union itself accepts the integer unchanged.
                let mut members = ty.trim_start_matches('?').split('|');
                if members.clone().any(|t| t == "float") && !members.any(|t| t == "int") {
                    kind = "float";
                    if let Some(Constant::Int(value)) = scalar {
                        scalar = Some(Constant::Float(value as f64));
                    }
                }
            }
            let members = self.literal_members.get_or_insert_with(Default::default);
            std::rc::Rc::make_mut(members).insert(
                name.to_owned(),
                LiteralMember {
                    kind,
                    value: scalar,
                },
            );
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
                Some(self.literal_members.as_ref()?.get(&name.name)?.kind)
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

/// A diagnostic or an occupied next index makes PHP defer the entire
/// array. Track just the numeric bounds, without constructing its values.
#[derive(Default)]
struct LiteralKeys {
    numeric: u32,
    // One past i64::MAX denotes an occupied final index.
    next: i128,
}

impl LiteralKeys {
    fn insert(&mut self, value: &phera_value::Value) -> bool {
        use phera_value::{ArrayKey, CollectDiagnostics};
        let mut diagnostics = CollectDiagnostics::default();
        let Ok(key) = ArrayKey::from_value_diag(value, &mut diagnostics) else {
            return false;
        };
        if let ArrayKey::Int(index) = key {
            self.next = self.next.max(i128::from(index) + 1);
            self.numeric = self.numeric.saturating_add(1);
        }
        diagnostics.entries.is_empty()
    }

    fn append(&mut self, count: u32) -> bool {
        self.next += i128::from(count);
        self.numeric = self.numeric.saturating_add(count);
        self.next <= i128::from(i64::MAX) + 1
    }
}

/// The value as the code can load it.
fn own_scalar(value: phera_value::Value) -> Option<Constant> {
    use phera_value::Value;
    Some(match value {
        Value::Null => Constant::Null,
        Value::Int(value) => Constant::Int(value),
        Value::Boolean(value) => Constant::Bool(value.get()),
        Value::Double(value) => Constant::Float(value.get()),
        _ => Constant::Bytes(value.as_str_bytes()?.to_vec()),
    })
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
