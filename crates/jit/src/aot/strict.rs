//! Build-only predictions and strict facts. Store physical unit
//! numbers, keeping the CLI and web worlds of a dual-target image separate.
use phera_analyzer::sound::{AnalyzedWorld, native::FixedSlot};
use phera_bytecode::facts::{BuildMode, FunctionRef, UnitRef};

#[derive(Default)]
pub struct Projection {
    pub(super) units: Vec<Unit>,
}

#[derive(Default)]
pub(super) struct Unit {
    pub slots: Vec<(u32, FixedSlot)>,
    // Sparse by function ordinal, with bitsets for parameter registers and property PCs.
    pub floats: Vec<(u32, u32, u64)>,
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
                    if strict && world.native.summary(at).is_ok() {
                        hints.slots.extend(
                            world
                                .native
                                .slots(at)
                                .filter(|s| !s.write)
                                .map(|s| (at.function, s)),
                        );
                    }
                    super::guarded::predict(world, at, f, hints);
                }
            }
        }
        projection
    }
}
