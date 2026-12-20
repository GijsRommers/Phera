//! Literal callbacks to functions that inspect the calling scope.
//!
//! PHP turns `call_user_func('compact', 'a')`, `('compact')('a')` and
//! `'a' |> compact(...)` into ordinary calls. The same callback held in
//! a variable fails with `Cannot call compact() dynamically`.

use phera_ast::{Arguments, BinaryOperator, Expression, ExpressionKind, Literal};
use phera_bytecode::Reg;

use crate::Compiler;
use crate::ir::{Argument, ArgumentSource, Instruction};
use crate::policies::NameKind;

const SCOPE_FUNCTIONS: [&str; 6] = [
    "extract",
    "compact",
    "get_defined_vars",
    "func_num_args",
    "func_get_args",
    "func_get_arg",
];

pub(super) fn is_scope_function(name: &str) -> bool {
    SCOPE_FUNCTIONS
        .iter()
        .any(|function| name.eq_ignore_ascii_case(function))
}

/// The bytes of a string literal or of literals joined with `.`.
fn literal_string(expression: &Expression) -> Option<Vec<u8>> {
    match &expression.kind {
        ExpressionKind::Literal(Literal::String(value)) => Some(value.clone()),
        ExpressionKind::Binary {
            operator: BinaryOperator::Concat,
            left,
            right,
        } => {
            let mut value = literal_string(left)?;
            value.extend(literal_string(right)?);
            Some(value)
        }
        _ => None,
    }
}

impl Compiler<'_> {
    /// Start an ordinary call for the callee in `('compact')('a')`, which may
    /// also be written as `'\\compact'`.
    pub(super) fn start_literal_scope_call(&mut self, callee: &Expression, line: usize) -> bool {
        literal_string(callee).is_some_and(|name| {
            self.start_scope_call(name.strip_prefix(b"\\").unwrap_or(&name), line)
        })
    }

    /// Start an ordinary call for the callback in `call_user_func('compact')`.
    /// Here a leading backslash keeps the callback dynamic.
    pub(super) fn start_scope_callback(&mut self, callback: &Expression, line: usize) -> bool {
        literal_string(callback).is_some_and(|name| self.start_scope_call(&name, line))
    }

    fn start_scope_call(&mut self, name: &[u8], line: usize) -> bool {
        let Some(name) = std::str::from_utf8(name)
            .ok()
            .filter(|name| is_scope_function(name))
        else {
            return false;
        };
        self.function.dynamic_scope = true;
        self.emit(
            Instruction::StartCall {
                name: name.to_ascii_lowercase(),
                fallback: None,
            },
            line,
        );
        true
    }

    /// Compile `$value |> compact(...)` as `compact($value)` when the callable
    /// names a scope function. The caller finishes the call.
    pub(super) fn start_scope_pipe(
        &mut self,
        value: Reg,
        callable: &Expression,
        line: usize,
    ) -> bool {
        if let ExpressionKind::Call {
            callee,
            arguments: Arguments::FirstClassCallable,
            ..
        } = &callable.kind
            && let ExpressionKind::Name(name) = &callee.kind
            && callee.span == name.span
        {
            let (name, fallback) = self.resolve(name, NameKind::Function);
            if !is_scope_function(fallback.as_deref().unwrap_or(&name)) {
                return false;
            }
            self.function.dynamic_scope = true;
            self.emit(Instruction::StartCall { name, fallback }, line);
        } else if !self.start_scope_callback(callable, line) {
            return false;
        }
        self.emit(
            Instruction::Send {
                argument: Argument {
                    source: ArgumentSource::Value(value),
                    name: None,
                    spread: false,
                    of_call: false,
                },
            },
            line,
        );
        true
    }
}
