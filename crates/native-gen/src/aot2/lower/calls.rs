//! Calls: straight into another compiled body where the facts name it, and
//! through the runtime's own lookup otherwise.
//!
//! ```text
//! let x = if class == 7 { aot2_u0_f3_a1(rt, r2.handle(), i4) }    // an arm
//!         else { slow_method(rt, &F, site, this, r2, &[t1], &[]) };
//! let v = match x { Return(v) => v, Exception => <catch>, e => break 'x (site, e) };
//! ```
//!
//! The callee owns its arguments: the caller copies the ones it keeps. The
//! receiver is borrowed, since the caller holds it until the call is over.

use phera_bytecode::facts::{ClassBound, ClassRef, FunctionRef, SoundMask, SoundType, UnitRef};
use phera_bytecode::{
    CallResult, ConstId, Constant, Instruction as I, MethodSiteId, Parameter, PathId, Reg,
    SiteArgument, SymbolId,
};

use super::super::abi::{self, Aot2Site, ShadowFrame};
use super::super::flow::{Arg, Kind, Plan};
use super::super::guesses::{Reached, Sent, arrival, is_within, names_callee};
use super::super::resolve::{
    Arm as MethodArm, CLASSES_PER_ARM, Callee, Constructor, MethodTargets, references_of,
};
use super::ops::discarded;
use super::{
    Body, Mode, Next, Operand, Rep, Slot, State, body_name, collects, eligible, parameter,
    result_of,
};

/// An argument at the moment of the call.
#[derive(Debug, Clone, Copy)]
pub(super) enum Given {
    /// `take`: the call empties the register.
    Reg {
        reg: usize,
        take: bool,
    },
    Const(ConstId),
}

/// A body the call can go to directly.
#[derive(Debug, Clone)]
struct Direct {
    /// The classes of receiver it is for; empty when it needs no test.
    classes: Vec<ClassRef>,
    /// It is for every class with a number that is not tested before.
    others: bool,
    target: FunctionRef,
    /// What the callee gets as `this`.
    this: String,
}

/// The way through the runtime.
#[derive(Debug, Clone)]
enum Slow {
    Method {
        receiver: String,
    },
    Named {
        receiver: String,
        name: String,
    },
    Function,
    /// As a native that answers the usual arguments without a frame, and
    /// for others as `Function`.
    Tried {
        native: u32,
    },
    Body {
        this: String,
        target: FunctionRef,
    },
    Static {
        class: String,
    },
    Value {
        callee: String,
    },
    Construct {
        object: String,
    },
}

/// One call, whatever instructions it is written as.
#[derive(Debug, Clone)]
struct Call {
    arms: Vec<Direct>,
    /// Absent when the arms cover every case.
    slow: Option<Slow>,
    /// The number [`Aot2Site::callee`] gets: what `slow` needs.
    callee: u32,
    /// A register the callee reads besides the arguments.
    receiver: Option<usize>,
    args: Vec<Given>,
    dst: usize,
    result: CallResult,
    /// What the call answers with, whichever way it goes.
    answer: Slot,
    /// Registers given up once the callee is done.
    after: Vec<usize>,
    /// `new`: the object, which is the result.
    object: Option<usize>,
}

impl Body<'_> {
    // The instructions of a call written out.

    pub(super) fn call_op(&mut self, state: &mut State, index: usize, op: I) -> Next {
        if let I::CallDirect {
            function,
            args,
            count,
            dst,
            result,
            by_copy,
        } = op
        {
            let target = FunctionRef {
                unit: UnitRef(self.home as u32),
                function: function.0 + 1,
            };
            let args = window(args, count, !by_copy);
            if !self.agrees(state, target, &args) {
                return self.side_exit(state);
            }
            for &arg in &args {
                if let Given::Reg { reg, .. } = arg {
                    self.defined(state, reg);
                }
            }
            return self.known_call(state, target, "NO_THIS".to_owned(), args, dst, result);
        }
        if let I::CallNativeDirect {
            function,
            args,
            count,
            dst,
            result,
        } = op
        {
            let mut args = window(args, count, true);
            let mut repeat = self.pc();
            for bound in &self.flow.references {
                let argument = args
                    .iter_mut()
                    .find(|arg| matches!(arg, Given::Reg { reg, .. } if *reg == bound.argument));
                if bound.call == index
                    && let Some(argument) = argument
                {
                    *argument = Given::Reg {
                        reg: bound.local,
                        take: false,
                    };
                    repeat = repeat.min(self.flow.steps[bound.make].pc);
                }
            }
            if repeat != self.pc() {
                return match self.direct_references(function) {
                    Some(references) => {
                        self.reference_call(state, function, references, repeat, &args, dst, result)
                    }
                    None => self.side_exit(state),
                };
            }
            let is_reference = |arg: &Given| match *arg {
                Given::Reg { reg, .. } => self.is_reference(state, reg),
                Given::Const(_) => false,
            };
            if args.iter().any(is_reference) {
                let pc = self.pc();
                return match self.direct_references(function) {
                    Some(references) => {
                        self.reference_call(state, function, references, pc, &args, dst, result)
                    }
                    None => self.side_exit(state),
                };
            }
            let unit = self.home;
            return match self.world.callee(unit, function) {
                Callee::Native(name) => self.native_call(state, function, &name, args, dst, result),
                _ => self.side_exit(state),
            };
        }
        if let I::SendSpread { src } = op {
            // The call reads the array.
            self.defined(state, src.index());
            return Next::Continue;
        }
        let Some((plan, arg)) = self.flow.plan_of(index) else {
            return self.side_exit(state);
        };
        let plan = self.flow.plans[plan].clone();
        if !plan.plain {
            return self.side_exit(state);
        }
        let done = match (op, arg) {
            (I::Call { dst, result }, _) => return self.planned_call(state, &plan, dst, result),
            (_, Some(arg)) => self.send(state, &plan, arg),
            (_, None) => self.begin(state, &plan, op),
        };
        match done {
            Some(()) => Next::Continue,
            None => self.side_exit(state),
        }
    }

    /// The lookup PHP does before it evaluates the arguments. Left to the
    /// call itself when nothing happens in between.
    fn begin(&mut self, state: &mut State, plan: &Plan, op: I) -> Option<()> {
        match op {
            I::InitCall { function } => {
                let certain = match self.world.callee(self.home, function) {
                    Callee::Php { function, loaded } => {
                        self.sends(plan, self.taken_by(function))?;
                        loaded
                    }
                    Callee::Native(name) => self.world.native(&name).is_some(),
                    Callee::Unknown => false,
                };
                if !certain && !plan.quiet {
                    let symbol = self.symbol_id(function);
                    self.decline_if(state, &format!("!rt.can_call_function({symbol})"));
                }
            }
            I::InitMethodCall { receiver, method } => {
                self.defined(state, receiver.index());
                let name = self.unit.names.get(method.index())?;
                let targets =
                    self.world
                        .method_targets(state[receiver.index()].ty(), name, self.scope);
                let count = plan.spread.map_or(plan.args.len(), |_| 64);
                self.sends(plan, self.agreed(&targets.arms, count)?)?;
                if !targets.exhaustive && !plan.quiet {
                    let value = self.boxed(state, Operand::Reg(receiver.index())).0;
                    let name = self.name_id(method);
                    let func = self.func();
                    let unknown = match targets.known {
                        true => format!("rt.class_of({value}) == NO_CLASS && "),
                        false => String::new(),
                    };
                    self.decline_if(
                        state,
                        &format!("{unknown}!rt.can_call_method({value}, {name}, {func})"),
                    );
                }
                self.keep_receiver(state, plan, receiver);
            }
            I::InitStaticCall { class, method, .. } => {
                let found = self.static_target(class, method);
                if let Some((target, ..)) = found {
                    self.sends(plan, self.taken_by(target))?;
                }
                match found {
                    Some((.., true)) => {}
                    _ if plan.quiet => {}
                    Some(_) => self.needs_class(state, class)?,
                    None => {
                        let guard = self.can_call_static(state, class, method)?;
                        self.decline_if(state, &guard);
                    }
                }
            }
            I::DynamicMethodCall { receiver, method } => {
                self.defined(state, receiver.index());
                self.defined(state, method.index());
                if !plan.quiet {
                    let value = self.boxed(state, Operand::Reg(receiver.index())).0;
                    let name = self.boxed(state, Operand::Reg(method.index())).0;
                    let func = self.func();
                    self.decline_if(
                        state,
                        &format!("!rt.can_call_named({value}, {name}, {func})"),
                    );
                }
                self.keep_receiver(state, plan, receiver);
            }
            I::InitDynamicCall { callee } => {
                self.defined(state, callee.index());
                if !plan.quiet {
                    let value = self.boxed(state, Operand::Reg(callee.index())).0;
                    self.decline_if(state, &format!("!rt.can_call_value({value})"));
                }
                self.keep_receiver(state, plan, callee);
            }
            I::New { class } => return self.instantiate(state, plan, class),
            _ => return None,
        }
        Some(())
    }

    fn can_call_static(
        &mut self,
        state: &State,
        class: SymbolId,
        method: SymbolId,
    ) -> Option<String> {
        let class = self.class_operand(state, class)?;
        let method = self.symbol_id(method);
        Some(format!(
            "!rt.can_call_static({class}, {method}, {})",
            self.func()
        ))
    }

    /// The build knows what the call reaches, once the class is there.
    fn needs_class(&mut self, state: &State, class: SymbolId) -> Option<()> {
        let class = self.class_operand(state, class)?;
        self.decline_if(state, &format!("!rt.class_loaded({class})"));
        Some(())
    }

    /// Copies the receiver when its register changes before the call.
    fn keep_receiver(&mut self, state: &mut State, plan: &Plan, from: Reg) {
        if let Some(Arg::Slot { slot, .. }) = plan.receiver {
            self.copy(state, slot, from.index());
        }
    }

    fn instantiate(&mut self, state: &mut State, plan: &Plan, class: SymbolId) -> Option<()> {
        let Some(Arg::Slot { slot, .. }) = plan.receiver else {
            return None;
        };
        let operand = self.class_operand(state, class)?;
        let ty = self.created(class);
        let may_throw = match ty.class {
            ClassBound::Exact(class) => !self.is_plain_class(class),
            _ => true,
        };
        let call = format!("rt.instantiate({operand}, {})", self.func());
        if !may_throw {
            self.helper(state, slot, Slot::typed(ty), &call, &[], &[]);
            return Some(());
        }
        // An exception records the call stack when it is made.
        let site = self.site(state);
        let leave = self.break_decline(site);
        self.slow_calls = true;
        let temp = self.temp();
        self.line(&format!(
            "if !enter(rt, &{}, {site}, this, {}) {{ {leave} }}",
            self.static_name(),
            self.parameters()
        ));
        self.line(&format!("let {temp} = {call};"));
        self.line("rt.pop_shadow();");
        self.decline_if(state, &format!("{temp}.declined()"));
        self.set(state, slot, Slot::typed(ty), &format!("{temp}.val()"));
        Some(())
    }

    /// The type of `new class`.
    fn created(&self, class: SymbolId) -> SoundType {
        let name = &self.unit.symbols[class.index()].name;
        let found = match (self.class_word(class), self.scope) {
            (None, _) => self.world.named_class(name),
            (Some("self"), scope) => scope,
            (Some("parent"), Some(scope)) => self.world.class(scope).parent,
            (_, scope) => return self.world.this_type(scope),
        };
        match found {
            Some(class) => SoundType::exact_class(class),
            None => self.world.this_type(None),
        }
    }

    /// A class with only PHP ancestors, so no exception.
    fn is_plain_class(&self, class: ClassRef) -> bool {
        self.world.linked(class).slots.is_some()
    }

    /// The arguments a function takes by reference, a bit for each.
    fn taken_by(&self, function: FunctionRef) -> u64 {
        self.world
            .function(function)
            .map_or(0, |(_, f)| references_of(f))
    }

    /// The same for any of several methods, if they are of one mind about
    /// the first `count`.
    fn agreed(&self, arms: &[MethodArm], count: usize) -> Option<u64> {
        let sent = |bits: u64| bits & 1u64.checked_shl(count as u32).unwrap_or(0).wrapping_sub(1);
        let mut taken = arms.iter().map(|arm| sent(self.taken_by(arm.target)));
        let first = taken.next().unwrap_or(0);
        taken.all(|other| other == first).then_some(first)
    }

    /// Whether the arguments in `taken` are variables that can be references.
    fn sends(&self, plan: &Plan, taken: u64) -> Option<()> {
        if plan.spread.is_some() {
            return (taken == 0).then_some(());
        }
        let is_cell = |index: usize| {
            matches!(plan.args[index], Arg::Slot { from, take: false, .. }
                if self.cell(from.index()).is_some())
                && self.is_variable(plan, index)
        };
        let count = plan.args.len().min(64);
        (0..count)
            .all(|index| taken >> index & 1 == 0 || is_cell(index))
            .then_some(())
    }

    fn is_variable(&self, plan: &Plan, index: usize) -> bool {
        let kind = self.flow.steps[plan.sends[index]].kind;
        matches!(kind, Kind::Op(I::SendLocal { .. }))
    }

    /// Which arguments of a call under construction go by reference. Of a
    /// callee that is only found when the call is made, whatever some method
    /// of that name does: a reference can still be read, and a copy no
    /// longer be a variable.
    fn taken_in(&self, state: &State, plan: &Plan) -> u64 {
        let Kind::Op(init) = self.flow.steps[plan.init].kind else {
            return 0;
        };
        let unknown = |name: &str| match plan.quiet && plan.spread.is_none() {
            true => self.world.references_named(&name.to_ascii_lowercase()),
            false => 0,
        };
        match init {
            I::InitCall { function } => match self.world.callee(self.home, function) {
                Callee::Php { function, .. } => self.taken_by(function),
                _ => self.references(plan).into(),
            },
            I::InitMethodCall { receiver, method } => {
                let slot = match plan.receiver {
                    Some(Arg::Slot { slot, .. }) => slot,
                    _ => receiver.index(),
                };
                let Some(name) = self.unit.names.get(method.index()) else {
                    return 0;
                };
                let targets = self
                    .world
                    .method_targets(state[slot].ty(), name, self.scope);
                match targets.arms.as_slice() {
                    [] if !targets.exhaustive => unknown(name),
                    arms => self.agreed(arms, plan.args.len()).unwrap_or(0),
                }
            }
            I::InitStaticCall { class, method, .. } => match self.static_target(class, method) {
                Some((target, ..)) => self.taken_by(target),
                None => unknown(&self.unit.symbols[method.index()].name),
            },
            I::New { class } => match self.created(class).class {
                ClassBound::Exact(class) => match self.world.constructor(class, self.scope) {
                    Constructor::Body(target) => self.taken_by(target),
                    _ => 0,
                },
                _ => 0,
            },
            _ => 0,
        }
    }

    /// Whether the arguments are references exactly where `target` takes
    /// them.
    fn agrees(&self, state: &State, target: FunctionRef, args: &[Given]) -> bool {
        let taken = self.taken_by(target);
        args.iter().enumerate().all(|(index, arg)| {
            let is_reference = match *arg {
                Given::Reg { reg, .. } => self.is_reference(state, reg),
                Given::Const(_) => false,
            };
            is_reference == (index < 64 && taken >> index & 1 != 0)
        })
    }

    /// Evaluates an argument that does not simply wait in its register.
    fn send(&mut self, state: &mut State, plan: &Plan, arg: usize) -> Option<()> {
        let natively = self.references(plan) >> arg.min(31) & 1 != 0;
        let by_reference = natively || self.taken_in(state, plan) >> arg.min(63) & 1 != 0;
        match plan.args[arg] {
            Arg::Slot {
                slot,
                from,
                take: false,
            } if self.is_variable(plan, arg) && self.cell(from.index()).is_some() => {
                let from = from.index();
                if by_reference {
                    let cell = self.bind(state, from)?;
                    let text = format!("own(rt, r{cell})");
                    self.set(state, slot, super::cells::REFERENCE, &text);
                } else {
                    self.look(state, from);
                    self.defined(state, from);
                    self.copy(state, slot, from);
                }
            }
            // Something that is no variable, for whoever may want one.
            Arg::Const(_) if !natively => {}
            Arg::Reg { reg, take: false } if natively => {
                // A trace would read a parameter while it is replaced.
                let local = matches!(
                    self.flow.steps[plan.sends[arg]].kind,
                    Kind::Op(I::SendLocal { .. })
                );
                if !local || reg < self.f.parameters.len() {
                    return None;
                }
            }
            _ if natively => return None,
            Arg::Const(_) => return None,
            Arg::Reg { reg, .. } => self.defined(state, reg),
            Arg::Slot { slot, from, take } => {
                self.defined(state, from.index());
                if take {
                    let value = state[from.index()];
                    let text = self.bare(state, from.index());
                    state[from.index()] = Slot::EMPTY;
                    self.set(state, slot, value, &text);
                } else {
                    self.copy(state, slot, from.index());
                }
            }
            Arg::Path { slot, path } => return self.send_path(state, slot, path),
        }
        Some(())
    }

    fn send_path(&mut self, state: &mut State, slot: usize, path: PathId) -> Option<()> {
        self.fetch(state, slot, path, phera_bytecode::FetchMode::Read)
    }

    /// Which arguments of a native call are bound by reference.
    fn references(&self, plan: &Plan) -> u32 {
        let Kind::Op(I::InitCall { function }) = self.flow.steps[plan.init].kind else {
            return 0;
        };
        match self.world.callee(self.home, function) {
            Callee::Native(name) => self
                .world
                .native(&name)
                .map_or(0, |id| self.config.natives[id as usize].references),
            _ => 0,
        }
    }

    fn planned_call(
        &mut self,
        state: &mut State,
        plan: &Plan,
        dst: Reg,
        result: CallResult,
    ) -> Next {
        let args: Vec<Given> = plan
            .args
            .iter()
            .map(|arg| match *arg {
                Arg::Reg { reg, take } => Given::Reg { reg, take },
                // The slot's reference is the call's.
                Arg::Slot { slot, .. } | Arg::Path { slot, .. } => Given::Reg {
                    reg: slot,
                    take: true,
                },
                Arg::Const(id) => Given::Const(id),
            })
            .collect();
        let held = match plan.receiver {
            Some(Arg::Slot { slot, .. }) => Some(slot),
            _ => None,
        };
        let Kind::Op(init) = self.flow.steps[plan.init].kind else {
            return self.side_exit(state);
        };
        self.calling = names_callee(self.f, self.flow.steps[plan.init].pc);
        if let Some(spread) = plan.spread {
            return self.spread_call(state, (init, spread, held), args, dst, result);
        }
        match init {
            I::DynamicMethodCall { receiver, method } => {
                let slot = held.unwrap_or(receiver.index());
                let receiver = self.boxed(state, Operand::Reg(slot)).0;
                let name = self.boxed(state, Operand::Reg(method.index())).0;
                self.perform(
                    state,
                    Call {
                        arms: Vec::new(),
                        slow: Some(Slow::Named { receiver, name }),
                        callee: 0,
                        receiver: Some(slot),
                        args,
                        dst: dst.index(),
                        result,
                        answer: Slot::VALUE,
                        after: held.into_iter().collect(),
                        object: None,
                    },
                )
            }
            I::InitCall { function } => {
                let unit = self.home;
                match self.world.callee(unit, function) {
                    Callee::Php {
                        function: target,
                        loaded,
                    } => {
                        if !loaded && plan.quiet {
                            let symbol = self.symbol_id(function);
                            self.decline_if(state, &format!("!rt.can_call_function({symbol})"));
                        }
                        self.known_call(state, target, "NO_THIS".to_owned(), args, dst, result)
                    }
                    Callee::Native(name) => {
                        self.native_call(state, function, &name, args, dst, result)
                    }
                    Callee::Unknown => self.symbol_call(state, function, args, dst, result),
                }
            }
            I::InitMethodCall { receiver, method } => {
                let receiver = held.unwrap_or(receiver.index());
                let after = held.into_iter().collect();
                self.method(state, Some(receiver), method, args, dst, result, after)
            }
            I::InitStaticCall { class, method, .. } => {
                self.static_call(state, plan.quiet, class, method, args, dst, result)
            }
            I::InitDynamicCall { callee } => {
                let slot = held.unwrap_or(callee.index());
                let callee = self.boxed(state, Operand::Reg(slot)).0;
                let refused = format!("{callee}.is_object() && !rt.can_call_value({callee})");
                let call = Call {
                    arms: Vec::new(),
                    slow: Some(Slow::Value { callee }),
                    callee: 0,
                    receiver: Some(slot),
                    args,
                    dst: dst.index(),
                    result,
                    answer: Slot::VALUE,
                    after: held.into_iter().collect(),
                    object: None,
                };
                // `function (&$stack)` binds the variable itself.
                let sends = |&send: &usize| {
                    matches!(self.flow.steps[send].kind, Kind::Op(I::SendLocal { .. }))
                };
                if held.is_none()
                    && plan.sends.iter().any(sends)
                    && let Some(next) = self.call_or_bridge(state, plan, &refused, |body, state| {
                        body.perform(state, call.clone())
                    })
                {
                    return next;
                }
                self.perform(state, call)
            }
            I::New { class } => match held {
                Some(object) => self.construct(state, class, object, args, dst, result),
                None => self.side_exit(state),
            },
            _ => self.side_exit(state),
        }
    }

    /// A call whose last arguments are the elements of an array:
    /// `$this->$method(...$parameters)`.
    fn spread_call(
        &mut self,
        state: &mut State,
        (init, spread, held): (I, usize, Option<usize>),
        args: Vec<Given>,
        dst: Reg,
        result: CallResult,
    ) -> Next {
        let Kind::Op(I::SendSpread { src }) = self.flow.steps[spread].kind else {
            return self.side_exit(state);
        };
        let value = |body: &mut Self, reg: Reg| {
            let slot = held.unwrap_or(reg.index());
            body.boxed(state, Operand::Reg(slot)).0
        };
        let (slow, callee) = match init {
            I::InitCall { function } => (Slow::Function, self.symbol_id(function)),
            I::InitMethodCall { receiver, method } => {
                let receiver = value(self, receiver);
                (Slow::Method { receiver }, self.name_id(method))
            }
            I::DynamicMethodCall { receiver, method } => {
                let receiver = value(self, receiver);
                let name = self.boxed(state, Operand::Reg(method.index())).0;
                (Slow::Named { receiver, name }, 0)
            }
            I::InitDynamicCall { callee } => {
                let callee = value(self, callee);
                (Slow::Value { callee }, 0)
            }
            I::InitStaticCall { class, method, .. } => {
                let Some(class) = self.class_operand(state, class) else {
                    return self.side_exit(state);
                };
                (Slow::Static { class }, self.symbol_id(method))
            }
            _ => return self.side_exit(state),
        };
        // What declines is done again from the send of the array on.
        let call = std::mem::replace(&mut self.at, spread);
        let refused = self.site(state);
        self.at = call;
        let (list, count) = (self.temp(), self.temp());
        let first = args.len();
        let (texts, take, boxes) = self.boxed_args(state, &args);
        let source = self.boxed(state, Operand::Reg(src.index())).0;
        self.line(&format!(
            "let mut {list} = [Aot2Val::UNDEF; {}];",
            super::bridge::SPREAD
        ));
        self.line(&format!(
            "let Some({count}) = rt.spread({source}, &mut {list}, {first}) else {{"
        ));
        self.depth += 1;
        self.drop_boxes(&boxes);
        let leave = self.break_decline(refused);
        self.line(&leave);
        self.depth -= 1;
        self.line("};");
        for (index, text) in texts.iter().enumerate() {
            self.line(&format!("{list}[{index}] = {text};"));
        }
        let pc = self.pc();
        let moved = take | 0xFFFF & (u32::MAX << first);
        let taken = taken(&args);
        let flags = self.handled(pc);
        let site = self.site_at(state, pc, callee, flags, moved, &taken);
        let (name, extra) = slow_text(&slow);
        self.slow_calls = true;
        let exit = self.temp();
        self.line(&format!(
            "let {exit} = {name}(rt, &{}, {site}, this, {extra}&{list}[..{count}], {});",
            self.static_name(),
            self.parameters()
        ));
        self.drop_boxes(&boxes);
        self.line(&format!("if {exit} == Aot2Exit::DECLINED {{"));
        self.depth += 1;
        self.line(&format!("drop_spread(rt, &{list}[{first}..{count}]);"));
        let leave = self.break_decline(refused);
        self.line(&leave);
        self.depth -= 1;
        self.line("}");
        let mut after = state.clone();
        take_args(&mut after, &args);
        let value = self.result(&after, (site, site), &exit, None);
        *state = after;
        let held: Vec<usize> = held.into_iter().collect();
        self.finish_boxed(
            state,
            Slot::VALUE,
            &value,
            dst.index(),
            discarded(result),
            &held,
        )
    }

    // What is called.

    pub(super) fn method_call(
        &mut self,
        state: &mut State,
        site: MethodSiteId,
        dst: Reg,
        result: CallResult,
    ) -> Next {
        self.calling = names_callee(self.f, self.pc());
        let site = self.f.method_sites[site.index()];
        let ty = match site.this {
            true => self.world.this_type(self.scope),
            false => state[site.receiver.index()].ty(),
        };
        let sent = &self.f.site_arguments[site.argument_range()];
        let Some(taken) = self.taken_by_method(ty, site.method, sent.len()) else {
            return self.side_exit(state);
        };
        let mut args = Vec::new();
        for (index, argument) in sent.iter().enumerate() {
            let mut reg = argument.register().index();
            if matches!(argument, SiteArgument::Local(_)) && taken >> index.min(63) & 1 != 0 {
                match self.bind(state, reg) {
                    Some(cell) => reg = cell,
                    None => return self.side_exit(state),
                }
            } else {
                self.look(state, reg);
                self.defined(state, reg);
            }
            args.push(Given::Reg { reg, take: false });
        }
        let receiver = if site.this {
            if self.is_static || self.scope.is_none() {
                return self.side_exit(state);
            }
            None
        } else {
            self.defined(state, site.receiver.index());
            Some(site.receiver.index())
        };
        let after = match receiver {
            Some(slot) if site.receiver_taken => vec![slot],
            _ => Vec::new(),
        };
        self.method(state, receiver, site.method, args, dst, result, after)
    }

    /// What a method call that is one instruction sends by reference.
    fn taken_by_method(
        &self,
        ty: SoundType,
        method: phera_bytecode::NameId,
        count: usize,
    ) -> Option<u64> {
        let name = self.unit.names.get(method.index())?;
        let targets = self.world.method_targets(ty, name, self.scope);
        match targets.arms.as_slice() {
            [] if !targets.exhaustive => {
                Some(self.world.references_named(&name.to_ascii_lowercase()))
            }
            arms => self.agreed(arms, count),
        }
    }

    /// `$receiver->method(...)`; no receiver means `$this`.
    #[allow(clippy::too_many_arguments)]
    fn method(
        &mut self,
        state: &mut State,
        receiver: Option<usize>,
        method: phera_bytecode::NameId,
        args: Vec<Given>,
        dst: Reg,
        result: CallResult,
        after: Vec<usize>,
    ) -> Next {
        let Some(name) = self.unit.names.get(method.index()) else {
            return self.side_exit(state);
        };
        let ty = match receiver {
            Some(slot) if state[slot].rep() != Rep::Boxed => return self.side_exit(state),
            Some(slot) => state[slot].ty(),
            None => self.world.this_type(self.scope),
        };
        let MethodTargets {
            mut arms,
            mut exhaustive,
            mut known,
        } = self.world.method_targets(ty, name, self.scope);
        if !arms.iter().all(|arm| self.agrees(state, arm.target, &args)) {
            return self.side_exit(state);
        }
        let this = match receiver {
            Some(slot) => format!("{}.handle()", self.bare(state, slot)),
            None => "this".to_owned(),
        };
        if let ([arm], true) = (arms.as_slice(), exhaustive) {
            let target = arm.target;
            let answer = self.answer_of(target);
            self.note(state, Reached::Function(target), &args);
            let direct = self.fits(state, target, &args);
            let call = Call {
                arms: if direct {
                    vec![Direct {
                        classes: Vec::new(),
                        others: false,
                        target,
                        this: this.clone(),
                    }]
                } else {
                    Vec::new()
                },
                slow: (!direct).then_some(Slow::Body { this, target }),
                callee: self.body_id(target),
                receiver,
                args,
                dst: dst.index(),
                result,
                answer,
                after,
                object: None,
            };
            return self.perform(state, call);
        }
        for arm in &arms {
            self.note(state, Reached::Function(arm.target), &args);
        }
        if !known {
            let method = Reached::Method(name.to_ascii_lowercase().into());
            self.note(state, method, &args);
        }
        let before = arms.len();
        arms.retain(|arm| self.fits(state, arm.target, &args));
        known &= arms.len() == before;
        exhaustive &= known;
        if !known {
            arms.retain(|arm| arm.classes.len() <= CLASSES_PER_ARM);
        }
        let others = arms.len().wrapping_sub(1);
        let value = match receiver {
            Some(slot) => self.bare(state, slot),
            None => {
                let temp = self.temp();
                self.line(&format!("let {temp} = rt.this_value(this);"));
                temp
            }
        };
        let answer = if exhaustive {
            arms.iter()
                .map(|arm| self.answer_of(arm.target))
                .reduce(|a, b| a.join(b, true, self.world))
                .unwrap_or(Slot::VALUE)
        } else {
            let promised = self.world.promised(ty, name, self.scope);
            promised.map_or(Slot::VALUE, Slot::typed)
        };
        let call = Call {
            arms: arms
                .into_iter()
                .enumerate()
                .map(|(index, arm)| Direct {
                    classes: arm.classes,
                    others: known && index == others,
                    target: arm.target,
                    this: this.clone(),
                })
                .collect(),
            slow: (!exhaustive).then(|| Slow::Method {
                receiver: value.clone(),
            }),
            callee: self.name_id(method),
            receiver,
            args,
            dst: dst.index(),
            result,
            answer,
            after,
            object: None,
        };
        self.perform(state, call)
    }

    /// What [`Slow::Body`] calls `target` by.
    fn body_id(&self, target: FunctionRef) -> u32 {
        let is_static = match self.world.is_static(target) {
            true => Aot2Site::STATIC_CALLEE,
            false => 0,
        };
        self.world.layout.function_id(target) | is_static
    }

    /// A PHP function that is certain to be the one called.
    fn known_call(
        &mut self,
        state: &mut State,
        target: FunctionRef,
        this: String,
        args: Vec<Given>,
        dst: Reg,
        result: CallResult,
    ) -> Next {
        if !self.agrees(state, target, &args) {
            return self.side_exit(state);
        }
        self.note(state, Reached::Function(target), &args);
        let direct = self.fits(state, target, &args);
        let call = Call {
            slow: (!direct).then(|| Slow::Body {
                this: this.clone(),
                target,
            }),
            arms: if direct {
                vec![Direct {
                    classes: Vec::new(),
                    others: false,
                    target,
                    this,
                }]
            } else {
                Vec::new()
            },
            callee: self.body_id(target),
            receiver: None,
            args,
            dst: dst.index(),
            result,
            answer: self.answer_of(target),
            after: Vec::new(),
            object: None,
        };
        self.perform(state, call)
    }

    fn symbol_call(
        &mut self,
        state: &mut State,
        function: SymbolId,
        args: Vec<Given>,
        dst: Reg,
        result: CallResult,
    ) -> Next {
        let call = self.symbol(function, args, dst, result);
        self.perform(state, call)
    }

    /// A call of whatever the function's name stands for when it runs.
    fn symbol(&self, function: SymbolId, args: Vec<Given>, dst: Reg, result: CallResult) -> Call {
        Call {
            arms: Vec::new(),
            slow: Some(Slow::Function),
            callee: self.symbol_id(function),
            receiver: None,
            args,
            dst: dst.index(),
            result,
            answer: Slot::VALUE,
            after: Vec::new(),
            object: None,
        }
    }

    /// The method `class::method()` runs, its `this`, and whether the class
    /// is certain to be loaded.
    fn static_target(
        &self,
        class: SymbolId,
        method: SymbolId,
    ) -> Option<(FunctionRef, Option<ClassRef>, bool)> {
        let name = &self.unit.symbols.get(method.index())?.name;
        let word = self.class_word(class);
        if word == Some("static") {
            // The called class of a body has a number: the build knew it.
            let target = self.world.late_static_target(name, self.scope?)?;
            return Some((target, None, true));
        }
        let found = match word {
            Some("self") => self.scope?,
            Some("parent") => self.world.class(self.scope?).parent?,
            Some(_) => return None,
            None => {
                let symbol = self.unit.symbols.get(class.index())?;
                self.world.named_class(&symbol.name)?
            }
        };
        let loaded = word.is_some()
            || self
                .scope
                .is_some_and(|scope| self.world.derives(scope, found));
        let name = name.to_ascii_lowercase();
        let (target, _) = self.world.method(found, &name, self.scope)?;
        if self.world.is_static(target) {
            // An explicit name is the called class; `self` and `parent`
            // forward the one that was called.
            let called = word.is_none().then_some(found);
            Some((target, called, loaded))
        } else if word.is_some() && !self.is_static {
            Some((target, None, loaded))
        } else {
            None
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn static_call(
        &mut self,
        state: &mut State,
        quiet: bool,
        class: SymbolId,
        method: SymbolId,
        args: Vec<Given>,
        dst: Reg,
        result: CallResult,
    ) -> Next {
        let Some((target, called, loaded)) = self.static_target(class, method) else {
            let Some(class) = self.class_operand(state, class) else {
                return self.side_exit(state);
            };
            let call = Call {
                arms: Vec::new(),
                slow: Some(Slow::Static { class }),
                callee: self.symbol_id(method),
                receiver: None,
                args,
                dst: dst.index(),
                result,
                answer: Slot::VALUE,
                after: Vec::new(),
                object: None,
            };
            return self.perform(state, call);
        };
        if !loaded && quiet && self.needs_class(state, class).is_none() {
            return self.side_exit(state);
        }
        let this = match called {
            Some(class) => class.0.to_string(),
            None if self.world.is_static(target) && !self.is_static => {
                match self.called_class(state) {
                    Some(class) => class.replace("DENSE_CLASS | ", ""),
                    None => return self.side_exit(state),
                }
            }
            None => "this".to_owned(),
        };
        self.known_call(state, target, this, args, dst, result)
    }

    fn construct(
        &mut self,
        state: &mut State,
        class: SymbolId,
        object: usize,
        args: Vec<Given>,
        dst: Reg,
        result: CallResult,
    ) -> Next {
        let constructor = match self.created(class).class {
            ClassBound::Exact(class) => self.world.constructor(class, self.scope),
            _ => Constructor::Unknown,
        };
        if let Constructor::Body(target) = constructor {
            if !self.agrees(state, target, &args) {
                return self.side_exit(state);
            }
            self.note(state, Reached::Function(target), &args);
        }
        let mut arms = Vec::new();
        match constructor {
            Constructor::None if args.is_empty() => {
                let value = state[object];
                let text = self.bare(state, object);
                state[object] = Slot::EMPTY;
                return self.finish(state, value, &text, dst.index(), discarded(result), &[]);
            }
            Constructor::Body(target)
                if self.fits(state, target, &args) && self.returns_nothing(target) =>
            {
                arms.push(Direct {
                    classes: Vec::new(),
                    others: false,
                    target,
                    this: format!("{}.handle()", self.bare(state, object)),
                });
            }
            _ => {}
        }
        let slow = arms.is_empty().then(|| Slow::Construct {
            object: self.bare(state, object),
        });
        let call = Call {
            arms,
            slow,
            callee: 0,
            receiver: None,
            args,
            dst: dst.index(),
            result,
            answer: Slot::NULL,
            after: Vec::new(),
            object: Some(object),
        };
        self.perform(state, call)
    }

    fn returns_nothing(&self, target: FunctionRef) -> bool {
        self.world.function(target).is_some_and(|(_, f)| {
            !f.instructions
                .iter()
                .any(|op| matches!(op, I::Return { .. }))
        })
    }

    // Natives.

    /// The program-wide number of a native a word operation names.
    pub(super) fn word_native(&self, native: u32) -> Option<u32> {
        let unit = &self.world.program.units[self.home];
        let symbol = *unit.words.natives.get(native as usize)?;
        let symbol = self.unit.symbols.get(symbol.index())?;
        let name = symbol.fallback.as_ref().unwrap_or(&symbol.name);
        self.world.native(&name.to_ascii_lowercase())
    }

    fn native_call(
        &mut self,
        state: &mut State,
        function: SymbolId,
        name: &str,
        args: Vec<Given>,
        dst: Reg,
        result: CallResult,
    ) -> Next {
        let Some(id) = self.world.native(name) else {
            return self.symbol_call(state, function, args, dst, result);
        };
        let native = &self.config.natives[id as usize];
        // `preg_replace($pattern, $text, $subject)`: what is left out binds
        // nothing. The last bit stands for every parameter from there on.
        let sent = u32::MAX
            .checked_shr(32 - args.len().min(32) as u32)
            .unwrap_or(0);
        let references = native.references & sent;
        if references != 0 {
            let pc = self.pc();
            return self.reference_call(state, function, references, pc, &args, dst, result);
        }
        let tried = native.frameless && args.len() <= native.accepts.len();
        // Without a way back, it is better to leave than not to be inlined.
        if tried && (self.mode == Mode::Leaf || self.is_accepted(state, id, &args)) {
            return self.frameless(state, id, &args, dst.index(), discarded(result));
        }
        self.line(match tried {
            true => super::super::worth::TRIED,
            false => super::super::worth::NATIVE,
        });
        self.perform(
            state,
            Call {
                slow: Some(match tried {
                    true => Slow::Tried { native: id },
                    false => Slow::Function,
                }),
                answer: self.native_answer(id),
                ..self.symbol(function, args, dst, result)
            },
        )
    }

    /// Whether a frameless native answers for arguments of these types.
    fn is_accepted(&self, state: &State, id: u32, args: &[Given]) -> bool {
        let accepts = &self.config.natives[id as usize].accepts;
        args.iter().zip(accepts).all(|(arg, accepted)| match *arg {
            Given::Reg { reg, .. } => {
                self.bound(state, reg).is_none() && accepted.contains(state[reg].mask)
            }
            Given::Const(id) => {
                let constant = self.unit.constants.get(id.index());
                constant.is_some_and(|constant| accepted.contains(constant_mask(constant)))
            }
        })
    }

    /// Lend the inputs of a straight-line native argument window. Nothing
    /// between the reads and the call can change a source or observe the
    /// copies. A refusal resumes at the first read, before any copies exist.
    pub(super) fn borrowed_window(
        &mut self,
        state: &mut State,
        start: usize,
    ) -> Option<(usize, Next)> {
        let steps = &self.flow.steps;
        let Kind::Op(I::Move { dst: first, .. } | I::LoadConst { dst: first, .. }) =
            steps[start].kind
        else {
            return None;
        };
        let base = first.index();
        if !self.is_temp(base) {
            return None;
        }
        let mut call = start;
        let (native, dst, result) = loop {
            let step = steps.get(call)?;
            let offset = call - start;
            match step.kind {
                Kind::Frameless {
                    native,
                    args,
                    count,
                    dst,
                    result,
                } if args == first && usize::from(count) == offset => break (native, dst, result),
                Kind::Op(
                    I::Move { dst, .. } | I::LoadInt { dst, .. } | I::LoadConst { dst, .. },
                ) if offset < 3
                    && dst.index() == base + offset
                    && !state.get(dst.index())?.holds() => {}
                Kind::Op(I::MakeReference { .. }) if (1..=3).contains(&offset) => {
                    return self.borrow_output(state, start, call, first);
                }
                _ => return None,
            }
            if step.next != call + 1 || self.flow.is_start(step.next) {
                return None;
            }
            call = step.next;
        };
        let id = self.word_native(native)?;
        let accepts = &self.config.natives[id as usize].accepts;
        for (step, accepted) in steps[start..call].iter().zip(accepts) {
            let mask = match step.kind {
                _ if self.mode == Mode::Leaf => continue,
                Kind::Op(I::Move { src, .. }) => state.get(src.index())?.mask,
                Kind::Op(I::LoadConst { constant, .. }) => {
                    constant_mask(self.unit.constants.get(constant.index())?)
                }
                _ => SoundMask::INT,
            };
            if !accepted.contains(mask) {
                return None;
            }
        }
        let window = base..base + (call - start);
        for step in &steps[start..call] {
            if let Kind::Op(I::Move { src, .. }) = step.kind
                && (window.contains(&src.index())
                    || state.get(src.index())?.rep() == Rep::Empty
                    || state[src.index()].may_be(SoundMask::UNDEF))
            {
                return None;
            }
        }
        if call == start + 1
            && let Kind::Op(I::Move { src, .. }) = steps[start].kind
            && let Some((value, text)) = self.scalar_native(state, id, src.index())
        {
            self.at = call;
            state[window].fill(Slot::EMPTY);
            let next = self.finish(state, value, &text, dst.index(), discarded(result), &[]);
            return Some((call, next));
        }
        for index in start..call {
            if let Kind::Op(I::Move { src, .. }) = self.flow.steps[index].kind {
                self.load_text(state, src.index());
            }
        }
        let mut texts = [const { String::new() }; 3];
        let mut boxes = [const { None }; 3];
        for index in start..call {
            let (text, made) = match self.flow.steps[index].kind {
                Kind::Op(I::Move { src, .. }) => self.boxed(state, Operand::Reg(src.index())),
                Kind::Op(I::LoadInt { value, .. }) => self.boxed(state, Operand::Int(value)),
                Kind::Op(I::LoadConst { constant, .. }) => {
                    let (slot, text) = self.constant(constant);
                    self.constant_box(slot, text)
                }
                _ => unreachable!(),
            };
            texts[index - start] = text;
            boxes[index - start] = made;
        }
        let count = call - start;
        let answer = self.emit_frameless(state, id, &texts[..count], 0, &boxes[..count]);
        // After success a destructor on the old destination resumes at
        // the call with its result ready, exactly as with a copied window.
        self.at = call;
        state[window].fill(Slot::EMPTY);
        self.finish_frameless(state, id, &answer, dst.index(), discarded(result));
        Some((call, Next::Continue))
    }

    /// The last operand binds a local for output. Earlier moves and
    /// constant loads only populate an otherwise unused argument window.
    /// Keep the inputs in their original slots until the native returns.
    fn borrow_output(
        &mut self,
        state: &mut State,
        start: usize,
        make: usize,
        first: Reg,
    ) -> Option<(usize, Next)> {
        let steps = &self.flow.steps;
        let call = make + 1;
        let Kind::Op(I::CallNativeDirect {
            function,
            args,
            count,
            dst,
            result,
        }) = steps.get(call)?.kind
        else {
            return None;
        };
        let inputs = make - start;
        let window = first.index()..first.index() + inputs + 1;
        if args != first
            || usize::from(count) != inputs + 1
            || steps[start].pc >= steps[call].pc
            || steps[make].next != call
            || self.flow.is_start(call)
            || window.contains(&dst.index())
            || state.get(dst.index())?.holds()
            || state.get(window.end - 1)?.holds()
        {
            return None;
        }
        let bound = self
            .flow
            .references
            .iter()
            .find(|r| r.make == make && r.call == call)?;
        let local = bound.local;
        let references = self.direct_references(function)?;
        if references != 1 << inputs
            || bound.argument != window.end - 1
            || local < self.f.parameters.len()
            || local == dst.index()
            || window.contains(&local)
        {
            return None;
        }

        // There are at most three inputs. Keep the output separate from
        // every source, including when a source is also used after the call.
        let mut given = [Given::Reg {
            reg: local,
            take: false,
        }; 4];
        for (arg, step) in given.iter_mut().zip(&steps[start..make]) {
            *arg = match step.kind {
                Kind::Op(I::LoadConst { constant, .. }) => Given::Const(constant),
                Kind::Op(I::Move { src, .. })
                    if !window.contains(&src.index())
                        && src != dst
                        && src.index() != local
                        && state.get(src.index())?.rep() != Rep::Empty
                        && !state[src.index()].may_be(SoundMask::UNDEF) =>
                {
                    Given::Reg {
                        reg: src.index(),
                        take: false,
                    }
                }
                _ => return None,
            };
        }
        // Only a refusal can replay the reads. Exceptions, suspensions and
        // completed calls must publish the real call PC and write back once.
        let repeat = steps[start].pc;
        self.at = call;
        state[window].fill(Slot::EMPTY);
        let done = self.reference_call(
            state,
            function,
            references,
            repeat,
            &given[..=inputs],
            dst,
            result,
        );
        Some((call, done))
    }

    pub(super) fn frameless_step(
        &mut self,
        state: &mut State,
        native: u32,
        first: Reg,
        count: u16,
        dst: Reg,
        result: CallResult,
    ) -> Next {
        let Some(id) = self.word_native(native) else {
            return self.side_exit(state);
        };
        let args = window(first, count, true);
        // The call itself stands behind the guard of its name.
        let pc = self.pc();
        let call = self.behind_guards(pc);
        if self.mode == Mode::Body
            && self.fallback.is_none()
            && !self.is_accepted(state, id, &args)
            && let I::CallNativeDirect { function, .. } = self.f.instructions[call]
        {
            let name = self.config.natives[id as usize].name.clone();
            self.guards = call as u32 - pc;
            let next = self.native_call(state, function, &name, args, dst, result);
            self.guards = 0;
            return next;
        }
        self.frameless(state, id, &args, dst.index(), discarded(result))
    }

    /// Avoid boxing a known number just to unpack it again in the
    /// resolved native. On overflow leave before consuming the argument,
    /// since abs(PHP_INT_MIN) produces a float.
    fn scalar_native(&mut self, state: &State, id: u32, reg: usize) -> Option<(Slot, String)> {
        let name = self.config.natives[id as usize].name.as_str();
        let input = self.bare(state, reg);
        if state[reg].byte && state[reg].mask == SoundMask::STRING {
            if name == "ord" {
                return Some((Slot::INT, format!("byte_of({input})")));
            }
            let class = abi::byte_class(name)?;
            return Some((Slot::BOOL, format!("byte_in({input}, {class:#x})")));
        }
        if name != "abs" {
            return None;
        }
        let result = self.temp();
        let value = match state[reg].rep() {
            Rep::Int => {
                self.line(&format!(
                    "let Some({result}) = {input}.checked_abs() else {{"
                ));
                self.nested_decline(state);
                self.line("};");
                Slot::INT
            }
            Rep::Float => {
                self.line(&format!("let {result} = {input}.abs();"));
                Slot::FLOAT
            }
            _ => return None,
        };
        Some((value, result))
    }

    fn frameless(
        &mut self,
        state: &mut State,
        id: u32,
        args: &[Given],
        dst: usize,
        discard: bool,
    ) -> Next {
        self.release_early(state, dst, args, &[]);
        if let [Given::Reg { reg, .. }] = args
            && let Some((value, result)) = self.scalar_native(state, id, *reg)
        {
            take_args(state, args);
            return self.finish(state, value, &result, dst, discard, &[]);
        }
        let (texts, take, boxes) = self.boxed_args(state, args);
        let answer = self.emit_frameless(state, id, &texts, take, &boxes);
        take_args(state, args);
        self.finish_frameless(state, id, &answer, dst, discard)
    }

    fn emit_frameless(
        &mut self,
        state: &State,
        id: u32,
        texts: &[String],
        take: u32,
        boxes: &[Option<String>],
    ) -> String {
        let temp = self.temp();
        let list: String = texts.iter().map(|text| format!(", {text}")).collect();
        let take = if texts.is_empty() {
            String::new()
        } else {
            format!(", {take}")
        };
        let call = format!("rt.call_frameless_{}({id}{list}{take})", texts.len());
        if let [arg] = texts
            && self.config.natives[id as usize].name == "abs"
        {
            // Inline numbers own no cell. The runtime still receives the
            // original take mask for every other representation.
            let input = self.temp();
            self.line(&format!("let {input} = {arg};"));
            self.line(&format!(
                "let {temp} = if {input}.is_int48() {{ Aot2Res::new(box_int(rt, {input}.small_int().abs())) }} else {{ rt.call_frameless_1({id}, {input}{take}) }};"
            ));
        } else {
            self.line(&format!("let {temp} = {call};"));
        }
        self.drop_boxes(boxes);
        self.decline_if(state, &format!("{temp}.declined()"));
        temp
    }

    fn finish_frameless(
        &mut self,
        state: &mut State,
        id: u32,
        temp: &str,
        dst: usize,
        discard: bool,
    ) -> Next {
        let value = self.native_answer(id);
        self.line(&format!("let {temp} = {temp}.val();"));
        self.finish_boxed(state, value, temp, dst, discard, &[])
    }

    pub(super) fn native_answer(&self, id: u32) -> Slot {
        match self.config.natives[id as usize].returns {
            SoundMask::NONE => Slot::VALUE,
            mask => Slot::of(mask),
        }
    }

    fn direct_references(&self, function: SymbolId) -> Option<u32> {
        match self.world.callee(self.home, function) {
            Callee::Native(name) => {
                let id = self.world.native(&name)?;
                Some(self.config.natives[id as usize].references)
            }
            _ => None,
        }
    }

    /// `preg_match($pattern, $text, $matches)`: the local is moved into the
    /// call and its new value moved back, whatever the call does. A refused
    /// call is repeated from `repeat`.
    #[allow(clippy::too_many_arguments)]
    fn reference_call(
        &mut self,
        state: &mut State,
        function: SymbolId,
        references: u32,
        repeat: u32,
        args: &[Given],
        dst: Reg,
        result: CallResult,
    ) -> Next {
        let is_reference = |index: usize| references >> index.min(31) & 1 != 0;
        // The same variable twice, or once by value as well: the order of
        // reads and writes matters, so PHP's own sequence runs.
        let mut bound = Vec::new();
        for (index, arg) in args.iter().enumerate() {
            let &Given::Reg { reg, .. } = arg else {
                if is_reference(index) {
                    return self.side_exit(state);
                }
                continue;
            };
            let twice = args.iter().enumerate().any(|(other, arg)| {
                other != index && matches!(arg, Given::Reg { reg: at, .. } if *at == reg)
            });
            if is_reference(index) && self.is_reference(state, reg) {
                // It has a value of its own for the time of the call.
                if reg == dst.index() || twice {
                    return self.side_exit(state);
                }
            } else if self.is_reference(state, reg) {
                return self.side_exit(state);
            } else if is_reference(index) {
                // A trace would read a parameter while it is replaced.
                if twice || reg == dst.index() || reg < self.f.parameters.len() {
                    return self.side_exit(state);
                }
                bound.push((index, reg));
            }
        }
        for arg in args {
            if let Given::Reg { reg, .. } = *arg {
                self.load_text(state, reg);
            }
        }
        self.release_early(state, dst.index(), args, &[]);
        for &(_, reg) in &bound {
            let text = self.owned_copy(state, reg);
            let any = Slot::of(SoundMask(super::VALUE.0 | SoundMask::UNDEF.0));
            if state[reg].rep() != Rep::Boxed || state[reg] == Slot::UNDEF {
                self.set(state, reg, any, &text);
            }
            state[reg] = any;
        }
        let (texts, take, boxes) = self.boxed_args(state, args);
        let pc = self.pc();
        let taken = taken(args);
        let flags = self.handled(pc);
        let callee = self.symbol_id(function);
        let site = self.site_at(state, pc, callee, flags, take, &taken);
        let refused = if repeat == pc {
            site
        } else {
            self.site_at(state, repeat, 0, 0, 0, &[])
        };
        self.slow_calls = true;
        let list = self.temp();
        let exit = self.temp();
        self.line(&format!("let mut {list} = [{}];", texts.join(", ")));
        self.line(&format!(
            "let {exit} = slow_refs(rt, &{}, {site}, this, {references}, &mut {list}, {});",
            self.static_name(),
            self.parameters()
        ));
        self.drop_boxes(&boxes);
        for &(index, reg) in &bound {
            self.line(&format!("r{reg} = {list}[{index}];"));
        }
        let mut after = state.clone();
        take_args(&mut after, args);
        let value = self.result(&after, (site, refused), &exit, None);
        *state = after;
        for &(_, reg) in &bound {
            state[reg] = Slot::VALUE;
        }
        self.finish_boxed(
            state,
            Slot::VALUE,
            &value,
            dst.index(),
            discarded(result),
            &[],
        )
    }

    // Making the call.

    /// The abstract value a call to `target` answers with.
    fn answer_of(&self, target: FunctionRef) -> Slot {
        self.world
            .function(target)
            .map_or(Slot::VALUE, |(_, f)| result_of(self.world, f, target))
    }

    /// Whether the call can go straight to the compiled body.
    fn fits(&self, state: &State, target: FunctionRef, args: &[Given]) -> bool {
        let Some((unit, f)) = self.world.function(target) else {
            return false;
        };
        self.compiled
            .get(&target)
            .is_some_and(|info| info.body || info.leaf && lends(state, args))
            && eligible(unit, f).is_ok()
            && (args.len() <= f.parameters.len() || collects(self.world, target))
            && f.parameters.iter().enumerate().all(|(index, parameter)| {
                if parameter.variadic {
                    let mut collected = args.iter().skip(index);
                    return collects(self.world, target)
                        && collected
                            .all(|&arg| self.may_pass(state, target, (index, parameter), arg));
                }
                match args.get(index) {
                    Some(&arg) => self.may_pass(state, target, (index, parameter), arg),
                    None => parameter.has_default,
                }
            })
    }

    /// Whether an argument can have the declared type as it is.
    fn may_pass(
        &self,
        state: &State,
        target: FunctionRef,
        (index, parameter): (usize, &Parameter),
        arg: Given,
    ) -> bool {
        if parameter.by_reference {
            return matches!(arg, Given::Reg { reg, .. } if self.is_reference(state, reg));
        }
        let declared = self.world.declared_in(target, parameter.ty);
        let given = self.given_type(state, arg);
        let Some(arriving) = arrival(self.world, given, declared) else {
            return false;
        };
        // What the declaration does not say, nothing in the way checks.
        self.world
            .guesses
            .parameter(target, index)
            .is_none_or(|guess| {
                let is_bare = Slot::typed(guess).rep() != Rep::Boxed;
                is_within(self.world, arriving, guess)
                    && (!is_bare || guess.mask.contains(given.mask))
            })
    }

    /// Writes down what a call sends, for the guesses of the next round.
    fn note(&mut self, state: &State, callee: Reached, args: &[Given]) {
        if self.emitting && self.config.host_checks_names {
            let types = args.iter().map(|&arg| self.given_type(state, arg));
            self.sent.push(Sent {
                pc: self.calling,
                callee,
                args: Some(types.collect()),
            });
        }
    }

    /// The same for what a closure expression captures.
    pub(super) fn note_captures(&mut self, closure: FunctionRef, types: Vec<SoundType>) {
        if self.emitting && self.config.host_checks_names {
            self.sent.push(Sent {
                pc: u32::MAX,
                callee: Reached::Captures(closure),
                args: Some(types),
            });
        }
    }

    fn given_type(&self, state: &State, arg: Given) -> SoundType {
        use phera_bytecode::Constant;
        let mask = match arg {
            Given::Reg { reg, .. } => return self.shown_type(state, reg),
            Given::Const(id) => match self.unit.constants.get(id.index()) {
                Some(Constant::Null) => SoundMask::NULL,
                Some(Constant::Bool(_)) => SoundMask::BOOL,
                Some(Constant::Int(_)) => SoundMask::INT,
                Some(Constant::Float(_)) => SoundMask::FLOAT,
                Some(Constant::String(_)) => SoundMask::STRING,
                Some(Constant::Array(_)) => SoundMask::ARRAY,
                None => super::VALUE,
            },
        };
        Slot::of(mask).ty()
    }

    /// Gives up what `dst` holds before the call, when nothing can tell.
    fn release_early(&mut self, state: &mut State, dst: usize, args: &[Given], keep: &[usize]) {
        let read = args
            .iter()
            .any(|arg| matches!(arg, Given::Reg { reg, .. } if *reg == dst));
        if self.is_temp(dst) && !read && !keep.contains(&dst) {
            self.release(state, dst);
        }
    }

    /// The arguments as borrowed boxes, the mask of those the call takes over
    /// and the boxes to drop afterwards.
    pub(super) fn boxed_args(
        &mut self,
        state: &State,
        args: &[Given],
    ) -> (Vec<String>, u32, Vec<Option<String>>) {
        let mut texts = Vec::new();
        let mut boxes = Vec::new();
        let mut take = 0;
        for (index, arg) in args.iter().enumerate() {
            match *arg {
                Given::Reg { reg, take: taken } => {
                    let (text, made) = self.boxed(state, Operand::Reg(reg));
                    if taken && state[reg].holds() {
                        take |= 1 << index;
                    }
                    texts.push(text);
                    boxes.push(made);
                }
                Given::Const(id) => {
                    let (value, text) = self.constant(id);
                    let (text, made) = self.constant_box(value, text);
                    texts.push(text);
                    boxes.push(made);
                }
            }
        }
        (texts, take, boxes)
    }

    /// A constant as a borrowed box.
    fn constant_box(&mut self, value: Slot, text: String) -> (String, Option<String>) {
        match value.rep() {
            Rep::Bool => (format!("Aot2Val::bool({text})"), None),
            Rep::Float => (format!("Aot2Val::float({text})"), None),
            Rep::Int => {
                let number = text.trim_end_matches("i64");
                if number.parse::<i32>().is_ok() {
                    return (format!("Aot2Val::small({number})"), None);
                }
                let temp = self.temp();
                self.line(&format!("let {temp} = box_int(rt, {text});"));
                (temp.clone(), Some(temp))
            }
            _ if !text.starts_with("rt.") => (text, None),
            _ => {
                let temp = self.temp();
                self.line(&format!("let {temp} = {text};"));
                let made = value.holds().then(|| temp.clone());
                (temp, made)
            }
        }
    }

    /// Where an exception at `pc` is this function's but not this body's.
    pub(super) fn handled(&self, pc: u32) -> u32 {
        let caught = super::landing_of(self.f, pc).is_some() && self.handler(pc).is_none();
        if caught { Aot2Site::HANDLED } else { 0 }
    }

    fn perform(&mut self, state: &mut State, call: Call) -> Next {
        let mut keep = call.after.clone();
        keep.extend(call.receiver);
        self.release_early(state, call.dst, &call.args, &keep);
        if let ([arm], None, None) = (call.arms.as_slice(), &call.slow, call.object)
            && self.inlines(state, &call, arm)
        {
            return self.inline_leaf(state, &call, arm);
        }
        let pc = self.pc();
        let mut taken = taken(&call.args);
        taken.retain(|reg| state[*reg].rep() != Rep::Empty);
        let mut take = 0;
        for (index, arg) in call.args.iter().enumerate() {
            if matches!(*arg, Given::Reg { reg, take: true } if state[reg].holds()) {
                take |= 1 << index;
            }
        }
        let flags = self.handled(pc);
        let site = self.site_at(state, pc, call.callee, flags, take, &taken);
        let exit = self.temp();
        match (call.arms.as_slice(), &call.slow) {
            ([arm], None) => {
                self.line(&format!("let {exit} = {{"));
                self.nested(|body| body.direct(state, &call, site, arm, None));
                self.line("};");
            }
            ([], Some(slow)) => {
                self.line(&format!("let {exit} = {{"));
                self.nested(|body| body.slow(state, &call, site, slow));
                self.line("};");
            }
            (arms, slow) => {
                let class = self.temp();
                let receiver = match call.receiver {
                    Some(slot) => self.bare(state, slot),
                    None => {
                        let temp = self.temp();
                        self.line(&format!("let {temp} = rt.this_value(this);"));
                        temp
                    }
                };
                self.line(&format!("let {class} = rt.class_of({receiver});"));
                let mut start = format!("let {exit} = ");
                for (index, arm) in arms.iter().enumerate() {
                    let test: Vec<String> = match arm.others {
                        true => vec![format!("{class} != NO_CLASS")],
                        false => arm
                            .classes
                            .iter()
                            .map(|known| format!("{class} == {}", known.0))
                            .collect(),
                    };
                    if slow.is_none() && index + 1 == arms.len() {
                        self.line("} else {");
                    } else {
                        self.line(&format!("{start}if {} {{", test.join(" || ")));
                    }
                    self.nested(|body| body.direct(state, &call, site, arm, slow.as_ref()));
                    "} else ".clone_into(&mut start);
                }
                if let Some(slow) = slow {
                    self.line("} else {");
                    self.nested(|body| body.slow(state, &call, site, slow));
                }
                self.line("};");
            }
        }
        let mut after = state.clone();
        take_args(&mut after, &call.args);
        if self.forwards_result(&call, &after) {
            // The caller must remain observable until the callee actually
            // returns. A decline or suspension still needs the call site.
            let leave = self.break_exit(site, &exit);
            self.line(&format!(
                "if !matches!({exit}, Aot2Exit::Return(_)) {{ {leave} }}"
            ));
            for (reg, slot) in after.iter().enumerate() {
                if slot.holds() {
                    self.line(&format!("drop_ref(rt, r{reg});"));
                }
            }
            self.line(&format!("return {exit};"));
            return Next::Ends;
        }
        let failed = call
            .object
            .filter(|_| call.slow.is_none())
            .map(|slot| format!("rt.constructor_failed({});", self.bare(state, slot)));
        let value = self.result(&after, (site, site), &exit, failed);
        *state = after;
        let discard = discarded(call.result);
        match call.object {
            Some(object) => {
                let value = state[object];
                let text = self.bare(state, object);
                state[object] = Slot::EMPTY;
                self.finish(state, value, &text, call.dst, discard, &[])
            }
            None => self.finish_boxed(state, call.answer, &value, call.dst, discard, &call.after),
        }
    }

    /// Forward an already boxed answer through `return f(...)` without
    /// writing the result register, unboxing it or building a return frame.
    fn forwards_result(&self, call: &Call, after: &State) -> bool {
        let next = self.flow.steps[self.at].next;
        let Some(step) = self.flow.steps.get(next) else {
            return false;
        };
        matches!(step.kind, Kind::Op(I::Return { src }) if src.index() == call.dst)
            && !self.flow.is_start(next)
            && call.object.is_none()
            && call.result == CallResult::Used
            && self.f.handlers.is_empty()
            && !after.iter().any(|slot| slot.can_destruct())
            && self
                .world
                .admits(self.unit, self.f.return_type, self.scope, call.answer.ty())
    }

    fn nested(&mut self, emit: impl FnOnce(&mut Self)) {
        self.depth += 1;
        emit(self);
        self.depth -= 1;
    }

    /// Takes apart how a call ended, and names the value it returned. The two
    /// sites distinguish a completed call from a refusal before any effect.
    pub(super) fn result(
        &mut self,
        after: &State,
        (site, refused): (usize, usize),
        exit: &str,
        failed: Option<String>,
    ) -> String {
        let value = self.temp();
        self.line(&format!("let {value} = match {exit} {{"));
        self.depth += 1;
        self.line(&format!("Aot2Exit::Return({value}) => {value},"));
        let handler = self.handler(self.pc());
        if handler.is_some() || failed.is_some() || site != refused {
            self.line("Aot2Exit::Exception => {");
            self.depth += 1;
            if let Some(failed) = failed {
                self.line(&failed);
            }
            match handler {
                Some(block) => self.goto_landing(after, block),
                None => {
                    let leave = self.break_exit(site, "Aot2Exit::Exception");
                    self.line(&leave);
                }
            }
            self.depth -= 1;
            self.line("}");
        }
        // A suspended native has already consumed its arguments. Only a
        // refusal may restart at the send with those registers still live.
        if site != refused {
            let leave = self.break_exit(refused, "Aot2Exit::DECLINED");
            self.line(&format!(
                "Aot2Exit::DECLINED => {},",
                leave.trim_end_matches(';')
            ));
        }
        let leave = self.break_exit(site, "exit");
        self.line(&format!("exit => {}", leave.trim_end_matches(';')));
        self.depth -= 1;
        self.line("};");
        value
    }

    /// Leaves when an argument does not have the declared type: then PHP
    /// converts it or throws.
    fn admit(&mut self, state: &State, target: FunctionRef, index: usize, arg: Given, site: usize) {
        let Some((unit, f)) = self.world.function(target) else {
            return;
        };
        let given = self.given_type(state, arg);
        let Some(declared) = f.parameters[index].ty else {
            return;
        };
        let mask = self.world.declared_in(target, Some(declared)).mask;
        let scope = self.world.owner(target).map(|(class, _)| class);
        let widens = mask == SoundMask::FLOAT && given.mask == SoundMask::INT;
        if widens || self.world.admits(unit, Some(declared), scope, given) {
            return;
        }
        if let Given::Reg { reg, .. } = arg
            && self.is_reference(state, reg)
        {
            let (value, fits) = (self.temp(), self.temp());
            self.line(&format!("let {value} = rt.load_cell(r{reg});"));
            let test = self.declared_test(target, declared, None, &value);
            let test = test.unwrap_or_else(|| "false".to_owned());
            self.line(&format!("let {fits} = {test};"));
            self.line(&format!("let _ = release(rt, {value});"));
            let leave = self.break_decline(site);
            return self.line(&format!("if !{fits} {{ {leave} }}"));
        }
        // Only a boxed value can still turn out to have the type or not.
        let value = match arg {
            Given::Reg { reg, .. } => self.boxed(state, Operand::Reg(reg)).0,
            Given::Const(id) => {
                let (value, text) = self.constant(id);
                self.constant_box(value, text).0
            }
        };
        let leave = self.break_decline(site);
        match self.declared_test(target, declared, None, &value) {
            Some(test) => self.line(&format!("if !{test} {{ {leave} }}")),
            None => self.line(&leave),
        }
    }

    /// An argument in the representation the callee's parameter has. `own`:
    /// with a reference for the callee.
    fn pass(
        &mut self,
        state: &State,
        target: FunctionRef,
        index: usize,
        arg: Option<Given>,
        own: bool,
    ) -> String {
        let Some(arg) = arg else {
            return "Aot2Val::UNDEF".to_owned();
        };
        let Some((_, f)) = self.world.function(target) else {
            return String::new();
        };
        let wanted = parameter(self.world, target, f, index).rep();
        let widens =
            self.world.declared_in(target, f.parameters[index].ty).mask == SoundMask::FLOAT;
        let (value, text, moved) = match arg {
            Given::Reg { reg, take } => (state[reg], self.bare(state, reg), take),
            Given::Const(id) => {
                let (value, text) = self.constant(id);
                (value, text, true)
            }
        };
        let text = match (wanted, value.rep()) {
            (Rep::Float, Rep::Int) => return format!("({text} as f64)"),
            (Rep::Boxed, Rep::Int) if widens => return format!("Aot2Val::float({text} as f64)"),
            (want, have) if want == have && want != Rep::Boxed => return text,
            (Rep::Int, _) => return format!("{text}.small_int()"),
            (Rep::Bool, _) => return format!("{text}.is_true()"),
            (Rep::Float, _) => return format!("{text}.as_float()"),
            (_, Rep::Bool) => return format!("Aot2Val::bool({text})"),
            (_, Rep::Float) => return format!("Aot2Val::float({text})"),
            (_, Rep::Int) => format!("box_int(rt, {text})"),
            _ if own && !moved && value.counted => format!("own(rt, {text})"),
            _ => text,
        };
        if !text.contains("rt") {
            return text;
        }
        // `rt` is already lent out by the call this becomes an argument of.
        let temp = self.temp();
        self.line(&format!("let {temp} = {text};"));
        temp
    }

    /// Everything after `this` in a call of a compiled function.
    fn pass_all(&mut self, state: &State, call: &Call, target: FunctionRef, own: bool) -> String {
        let count = self.arity(target);
        let parameters = self.world.function(target).map(|(_, f)| &f.parameters);
        let variadic = parameters
            .and_then(|it| it.last())
            .is_some_and(|it| it.variadic);
        let mut passed: String = (0..count - usize::from(variadic))
            .map(|index| {
                let arg = call.args.get(index).copied();
                format!(", {}", self.pass(state, target, index, arg, own))
            })
            .collect();
        if variadic {
            let extra = call.args.get(count - 1..).unwrap_or_default();
            passed.push_str(", ");
            passed.push_str(&self.collect(state, extra));
        }
        passed
    }

    /// The array a variadic parameter gets, which the callee owns.
    fn collect(&mut self, state: &State, extra: &[Given]) -> String {
        if extra.is_empty() {
            return "Aot2Val::EMPTY_ARR".to_owned();
        }
        let (texts, take, boxes) = self.boxed_args(state, extra);
        let temp = self.temp();
        self.line(&format!(
            "let {temp} = rt.collect(&[{}], {take:#x});",
            texts.join(", ")
        ));
        self.drop_boxes(&boxes);
        temp
    }

    fn admit_all(&mut self, state: &State, call: &Call, target: FunctionRef, site: usize) {
        // All that a variadic parameter collects has its type.
        let last = self.arity(target).saturating_sub(1);
        for (index, &arg) in call.args.iter().enumerate() {
            self.admit(state, target, index.min(last), arg, site);
        }
    }

    fn inlines(&self, state: &State, call: &Call, arm: &Direct) -> bool {
        self.compiled[&arm.target].leaf && lends(state, &call.args)
    }

    fn arity(&self, target: FunctionRef) -> usize {
        self.world
            .function(target)
            .map_or(0, |(_, f)| f.parameters.len())
    }

    /// A call of a compiled body, as the last expression of a block. All
    /// that can leave comes first, so that leaving finds no reference taken.
    /// `slow`: the call through the runtime the other receivers get.
    fn direct(
        &mut self,
        state: &State,
        call: &Call,
        site: usize,
        arm: &Direct,
        slow: Option<&Slow>,
    ) {
        if self.inlines(state, call, arm) {
            return self.inline_arm(state, call, site, arm, slow);
        }
        let observes = self.compiled[&arm.target].observes;
        self.callees.insert(arm.target);
        self.targets.get_or_insert_default().push(arm.target);
        self.admit_all(state, call, arm.target, site);
        if observes {
            let leave = self.break_decline(site);
            self.line(&format!(
                "if !enter(rt, &{}, {site}, this, {}) {{ {leave} }}",
                self.static_name(),
                self.parameters()
            ));
        }
        let args = self.pass_all(state, call, arm.target, true);
        let text = format!(
            "{}_a{}(rt, {}{args})",
            body_name(arm.target),
            self.arity(arm.target),
            arm.this
        );
        if !observes {
            return self.line(&text);
        }
        let exit = self.temp();
        self.line(&format!("let {exit} = {text};"));
        self.line("rt.pop_shadow();");
        self.line(&exit);
    }

    fn slow(&mut self, state: &State, call: &Call, site: usize, slow: &Slow) {
        self.slow_calls = true;
        if let &Slow::Body { target, .. } = slow {
            self.named.insert(target);
        }
        let (texts, take, boxes) = self.boxed_args(state, &call.args);
        let (name, extra) = slow_text(slow);
        let tried = match slow {
            Slow::Tried { native } => {
                let temp = self.temp();
                let count = texts.len();
                let list = texts.join(", ");
                self.line(&format!(
                    "let {temp} = rt.call_frameless_{count}({native}, {list}, {take});"
                ));
                Some(temp)
            }
            _ => None,
        };
        let text = format!(
            "{name}(rt, &{}, {site}, this, {extra}&[{}], {})",
            self.static_name(),
            texts.join(", "),
            self.parameters()
        );
        let text = match tried {
            Some(quick) => format!(
                "if {quick}.declined() {{ {text} }} else {{ Aot2Exit::Return({quick}.val()) }}"
            ),
            None => text,
        };
        if boxes.iter().all(Option::is_none) {
            return self.line(&text);
        }
        let exit = self.temp();
        self.line(&format!("let {exit} = {text};"));
        self.drop_boxes(&boxes);
        self.line(&exit);
    }

    /// `clone`, which calls `__clone` on the copy.
    pub(super) fn clone_call(&mut self, state: &mut State, dst: usize, src: usize, made: Slot) {
        self.slow_calls = true;
        let site = self.site(state);
        let object = self.bare(state, src);
        let exit = self.temp();
        self.line(&format!(
            "let {exit} = slow_clone(rt, &{}, {site}, this, {object}, &[], {});",
            self.static_name(),
            self.parameters()
        ));
        let leave = self.break_decline(site);
        self.line(&format!("if {exit} == Aot2Exit::DECLINED {{ {leave} }}"));
        let value = self.result(&state.clone(), (site, site), &exit, None);
        self.replace(state, dst, made, &value);
    }

    /// A getter as one of several arms: its answer, boxed like the others'.
    /// A getter that declines did nothing yet, so where the other receivers
    /// are called through the runtime (`slow`), so is this one: the call is
    /// made as the interpreter would make it, and the body goes on.
    fn inline_arm(
        &mut self,
        state: &State,
        call: &Call,
        site: usize,
        arm: &Direct,
        slow: Option<&Slow>,
    ) {
        self.leaves.insert(arm.target);
        self.targets.get_or_insert_default();
        self.admit_all(state, call, arm.target, site);
        let args = self.pass_all(state, call, arm.target, false);
        let boxed = match self.answer_of(arm.target).rep() {
            Rep::Int => "box_int(rt, v)",
            Rep::Bool => "Aot2Val::bool(v)",
            Rep::Float => "Aot2Val::float(v)",
            _ => "v",
        };
        let drops = leaf_drops(state, &call.args);
        let answer = if drops.is_empty() {
            format!("Aot2Exit::Return({boxed})")
        } else {
            format!("{{ {drops} Aot2Exit::Return({boxed}) }}")
        };
        let leaf = format!("{}_leaf(rt, {}{args})", body_name(arm.target), arm.this);
        let Some(slow) = slow else {
            let leave = self.break_decline(site);
            let leave = leave.trim_end_matches(';');
            return self.line(&format!(
                "match {leaf} {{ Some(v) => {answer}, None => {leave} }}"
            ));
        };
        self.line(&format!("match {leaf} {{"));
        self.nested(|body| {
            body.line(&format!("Some(v) => {answer},"));
            body.line("None => {");
            body.nested(|body| body.slow(state, call, site, slow));
            body.line("}");
        });
        self.line("}");
    }

    /// A getter, evaluated here. It answers `None` when the interpreter has
    /// to make the call.
    fn inline_leaf(&mut self, state: &mut State, call: &Call, arm: &Direct) -> Next {
        let site = self.site(state);
        self.admit_all(state, call, arm.target, site);
        let args = self.pass_all(state, call, arm.target, false);
        self.targets.get_or_insert_default();
        self.leaves.insert(arm.target);
        let temp = self.temp();
        self.line(&format!(
            "let Some({temp}) = {}_leaf(rt, {}{args}) else {{",
            body_name(arm.target),
            arm.this
        ));
        self.nested_decline(state);
        self.line("};");
        let drops = leaf_drops(state, &call.args);
        if !drops.is_empty() {
            self.line(&drops);
        }
        take_args(state, &call.args);
        self.finish(
            state,
            call.answer,
            &temp,
            call.dst,
            discarded(call.result),
            &call.after,
        )
    }

    // Afterwards.

    /// As [`Self::finish`], with the value still in its box.
    pub(super) fn finish_boxed(
        &mut self,
        state: &mut State,
        value: Slot,
        boxed: &str,
        dst: usize,
        discard: bool,
        after: &[usize],
    ) -> Next {
        self.settle(state, boxed, dst, discard, after);
        if !discard {
            let text = Self::unbox(value, boxed);
            self.set(state, dst, value, &text);
        } else if value.can_destruct() {
            let leave = self.leave_with(state, boxed);
            self.line(&format!("if !release(rt, {boxed}) {{ {leave} }}"));
        } else if value.counted {
            self.line(&format!("drop_ref(rt, {boxed});"));
        }
        Next::Continue
    }

    /// Stores what a call answered, in the representation of `value`, and
    /// gives up what the call was the last to use.
    fn finish(
        &mut self,
        state: &mut State,
        value: Slot,
        text: &str,
        dst: usize,
        discard: bool,
        after: &[usize],
    ) -> Next {
        if value.rep() == Rep::Boxed {
            return self.finish_boxed(state, value, text, dst, discard, after);
        }
        let boxed = match value.rep() {
            Rep::Bool => format!("Aot2Val::bool({text})"),
            Rep::Float => format!("Aot2Val::float({text})"),
            _ => format!("box_int(rt, {text})"),
        };
        self.settle(state, &boxed, dst, discard, after);
        if !discard {
            self.set(state, dst, value, text);
        }
        Next::Continue
    }

    /// Releases the call's receiver and the old value of `dst`. The call has
    /// returned, so if a destructor has to run, the interpreter gets the
    /// result with the frame and finishes the instruction.
    fn settle(
        &mut self,
        state: &mut State,
        boxed: &str,
        dst: usize,
        discard: bool,
        after: &[usize],
    ) {
        let mut old: Vec<usize> = after.to_vec();
        if !discard && !old.contains(&dst) {
            old.push(dst);
        }
        for slot in old {
            if state[slot].can_destruct() {
                let leave = self.leave_with(state, boxed);
                self.line(&format!("if !release(rt, r{slot}) {{ {leave} }}"));
            } else if state[slot].holds() {
                self.line(&format!("drop_ref(rt, r{slot});"));
            }
            state[slot] = Slot::EMPTY;
        }
    }

    fn leave_with(&mut self, state: &State, boxed: &str) -> String {
        let ready = ShadowFrame::RESULT_READY;
        let site = self.site_at(state, self.pc(), 0, ready, 0, &[]);
        self.break_exit(site, &format!("Aot2Exit::Return({boxed})"))
    }
}

/// The helper for a way through the runtime, and its first arguments.
fn slow_text(slow: &Slow) -> (&'static str, String) {
    match slow {
        Slow::Method { receiver } => ("slow_method", format!("{receiver}, ")),
        Slow::Named { receiver, name } => ("slow_named", format!("{receiver}, {name}, ")),
        Slow::Function | Slow::Tried { .. } => ("slow_function", String::new()),
        Slow::Body { this, .. } => ("slow_body", format!("{this}, ")),
        Slow::Static { class } => ("slow_static", format!("{class}, ")),
        Slow::Value { callee } => ("slow_value", format!("{callee}, ")),
        Slow::Construct { object } => ("slow_construct", format!("{object}, ")),
    }
}

fn constant_mask(constant: &Constant) -> SoundMask {
    match constant {
        Constant::Null => SoundMask::NULL,
        Constant::Bool(_) => SoundMask::BOOL,
        Constant::Int(_) => SoundMask::INT,
        Constant::Float(_) => SoundMask::FLOAT,
        Constant::String(_) => SoundMask::STRING,
        Constant::Array(_) => SoundMask::ARRAY,
    }
}

/// Arguments in consecutive registers.
fn window(first: Reg, count: u16, take: bool) -> Vec<Given> {
    (0..usize::from(count))
        .map(|offset| Given::Reg {
            reg: first.index() + offset,
            take,
        })
        .collect()
}

/// The registers a call empties.
fn taken(args: &[Given]) -> Vec<usize> {
    args.iter()
        .filter_map(|arg| match *arg {
            Given::Reg { reg, take: true } => Some(reg),
            _ => None,
        })
        .collect()
}

/// An inlined leaf borrows its arguments. The caller can release a
/// transferred scalar itself, provided doing so cannot run user code.
fn lends(state: &State, args: &[Given]) -> bool {
    !taken(args).into_iter().any(|reg| state[reg].can_destruct())
}

/// The leaf owns its answer, even when it returns a borrowed argument.
/// Release moved inputs only on success. A decline restarts the call.
fn leaf_drops(state: &State, args: &[Given]) -> String {
    taken(args)
        .into_iter()
        .filter(|&reg| state[reg].holds())
        .map(|reg| format!("drop_ref(rt, r{reg});"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn take_args(state: &mut State, args: &[Given]) {
    for reg in taken(args) {
        state[reg] = Slot::EMPTY;
    }
}
