//! Scalar callees for native regions. Only a checked integer result can
//! bypass a frame. The runtime still verifies the live declaration and
//! remaining frame budget before entering a region.
//!
//! Specialization candidates for **already bound** PHP calls. A summary proves
//! a bounded body shape, never purity. Keep the original argument and return
//! checks, visibility, called scope, receiver and method identity guards.
//! A frameless entry must reconstruct the frame before any observable event
//! (including reentry, diagnostics, coercions and destruction) or decline.
//! Exit at the current PC, never replay a completed write or a forwarded call.
//!
//! The image retains FAST_CANDIDATE for successful summaries and INLINE_LEAF
//! for the small straight-line subset. Check FunctionFlags::type_needs first.
//! The richer shape, rejection and slot data live on the analyzed world.

mod body;
mod members;
#[cfg(test)]
mod tests;

use super::{AnalyzedWorld, CompiledWorldUnit, declarations::ClassSite, type_facts::SEALED};
use phera_bytecode::{facts::*, *};

pub use super::type_facts::refine_returns;
use phera_bytecode::Instruction as I;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScalarLeaf {
    pub op: BinaryOp,
    pub rhs: i32,
    pub depth: u8,
}

/// CallDirect targets are local to the same unit. Propagate a checked
/// operation through pure forwarding calls until no new target qualifies.
/// Four is the maximum chain the VM can revalidate on entry.
pub fn scalar_leaves(unit: &CompiledUnit) -> Vec<Option<ScalarLeaf>> {
    let mut leaves = vec![None; unit.functions.len()];
    let mut forwards = Vec::new();
    for (index, f) in unit.functions.iter().enumerate() {
        let [arg] = f.parameters.as_slice() else {
            continue;
        };
        let accepts_int = |ty: Option<phera_bytecode::TypeId>| {
            ty.is_none_or(|id| {
                unit.types
                    .get(id.index())
                    .is_some_and(|ty| ty.mask.intersects(TypeMask::INT))
            })
        };
        if !accepts_int(arg.ty) || !accepts_int(f.return_type) {
            continue;
        }
        let Ok(code) = body::body_code(f) else {
            continue;
        };
        match *code {
            [
                I::BinaryInt {
                    op: op @ (BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply),
                    lhs: Reg(0),
                    rhs,
                    dst,
                },
                I::Return { src },
            ] if dst == src => {
                leaves[index] = Some(ScalarLeaf { op, rhs, depth: 1 });
            }
            [
                I::CallDirect {
                    function,
                    args: Reg(0),
                    count: 1,
                    result: CallResult::Used,
                    dst,
                    ..
                },
                I::Return { src },
            ] if dst == src => {
                forwards.push((index, function.index()));
            }
            _ => {}
        }
    }
    for depth in 2..=4 {
        let mut changed = false;
        for &(from, to) in &forwards {
            if let Some(&Some(leaf)) = leaves.get(to)
                && leaf.depth + 1 == depth
            {
                leaves[from] = Some(ScalarLeaf { depth, ..leaf });
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    leaves
}

/// Entry and distinct backward branch destinations, in bytecode order.
pub fn native_entries(code: &phera_bytecode::Code) -> Vec<usize> {
    let mut entries = vec![0];
    for (ip, op) in code.iter().enumerate() {
        if let Some(t) = super::control::branch_target(op)
            && t.index() <= ip
        {
            entries.push(t.index());
        }
    }
    entries.sort_unstable();
    entries.dedup();
    entries
}

/// A single, guarded, value-argument method site in a short caller.
/// The original instructions remain the only deoptimization targets.
pub struct MethodPlan {
    pub code: phera_bytecode::Code,
    pub site: phera_bytecode::MethodSiteId,
    pub target: phera_bytecode::Code,
    pub leaf: ScalarLeaf,
    pub receiver: Option<Reg>,
    pub at: usize,
}

/// Specialize a monomorphic method only when its general call sequence has
/// no other incoming edges. The fast form reads a non-consuming local. Any
/// failure before the call therefore resumes at the original CallMethod.
/// The runtime must also check the live site's scope, class and exact body.
pub fn method_plan(
    unit: &CompiledUnit,
    ordinal: usize,
    lookup: impl FnOnce(phera_bytecode::facts::UnitRef) -> Option<std::sync::Arc<CompiledUnit>>,
) -> Option<MethodPlan> {
    use phera_bytecode::facts::CallFlags;
    use phera_bytecode::{FunctionId, SiteArgument};
    let f = unit.functions.get(ordinal.checked_sub(1)?)?;
    let facts = unit.facts.as_ref()?.functions.get(ordinal)?;
    let [call] = facts.calls.as_ref() else {
        return None;
    };
    if !call.flags.contains(CallFlags::METHOD_GUARD)
        || call.flags.contains(CallFlags::BIMORPHIC)
        || f.method_sites.len() != 1
        || f.instructions
            .iter()
            .any(|op| matches!(op, I::CallDirect { .. }))
    {
        return None;
    }
    let at = call.at as usize;
    let I::CallMethod {
        site,
        dst,
        result: CallResult::Used,
    } = *f.instructions.get(at)?
    else {
        return None;
    };
    let s = f.method_sites.get(site.index())?;
    let [SiteArgument::Local(args)] = *f.site_arguments.get(s.argument_range())? else {
        return None;
    };
    let after = s.after.index();
    if s.receiver_taken
        || after <= at + 1
        || after >= f.instructions.len()
        || f.instructions
            .iter()
            .filter_map(super::control::branch_target)
            .any(|t| (at + 1..after).contains(&t.index()))
    {
        return None;
    }
    let callee = lookup(call.target.unit)?;
    let index = (call.target.function as usize).checked_sub(1)?;
    let leaf = scalar_leaves(&callee).get(index).copied().flatten()?;
    // The guard pins and rechecks this entire callee. Forwarding to a
    // different unit's free function would need an extra declaration guard.
    if leaf.depth != 1 {
        return None;
    }
    let mut code = f.instructions.clone();
    code[at] = I::CallDirect {
        function: FunctionId(index as u32),
        args,
        count: 1,
        dst,
        result: CallResult::Used,
        by_copy: true,
    };
    code[at + 1..after].fill(I::Nop);
    Some(MethodPlan {
        code,
        site,
        target: callee.functions[index].instructions.clone(),
        leaf,
        receiver: (!s.this).then_some(s.receiver),
        at,
    })
}

/// Includes fallback instructions. The only omitted PC is the compiler's
/// unreachable final ReturnNull. PCs and counts therefore fit in a byte.
const MAX_BODY: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    StraightLine,
    Branching,
    /// Exactly one call, returning the result of a small non-forwarding body.
    Forward(FunctionRef),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub shape: Shape,
    pub instructions: u8,
    /// UNIT_LOADED refers to the forwarded target. Establish this at the
    /// call site or perform ordinary PHP lookup before using the target.
    pub needs: Assumptions,
}

impl Summary {
    /// Inline only the smaller bodies. A wrapper still has a logical PHP frame.
    pub fn inlineable(self) -> bool {
        self.instructions <= 8
    }

    /// A forwarding wrapper can inline its callee but requires a call boundary.
    pub fn frameless(self) -> bool {
        !matches!(self.shape, Shape::Forward(_))
    }
}

/// First reason a body was excluded from direct native entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    NotNamed,
    OpenWorld,
    Declaration,
    Trait,
    Layout,
    Magic,
    Override,
    Visibility,
    Readonly,
    Uninitialized,
    Reference,
    Arguments,
    Frame,
    ControlFlow,
    TooLarge,
    Unsupported,
    Callee,
}

/// The first step of a `$this` path. All possible receivers have this slot.
/// The value may still be unset, lazy, deferred, or a reference. Check those
/// states, property types and array keys before proceeding. A static read
/// uses request-local static storage and never yields an instance slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedSlot {
    pub at: u8,
    pub slot: u16,
    pub write: bool,
}

type Candidate = Result<Summary, Rejection>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Unit {
    functions: Box<[Candidate]>,
    // Sparse, sorted by (function, PC). No per-function property allocation.
    slots: Vec<(u32, FixedSlot)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeFacts {
    units: Box<[Unit]>,
}

impl NativeFacts {
    /// Success means a direct-native candidate, subject to the module's guards.
    pub fn summary(&self, at: FunctionRef) -> Result<Summary, Rejection> {
        self.units
            .get(at.unit.0 as usize)
            .and_then(|u| u.functions.get(at.function as usize))
            .copied()
            .unwrap_or(Err(Rejection::NotNamed))
    }

    pub fn slots(&self, at: FunctionRef) -> impl Iterator<Item = FixedSlot> + '_ {
        let slots = self
            .units
            .get(at.unit.0 as usize)
            .map_or(&[][..], |u| &u.slots[..]);
        slots[slots.partition_point(|(id, _)| *id < at.function)..]
            .iter()
            .take_while(move |(id, _)| *id == at.function)
            .map(|(_, slot)| *slot)
    }
}

impl AnalyzedWorld {
    /// Public instance dispatch for this class and all its subtypes. Retain
    /// normal binding (including lazy receivers) and guard the loaded unit.
    pub fn sealed_method(&self, class: ClassRef, name: &str) -> Option<FunctionRef> {
        let target = super::hierarchy::instance_method(
            &self.program_facts,
            class,
            &name.to_ascii_lowercase(),
        )?;
        self.native.summary(target).ok()?;
        Some(target)
    }
}

struct Context<'a> {
    program: &'a ProgramFacts,
    units: &'a [CompiledWorldUnit],
    sites: &'a [Option<ClassSite>],
}

#[derive(Clone, Copy)]
struct Owner {
    class: ClassRef,
    is_static: bool,
}

pub(super) fn analyze(
    units: &[CompiledWorldUnit],
    program: &ProgramFacts,
    all: &mut [UnitBuildFacts],
    sites: &[Option<ClassSite>],
) -> NativeFacts {
    let cx = Context {
        program,
        units,
        sites,
    };
    let mut result = NativeFacts {
        units: units
            .iter()
            .map(|world| Unit {
                functions: vec![Err(Rejection::NotNamed); world.unit.functions.len() + 1].into(),
                slots: Vec::new(),
            })
            .collect(),
    };
    for (_, decl, at) in &program.functions {
        let unit = &mut result.units[at.unit.0 as usize];
        let entry = &mut unit.functions[at.function as usize];
        *entry = if matches!(decl, DeclUniqueness::Unique { hoisted: true, .. }) {
            cx.body(*at, None, &mut unit.slots)
        } else {
            Err(Rejection::Declaration)
        };
    }
    for (facts, out) in all.iter().zip(&mut result.units) {
        let unit = &units[facts.unit.0 as usize].unit;
        for (i, (d, &class)) in unit.classes.iter().zip(&facts.classes).enumerate() {
            if sites[class.0 as usize]
                .is_some_and(|s| s.unit != facts.unit.0 || s.class.index() != i)
            {
                continue;
            }
            let family = cx.family(class);
            for m in &d.methods {
                let at = FunctionRef {
                    unit: facts.unit,
                    function: m.function.0 + 1,
                };
                let Some(entry) = out.functions.get_mut(at.function as usize) else {
                    continue;
                };
                let start = out.slots.len();
                *entry = family.and_then(|()| {
                    cx.method(class, unit, m)?;
                    let owner = Owner {
                        class,
                        is_static: m.is_static,
                    };
                    cx.body(at, Some(owner), &mut out.slots)
                });
                if entry.is_err() {
                    out.slots.truncate(start);
                }
            }
        }
        out.slots.sort_unstable_by_key(|(id, slot)| (*id, slot.at));
    }
    // A single second pass handles forward references, mutual recursion and
    // declaration order. A forwarding target must itself be a leaf.
    for (index, facts) in all.iter_mut().enumerate() {
        for (i, f) in facts.functions.iter_mut().enumerate() {
            let Ok(summary) = result.units[index].functions[i] else {
                continue;
            };
            if let Shape::Forward(target) = summary.shape
                && !result.summary(target).is_ok_and(Summary::frameless)
            {
                result.units[index].functions[i] = Err(Rejection::Callee);
                continue;
            }
            f.flags = f
                .flags
                .union(FunctionFlags::FAST_CANDIDATE)
                .with_type_needs(summary.needs);
            if summary.inlineable() && summary.shape == Shape::StraightLine {
                f.flags = f.flags.union(FunctionFlags::INLINE_LEAF);
            }
        }
    }
    result
}
