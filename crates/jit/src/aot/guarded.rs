//! Open-world predictions. Nothing here establishes a runtime binding.
//! Keep only hints the existing tag, property or dispatch guards can test.
use super::{Function, I, strict::Unit};
use phera_analyzer::sound::{AnalyzedWorld, native::FixedSlot};
use phera_bytecode::{
    FetchMode, Step,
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
