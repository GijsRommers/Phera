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

// Keep the inlining decision and its guard in the existing one-byte field.
// A non-inlined region never has a parameter mask to check.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Inlining {
    None,
    CheckSignature,
    ProvenInts,
}

struct Entry {
    // Pin the exact allocation whose address is the lookup key.
    _code: Code,
    layout: Layout,
    offset: usize,
    target: Option<Code>,
    inlining: Inlining,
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
    CURRENT.get().and_then(Weak::upgrade).is_some_and(|p| {
        p.entries.contains_key(&key(code, 0))
            || matches!(code.first(), Some(I::DeclareClass { .. }))
                && p.entries.contains_key(&key(code, declaration_end(code)))
    })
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
    forward: &impl Fn(I, &Code, bool) -> bool,
    project: &impl Fn(super::Projection, Option<&Code>) -> Option<super::Projected>,
) -> Option<()> {
    let program = CURRENT.get()?.upgrade()?;
    let entry = program.entries.get(&key(req.code, req.ip))?;
    let inlined = entry.inlining != Inlining::None;
    if req.budget <= usize::from(inlined) {
        return None;
    }
    if inlined || entry.layout.fold.is_some() && entry.target.is_some() {
        // The VM still checks the exact live code and receiver. Skip the
        // repeated mask scan only for an immutable integer signature. The
        // generated operation always tests operand tags and overflow.
        let op = if inlined {
            req.code[0]
        } else {
            entry.layout.inputs.first()?.1
        };
        if !forward(
            op,
            entry.target.as_ref()?,
            entry.inlining == Inlining::CheckSignature,
        ) {
            return None;
        }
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
        req.function,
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
        &|call| project(call, entry.target.as_ref()),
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
    if inlined && ip == 0 {
        return None;
    }
    let work = req.budget - (result >> 32) as usize + usize::from(inlined);
    if program.trace {
        eprintln!("aot exit {} @{} -> {ip} work={work}", req.name, req.ip);
    }
    exit.lookup = entry.layout.lookup_exit();
    exit.append = entry.layout.append;
    exit.trace = program.trace;
    exit.cursor = cursor;
    exit.effect = effect;
    exit.ip = ip;
    exit.work = work;
    exit.writes = entry.layout.writes;
    Some(())
}

/// Index rows contain the region, optional target and fixed slots. Unit and ordinal are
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

// Class linking, autoload and redeclaration errors belong to the VM.
// Only a successful sequence can arrive at the file's return value.
fn declaration_end(code: &Code) -> usize {
    code.iter()
        .take_while(|op| matches!(op, I::DeclareClass { .. }))
        .count()
}

/// A complete scalar literal return contains no relocations or inputs.
/// Code depends only on the destination, tag and immediate. Keep these
/// out of runtime tier-up, where the VM already serves cheap leaves.
fn literal_return(f: &Function, ip: usize) -> Option<(u16, u64, i32)> {
    if ip != 0 && (f.name != "{main}" || declaration_end(&f.instructions) != ip) {
        return None;
    }
    let suffix = f.instructions.get(ip..)?;
    let code = suffix.strip_suffix(&[I::ReturnNull]).unwrap_or(suffix);
    let [load, I::Return { src }] = code else {
        return None;
    };
    let (dst, tag, bits) = match *load {
        I::LoadBool { dst, value } => (dst, super::BOOL, i32::from(value)),
        I::LoadNull { dst } => (dst, super::NULL, 0),
        I::LoadInt { dst, value } => (dst, super::INT, value),
        _ => return None,
    };
    (dst == *src).then_some((dst.0, tag, bits))
}

fn plan<'a>(
    unit: &CompiledUnit,
    f: &'a Function,
    ip: usize,
    leaves: &[Option<ScalarLeaf>],
    method: Option<&'a MethodPlan>,
    rewritten: Option<&'a Code>,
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
    if ip != 0
        && rewritten.is_none()
        && let Some((dst, _, _)) = literal_return(f, ip)
    {
        return Ok(Plan {
            start: ip,
            ops: &f.instructions[ip..ip + 1],
            skipped: 0,
            input_mask: 0,
            loops: false,
            layout: Layout {
                writes: super::bit(phera_bytecode::Reg(dst))
                    .ok_or((ip, "literal register limit"))?,
                ..Layout::default()
            },
        });
    }
    let plan = Plan::inspect_region(
        rewritten.unwrap_or(&f.instructions),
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
        && (rewritten.is_some()
            || plan.layout.fold.is_some()
            || plan.layout.projection.is_some()
            || plan.layout.method.is_some()
            || plan
                .ops
                .iter()
                .any(|op| matches!(op, I::AssignProp { .. } | I::AssignPath { .. }))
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
    if plan.layout.fold.is_some_and(|fold| !fold.valid_paths(f)) {
        return Err((ip, "complex argument path"));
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
    let prepares_call = matches!(
        f.instructions.get(ip + plan.ops.len()),
        Some(I::CallMethod { .. } | I::InitCall { .. })
    ) && plan.ops.iter().any(|op| {
        matches!(
            op,
            I::LoadConst { .. } | I::LoadBool { .. } | I::LoadNull { .. } | I::LoadInt { .. }
        )
    });
    if !(prepares_call || plan.worth_compiling(true) || ip == 0 && literal_return(f, ip).is_some())
    {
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
    let mut named = 0;
    let mut arrays = 0;
    let mut handoffs = 0;
    let mut projections = 0;
    let mut prefixes = 0;
    let mut expressions = 0;
    let mut stores = 0;
    let mut post_declaration = 0;
    let mut literals = 0;
    let mut initializers = 0;
    let mut templates = HashMap::<_, std::ops::Range<usize>>::new();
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
        let prediction = projected.and_then(|u| {
            u.forwards
                .binary_search_by_key(&(ordinal as u32), |p| p.0)
                .ok()
                .map(|i| u.forwards[i])
        });
        let (floats, props) = projected
            .and_then(|u| {
                u.floats
                    .binary_search_by_key(&(ordinal as u32), |p| p.0)
                    .ok()
                    .map(|n| (u.floats[n].1, u.floats[n].2))
            })
            .unwrap_or_default();
        let target = prediction.map(|p| p.1);
        let rewritten = target.and_then(|t| {
            strict::inline(
                f,
                body(input.units.get(t.unit.0 as usize)?, t.function as usize)?,
            )
        });
        let mut entries = native_entries(&f.instructions);
        let suffix = declaration_end(&f.instructions);
        if suffix > 0 && literal_return(f, suffix).is_some() {
            // A sequence of declarations and a literal has no branches.
            entries[0] = suffix;
        }
        for ip in entries {
            let plan = match plan(
                unit,
                f,
                ip,
                &leaves[id],
                method.as_ref(),
                rewritten.as_ref(),
            )
            .and_then(|p| match p.loops {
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
            let inlined = rewritten.is_some();

            let mut types = hints(unit, ordinal, f, &plan, (floats, props));
            if inlined {
                types.tags[..REGS].fill(INT);
            }
            // The absolute resume IP is embedded in the code.
            let literal = literal_return(f, ip)
                .filter(|_| !inlined)
                .map(|key| (ip, key));
            // Each index row still has a distinct, increasing code offset.
            // Reuse compilation across identical constants within this image.
            let emission = if let Some(range) = literal.and_then(|key| templates.get(&key).cloned())
            {
                Emission::Text(out.text[range].to_vec())
            } else {
                emitter.emit(&plan, &types)?
            };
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
            let target = target
                .filter(|_| {
                    inlined
                        || plan.layout.fold.is_some()
                        || plan.layout.method.is_some()
                        || plan.layout.projection.is_some()
                })
                .unwrap_or_default();
            out.index.extend_from_slice(&target.unit.0.to_le_bytes());
            out.index.extend_from_slice(&target.function.to_le_bytes());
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
            if let Some(key) = literal {
                templates.entry(key).or_insert(offset..out.text.len());
            }
            out.stats.regions += 1;
            let fixed = slots.iter().filter(|&&slot| slot != u16::MAX).count();
            let scalar_methods = plan
                .inputs()
                .filter(|(_, op)| super::methods::init(op))
                .count();
            let projected_calls = plan.layout.projection.map_or(0, |p| p.cost() as usize);
            let methods = projected_calls
                + scalar_methods
                + usize::from(
                    plan.layout.method.is_some()
                        || (inlined || plan.layout.fold.is_some())
                            && matches!(f.instructions[0], I::CallMethod { .. }),
                );
            let direct = projected_calls
                + scalar_methods
                + plan.layout.calls.len()
                + usize::from(
                    plan.layout.method.is_some() || inlined || plan.layout.fold.is_some(),
                );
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
                expressions += usize::from(plan.layout.expression.is_some());
                stores += usize::from(matches!(
                    plan.ops.last(),
                    Some(I::AssignPath { .. } | I::AssignProp { is_this: false, .. })
                ));
                literals += usize::from(literal.is_some());
                post_declaration += usize::from(ip != 0 && literal.is_some());
                initializers += usize::from(literal.is_some() && f.name == "{initializer}");
                projections += usize::from(plan.layout.projection.is_some());
                prefixes += usize::from(
                    plan.layout.effect.is_none()
                        && matches!(
                            f.instructions.get(ip + plan.ops.len()),
                            Some(I::CallMethod { .. } | I::InitCall { .. })
                        ),
                );
                constructors += usize::from(super::constructor(f));
                closures += usize::from(f.captures != 0 || f.name.starts_with("{closure"));
                if let Some(ip) = plan.layout.effect {
                    named += usize::from(matches!(f.instructions[ip], I::InitCall { .. }));
                    arrays += usize::from(matches!(f.instructions[ip], I::NewArray { .. }));
                }
                if plan.layout.effect.is_some() && plan.ops.last().is_some_and(super::methods::init)
                {
                    handoffs += 1;
                }
                let exact_ints = rewritten.as_ref().is_some_and(|code| {
                    guarded::checked_ints(
                        unit,
                        f,
                        code,
                        &input.units[target.unit.0 as usize],
                        target.function as usize,
                    )
                });
                let guarded = target.function != 0 && prediction.is_some_and(|p| p.2);
                eprintln!(
                    "compiled {} {} @{ip}..{} offset={offset} bytes={} direct={direct} methods={methods} fixed-slots={fixed} inputs={} sealed={} inline={inlined} guarded={guarded} checked-ints={exact_ints} hinted-floats={floats:#x} float-properties={props:#x}",
                    unit.file,
                    f.name,
                    ip + plan.ops.len(),
                    bytes.len(),
                    plan.layout.inputs.len(),
                    target.function != 0 && !guarded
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
        eprintln!(
            "Cranelift constructors={constructors} closures={closures} named handoffs={named} array starts={arrays}"
        );
        eprintln!(
            "Cranelift guarded method handoffs={handoffs} projected bodies={projections} call prefixes={prefixes}"
        );
        eprintln!(
            "Cranelift return expressions={expressions} scalar literals={literals} including initializers={initializers}"
        );
        eprintln!(
            "Cranelift post-declaration literal returns={post_declaration} guarded stores={stores}"
        );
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
    use crate::{EFFECT, native::Native};
    use phera_bytecode::{CallResult, PathId, Reg, SymbolId};

    #[test]
    fn terminal_guards_leave_the_original_instruction_live() {
        let unit = CompiledUnit::default();
        for (name, instructions, defined) in [
            (
                "Box::__construct",
                vec![
                    I::AssignProp {
                        object: Reg(0),
                        src: Reg(0),
                        path: PathId(0),
                        is_this: true,
                    },
                    I::ReturnNull,
                ],
                true,
            ),
            (
                "forward",
                vec![
                    I::InitCall {
                        function: SymbolId(0),
                    },
                    I::SendLocal { local: Reg(0) },
                    I::Call {
                        dst: Reg(1),
                        result: CallResult::Used,
                    },
                    I::ReturnNull,
                ],
                true,
            ),
            (
                "array",
                vec![
                    I::NewArray {
                        dst: Reg(0),
                        capacity: 1,
                    },
                    I::ReturnNull,
                ],
                false,
            ),
        ] {
            let f = Function {
                name: name.into(),
                instructions: instructions.into(),
                ..Function::default()
            };
            let p = plan(&unit, &f, 0, &[], None, None).unwrap();
            assert_eq!(p.layout.effect, Some(0));
            for value in [None, Some(Value::Null)] {
                let allowed = value.is_some() == defined;
                let slots = [value];
                let mut window = p.layout.load(&slots, &[], &|_| None).unwrap();
                let native = Native::compile(&p, &window).unwrap();
                let ip = native.invoke(&mut window, 10, &slots) as u32 as usize;
                assert_eq!(ip, if allowed { EFFECT } else { 0 });
            }
        }
    }

    #[test]
    fn declarations_are_never_part_of_a_return_region() {
        let unit = CompiledUnit::default();
        for n in 1..=3 {
            let mut ops = vec![
                I::DeclareClass {
                    class: phera_bytecode::ClassId(0)
                };
                n
            ];
            ops.extend([
                I::LoadInt {
                    dst: Reg(0),
                    value: 1,
                },
                I::Return { src: Reg(0) },
            ]);
            let f = Function {
                name: "{main}".into(),
                instructions: ops.into(),
                ..Function::default()
            };
            for ip in 0..n {
                assert!(plan(&unit, &f, ip, &[], None, None).is_err());
            }
            let p = plan(&unit, &f, n, &[], None, None).unwrap();
            let slots = [None];
            let mut window = p.layout.load(&slots, &[], &|_| None).unwrap();
            let native = Native::compile(&p, &window).unwrap();
            assert_eq!(
                native.invoke(&mut window, 10, &slots) as u32 as usize,
                n + 1
            );
            assert!(matches!(window.value(0), Some(Value::Int(1))));
        }
    }

    #[test]
    fn guarded_path_writes_require_all_operands() {
        use phera_bytecode::{Path, PathBase, Step};
        let f = Function {
            instructions: vec![
                I::AssignPath {
                    path: PathId(0),
                    src: Reg(2),
                },
                I::ReturnNull,
            ]
            .into(),
            paths: vec![Path {
                base: PathBase::Register(Reg(0)),
                steps: vec![Step::Index(Reg(1))],
            }],
            ..Function::default()
        };
        let p = plan(&CompiledUnit::default(), &f, 0, &[], None, None).unwrap();
        for absent in 0..=3 {
            let slots: [_; 3] = std::array::from_fn(|r| (r != absent).then_some(Value::Int(0)));
            let mut window = p.layout.load(&slots, &[], &|_| None).unwrap();
            let native = Native::compile(&p, &window).unwrap();
            assert_eq!(
                native.invoke(&mut window, 10, &slots) as u32 as usize,
                if absent == 3 { EFFECT } else { 0 }
            );
        }
    }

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
        let p = plan(&unit, &f, 0, &[], None, None).unwrap();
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
            plan(&CompiledUnit::default(), &f, 0, &[], None, None),
            Err((0, "scope-dependent closure"))
        ));
    }
}
