//! The native tier borrows the same canonical window as NativeAotCtx.
//! Returning from a native prefix resumes at the first unexecuted instruction.

use super::{CallKind, Instruction, Machine, Position, Step, Value, Walked, YIELD_AFTER_STEPS};
use crate::code_table::FunctionIndex;
use crate::fast_tier::FastExit;
use crate::unit_caches::{PropSite, SiteOutcome, SiteRecord};
use phera_bytecode::{BinaryOp, CallResult, FunctionId, Reg, SiteArgument, TypeMask};
use phera_jit::{LookupExit, Method, MethodKind};

mod loops;

/// Live slots never enter a code cache. One native slice cannot run PHP,
/// so the same guard can bind all writes again at the commit boundary.
struct CounterSlots<'a> {
    method: Method,
    initial: i64,
    receiver: &'a phera_value::Object,
    slot: usize,
    mirror: Option<(&'a phera_value::Object, usize)>,
    append: Option<usize>,
}

impl CounterSlots<'_> {
    fn commit(self, last: i64, work: usize) -> Option<()> {
        let MethodKind::Counter { delta, .. } = self.method.kind else {
            return None;
        };
        let stride = i64::from(delta);
        let count = last.checked_sub(self.initial)?.checked_mul(stride)?;
        if count <= 0 || count as usize > work {
            return None;
        }
        let write = |other: Option<&mut i64>| {
            self.receiver.update(|props| {
                // Refuse deferred slots, references, COW and saturated
                // keys before making any change. Plain integer writes
                // and appends cannot release an owner or invoke PHP.
                let Some(Value::Int(old)) = props.slot_entry_fast(self.slot)? else {
                    return None;
                };
                if *old != self.initial {
                    return None;
                }
                if let Some(slot) = self.append {
                    let Some(Value::Array(owner)) = props.slot_entry_mut_fast(slot)? else {
                        return None;
                    };
                    let array = phera_value::Shared::get_mut(owner)?;
                    array.next_free_index().unwrap_or(0).checked_add(count)?;
                    let mut value = self.initial;
                    for _ in 0..count {
                        value += stride;
                        array.push(Value::Int(value)).expect("checked next key");
                    }
                }
                // The declared slots are distinct and the object remains
                // exclusively borrowed. Appends never resize this layout.
                *props.slot_mut(self.slot).expect("checked integer slot") = Value::Int(last);
                if let Some(other) = other {
                    *other = last;
                }
                Some(())
            })?
        };
        if let Some((peer, slot)) = self.mirror {
            peer.update(|props| {
                let Some(Value::Int(value)) = props.slot_entry_mut_fast(slot)? else {
                    return None;
                };
                write(Some(value))
            })?
        } else {
            write(None)
        }
    }
}

enum UnaryBody {
    Arithmetic(BinaryOp, i32),
    Forward(FunctionId),
}

impl Machine<'_> {
    /// Runs a loop of the frame in native code. A function whose loops turn
    /// out to be short is left out for a while.
    #[inline(never)]
    pub(super) fn run_native_loop(
        &mut self,
        position: Position,
        arrival: super::Arrival,
    ) -> Option<FastExit> {
        use super::Arrival;
        let function = position.frame.function;
        let looping = arrival == Arrival::Looping;
        if !matches!(arrival, Arrival::HandedOver(_))
            && self.code.rests_from_native(function, looping)
        {
            return None;
        }
        let enough = match self.code.function(function).iterators {
            0 => super::WORTH_COMPILED,
            _ => super::WORTH_COMPILED_FOREACH,
        };
        let work = self.work;
        let mut exit = self.try_run_jit(position);
        let long_enough = match &exit {
            None => false,
            Some(FastExit::Deopt {
                yield_now: false, ..
            }) => self.work.saturating_sub(work) >= enough,
            Some(_) => true,
        };
        match arrival {
            // The runtime compiler counts the calls that it does not take yet.
            Arrival::Called if exit.is_none() && phera_jit::runtime_enabled() => {}
            Arrival::Called => self.code.native_ran(function, false, long_enough),
            // A refusal costs little here, and the next loop may be another.
            Arrival::Looping if exit.is_none() => {}
            Arrival::Looping => self.code.native_ran(function, true, long_enough),
            Arrival::HandedOver(entered) if long_enough => self.code.handed_over(entered, true),
            Arrival::HandedOver(_) | Arrival::Aligning => {}
        }
        if !long_enough
            && self.code.facts(function).fast_candidate.only_native()
            && let Some(FastExit::Deopt { left_again, .. }) = &mut exit
        {
            // Nothing else calls for the way through here.
            *left_again = Some(function);
        }
        exit
    }

    #[inline(never)]
    fn try_run_jit(&mut self, position: Position) -> Option<FastExit> {
        let frame = position.frame;
        let facts = self.code.facts(frame.function);
        let dispatch = if frame.has_iterators() {
            phera_jit::Dispatch::default()
        } else {
            phera_jit::Dispatch::probe(&facts.instructions, position.ip)?
        };
        if dispatch.expression
            && position.ip == 0
            && frame.returns_plainly()
            && facts.fast_candidate == crate::function_facts::FastCandidate::Native
            && facts.instructions.len() <= 12
            && (frame.passed().is_none()
                || matches!(
                    facts.instructions.first(),
                    Some(Instruction::ReceiveDefault { .. })
                ))
        {
            let (ip, src, value, work) = phera_jit::cached_return(
                (dispatch, &facts.instructions),
                &self.registers.values(frame.base(), facts.registers.into()),
                &self.code.unit_cache(facts).constants,
                YIELD_AFTER_STEPS.saturating_sub(self.work),
                &self.code.function(frame.function).name,
                |op| self.jit_property(position, op, None).map(|p| p.1),
                |site| self.jit_method(position, site, None),
            )?;
            // Only the result becomes visible. The VM owns the type check
            // and frame release. A refusal resumes at Return itself.
            *self.registers.slot_mut_at(frame.base() + src.index())? = Some(value);
            self.work += work;
            let position =
                if let Step::Switched(to) = self.leave_plain::<true>(&frame, Some(src), facts) {
                    let caller = self.switched_position(to);
                    if !self.ids.has_doomed() {
                        return Some(FastExit::Returned(caller));
                    }
                    caller
                } else {
                    Position { ip, ..position }
                };
            let yield_now = self.ids.has_doomed();
            if yield_now {
                self.publish(position.ip);
            }
            return Some(FastExit::Deopt {
                position,
                yield_now,
                left_again: None,
                compile_callee: None,
            });
        }
        let exit = self.jit_region(position, dispatch)?;
        // IterStart installed the snapshot. Try its first header once,
        // keeping subsequent loop scheduling with the normal VM budget.
        if !position.frame.has_iterators()
            && let FastExit::Deopt {
                position: next,
                yield_now: false,
                ..
            } = &exit
            && next.frame.has_iterators()
            && let Some(round) = self.jit_region(*next, Default::default())
        {
            return Some(round);
        }
        Some(exit)
    }

    // The compact VM never enters these kinds. A verified image can
    // execute an entry prefix without changing the frame or its return
    // convention. In particular never use the plain-return shortcut here.
    #[cfg(target_os = "linux")]
    #[cold]
    #[inline(never)]
    pub(super) fn packaged_frame_entry(&mut self, position: Position) -> Option<FastExit> {
        let frame = position.frame;
        if self.count_instructions
            || self.ids.has_doomed()
            || frame.has_iterators()
            || self.stack.has_calls_from(frame.start())
        {
            return None;
        }
        // Closure::fromCallable may wrap an ordinary method. Its package
        // was built for the original calling convention and scope.
        let body = self.code.function(frame.function);
        if frame.kind() == CallKind::Closure
            && body.captures == 0
            && !body.name.starts_with("{closure")
        {
            return None;
        }
        self.jit_region(position, Default::default())
    }

    fn jit_region(
        &mut self,
        mut position: Position,
        dispatch: phera_jit::Dispatch,
    ) -> Option<FastExit> {
        let frame = position.frame;
        let facts = self.code.facts(frame.function);
        let base = frame.base();
        let count = usize::from(facts.registers);
        if base + count > self.registers.len()
            || frame.passed().is_some()
                && !matches!(
                    facts.instructions.first(),
                    Some(Instruction::ReceiveDefault { .. })
                )
        {
            return None;
        }
        let op = *facts.instructions.get(position.ip)?;
        let iteration = match op {
            Instruction::IterNext { iter, .. } | Instruction::IterNextKeyed { iter, .. }
                if frame.has_iterators() =>
            {
                let state = self.stack.current_iterators_present()?.get_mut(iter.0)?;
                let Walked::Array {
                    array,
                    bulk_resume: false,
                } = &state.walked
                else {
                    return None;
                };
                if phera_value::Shared::strong_count(array) >= u32::MAX as usize {
                    return None;
                }
                Some((iter, state.next, array.clone()))
            }
            Instruction::IterNext { .. } | Instruction::IterNextKeyed { .. } => return None,
            _ if frame.has_iterators() => return None,
            _ => None,
        };
        let slots = self.registers.values(base, count);
        let function = self.code.function(frame.function);
        let request = phera_jit::Request {
            function: Some(function),
            snapshot: iteration
                .as_ref()
                .map(|(_, next, array)| phera_jit::Snapshot {
                    array,
                    next: *next,
                    tier_two: facts.fast_candidate != crate::function_facts::FastCandidate::Native,
                }),
            code: &facts.instructions,
            resolve: &|id| self.jit_leaf(position, id),
            ip: position.ip,
            slots: &slots,
            constants: &self.code.unit_cache(facts).constants,
            name: &function.name,
            budget: YIELD_AFTER_STEPS.saturating_sub(self.work),
            loops: Some(&loops::LoopHost {
                machine: self,
                position,
            }),
        };
        let mut result = None;
        let exit = phera_jit::run_guarded(
            (dispatch, &mut result),
            request,
            matches!(frame.kind(), CallKind::Closure | CallKind::Constructor),
            |ip, op, slot| match op {
                Instruction::InitStaticCall { .. } | Instruction::InitMethodCall { .. } => self
                    .jit_scalar_method(position, ip, op)
                    .map(|operand| (0, Value::Int(operand))),
                Instruction::FetchNamedClassConstant { class, name, .. } => {
                    Some((0, self.ready_named_class_constant(position, class, name)?))
                }
                Instruction::FetchClassConstant { class, name, .. } => {
                    let source = slots.get(class.index())?.as_ref()?;
                    Some((
                        0,
                        self.direct_class_constant_of(
                            frame.function,
                            source,
                            name,
                            (
                                self.caller_scope_index(position),
                                self.current_context().and_then(|ctx| ctx.called_index()),
                            ),
                        )?,
                    ))
                }
                Instruction::InstanceOf { src, class, .. }
                | Instruction::InstanceOfBranch { src, class, .. }
                | Instruction::InstanceOfBranchIf { src, class, .. } => {
                    let source = slots.get(src.index())?.as_ref()?;
                    let answer = self.direct_instance_of(
                        frame.function,
                        class,
                        source,
                        (
                            self.caller_scope_index(position),
                            self.current_context().and_then(|ctx| ctx.called_index()),
                        ),
                    )?;
                    Some((0, Value::Bool(answer)))
                }
                Instruction::CallNativeDirect {
                    function,
                    args,
                    count: 2,
                    ..
                } => {
                    use super::super::sync_native::PureNative;
                    let cache = self.code.unit_cache(facts);
                    let link = cache.direct_native(function.index())?;
                    if !link.runs_in_place(2)
                        || !matches!(
                            link.pure,
                            Some(
                                PureNative::StrStartsWith
                                    | PureNative::StrContains
                                    | PureNative::StrEndsWith
                            )
                        )
                        || !slots
                            .get(args.index()..args.index() + 2)?
                            .iter()
                            .all(Option::is_none)
                    {
                        return None;
                    }
                    let mut operands = [None, None];
                    for (dst, op) in operands.iter_mut().zip(&facts.instructions[ip - 2..ip]) {
                        let value = match *op {
                            Instruction::Move { src, .. } => slots.get(src.index())?.as_ref()?,
                            Instruction::LoadConst { constant, .. } => {
                                cache.constants.get(constant.index())?
                            }
                            _ => return None,
                        };
                        value.as_str_bytes()?;
                        *dst = Some(phera_jit::duplicate_for_return(value)?);
                    }
                    Some((
                        0,
                        super::super::fast_natives::eval_pure_native(link.pure?, &operands)?,
                    ))
                }
                Instruction::FetchThis { .. } if frame.kind() == CallKind::Method => {
                    let value = self.registers.stored_at(base.checked_sub(1)?)?.as_ref()?;
                    if !matches!(value, Value::Object(_)) {
                        return None;
                    }
                    Some((0, phera_jit::duplicate_for_return(value)?))
                }
                Instruction::GuardBuiltin { .. } => {
                    use crate::builtin_guards::Resolution;
                    let after = ip + 1;
                    // Eagerly binding an untaken site would make a later
                    // namespaced declaration invisible to the first call.
                    let binding = if ip == position.ip {
                        Value::Bool(
                            self.code.guard_target(
                                self.natives.functions,
                                self.registry,
                                frame.function,
                                after,
                            )? == after,
                        )
                    } else if facts.builtin_bound(after) {
                        Value::Bool(true)
                    } else {
                        match self.code.builtin_resolution(frame.function, after) {
                            Some(Resolution::Builtin) => Value::Bool(true),
                            Some(Resolution::Namespaced) => Value::Bool(false),
                            None => Value::Null,
                        }
                    };
                    Some((0, binding))
                }
                Instruction::CallMethod { .. }
                | Instruction::CallDirect { .. }
                | Instruction::InitCall { .. } => self.jit_forwarded(position, op).map(|v| (0, v)),
                _ => self.jit_property(position, op, slot),
            },
            |site, target| {
                self.jit_method(position, site, target).or_else(|| {
                    if target.is_some() || position.ip == 0 {
                        return None;
                    }
                    let counter = self.jit_counter(position, site)?;
                    Some((counter.method, Some(Value::Int(counter.initial))))
                })
            },
            |op, target, arithmetic| {
                self.jit_target(position, op).is_some_and(|index| {
                    (!arithmetic || self.jit_accepts_ints(index))
                        && self.code.facts(index).instructions.as_ptr() == target.as_ptr()
                })
            },
            |plan, target| self.jit_projection(position, plan, target),
        )?;
        let (ip, work) = (exit.ip, exit.work);
        let exit_trace = exit.trace;
        let effect = exit.effect.then(|| facts.instructions[ip]);
        if ip == position.ip && work == 0 && effect.is_none() {
            return None;
        }
        if let Some(last) = exit.counter {
            let Instruction::CallMethod { site, .. } = op else {
                return None;
            };
            self.jit_counter(position, site)?.commit(last, work)?;
            if exit_trace {
                eprintln!(
                    "native counter {} @{} -> {ip} work={work}",
                    self.code.function(frame.function).name,
                    position.ip
                );
            }
        }
        if let Some((local, src)) = exit.append_slots() {
            let Value::Int(first) = *self.registers.stored_at(base + src.index())?.as_ref()? else {
                return None;
            };
            let array = self.registers.slot_mut_at(base + local.index())?.as_mut()?;
            exit.append_range(array, first)?;
            if exit_trace {
                eprintln!(
                    "native append {} @{} -> {ip} work={work}",
                    self.code.function(frame.function).name,
                    position.ip
                );
            }
        }
        if let Some((iter, _, _)) = iteration {
            let next = exit.cursor?;
            // No PHP code ran between peek and commit. A failed guard in
            // the body resumes after the iterator, with its new cursor.
            self.stack
                .current_iterators_present()?
                .get_mut(iter.0)?
                .next = next;
        }
        let lookup = exit.lookup;
        if let Some(left) = exit.left.take() {
            self.store_loop(position, left);
        }
        exit.commit_in_place(|r, v| *self.registers.slot_mut_at(base + r).unwrap() = v);
        // Release untaken inputs before a return or terminal VM effect.
        // Their temporary owners must not extend lifetimes or trigger COW.
        drop(result);
        self.work += work;
        if exit_trace {
            if lookup == Some(LookupExit::Read) {
                eprintln!("native lookup {} @0 -> {ip}", function.name);
            } else if lookup == Some(LookupExit::Predicate) && work != 0 {
                eprintln!("native predicate {} @0 -> {ip}", function.name);
            } else if iteration.is_some() && work != 0 {
                eprintln!(
                    "native iteration {} @{} -> {ip} work={work}",
                    function.name, position.ip
                );
            }
        }
        // A failed return must resume on the selected arm. The predicate's
        // short-circuit arm may clear dead, scalar temporaries before the
        // implicit null return. Never elide a release on that edge.
        if let Some(kind) = lookup
            && frame.returns_plainly()
            && matches!(frame.kind(), CallKind::Method | CallKind::Function)
            && function.handlers.is_empty()
            && !function.returns_reference
            && self.work < YIELD_AFTER_STEPS
        {
            let source = match (kind, &facts.instructions[ip..]) {
                (LookupExit::Read, [Instruction::Return { src }, ..]) => Some(Some(*src)),
                (LookupExit::Predicate, [Instruction::ReturnNull, ..]) => Some(None),
                (
                    LookupExit::Predicate,
                    [
                        Instruction::ClearSet { registers },
                        Instruction::ReturnNull,
                        ..,
                    ],
                ) if registers.iter().all(|r| {
                    matches!(
                        self.registers.stored_at(base + r.index()),
                        Some(None | Some(Value::Boolean(_)))
                    )
                }) =>
                {
                    Some(None)
                }
                _ => None,
            };
            if let Some(src) = source
                && let Step::Switched(to) = self.leave_plain::<true>(&frame, src, facts)
            {
                if exit_trace {
                    let op = if kind == LookupExit::Read {
                        "lookup"
                    } else {
                        "predicate"
                    };
                    eprintln!("native {op} returned {}", function.name);
                }
                let caller = self.switched_position(to);
                if !self.ids.has_doomed() {
                    return Some(FastExit::Returned(caller));
                }
                self.publish(caller.ip);
                return Some(FastExit::Deopt {
                    position: caller,
                    yield_now: true,
                    left_again: None,
                    compile_callee: None,
                });
            }
        }
        let mut next = ip;
        if let Some(op) = effect
            && self.work < YIELD_AFTER_STEPS
        {
            let after = Position {
                ip: ip + 1,
                ..position
            };
            let step = match op {
                Instruction::AssignPath { .. } => self.write_place::<true>(&op, &after, facts),
                Instruction::AssignProp {
                    is_this: false,
                    object,
                    src,
                    path,
                } => self.assign_prop_fast::<true>(&after, object, src, path, false),
                Instruction::AssignProp { .. } => self
                    .jit_store(position, op)
                    .map_or(Step::Slow, |()| Step::Done(ip + 1)),
                Instruction::IterStart { iter, src, .. } => {
                    self.start_array_iteration::<true>(after, iter, src, false)
                }
                // The VM owns resolution, argument order, the prepared
                // window and any stack switch. A miss leaves this exact
                // initializer live. No native instruction follows a call.
                Instruction::InitCall { function } => self.init_call::<true>(&after, function),
                Instruction::NewArray { .. } => self.build_array::<true>(&op, &after, facts),
                Instruction::InitMethodCall { receiver, method } => {
                    self.prepare_method::<true>(&after, receiver, method)
                }
                Instruction::InitStaticCall {
                    class,
                    method,
                    binding,
                } => self.prepare_static::<true>(&after, (class, method), binding),
                Instruction::New { class } => self.jit_new(after, class).unwrap_or(Step::Slow),
                _ => unreachable!(),
            };
            if exit_trace
                && matches!(
                    op,
                    Instruction::InitMethodCall { .. } | Instruction::InitStaticCall { .. }
                )
                && !matches!(step, Step::Slow)
            {
                eprintln!(
                    "native method {} @{ip}",
                    self.code.function(frame.function).name
                );
            }
            match step {
                Step::Done(to) => {
                    if matches!(op, Instruction::New { .. }) && exit_trace {
                        eprintln!(
                            "native new {} @{ip} -> {to}",
                            self.code.function(frame.function).name
                        );
                    }
                    next = to
                }
                Step::Switched(to) => {
                    // A call pushed a callee or iteration marked this frame.
                    position = self.switched_position(to);
                    next = to;
                }
                Step::Slow if ip == position.ip && work == 0 => return None,
                Step::Slow => {}
                Step::Yield => {
                    // The call published the continuation and spent the budget.
                    let frame = *self.stack.current().expect("published call frame");
                    return Some(FastExit::Deopt {
                        position: Position {
                            frame,
                            ip: frame.ip(),
                        },
                        yield_now: true,
                        left_again: None,
                        compile_callee: None,
                    });
                }
            }
        }
        position.ip = next;
        let spent = self.work >= YIELD_AFTER_STEPS;
        let yield_now = spent || ((effect.is_some() || lookup.is_some()) && self.ids.has_doomed());
        if spent {
            self.work = 0;
        }
        if yield_now {
            self.publish(next);
        }
        Some(FastExit::Deopt {
            position,
            yield_now,
            left_again: None,
            compile_callee: None,
        })
    }

    /// Only a literal property template and a proven promoted constructor
    /// can allocate here. No autoload, user callback or partially sent call
    /// may survive a declined construction.
    fn jit_new(&mut self, after: Position, symbol: phera_bytecode::SymbolId) -> Option<Step> {
        let function = after.frame.function;
        let class = self
            .code
            .unit_symbol_class(function, symbol, self.classes)?
            .clone();
        if class.origin != crate::classes::class::ClassOrigin::User
            || class.kind != phera_bytecode::ClassKind::Class
            || class.is_abstract
            || class.is_throwable
            || class.has_native_layout
            || class.magic.is_some()
            || class.hooks.is_some()
            || class.defaults.iter().any(|d| d.hooks.is_some())
            || class.property_template.is_none()
        {
            return None;
        }
        if let Some(ctor) = class.constructor.as_ref() {
            if ctor.visibility != phera_bytecode::Visibility::Public
                || ctor.is_abstract
                || ctor.is_static
                || !matches!(ctor.body, crate::classes::MethodBody::User(_))
                || !self.may_skip_frame::<true>()
                || self.stack.depth() >= self.frame_limit
                || self.work + 1 >= YIELD_AFTER_STEPS
            {
                return None;
            }
            let promoted = class.promoted_ctor(self.code, self.classes)?;
            return self.construct_promoted::<true>(after, &class, promoted);
        }
        let Instruction::Call {
            dst,
            result: CallResult::Used,
        } = *self.code.instructions(function).get(after.ip)?
        else {
            return None;
        };
        let slot = after.frame.base() + dst.index();
        if self.registers.stored_at(slot)?.is_some() {
            return None;
        }
        let properties = class.property_template.clone()?;
        let object = self.classes.allocate_with_properties(class, properties);
        self.registers.put(slot, Value::Object(object));
        Some(Step::Done(after.ip + 1))
    }

    /// Only pure wrappers and one checked integer operation can omit PHP
    /// frames. On a type miss, overflow or insufficient work/stack budget
    /// the original CallDirect still owns its arguments and its exact IP.
    fn jit_leaf(&self, position: Position, mut id: FunctionId) -> Option<phera_jit::Leaf> {
        if !self.may_skip_frame::<true>() {
            return None;
        }
        let first = self.code.facts(position.frame.function).unit_first;
        for depth in 1..=4 {
            if self.stack.depth() + usize::from(depth) > self.frame_limit {
                return None;
            }
            let (index, facts) = self.code.declared_facts(first, id.index())?;
            if facts.class().is_some() {
                return None;
            }
            match self.jit_unary(index)? {
                UnaryBody::Arithmetic(op, rhs) => return Some(phera_jit::Leaf { op, rhs, depth }),
                UnaryBody::Forward(next) => id = next,
            }
        }
        None
    }

    /// The caller guards the argument and a checked result as integers.
    /// No frame can be omitted if either value would need coercion.
    fn jit_unary(&self, index: FunctionIndex) -> Option<UnaryBody> {
        let facts = self.code.facts(index);
        if facts.parameters != 1
            || !facts.takes_value(0)
            || !self
                .code
                .parameter_masks(index)
                .first()?
                .intersects(TypeMask::INT)
            || facts
                .return_mask
                .is_some_and(|m| !m.intersects(TypeMask::INT))
        {
            return None;
        }
        let body = self.code.function(index);
        if body.is_generator
            || body.returns_reference
            || !body.handlers.is_empty()
            || body.captures != 0
        {
            return None;
        }
        // An implicit null return after a final explicit return is unreachable.
        let code = facts
            .instructions
            .strip_suffix(&[Instruction::ReturnNull])
            .unwrap_or(&facts.instructions);
        match *code {
            [
                Instruction::BinaryInt {
                    op: op @ (BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply),
                    lhs: Reg(0),
                    rhs,
                    dst,
                },
                Instruction::Return { src },
            ] if dst == src => Some(UnaryBody::Arithmetic(op, rhs)),
            [
                Instruction::CallDirect {
                    function,
                    args: Reg(0),
                    count: 1,
                    result: CallResult::Used,
                    dst,
                    ..
                },
                Instruction::Return { src },
            ] if dst == src => Some(UnaryBody::Forward(function)),
            _ => None,
        }
    }

    /// A sealed target can still be undefined in this request (UNIT_LOADED).
    /// Resolve only live declarations. Any diagnostic, coercion or hook must
    /// execute the original call with the original sends and PHP frame.
    fn jit_target(&self, position: Position, op: Instruction) -> Option<FunctionIndex> {
        if self.stack.depth() >= self.frame_limit || !self.may_skip_frame::<true>() {
            return None;
        }
        let caller = position.frame.function;
        let index = match op {
            Instruction::InitCall { function } => {
                let symbol = self.code.unit(caller).symbols.get(function.index())?;
                if symbol.fallback.is_some() {
                    return None;
                }
                // Function symbols are already folded by the compiler.
                self.code.names.get(symbol.name.as_bytes())?
            }
            Instruction::CallDirect { function, .. } => {
                self.code
                    .declared_facts(self.code.facts(caller).unit_first, function.index())?
                    .0
            }
            Instruction::CallMethod { site, .. } => match self.jit_site(position, site)?.0 {
                SiteOutcome::EnterPlain { function, .. }
                | SiteOutcome::Expression { function, .. } => function,
                _ => return None,
            },
            _ => return None,
        };
        Some(index)
    }

    fn jit_forwarded(&self, position: Position, op: Instruction) -> Option<Value> {
        let index = self.jit_target(position, op)?;
        let caller = self.code.function(position.frame.function);
        let callee = self.code.function(index);
        if let Some(ops) = phera_jit::fold_operations(caller, callee) {
            return self.jit_accepts_ints(index).then_some(Value::Int(ops));
        }
        let facts = self.code.facts(index);
        if !facts.takes_values_only() {
            return None;
        }
        let masks = self.code.parameter_masks(index);
        let read = |arg| {
            let frame = position.frame;
            let at = match arg {
                phera_jit::Argument::Local(r) => frame.base() + r.index(),
                phera_jit::Argument::This if frame.kind() == CallKind::Method => {
                    frame.base().checked_sub(1)?
                }
                _ => return None,
            };
            let v = self.registers.stored_at(at)?.as_ref()?;
            if matches!(arg, phera_jit::Argument::This) && !matches!(v, Value::Object(_)) {
                return None;
            }
            Some(v)
        };
        let arg = phera_jit::forwarded_argument(caller, callee, |i, r| {
            read(r).is_some_and(|v| {
                masks
                    .get(i)
                    .is_some_and(|m| m.intersects(crate::types::own_type(v)))
            })
        })?;
        let result = read(arg)?;
        if !matches!(
            result,
            Value::Array(_)
                | Value::Object(_)
                | Value::String(_)
                | Value::InternedStr(_)
                | Value::Boolean(_)
                | Value::Null
                | Value::Double(_)
        ) || facts
            .return_mask
            .is_some_and(|m| !m.intersects(crate::types::own_type(result)))
        {
            return None;
        }
        phera_jit::duplicate_for_return(result)
    }

    fn jit_accepts_ints(&self, index: FunctionIndex) -> bool {
        let facts = self.code.facts(index);
        let masks = self.code.parameter_masks(index);
        facts.takes_values_only()
            && masks
                .get(..usize::from(facts.parameters))
                .is_some_and(|masks| masks.iter().all(|m| m.intersects(TypeMask::INT)))
            && facts
                .return_mask
                .is_none_or(|m| m.intersects(TypeMask::INT))
    }

    #[inline(never)]
    fn jit_counter(
        &self,
        position: Position,
        id: phera_bytecode::MethodSiteId,
    ) -> Option<CounterSlots<'_>> {
        let frame = position.frame;
        let caller = self.code.function(frame.function);
        if position.ip == 0
            || self.stack.depth() >= self.frame_limit
            || !self.may_skip_frame::<true>()
            || frame.kind() == CallKind::Closure
            || !matches!(caller.instructions.get(position.ip), Some(Instruction::CallMethod { site, result: CallResult::Used, .. }) if *site == id)
        {
            return None;
        }
        let site = caller.method_sites.get(id.index())?;
        if site.this || site.receiver_taken {
            return None;
        }
        let read = |reg: Reg| -> Option<&phera_value::Object> {
            let Value::Object(object) = self
                .registers
                .stored_at(frame.base() + reg.index())?
                .as_ref()?
            else {
                return None;
            };
            if self.classes.has_lazy_objects && object.lazy().is_some() {
                return None;
            }
            Some(object)
        };
        let receiver = read(site.receiver)?;
        let target = self.direct_named_method(frame.function, site.method, receiver)?;
        self.jit_plain_target(target)?;
        let (body, _, facts) = self.code.function_parts(target);
        let args = caller.site_arguments.get(site.argument_range())?;
        if body.parameters.len() != args.len()
            || facts
                .return_mask
                .is_some_and(|m| !m.intersects(TypeMask::INT))
        {
            return None;
        }
        let plan = phera_jit::Counter::inspect(body)?;
        let (arg, peer) = match *args {
            [] => (None, None),
            [SiteArgument::Local(reg)] => {
                let peer = read(reg)?;
                if std::ptr::eq(peer, receiver) {
                    return None;
                }
                (Some(reg), Some(peer))
            }
            _ => return None,
        };
        let resolve = |object, path, ty| {
            let prop = self.fill_prop_site(target, path, object, facts.class())?;
            let plain = PropSite::PROP_WRITABLE | PropSite::PROP_READABLE;
            (prop.scope_flags & plain == plain
                && (prop.scope_flags & PropSite::PROP_UNTYPED != 0
                    || prop.type_mask.intersects(ty)))
            .then_some(usize::from(prop.slot))
        };
        let slot = resolve(receiver, plan.property, TypeMask::INT)?;
        let initial = receiver.read_slot_int_fast(slot)?;
        let mirror = if let Some(path) = plan.mirror {
            let peer = peer?;
            let slot = resolve(peer, path, TypeMask::INT)?;
            peer.read_slot_int_fast(slot)?;
            Some((peer, slot))
        } else {
            None
        };
        let append = if let Some(path) = plan.append {
            let log = resolve(receiver, path, TypeMask::ARRAY)?;
            if log == slot {
                return None;
            }
            Some(log)
        } else {
            None
        };
        Some(CounterSlots {
            method: Method {
                receiver: Some(site.receiver),
                after: site.after.index(),
                kind: MethodKind::Counter {
                    arg,
                    delta: plan.delta,
                },
            },
            initial,
            receiver,
            slot,
            mirror,
            append,
        })
    }

    fn jit_site(
        &self,
        position: Position,
        id: phera_bytecode::MethodSiteId,
    ) -> Option<(
        SiteOutcome,
        &phera_value::Object,
        &phera_bytecode::MethodSite,
    )> {
        if self.stack.depth() >= self.frame_limit || !self.may_skip_frame::<true>() {
            return None;
        }
        let frame = position.frame;
        let facts = self.code.facts(frame.function);
        let cache = self.code.unit_cache(facts);
        let at = facts.first_site as usize + id.index();
        let site = cache.method_sites.get(at)?;
        if site.receiver_taken {
            return None;
        }
        let receiver = super::super::fast_methods::site_receiver(position, site)?;
        let Value::Object(object) = self.registers.stored_at(receiver)?.as_ref()? else {
            return None;
        };
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let scope = if frame.kind() == CallKind::Function {
            None
        } else {
            facts.class()
        };
        let record = cache.made_site_records().get(at).map(|r| r.get());
        let Some(record) = record.filter(|record| record.holds_for(object, scope)) else {
            // A loop may arrive directly from Tier 2 before a VM site exists.
            if position.ip == 0 || site.arguments != 0 {
                return None;
            }
            let function = self.direct_named_method(frame.function, site.method, object)?;
            return Some((SiteOutcome::Enter(function), object, site));
        };
        Some((record.outcome, object, site))
    }

    /// Revalidate the live class, scope and exact method semantics. Neither
    /// code cache stores a receiver, a class address or a getter result.
    fn jit_method(
        &self,
        position: Position,
        id: phera_bytecode::MethodSiteId,
        target: Option<&phera_bytecode::Code>,
    ) -> Option<(Method, Option<Value>)> {
        let (outcome, object, site) = self.jit_site(position, id)?;
        let cache = self
            .code
            .unit_cache(self.code.facts(position.frame.function));
        let mut shape = Method {
            receiver: (!site.this).then_some(site.receiver),
            after: site.after.index(),
            kind: MethodKind::Getter,
        };
        match outcome {
            // The site was proved for this receiver and declaring scope.
            // Recheck the argument and live array without consuming either.
            SiteOutcome::IssetElement {
                function,
                slot,
                key,
                accepts,
            } if position.ip == 0
                && site.arguments == 1
                && target.is_none_or(|t| {
                    self.code.facts(function).instructions.as_ptr() == t.as_ptr()
                }) =>
            {
                self.jit_plain_target(function)?;
                let [SiteArgument::Local(arg)] =
                    *cache.site_arguments.get(site.argument_range())?
                else {
                    return None;
                };
                if arg != key {
                    return None;
                }
                let value = self
                    .registers
                    .stored_at(position.frame.base() + key.index())?
                    .as_ref()?;
                if !matches!(
                    value,
                    Value::Int(_) | Value::String(_) | Value::InternedStr(_)
                ) || !accepts.intersects(crate::types::own_type(value))
                {
                    return None;
                }
                let key = phera_value::KeyRef::of(value)?;
                let present = object.with_properties(|props| {
                    let Value::Array(array) = props.slot_entry_fast(usize::from(slot))?.as_ref()?
                    else {
                        return None;
                    };
                    match key.get(array) {
                        Some(Value::Reference(_)) => None,
                        Some(v) => Some(!v.is_null()),
                        None => Some(false),
                    }
                })??;
                shape.kind = MethodKind::Isset { arg };
                Some((shape, Some(Value::Bool(present))))
            }
            SiteOutcome::PropGetter {
                function,
                slot,
                parameters: 0,
                return_mask,
                flags,
                ..
            } if site.arguments == 0
                && target.is_none_or(|t| {
                    self.code.facts(function).instructions.as_ptr() == t.as_ptr()
                }) =>
            {
                let value = Self::jit_slot(object, slot)?;
                if flags & SiteOutcome::LEAF_UNTYPED_RETURN == 0
                    && !return_mask.intersects(crate::types::own_type(&value))
                {
                    return None;
                }
                Some((shape, Some(value)))
            }
            SiteOutcome::EnterPlain { function, .. }
            | SiteOutcome::Expression { function, .. }
            | SiteOutcome::LeafInt { function, .. }
            | SiteOutcome::Enter(function)
                if position.ip != 0 && site.arguments == 0 && target.is_none() =>
            {
                let (value, calls) = self.jit_integer_expression(function, object)?;
                shape.kind = MethodKind::Constant { calls };
                Some((shape, Some(Value::Int(value))))
            }
            SiteOutcome::EnterPlain { function, .. } | SiteOutcome::Expression { function, .. } => {
                let [SiteArgument::Local(arg)] =
                    *cache.site_arguments.get(site.argument_range())?
                else {
                    return None;
                };
                if target
                    .is_some_and(|t| self.code.facts(function).instructions.as_ptr() != t.as_ptr())
                {
                    return None;
                }
                let UnaryBody::Arithmetic(op, rhs) = self.jit_unary(function)? else {
                    return None;
                };
                shape.kind = MethodKind::Arithmetic { arg, op, rhs };
                Some((shape, None))
            }
            _ => None,
        }
    }

    /// Terminal effect only. All earlier writes are already committed.
    /// No instruction may run past a release before the VM checks for
    /// pending destructors. A declined write leaves the original IP live.
    fn jit_store(&self, position: Position, op: Instruction) -> Option<()> {
        let Instruction::AssignProp {
            is_this: true,
            path,
            src,
            ..
        } = op
        else {
            return None;
        };
        let frame = position.frame;
        if frame.kind() == CallKind::Function {
            return None;
        }
        let Value::Object(object) = self
            .registers
            .stored_at(frame.base().checked_sub(1)?)?
            .as_ref()?
        else {
            return None;
        };
        let (body, cache, facts) = self.code.function_parts(frame.function);
        let site = cache
            .prop_sites_slice(facts, body.paths.len())
            .get(path.index())?
            .get();
        let mask = PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE;
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & mask) != (self.fast_frame_scope(frame) | PropSite::PROP_WRITABLE)
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return None;
        }
        let source = self
            .registers
            .stored_at(frame.base() + src.index())?
            .as_ref()?;
        if site.scope_flags & PropSite::PROP_UNTYPED == 0
            && !site.type_mask.intersects(crate::types::own_type(source))
        {
            return None;
        }
        let value = phera_jit::duplicate_for_return(source)?;
        let old = object
            .write_slot_plain_fast(
                site.slot.into(),
                value,
                site.scope_flags & PropSite::PROP_FILLS_MISSING != 0,
            )
            .ok()?;
        drop(old);
        Some(())
    }

    /// Borrow the live base for the entire lookup. Missing keys are silent
    /// only in quiet/isset mode. References, conversions, hooks and lazy
    /// initialization must run at the original PHP instruction.
    fn jit_dimension(&self, position: Position, op: Instruction) -> Option<Value> {
        use phera_bytecode::{FetchMode, PathBase, Step};
        let frame = position.frame;
        let (id, mode) = match op {
            Instruction::Fetch { path, mode, .. } => (path, mode),
            Instruction::IssetPath { path, .. } => (path, FetchMode::Isset),
            _ => return None,
        };
        let (body, cache, facts) = self.code.function_parts(frame.function);
        let path = body.paths.get(id.index())?;
        let read = |r: Reg| {
            if r.index() >= body.parameters.len() {
                return None;
            }
            self.registers.stored_at(frame.base() + r.index())?.as_ref()
        };
        let lookup = |mut value: &Value, keys: &[Step]| {
            if keys.len() > 3 {
                return None;
            }
            for step in keys {
                let (Step::Index(reg), Value::Array(array)) = (step, value) else {
                    return None;
                };
                let Some(element) = phera_value::KeyRef::of(read(*reg)?)?.get(array) else {
                    return match op {
                        Instruction::IssetPath { .. } => Some(Value::Bool(false)),
                        _ if mode != FetchMode::Read => Some(Value::Null),
                        _ => None,
                    };
                };
                value = element;
            }
            if value.is_reference() {
                return None;
            }
            let present = !matches!(value, Value::Null);
            match op {
                Instruction::IssetPath { .. } => Some(Value::Bool(present)),
                // Expression lowering only tests the null tag.
                _ if mode == FetchMode::Isset => Some(if present {
                    Value::Bool(true)
                } else {
                    Value::Null
                }),
                _ => phera_jit::duplicate_for_return(value),
            }
        };
        match (path.base, path.steps.as_slice()) {
            (PathBase::Register(base), keys) => lookup(read(base)?, keys),
            (PathBase::NamedStaticProperty { .. }, keys) => self.with_static_property(
                frame.function,
                path,
                self.caller_scope_index(position),
                || self.current_context()?.called_index(),
                |v| lookup(v, keys),
            ),
            (PathBase::This { .. }, [Step::Property(_), keys @ ..])
                if frame.kind() == CallKind::Method =>
            {
                let Value::Object(object) = self
                    .registers
                    .stored_at(frame.base().checked_sub(1)?)?
                    .as_ref()?
                else {
                    return None;
                };
                let site = cache
                    .prop_sites_slice(facts, body.paths.len())
                    .get(id.index())?
                    .get();
                let mask = PropSite::SCOPE_MASK | PropSite::PROP_READABLE;
                if !site.holds_for(object, true)
                    || site.scope_flags & mask
                        != PropSite::scope_bits(facts.class()) | PropSite::PROP_READABLE
                    || self.classes.has_lazy_objects && object.lazy().is_some()
                {
                    return None;
                }
                object.with_properties(|props| {
                    lookup(
                        props.slot_entry_fast(usize::from(site.slot))?.as_ref()?,
                        keys,
                    )
                })?
            }
            _ => None,
        }
    }

    /// The same site guards as fetch_prop_fast. A region writes no objects
    /// and never calls PHP, so a plain slot is invariant until exit.
    fn jit_property(
        &self,
        position: Position,
        op: Instruction,
        planned: Option<u16>,
    ) -> Option<(u16, Value)> {
        let Instruction::FetchProp {
            path,
            object,
            is_this,
            ..
        } = op
        else {
            return self.jit_dimension(position, op).map(|value| (0, value));
        };
        let frame = position.frame;
        let receiver = if is_this {
            if frame.kind() == CallKind::Function {
                return None;
            }
            frame.base().checked_sub(1)?
        } else {
            frame.base() + object.index()
        };
        let Value::Object(object) = self.registers.stored_at(receiver)?.as_ref()? else {
            return None;
        };
        let (body, cache, facts) = self.code.function_parts(frame.function);
        let site = cache
            .prop_sites_slice(facts, body.paths.len())
            .get(path.index())?
            .get();
        let expected = self.fast_frame_scope(frame) | PropSite::PROP_READABLE;
        if site.class != SiteRecord::address(&object.class)
            || site.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE) != expected
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return None;
        }
        let slot = planned.unwrap_or(site.slot);
        if site.slot != slot {
            return None;
        }
        Some((slot, Self::jit_slot(object, slot)?))
    }

    fn jit_slot(object: &phera_value::Object, slot: u16) -> Option<Value> {
        object.with_properties(|properties| {
            let value = properties.slot_entry_fast(slot as usize)?.as_ref()?;
            phera_jit::duplicate_for_return(value)
        })?
    }
}

impl Machine<'_> {
    /// Resolve a complete, side-effect-free forwarding expression. Only an
    /// already owned object can become the next receiver. No temporary is
    /// consumed and no PHP frame is prepared during these checks.
    fn jit_projection(
        &self,
        position: Position,
        plan: phera_jit::Projection,
        sealed: Option<&phera_bytecode::Code>,
    ) -> Option<phera_jit::Projected> {
        use phera_jit::Projected;
        if position.ip != 0
            || !self.may_skip_frame::<true>()
            || self.stack.depth() >= self.frame_limit
        {
            return None;
        }
        let frame = position.frame;
        let caller = frame.function;
        let body = self.code.function(caller);
        let code = &body.instructions;
        let end = code
            .strip_suffix(&[Instruction::ReturnNull])
            .unwrap_or(code)
            .len()
            .checked_sub(1)?;
        let read = |reg: Reg| {
            self.registers
                .stored_at(frame.base() + reg.index())?
                .as_ref()
        };
        let mut intermediate = None;
        for ip in [Some(0), plan.second]
            .into_iter()
            .flatten()
            .map(usize::from)
        {
            let last = ip != 0 || plan.second.is_none();
            let after = if last { end } else { usize::from(plan.second?) };
            let (target, receiver, argument) = match *code.get(ip)? {
                Instruction::CallMethod { site, dst, .. } => {
                    let site = body.method_sites.get(site.index())?;
                    if site.after.index() != after || (!last && read(dst).is_some()) {
                        return None;
                    }
                    let value = if let Some(value) = intermediate.as_ref() {
                        if site.this {
                            return None;
                        }
                        value
                    } else if site.this && frame.kind() == CallKind::Method {
                        self.registers
                            .stored_at(frame.base().checked_sub(1)?)?
                            .as_ref()?
                    } else if !site.this && !site.receiver_taken {
                        read(site.receiver)?
                    } else {
                        return None;
                    };
                    let Value::Object(object) = value else {
                        return None;
                    };
                    if self.classes.has_lazy_objects && object.lazy().is_some() {
                        return None;
                    }
                    let target = self.direct_named_method(caller, site.method, object)?;
                    let argument = match *body.site_arguments.get(site.argument_range())? {
                        [] => None,
                        [SiteArgument::Local(reg)] => Some(read(reg)?),
                        _ => return None,
                    };
                    (target, Some(value), argument)
                }
                Instruction::InitStaticCall { .. } if ip == 0 => {
                    // Without a bound receiver only an actual static
                    // method can pass. In particular self::instance()
                    // must retain the caller's PHP frame.
                    let (target, _) = self.jit_static_target(caller, ip, false, || {
                        self.current_context()?.called_index()
                    })?;
                    let argument = match code.get(1)? {
                        Instruction::SendLocal { local } => Some(read(*local)?),
                        Instruction::Call { .. } => None,
                        _ => return None,
                    };
                    (target, None, argument)
                }
                _ => return None,
            };
            if ip == 0
                && sealed
                    .is_some_and(|t| self.code.facts(target).instructions.as_ptr() != t.as_ptr())
            {
                return None;
            }
            let result = self.jit_projected_leaf(target, receiver, argument)?;
            if last {
                return Some(result);
            }
            let Projected::Return(value @ Value::Object(_)) = result else {
                return None;
            };
            intermediate = Some(value);
        }
        None
    }

    fn jit_projected_leaf(
        &self,
        target: FunctionIndex,
        receiver: Option<&Value>,
        arg: Option<&Value>,
    ) -> Option<phera_jit::Projected> {
        use crate::function_facts::FunctionLeaf as Leaf;
        use phera_bytecode::{PathBase, Step as PathStep};
        use phera_jit::{Projected, duplicate_for_return};
        self.jit_plain_target(target)?;
        let (body, cache, facts) = self.code.function_parts(target);
        if facts.parameters != u16::from(arg.is_some())
            || facts.required != facts.parameters
            || !facts.takes_values_only()
            || body.returns_reference
            || body.is_generator
            || body.captures != 0
            || body.observes_arguments
            || body.dynamic_scope
            || !body.handlers.is_empty()
        {
            return None;
        }
        if let Some(arg) = arg
            && (arg.is_reference()
                || facts.is_typed(0)
                    && !self
                        .code
                        .parameter_masks(target)
                        .first()?
                        .intersects(crate::types::own_type(arg)))
        {
            return None;
        }
        let value = match facts.leaf {
            Leaf::ReturnParam(0) => duplicate_for_return(arg?)?,
            Leaf::ReturnBool(v) => Value::Bool(v),
            Leaf::ReturnInt(v) => Value::Int(v.into()),
            Leaf::ReturnExplicitNull => Value::Null,
            Leaf::ReturnConst(id) => duplicate_for_return(cache.constants.get(id.index())?)?,
            Leaf::ReturnThisProp(path) | Leaf::ReturnIsset(path) => {
                let Value::Object(object) = receiver? else {
                    return None;
                };
                let class = object
                    .class
                    .as_any()
                    .downcast_ref::<crate::classes::Class>()?;
                let table = class.property_table();
                let path = body.paths.get(path.index())?;
                let (PathBase::This { .. }, [PathStep::Property(name), rest @ ..]) =
                    (path.base, path.steps.as_slice())
                else {
                    return None;
                };
                let prop = table.resolve(self.code.unit_prop_key(target, *name), facts.class())?;
                if table.has_native_props()
                    || !prop.visible_to(facts.class(), self.classes)
                    || !prop.is_plain_readable()
                {
                    return None;
                }
                let slot = u16::try_from(prop.slot()).ok()?;
                match (facts.leaf, rest) {
                    (Leaf::ReturnThisProp(_), []) => Self::jit_slot(object, slot)?,
                    (Leaf::ReturnIsset(_), [PathStep::Index(Reg(0))]) => {
                        if facts.return_mask.is_some_and(|mask| {
                            !mask.intersects(TypeMask::TRUE) || !mask.intersects(TypeMask::FALSE)
                        }) {
                            return None;
                        }
                        let key = phera_value::KeyRef::of(arg?)?;
                        return object.with_properties(|props| {
                            let Value::Array(array) =
                                props.slot_entry_fast(usize::from(slot))?.as_ref()?
                            else {
                                return None;
                            };
                            Some(Projected::Isset(match key.get(array) {
                                Some(v) => duplicate_for_return(v)?,
                                None => Value::Null,
                            }))
                        })?;
                    }
                    _ => return None,
                }
            }
            _ => {
                let code = body
                    .instructions
                    .strip_suffix(&[Instruction::ReturnNull])
                    .unwrap_or(&body.instructions);
                if matches!(code, [Instruction::FetchThis {dst}, Instruction::Return {src}] if dst == src)
                {
                    duplicate_for_return(receiver?)?
                } else {
                    let Value::Int(lhs) = arg? else {
                        return None;
                    };
                    let UnaryBody::Arithmetic(op, rhs) = self.jit_unary(target)? else {
                        return None;
                    };
                    return Some(Projected::Arithmetic {
                        lhs: *lhs,
                        encoded: phera_jit::method_operand(op, rhs)?,
                    });
                }
            }
        };
        if facts
            .return_mask
            .is_some_and(|mask| !mask.intersects(crate::types::own_type(&value)))
        {
            return None;
        }
        Some(Projected::Return(value))
    }

    /// Resolve a loop-invariant method without autoload, binding a new
    /// site, or reading a PHP argument. Only a literal or one checked
    /// operation can be substituted for the call during this slice.
    fn jit_scalar_method(&self, position: Position, ip: usize, op: Instruction) -> Option<i64> {
        if self.stack.depth() >= self.frame_limit || !self.may_skip_frame::<true>() {
            return None;
        }
        let frame = position.frame;
        let caller = frame.function;
        let facts = self.code.facts(caller);
        let call = phera_jit::scalar_call(facts.instructions.get(ip..)?)?;
        let target = match op {
            Instruction::InitStaticCall { .. } => {
                // Only a live, already resolved PHP site has passed the
                // trait, visibility, shadowing and compatible-$this checks.
                let this = frame.kind() == CallKind::Method
                    && matches!(
                        self.registers.stored_at(frame.base().checked_sub(1)?),
                        Some(Some(Value::Object(_)))
                    );
                self.jit_static_target(caller, ip, this, || self.current_context()?.called_index())?
                    .0
            }
            Instruction::InitMethodCall { receiver, method } => {
                let at = if phera_jit::this_call(&facts.instructions, position.ip, ip) {
                    if frame.kind() != CallKind::Method {
                        return None;
                    }
                    frame.base().checked_sub(1)?
                } else {
                    frame.base() + receiver.index()
                };
                let Value::Object(object) = self.registers.stored_at(at)?.as_ref()? else {
                    return None;
                };
                if self.classes.has_lazy_objects && object.lazy().is_some() {
                    return None;
                }
                self.direct_named_method(caller, method, object)?
            }
            _ => return None,
        };
        if call.arg.is_some() {
            self.jit_plain_target(target)?;
            let UnaryBody::Arithmetic(op, rhs) = self.jit_unary(target)? else {
                return None;
            };
            return phera_jit::method_operand(op, rhs);
        }
        self.jit_literal_method(target)
    }

    /// The function that a static call reaches, and whether it is a method
    /// that gets the caller's `$this`.
    fn jit_static_target(
        &self,
        caller: FunctionIndex,
        ip: usize,
        this: bool,
        called: impl Fn() -> Option<crate::classes::ClassIndex>,
    ) -> Option<(FunctionIndex, bool)> {
        use phera_bytecode::name_keys::{key_parent, key_self, key_static};
        if let Some(site) = self.jit_static_site(caller, ip, &called) {
            let instance = site.call.mode == crate::unit_caches::StaticCallMode::Instance;
            return (!instance || this).then_some((site.call.function, instance));
        }
        // Tier 2 can have run the loop without populating a static site.
        // Resolve only public, unshadowed user methods of live classes.
        let Instruction::InitStaticCall { class, method, .. } =
            *self.code.instructions(caller).get(ip)?
        else {
            return None;
        };
        let scope = self
            .code
            .facts(caller)
            .class()
            .map(|id| self.classes.class(id));
        let key = self.code.unit_symbol_key(caller, class);
        let relative = key == key_parent() || key == key_self();
        let class = if key == key_self() {
            scope?
        } else if key == key_parent() {
            scope?.parent.as_ref()?
        } else if key == key_static() {
            self.classes.class(called()?)
        } else {
            self.code.unit_symbol_class(caller, class, self.classes)?
        };
        if class.kind == phera_bytecode::ClassKind::Trait {
            return None;
        }
        let key = self.code.unit_symbol_key(caller, method);
        let packed = self.classes.method_table(class).get(key)?;
        if packed.is_abstract()
            || packed.visibility() != phera_bytecode::Visibility::Public
            || !(packed.is_static() || this && relative)
            || scope.is_some_and(|c| self.classes.method_table(c).private(key).is_some())
        {
            return None;
        }
        Some((packed.user_function()?, !packed.is_static()))
    }

    fn jit_static_site(
        &self,
        caller: FunctionIndex,
        ip: usize,
        called: impl Fn() -> Option<crate::classes::ClassIndex>,
    ) -> Option<crate::unit_caches::StaticSite> {
        use crate::unit_caches::StaticSite;
        let facts = self.code.facts(caller);
        let cache = self.code.unit_cache(facts);
        // Static sites are indexed by the instruction after the initializer.
        let at = cache.site_position(facts, ip + 1)?;
        let (last, before) = cache.static_sites_at(at)?;
        let scope = PropSite::scope_bits(facts.class());
        [Some(last), before.map(|s| s.get())]
            .into_iter()
            .flatten()
            .find(|site| {
                site.scope & !StaticSite::LATE == scope
                    && (site.scope & StaticSite::LATE == 0 || called() == Some(site.call.called))
            })
    }

    fn jit_plain_target(&self, target: FunctionIndex) -> Option<()> {
        let unit = self.code.unit(target);
        unit.function_metadata
            .get(self.code.local(target)?)?
            .declaration
            .attributes
            .is_empty()
            .then_some(())
    }

    fn jit_zero_arg(&self, target: FunctionIndex) -> Option<&[Instruction]> {
        self.jit_plain_target(target)?;
        let body = self.code.function(target);
        let facts = self.code.facts(target);
        if facts.parameters != 0
            || body.is_generator
            || body.returns_reference
            || !body.handlers.is_empty()
            || body.captures != 0
            || facts
                .return_mask
                .is_some_and(|m| !m.intersects(TypeMask::INT))
        {
            return None;
        }
        Some(
            body.instructions
                .strip_suffix(&[Instruction::ReturnNull])
                .unwrap_or(&body.instructions),
        )
    }

    fn jit_literal_method(&self, target: FunctionIndex) -> Option<i64> {
        match self.jit_zero_arg(target)? {
            [
                Instruction::LoadInt { dst, value },
                Instruction::Return { src },
            ] if dst == src => Some(i64::from(*value)),
            _ => None,
        }
    }

    /// A zero-argument method can itself combine literal-returning
    /// methods. Bind the pure expression once per loop slice. The stack
    /// limit counts nesting, the work budget counts all calls.
    fn jit_integer_expression(
        &self,
        target: FunctionIndex,
        object: &phera_value::Object,
    ) -> Option<(i64, u8)> {
        use Instruction as I;
        let [ops @ .., I::Return { src }] = self.jit_zero_arg(target)? else {
            return None;
        };
        if ops.len() > 16 {
            return None;
        }
        let mut values = [None; 8];
        let mut calls = 1;
        let mut ip = 0;
        while ip < ops.len() {
            let (dst, n) = match ops[ip] {
                I::LoadInt { dst, value } => (dst, i64::from(value)),
                I::InitStaticCall { .. } => {
                    let I::Call {
                        dst,
                        result: CallResult::Used,
                    } = *ops.get(ip + 1)?
                    else {
                        return None;
                    };
                    if self.stack.depth() + 2 > self.frame_limit {
                        return None;
                    }
                    let (nested, _) = self.jit_static_target(target, ip, true, || {
                        Some(
                            object
                                .class
                                .as_any()
                                .downcast_ref::<crate::classes::Class>()?
                                .index,
                        )
                    })?;
                    calls += 1;
                    ip += 1;
                    (dst, self.jit_literal_method(nested)?)
                }
                I::Binary { dst, op, lhs, rhs } => {
                    let a: i64 = (*values.get(lhs.index())?)?;
                    let b = (*values.get(rhs.index())?)?;
                    let v = match op {
                        BinaryOp::Add => a.checked_add(b)?,
                        BinaryOp::Subtract => a.checked_sub(b)?,
                        BinaryOp::Multiply => a.checked_mul(b)?,
                        _ => return None,
                    };
                    (dst, v)
                }
                I::Clear { reg } => {
                    *values.get_mut(reg.index())? = None;
                    ip += 1;
                    continue;
                }
                _ => return None,
            };
            *values.get_mut(dst.index())? = Some(n);
            ip += 1;
        }
        Some(((*values.get(src.index())?)?, calls))
    }
}

#[cfg(test)]
mod tests {
    use crate::Vm;
    use phera_extension_api::Registry;
    use std::sync::Arc;

    #[tokio::test]
    async fn warm_leaf_calls_recheck_the_frame_limit() {
        for expression in [
            "$o->get()",
            "$o->add($x)",
            "add($x)",
            "$o->add($x + 1)",
            "Boxed::plus($x + 1)",
        ] {
            let php = format!(
                r#"<?php
                class Boxed {{
                    public int $n = 9;
                    static function plus($x) {{ return $x+2; }}
                    function get() {{ return $this->n; }}
                    function add($x) {{ return $x + 1; }}
                }}
                function add($x) {{ return $x + 1; }}
                function readValue($o, $x) {{ return {expression}; }}
                function deeper($o) {{ return readValue($o, 3); }}
                $o = new Boxed;
                for ($i = 0; $i < 40; ++$i) {{ $v = readValue($o, $i); }}
                echo 'warm';
                echo deeper($o);
            "#
            );
            let unit = Arc::new(phera_compiler::compile(&php, "jit-limit.php").unwrap());
            let mut vm = Vm::new(Arc::new(Registry::new()));
            vm.frame_limit = 3;
            assert_ne!(vm.run(unit).await, 0, "{expression}");
            let output = String::from_utf8_lossy(&vm.output);
            assert!(
                output.starts_with("warm")
                    && output.contains("Maximum call stack depth of 3 exceeded"),
                "{expression}: {output}"
            );
        }
    }
}
