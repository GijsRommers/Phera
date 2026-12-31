//! Open-world predictions. Nothing here establishes a runtime binding.
//! Keep only hints the existing tag, property or dispatch guards can test.
use super::{CompiledUnit, Function, I, TypeMask, strict::Unit};
use phera_analyzer::sound::{AnalyzedWorld, native::FixedSlot};
use phera_bytecode::{
    ArgumentLayout, CallResult, FetchMode, Step,
    facts::{ClassRef, FunctionRef, PropFlags, SoundMask},
};

// One bit per argument register and per property instruction in the
// bounded regions considered below. The masks never enter the package.
const _: () = assert!(crate::REGS <= 32 && crate::MAX_OPS <= 64);

fn owner(world: &AnalyzedWorld, at: FunctionRef) -> Option<ClassRef> {
    let i = at.unit.0 as usize;
    let classes = &world.units[i].unit.classes;
    let index = classes.iter().position(|c| {
        c.methods
            .iter()
            .any(|m| !m.is_static && m.function.0 + 1 == at.function)
    })?;
    world.unit_facts[i].classes.get(index).copied()
}

/// Only predict a number. The live property cache must independently prove
/// readable class, exact slot and visibility for the current receiver and
/// scope. Never use a prediction to read through a cold or stale cache.
fn slot(world: &AnalyzedWorld, at: FunctionRef, f: &Function, op: I) -> Option<(u16, bool)> {
    let I::FetchProp {
        is_this,
        object,
        path,
        mode: FetchMode::Read,
        ..
    } = op
    else {
        return None;
    };
    let [Step::Property(id)] = f.paths.get(path.index())?.steps.as_slice() else {
        return None;
    };
    let class = if is_this {
        owner(world, at)?
    } else {
        world
            .parameter_type(at, object.index())
            .and_then(|t| t.bound)
            .or_else(|| {
                world
                    .speculative_hints()
                    .parameter(at, object.index())?
                    .exact_class
            })?
    };
    let class = world
        .class_candidates(class)?
        .single_concrete
        .unwrap_or(class);
    let name = world.units[at.unit.0 as usize]
        .unit
        .names
        .get(id.index())?
        .as_bytes();
    let mut matching = world
        .guarded_layout(class)?
        .slots
        .iter()
        .enumerate()
        .filter(|(_, p)| p.key.rsplit(|&b| b == 0).next() == Some(name));
    let (index, p) = matching.next()?;
    if matching.next().is_some()
        || p.flags.contains(PropFlags::HAS_HOOKS)
        || p.flags.contains(PropFlags::STATIC)
        || index >= u16::MAX as usize
    {
        return None;
    }
    let slot = index as u16;
    Some((
        slot,
        world
            .slot_type(class, slot)
            .is_some_and(|ty| ty.mask == SoundMask::FLOAT),
    ))
}

pub(super) fn predict(world: &AnalyzedWorld, at: FunctionRef, f: &Function, unit: &mut Unit) {
    if f.instructions.len() > crate::MAX_OPS || f.is_generator || f.returns_reference {
        return;
    }
    let mut floats = 0u32;
    let mut props = 0u64;
    let mut numeric = false;
    for (pc, &op) in f.instructions.iter().enumerate() {
        numeric |= matches!(op, I::Binary { .. } | I::BinaryInt { .. });
        if let Some((slot, float)) = slot(world, at, f, op) {
            let mut known = unit.slots.iter().rev().take_while(|s| s.0 == at.function);
            if !known.any(|(_, s)| s.at as usize == pc) {
                unit.slots.push((
                    at.function,
                    FixedSlot {
                        at: pc as u8,
                        slot,
                        write: false,
                    },
                ));
            }
            if float {
                props |= 1u64 << pc;
            }
        }
    }
    if numeric {
        for (i, p) in f.parameters.iter().take(crate::REGS).enumerate() {
            if p.ty.is_none()
                && !p.by_reference
                && !p.variadic
                && world
                    .speculative_hints()
                    .parameter(at, i)
                    .and_then(|h| h.single_tag())
                    == Some(SoundMask::FLOAT)
            {
                floats |= 1u32 << i;
            }
        }
    }
    if floats != 0 || props != 0 {
        unit.floats.push((at.function, floats, props));
    }
}

fn plain(f: &Function) -> bool {
    !f.is_generator
        && !f.returns_reference
        && !f.observes_arguments
        && !f.dynamic_scope
        && f.statics.is_empty()
        && f.handlers.is_empty()
        && f.captures == 0
        && f.argument_layout == ArgumentLayout::Fixed
        && !f
            .parameters
            .iter()
            .any(|p| p.variadic || p.by_reference || p.has_default)
}

fn is_int(unit: &CompiledUnit, id: phera_bytecode::TypeId) -> bool {
    unit.types
        .get(id.index())
        .is_some_and(|t| t.mask == TypeMask::INT && t.classes.is_empty() && !t.intersection)
}

/// Reconstruct the argument proof from both immutable declarations. Only
/// direct parameter reads at entry are eligible, with no intervening PHP.
pub(super) fn checked_ints(
    caller: &CompiledUnit,
    f: &Function,
    rewrite: &super::Code,
    unit: &CompiledUnit,
    ordinal: usize,
) -> bool {
    let proven = |reg: phera_bytecode::Reg| {
        f.parameters
            .get(reg.index())
            .and_then(|p| p.ty)
            .is_some_and(|id| is_int(caller, id))
    };
    plain(f)
        && int_signature(unit, ordinal)
        && match rewrite[0] {
            I::Binary { lhs, rhs, .. } => proven(lhs) && proven(rhs),
            I::BinaryInt { lhs, .. } => proven(lhs),
            _ => false,
        }
}

/// Rechecked when binding the package. Integer machine operations guard all
/// sent arguments before use, and overflow exits before the original call.
/// No named type, optional argument or observable attribute participates.
fn int_signature(unit: &CompiledUnit, ordinal: usize) -> bool {
    let Some(i) = ordinal.checked_sub(1) else {
        return false;
    };
    let Some(f) = unit.functions.get(i) else {
        return false;
    };
    let integer = |id| is_int(unit, id);
    (1..=2).contains(&f.parameters.len())
        && plain(f)
        && unit
            .function_metadata
            .get(i)
            .is_some_and(|m| m.declaration.attributes.is_empty())
        && f.parameters.iter().all(|p| p.ty.is_some_and(integer))
        && f.return_type.is_none_or(integer)
}

/// Select only a complete forwarding expression. The candidate from
/// guarded_calls includes guarded_method resolution. Even for a predicted
/// exact receiver the optimization uses no class fact. The VM resolves
/// the live call site and checks the exact pinned callee code every time.
pub(super) fn forward(world: &AnalyzedWorld, at: FunctionRef, f: &Function) -> Option<FunctionRef> {
    if f.instructions.len() > crate::MAX_OPS || !plain(f) {
        return None;
    }
    let (dst, count) = match *f.instructions.first()? {
        I::CallMethod {
            site,
            dst,
            result: CallResult::Used,
        } => {
            let site = f.method_sites.get(site.index())?;
            if site.receiver_taken
                || !matches!(f.instructions.get(site.after.index()), Some(I::Return { src }) if *src == dst)
            {
                return None;
            }
            (dst, site.arguments)
        }
        I::CallDirect {
            dst,
            count,
            by_copy: true,
            result: CallResult::Used,
            ..
        } if matches!(f.instructions.get(1), Some(I::Return { src }) if *src == dst) => {
            (dst, count)
        }
        _ => return None,
    };
    if dst.index() < f.locals.len() || !(1..=2).contains(&count) {
        return None;
    }
    let call = world.guarded_calls(at).into_iter().find(|c| c.at == 0)?;
    if call.exact_arguments != (1u64 << count) - 1 {
        return None;
    }
    let target = call.target;
    let u = &world.units.get(target.unit.0 as usize)?.unit;
    let n = target.function as usize;
    if !int_signature(u, n) {
        return None;
    }
    let callee = &u.functions[n - 1];
    if callee.parameters.len() != count as usize {
        return None;
    }
    super::strict::operation(f, callee)?;
    Some(target)
}
