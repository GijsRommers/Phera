//! Scalar callees for native regions. Only a checked integer result can
//! bypass a frame. The runtime still verifies the live declaration and
//! remaining frame budget before entering a region.

pub use super::type_facts::refine_returns;
use phera_bytecode::{BinaryOp, CallResult, CompiledUnit, Instruction as I, Reg, TypeMask};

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
        if f.is_generator
            || f.returns_reference
            || !f.handlers.is_empty()
            || arg.variadic
            || arg.by_reference
            || !accepts_int(arg.ty)
            || !accepts_int(f.return_type)
        {
            continue;
        }
        // The PHP compiler appends an implicit null return after a final
        // explicit return. It is unreachable in both straight-line shapes.
        let code = f
            .instructions
            .strip_suffix(&[I::ReturnNull])
            .unwrap_or(&f.instructions);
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
