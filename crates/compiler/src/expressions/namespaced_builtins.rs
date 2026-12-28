//! Unary built-in calls written unqualified inside a namespace.
//!
//! ```php
//! namespace App;
//! if (is_null($value)) { ... }   // GuardBuiltin, then BuiltinUnary or the call
//! $n = count($this->items);
//! ```
//!
//! Inside `namespace App;` the call `is_null($value)` means `App\is_null` if a
//! function of that name is declared when the call site first runs, and the
//! global `is_null` otherwise; a site keeps what it found then. So such a call
//! compiles to both forms:
//!
//! ```text
//!     GuardBuiltin  App\is_null, call: general
//!     BuiltinUnary  is_null, value -> result      // the built-in's own instruction
//!     Jump          done
//! general:
//!     InitCall App\is_null; SendLocal value; Call -> result
//! done:
//! ```
//!
//! The guard comes before the argument, as PHP finds the function before it
//! evaluates the arguments. The argument is compiled once for each form, so
//! only a bounded argument tree that declares nothing qualifies. A closure in
//! it, as in `array_map(fn ($x) => $x->id, $items)`, is one function that both
//! forms create closures of. Each arm
//! releases its own argument temporaries before the result is used.

use phera_ast::{Argument, Arguments, Expression, ExpressionKind, MemberName, NewTarget, Variable};
use phera_bytecode::{BuiltinUnary, Reg};

use crate::ir::{Instruction, Target};
use crate::{CompileError, Compiler};

use super::builtin_calls::builtin_unary;
use super::builtin_literals::defined_literal;

const ARGUMENT_BUDGET: usize = 32;
// Even a small argument tree can contain a deep stack of guarded calls.
const MAX_GUARD_DEPTH: u8 = 2;

impl Compiler<'_> {
    /// Both forms of an unqualified unary built-in call in a namespace, or
    /// `None` for a call that keeps the general form alone (named or spread
    /// arguments, another argument count, a disabled function, an argument
    /// that declares something).
    pub(super) fn compile_namespaced_builtin(
        &mut self,
        resolved: &str,
        fallback: &str,
        arguments: &Arguments,
        line: usize,
    ) -> Result<Option<Reg>, CompileError> {
        let Some((operator, argument)) = self.guarded_operation(fallback, arguments, true) else {
            return Ok(None);
        };
        self.compile_guarded_call(
            resolved,
            fallback,
            std::slice::from_ref(argument),
            line,
            |this| {
                let first = this.next;
                let locals = this.function.locals.len();
                let source = if operator == BuiltinUnary::Defined {
                    let name = defined_literal(&argument.value)
                        .ok_or_else(|| this.error("defined() without a literal name", line))?;
                    this.literal(name, line)?
                } else {
                    this.builtin_operand(&argument.value, line)?
                };
                // Overwriting the first argument temporary releases it in
                // the same order as the usual post-call clears. A local
                // first seen here can have that number too.
                let destination = if source.index() == first
                    && first < this.next
                    && this.function.locals.len() == locals
                {
                    source
                } else {
                    this.allocate_register()?
                };
                this.emit(
                    Instruction::NamespacedBuiltin {
                        destination,
                        operator,
                        source,
                    },
                    line,
                );
                Ok(destination)
            },
        )
        .map(Some)
    }

    /// Both forms of an unqualified positional call to a direct native function
    /// in a namespace: `GuardBuiltin`, then the global builtin or direct native
    /// call (which `direct_calls` lowers to `CallNativeDirect` / `PureNative`),
    /// then the general fallback call.
    pub(super) fn compile_namespaced_direct_native(
        &mut self,
        resolved: &str,
        fallback: &str,
        arguments: &Arguments,
        line: usize,
    ) -> Result<Option<Reg>, CompileError> {
        let Arguments::List(args) = arguments else {
            return Ok(None);
        };
        if self.guarded_call_depth >= MAX_GUARD_DEPTH || args.iter().any(|argument| argument.spread)
        {
            return Ok(None);
        }
        let lower = fallback.to_ascii_lowercase();
        if lower == "assert" {
            return Ok(None);
        }
        let Some(enabled) = self.native_functions else {
            return Ok(None);
        };
        let Some(crate::NativeFunction::Direct { positional, .. }) = (enabled.lookup)(&lower)
        else {
            return Ok(None);
        };
        if args.len() > positional {
            return Ok(None);
        }
        let mut budget = ARGUMENT_BUDGET;
        if !args
            .iter()
            .all(|argument| declares_nothing_bounded(&argument.value, &mut budget, true))
        {
            return Ok(None);
        }
        self.compile_guarded_call(resolved, fallback, args, line, |this| {
            // A specialized instruction already produces a private result.
            // Let the fallback call write that same slot instead of copying
            // the fast result just to join the two paths.
            if let Some(result) = this.compile_builtin_call(fallback, arguments, line)? {
                return Ok(result);
            }
            let destination = this.allocate_register()?;
            this.emit(
                Instruction::StartCall {
                    name: this.called_name(fallback.to_owned(), arguments),
                    fallback: None,
                },
                line,
            );
            this.compile_arguments_to(args, destination, line)?;
            Ok(destination)
        })
        .map(Some)
    }

    fn compile_guarded_call(
        &mut self,
        resolved: &str,
        fallback: &str,
        arguments: &[Argument],
        line: usize,
        fast: impl FnOnce(&mut Self) -> Result<Reg, CompileError>,
    ) -> Result<Reg, CompileError> {
        let guard = self.emit(
            Instruction::GuardBuiltin {
                name: resolved.to_owned(),
                fallback: Some(fallback.to_owned()),
                call: Target(0),
            },
            line,
        );
        self.guarded_call_depth += 1;
        let mark = self.mark_temporaries();
        let start = self.temporaries_start();
        let diagnostic_start = self.compile_diagnostics.borrow().len();
        let warning_start = self.declaration_warnings.len();
        let destination = fast(self)?;
        self.release_guarded_call_operands(start, destination, line);
        self.release_scalar_temporaries(mark.keeping(destination));
        let done = self.emit(Instruction::Jump(Target(0)), line);
        self.patch(guard, self.position());

        // The slow arm compiles the original argument list and records its
        // source diagnostics. The duplicate fast arm must not report them twice.
        self.declaration_warnings.truncate(warning_start);
        self.compile_diagnostics
            .borrow_mut()
            .truncate(diagnostic_start);
        let mark = self.mark_temporaries();
        let start = self.temporaries_start();
        self.emit(
            Instruction::StartCall {
                name: resolved.to_owned(),
                fallback: Some(fallback.to_owned()),
            },
            line,
        );
        // A namespaced function can return by reference. Writing its result
        // here keeps the reference available to an enclosing call.
        self.compile_arguments_to(arguments, destination, line)?;
        self.release_guarded_call_operands(start, destination, line);
        self.release_scalar_temporaries(mark);
        self.guarded_call_depth -= 1;
        if self.guarded_call_depth == 0 {
            self.guarded_closures.clear();
        }
        self.patch(done, self.position());
        Ok(destination)
    }

    /// The built-in a call of the global `name` with these arguments runs as
    /// one instruction, and its one argument.
    pub(super) fn guarded_operation<'a>(
        &self,
        name: &str,
        arguments: &'a Arguments,
        allow_calls_and_branches: bool,
    ) -> Option<(BuiltinUnary, &'a Argument)> {
        let Arguments::List(arguments) = arguments else {
            return None;
        };
        let [argument] = arguments.as_slice() else {
            return None;
        };
        if self.guarded_call_depth >= MAX_GUARD_DEPTH || argument.spread || argument.name.is_some()
        {
            return None;
        }
        let name = name.to_ascii_lowercase();
        let enabled = self.native_functions?;
        (enabled.lookup)(&name)?;
        let operator = builtin_unary(&name)?;
        if operator == BuiltinUnary::Defined && defined_literal(&argument.value).is_none() {
            return None;
        }
        let mut budget = ARGUMENT_BUDGET;
        declares_nothing_bounded(&argument.value, &mut budget, allow_calls_and_branches)
            .then_some((operator, argument))
    }
}

/// A guarded call compiles its arguments twice. Stop before duplicating a
/// large tree or anything with declarations or nested compiler state changes.
fn declares_nothing_bounded(
    expression: &Expression,
    budget: &mut usize,
    allow_calls_and_branches: bool,
) -> bool {
    if *budget == 0 {
        return false;
    }
    *budget -= 1;
    let mut visit =
        |child: &Expression| declares_nothing_bounded(child, budget, allow_calls_and_branches);
    match &expression.kind {
        ExpressionKind::Literal(_)
        | ExpressionKind::Name(_)
        | ExpressionKind::MagicConstant(_)
        | ExpressionKind::Variable(Variable::Named(_)) => true,
        ExpressionKind::Variable(Variable::Dynamic(name)) if allow_calls_and_branches => {
            visit(name)
        }
        ExpressionKind::Property { target, name, .. } => {
            visit(target) && visit_member(name, &mut visit)
        }
        ExpressionKind::Index { target, index } => {
            visit(target) && index.as_deref().is_some_and(&mut visit)
        }
        ExpressionKind::StaticProperty {
            class,
            name: Variable::Named(_),
            ..
        }
        | ExpressionKind::ClassConstant {
            class,
            name: MemberName::Identifier(_),
        } => visit(class),
        ExpressionKind::Array(items) => items.iter().all(|item| {
            !item.by_reference
                && !item.spread
                && item.key.as_ref().is_none_or(&mut visit)
                && visit(&item.value)
        }),
        ExpressionKind::Unary { operand, .. } | ExpressionKind::Cast { operand, .. } => {
            visit(operand)
        }
        ExpressionKind::Binary { left, right, .. } => visit(left) && visit(right),
        ExpressionKind::Call {
            callee, arguments, ..
        } if allow_calls_and_branches => visit(callee) && visit_arguments(arguments, &mut visit),
        ExpressionKind::MethodCall {
            target,
            name,
            arguments,
            ..
        }
        | ExpressionKind::StaticCall {
            class: target,
            name,
            arguments,
        } if allow_calls_and_branches => {
            visit(target)
                && visit_member(name, &mut visit)
                && visit_arguments(arguments, &mut visit)
        }
        ExpressionKind::Ternary {
            condition,
            then,
            otherwise,
        } if allow_calls_and_branches => {
            visit(condition) && then.as_deref().is_none_or(&mut visit) && visit(otherwise)
        }
        // The body is compiled once: see `closure_body`.
        ExpressionKind::Closure(_) | ExpressionKind::ArrowFunction(_) => allow_calls_and_branches,
        ExpressionKind::New {
            class: NewTarget::Class(class),
            arguments,
        } if allow_calls_and_branches => visit(class) && visit_arguments(arguments, &mut visit),
        ExpressionKind::Isset(operands) if allow_calls_and_branches => operands.iter().all(visit),
        ExpressionKind::Empty(operand) if allow_calls_and_branches => visit(operand),
        _ => false,
    }
}

fn visit_member(name: &MemberName, visit: &mut impl FnMut(&Expression) -> bool) -> bool {
    match name {
        MemberName::Identifier(_) => true,
        MemberName::Expression(name) => visit(name),
    }
}

fn visit_arguments(arguments: &Arguments, visit: &mut impl FnMut(&Expression) -> bool) -> bool {
    match arguments {
        Arguments::List(arguments) => arguments.iter().all(|argument| visit(&argument.value)),
        Arguments::FirstClassCallable => true,
    }
}
