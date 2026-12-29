//! Prove a unit-step method by tracking which temporaries hold the updated
//! integer. Property visibility, storage and ownership are VM guards.
use super::{Function, I, Reg, bit};
use phera_bytecode::{FetchMode, IncDec, PathBase, PathId, Step};

pub struct Counter {
    pub property: PathId,
    pub delta: i8,
    pub mirror: Option<PathId>,
    pub append: Option<PathId>,
}

impl Counter {
    pub fn inspect(body: &Function) -> Option<Self> {
        if body.instructions.len() > 24
            || body.registers > 32
            || body.parameters.len() > 1
            || body
                .parameters
                .iter()
                .any(|p| p.ty.is_some() || p.by_reference || p.variadic || p.has_default)
            || body.returns_reference
            || body.is_generator
            || body.captures != 0
            || body.observes_arguments
            || body.dynamic_scope
            || !body.handlers.is_empty()
        {
            return None;
        }
        let ops = body
            .instructions
            .strip_suffix(&[I::ReturnNull])
            .unwrap_or(&body.instructions);
        let [
            I::IncDecProp {
                dst,
                path,
                mode,
                is_this: true,
                ..
            },
            rest @ ..,
            I::Return { src: result },
        ] = ops
        else {
            return None;
        };
        let temp = |r: Reg| {
            if r.index() < body.parameters.len() || r.0 >= body.registers {
                return None;
            }
            bit(r)
        };
        let name = |path: PathId, this| {
            let path = body.paths.get(path.index())?;
            let [Step::Property(name)] = *path.steps else {
                return None;
            };
            match (this, path.base) {
                (true, PathBase::This { .. }) | (false, PathBase::Register(Reg(0))) => Some(name),
                _ => None,
            }
        };
        let field = name(*path, true)?;
        let mut current = temp(*dst)?;
        if matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement) {
            current = 0;
        }
        let mut plan = Self {
            property: *path,
            delta: match mode {
                IncDec::PreIncrement | IncDec::PostIncrement => 1,
                IncDec::PreDecrement | IncDec::PostDecrement => -1,
            },
            mirror: None,
            append: None,
        };
        for &op in rest {
            match op {
                I::Clear { reg } => current &= !temp(reg)?,
                I::ClearSet { registers } => {
                    for r in registers.iter() {
                        current &= !temp(r)?;
                    }
                }
                I::FetchProp {
                    dst,
                    path,
                    is_this,
                    object,
                    mode: FetchMode::Read,
                } => {
                    let source = if is_this {
                        field
                    } else if object == Reg(0) {
                        name(plan.mirror?, false)?
                    } else {
                        return None;
                    };
                    if name(path, is_this)? != source {
                        return None;
                    }
                    current |= temp(dst)?;
                }
                I::AssignProp {
                    object: Reg(0),
                    src,
                    path,
                    is_this: false,
                } if body.parameters.len() == 1
                    && current & temp(src)? != 0
                    && plan.mirror.is_none() =>
                {
                    name(path, false)?;
                    plan.mirror = Some(path);
                }
                I::AssignPath { path, src }
                    if current & temp(src)? != 0 && plan.append.is_none() =>
                {
                    let target = body.paths.get(path.index())?;
                    if !matches!(target.base, PathBase::This { .. })
                        || !matches!(*target.steps, [Step::Property(_), Step::Append])
                    {
                        return None;
                    }
                    plan.append = Some(path);
                }
                _ => return None,
            }
        }
        (current & temp(*result)? != 0).then_some(plan)
    }
}
