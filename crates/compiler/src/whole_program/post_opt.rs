//! Evaluate the inlined path before committing it to the caller. Values are
//! either literals or a copy of the one guarded argument. An unknown read,
//! potentially observable operation, or unknown branch abandons the site.

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CompiledUnit, Constant, Function, Instruction as I, Reg, TypeMask,
    UnaryOp,
};

#[derive(Clone, Debug)]
pub(super) enum Value {
    Literal(Constant),
    Argument(Reg, TypeMask),
}

impl Value {
    pub fn mask(&self) -> TypeMask {
        match self {
            Self::Argument(_, mask) => *mask,
            Self::Literal(c) => match c {
                Constant::Null => TypeMask::NULL,
                Constant::Bool(true) => TypeMask::TRUE,
                Constant::Bool(false) => TypeMask::FALSE,
                Constant::Int(_) => TypeMask::INT,
                Constant::Float(_) => TypeMask::FLOAT,
                Constant::String(_) => TypeMask::STRING,
                Constant::Array(_) => TypeMask::ARRAY,
            },
        }
    }
    fn truth(&self) -> Option<bool> {
        let Self::Literal(c) = self else { return None };
        Some(match c {
            Constant::Null => false,
            Constant::Bool(b) => *b,
            Constant::Int(i) => *i != 0,
            Constant::Float(f) => *f != 0.0,
            Constant::String(s) => !s.is_empty() && s != b"0",
            Constant::Array(_) => return None,
        })
    }
    fn identical(&self, other: &Self) -> Option<bool> {
        if !self.mask().intersects(other.mask()) {
            return Some(false);
        }
        match (self, other) {
            (Self::Literal(a), Self::Literal(b)) if !matches!(a, Constant::Array(_)) => {
                Some(a == b)
            }
            _ => None,
        }
    }
}

pub(super) fn fold(
    unit: &CompiledUnit,
    f: &Function,
    arg: Option<Value>,
) -> Option<(Value, usize)> {
    use Value::Literal;
    // A small bounded interpreter avoids allocating a frame proportional to
    // a large callee when just its entry prefix is of interest.
    let mut slots: [Option<Value>; 16] = [const { None }; 16];
    let passed = usize::from(arg.is_some());
    slots[0] = arg;
    let mut ip = 0;
    let mut folds = 0;
    for _ in 0..24 {
        let inst = *f.instructions.get(ip)?;
        ip += 1;
        let get = |r: Reg| slots.get(r.index())?.as_ref();
        let (dst, val) = match inst {
            I::Return { src } => return Some((get(src)?.clone(), folds)),
            I::LoadBool { dst, value } => (dst, Literal(Constant::Bool(value))),
            I::LoadNull { dst } => (dst, Literal(Constant::Null)),
            I::LoadInt { dst, value } => (dst, Literal(Constant::Int(value.into()))),
            I::LoadConst { dst, constant } => {
                let c = &unit.constants[constant.index()];
                if !matches!(c,Constant::String(s) if s.len()<=256)
                    && !matches!(
                        c,
                        Constant::Int(_) | Constant::Float(_) | Constant::Bool(_) | Constant::Null
                    )
                {
                    return None;
                }
                (dst, Literal(c.clone()))
            }
            I::ReceiveDefault { param, .. } if param.index() >= passed => continue,
            I::Fetch {
                dst,
                path,
                mode: phera_bytecode::FetchMode::Quiet,
            } => {
                let path = &f.paths[path.index()];
                let phera_bytecode::PathBase::Register(r) = path.base else {
                    return None;
                };
                if !path.steps.is_empty() {
                    return None;
                }
                (dst, get(r)?.clone())
            }
            I::JumpIfNull { value, target } | I::JumpIfNotNull { value, target } => {
                let known = get(value)?.mask();
                if known.intersects(TypeMask::NULL) && known != TypeMask::NULL {
                    return None;
                }
                if (known == TypeMask::NULL) == matches!(inst, I::JumpIfNull { .. }) {
                    ip = target.index();
                }
                folds += 1;
                continue;
            }
            I::InstanceOf { dst, src, .. } if !get(src)?.mask().intersects(TypeMask::OBJECT) => {
                folds += 1;
                (dst, Literal(Constant::Bool(false)))
            }
            I::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            }
            | I::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical) => {
                let test = get(lhs)?.identical(get(rhs)?)? == (op == BinaryOp::Identical);
                if test == matches!(inst, I::BinaryBranchIf { .. }) {
                    ip = target.index();
                }
                folds += 1;
                continue;
            }
            I::Move { dst, src } => (dst, get(src)?.clone()),
            I::Clear { reg } => {
                *slots.get_mut(reg.index())? = None;
                continue;
            }
            I::ClearSet { registers } => {
                for reg in registers.iter() {
                    *slots.get_mut(reg.index())? = None
                }
                continue;
            }
            I::Jump { target } => {
                ip = target.index();
                continue;
            }
            I::JumpIf { condition, target } | I::JumpIfNot { condition, target } => {
                if get(condition)?.truth()? == matches!(inst, I::JumpIf { .. }) {
                    ip = target.index()
                }
                folds += 1;
                continue;
            }
            I::InstanceOfBranch { src, target, .. } | I::InstanceOfBranchIf { src, target, .. } => {
                if get(src)?.mask().intersects(TypeMask::OBJECT) {
                    return None;
                }
                if matches!(inst, I::InstanceOfBranch { .. }) {
                    ip = target.index()
                }
                folds += 1;
                continue;
            }
            I::Binary {
                op: op @ (BinaryOp::Identical | BinaryOp::NotIdentical),
                lhs,
                rhs,
                dst,
            } => {
                folds += 1;
                (
                    dst,
                    Literal(Constant::Bool(
                        get(lhs)?.identical(get(rhs)?)? == (op == BinaryOp::Identical),
                    )),
                )
            }
            I::BuiltinUnary {
                op: BuiltinUnary::TypeCheck(mask),
                src,
                dst,
            } => {
                let known = get(src)?.mask();
                if mask.intersects(known) && !mask.contains(known) {
                    return None;
                }
                folds += 1;
                (dst, Literal(Constant::Bool(mask.contains(known))))
            }
            I::Unary {
                op: UnaryOp::Not,
                src,
                dst,
            } => {
                folds += 1;
                (dst, Literal(Constant::Bool(!get(src)?.truth()?)))
            }
            _ => return None,
        };
        *slots.get_mut(dst.index())? = Some(val);
    }
    None
}
