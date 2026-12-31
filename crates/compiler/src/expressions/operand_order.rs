//! A plain variable is read when its operator runs, not where it is written:
//! `$a + ($a = 5)` is 10 in PHP.

use phera_ast::{
    Arguments, BinaryOperator, Expression, ExpressionKind as E, Literal, UnaryOperator, Variable,
};
use phera_bytecode::Reg;

use crate::{CompileError, Compiler};

impl Compiler<'_> {
    /// Superglobals, `$this`, and computed accesses still need their own fetch.
    pub(crate) fn compiled_variable(
        &mut self,
        expression: &Expression,
    ) -> Result<Option<Reg>, CompileError> {
        match &expression.kind {
            E::Variable(Variable::Named(name))
                if name != "this" && name != "GLOBALS" && !is_superglobal(name) =>
            {
                self.local(name).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// An operand its instruction reads right away. That instruction, not a
    /// copy before it, reports a variable that was never assigned.
    pub(crate) fn compiled_operand(
        &mut self,
        expression: &Expression,
    ) -> Result<Reg, CompileError> {
        match self.compiled_variable(expression)? {
            Some(local) => Ok(local),
            None => self.compile_expression(expression),
        }
    }

    pub(super) fn operand_kind(&self, operand: &Expression) -> OperandKind {
        match &operand.kind {
            E::Variable(Variable::Named(name))
                if name != "this" && name != "GLOBALS" && !is_superglobal(name) =>
            {
                OperandKind::Variable
            }
            E::Yield { .. } | E::AssignReference { .. } => OperandKind::Result,
            _ if self.is_call_result(operand) => OperandKind::Result,
            // `@f()` is the result of the call.
            E::Unary {
                operator: UnaryOperator::ErrorSuppress,
                operand,
            } if self.is_call_result(operand) => OperandKind::Result,
            E::Empty(value) if matches!(value.kind, E::Literal(_)) => OperandKind::Constant,
            _ if is_constant(operand) || self.is_folded_call(operand) => OperandKind::Constant,
            E::Binary { operator, .. } if is_arithmetic(*operator) => OperandKind::Number,
            _ => OperandKind::Temporary,
        }
    }

    /// Use the line left by evaluating the operand, including the last
    /// argument of a multiline call.
    pub(crate) fn operand_line(&self, mut expression: &Expression) -> usize {
        loop {
            expression = match &expression.kind {
                E::Binary { right, .. } | E::CompoundAssign { value: right, .. } => right,
                E::Assign { target, .. } | E::AssignReference { target, .. } => target,
                E::Cast { operand, .. } | E::Unary { operand, .. } => operand,
                E::Ternary { otherwise, .. } => otherwise,
                E::Call { arguments, .. }
                | E::MethodCall { arguments, .. }
                | E::StaticCall { arguments, .. }
                | E::New { arguments, .. }
                    if let Arguments::List(arguments) = arguments
                        && let Some(argument) = arguments.last() =>
                {
                    &argument.value
                }
                _ => return self.lines.line(expression.span.start),
            };
        }
    }
}

/// A literal as PHP's parser hands it on: it also joins the literals of
/// `'a' . 'b'`. What the compiler folds later has no line of its own.
pub(crate) fn is_literal_node(mut expression: &Expression) -> bool {
    loop {
        let literal = |e: &Expression| {
            matches!(
                e.kind,
                E::Literal(Literal::Int(_) | Literal::Float(_) | Literal::String(_))
            )
        };
        match &expression.kind {
            E::Binary {
                operator: BinaryOperator::Concat,
                left,
                right,
            } if literal(right) => expression = left,
            _ => return literal(expression),
        }
    }
}

/// While PHP looks for constant cases of a `switch` or `match`, it drops the
/// arm of `true ? $a : $b` that never runs, and is left with a plain variable.
pub(crate) fn chosen_arm(mut expression: &Expression) -> &Expression {
    while let E::Ternary {
        condition,
        then,
        otherwise,
    } = &expression.kind
    {
        expression = match (super::spine::literal_truth(condition), then) {
            (Some(true), Some(then)) => then,
            (Some(false), _) => otherwise,
            _ => break,
        };
    }
    expression
}

/// Where PHP finds an operand. The operands of a symmetric operator trade
/// places when the left one comes earlier in this list, so a warning or
/// error names the right one first:
///
/// ```php
/// 2 * [];             // Unsupported operand types: int * array
/// 2 * $array;         // Unsupported operand types: array * int
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum OperandKind {
    Constant,
    /// The result of arithmetic.
    Number,
    /// The result of any other operator, of reading an element or property,
    /// or of a function that PHP compiles into an operation of its own.
    Temporary,
    /// The result of a call or `include`, or what `yield` gives.
    Result,
    Variable,
}

/// The operators whose operands trade places in PHP and that may report both.
/// `+` keeps the order of the elements of two arrays, and a comparison names
/// no operand.
pub(super) fn is_symmetric(operator: BinaryOperator) -> bool {
    use BinaryOperator::*;
    matches!(operator, Multiply | BitwiseAnd | BitwiseOr | BitwiseXor)
}

/// Whether PHP swaps the operands of a symmetric operator, and that shows:
/// an integer or a float is never reported.
pub(super) fn trades_places(left: OperandKind, right: OperandKind) -> bool {
    left < right && left != OperandKind::Number && right != OperandKind::Number
}

/// Whether the operator makes a number.
pub(super) fn is_arithmetic(operator: BinaryOperator) -> bool {
    use BinaryOperator::*;
    matches!(
        operator,
        Add | Subtract | Multiply | Divide | Modulo | Power | ShiftLeft | ShiftRight
    )
}

/// Whether PHP knows the operand while it compiles: a literal, arithmetic on
/// literals, or an array of these.
fn is_constant(operand: &Expression) -> bool {
    super::match_constants::match_constant(operand).is_some() || is_constant_array(operand)
}

/// An array that PHP builds while it compiles the file.
pub(super) fn is_constant_array(operand: &Expression) -> bool {
    let E::Array(items) = &operand.kind else {
        return false;
    };
    let mut pending = vec![items];
    while let Some(items) = pending.pop() {
        for item in items {
            if item.by_reference || item.spread {
                return false;
            }
            for part in item.key.iter().chain([&item.value]) {
                match &part.kind {
                    E::Array(items) => pending.push(items),
                    _ if super::match_constants::match_constant(part).is_some() => {}
                    _ => return false,
                }
            }
        }
    }
    true
}

pub(super) fn is_superglobal(name: &str) -> bool {
    matches!(
        name,
        "_GET" | "_POST" | "_COOKIE" | "_SERVER" | "_REQUEST" | "_FILES" | "_ENV" | "_SESSION"
    )
}
