//! Ahead-of-time native regions, indexed by the exact immutable bytecode
//! allocation of a verified embedded image. A separately opened image, even
//! one with identical PHP source, cannot borrow those entries.
#![forbid(unsafe_code)]

mod codegen;
mod package;
pub use package::{open_current, write};

use super::{Exit, FLOAT, INPUTS, INT, Layout, Leaf, Plan, REGS, Request, Window, native::Text};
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
    method: Option<(MethodSiteId, Code)>,
    // Exact layouts have fewer than u16::MAX slots. MAX means dynamic.
    slots: [u16; INPUTS],
}

fn key(code: &Code, ip: usize) -> (usize, usize) {
    (code.as_ptr() as usize, ip)
}

pub(super) fn has_entry(code: &Code) -> bool {
    CURRENT
        .get()
        .and_then(Weak::upgrade)
        .is_some_and(|p| p.entries.contains_key(&key(code, 0)))
}

pub(super) fn run(
    req: &Request<'_>,
    property: &impl Fn(I, Option<u16>) -> Option<Value>,
    method: &impl Fn(MethodSiteId, &Code) -> bool,
) -> Option<Exit> {
    let program = CURRENT.get()?.upgrade()?;
    let entry = program.entries.get(&key(req.code, req.ip))?;
    if req.budget == 0 {
        return None;
    }
    if let Some((site, target)) = &entry.method {
        if !method(*site, target) {
            return None;
        }
    } else if entry
        .layout
        .calls
        .iter()
        .any(|&(id, leaf)| (req.resolve)(id) != Some(leaf))
    {
        return None;
    }
    let mut window = entry.layout.load_with(req.slots, req.constants, &|i, op| {
        let slot = entry.slots[i];
        property(op, (slot != u16::MAX).then_some(slot))
    })?;
    let result =
        program
            .text
            .as_ref()?
            .invoke(entry.offset, &mut window, req.budget as u64, req.slots);
    let ip = result as u32 as usize;
    let work = req.budget - (result >> 32) as usize;
    if program.trace {
        eprintln!("aot exit {} @{} -> {ip} work={work}", req.name, req.ip);
    }
    Some(Exit {
        ip,
        work,
        writes: entry.layout.writes,
        window,
    })
}

/// The index is four little-endian u32s per region. Unit and ordinal are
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

fn fixed_slots(unit: &CompiledUnit, ordinal: usize, plan: &Plan<'_>) -> [u16; INPUTS] {
    let mut slots = [u16::MAX; INPUTS];
    let Some(facts) = unit.facts.as_ref().and_then(|u| u.functions.get(ordinal)) else {
        return slots;
    };
    let mut input = 0;
    for (i, op) in plan.ops.iter().enumerate() {
        match op {
            I::FetchProp { .. } => {
                if let Some(p) = facts.props.iter().find(|p| {
                    p.at as usize == plan.start + i
                        && p.flags
                            .contains(phera_bytecode::facts::PropAccess::READ_EXACT)
                }) {
                    slots[input] = p.slot;
                }
            }
            I::LoadConst { .. } | I::AssignConst { .. } | I::BuiltinUnary { .. } => {}
            _ => continue,
        }
        input += 1;
    }
    slots
}

fn plan<'a>(
    f: &'a Function,
    ip: usize,
    leaves: &[Option<ScalarLeaf>],
    method: Option<&'a MethodPlan>,
) -> Result<Plan<'a>, (usize, &'static str)> {
    if f.is_generator {
        return Err((ip, "generator"));
    }
    if f.returns_reference {
        return Err((ip, "returns a reference"));
    }
    if !f.handlers.is_empty() {
        return Err((ip, "exception handlers"));
    }
    if f.captures != 0 || f.name.starts_with("{closure") {
        return Err((ip, "closure frame"));
    }
    let code = method.map_or(&f.instructions, |m| &m.code);
    let plan = Plan::inspect(
        code,
        ip,
        Some(&|id: phera_bytecode::FunctionId| {
            let leaf = match method {
                Some(m) => m.leaf,
                None => leaves.get(id.index()).copied().flatten()?,
            };
            Some(Leaf {
                op: leaf.op,
                rhs: leaf.rhs,
                depth: leaf.depth,
            })
        }),
    )?;
    if !plan.worth_compiling() {
        return Err((ip, "counter or copy-only region stays in Tier 2"));
    }
    if let Some(m) = method
        && !plan.layout.calls.is_empty()
        && let Some(receiver) = m.receiver
        && super::bit(receiver).is_none_or(|bit| plan.layout.writes & bit != 0)
    {
        return Err((m.at, "method receiver not invariant"));
    }
    if let Some(at) = plan
        .ops
        .iter()
        .position(|op| matches!(op, I::FetchIndex { .. }))
    {
        return Err((ip + at, "array access requires runtime helper"));
    }
    Ok(plan)
}

/// Hints only choose which tag to test. No declared or inferred type
/// removes an operand guard. The property callback still checks the class,
/// scope, initialization, visibility, lazy state and live slot.
fn hints(unit: &CompiledUnit, ordinal: usize, f: &Function, plan: &Plan<'_>) -> Window {
    let mut tags = [INT; REGS + INPUTS];
    for (tag, p) in tags[..REGS].iter_mut().zip(&f.parameters) {
        if p.ty
            .and_then(|id| unit.types.get(id.index()))
            .is_some_and(|t| t.mask == TypeMask::FLOAT)
        {
            *tag = FLOAT;
        }
    }
    let facts = unit.facts.as_ref().and_then(|u| u.functions.get(ordinal));
    let mut input = REGS;
    for (i, op) in plan.ops.iter().enumerate() {
        match *op {
            I::FetchProp { .. } => {
                if facts.is_some_and(|f| {
                    f.props
                        .iter()
                        .any(|p| p.at as usize == plan.start + i && p.ty.mask == SoundMask::FLOAT)
                }) {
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
            I::BuiltinUnary { .. } => {}
            _ => continue,
        }
        input += 1;
    }
    Window {
        bits: [0; REGS + INPUTS],
        tags,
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
    order: impl Fn([u8; 16], u32) -> u64,
    explain: bool,
) -> Result<Output, String> {
    let mut out = Output {
        index: Vec::new(),
        text: Vec::new(),
        stats: Stats::default(),
    };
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
        let before = out.stats.regions;
        let method = specialize(&input.files, unit, id as u32, ordinal, |target| {
            input.units.get(target as usize).cloned()
        });
        for ip in native_entries(&f.instructions) {
            let plan = match plan(f, ip, &leaves[id], method.as_ref()) {
                Ok(p) => p,
                Err((pc, reason)) => {
                    if explain {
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
            if let Some((at, op)) = plan.ops.iter().enumerate().find(|(_, op)| match op {
                I::LoadConst { constant, .. } | I::AssignConst { constant, .. } => matches!(
                    unit.constants.get(constant.index()),
                    Some(phera_bytecode::Constant::Array(_) | phera_bytecode::Constant::String(_))
                ),
                _ => false,
            }) {
                if explain {
                    eprintln!(
                        "fallback {} {} @{}: heap constant {op:?}",
                        unit.file,
                        f.name,
                        ip + at
                    );
                }
                continue;
            }
            let bytes = match emitter.emit(&plan, &hints(unit, ordinal, f, &plan))? {
                Emission::Text(bytes) => bytes,
                Emission::Unsupported(rejected) => {
                    if explain {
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
            out.text.resize(offset, 0);
            out.text.extend_from_slice(&bytes);
            out.stats.regions += 1;
            let fixed = fixed_slots(unit, ordinal, &plan)
                .iter()
                .filter(|&&slot| slot != u16::MAX)
                .count();
            let methods = if method.is_some() {
                plan.layout.calls.len()
            } else {
                0
            };
            out.stats.fixed_slots += fixed;
            out.stats.methods += methods;
            out.stats.direct_calls += plan.layout.calls.len();
            out.stats.property_reads += plan
                .layout
                .inputs
                .iter()
                .filter(|op| matches!(op, I::FetchProp { .. }))
                .count();
            if explain {
                eprintln!(
                    "compiled {} {} @{ip}..{} offset={offset} bytes={} direct={} methods={methods} fixed-slots={fixed} inputs={}",
                    unit.file,
                    f.name,
                    ip + plan.ops.len(),
                    bytes.len(),
                    plan.layout.calls.len(),
                    plan.layout.inputs.len()
                );
            }
        }
        if out.stats.regions == before {
            out.stats.fallback += 1;
        } else {
            out.stats.compiled += 1;
        }
    }
    out.stats.bytes = out.text.len();
    Ok(out)
}
