//! Ahead-of-time native regions, indexed by the exact immutable bytecode
//! allocation of a verified embedded image. A separately opened image, even
//! one with identical PHP source, cannot borrow those entries.
#![forbid(unsafe_code)]

mod codegen;
mod guarded;
mod package;
mod strict;
pub use package::{open_current, write};
pub use strict::Projection;

use super::{
    Exit, FLOAT, INPUTS, INT, Layout, Leaf, Method, MethodKind, Plan, REGS, Request, Window,
    native::Text,
};
use phera_analyzer::sound::native::{
    MethodPlan, ScalarLeaf, method_plan, native_entries, scalar_leaves,
};
use phera_aot::{AotImage, ImageInput};
use phera_bytecode::{
    Code, CompiledUnit, Function, Instruction as I, MethodSiteId, TypeMask, facts::SoundMask,
};
use phera_value::Value;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, Weak};

/// Only the owning CLI invocation keeps a strong reference outside calls.
/// There is at most one executable per process. No request values are shared.
static CURRENT: OnceLock<Weak<Program>> = OnceLock::new();

pub struct Application {
    pub image: Arc<AotImage>,
    _program: Arc<Program>,
}

struct Program {
    text: Option<Text>,
    entries: HashMap<(usize, usize), Entry>,
    trace: bool,
}

struct Entry {
    // Pin the exact allocation whose address is the lookup key.
    _code: Code,
    layout: Layout,
    offset: usize,
    /// The method that a specialized call site must still reach.
    target: Option<Code>,
    // Exact layouts have fewer than u16::MAX slots. MAX means dynamic.
    slots: [u16; INPUTS],
}

fn key(code: &Code, ip: usize) -> (usize, usize) {
    (code.as_ptr() as usize, ip)
}

#[inline]
pub fn installed() -> bool {
    CURRENT.get().is_some()
}

pub(super) fn has_entry(code: &Code) -> bool {
    CURRENT
        .get()
        .and_then(Weak::upgrade)
        .is_some_and(|p| p.entries.contains_key(&key(code, 0)))
}

/// Whether the package has code for a loop of this function.
pub(super) fn has_loop(code: &Code) -> bool {
    CURRENT.get().and_then(Weak::upgrade).is_some_and(|p| {
        super::loop_starts(code).any(|start| p.entries.contains_key(&key(code, start)))
    })
}

pub(super) fn run(
    exit: &mut Exit,
    req: &Request<'_>,
    property: &impl Fn(usize, I, Option<u16>) -> Option<(u16, Value)>,
    method: &impl Fn(MethodSiteId, Option<&Code>) -> Option<(Method, Option<Value>)>,
) -> Option<()> {
    let program = CURRENT.get()?.upgrade()?;
    let entry = program.entries.get(&key(req.code, req.ip))?;
    if req.budget == 0 {
        return None;
    }
    if entry
        .layout
        .calls
        .iter()
        .any(|&(id, leaf)| (req.resolve)(id) != Some(leaf))
    {
        return None;
    }
    entry.layout.load_into(
        &mut exit.window,
        (req.slots, req.constants),
        |i, op| {
            let slot = entry.slots[i];
            property(
                entry.layout.inputs[i].0,
                op,
                (slot != u16::MAX).then_some(slot),
            )
            .map(|(_, v)| v)
        },
        &|site| method(site, entry.target.as_ref()),
    )?;
    let text = program.text.as_ref()?;
    let (result, cursor) = entry.layout.invoke(
        &mut exit.window,
        req.snapshot,
        req.budget as u64,
        |window, budget| text.invoke(entry.offset, window, budget, req.slots),
    )?;
    let ip = result as u32 as usize;
    let effect = ip == super::EFFECT;
    let ip = if effect { entry.layout.effect? } else { ip };
    let work = req.budget - (result >> 32) as usize;
    if program.trace {
        eprintln!("aot exit {} @{} -> {ip} work={work}", req.name, req.ip);
    }
    exit.predicate = entry.layout.predicate();
    exit.append = entry.layout.append;
    exit.trace = program.trace;
    exit.cursor = cursor;
    exit.effect = effect;
    exit.ip = ip;
    exit.work = work;
    exit.writes = entry.layout.writes;
    Some(())
}

/// Index rows contain the region and fixed slots. Unit and ordinal are
/// PHB numbers, with zero denoting top-level code. No pointer is persisted.
struct Output {
    index: Vec<u8>,
    text: Vec<u8>,
    stats: Stats,
}

#[derive(Default, Debug)]
pub struct Stats {
    pub compiled: usize,
    pub fallback: usize,
    pub regions: usize,
    pub bytes: usize,
    pub direct_calls: usize,
    pub property_reads: usize,
    pub fixed_slots: usize,
    pub methods: usize,
}

fn body(unit: &CompiledUnit, ordinal: usize) -> Option<&Function> {
    if ordinal == 0 {
        Some(&unit.main)
    } else {
        unit.functions.get(ordinal - 1)
    }
}

fn specialize(
    files: &[phera_aot::ImageFileEntry],
    unit: &CompiledUnit,
    id: u32,
    ordinal: usize,
    load: impl FnOnce(u32) -> Option<Arc<CompiledUnit>>,
) -> Option<MethodPlan> {
    let f = body(unit, ordinal)?;
    if f.instructions.len() > super::MAX_OPS || f.method_sites.len() != 1 {
        return None;
    }
    let caller = files.get(unit.facts.as_ref()?.unit.0 as usize)?;
    method_plan(unit, ordinal, |target| {
        let file = files.get(target.0 as usize)?;
        load(if caller.unit_web == Some(id) {
            file.unit_web?
        } else {
            file.unit_cli?
        })
    })
}

impl Plan<'_> {
    /// Preserve the same input numbering as the emitter, including getter
    /// calls and excluding the general call sequence they bypass.
    fn inputs(&self) -> impl Iterator<Item = (usize, I)> + '_ {
        self.layout
            .inputs
            .iter()
            .map(|&(ip, op)| (ip - self.start, op))
    }
}

fn fixed_slots(unit: &CompiledUnit, ordinal: usize, plan: &Plan<'_>) -> [u16; INPUTS] {
    let mut slots = [u16::MAX; INPUTS];
    let Some(facts) = unit.facts.as_ref().and_then(|u| u.functions.get(ordinal)) else {
        return slots;
    };
    for (input, (i, op)) in plan.inputs().enumerate() {
        if matches!(op, I::FetchProp { .. })
            && let Some(p) = facts.props.iter().find(|p| {
                p.at as usize == plan.start + i
                    && p.flags
                        .contains(phera_bytecode::facts::PropAccess::READ_EXACT)
            })
        {
            slots[input] = p.slot;
        }
    }
    slots
}

fn plan<'a>(
    unit: &CompiledUnit,
    f: &'a Function,
    ip: usize,
    leaves: &[Option<ScalarLeaf>],
    method: Option<&'a MethodPlan>,
) -> Result<Plan<'a>, (usize, &'static str)> {
    let closure = f.captures != 0 || f.name.starts_with("{closure");
    if ip != 0 && (closure || super::constructor(f)) {
        return Err((ip, "special frame outside entry"));
    }
    if f.is_generator {
        return Err((ip, "generator"));
    }
    if f.returns_reference {
        return Err((ip, "returns a reference"));
    }
    if !f.handlers.is_empty() && (f.name == "{main}" || ip != 0) {
        return Err((ip, "exception handlers"));
    }
    let plan = Plan::inspect_region(
        &f.instructions,
        ip,
        Some(&|id: phera_bytecode::FunctionId| {
            let leaf = leaves.get(id.index()).copied().flatten()?;
            Some(Leaf {
                op: leaf.op,
                rhs: leaf.rhs,
                depth: leaf.depth,
            })
        }),
        &|id| {
            let site = f.method_sites.get(id.index())?;
            if site.receiver_taken {
                return None;
            }
            let kind = match *f.site_arguments.get(site.argument_range())? {
                // The runtime accepts only a resolved PropGetter with a
                // readable slot and a matching return type at this site.
                [] => MethodKind::Getter,
                [phera_bytecode::SiteArgument::Local(arg)] => {
                    if let Some(proof) = method.filter(|m| m.site == id && m.leaf.depth == 1) {
                        MethodKind::Arithmetic {
                            arg,
                            op: proof.leaf.op,
                            rhs: proof.leaf.rhs,
                        }
                    } else if ip == 0
                        && let Some(I::CallMethod {
                            site: first, dst, ..
                        }) = f.instructions.first()
                        && *first == id
                        && matches!(
                            f.instructions.get(site.after.index()..),
                            Some([I::JumpIfNot { condition, .. }, I::Clear { reg }, I::Fetch {
                                mode: phera_bytecode::FetchMode::Isset, ..
                            }, ..]) if condition == dst && reg == dst
                        )
                    {
                        MethodKind::Isset { arg }
                    } else {
                        MethodKind::GuardedArithmetic { arg }
                    }
                }
                _ => return None,
            };
            Some(Method {
                receiver: (!site.this).then_some(site.receiver),
                after: site.after.index(),
                kind,
            })
        },
        Some(f),
    )?;
    // A closure can be rebound after packaging. Do not specialize its
    // receiver, visibility, called scope or forwarded method targets.
    // Captured slots are guarded just like ordinary registers. Resolution
    // at a terminal call remains with the VM and its live closure frame.
    if closure
        && (plan.layout.method.is_some()
            || plan.inputs().any(|(_, op)| {
                !matches!(
                    op,
                    I::Move { .. }
                        | I::LoadConst { .. }
                        | I::AssignConst { .. }
                        | I::LoadInt { .. }
                        | I::LoadBool { .. }
                        | I::LoadNull { .. }
                        | I::GuardBuiltin { .. }
                        | I::CallNativeDirect { .. }
                        | I::FetchIndex { .. }
                )
            }))
    {
        return Err((ip, "scope-dependent closure"));
    }
    for (offset, op) in plan.inputs() {
        if let I::CallNativeDirect { function, .. } = op
            && !unit.symbols.get(function.index()).is_some_and(|symbol| {
                matches!(
                    symbol.name.as_str(),
                    "str_contains" | "str_starts_with" | "str_ends_with"
                )
            })
        {
            return Err((ip + offset, "unsupported direct native"));
        }
        if super::complex_dimension(f, op) {
            return Err((ip + offset, "complex array path"));
        }
    }
    if !plan.worth_compiling(true) {
        return Err((ip, "counter or copy-only region stays in Tier 2"));
    }
    if let Some(at) = plan.ops.iter().enumerate().find_map(|(i, op)| {
        ((plan.skipped | plan.input_mask) & (1 << i) == 0 && matches!(op, I::FetchIndex { .. }))
            .then_some(i)
    }) {
        return Err((ip + at, "array access requires runtime helper"));
    }
    Ok(plan)
}

/// Hints only choose which tag to test. No declared or inferred type
/// removes an operand guard. The property callback still checks the class,
/// scope, initialization, visibility, lazy state and live slot.
fn hints(
    unit: &CompiledUnit,
    ordinal: usize,
    f: &Function,
    plan: &Plan<'_>,
    (floats, props): (u32, u64),
) -> Window {
    let mut tags = [INT; REGS + INPUTS];
    for r in super::indices(floats) {
        tags[r] = FLOAT;
    }
    for (tag, p) in tags[..REGS].iter_mut().zip(&f.parameters) {
        if p.ty
            .and_then(|id| unit.types.get(id.index()))
            .is_some_and(|t| t.mask == TypeMask::FLOAT)
        {
            *tag = FLOAT;
        }
    }
    let facts = unit.facts.as_ref().and_then(|u| u.functions.get(ordinal));
    for (input, (i, op)) in (REGS..).zip(plan.inputs()) {
        match op {
            I::FetchProp { .. } => {
                if (plan.start + i < 64 && props & (1u64 << (plan.start + i)) != 0)
                    || facts.is_some_and(|f| {
                        f.props.iter().any(|p| {
                            p.at as usize == plan.start + i && p.ty.mask == SoundMask::FLOAT
                        })
                    })
                {
                    tags[input] = FLOAT;
                }
            }
            I::LoadConst { constant, .. } | I::AssignConst { constant, .. } => {
                if matches!(
                    unit.constants.get(constant.index()),
                    Some(phera_bytecode::Constant::Float(_))
                ) {
                    tags[input] = FLOAT;
                }
            }
            _ => {}
        }
    }
    Window {
        bits: [0; REGS + INPUTS],
        tags,
        retained: [const { None }; INPUTS],
    }
}

/// A backend sees only the shared guarded register IR, its scalar input
/// hints and the window ABI. It owns verification and all local relocations.
/// Returning a bytecode IP declines one region. An error aborts installation.
trait Emitter {
    fn emit(&self, plan: &Plan<'_>, hints: &Window) -> Result<Emission, String>;
}

enum Emission {
    Text(Vec<u8>),
    Unsupported(usize),
}

/// The profile affects layout only. Every eligible region has a body.
fn compile(
    emitter: &impl Emitter,
    input: &ImageInput,
    projection: &Projection,
    order: impl Fn([u8; 16], u32) -> u64,
    explain: bool,
) -> Result<Output, String> {
    let mut out = Output {
        index: Vec::new(),
        text: Vec::new(),
        stats: Stats::default(),
    };
    let mut constructors = 0;
    let mut closures = 0;
    let mut reasons = HashMap::<&str, usize>::new();
    let mut work = Vec::new();
    let mut leaves = Vec::with_capacity(input.units.len());
    for (id, unit) in input.units.iter().enumerate() {
        leaves.push(scalar_leaves(unit));
        for ordinal in 0..=unit.functions.len() {
            let weight = unit.source_hash.map_or(0, |h| order(h, ordinal as u32));
            work.push((std::cmp::Reverse(weight), id, ordinal));
        }
    }
    work.sort_unstable();
    for (_, id, ordinal) in work {
        let unit = &input.units[id];
        let f = body(unit, ordinal).expect("enumerated function");
        if explain && !f.handlers.is_empty() {
            eprintln!(
                "{} {} keeps {} exception handlers in the VM",
                unit.file,
                f.name,
                f.handlers.len()
            );
        }
        let before = out.stats.regions;
        let method = specialize(&input.files, unit, id as u32, ordinal, |target| {
            input.units.get(target as usize).cloned()
        });
        let projected = projection.units.get(id);
        let (floats, props) = projected
            .and_then(|u| {
                u.floats
                    .binary_search_by_key(&(ordinal as u32), |p| p.0)
                    .ok()
                    .map(|n| (u.floats[n].1, u.floats[n].2))
            })
            .unwrap_or_default();
        for ip in native_entries(&f.instructions) {
            let plan =
                match plan(unit, f, ip, &leaves[id], method.as_ref()).and_then(|p| match p.loops {
                    true => Ok(p),
                    false => Err((ip, "no loop to repay the way in and out")),
                }) {
                    Ok(p) => p,
                    Err((pc, reason)) => {
                        if explain {
                            *reasons.entry(reason).or_default() += 1;
                            eprintln!(
                                "fallback {} {} @{pc}: {reason} {:?}",
                                unit.file,
                                f.name,
                                f.instructions.get(pc)
                            );
                        }
                        continue;
                    }
                };

            let types = hints(unit, ordinal, f, &plan, (floats, props));
            // The absolute resume IP is embedded in the code.
            let emission = emitter.emit(&plan, &types)?;
            let bytes = match emission {
                Emission::Text(bytes) => bytes,
                Emission::Unsupported(rejected) => {
                    if explain {
                        *reasons.entry("unsupported scalar operation").or_default() += 1;
                        eprintln!(
                            "fallback {} {} @{rejected}: unsupported scalar operation {:?}",
                            unit.file,
                            f.name,
                            f.instructions.get(rejected)
                        );
                    }
                    continue;
                }
            };
            let offset = out.text.len().next_multiple_of(16);
            for n in [id, ordinal, ip, offset] {
                out.index.extend_from_slice(
                    &u32::try_from(n)
                        .map_err(|_| "native index exceeds u32")?
                        .to_le_bytes(),
                );
            }
            let mut slots = fixed_slots(unit, ordinal, &plan);
            if let Some(unit) = projected {
                let start = unit.slots.partition_point(|p| p.0 < ordinal as u32);
                for (_, slot) in unit.slots[start..]
                    .iter()
                    .take_while(|p| p.0 == ordinal as u32)
                {
                    if let Some(n) = plan.inputs().position(|(i, op)| {
                        i + ip == slot.at as usize && matches!(op, I::FetchProp { .. })
                    }) {
                        slots[n] = slot.slot;
                    }
                }
            }
            for slot in slots {
                out.index.extend_from_slice(&slot.to_le_bytes());
            }
            out.text.resize(offset, 0);
            out.text.extend_from_slice(&bytes);
            out.stats.regions += 1;
            let fixed = slots.iter().filter(|&&slot| slot != u16::MAX).count();
            let scalar_methods = plan
                .inputs()
                .filter(|(_, op)| super::methods::init(op))
                .count();
            let methods = scalar_methods + usize::from(plan.layout.method.is_some());
            let direct = methods + plan.layout.calls.len();
            out.stats.fixed_slots += fixed;
            out.stats.methods += methods;
            out.stats.direct_calls += direct;
            out.stats.property_reads += plan
                .layout
                .inputs
                .iter()
                .filter(|(_, op)| matches!(op, I::FetchProp { .. }))
                .count();
            if explain {
                constructors += usize::from(super::constructor(f));
                closures += usize::from(f.captures != 0 || f.name.starts_with("{closure"));
                eprintln!(
                    "compiled {} {} @{ip}..{} offset={offset} bytes={} direct={direct} methods={methods} fixed-slots={fixed} inputs={} hinted-floats={floats:#x} float-properties={props:#x}",
                    unit.file,
                    f.name,
                    ip + plan.ops.len(),
                    bytes.len(),
                    plan.layout.inputs.len(),
                );
            }
        }
        if out.stats.regions == before {
            out.stats.fallback += 1;
        } else {
            out.stats.compiled += 1;
        }
    }
    if explain {
        eprintln!("Cranelift constructors={constructors} closures={closures}");
        let mut ranked: Vec<_> = reasons.into_iter().collect();
        ranked.sort_unstable_by_key(|&(reason, count)| (std::cmp::Reverse(count), reason));
        eprintln!(
            "Cranelift functions compiled={} fallback={} regions={} rejected entries by reason (top 10)",
            out.stats.compiled, out.stats.fallback, out.stats.regions
        );
        for (reason, count) in ranked.into_iter().take(10) {
            eprintln!("  {count:>6}  {reason}");
        }
    }
    out.stats.bytes = out.text.len();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::Native;
    use phera_bytecode::Reg;

    #[test]
    fn speculative_float_checks_the_live_tag_before_arithmetic() {
        let unit = CompiledUnit::default();
        let f = Function {
            instructions: vec![
                I::Binary {
                    op: phera_bytecode::BinaryOp::Add,
                    dst: Reg(1),
                    lhs: Reg(0),
                    rhs: Reg(0),
                },
                I::Return { src: Reg(1) },
            ]
            .into(),
            ..Function::default()
        };
        let p = plan(&unit, &f, 0, &[], None).unwrap();
        let prediction = hints(&unit, 0, &f, &p, (1, 0));
        let native = Native::compile(&p, &prediction).unwrap();
        for (value, ip) in [(Value::Float(1.25), 1), (Value::Int(1), 0)] {
            let slots = [Some(value), None];
            let mut window = p.layout.load(&slots, &[], &|_| None).unwrap();
            assert_eq!(native.invoke(&mut window, 10, &slots) as u32, ip);
            if ip == 1 {
                assert!(matches!(window.value(1), Some(Value::Double(v)) if v.get() == 2.5));
            }
        }
    }

    #[test]
    fn rebound_closures_cannot_specialize_this() {
        let f = Function {
            name: "{closure:test}".into(),
            instructions: vec![I::FetchThis { dst: Reg(0) }, I::Return { src: Reg(0) }].into(),
            ..Function::default()
        };
        assert!(matches!(
            plan(&CompiledUnit::default(), &f, 0, &[], None),
            Err((0, "scope-dependent closure"))
        ));
    }
}
