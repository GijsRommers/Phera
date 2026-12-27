//! A function as the generator walks it: steps, calls under construction,
//! blocks and liveness.
//!
//! ```php
//! strlen($this->name($i))
//! ```
//!
//! compiles to `InitCall strlen, CallMethod name, SendValue, Call`. A step is
//! one instruction, or a method call with the whole general sequence that
//! repeats it. [`Plan`] gathers a call whose arguments are sent one by one,
//! so that the generator can emit it in one place, at its `Call`.

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, CastKind, ConstId, Function, Instruction as I, IterId,
    MethodSiteId, PathBase, PathId, Reg, Target, WordFunction, WordOpcode as W,
};
use phera_compiler::register_operands;
use std::collections::BTreeSet;

use super::lower::SkipReason;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Op(I),
    /// A fused method call; the next step is the one at the site's `after`.
    Method {
        site: MethodSiteId,
        dst: Reg,
        result: CallResult,
    },
    /// A native from the runtime's frameless table, its arguments in
    /// consecutive registers that the call empties.
    Frameless {
        native: u32,
        args: Reg,
        count: u16,
        dst: Reg,
        result: CallResult,
    },
    /// A call the interpreter makes in the body's own frame, from its lookup
    /// to the `Call` at step `last`: `$this->{$name}(...$args)`.
    Bridge {
        last: usize,
    },
    /// A word this generator cannot read.
    Opaque,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Step {
    /// Where the step starts in the function, which is what a jump to it
    /// names. That can be the guard of a built-in's name.
    pub pc: u32,
    /// Its own instruction, behind such a guard. This is what an exit
    /// reports: the call that waits, and where a refused step is repeated.
    pub at: u32,
    pub kind: Kind,
    /// The step that follows, or the function's step count.
    pub next: usize,
}

/// Where an argument waits between its send and the call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arg {
    /// In a register: `take` when the send emptied it.
    Reg {
        reg: usize,
        take: bool,
    },
    /// In a slot of its own, because the register is reused before the call.
    Slot {
        slot: usize,
        from: Reg,
        take: bool,
    },
    Const(ConstId),
    /// The value of a path, fetched into a slot of its own.
    Path {
        slot: usize,
        path: PathId,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Plan {
    /// Step indices.
    pub init: usize,
    pub call: usize,
    pub args: Vec<Arg>,
    /// The step that sends each argument.
    pub sends: Vec<usize>,
    /// A copy of the receiver, or the new object.
    pub receiver: Option<Arg>,
    /// The step that sends the elements of an array, behind everything else.
    pub spread: Option<usize>,
    /// No named or otherwise unplannable argument.
    pub plain: bool,
    /// Nothing between the lookup and the call has an effect, so a lookup
    /// that fails can be left to the call.
    pub quiet: bool,
}

impl Plan {
    /// The register with the computed name of the method.
    pub fn method(&self, steps: &[Step]) -> Option<Reg> {
        match steps[self.init].kind {
            Kind::Op(I::DynamicMethodCall { method, .. }) => Some(method),
            _ => None,
        }
    }

    /// The register with the array of the last arguments.
    pub fn spreads(&self, steps: &[Step]) -> Option<Reg> {
        match steps[self.spread?].kind {
            Kind::Op(I::SendSpread { src }) => Some(src),
            _ => None,
        }
    }
}

/// A variable a native call binds by reference: `$m` in
/// `preg_match($p, $s, $m)`, which compiles to
///
/// ```text
/// MakeReference r9, $m ; CallNativeDirect preg_match, args r7, count 3
/// ```
///
/// Nothing between the two has an effect, so the generator passes the
/// variable itself, and an exit at the call repeats from `make`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Reference {
    /// Step indices.
    pub make: usize,
    pub call: usize,
    /// The argument register, and the variable.
    pub argument: usize,
    pub local: usize,
}

/// Registers live before each step, one bit set per step.
#[derive(Debug, Clone, Default)]
pub(super) struct Liveness {
    words: usize,
    bits: Vec<u64>,
}

impl Liveness {
    pub fn contains(&self, step: usize, reg: usize) -> bool {
        self.bits
            .get(step * self.words + reg / 64)
            .is_some_and(|word| word >> (reg % 64) & 1 != 0)
    }
}

#[derive(Debug, Clone)]
pub(super) struct Flow {
    pub steps: Vec<Step>,
    pub plans: Vec<Plan>,
    /// The ones the interpreter makes as a whole ([`Kind::Bridge`]).
    pub bridged: Vec<Plan>,
    pub references: Vec<Reference>,
    /// Block starts, ascending. A landing follows for every handler.
    pub starts: Vec<usize>,
    pub live: Liveness,
    /// Frame registers, then one slot per `foreach` iterator (which bytecode
    /// numbers on their own), then what calls under construction use.
    pub slots: usize,
    /// The slot of iterator 0.
    pub first_iterator: usize,
    /// The first slot of a call under construction.
    pub first_pending: usize,
    /// The locals that can be PHP references, ascending. Behind the pending
    /// slots each has one for the reference itself; see `lower::cells`.
    pub cells: Vec<usize>,
    pub first_cell: usize,
    /// The word operations the steps came from.
    pub words: usize,
    step_at: Vec<u32>,
}

const NOWHERE: u32 = u32::MAX;

impl Flow {
    /// `foreign` says which calls this generator has no code for, and `cells`
    /// are locals something makes a reference of.
    pub fn new(
        f: &Function,
        word: &WordFunction<'_>,
        cells: Option<BTreeSet<usize>>,
        foreign: impl Fn(&Plan, &[Step], &[usize]) -> bool,
    ) -> Result<Self, SkipReason> {
        let mut steps = read_steps(word)?;
        let mut step_at = vec![NOWHERE; f.instructions.len() + 1];
        for (index, step) in steps.iter().enumerate() {
            step_at[step.pc as usize] = index as u32;
        }
        step_at[f.instructions.len()] = steps.len() as u32;
        for (index, step) in steps.iter_mut().enumerate() {
            step.next = match step.kind {
                Kind::Method { site, .. } => {
                    let after = f
                        .method_sites
                        .get(site.index())
                        .ok_or(SkipReason::Malformed)?
                        .after;
                    match step_at.get(after.index()) {
                        Some(&after) if after != NOWHERE => after as usize,
                        _ => return Err(SkipReason::Malformed),
                    }
                }
                _ => index + 1,
            };
        }
        let mut flow = Self {
            steps,
            plans: Vec::new(),
            bridged: Vec::new(),
            references: Vec::new(),
            starts: Vec::new(),
            live: Liveness::default(),
            slots: usize::from(f.registers) + usize::from(f.iterators),
            first_iterator: usize::from(f.registers),
            first_pending: usize::from(f.registers) + usize::from(f.iterators),
            cells: Vec::new(),
            first_cell: 0,
            words: word.ops.len(),
            step_at,
        };
        flow.plan_calls()?;
        flow.find_references(f);
        if let Some(cells) = cells {
            flow.find_cells(f, cells);
        }
        flow.bridge_calls(f, foreign);
        flow.settle_arguments(f);
        flow.find_blocks(f);
        flow.find_live(f);
        Ok(flow)
    }

    pub fn step_at(&self, target: Target) -> Option<usize> {
        let step = *self.step_at.get(target.index())?;
        ((step as usize) < self.steps.len()).then_some(step as usize)
    }

    pub fn iterator(&self, iter: IterId) -> usize {
        self.first_iterator + iter.index()
    }

    /// The block that starts at `step`.
    pub fn block_at(&self, step: usize) -> usize {
        match self.starts.binary_search(&step) {
            Ok(block) => block,
            Err(after) => after - 1,
        }
    }

    pub fn is_start(&self, step: usize) -> bool {
        self.starts.binary_search(&step).is_ok()
    }

    /// The plan `step` starts, adds to or finishes, and the argument it adds.
    pub fn plan_of(&self, step: usize) -> Option<(usize, Option<usize>)> {
        self.plans.iter().enumerate().find_map(|(index, plan)| {
            if plan.init == step || plan.call == step {
                return Some((index, None));
            }
            let arg = plan.sends.iter().position(|&send| send == step)?;
            Some((index, Some(arg)))
        })
    }

    /// Calls whose lookup ran before `step` and that have not been made,
    /// outermost first.
    pub fn open_plans(&self, step: usize) -> impl Iterator<Item = &Plan> {
        self.plans
            .iter()
            .filter(move |plan| plan.init < step && step <= plan.call)
    }

    /// The instruction that does the lookup of a call.
    pub fn init_pc(&self, plan: &Plan) -> usize {
        self.steps[plan.init].at as usize
    }

    fn plan_calls(&mut self) -> Result<(), SkipReason> {
        let first = self.first_pending;
        let mut open: Vec<Plan> = Vec::new();
        let mut done = Vec::new();
        for index in 0..self.steps.len() {
            let Kind::Op(op) = self.steps[index].kind else {
                continue;
            };
            // Slots of the calls around this one stay in use.
            let in_use = |open: &[Plan]| -> usize {
                open.iter()
                    .map(|plan| plan.args.len() + usize::from(plan.receiver.is_some()))
                    .sum()
            };
            let slot = first + in_use(&open);
            let begin = |receiver: Option<Arg>, plain: bool| Plan {
                init: index,
                call: index,
                args: Vec::new(),
                sends: Vec::new(),
                spread: None,
                receiver,
                plain,
                quiet: true,
            };
            let receiver = |from: Reg| {
                Some(Arg::Slot {
                    slot,
                    from,
                    take: false,
                })
            };
            match op {
                I::InitCall { .. } | I::InitStaticCall { .. } => open.push(begin(None, true)),
                I::New { .. } => open.push(begin(receiver(Reg(0)), true)),
                I::InitMethodCall { receiver: from, .. }
                | I::DynamicMethodCall { receiver: from, .. }
                | I::InitDynamicCall { callee: from } => {
                    open.push(begin(receiver(from), true));
                }
                I::StaticCall { .. } | I::NewDynamic { .. } | I::InitUserCallback { .. } => {
                    open.push(begin(None, false))
                }
                I::SendValue { .. }
                | I::SendTake { .. }
                | I::SendConst { .. }
                | I::SendLocal { .. }
                | I::SendPath { .. } => {
                    let plan = open.last_mut().ok_or(SkipReason::Malformed)?;
                    plan.plain &= plan.spread.is_none();
                    let arg = match op {
                        I::SendValue { src, .. } | I::SendLocal { local: src } => Arg::Slot {
                            slot,
                            from: src,
                            take: false,
                        },
                        I::SendTake { src, .. } => Arg::Slot {
                            slot,
                            from: src,
                            take: true,
                        },
                        I::SendConst { constant } => Arg::Const(constant),
                        I::SendPath { path } => Arg::Path { slot, path },
                        _ => return Err(SkipReason::Malformed),
                    };
                    plan.args.push(arg);
                    plan.sends.push(index);
                }
                I::SendSpread { .. } => {
                    let plan = open.last_mut().ok_or(SkipReason::Malformed)?;
                    plan.plain &= plan.spread.is_none();
                    plan.spread = Some(index);
                }
                I::NameArgument { .. } | I::SendUserCallback { .. } => {
                    open.last_mut().ok_or(SkipReason::Malformed)?.plain = false;
                }
                I::Call { .. } | I::MakeCallable { .. } => {
                    let mut plan = open.pop().ok_or(SkipReason::Malformed)?;
                    plan.call = index;
                    plan.plain &= matches!(op, I::Call { .. });
                    done.push(plan);
                }
                _ => {}
            }
            self.slots = self.slots.max(first + in_use(&open));
        }
        if !open.is_empty() {
            return Err(SkipReason::Malformed);
        }
        for plan in &mut done {
            let range = plan.init + 1..plan.call;
            plan.quiet = self.steps[range.clone()]
                .iter()
                .all(|step| is_quiet(step.kind));
        }
        done.sort_by_key(|plan| plan.init);
        self.plans = done;
        Ok(())
    }

    /// An argument may stay in its register when nothing writes the register
    /// before the call.
    fn settle_arguments(&mut self, f: &Function) {
        let steps = &self.steps;
        // `$a->b(reset($a))`: a whole call can take a variable by reference.
        let sends = |op: I, from: Reg| match op {
            I::SendLocal { local } => local == from,
            I::SendPath { path } | I::MakeReference { path, .. } => {
                f.paths[path.index()].base == PathBase::Register(from)
            }
            _ => false,
        };
        let changes = |step: &Step, from: Reg| match step.kind {
            Kind::Bridge { last } => f.instructions[step.at as usize..=steps[last].at as usize]
                .iter()
                .any(|&op| sends(op, from) || writes(f, Kind::Op(op), from)),
            kind => writes(f, kind, from),
        };
        let cells = &self.cells;
        for plan in &mut self.plans {
            let settle = |arg: &mut Arg, sent: usize| {
                if let Arg::Slot { from, take, .. } = *arg
                    // Whatever is called could write it.
                    && !cells.contains(&from.index())
                    && !steps[sent + 1..plan.call]
                        .iter()
                        .any(|step| changes(step, from))
                {
                    *arg = Arg::Reg {
                        reg: from.index(),
                        take,
                    };
                }
            };
            for (arg, &sent) in plan.args.iter_mut().zip(&plan.sends) {
                settle(arg, sent);
            }
            let object = matches!(steps[plan.init].kind, Kind::Op(I::New { .. }));
            if let Some(receiver) = &mut plan.receiver
                && !object
            {
                settle(receiver, plan.init);
            }
        }
    }

    /// Makes one step of every call, or closure with captures, that is left
    /// to the interpreter as a whole.
    fn bridge_calls(&mut self, f: &Function, foreign: impl Fn(&Plan, &[Step], &[usize]) -> bool) {
        let mut jumps: Vec<usize> = self
            .steps
            .iter()
            .filter_map(|step| target(step.kind))
            .chain(
                f.handlers
                    .iter()
                    .flat_map(|handler| [handler.catch, handler.finally])
                    .flatten(),
            )
            .filter_map(|target| self.step_at(target))
            .collect();
        jumps.sort_unstable();
        // Straight from one end to the other, and nothing in between that
        // only a whole frame can do.
        let passes = |steps: &[Step], first: usize, last: usize| {
            let next = jumps.partition_point(|&step| step <= first);
            jumps.get(next).is_none_or(|&step| step > last)
                && landing_of(f, steps[first].pc) == landing_of(f, steps[last].pc)
                && steps[first..=last]
                    .iter()
                    .all(|step| is_bridged(step.kind) || is_call_part(step.kind))
        };
        let mut end = 0;
        for index in 0..self.plans.len() {
            let plan = &self.plans[index];
            if plan.init < end || !foreign(plan, &self.steps, &self.cells) {
                continue;
            }
            let (first, last) = (plan.init, plan.call);
            if passes(&self.steps, first, last) {
                self.steps[first].kind = Kind::Bridge { last };
                self.steps[first].next = last + 1;
                end = last + 1;
            }
        }
        for last in 0..self.steps.len() {
            let Kind::Op(I::MakeClosure { .. }) = self.steps[last].kind else {
                continue;
            };
            let captures = self.steps[..last]
                .iter()
                .rev()
                .take_while(|step| matches!(step.kind, Kind::Op(I::Capture { .. })))
                .count();
            let first = last - captures;
            let known = self.steps[first..last].iter().all(|step| {
                !matches!(step.kind, Kind::Op(I::Capture { kind, src })
                    if kind == phera_bytecode::CaptureKind::Reference
                        && !self.cells.contains(&src.index()))
            });
            if captures > 0 && known && passes(&self.steps, first, last) {
                self.steps[first].kind = Kind::Bridge { last };
                self.steps[first].next = last + 1;
            }
        }
        let steps = &self.steps;
        let inside = |at: usize| {
            steps[..=at].iter().enumerate().any(
                |(first, step)| matches!(step.kind, Kind::Bridge { last } if first <= at && at <= last),
            )
        };
        let plans = std::mem::take(&mut self.plans).into_iter();
        (self.bridged, self.plans) = plans.partition(|plan| inside(plan.init));
        self.references.retain(|bound| !inside(bound.make));
    }

    fn find_references(&mut self, f: &Function) {
        for (make, step) in self.steps.iter().enumerate() {
            let Kind::Op(I::MakeReference { dst, path }) = step.kind else {
                continue;
            };
            let Some(path) = f.paths.get(path.index()) else {
                continue;
            };
            let (PathBase::Register(local), []) = (path.base, path.steps.as_slice()) else {
                continue;
            };
            let after = &self.steps[make + 1..];
            let between = after
                .iter()
                .take_while(|step| repeats(step.kind) && !writes(f, step.kind, local))
                .count();
            let call = make + 1 + between;
            if let Some(Kind::Op(I::CallNativeDirect { args, count, .. })) =
                self.steps.get(call).map(|step| step.kind)
                && (args.0..args.0 + count).contains(&dst.0)
            {
                self.references.push(Reference {
                    make,
                    call,
                    argument: dst.index(),
                    local: local.index(),
                });
            }
        }
    }

    /// Notes the locals that need a slot for a reference: `cells`, and what a
    /// `&` names that is not just lent to a native function.
    fn find_cells(&mut self, f: &Function, mut cells: BTreeSet<usize>) {
        for (index, step) in self.steps.iter().enumerate() {
            let Kind::Op(I::MakeReference { path, .. }) = step.kind else {
                continue;
            };
            if let Some(path) = f.paths.get(path.index())
                && let (PathBase::Register(local), []) = (path.base, path.steps.as_slice())
                && !self.references.iter().any(|bound| bound.make == index)
            {
                cells.insert(local.index());
            }
        }
        cells.retain(|&local| local < f.locals.len());
        self.references
            .retain(|bound| !cells.contains(&bound.local));
        self.first_cell = self.slots;
        self.slots += cells.len();
        self.cells = cells.into_iter().collect();
    }

    fn find_blocks(&mut self, f: &Function) {
        let mut starts = vec![0];
        for (index, step) in self.steps.iter().enumerate() {
            let target = target(step.kind).and_then(|target| self.step_at(target));
            starts.extend(target);
            let ends = target.is_some()
                || leaves(step.kind)
                || step.next != index + 1
                || calls(step.kind) && landing_of(f, step.pc).is_some();
            if ends && step.next < self.steps.len() {
                starts.push(step.next);
            }
            if ends && index + 1 < self.steps.len() {
                starts.push(index + 1);
            }
        }
        for handler in &f.handlers {
            starts.extend(handler.catch.and_then(|target| self.step_at(target)));
        }
        starts.sort_unstable();
        starts.dedup();
        self.starts = starts;
    }

    fn find_live(&mut self, f: &Function) {
        let slots = self.slots;
        let words = slots.div_ceil(64).max(1);
        let count = self.steps.len();
        let mut bits = vec![0u64; words * (count + 1)];
        let mut row = vec![0u64; words];
        // An assignment to a static variable needs what it replaces.
        let bound = f.instructions.iter().filter_map(|&op| match op {
            I::BindStatic { local, .. } => Some(local),
            _ => None,
        });
        let mut written = vec![0u64; words];
        for step in &self.steps {
            let op = step.kind;
            if !matches!(op, Kind::Op(I::Clear { .. } | I::ClearSet { .. })) {
                kill(op, |reg| {
                    if bound.clone().any(|local| local == reg) {
                        set(&mut written, reg.index());
                    }
                });
            }
        }
        loop {
            let mut changed = false;
            for index in (0..count).rev() {
                let step = self.steps[index];
                row.fill(0);
                let merge = |step: usize, row: &mut [u64]| {
                    let from = &bits[step * words..(step + 1) * words];
                    for (word, &other) in row.iter_mut().zip(from) {
                        *word |= other;
                    }
                };
                if !leaves(step.kind) || matches!(step.kind, Kind::Op(I::ReceiveDefault { .. })) {
                    merge(step.next, &mut row);
                }
                if let Some(target) = target(step.kind).and_then(|target| self.step_at(target)) {
                    merge(target, &mut row);
                }
                // The interpreter can leave for a handler from any
                // instruction, also one that cannot fail here.
                let handled = f
                    .handlers
                    .iter()
                    .filter(|handler| handler.start.0 <= step.pc && step.pc < handler.end.0)
                    .flat_map(|handler| [handler.catch, handler.finally])
                    .flatten();
                kill(step.kind, |reg| clear(&mut row, reg));
                for target in handled {
                    if let Some(target) = self.step_at(target) {
                        merge(target, &mut row);
                    }
                }
                self.reads(f, index, &mut row);
                for (word, &written) in row.iter_mut().zip(&written) {
                    *word |= written;
                }
                let at = &mut bits[index * words..(index + 1) * words];
                if at != row {
                    at.copy_from_slice(&row);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        self.live = Liveness { words, bits };
    }

    pub fn reads(&self, f: &Function, index: usize, row: &mut [u64]) {
        self.operands_of(f, index, row);
        // A trace shows the parameters of every running function.
        // `compact()` and `get_defined_vars()` show every variable.
        let shown = match f.dynamic_scope {
            true => f.locals.len(),
            false => f.parameters.len(),
        };
        for local in (0..shown).chain(self.first_cell..self.first_cell + self.cells.len()) {
            set(row, local);
        }
    }

    /// The registers the step itself reads.
    pub fn operands_of(&self, f: &Function, index: usize, row: &mut [u64]) {
        let step = self.steps[index];
        match step.kind {
            Kind::Op(I::Call { .. }) => {
                let Some((plan, _)) = self.plan_of(index) else {
                    return row.fill(u64::MAX);
                };
                let plan = &self.plans[plan];
                if let Some(name) = plan.method(&self.steps) {
                    set(row, name.index());
                }
                if let Some(source) = plan.spreads(&self.steps) {
                    set(row, source.index());
                }
                for arg in plan.args.iter().chain(&plan.receiver) {
                    match *arg {
                        Arg::Reg { reg, .. } => set(row, reg),
                        Arg::Slot { slot, .. } | Arg::Path { slot, .. } => set(row, slot),
                        Arg::Const(_) => {}
                    }
                }
            }
            Kind::Op(op) => {
                for bound in self.references.iter().filter(|bound| bound.call == index) {
                    set(row, bound.local);
                }
                // A path's root counts as written too; that is not a kill.
                if !operands(f, op, |reg| set(row, reg.index()), |_| {}) {
                    row.fill(u64::MAX);
                }
                if let I::IterNext { iter, .. }
                | I::IterNextKeyed { iter, .. }
                | I::IterEnd { iter } = op
                {
                    set(row, self.iterator(iter));
                }
            }
            Kind::Method { site, .. } => {
                let site = &f.method_sites[site.index()];
                if !site.this {
                    set(row, site.receiver.index());
                }
                for arg in &f.site_arguments[site.argument_range()] {
                    set(row, arg.register().index());
                }
            }
            Kind::Frameless { args, count, .. } => {
                for offset in 0..usize::from(count) {
                    set(row, args.index() + offset);
                }
            }
            Kind::Bridge { last } => {
                let range = step.at as usize..=self.steps[last].at as usize;
                for &op in f.instructions.get(range).unwrap_or_default() {
                    if !operands(f, op, |reg| set(row, reg.index()), |_| {}) {
                        return row.fill(u64::MAX);
                    }
                }
            }
            Kind::Opaque => row.fill(u64::MAX),
        }
    }
}

fn set(row: &mut [u64], reg: usize) {
    row[reg / 64] |= 1 << (reg % 64);
}

fn clear(row: &mut [u64], reg: Reg) {
    row[reg.index() / 64] &= !(1 << (reg.index() % 64));
}

fn read_steps(word: &WordFunction<'_>) -> Result<Vec<Step>, SkipReason> {
    let mut steps = Vec::with_capacity(word.lines.len());
    let mut push = |pc: u32, at: u32, kind: Kind| {
        steps.push(Step {
            pc,
            at,
            kind,
            next: 0,
        });
    };
    let mut guards = word.guards.iter().peekable();
    for (index, &op) in word.ops.iter().enumerate() {
        let start = word.pc_map[index];
        // The guard was proven away for this namespace epoch. A jump still
        // names it, but what the word does is the instruction behind it.
        let guarded = guards.next_if(|guard| guard.0 == start).is_some();
        let own = start + u32::from(guarded);
        let in_range = |first: W, last: W| (first as u8..=last as u8).contains(&op.op);
        let method = in_range(W::CallThisMethod0, W::CallMethod3);
        let call_result = |flag: u8| {
            if flag == 0 {
                CallResult::Used
            } else {
                CallResult::Discarded
            }
        };
        if method {
            push(
                start,
                own,
                Kind::Method {
                    site: MethodSiteId(op.imm as u32),
                    dst: Reg(op.a.into()),
                    result: call_result(op.b),
                },
            );
            continue;
        }
        if in_range(W::CallFramelessNative0, W::CallFramelessNative3) {
            push(
                start,
                own,
                Kind::Frameless {
                    native: op.imm as u32,
                    args: Reg(op.b.into()),
                    count: (op.op - W::CallFramelessNative0 as u8).into(),
                    result: call_result(op.c),
                    dst: Reg(op.a.into()),
                },
            );
            continue;
        }
        let fused = op.op > W::Wide as u8 || op.op == W::ReturnNull as u8 && op.c != 0;
        if !fused {
            push(
                start,
                own,
                match op.decode(&word.aux) {
                    Some(I::CallMethod { site, dst, result }) => Kind::Method { site, dst, result },
                    Some(op) => Kind::Op(op),
                    None => Kind::Opaque,
                },
            );
            continue;
        }
        let mut pc = own;
        let mut first = true;
        op.expand(word.sites, word.arguments, &[], |op| {
            push(if first { start } else { pc }, pc, Kind::Op(op));
            first = false;
            pc += 1;
        })
        .ok_or(SkipReason::Malformed)?;
    }
    if steps.is_empty() {
        return Err(SkipReason::Malformed);
    }
    Ok(steps)
}

/// Where a step can jump, besides going on to the next one.
pub(super) fn target(kind: Kind) -> Option<Target> {
    let Kind::Op(op) = kind else { return None };
    match op {
        I::Jump { target }
        | I::JumpIf { target, .. }
        | I::JumpIfNot { target, .. }
        | I::JumpIfNull { target, .. }
        | I::JumpIfNotNull { target, .. }
        | I::BinaryBranch { target, .. }
        | I::BinaryBranchIf { target, .. }
        | I::BinaryIntBranch { target, .. }
        | I::BinaryIntBranchIf { target, .. }
        | I::InstanceOfBranch { target, .. }
        | I::InstanceOfBranchIf { target, .. }
        | I::DynamicInstanceOfBranch { target, .. }
        | I::DynamicInstanceOfBranchIf { target, .. }
        | I::IncLocalJump { target, .. }
        | I::GuardBuiltin { call: target, .. }
        | I::ReceiveDefault { passed: target, .. }
        | I::IterNext { end: target, .. }
        | I::IterNextKeyed { end: target, .. }
        | I::BindStatic {
            initialized: target,
            ..
        }
        | I::FinallyCall { target, .. } => Some(target),
        // `IterStart` jumps to `end` only after a warning, which the
        // interpreter gives.
        _ => None,
    }
}

/// Whether control never reaches the next step.
pub(super) fn leaves(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Op(
            I::Jump { .. }
                | I::IncLocalJump { .. }
                | I::Return { .. }
                | I::ReturnNull
                | I::ReturnMissing
                | I::ReturnChecked { .. }
                | I::ReturnReference { .. }
                | I::GeneratorReturn { .. }
                | I::Throw { .. }
                | I::Exit { .. }
                | I::FinallyReturn { .. }
        )
    )
}

/// What an instruction reads and writes, also one only the last pass of the
/// compiler makes. `false` for one this does not know.
pub(super) fn operands(
    f: &Function,
    op: I,
    mut read: impl FnMut(Reg),
    mut write: impl FnMut(Reg),
) -> bool {
    match op {
        I::SendConst { .. } => {}
        I::SendTake { src, .. } => {
            read(src);
            write(src);
        }
        I::AssignConst { local, .. } => write(local),
        I::AssignTake { local, src } => {
            read(src);
            write(local);
            write(src);
        }
        I::CallMethod { site, dst, .. } => {
            let Some(site) = f.method_sites.get(site.index()) else {
                return false;
            };
            if !site.this {
                read(site.receiver);
            }
            if site.receiver_taken {
                write(site.receiver);
            }
            for argument in &f.site_arguments[site.argument_range()] {
                read(argument.register());
            }
            write(dst);
        }
        op => return register_operands(f, op, read, write),
    }
    true
}

/// Instructions the interpreter can run by itself in the body's frame when
/// the generator has no code for them. They go on to the next instruction,
/// and leave no iterator, reference or pending call behind.
pub(super) fn is_bridged(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Op(
            I::Fetch { .. }
                | I::FetchProp { .. }
                | I::FetchIndex { .. }
                | I::IssetPath { .. }
                | I::AssignPath { .. }
                | I::AssignProp { .. }
                | I::AssignPathFromLocal { .. }
                | I::AssignOpPath { .. }
                | I::IncDecPath { .. }
                | I::IncDecProp { .. }
                | I::UnsetPath { .. }
                | I::AppendLocal { .. }
                | I::Clone { .. }
                | I::FetchConstant { .. }
                | I::FetchClassConstant { .. }
                | I::FetchNamedClassConstant { .. }
                | I::FetchDynamicClassConstant { .. }
                | I::FetchClassName { .. }
                | I::CheckType { .. }
                | I::CheckReturn { .. }
                | I::ArraySpread { .. }
                | I::MakeClosure { .. }
                | I::InstanceOf { .. }
                | I::CallNativeDirect { .. }
                | I::BuiltinFrame { .. }
        )
    )
}

/// Whether an instruction calls `__toString()` or `count()`, or warns, for a
/// value of another type than the usual ones. Generated code leaves these to
/// the interpreter as well.
pub(super) fn may_convert(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Op(
            I::Binary {
                op: BinaryOp::Concat,
                ..
            } | I::AssignOp {
                op: BinaryOp::Concat,
                ..
            } | I::AssignOpTake {
                op: BinaryOp::Concat,
                ..
            } | I::Cast {
                to: CastKind::String,
                ..
            } | I::BuiltinUnary {
                op: BuiltinUnary::Strlen
                    | BuiltinUnary::StrToLower
                    | BuiltinUnary::Count
                    | BuiltinUnary::Sizeof,
                ..
            }
        )
    )
}

/// What else a call that is bridged as a whole can contain.
fn is_call_part(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Method { .. }
            | Kind::Frameless { .. }
            | Kind::Op(
                I::Nop
                    | I::LoadInt { .. }
                    | I::LoadConst { .. }
                    | I::LoadNull { .. }
                    | I::LoadBool { .. }
                    | I::Move { .. }
                    | I::Clear { .. }
                    | I::Unary { .. }
                    | I::Cast { .. }
                    | I::Binary { .. }
                    | I::BinaryInt { .. }
                    | I::BuiltinUnary { .. }
                    | I::NamespacedBuiltin { .. }
                    | I::FetchThis { .. }
                    | I::NewArray { .. }
                    | I::ArrayPush { .. }
                    | I::ArraySet { .. }
                    | I::ArrayFill { .. }
                    | I::IssetLocal { .. }
                    | I::ArrayKeyExists { .. }
                    | I::InLiteralArray { .. }
                    | I::DynamicInstanceOf { .. }
                    | I::Capture { .. }
                    | I::InitCall { .. }
                    | I::InitMethodCall { .. }
                    | I::InitStaticCall { .. }
                    | I::InitDynamicCall { .. }
                    | I::InitUserCallback { .. }
                    | I::SendUserCallback { .. }
                    | I::New { .. }
                    | I::NewDynamic { .. }
                    | I::StaticCall { .. }
                    | I::DynamicMethodCall { .. }
                    | I::SendValue { .. }
                    | I::SendTake { .. }
                    | I::SendConst { .. }
                    | I::SendLocal { .. }
                    | I::SendPath { .. }
                    | I::SendSpread { .. }
                    | I::NameArgument { .. }
                    | I::Call { .. }
                    | I::CallDirect { .. }
                    | I::MakeCallable { .. }
            )
    )
}

/// Steps at which an exception can start or arrive.
fn calls(kind: Kind) -> bool {
    is_bridged(kind)
        || may_convert(kind)
        || matches!(
            kind,
            Kind::Method { .. }
                | Kind::Frameless { .. }
                | Kind::Bridge { .. }
                | Kind::Op(
                    I::Call { .. }
                        | I::CallDirect { .. }
                        | I::CallNativeDirect { .. }
                        | I::Throw { .. }
                )
        )
}

/// The innermost handler an exception at `pc` goes to.
pub(super) fn landing_of(f: &Function, pc: u32) -> Option<usize> {
    f.handlers
        .iter()
        .position(|handler| handler.start.0 <= pc && pc < handler.end.0)
}

/// Steps that may run twice in a row.
fn repeats(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Op(
            I::Nop
                | I::LoadInt { .. }
                | I::LoadConst { .. }
                | I::LoadNull { .. }
                | I::LoadBool { .. }
                | I::Move { .. }
                | I::FetchConstant { .. }
                | I::MakeReference { .. }
        )
    )
}

/// Steps between a call's lookup and the call that neither fail nor have an
/// effect PHP code could see.
fn is_quiet(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Op(
            I::Nop
                | I::LoadInt { .. }
                | I::LoadConst { .. }
                | I::LoadNull { .. }
                | I::LoadBool { .. }
                | I::SendValue { .. }
                | I::SendTake { .. }
                | I::SendConst { .. }
                | I::SendLocal { .. }
                | I::SendSpread { .. }
        )
    )
}

pub(super) fn writes(f: &Function, kind: Kind, reg: Reg) -> bool {
    match kind {
        Kind::Op(I::SendLocal { .. } | I::SendValue { .. } | I::SendTake { .. }) => false,
        Kind::Op(op) => {
            let mut found = false;
            let known = operands(f, op, |_| {}, |written| found |= written == reg);
            found || !known
        }
        Kind::Method { dst, site, .. } => {
            dst == reg || f.method_sites[site.index()].receiver == reg
        }
        Kind::Frameless {
            args, count, dst, ..
        } => dst == reg || (args.0..args.0 + count).contains(&reg.0),
        Kind::Bridge { .. } | Kind::Opaque => true,
    }
}

/// Registers the step certainly replaces or empties when it succeeds.
fn kill(kind: Kind, mut kill: impl FnMut(Reg)) {
    let op = match kind {
        Kind::Op(op) => op,
        Kind::Method { dst, .. } | Kind::Frameless { dst, .. } => return kill(dst),
        Kind::Bridge { .. } | Kind::Opaque => return,
    };
    match op {
        I::LoadInt { dst, .. }
        | I::LoadNull { dst }
        | I::LoadBool { dst, .. }
        | I::LoadConst { dst, .. }
        | I::AssignConst { local: dst, .. }
        | I::Move { dst, .. }
        | I::Assign { local: dst, .. }
        | I::AssignTake { local: dst, .. }
        | I::Clear { reg: dst }
        | I::UnsetLocal { local: dst }
        | I::BuiltinUnary { dst, .. }
        | I::NamespacedBuiltin { dst, .. }
        | I::Unary { dst, .. }
        | I::Cast { dst, .. }
        | I::Binary { dst, .. }
        | I::BinaryInt { dst, .. }
        | I::IncDecLocal { dst, .. }
        | I::FetchProp { dst, .. }
        | I::IncDecProp { dst, .. }
        | I::FetchIndex { dst, .. }
        | I::Fetch { dst, .. }
        | I::FetchThis { dst }
        | I::ThisOrNull { dst }
        | I::NewArray { dst, .. }
        | I::InstanceOf { dst, .. }
        | I::FetchConstant { dst, .. }
        | I::FetchClassName { dst, .. }
        | I::FetchNamedClassConstant { dst, .. }
        | I::IssetLocal { dst, .. }
        | I::IssetPath { dst, .. }
        | I::AssignOpPath { dst, .. }
        | I::AssignPathFromLocal { dst, .. }
        | I::IncDecPath { dst, .. }
        | I::ArrayKeyExists { dst, .. }
        | I::Call { dst, .. }
        | I::CallDirect { dst, .. }
        | I::CallNativeDirect { dst, .. } => kill(dst),
        I::ClearSet { registers } => registers.iter().for_each(kill),
        _ => {}
    }
}
