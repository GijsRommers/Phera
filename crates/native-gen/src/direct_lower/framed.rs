//! Framed bodies: the code of a function without a direct form, on Rust
//! locals, run on the function's own frame (see
//! `phera_vm::native_aot::direct::FRAMED_STEP`).
//!
//! ```text
//! fn framed_u0_f3<const G: bool>(ctx, resume) -> CompiledExit {
//!     let mut r0 = ctx.framed_take(Reg(0), &mut refs);   // the registers
//!     let mut at = resume;                               // the position
//!     let done = (|| -> Option<Value> {
//!         'b9: { 'b5: {
//!         match entry { 0 => {}, 5 => break 'b5, 9 => break 'b9, _ => return None }
//!         at = 0; ...                                     // like a direct form
//!         at = 2; return None;                            // `$this->load()`: no form
//!         }
//!         at = 5; ...                                     // back after the call
//!     })();
//!     // `None`: every local goes back into its register, and the
//!     // interpreter runs the frame from `at` (a deopt, not a restart).
//! }
//! ```
//!
//! A framed body lowers what a direct form lowers. Everything else (a call
//! of a function without a direct form, `new`, `clone`, a closure, a
//! `foreach`) is an *island*: the body puts its locals back and hands the
//! frame to the interpreter there. The positions right after an island are
//! *resume* positions: when the call there returns into the frame, the loop
//! enters the body again, which takes the registers back and goes on in
//! Rust. A helper that answers `None` (a value the code does not take) hands
//! over at the instruction it was running, so the interpreter runs that
//! instruction itself: nothing the body did is ever done twice.
//!
//! The one place a position is not enough is inside a call whose arguments
//! the body computes in Rust (`InitStaticCall`, sends, `Call`): the
//! interpreter keeps the prepared call outside the registers. A hand-over
//! there goes back to the call's start, which is exact because such a call
//! is only made natively when its argument code can run twice (it writes no
//! property, calls no form that could, and only writes registers it set up
//! itself); any other such call is an island as a whole.

use std::collections::{BTreeMap, BTreeSet};

use phera_bytecode::{Function, Instruction, Reg};

use super::{DirectShape, Edges, Layout, Scope, bit, is_loop_head, set_bit};

/// `phera_vm::native_aot::direct::FRAMED_STEP`: an island the loop runs one
/// instruction of, then resumes the body after it.
pub(crate) const STEP: u32 = 1 << 31;

/// Most resume positions of one framed body: each is a labeled block and an
/// arm of the entry `match`.
const MAX_RESUMES: usize = 48;

/// How a framed body is laid out beyond what a direct form needs.
#[derive(Debug, Default, Clone)]
pub(crate) struct FramedPlan {
    /// The islands the body reaches, with where each hands the frame over:
    /// the instruction itself (with [`STEP`] when the loop runs only it), or
    /// the start of the call it belongs to.
    pub(crate) islands: BTreeMap<u32, u32>,
    /// The positions besides the entry the body resumes at.
    pub(crate) resumes: BTreeSet<u32>,
    /// For each instruction inside a call the body prepares itself: the
    /// start of the outermost such call, where a hand-over goes.
    pub(crate) deopt_at: BTreeMap<u32, u32>,
    /// What the body runs: instructions lowered to Rust, and calls of
    /// direct forms among them.
    pub(crate) native: u32,
    pub(crate) direct_calls: u32,
}

/// Whether `inst` starts a call that a later `Call` makes (`prepared_call`'s
/// nesting).
fn opens_call(inst: Instruction) -> bool {
    use Instruction as I;
    matches!(
        inst,
        I::InitCall { .. }
            | I::InitStaticCall { .. }
            | I::InitMethodCall { .. }
            | I::InitDynamicCall { .. }
            | I::StaticCall { .. }
            | I::New { .. }
            | I::NewDynamic { .. }
            | I::DynamicMethodCall { .. }
            | I::InitUserCallback { .. }
    )
}

/// Whether control never goes on to the next instruction after `inst`.
fn leaves(inst: Instruction) -> bool {
    use Instruction as I;
    matches!(
        inst,
        I::Return { .. }
            | I::ReturnNull
            | I::ReturnChecked { .. }
            | I::ReturnMissing
            | I::ReturnReference { .. }
            | I::Throw { .. }
            | I::Raise { .. }
            | I::Exit { .. }
            | I::GeneratorReturn { .. }
            | I::FinallyReturn { .. }
            | I::Jump { .. }
    )
}

/// Every call the function prepares: its start (`InitStaticCall`, `new`...)
/// and its `Call`, by start. The compiler lays a call out in one piece (its
/// start, the code of its arguments with any `?:`, `??` or `throw` jumps
/// kept inside, then its `Call`), so starts and `Call`s nest like brackets.
/// A start whose `Call` cannot be found is left out.
fn call_spans(function: &Function) -> BTreeMap<u32, u32> {
    let insts = &function.instructions;
    let mut spans = BTreeMap::new();
    for (init, &inst) in insts.iter().enumerate() {
        if !opens_call(inst) {
            continue;
        }
        let mut depth = 0usize;
        for (at, &inner) in insts.iter().enumerate().skip(init + 1) {
            if opens_call(inner) {
                depth += 1;
            } else if let Instruction::Call { .. } = inner {
                if depth == 0 {
                    spans.insert(init as u32, at as u32);
                    break;
                }
                depth -= 1;
            } else if returns(inner) {
                break;
            }
        }
    }
    spans
}

/// Whether `inst` leaves the function (no call is prepared across it).
fn returns(inst: Instruction) -> bool {
    use Instruction as I;
    matches!(
        inst,
        I::Return { .. }
            | I::ReturnNull
            | I::ReturnChecked { .. }
            | I::ReturnMissing
            | I::ReturnReference { .. }
            | I::Exit { .. }
            | I::GeneratorReturn { .. }
            | I::FinallyReturn { .. }
    )
}

/// Whether the argument code strictly between `init` and `call` may run a
/// second time from `init` with the same result: it only writes registers
/// it sets up itself (a temporary computed, then sent), and `effects` holds
/// none of its positions.
fn reruns(
    function: &Function,
    (init, call): (u32, u32),
    effects: &BTreeSet<u32>,
    taken: &dyn Fn(Instruction) -> Vec<Reg>,
) -> bool {
    use Instruction as I;
    let words = (function.registers as usize).div_ceil(64) + 1;
    let mut defined = vec![0u64; words];
    let mut read = vec![0u64; words];
    for at in init + 1..call {
        if effects.contains(&at) {
            return false;
        }
        let inst = function.instructions[at as usize];
        let mut reads = Vec::new();
        let mut writes = Vec::new();
        match inst {
            I::CallMethod { site, dst, .. } => {
                let Some(site) = function.method_sites.get(site.index()) else {
                    return false;
                };
                reads.push(site.receiver);
                for argument in function
                    .site_arguments
                    .get(site.argument_range())
                    .unwrap_or_default()
                {
                    reads.push(argument.register());
                }
                writes.push(dst);
            }
            I::SendConst { .. } | I::Nop => {}
            I::AssignConst { local, .. } => writes.push(local),
            I::AssignTake { local, src } => {
                reads.push(src);
                writes.push(local);
                writes.push(src);
            }
            _ => {
                if !phera_compiler::register_operands(
                    function,
                    inst,
                    |reg| reads.push(reg),
                    |reg| writes.push(reg),
                ) {
                    return false;
                }
            }
        }
        // What the body empties after the call it sends to (a moved
        // temporary, a taken receiver): written too.
        for reg in taken(inst) {
            if !reads.contains(&reg) {
                reads.push(reg);
            }
            writes.push(reg);
        }
        for &reg in &writes {
            let index = reg.index();
            if !bit(&defined, index) && (reads.contains(&reg) || bit(&read, index)) {
                return false;
            }
        }
        for &reg in &reads {
            set_bit(&mut read, reg.index());
        }
        for &reg in &writes {
            set_bit(&mut defined, reg.index());
        }
    }
    true
}

/// The registers a framed body empties after `inst` runs, as the
/// interpreter's call would have moved them away: a `SendTake`'s temporary,
/// the arguments a native or `CallDirect` call owns, a taken receiver.
pub(crate) fn taken_by(function: &Function, inst: Instruction) -> Vec<Reg> {
    use Instruction as I;
    match inst {
        I::SendTake { src, .. } => vec![src],
        I::CallNativeDirect { args, count, .. } => {
            (0..count).map(|offset| Reg(args.0 + offset)).collect()
        }
        I::CallDirect {
            args,
            count,
            by_copy: false,
            ..
        } => (0..count).map(|offset| Reg(args.0 + offset)).collect(),
        I::CallMethod { site, .. } => function
            .method_sites
            .get(site.index())
            .filter(|site| site.receiver_taken)
            .map(|site| vec![site.receiver])
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

impl DirectShape {
    /// The layout of the framed body of a function without a direct form,
    /// when the calls `dead` reach no direct form and the calls `effectful`
    /// reach forms that may write: `None` when its jumps do not nest, or
    /// when it would run too little in Rust to pay for its entries.
    pub(super) fn plan_framed(
        &self,
        function: &Function,
        dead: &BTreeSet<u32>,
        effectful: &BTreeSet<u32>,
        min_score: i64,
    ) -> Option<Layout> {
        use Instruction as I;
        let insts = &function.instructions;
        let len = insts.len();
        if len == 0 || function.registers == 0 {
            return None;
        }
        let spans = call_spans(function);
        // The `Call` of each prepared call the form recognized, by start.
        let prepared: BTreeMap<u32, u32> = self
            .statics
            .iter()
            .map(|(&call, group)| (group.init, call))
            .collect();
        // Whether `ip` is inside a call being prepared: the interpreter
        // holds the call there (it ran the start), so the body cannot take
        // over at `ip`.
        let inside = |ip: u32| {
            spans
                .iter()
                .chain(prepared.iter())
                .any(|(&init, &call)| init < ip && ip <= call)
        };

        // Islands: what the body leaves to the interpreter.
        let mut islands: BTreeMap<u32, u32> = BTreeMap::new();
        let mut resumes: BTreeSet<u32> = BTreeSet::new();
        for (ip, edges) in self.graph.iter().enumerate() {
            let at = ip as u32;
            let inst = insts[ip];
            let restart = matches!(edges, Edges::Restart)
                || matches!(inst, I::IterStart { .. } | I::BindStatic { .. });
            if restart {
                if let Some(&call) = spans.get(&at) {
                    // A call the body does not make: from its start.
                    islands.insert(at, at);
                    resumes.insert(call + 1);
                } else if opens_call(inst)
                    || matches!(inst, I::IterStart { .. } | I::BindStatic { .. })
                {
                    // A call whose `Call` is not found has no position after
                    // it;
                    // A `foreach` (its iterator lives in the frame) and a
                    // static (a reference) stay the interpreter's.
                    islands.insert(at, at);
                } else {
                    islands.insert(at, at | STEP);
                    if !leaves(inst) && crate::cfg::branch_target(function, inst).is_none() {
                        resumes.insert(at + 1);
                    }
                }
                continue;
            }
            if !dead.contains(&at) {
                continue;
            }
            match inst {
                I::CallMethod { site, .. } => {
                    islands.insert(at, at | STEP);
                    if let Some(site) = function.method_sites.get(site.index()) {
                        resumes.insert(site.after.0);
                    }
                }
                I::CallDirect { .. } => {
                    islands.insert(at, at | STEP);
                    resumes.insert(at + 1);
                }
                I::Call { .. } => {
                    if let Some((&init, _)) = prepared.iter().find(|&(_, &call)| call == at) {
                        islands.insert(init, init);
                        resumes.insert(at + 1);
                    } else {
                        islands.insert(at, at);
                    }
                }
                _ => {
                    islands.insert(at, at);
                }
            }
        }
        // A call whose arguments the body computes, made natively, goes
        // back to its start on a hand-over: an island inside it, a write or
        // a call of a form that may write, or argument code that cannot run
        // twice makes the whole call an island.
        let mut effects: BTreeSet<u32> = effectful.clone();
        for run in self.writes.values() {
            effects.extend(run.iter().copied());
        }
        let taken = |inst: Instruction| taken_by(function, inst);
        loop {
            let mut changed = false;
            for (&init, &call) in &prepared {
                if islands.contains_key(&init) {
                    continue;
                }
                let blocked = islands.keys().any(|&at| init < at && at <= call)
                    || !reruns(function, (init, call), &effects, &taken);
                if blocked {
                    islands.insert(init, init);
                    resumes.insert(call + 1);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // Hand-overs inside a call the body makes go to its start (the
        // outermost one: an outer call starts first).
        let mut deopt_at: BTreeMap<u32, u32> = BTreeMap::new();
        for (&init, &call) in &prepared {
            if islands.contains_key(&init) {
                continue;
            }
            for at in init + 1..=call {
                deopt_at.entry(at).or_insert(init);
            }
        }
        // Resume positions: never inside a call being prepared.
        resumes.retain(|&at| (at as usize) < len && at != 0 && !inside(at));

        // What the body runs, from the entry and from every resume
        // position, and where its jumps make blocks and loops; a resume
        // position inside a loop cannot be entered (and its loop's state is
        // the body's), so it goes.
        loop {
            let (live, edges) = self.framed_reach(&islands, &resumes, len);
            let mut loops: BTreeMap<u32, u32> = BTreeMap::new();
            for &(source, target) in &edges {
                if target <= source {
                    let last = loops.entry(target).or_insert(source);
                    *last = (*last).max(source);
                }
            }
            let before = resumes.len();
            resumes.retain(|&at| {
                bit(&live, at as usize)
                    && !loops.iter().any(|(&head, &last)| head < at && at <= last)
            });
            if resumes.len() > MAX_RESUMES {
                return None;
            }
            if resumes.len() != before {
                continue;
            }
            let mut layout = self.framed_layout(function, (live, edges), &resumes)?;
            // Islands the body reaches, and what it runs in Rust.
            let mut plan = FramedPlan {
                islands: islands
                    .iter()
                    .filter(|&(&at, _)| layout.is_live(at))
                    .map(|(&at, &code)| (at, code))
                    .collect(),
                resumes: resumes.clone(),
                deopt_at: deopt_at.clone(),
                native: 0,
                direct_calls: 0,
            };
            for ip in 0..len as u32 {
                if !layout.is_live(ip) || plan.islands.contains_key(&ip) {
                    continue;
                }
                if !matches!(
                    insts[ip as usize],
                    I::Nop | I::Clear { .. } | I::ClearSet { .. } | I::Jump { .. }
                ) {
                    plan.native += 1;
                }
                if self.calls.contains_key(&ip) && !dead.contains(&ip) {
                    plan.direct_calls += 1;
                }
            }
            let score = i64::from(plan.native) + 12 * i64::from(plan.direct_calls)
                - 3 * plan.resumes.len() as i64;
            if plan.native == 0 || score < min_score {
                return None;
            }
            layout.framed = Some(plan);
            return Some(layout);
        }
    }

    /// The instructions a framed body runs from its entry and `resumes`
    /// (islands stop it), and its jumps between them.
    fn framed_reach(
        &self,
        islands: &BTreeMap<u32, u32>,
        resumes: &BTreeSet<u32>,
        len: usize,
    ) -> (Vec<u64>, Vec<(u32, u32)>) {
        let mut live = vec![0u64; len.div_ceil(64) + 1];
        let mut stack: Vec<u32> = std::iter::once(0).chain(resumes.iter().copied()).collect();
        for &at in &stack {
            set_bit(&mut live, at as usize);
        }
        let mut edges = Vec::new();
        while let Some(ip) = stack.pop() {
            if islands.contains_key(&ip) {
                continue;
            }
            let next: &[u32] = match &self.graph[ip as usize] {
                Edges::Restart | Edges::Return => continue,
                Edges::Next(next) => next,
            };
            let switch = self.switches.get(&ip).map(Vec::as_slice).unwrap_or(&[]);
            for &target in next.iter().chain(switch) {
                if (target as usize) >= len {
                    continue;
                }
                if target != ip + 1 {
                    edges.push((ip, target));
                }
                if !bit(&live, target as usize) {
                    set_bit(&mut live, target as usize);
                    stack.push(target);
                }
            }
        }
        (live, edges)
    }

    /// The scopes of a framed body: those a direct form with these jumps
    /// would have, plus a block closing at each resume position, opened at
    /// the very start so that the entry `match` can leave it (a block that
    /// such a block crosses opens at the start too).
    fn framed_layout(
        &self,
        function: &Function,
        (live, edges): (Vec<u64>, Vec<(u32, u32)>),
        resumes: &BTreeSet<u32>,
    ) -> Option<Layout> {
        let mut blocks: BTreeMap<u32, u32> = BTreeMap::new();
        let mut loops: BTreeMap<u32, u32> = BTreeMap::new();
        let mut targets = BTreeSet::new();
        for &(source, target) in &edges {
            targets.insert(target);
            if target <= source {
                let last = loops.entry(target).or_insert(source);
                *last = (*last).max(source);
            }
        }
        let loops: Vec<(u32, u32)> = loops
            .into_iter()
            .map(|(head, last)| (head, last + 1))
            .collect();
        let mut entries = BTreeMap::new();
        for &(source, target) in &edges {
            if target <= source {
                continue;
            }
            let entry = loops.iter().find(|&&(head, end)| {
                source + 1 == head
                    && head < target
                    && target < end
                    && matches!(
                        function.instructions.get(source as usize),
                        Some(Instruction::Jump { .. })
                    )
            });
            let open = match entry {
                Some(&(head, _)) => {
                    entries.insert(source, target);
                    head
                }
                None => source,
            };
            let first = blocks.entry(target).or_insert(open);
            *first = (*first).min(open);
        }
        for &resume in resumes {
            blocks.insert(resume, 0);
            // A resume position is no jump target: no boolean is fused
            // across it.
            targets.insert(resume);
        }
        loop {
            let mut changed = false;
            let spans: Vec<(u32, u32)> = blocks
                .iter()
                .map(|(&close, &open)| (open, close))
                .chain(loops.iter().copied())
                .collect();
            for (&close, open) in blocks.iter_mut() {
                for &(start, end) in &spans {
                    if start < *open && *open < end && end < close {
                        *open = start;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for (&source, &test) in &entries {
            if blocks.get(&test) != Some(&(source + 1)) {
                return None;
            }
        }
        for (&close, &open) in &blocks {
            for &(start, end) in &loops {
                if open < start && start < close && close < end {
                    return None;
                }
            }
        }
        for (index, &(start, end)) in loops.iter().enumerate() {
            for &(other_start, other_end) in &loops[index + 1..] {
                if (start < other_start && other_start < end && end < other_end)
                    || (other_start < start && start < other_end && other_end < end)
                {
                    return None;
                }
            }
            // A loop whose head is the entry would run the entry `match`
            // each round; keep it simple and leave such bodies alone.
            if start == 0 && !resumes.is_empty() {
                return None;
            }
            if is_loop_head(function.instructions[start as usize]) {
                // A `foreach` is an island: never a loop of the body.
                return None;
            }
        }
        let mut scopes: Vec<Scope> = blocks
            .iter()
            .map(|(&close, &open)| Scope {
                open,
                close,
                looping: false,
                label: close,
            })
            .chain(loops.iter().map(|&(head, end)| Scope {
                open: head,
                close: end,
                looping: true,
                label: head,
            }))
            .collect();
        if scopes.len() > super::MAX_DIRECT_BLOCKS + MAX_RESUMES {
            return None;
        }
        scopes.sort_by_key(|scope| (scope.open, std::cmp::Reverse(scope.close), scope.looping));
        let len = self.graph.len();
        let mut layout = Layout {
            live,
            // Nothing is doomed: every hand-over is exact.
            returning: vec![u64::MAX; len.div_ceil(64) + 1],
            dead_calls: BTreeSet::new(),
            scopes,
            targets,
            fused: BTreeSet::new(),
            entries,
            framed: None,
        };
        layout.fused = self.fusable(function, &layout);
        Some(layout)
    }
}

/// The score `PHERA_FRAMED` asks framed bodies to reach: none (off) unless
/// it is set; `on` for the default score, `all` for every function that
/// lays out, or a number.
pub(crate) fn framed_score() -> Option<i64> {
    static SCORE: std::sync::OnceLock<Option<i64>> = std::sync::OnceLock::new();
    *SCORE.get_or_init(|| match std::env::var("PHERA_FRAMED").ok().as_deref() {
        None | Some("" | "off" | "0") => None,
        Some("on") => Some(DEFAULT_SCORE),
        Some("all") => Some(i64::MIN),
        Some(number) => Some(number.parse().unwrap_or(DEFAULT_SCORE)),
    })
}

/// The score a framed body needs by default (`PHERA_FRAMED=on`): its native
/// instructions, 12 for each call of a direct form, less 3 per resume
/// position, at least 12.
pub const DEFAULT_SCORE: i64 = 12;
