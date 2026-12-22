//! What the interpreter does in a body's own frame.
//!
//! ```php
//! $text .= $this->{$sequence[0]}(...$sequence[1]);
//! ```
//!
//! No code is generated for a computed method name with a spread argument.
//! Leaving for good would make the rest of the loop slow as well, so the body
//! lends the interpreter its registers for these few instructions and goes
//! on behind them:
//!
//! ```text
//! let mut t1 = [r5, r6, r2];                  // written, written, only read
//! let t2 = bridge(rt, &F, site, this, 19, 2, &[5, 6, 2], &mut t1, &[..]);
//! r5 = t1[0]; r6 = t1[1];
//! match t2 { Return(_) => .., Exception => <catch>, e => break 'x (site, e) }
//! ```

use std::collections::BTreeSet;
use std::ops::Range;

use phera_bytecode::facts::{ClassRef, SoundMask, SoundType};
use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, CastKind, FetchMode, Function, Instruction as I, PathBase,
    PathId, Reg, SiteArgument,
};
use phera_vm::aot2::CHANGES_ARRAYS;

use super::super::flow::{
    Arg, Kind, Plan, Reference, Step, is_bridged, may_convert, operands, writes,
};
use super::super::resolve::{Callee, World, references_of};
use super::calls::{Given, take_args};
use super::{Aot2Config, Body, Mode, Next, Operand, Rep, Slot, State, VALUE};

/// Generated text, and where it has blocks inside.
type Text = (String, Vec<Range<usize>>);

/// Arguments a call with a spread array has at most.
pub(super) const SPREAD: usize = 16;

/// Functions that read every variable of their caller.
pub(super) const SCOPE_READERS: [&str; 2] = ["compact", "get_defined_vars"];

fn reads_scope(unit: &phera_bytecode::CompiledUnit, op: I) -> bool {
    super::called_name(unit, op).is_some_and(|name| SCOPE_READERS.contains(&&*name))
}

/// Whether a call has something in it that [`Body`] has no code for, whatever
/// its registers hold.
pub(super) fn is_foreign(
    (world, config): (&World<'_>, &Aot2Config),
    (home, f, scope): (usize, &Function, Option<ClassRef>),
    (plan, steps): (&Plan, &[Step]),
    cells: &[usize],
) -> bool {
    let Kind::Op(init) = steps[plan.init].kind else {
        return false;
    };
    // Such a call leaves once for its closure in any case.
    let captures = steps[plan.init..plan.call]
        .iter()
        .any(|step| matches!(step.kind, Kind::Op(I::Capture { .. })));
    let reachable = |arg: &Arg| match *arg {
        Arg::Path { path, .. } => f.paths.get(path.index()).is_some_and(|path| {
            let within = matches!(path.base, PathBase::Register(_) | PathBase::This { .. });
            let named = matches!(path.base, PathBase::NamedStaticProperty { .. });
            (within || named && !captures)
                && path
                    .steps
                    .iter()
                    .all(|step| !matches!(step, phera_bytecode::Step::Append))
        }),
        _ => true,
    };
    let unit = &world.program.units[home].unit;
    if !plan.plain || !plan.args.iter().all(reachable) || reads_scope(unit, init) {
        return true;
    }
    let between = &steps[plan.init + 1..plan.call];
    let kept = |reg: Option<Reg>, steps: &[Step]| {
        reg.is_none_or(|reg| !steps.iter().any(|step| writes(f, step.kind, reg)))
    };
    if !kept(plan.method(steps), between) {
        return true;
    }
    if let Some(spread) = plan.spread {
        // The elements are the last arguments, read when the call is made.
        let last = steps[spread + 1..plan.call]
            .iter()
            .all(|step| matches!(step.kind, Kind::Op(I::Nop)));
        if !last || plan.args.len() >= SPREAD || matches!(init, I::New { .. }) {
            return true;
        }
    }
    // An argument that can be made a reference first.
    let is_cell = |index: usize| {
        matches!(plan.args[index], Arg::Slot { from, take: false, .. }
            if cells.contains(&from.index()))
            && matches!(steps[plan.sends[index]].kind, Kind::Op(I::SendLocal { .. }))
    };
    let binds = |function| {
        let references = world
            .function(function)
            .map_or(0, |(_, f)| references_of(f));
        references != 0
            && (plan.spread.is_some()
                || (0..plan.args.len().min(64))
                    .any(|index| references >> index & 1 != 0 && !is_cell(index)))
    };
    let symbols = &unit.symbols;
    match init {
        I::New { class } => {
            let Some(symbol) = symbols.get(class.index()) else {
                return false;
            };
            let name = symbol.name.to_ascii_lowercase();
            match (name.as_str(), scope) {
                ("self" | "static" | "parent", Some(_)) => false,
                ("self" | "static" | "parent", None) => true,
                // Not declared by the program: the runtime's own class.
                _ => world.named_class(&symbol.name).is_none(),
            }
        }
        I::InitCall { function } => match world.callee(home, function) {
            Callee::Php { function, .. } => binds(function),
            Callee::Native(name) => {
                let references = world
                    .native(&name)
                    .map_or(0, |id| config.natives[id as usize].references);
                let variable = |index: usize| {
                    matches!(plan.args[index], Arg::Reg { reg, take: false }
                        if reg >= f.parameters.len())
                        && matches!(steps[plan.sends[index]].kind, Kind::Op(I::SendLocal { .. }))
                };
                (0..plan.args.len()).any(|index| {
                    references >> index.min(31) & 1 != 0 && !variable(index) && !is_cell(index)
                })
            }
            Callee::Unknown => false,
        },
        // `static::forget($array, $keys)` takes the variable itself.
        I::InitStaticCall { class, method, .. } => {
            let (Some(class), Some(method)) =
                (symbols.get(class.index()), symbols.get(method.index()))
            else {
                return false;
            };
            let found = match (class.name.to_ascii_lowercase().as_str(), scope) {
                ("self" | "static", scope) => scope,
                ("parent", scope) => scope.and_then(|scope| world.class(scope).parent),
                _ => world.named_class(&class.name),
            };
            let name = method.name.to_ascii_lowercase();
            found
                .and_then(|class| world.method(class, &name, scope))
                .is_some_and(|(function, _)| binds(function))
        }
        _ => false,
    }
}

impl Body<'_> {
    /// One instruction without code of its own.
    pub(super) fn bridge_step(&mut self, state: &mut State) -> Option<Next> {
        let step = self.flow.steps[self.at];
        if self.mode == Mode::Leaf
            || self.fallback.is_some()
            || !is_bridged(step.kind) && !may_convert(step.kind)
        {
            return None;
        }
        // The reference is made with the call.
        let inside = |bound: &Reference| bound.make < self.at && self.at < bound.call;
        if self.flow.references.iter().any(inside) {
            return None;
        }
        let mut first = self.behind_guards(step.pc);
        let end = first + 1;
        for bound in &self.flow.references {
            if bound.call == self.at {
                first = first.min(self.flow.steps[bound.make].pc as usize);
            }
        }
        self.bridge(state, first, end)
    }

    /// `array_pop($this->stack)`: the function gets the array out of the
    /// property's slot, instead of a reference the property would then have
    /// to be. Only where the other arguments are ready.
    pub(super) fn change_property(
        &mut self,
        state: &mut State,
        index: usize,
        last: usize,
    ) -> Option<Next> {
        let plan = self.flow.bridged.iter().find(|plan| plan.init == index)?;
        let plan = plan.clone();
        let init = self.behind_guards(self.flow.steps[index].pc);
        let (I::InitCall { function }, Kind::Op(I::Call { dst, result, .. })) =
            (self.f.instructions[init], self.flow.steps[last].kind)
        else {
            return None;
        };
        let only_sends = plan.plain && plan.sends.len() == last - index - 1;
        let Callee::Native(name) = self.world.callee(self.home, function) else {
            return None;
        };
        let [Arg::Path { path, .. }, others @ ..] = plan.args.as_slice() else {
            return None;
        };
        if !only_sends || self.mode != Mode::Body || !CHANGES_ARRAYS.contains(&&*name) {
            return None;
        }
        let args = self.ready(state, others, dst.index())?;
        let native = self.world.native(&name)?;
        let answer = self.native_answer(native);
        let discard = result == CallResult::Discarded;
        let symbol = self.symbol_id(function);
        if self.is_temp(dst.index()) && !self.path_reads(*path, dst.index()) {
            self.release(state, dst.index());
        }
        let fast = |body: &mut Self, state: &mut State| {
            let (handle, slot) = body.plain_slot(state, *path)?;
            let (texts, take, boxes) = body.boxed_args(state, &args);
            let temp = body.temp();
            body.line(&format!(
                "let {temp} = rt.change_prop_slot({symbol}, {handle}, {slot}, &[{}], {take});",
                texts.join(", ")
            ));
            body.drop_boxes(&boxes);
            body.decline_if(state, &format!("{temp}.declined()"));
            body.line(&format!("let {temp} = {temp}.val();"));
            take_args(state, &args);
            // What is left to do for the answer comes behind the call.
            let at = std::mem::replace(&mut body.at, last);
            body.finish_boxed(state, answer, &temp, dst.index(), discard, &[]);
            body.at = at;
            Some(())
        };
        self.attempt_or(state, None, fast, |body, state| {
            Some(body.bridge_call(state, index, last))
        })
    }

    /// Arguments that are in registers or constant, and have a value.
    fn ready(&self, state: &State, args: &[Arg], dst: usize) -> Option<Vec<Given>> {
        let given = |arg: &Arg| match *arg {
            Arg::Reg { reg, take } => {
                let has_value = state[reg].rep() != Rep::Empty
                    && !state[reg].may_be(SoundMask::UNDEF)
                    && self.bound(state, reg).is_none()
                    && reg != dst;
                has_value.then_some(Given::Reg { reg, take })
            }
            Arg::Const(id) => Some(Given::Const(id)),
            _ => None,
        };
        args.iter().map(given).collect()
    }

    /// A call, or a closure with its captures, as a whole.
    pub(super) fn bridge_call(&mut self, state: &mut State, index: usize, last: usize) -> Next {
        let first = self.behind_guards(self.flow.steps[index].pc);
        let end = self.flow.steps[last].pc as usize + 1;
        match self.bridge(state, first, end) {
            Some(next) => next,
            None => self.side_exit(state),
        }
    }

    /// The first instruction of a word that is not a guard the closed world
    /// made superfluous.
    pub(super) fn behind_guards(&self, pc: u32) -> usize {
        let start = pc as usize;
        let guards = self.f.instructions[start..]
            .iter()
            .take_while(|op| matches!(op, I::GuardBuiltin { .. } | I::Nop))
            .count();
        start + guards
    }

    /// Instructions `first..end`, run by the interpreter.
    fn bridge(&mut self, state: &mut State, first: usize, end: usize) -> Option<Next> {
        let f = self.f;
        let ops = f.instructions.get(first..end)?;
        let (mut read, mut written) = (BTreeSet::new(), BTreeSet::new());
        let mut emptied = BTreeSet::new();
        for &op in ops {
            let root = self.only_read_root(op);
            let write = |reg: Reg| {
                if Some(reg) == root {
                    read.insert(reg.index());
                } else {
                    written.insert(reg.index());
                }
            };
            let mut reads = Vec::new();
            if !operands(f, op, |reg| reads.push(reg.index()), write) {
                return None;
            }
            read.extend(reads);
            // Whoever is called may take it by reference.
            match op {
                I::SendSpread { src } | I::AssignOpTake { src, .. } => {
                    written.insert(src.index());
                }
                I::CallMethod { site, .. } => {
                    let site = &f.method_sites[site.index()];
                    written.extend(f.site_arguments[site.argument_range()].iter().filter_map(
                        |argument| match argument {
                            SiteArgument::Local(local) => Some(local.index()),
                            SiteArgument::Value(_) => None,
                        },
                    ));
                }
                _ => {}
            }
            emptied.extend(self.empties(op));
            if reads_scope(self.unit, op) {
                let has_value = |&reg: &usize| {
                    state[reg].rep() != Rep::Empty || self.bound(state, reg).is_some()
                };
                read.extend((0..f.locals.len()).filter(has_value));
            }
        }
        // A reference goes to the interpreter as itself, and what comes back
        // can be one.
        let bound = |reg: &usize| self.bound(state, *reg).is_some();
        written.extend(read.iter().copied().filter(bound));
        read.retain(|reg| !written.contains(reg));
        let cells: Vec<usize> = written.iter().copied().collect();
        let cells: Vec<usize> = cells
            .into_iter()
            .filter(|&reg| self.cell(reg).is_some())
            .collect();
        for &reg in &cells {
            self.merge_cell(state, reg);
        }

        for &reg in read.iter().chain(&written) {
            self.load_text(state, reg);
        }
        let any = Slot::of(SoundMask(VALUE.0 | SoundMask::UNDEF.0));
        let mut kept = Vec::new();
        for &reg in &written {
            let old = state[reg];
            if old.rep() != Rep::Empty && !old.may_be(SoundMask::UNDEF) && !emptied.contains(&reg) {
                kept.push(reg);
            }
            if old.rep() != Rep::Boxed || old == Slot::UNDEF {
                let text = match old {
                    Slot::UNDEF => "Aot2Val::UNDEF".to_owned(),
                    _ => self.owned_copy(state, reg),
                };
                self.set(state, reg, any, &text);
            }
            state[reg] = any;
        }
        let mut texts: Vec<String> = written.iter().map(|reg| format!("r{reg}")).collect();
        let mut boxes = Vec::new();
        for &reg in &read {
            let (text, made) = self.boxed(state, Operand::Reg(reg));
            texts.push(text);
            boxes.push(made);
        }
        // Before the interpreter starts these have no reference yet, and when
        // it stops they may.
        for &reg in &cells {
            self.after_split(state, reg);
        }
        let pc = first as u32;
        let site = self.site_at(state, pc, 0, self.handled(pc), 0, &[]);
        self.slow_calls = true;
        let (list, exit) = (self.temp(), self.temp());
        let registers: Vec<String> = written
            .iter()
            .chain(&read)
            .map(|reg| match cells.contains(reg) {
                true => (*reg as u16 | super::abi::CELL).to_string(),
                false => reg.to_string(),
            })
            .collect();
        self.line(&format!("let mut {list} = [{}];", texts.join(", ")));
        self.line(&format!(
            "let {exit} = bridge(rt, &{}, {site}, this, {end}, {}, &[{}], &mut {list}, {});",
            self.static_name(),
            written.len(),
            registers.join(", "),
            self.parameters()
        ));
        for (index, reg) in written.iter().enumerate() {
            self.line(&format!("r{reg} = {list}[{index}];"));
        }
        for &reg in &cells {
            self.split_cell(reg);
        }
        self.drop_boxes(&boxes);
        let after = state.clone();
        self.result(&after, (site, site), &exit, None);
        for reg in kept {
            if !cells.contains(&reg) {
                state[reg] = Slot::VALUE;
            }
        }
        let made = ops.last().and_then(|&op| made(op, ops[0]));
        if let Some((reg, value)) = made
            && written.contains(&reg.index())
            && !cells.contains(&reg.index())
        {
            let slot = reg.index();
            state[slot] = Slot::VALUE;
            if value.rep() == Rep::Boxed {
                state[slot] = value;
            } else {
                let text = Self::unbox(value, &format!("r{slot}"));
                self.set(state, slot, value, &text);
            }
        }
        Some(Next::Continue)
    }

    /// The variable a read starts from.
    fn only_read_root(&self, op: I) -> Option<Reg> {
        read_root(self.f, op)
    }

    /// Registers an instruction can leave without a value.
    fn empties(&self, op: I) -> Vec<usize> {
        match op {
            I::SendTake { src, .. } | I::AssignTake { src, .. } | I::AssignOpTake { src, .. } => {
                vec![src.index()]
            }
            I::Clear { reg } | I::UnsetLocal { local: reg } => vec![reg.index()],
            I::ClearSet { registers } => registers.iter().map(|reg| reg.index()).collect(),
            I::CallMethod { site, .. } => {
                vec![self.f.method_sites[site.index()].receiver.index()]
            }
            I::CallNativeDirect { args, count, .. } | I::CallDirect { args, count, .. } => {
                (args.index()..args.index() + usize::from(count)).collect()
            }
            I::UnsetPath { path } => match self.f.paths[path.index()].base {
                PathBase::Register(root) => vec![root.index()],
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    /// Whether reading a path can run `__get` or `__isset`, as far as the
    /// program tells: a property on it has no declared slot.
    pub(super) fn may_run_getter(&self, state: &State, path: PathId) -> bool {
        let Some(path) = self.f.paths.get(path.index()) else {
            return false;
        };
        let mut ty = match path.base {
            PathBase::This { .. } => self.world.this_type(self.scope),
            PathBase::Register(reg) => state[reg.index()].ty(),
            // Its class may not have run its initializers yet.
            PathBase::NamedStaticProperty { .. } => return true,
            _ => return false,
        };
        for step in &path.steps {
            ty = match *step {
                phera_bytecode::Step::Property(name) => {
                    let Some(name) = self.unit.names.get(name.index()) else {
                        return false;
                    };
                    match self.world.property(ty, name, self.scope) {
                        Some(slot) => slot.ty,
                        None => return true,
                    }
                }
                phera_bytecode::Step::DynamicProperty(_) => return true,
                _ => SoundType {
                    mask: SoundMask::UNKNOWN,
                    ..Slot::VALUE.ty()
                },
            };
        }
        false
    }

    /// `$date->year`: the declared or dynamic property when there is one, and
    /// otherwise what PHP does, `__get` included, through the interpreter.
    pub(super) fn attempt_fetch(
        &mut self,
        state: &mut State,
        dst: usize,
        path: PathId,
        mode: FetchMode,
    ) -> Option<Next> {
        if !self.may_run_getter(state, path) {
            return None;
        }
        if self.mode == Mode::Leaf || self.fallback.is_some() {
            return None;
        }
        // What either way needs, once.
        let data = &self.f.paths[path.index()];
        if let PathBase::Register(base) = data.base
            && !super::ops::is_quiet(mode)
        {
            self.defined(state, base.index());
        }
        for step in &data.steps {
            if let phera_bytecode::Step::Index(key) | phera_bytecode::Step::DynamicProperty(key) =
                *step
            {
                self.defined(state, key.index());
            }
        }
        if self.is_temp(dst) && !self.path_reads(path, dst) {
            self.release(state, dst);
        }
        self.attempt(state, dst, Slot::VALUE, |body, state| {
            body.fetch(state, dst, path, mode)
        })
    }

    /// An instruction that fills `dst`, the fast way, or where that declines
    /// in the interpreter. `fast` changes nothing but `dst`, and either way
    /// makes a `value`.
    pub(super) fn attempt(
        &mut self,
        state: &mut State,
        dst: usize,
        value: Slot,
        fast: impl FnOnce(&mut Self, &mut State) -> Option<()>,
    ) -> Option<Next> {
        self.attempt_into(state, Some((dst, value)), fast)
    }

    /// The same for an instruction that writes to a place, or declines
    /// before it has written anything. `made` is what either way leaves in a
    /// register.
    pub(super) fn attempt_into(
        &mut self,
        state: &mut State,
        made: Option<(usize, Slot)>,
        fast: impl FnOnce(&mut Self, &mut State) -> Option<()>,
    ) -> Option<Next> {
        self.attempt_or(state, made, fast, Self::bridge_step)
    }

    /// The same with another way to go on where `fast` declines.
    fn attempt_or(
        &mut self,
        state: &mut State,
        made: Option<(usize, Slot)>,
        fast: impl FnOnce(&mut Self, &mut State) -> Option<()>,
        slow: impl FnOnce(&mut Self, &mut State) -> Option<Next>,
    ) -> Option<Next> {
        if self.mode == Mode::Leaf || self.fallback.is_some() {
            return None;
        }
        let before = self.take_text();
        let label = self.temps + 1;
        self.temps = label;
        self.depth += 1;
        let mut later = state.clone();
        let bridged = slow(self, &mut later);
        let slow_text = self.take_text();
        let mut quick = state.clone();
        self.depth += 1;
        self.fallback = Some(label);
        let done = bridged.and_then(|_| fast(self, &mut quick));
        self.fallback = None;
        self.depth -= 2;
        let fast_text = self.take_text();
        self.write_text(before);
        done?;
        if let Some((dst, value)) = made {
            quick[dst] = value;
            later[dst] = value;
        }
        self.either(state, label, (quick, fast_text), (later, slow_text));
        Some(Next::Continue)
    }

    /// A call of a plan whose evaluation has no effect: `fast`, or the whole
    /// call in the interpreter where `refused` holds before it.
    pub(super) fn call_or_bridge(
        &mut self,
        state: &mut State,
        plan: &Plan,
        refused: &str,
        fast: impl FnOnce(&mut Self, &mut State) -> Next,
    ) -> Option<Next> {
        // In a `try`, both ways would need the code of the handler.
        if self.mode == Mode::Leaf
            || self.fallback.is_some()
            || !plan.quiet
            || self.handler(self.pc()).is_some()
        {
            return None;
        }
        let before = self.take_text();
        let label = self.temps + 1;
        self.temps = label;
        self.depth += 1;
        let mut slow = state.clone();
        let first = self.flow.init_pc(self.f, plan);
        let end = self.flow.steps[plan.call].pc as usize + 1;
        let bridged = self.bridge(&mut slow, first, end);
        let slow_text = self.take_text();
        self.depth += 1;
        let mut quick = state.clone();
        self.line(&format!("if {refused} {{ break 'q{label}; }}"));
        let next = bridged.map(|_| fast(self, &mut quick));
        self.depth -= 2;
        let fast_text = self.take_text();
        self.write_text(before);
        if !matches!(next?, Next::Continue) {
            return None;
        }
        self.either(state, label, (quick, fast_text), (slow, slow_text));
        Some(Next::Continue)
    }

    /// Writes two ways to do one thing, which go on from one state. The
    /// first breaks out of `'q{label}` for the second.
    fn either(
        &mut self,
        state: &mut State,
        label: usize,
        (quick, fast_text): (State, Text),
        (slow, slow_text): (State, Text),
    ) {
        let mut joined = quick.clone();
        let next = self.flow.steps[self.at].next;
        for (slot, value) in joined.iter_mut().enumerate() {
            if value.literal != slow[slot].literal {
                *value = value.join(slow[slot], self.flow.live.contains(next, slot), self.world);
            } else if *value != slow[slot] {
                *value = value.join(slow[slot], true, self.world);
            }
        }
        self.join_cells(&mut joined);
        for (slot, &value) in joined.iter().enumerate() {
            self.note_rep(slot, value);
        }
        self.line(&format!("'m{label}: {{"));
        self.depth += 1;
        self.line(&format!("'q{label}: {{"));
        self.depth += 1;
        self.write_text(fast_text);
        self.adapt(&quick, &joined);
        self.line(&format!("break 'm{label};"));
        self.depth -= 1;
        self.line("}");
        self.line(super::DECLINED);
        self.write_text(slow_text);
        self.adapt(&slow, &joined);
        self.depth -= 1;
        self.line("}");
        *state = joined;
    }

    /// What is written so far, and where it has blocks inside.
    fn take_text(&mut self) -> Text {
        (
            std::mem::take(&mut self.out),
            std::mem::take(&mut self.nested),
        )
    }

    fn write_text(&mut self, (text, nested): Text) {
        let at = self.out.len();
        self.out.push_str(&text);
        let moved = nested.iter().map(|block| block.start + at..block.end + at);
        self.nested.extend(moved);
    }
}

/// See [`Body::only_read_root`].
fn read_root(f: &Function, op: I) -> Option<Reg> {
    let (I::Fetch { dst, path, .. }
    | I::FetchProp { dst, path, .. }
    | I::FetchIndex { dst, path, .. }
    | I::IssetPath { dst, path }) = op
    else {
        return None;
    };
    match f.paths.get(path.index())?.base {
        PathBase::Register(root) if root != dst => Some(root),
        _ => None,
    }
}

/// Whether `op` leaves `reg` as it is, although it is the root of a path.
pub(super) fn only_reads(f: &Function, op: I, reg: Reg) -> bool {
    read_root(f, op) == Some(reg)
}

/// The register the last of some bridged instructions certainly fills, and
/// with what.
fn made(op: I, first: I) -> Option<(Reg, Slot)> {
    Some(match op {
        I::Call {
            dst,
            result: CallResult::Used,
        } => match first {
            I::New { .. } | I::NewDynamic { .. } => (dst, Slot::of(SoundMask::OBJECT)),
            _ => (dst, Slot::VALUE),
        },
        I::CallNativeDirect {
            dst,
            result: CallResult::Used,
            ..
        }
        | I::Fetch { dst, .. }
        | I::FetchProp { dst, .. }
        | I::FetchIndex { dst, .. }
        | I::FetchConstant { dst, .. }
        | I::FetchClassConstant { dst, .. }
        | I::FetchNamedClassConstant { dst, .. }
        | I::FetchDynamicClassConstant { dst, .. }
        | I::AssignOpPath { dst, .. }
        | I::AssignPathFromLocal { dst, .. }
        | I::IncDecPath { dst, .. }
        | I::IncDecProp { dst, .. } => (dst, Slot::VALUE),
        I::CheckType { local, .. } => (local, Slot::VALUE),
        I::FetchClassName { dst, .. }
        | I::Cast {
            to: CastKind::String,
            dst,
            ..
        }
        | I::Binary {
            op: BinaryOp::Concat,
            dst,
            ..
        }
        | I::AssignOp {
            op: BinaryOp::Concat,
            local: dst,
            ..
        }
        | I::AssignOpTake {
            op: BinaryOp::Concat,
            local: dst,
            ..
        }
        | I::BuiltinUnary {
            op: BuiltinUnary::StrToLower,
            dst,
            ..
        } => (dst, Slot::STRING),
        I::BuiltinUnary {
            op: BuiltinUnary::Strlen | BuiltinUnary::Count | BuiltinUnary::Sizeof,
            dst,
            ..
        } => (dst, Slot::INT),
        I::MakeClosure { dst, .. } | I::Clone { dst, .. } | I::MakeCallable { dst } => {
            (dst, Slot::of(SoundMask::OBJECT))
        }
        I::ArraySpread { array, .. } => (array, Slot::ARRAY),
        I::IssetPath { dst, .. } | I::InstanceOf { dst, .. } => (dst, Slot::BOOL),
        _ => return None,
    })
}
