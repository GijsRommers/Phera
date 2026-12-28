//! Return proofs for the final register code. Run once when binding a unit,
//! including code read from an image. PHP declarations stay intact.

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, CastKind, CompiledUnit, Constant, Function,
    Instruction as I, Reg, Type, TypeMask, UnaryOp, facts::SoundMask,
};

/// Whether every normal return already has its declared type.
/// A failed producer (for example a throwing constructor) never reaches it.
/// Restrict value proofs to one straight-line path. In particular, a jump into
/// the return or the epilogue would invalidate the producer's evidence.
pub fn return_type_proven(unit: &CompiledUnit, body: &Function) -> bool {
    let Some(ty) = body.return_type.and_then(|id| unit.types.get(id.index())) else {
        return false;
    };
    if body.returns_reference
        || body.is_generator
        || body.dynamic_scope
        || !body.handlers.is_empty()
    {
        return false;
    }
    if ty.mask == TypeMask::VOID {
        // Both explicit and implicit exits use ReturnNull. No register
        // needs to be read and there is no value to coerce.
        return body.instructions.iter().all(|op| !returns_value(op));
    }
    let [ops @ .., I::Return { src }, I::ReturnNull] = &*body.instructions else {
        return false;
    };
    // A by-value required parameter at entry has passed argument binding.
    // Once code runs the slot could be reassigned, unset or made a reference.
    if src.index() < body.locals.len() {
        return ops.is_empty() && parameter_fits(unit, body, *src, ty);
    }
    let Some((producer, prefix)) = ops.split_last() else {
        return false;
    };
    if let I::Call {
        dst,
        result: CallResult::Used,
    } = *producer
    {
        return dst == *src && constructs_result(unit, prefix, ty);
    }
    // Only the result of the immediately preceding instruction, never a
    // property read, a user call or an arithmetic range inferred from inputs.
    let Some((dst, kind)) = result(unit, *producer) else {
        return false;
    };
    dst == *src
        && ty.mask.contains(TypeMask(kind.0))
        && prefix.iter().all(|op| {
            !returns_value(op)
                && !matches!(op, I::ReturnNull | I::CallMethod { .. })
                && super::optimize::target(op).is_none()
        })
}

fn returns_value(op: &I) -> bool {
    matches!(
        op,
        I::Return { .. } | I::ReturnChecked { .. } | I::ReturnMissing | I::ReturnReference { .. }
    )
}

fn parameter_fits(unit: &CompiledUnit, body: &Function, src: Reg, ty: &Type) -> bool {
    let Some(param) = body.parameters.get(src.index()) else {
        return false;
    };
    if param.by_reference || param.variadic || param.has_default {
        return false;
    }
    let Some(input) = param.ty.and_then(|id| unit.types.get(id.index())) else {
        return false;
    };
    input.classes.is_empty()
        && input.mask.0 != 0
        && input.mask != TypeMask::MIXED
        && TypeMask::MIXED.contains(input.mask)
        && ty.mask.contains(input.mask)
}

// Match the constructor and its own Call. No nested prepared calls, guard
// edges, dynamic class names or aliases inferred from the class hierarchy.
// In particular, new self() cannot prove a static result in a subclass.
fn constructs_result(unit: &CompiledUnit, prefix: &[I], ty: &Type) -> bool {
    let [I::New { class }, args @ ..] = prefix else {
        return false;
    };
    let [name] = ty.classes.as_slice() else {
        return false;
    };
    let (Some(symbol), Some(declared)) = (
        unit.symbols.get(class.index()),
        unit.names.get(name.index()),
    ) else {
        return false;
    };
    !ty.intersection
        && symbol.fallback.is_none()
        && symbol.name.eq_ignore_ascii_case(declared)
        && args.iter().all(|op| {
            matches!(
                op,
                I::SendLocal { .. }
                    | I::SendPath { .. }
                    | I::SendValue { .. }
                    | I::SendTake { .. }
                    | I::SendConst { .. }
                    | I::Move { .. }
                    | I::LoadInt { .. }
                    | I::LoadBool { .. }
                    | I::LoadNull { .. }
                    | I::LoadConst { .. }
                    | I::FetchThis { .. }
                    | I::FetchProp { .. }
                    | I::Binary { .. }
                    | I::BinaryInt { .. }
                    | I::Clear { .. }
                    | I::ClearSet { .. }
            )
        })
}

fn result(unit: &CompiledUnit, op: I) -> Option<(Reg, SoundMask)> {
    use SoundMask as M;
    let boolean = |value| if value { M::TRUE } else { M::FALSE };
    Some(match op {
        I::LoadNull { dst } => (dst, M::NULL),
        I::LoadInt { dst, .. } => (dst, M::INT),
        I::LoadBool { dst, value } => (dst, boolean(value)),
        I::LoadConst { dst, constant } => (
            dst,
            match unit.constants.get(constant.index())? {
                Constant::Null => M::NULL,
                Constant::Bool(value) => boolean(*value),
                Constant::Int(_) => M::INT,
                Constant::Float(_) => M::FLOAT,
                Constant::String(_) => M::STRING,
                Constant::Array(_) => M::ARRAY,
            },
        ),
        I::Cast { dst, to, .. } => (
            dst,
            match to {
                CastKind::Int => M::INT,
                CastKind::Float => M::FLOAT,
                CastKind::Bool => M::BOOL,
                CastKind::String => M::STRING,
                CastKind::Array => M::ARRAY,
                CastKind::Object => M::OBJECT,
                CastKind::Void => return None,
            },
        ),
        I::Binary { dst, op, .. } | I::BinaryInt { dst, op, .. } => (
            dst,
            match op {
                BinaryOp::Identical
                | BinaryOp::NotIdentical
                | BinaryOp::Equal
                | BinaryOp::NotEqual
                | BinaryOp::Less
                | BinaryOp::LessEqual
                | BinaryOp::Greater
                | BinaryOp::GreaterEqual
                | BinaryOp::LogicalXor => M::BOOL,
                BinaryOp::Spaceship => M::INT,
                BinaryOp::Concat => M::STRING,
                _ => return None,
            },
        ),
        I::Unary {
            dst,
            op: UnaryOp::Not,
            ..
        }
        | I::InstanceOf { dst, .. }
        | I::IssetLocal { dst, .. }
        | I::IssetPath { dst, .. }
        | I::BuiltinUnary {
            dst,
            op: BuiltinUnary::TypeCheck(_),
            ..
        } => (dst, M::BOOL),
        I::BuiltinUnary {
            dst,
            op: BuiltinUnary::Strlen | BuiltinUnary::Count | BuiltinUnary::Sizeof,
            ..
        } => (dst, M::INT),
        I::NewArray { dst, .. } => (dst, M::ARRAY),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(source: &str, expected: bool) {
        let unit = crate::compile(&format!("<?php {source}"), "known.php").expect("compiles");
        let body = unit.functions.first().expect("function");
        assert_eq!(
            return_type_proven(&unit, body),
            expected,
            "{source}: {:?}",
            body.instructions
        );
    }

    #[test]
    fn exact_returns_need_no_conversion() {
        for source in [
            "function f(int $x): int { return $x; }",
            "function f($b): void { if ($b) return; echo 1; }",
            "function f(): string { return 'ok'; }",
            "function f(): bool { return false; }",
            "function f($x): bool { return $x === 3; }",
            "function f($x): float { return (float)$x; }",
            "function f(): A { return new A(1); }",
            "class C { function f(): self { return new self(); } }",
            "class C { function f(float $n): static { return new static($this->x * $n); } }",
        ] {
            check(source, true);
        }
    }

    #[test]
    fn possible_conversions_and_aliases_keep_the_check() {
        for source in [
            "function f(int $x): float { return $x; }",
            "function f(int $x): int { return $x + 1; }",
            "function f(int &$x): int { return $x; }",
            "function f(int $x): int { $y =& $x; $y = 's'; return $x; }",
            "function f(int $x): int { extract(['x' => 's']); return $x; }",
            "function f($b): int { if ($b) return 's'; return 1; }",
            "function f(): A { return new B(); }",
            "class C { function f(): static { return new self(); } }",
            "function f(): A { return (new A())->other(); }",
            "function f(): true { return false; }",
            "function f($x): int { try { return $x; } finally { echo 1; } }",
        ] {
            check(source, false);
        }
    }
}
