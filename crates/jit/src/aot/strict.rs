//! Build-only predictions and strict facts. Store physical unit
//! numbers, keeping the CLI and web worlds of a dual-target image separate.
use super::{Code, Function, I};
use phera_analyzer::sound::{
    AnalyzedWorld,
    native::{FixedSlot, Shape},
};
use phera_bytecode::{
    BinaryOp, CallResult, Reg,
    facts::{BuildMode, ClassRef, FunctionRef, UnitRef},
};

#[derive(Default)]
pub struct Projection {
    pub(super) units: Vec<Unit>,
}

#[derive(Default)]
pub(super) struct Unit {
    pub slots: Vec<(u32, FixedSlot)>,
    // Sparse by function ordinal, with bitsets for parameter registers and property PCs.
    pub floats: Vec<(u32, u32, u64)>,
    // The final bit distinguishes a prediction from a sealed target for --explain.
    pub forwards: Vec<(u32, FunctionRef, bool)>,
}

impl Projection {
    #[cold]
    pub fn capture(primary: &AnalyzedWorld, cli: Option<&AnalyzedWorld>) -> Self {
        let mut projection = Self::default();
        let stride = if cli.is_some() { 2 } else { 1 };
        projection
            .units
            .resize_with(primary.units.len() * stride, Unit::default);
        for (variant, world) in std::iter::once(primary).chain(cli).enumerate() {
            let strict = world.program_facts.mode == BuildMode::Strict;
            let physical: Vec<_> = world
                .units
                .iter()
                .map(|u| {
                    primary
                        .units
                        .binary_search_by_key(&u.file.relative_path.as_str(), |p| {
                            p.file.relative_path.as_str()
                        })
                        .ok()
                        .map(|i| i * stride + variant)
                })
                .collect();
            for (i, unit) in world.units.iter().enumerate() {
                let Some(row) = physical[i] else { continue };
                let hints = &mut projection.units[row];
                for (j, f) in unit.unit.functions.iter().enumerate() {
                    let at = FunctionRef {
                        unit: UnitRef(i as u32),
                        function: j as u32 + 1,
                    };
                    let sealed = if strict && let Ok(summary) = world.native.summary(at) {
                        hints.slots.extend(
                            world
                                .native
                                .slots(at)
                                .filter(|s| !s.write)
                                .map(|s| (at.function, s)),
                        );
                        sealed_forward(world, at, f, summary.shape)
                    } else {
                        None
                    };
                    super::guarded::predict(world, at, f, hints);
                    if let Some(mut target) =
                        sealed.or_else(|| super::guarded::forward(world, at, f))
                        && let Some(id) = physical[target.unit.0 as usize]
                    {
                        target.unit = UnitRef(id as u32);
                        hints.forwards.push((at.function, target, sealed.is_none()));
                    }
                }
            }
        }
        projection
    }
}

fn sealed_forward(
    world: &AnalyzedWorld,
    at: FunctionRef,
    f: &Function,
    shape: Shape,
) -> Option<FunctionRef> {
    let Shape::Forward(target) = shape else {
        return None;
    };
    if !world.native.summary(target).ok()?.inlineable() {
        return None;
    }
    if matches!(f.instructions.first(), Some(I::CallMethod { .. }))
        && sealed(world, at, f) != Some(target)
    {
        return None;
    }
    Some(target)
}

fn sealed(world: &AnalyzedWorld, at: FunctionRef, f: &Function) -> Option<FunctionRef> {
    let i = at.unit.0 as usize;
    let u = &world.units[i].unit;
    let I::CallMethod { site, .. } = f.instructions[0] else {
        return None;
    };
    let site = f.method_sites.get(site.index())?;
    let class = if site.this {
        let c = u
            .classes
            .iter()
            .position(|c| c.methods.iter().any(|m| m.function.0 + 1 == at.function))?;
        *world.unit_facts[i].classes.get(c)?
    } else {
        let ty = f.parameters.get(site.receiver.index())?.ty?;
        let [id] = u.types.get(ty.index())?.classes.as_slice() else {
            return None;
        };
        let name = u
            .names
            .get(id.index())?
            .trim_start_matches('\\')
            .to_ascii_lowercase();
        ClassRef(
            world
                .program_facts
                .classes
                .binary_search_by(|c| c.name.as_ref().cmp(&name))
                .ok()? as u32,
        )
    };
    world.sealed_method(class, u.names.get(site.method.index())?)
}

/// Only replace a complete forwarding call. Preserve the bytecode IP of
/// Return, so a failed checked operation exits at the original call (IP 0).
/// The summary proves the shape but carries no argument permutation.
pub(super) fn inline(f: &Function, target: &Function) -> Option<Code> {
    let (len, operation) = operation(f, target)?;
    let mut code = f.instructions.clone();
    code[..len].fill(I::Nop);
    code[0] = operation;
    Some(code)
}

pub(super) fn operation(f: &Function, target: &Function) -> Option<(usize, I)> {
    let body = |f: &Function| {
        f.instructions.len() - usize::from(matches!(f.instructions.last(), Some(I::ReturnNull)))
    };
    let [call @ .., I::Return { src: dst }] = f.instructions.get(..body(f))? else {
        return None;
    };
    let args = match call {
        [
            I::CallDirect {
                args,
                count: 1,
                by_copy: true,
                result: CallResult::Used,
                ..
            },
        ] if target.parameters.len() == 1 => [*args, *args],
        [
            I::CallDirect {
                args,
                count: 2,
                by_copy: true,
                result: CallResult::Used,
                ..
            },
        ] => [*args, Reg(args.0.checked_add(1)?)],
        [
            I::InitCall { .. } | I::CallMethod { .. },
            rest @ ..,
            I::Call {
                result: CallResult::Used,
                ..
            },
        ] => {
            let rest = match rest {
                [I::FetchThis { .. }, I::InitMethodCall { .. }, sends @ ..]
                | [I::InitMethodCall { .. }, sends @ ..] => sends,
                _ => rest,
            };
            let rest = if let [sends @ .., I::Clear { .. }] = rest {
                sends
            } else {
                rest
            };
            match rest {
                [I::SendLocal { local: a }, I::SendLocal { local: b }] => [*a, *b],
                [I::SendLocal { local: a }] if target.parameters.len() == 1 => [*a, *a],
                _ => return None,
            }
        }
        _ => return None,
    };
    // Guard every sent argument as an integer, even if both are the same local.
    let [op, I::Return { src }] = target.instructions.get(..body(target))? else {
        return None;
    };
    let valid = |op| matches!(op, BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply);
    let operation = match *op {
        I::Binary {
            op,
            dst: out,
            lhs,
            rhs,
        } if target.parameters.len() == 2 && lhs != rhs && *src == out && valid(op) => I::Binary {
            op,
            dst: *dst,
            lhs: *args.get(lhs.index())?,
            rhs: *args.get(rhs.index())?,
        },
        I::BinaryInt {
            op,
            dst: out,
            lhs: Reg(0),
            rhs,
        } if target.parameters.len() == 1 && *src == out && valid(op) => I::BinaryInt {
            op,
            dst: *dst,
            lhs: args[0],
            rhs,
        },
        _ => return None,
    };
    Some((call.len(), operation))
}
