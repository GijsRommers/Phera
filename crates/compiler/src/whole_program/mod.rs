//! Guarded specialization of small PHP calls after per-file register allocation.
mod cha;
mod inliner;
mod post_opt;
mod summary;

use phera_bytecode::{CompiledUnit, FunctionId, UnitMetadata};
use std::collections::BTreeSet;
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WholeProgramStats {
    pub world_id: u32,
    pub units_analyzed: usize,
    pub units_modified: usize,
    pub classes_indexed: usize,
    pub monomorphic_methods: usize,
    pub sites_inlined: usize,
    pub constants_folded: usize,
}

// Reserve 0 for ordinary compilation and 1 for the immutable image.
static NEXT_WORLD: AtomicU32 = AtomicU32::new(2);

pub fn optimize_world(
    units: &mut [CompiledUnit],
    classes: &BTreeSet<String>,
    functions: &BTreeSet<String>,
) -> WholeProgramStats {
    let Ok(id) =
        NEXT_WORLD.try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
    else {
        return WholeProgramStats::default();
    };
    optimize(units, classes, functions, id)
}

pub fn optimize_world_deterministic(
    units: &mut [CompiledUnit],
    classes: &BTreeSet<String>,
    functions: &BTreeSet<String>,
) -> WholeProgramStats {
    optimize(units, classes, functions, 1)
}

fn optimize(
    units: &mut [CompiledUnit],
    classes: &BTreeSet<String>,
    functions: &BTreeSet<String>,
    id: u32,
) -> WholeProgramStats {
    // Do not re-stamp code which may depend on an older set of declarations.
    if units.is_empty() || units.iter().any(|u| u.cha_world != 0) {
        return WholeProgramStats::default();
    }
    let world = cha::World::build(units, classes, functions);
    let mut stats = WholeProgramStats {
        world_id: id,
        units_analyzed: units.len(),
        classes_indexed: world.classes.len(),
        monomorphic_methods: world
            .classes
            .iter()
            .flat_map(|c| c.methods.values())
            .filter(|m| m.monomorphic)
            .count(),
        ..Default::default()
    };
    // Finish all reads before editing any unit. This also keeps output
    // independent of Composer discovery order.
    let mut changes = Vec::new();
    for (u, unit) in units.iter().enumerate() {
        for i in 0..unit.functions.len() {
            let sites = inliner::sites(
                units,
                &world,
                cha::Body {
                    unit: u,
                    function: FunctionId(i as u32),
                },
            );
            if !sites.is_empty() {
                stats.sites_inlined += sites.len();
                stats.constants_folded += sites.iter().map(|s| s.summary.folded).sum::<usize>();
                changes.push((u, i, sites));
            }
        }
    }
    let mut changes = changes.into_iter().peekable();
    for (u, unit) in units.iter_mut().enumerate() {
        unit.cha_world = id;
        let mut changed = false;
        while let Some((_, i, sites)) = changes.next_if(|(idx, ..)| *idx == u) {
            inliner::apply(&mut unit.functions[i], &mut unit.constants, sites);
            changed = true;
        }
        if changed {
            stats.units_modified += 1;
            if unit.metadata.is_some() {
                unit.metadata = Some(Arc::new(UnitMetadata::new(unit)));
            }
        }
    }
    stats
}
