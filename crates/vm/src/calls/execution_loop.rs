//! The interpreter loop: simple instructions, direct calls and plain returns
//! on borrowed code and registers.
//!
//! ```php
//! function fib($n) { if ($n < 2) return $n; return fib($n - 1) + fib($n - 2); }
//! ```
//!
//! Every instruction of `fib` runs here without leaving the loop: the
//! comparison and arithmetic in `fast::scalar_step`, the two calls in
//! [`enter_direct`], the returns in [`leave_plain`]. The loop borrows the code
//! table, the call stack and the registers, three separate fields of the VM,
//! so it needs no owner of the code and no `&mut Vm`. Anything that needs
//! more (a warning, a method, an exception) stops the loop with
//! [`LoopExit::Slow`]; the VM runs that one instruction through
//! `Vm::execute` and starts the loop again where the frame now is.

mod debug_step;

use std::cell::Cell;

use phera_bytecode::{BinaryOp, Instruction, MethodSite, Reg, SiteArgument, Target};
use phera_extension_api::NativeError;
use phera_value::Value;

use crate::Vm;
use crate::calls::call_stack::CallStack;
use crate::calls::frame::Frame;
use crate::calls::prepared_call::CallKind;
use crate::calls::registers::{Registers, WINDOW};
use crate::classes::ClassTable;
use crate::code_table::{CodeTable, FunctionIndex};
use crate::fast::{ScalarStep, array_index_step, assign_literal, scalar_step};
use crate::unit_caches::{PropSite, SiteRecord};

/// How many loop rounds or calls a script may run before it lets other tasks
/// on the same thread have a turn.
///
/// Handing over is not free: the scheduler asks the operating system whether
/// any socket or timer is ready, which is a system call. At 4,096 that cost
/// 15 percent of a plain loop's time. 65,536 loop rounds are about a
/// millisecond, which is still far shorter than anyone waiting for a response
/// can notice.
pub(crate) const YIELD_AFTER_STEPS: usize = 65_536;

/// Why the async shell got control back.
pub(crate) enum BatchExit {
    /// An instruction that must be awaited (an include, a checked return).
    Instruction(Instruction),
    /// A prepared call to a native function, whose result goes to this register.
    NativeCall(Reg),
    /// A synchronous native call needs a PHP property getter to finish.
    NativeView(Reg, Box<NativeError>),
    /// A synchronous reflection method needs a PHP hook or lazy initializer to finish.
    NativeMethodHook(Reg, Box<(NativeError, std::rc::Rc<crate::classes::Method>)>),
    /// A prepared PHP call whose weak string argument may invoke __toString.
    BindCall(Reg),
    /// A comparison reached an object whose __toString must run.
    Compare(crate::string_comparison::PendingComparison),
    /// An undefined operand can run PHP before the other operand is read.
    UndefinedBinary {
        op: BinaryOp,
        dst: Reg,
        lhs: Reg,
        rhs: Reg,
    },
    /// A compare-and-branch with an undefined operand: warn, then decide.
    UndefinedBinaryBranch {
        op: BinaryOp,
        lhs: Reg,
        rhs: Reg,
        target: Target,
        when: bool,
    },
    /// A pending string comparison whose result decides a branch.
    CompareBranch {
        pending: crate::string_comparison::PendingComparison,
        target: Target,
        when: bool,
    },
    /// The frame that native code called has returned this value.
    Returned(Value),
    /// A PHP yield published a suspension for the generator driver.
    GeneratorSuspended,
    /// The work budget is spent; other tasks get a turn.
    Yield,
    /// Output or diagnostics queued a callback, which must run now.
    Handlers,
    Destructors,
    /// The first generator changed which deferred work this request can queue.
    GeneratorTracking,
}

/// Why the loop stopped. Small enough to be returned in registers.
enum LoopExit {
    /// This instruction needs the VM; the frame's position is published.
    Slow(Instruction),
    Yield,
    /// A call or return released an object whose destructor is due; the
    /// frame that runs next is current, with its position stored.
    Destructors,
    /// The instruction pointer left the function's code.
    Invalid,
}

/// The parts of the VM the loop borrows, and its counters.
/// A value the loop hands to the batch loop when it leaves as if yielding
/// (see `CallStack::handed_back`).
pub(crate) enum HandedBack {
    /// The function native code called returned it (`Machine::leave_to_native`).
    Native(Value),
    /// A callback of a native loop returned it (`Machine::leave_to_native_loop`).
    NativeLoop(Value),
    /// A lean native call ran in the loop and raised something for the VM
    /// to publish (`calls::lean_natives`).
    Lean(Box<crate::calls::lean_natives::LeanReplay>),
}

pub(super) struct Machine<'a> {
    pub(super) code: &'a CodeTable,
    pub(super) classes: &'a mut ClassTable,
    pub(super) stack: &'a mut CallStack,
    pub(super) registers: &'a mut Registers,
    pub(super) fast_stack: &'a mut Option<Box<crate::fast_tier::FastStack>>,
    /// Loop rounds and calls since the last hand-over.
    pub(super) work: usize,
    /// Instructions run, for `Vm::executed_instructions`: counted by the
    /// loop only when `Vm::count_instructions` is set (`run`'s `COUNT`).
    executed: u64,
    /// The depth at which the function that native code called returns.
    pub(super) stop: usize,
    pub(super) frame_limit: usize,
    /// The request's object ids, which say whether a destructor is due.
    pub(super) ids: &'a phera_value::ObjectIds,
    /// The native functions, for the parameters of a lean native call.
    pub(super) registry: &'a phera_extension_api::Registry,
    /// The request's evaluated class constants, read by the loop's
    /// class constant reads.
    pub(super) class_states: &'a crate::classes::class_state::ClassStates,
    /// The request's validated enum cases, read by class constants and
    /// `Enum::from`/`Enum::tryFrom`.
    pub(super) enum_cases: &'a crate::classes::enums::EnumCases,
    /// The request's global variables that no frame holds, read by
    /// `global $name`.
    pub(super) globals: &'a crate::globals::Globals,
    /// The constant table's epoch: which cached constant reads still hold.
    pub(super) constant_epoch: u64,
    /// Borrowed lazily only when `Assign` targets an actual PHP reference,
    /// avoiding a `RefCell::borrow()` on every `run_batch_loop` iteration.
    pub(super) property_references:
        &'a std::cell::RefCell<crate::reference_holders::ReferenceHolders>,
    /// Active `finally` continuations for in-loop non-throwing `FinallyCall` /
    /// `FinallyReturn` / `FinallyDiscard` without exiting to `Vm::execute`.
    pub(super) finally_stack: &'a mut Vec<crate::finally::SavedFinally>,
    /// The request's `__get`/`__set`/`__isset`/`__unset` recursion guards:
    /// a `__get` the loop enters pushes one, its return pops it (see
    /// `calls::fast_magic`).
    pub(super) property_guards: &'a mut Vec<crate::magic_properties::PropertyGuard>,
    /// Objects whose typed properties were `unset()`, which a clone copies
    /// (`Vm::copy_unset_properties`); the loop's clone leaves those to the VM.
    pub(super) unset_typed_properties:
        &'a foldhash::HashMap<u32, crate::magic_properties::UnsetProperties>,
    /// The property sites of the function the last property op ran in, so
    /// that the next op in the same function does not look them up. `None`
    /// until a property op runs: a loop is entered for every slow
    /// instruction (each step of a generator, for one), and an empty table
    /// costs one store there.
    pub(super) prop_sites: Option<(FunctionIndex, &'a [Cell<PropSite>])>,
    /// What decides whether `echo` in Tier 2 may collect its output; `None`
    /// under the debugger, which sees every write.
    pub(super) echo: Option<crate::output::EchoGate<'a>>,
    /// The method sites of the function the last method call ran in, kept
    /// as [`Machine::prop_sites`] is.
    pub(super) method_sites: Option<MethodSiteTables<'a>>,
    /// The request's extension state, for a lean native call
    /// (`calls::lean_natives`).
    pub(super) state: &'a mut phera_extension_api::RequestState,
    /// The request's INI settings, for a lean native call.
    pub(super) ini: crate::ini::IniView<'a>,
    /// Whose arguments the calls here pass: PHP's, unless the VM runs the
    /// loop for a callback or an attribute (see `Vm::strict_types`).
    pub(super) argument_origin: crate::calls::callback_binding::ArgumentOrigin,
}

/// A function's method call sites, their arguments and their records.
#[derive(Clone, Copy)]
pub(super) struct MethodSiteTables<'a> {
    pub(super) function: FunctionIndex,
    pub(super) sites: &'a [MethodSite],
    pub(super) arguments: &'a [SiteArgument],
    pub(super) records: &'a [Cell<SiteRecord>],
}

impl<'a> Machine<'a> {
    /// The property sites of `function` (see [`Machine::prop_sites`]).
    #[inline(always)]
    pub(super) fn prop_sites_of(&mut self, function: FunctionIndex) -> &'a [Cell<PropSite>] {
        match self.prop_sites {
            Some((cached, sites)) if cached == function => sites,
            _ => {
                let (body, cache, facts) = self.code.function_parts(function);
                let sites = cache.prop_sites_slice(facts, body.paths.len());
                self.prop_sites = Some((function, sites));
                sites
            }
        }
    }

    /// The method sites of `function` (see [`Machine::method_sites`]).
    #[inline(always)]
    pub(super) fn method_sites_of(&mut self, function: FunctionIndex) -> MethodSiteTables<'a> {
        match self.method_sites {
            Some(tables) if tables.function == function => tables,
            _ => {
                let (body, cache, facts) = self.code.function_parts(function);
                let tables = MethodSiteTables {
                    function,
                    sites: &body.method_sites,
                    arguments: &body.site_arguments,
                    records: cache.site_records_slice(facts, body.method_sites.len()),
                };
                self.method_sites = Some(tables);
                tables
            }
        }
    }
}

/// Where the loop is: which function, its registers, its next instruction.
#[derive(Clone, Copy)]
pub(crate) struct Position {
    pub(crate) frame: Frame,
    pub(crate) ip: usize,
}

impl Vm {
    /// Run frames until an instruction needs the async shell, the work budget
    /// is spent, or the frame at depth `stop` has returned.
    pub(crate) fn run_batch(
        &mut self,
        stop: usize,
        work: &mut usize,
    ) -> Result<BatchExit, NativeError> {
        let exit = if self.generator_releases.is_some() {
            self.run_batch_loop::<true>(stop, work)
        } else {
            self.run_batch_loop::<false>(stop, work)
        }?;
        if matches!(exit, BatchExit::Yield) || *work >= YIELD_AFTER_STEPS {
            *work = 0;
            self.check_execution_time()?;
        }
        Ok(exit)
    }

    #[inline(never)]
    fn run_batch_loop<const TRACK_GENERATORS: bool>(
        &mut self,
        stop: usize,
        work: &mut usize,
    ) -> Result<BatchExit, NativeError> {
        let count_instructions = self.count_instructions;
        let web_dev = self.web_diagnostics_dev();
        loop {
            let constant_epoch = self.constants.epoch();
            let mut machine = Machine {
                code: &self.code,
                classes: &mut self.classes,
                stack: &mut self.call_stack,
                registers: &mut self.registers,
                fast_stack: &mut self.fast_stack,
                work: *work,
                executed: 0,
                stop,
                frame_limit: self.frame_limit,
                ids: &self.object_ids,
                registry: &self.registry,
                class_states: &self.class_states,
                enum_cases: &self.enum_cases,
                globals: &self.globals,
                constant_epoch,
                property_references: &self.property_references,
                finally_stack: &mut self.finally_stack,
                property_guards: &mut self.property_guards,
                unset_typed_properties: &self.unset_typed_properties,
                echo: Some(crate::output::EchoGate {
                    reporter: &self.diagnostic_reporter,
                    output: &self.output_writer,
                }),
                prop_sites: None,
                method_sites: None,
                state: &mut self.state,
                ini: crate::ini::IniView::new(&self.registry, &self.ini_overrides, web_dev),
                argument_origin: self.argument_origin,
            };
            // While no live object has a destructor due, no release can
            // make one due, and the loop is the plain one (see
            // `crate::destructors`). Making such an object leaves the loop,
            // so the next batch is guarded.
            let exit = if count_instructions {
                machine.run_counted(self.object_ids.has_due())
            } else if self.object_ids.has_due() {
                machine.run_guarded()
            } else {
                machine.run::<false, false>()
            };
            *work = machine.work;
            self.executed_instructions += machine.executed;
            if self
                .fast_stack
                .as_deref()
                .is_some_and(|fast_stack| !fast_stack.scratch.echo.is_empty())
            {
                self.write_fast_echo();
            }
            let instruction = match exit {
                LoopExit::Slow(instruction) => instruction,
                LoopExit::Yield => {
                    match self.call_stack.handed_back.take() {
                        Some(HandedBack::NativeLoop(value)) => {
                            // The built-in's next step (`calls::native_loops`).
                            self.resume_native_loop(value)?;
                            if self.destructors_due() {
                                return Ok(BatchExit::Destructors);
                            }
                            if self.pending_callbacks
                                || (TRACK_GENERATORS && self.generator_releases_pending())
                            {
                                return Ok(BatchExit::Handlers);
                            }
                            continue;
                        }
                        Some(HandedBack::Native(value)) => return Ok(BatchExit::Returned(value)),
                        Some(HandedBack::Lean(replay)) => {
                            *work += 1;
                            if let Some(exit) = self.replay_lean(replay)? {
                                return Ok(exit);
                            }
                            if self.destructors_due() {
                                return Ok(BatchExit::Destructors);
                            }
                            if self.pending_callbacks
                                || (TRACK_GENERATORS && self.generator_releases_pending())
                            {
                                return Ok(BatchExit::Handlers);
                            }
                            if *work >= YIELD_AFTER_STEPS {
                                *work = 0;
                                return Ok(BatchExit::Yield);
                            }
                            continue;
                        }
                        None => return Ok(BatchExit::Yield),
                    }
                }
                LoopExit::Destructors => return Ok(BatchExit::Destructors),
                LoopExit::Invalid => return Err(internal_error!("invalid IP")),
            };
            let exit = match instruction {
                // A call of a native function goes straight to it: the
                // general handler would only find that out and come here.
                // Under `TRACK_GENERATORS == true`, keep `PreparedCallee::General`
                // on `Vm::call::<true>` so synchronous `Generator::send()` stays
                // in the batch loop, while lean `PreparedCallee::Native(_)` and
                // `CallNativeDirect` still take the fast path (line 255 checks
                // `generator_releases_pending()` immediately after).
                Instruction::Call { dst, .. }
                    if (!TRACK_GENERATORS && self.calls_plain_native())
                        || (TRACK_GENERATORS && self.calls_lean_native()) =>
                {
                    *work += 1;
                    self.call_lean_native(dst)
                }
                Instruction::CallNativeDirect {
                    function,
                    args,
                    count,
                    dst,
                    ..
                } => {
                    *work += 1;
                    self.call_native_direct(function, args, count, dst)
                }
                _ => {
                    // The VM's handlers need the description of a lean
                    // native record (see `calls::native_calls`).
                    if self.call_stack.last_call().is_some_and(|call| {
                        matches!(
                            call.callee,
                            crate::calls::prepared_call::PreparedCallee::Native(_)
                        )
                    }) {
                        self.describe_native_call(&instruction);
                    }
                    self.execute::<TRACK_GENERATORS>(instruction, stop, work)
                }
            };
            if let Some(exit) = exit? {
                return Ok(exit);
            }
            if self.destructors_due() {
                return Ok(BatchExit::Destructors);
            }
            if self.pending_callbacks || (TRACK_GENERATORS && self.generator_releases_pending()) {
                return Ok(BatchExit::Handlers);
            }
            if *work >= YIELD_AFTER_STEPS {
                *work = 0;
                return Ok(BatchExit::Yield);
            }
        }
    }
}

impl Vm {
    /// Whether the innermost prepared call is to native code that needs no
    /// argument expansion first (a magic `__call` does).
    #[inline]
    fn calls_plain_native(&self) -> bool {
        use crate::calls::prepared_call::PreparedCallee;
        self.call_stack.last_call().is_some_and(|call| {
            matches!(
                call.callee,
                PreparedCallee::General | PreparedCallee::Native(_)
            ) && !call
                .flags
                .contains(crate::calls::prepared_call::CallFlags::MAGIC)
        })
    }

    /// Lean native function call only (never `Generator::send()` or other
    /// `PreparedCallee::General` methods).
    #[inline]
    fn calls_lean_native(&self) -> bool {
        use crate::calls::prepared_call::PreparedCallee;
        self.call_stack.last_call().is_some_and(|call| {
            matches!(call.callee, PreparedCallee::Native(_))
                && !call
                    .flags
                    .contains(crate::calls::prepared_call::CallFlags::MAGIC)
        })
    }
}

impl<'a> Machine<'a> {
    /// The loop while some object has a destructor due. Kept out of line,
    /// so that it does not change how the plain loop compiles.
    #[cold]
    #[inline(never)]
    fn run_guarded(&mut self) -> LoopExit {
        self.run::<true, false>()
    }

    /// The loop that counts every instruction it runs, for
    /// `PHERA_INSTRUCTION_COUNT`. Out of line, as `run_guarded` is: the
    /// plain loop keeps no counter.
    #[cold]
    #[inline(never)]
    fn run_counted(&mut self, guarded: bool) -> LoopExit {
        if guarded {
            self.run::<true, true>()
        } else {
            self.run::<false, true>()
        }
    }

    /// Unified interpreter loop: scalar instructions, inline property sites,
    /// direct calls, monomorphic method calls, and plain returns run inside
    /// one `'frames` loop with `ip`, `work`, and 1-entry inline site caches
    /// kept in registers across calls and returns.
    ///
    /// `COUNT` counts the instructions run into `executed`; the plain loop
    /// (`COUNT == false`) has no counter at all.
    fn run<const GUARDED: bool, const COUNT: bool>(&mut self) -> LoopExit {
        let [.., frame] = self.stack.frames() else {
            return LoopExit::Invalid;
        };
        let mut frame = *frame;
        let mut ip = frame.ip();
        let mut facts = self.code.facts(frame.function);
        if !GUARDED
            && facts.fast_candidate != crate::function_facts::FastCandidate::None
            && !facts.fast_disabled.get()
        {
            match self.try_run_fast_chain(Position { frame, ip }) {
                Ok(next) => {
                    frame = next.frame;
                    ip = next.ip;
                    facts = self.code.facts(frame.function);
                }
                Err(exit) => return exit,
            }
        }
        let mut executed: u64 = 0;
        let mut work = self.work;

        'frames: loop {
            let instructions: &'a [Instruction] = &facts.instructions;
            let windowed = facts.registers as usize <= WINDOW;

            let non_simple: &'a Instruction = if !windowed {
                match instructions.get(ip) {
                    Some(instruction) => {
                        ip += 1;
                        if COUNT {
                            executed += 1;
                        }
                        instruction
                    }
                    None => {
                        self.executed += executed;
                        self.work = work;
                        self.publish(ip);
                        return LoopExit::Invalid;
                    }
                }
            } else {
                let Some(slots) = self.registers.window_at(frame.base()) else {
                    self.executed += executed;
                    self.work = work;
                    self.publish(ip);
                    return LoopExit::Invalid;
                };
                loop {
                    let Some(instruction) = instructions.get(ip) else {
                        self.executed += executed;
                        self.work = work;
                        self.publish(ip);
                        return LoopExit::Invalid;
                    };
                    let previous = ip;
                    ip += 1;
                    if COUNT {
                        executed += 1;
                    }
                    let step = match scalar_step::<GUARDED, _>(instruction, slots, &mut ip) {
                        ScalarStep::Fallback => match *instruction {
                            Instruction::FetchIndex {
                                dst,
                                base,
                                index,
                                mode,
                                ..
                            } => array_index_step::<GUARDED, _>(dst, base, index, mode, slots),
                            _ => ScalarStep::Fallback,
                        },
                        complete => complete,
                    };
                    if step == ScalarStep::Fallback {
                        break instruction;
                    }
                    // Only the guarded loop's writes answer `Released`: freeing
                    // what a register held may have queued a destructor.
                    if GUARDED && step == ScalarStep::Released && self.ids.has_doomed() {
                        self.executed += executed;
                        self.work = work;
                        self.publish(ip);
                        return destructors_due();
                    }
                    // Only backward jumps count as work; comparing positions
                    // also covers fused compare-and-branch instructions.
                    if ip <= previous {
                        work += 1;
                        if work >= YIELD_AFTER_STEPS {
                            self.executed += executed;
                            self.work = 0;
                            self.publish(ip);
                            return LoopExit::Yield;
                        }
                    }
                }
            };

            let step = self.step::<GUARDED>(non_simple, Position { frame, ip }, &mut work);

            match step {
                Step::Done(next_ip) => {
                    if GUARDED && self.ids.has_doomed() {
                        self.executed += executed;
                        self.work = work;
                        self.publish(next_ip);
                        return destructors_due();
                    }
                    ip = next_ip;
                }
                Step::Switched(next) => {
                    if GUARDED && self.ids.has_doomed() {
                        self.executed += executed;
                        self.work = work;
                        return destructors_due();
                    }
                    let same_function = next.frame.function == frame.function
                        && next.frame.kind() != CallKind::Closure;
                    frame = next.frame;
                    ip = next.ip;
                    if !same_function {
                        facts = self.code.facts(frame.function);
                        if !GUARDED && !facts.fast_disabled.get() {
                            let fc = facts.fast_candidate;
                            if fc >= crate::function_facts::FastCandidate::EntryLoop
                                && (fc == crate::function_facts::FastCandidate::All || ip == 0)
                            {
                                self.executed += executed;
                                executed = 0;
                                self.work = work;
                                match self.try_run_fast_chain(Position { frame, ip }) {
                                    Ok(after) => {
                                        frame = after.frame;
                                        ip = after.ip;
                                        work = self.work;
                                        facts = self.code.facts(frame.function);
                                    }
                                    Err(exit) => return exit,
                                }
                            }
                        }
                    }
                }
                Step::Slow => {
                    self.executed += executed;
                    self.work = work;
                    self.publish(ip);
                    return LoopExit::Slow(*non_simple);
                }
                Step::Yield => {
                    self.executed += executed;
                    self.work = work;
                    return LoopExit::Yield;
                }
            }
            continue 'frames;
        }
    }

    /// The arms of [`Machine::step`] that the routes rarely run: kept out of
    /// its line, so that `step`, which `run` inlines, stays small (see the
    /// rule for `step`'s arms in `LOOP-PLAN.md`).
    #[inline(never)]
    fn cold_step<const GUARDED: bool>(
        &mut self,
        instruction: Instruction,
        position: Position,
    ) -> Step {
        let base = position.frame.base();
        let mut ip = position.ip;
        match instruction {
            Instruction::IterNext { iter, value, end } if position.frame.has_extras() => {
                let Some(extras) = self.stack.current_extras_present() else {
                    return Step::Slow;
                };
                let iterators = &mut extras.iterators;
                let slots = self.registers.tail_mut(base);
                match crate::iteration::snapshot_step(iter, value, end, iterators, slots, &mut ip) {
                    true => Step::Done(ip),
                    false => Step::Slow,
                }
            }
            Instruction::IterNextKeyed {
                iter,
                key,
                value,
                end,
            } if position.frame.has_extras() => {
                if !GUARDED
                    && let Some(step) =
                        self.try_keyed_add_loop(iter, (key, value), end, position, &mut ip)
                {
                    return step;
                }
                let Some(extras) = self.stack.current_extras_present() else {
                    return Step::Slow;
                };
                let iterators = &mut extras.iterators;
                let slots = self.registers.tail_mut(base);
                match crate::iteration::keyed_step(
                    iter,
                    (key, value),
                    end,
                    iterators,
                    slots,
                    &mut ip,
                ) {
                    true => Step::Done(ip),
                    false => Step::Slow,
                }
            }
            Instruction::AppendLocal { local, src } => {
                self.write_native_dimension(position, local, None, src)
            }
            Instruction::InitStaticCall {
                class,
                method,
                binding,
            } => self.prepare_static::<GUARDED>(position, (class, method), binding),
            Instruction::StaticCall {
                class,
                method,
                binding,
            } => self.prepare_dynamic_static::<GUARDED>(position, class, method, binding),
            Instruction::CheckType { local, ty } => self.check_type(position, local, ty),
            Instruction::New { class } => self.new_object::<GUARDED>(position, class),
            Instruction::Clone {
                dst,
                src,
                with: None,
            } if !GUARDED => self.clone_object(position, dst, src),
            Instruction::InitDynamicCall { callee } => self.prepare_closure(position, callee),
            Instruction::FinallyCall {
                state,
                target,
                reason,
            } => {
                let target_ip = target.index();
                if target_ip <= self.code.instructions(position.frame.function).len() {
                    self.finally_stack.push(crate::finally::SavedFinally {
                        frame_base: base,
                        state,
                        start: target_ip,
                        continuation: crate::finally::Continuation::Resume {
                            target: position.ip,
                            reason,
                        },
                    });
                    Step::Done(target_ip)
                } else {
                    Step::Slow
                }
            }
            Instruction::FinallyReturn { state } => {
                if let Some(last) = self.finally_stack.last()
                    && last.frame_base == base
                    && last.state == state
                    && let crate::finally::Continuation::Resume { target, .. } = last.continuation
                    && target <= self.code.instructions(position.frame.function).len()
                {
                    self.finally_stack.pop();
                    Step::Done(target)
                } else {
                    Step::Slow
                }
            }
            Instruction::FinallyDiscard { state } => {
                if let Some(last) = self.finally_stack.last()
                    && last.frame_base == base
                    && last.state == state
                {
                    self.finally_stack.pop();
                    Step::Done(position.ip)
                } else {
                    Step::Slow
                }
            }
            _ => Step::Slow,
        }
    }

    /// `AssignConst` and `SendConst`: a literal of the file assigned or sent
    /// where it is read. Out of line: inlined, these two arms grew `step`
    /// enough to raise the routes (`LOOP-PLAN.md`, the bisect of
    /// 2026-11-22).
    #[inline(never)]
    fn literal_step<const GUARDED: bool>(
        &mut self,
        instruction: Instruction,
        position: Position,
    ) -> Step {
        let base = position.frame.base();
        match instruction {
            Instruction::AssignConst { local, constant } => {
                let literal = self
                    .code
                    .cache(position.frame.function)
                    .constants
                    .get(constant.index());
                match literal {
                    Some(literal) => {
                        let slots = self.registers.tail_mut(base);
                        match assign_literal::<GUARDED, _>(slots, local, literal) {
                            ScalarStep::Fallback => Step::Slow,
                            _ => Step::Done(position.ip),
                        }
                    }
                    None => Step::Slow,
                }
            }
            Instruction::SendConst { constant } => {
                match self
                    .code
                    .cache(position.frame.function)
                    .constants
                    .get(constant.index())
                {
                    Some(literal) => match self.send_owned(position, literal.clone()) {
                        Ok(step) => step,
                        Err(_) => Step::Slow,
                    },
                    None => Step::Slow,
                }
            }
            _ => Step::Slow,
        }
    }

    /// Try running a chain of Tier-2 candidate frames without taking `&mut position`
    /// so `position` stays 100% register-allocated inside `Machine::run`.
    #[cold]
    #[inline(never)]
    fn try_run_fast_chain(&mut self, mut position: Position) -> Result<Position, LoopExit> {
        loop {
            let Some(exit) = self.try_run_fast(position) else {
                return Ok(position);
            };
            match exit {
                crate::fast_tier::FastExit::Returned(next) => {
                    position = next;
                    let next_facts = self.code.facts(next.frame.function);
                    if next_facts.fast_candidate == crate::function_facts::FastCandidate::All
                        && !next_facts.fast_disabled.get()
                    {
                        continue;
                    }
                    return Ok(position);
                }
                crate::fast_tier::FastExit::Deopt {
                    position: next,
                    yield_now,
                    disable_fn,
                    compile_callee,
                } => {
                    position = next;
                    if let Some(callee_idx) = compile_callee {
                        self.code.compile_fast_callee(callee_idx);
                        continue;
                    }
                    if let Some(fn_idx) = disable_fn {
                        self.code.mark_fast_ineligible(fn_idx);
                    }
                    if yield_now {
                        return Err(LoopExit::Yield);
                    }
                    return Ok(position);
                }
            }
        }
    }

    /// Try to run the current unguarded frame on the Tier-2 compact register VM.
    #[cold]
    #[inline(never)]
    fn try_run_fast(&mut self, position: Position) -> Option<crate::fast_tier::FastExit> {
        let frame = position.frame;
        let extras_blocked = frame.has_extras()
            && self
                .stack
                .depth()
                .checked_sub(1)
                .map(|depth| self.stack.extras(depth))
                .is_some_and(|extras| {
                    extras.called.is_some()
                        || extras.property_hook.is_some()
                        || extras.holds_magic_entry()
                });
        if extras_blocked
            || frame.passed().is_some()
            || matches!(frame.kind(), CallKind::Closure | CallKind::Constructor)
            || self.stack.has_calls_from(frame.start())
        {
            return None;
        }
        let table = self.code.ensure_fast(frame.function)?;
        let crate::fast_tier::FastEntry::Compiled(entry_fast) =
            table.get(frame.function.index())?
        else {
            return None;
        };
        let &fast_ip = entry_fast.bc_to_fast.get(position.ip)?;
        if fast_ip == u16::MAX
            || entry_fast
                .ops
                .get(fast_ip as usize)
                .is_none_or(|op| op.op == crate::fast_tier::Op::Deopt)
        {
            return None;
        }
        let fast_stack = self
            .fast_stack
            .get_or_insert_with(|| Box::new(crate::fast_tier::FastStack::new()));
        fast_stack.scratch.echo_open = self.echo.is_some_and(crate::output::EchoGate::allows);
        Some(crate::fast_tier::exec::run_fast(
            self.code,
            self.classes,
            &table,
            self.stack,
            self.registers,
            fast_stack,
            position,
            entry_fast,
            fast_ip as usize,
            self.stop,
            self.frame_limit,
            &mut self.work,
            &mut self.executed,
        ))
    }

    /// The instructions that are not simple but need only the borrowed
    /// state: `foreach` over a snapshot, direct calls and plain returns.
    #[inline(always)]
    fn step<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: Position,
        work: &mut usize,
    ) -> Step {
        let base = position.frame.base();
        match *instruction {
            // Rare on the routes: out of `step`'s line (see `cold_step`).
            Instruction::IterNext { .. }
            | Instruction::IterNextKeyed { .. }
            | Instruction::AppendLocal { .. }
            | Instruction::StaticCall { .. }
            | Instruction::CheckType { .. }
            | Instruction::New { .. }
            | Instruction::Clone { with: None, .. }
            | Instruction::InitDynamicCall { .. }
            | Instruction::FinallyCall { .. }
            | Instruction::FinallyReturn { .. }
            | Instruction::FinallyDiscard { .. } => {
                self.work = *work;
                let step = self.cold_step::<GUARDED>(*instruction, position);
                *work = self.work;
                step
            }
            Instruction::InitStaticCall {
                class,
                method,
                binding,
            } => {
                self.work = *work;
                let step = self.prepare_static::<GUARDED>(position, (class, method), binding);
                *work = self.work;
                step
            }
            Instruction::FetchProp {
                dst,
                object,
                path,
                mode,
                is_this,
            } => self.fetch_prop_fast::<GUARDED>(position, dst, object, path, mode, is_this),
            Instruction::AssignProp {
                object,
                src,
                path,
                is_this,
            } => self.assign_prop_fast::<GUARDED>(position, object, src, path, is_this),
            Instruction::IncDecProp {
                dst,
                object,
                path,
                mode,
                is_this,
            } => self.inc_dec_prop_fast::<GUARDED>(position, mode, dst, object, path, is_this),
            Instruction::GuardBuiltin { .. } => self.builtin_guard(position),
            Instruction::FetchIndex {
                dst,
                base,
                index,
                mode,
                ..
            } => self.fetch_index::<GUARDED>(*instruction, position, (dst, base, index, mode)),
            Instruction::Fetch { dst, path, mode } => {
                self.fetch_path::<GUARDED>(*instruction, position, (dst, path, mode))
            }
            Instruction::CallDirect {
                function,
                args,
                count,
                dst,
                by_copy,
                ..
            } => {
                let unit_first = self.code.facts(position.frame.function).unit_first;
                self.enter_direct::<GUARDED>(
                    position,
                    unit_first,
                    function,
                    (args, count, by_copy),
                    dst,
                    work,
                )
            }
            Instruction::InitMethodCall { receiver, method } => {
                self.work = *work;
                let step = self.prepare_method::<GUARDED>(position, receiver, method);
                *work = self.work;
                step
            }
            Instruction::CallMethod { site, dst, .. } => {
                self.call_method::<GUARDED>(position, site, dst, work)
            }
            Instruction::SendValue { src, .. } => self.send(position, src),
            // A temporary read once: moved into the callee's window. A
            // reference, or a call on the general path, gets it back.
            Instruction::SendTake { src, .. } => {
                let slot = base + src.index();
                match self.registers.take_defined(slot) {
                    Some(value) if !matches!(value, Value::Reference(_)) => {
                        match self.send_owned(position, value) {
                            Ok(step) => step,
                            Err(value) => {
                                self.registers.put(slot, value);
                                Step::Slow
                            }
                        }
                    }
                    other => {
                        if let Some(value) = other {
                            self.registers.put(slot, value);
                        }
                        Step::Slow
                    }
                }
            }
            Instruction::AssignConst { .. } | Instruction::SendConst { .. } => {
                self.literal_step::<GUARDED>(*instruction, position)
            }
            Instruction::SendLocal { local } => match self.send(position, local) {
                Step::Slow => self.send_reference(position, local),
                done => done,
            },
            Instruction::ReceiveDefault { param, passed } => {
                self.receive_default(position, param, passed)
            }
            Instruction::LoadConst { dst, constant } => self.load_constant(position, dst, constant),
            Instruction::Call { dst, .. } => {
                self.work = *work;
                let step = self.enter_prepared(position, dst);
                *work = self.work;
                step
            }
            Instruction::FetchThis { dst } | Instruction::ThisOrNull { dst } => {
                self.fetch_this(position, dst)
            }
            Instruction::Return { src } => self.leave_plain::<GUARDED>(position.frame, Some(src)),
            Instruction::ReturnNull => self.leave_plain::<GUARDED>(position.frame, None),
            // The value operators (`crate::fast_values`), straight to their
            // own out-of-line step.
            Instruction::Binary { .. }
            | Instruction::BinaryInt { .. }
            | Instruction::BinaryBranch { .. }
            | Instruction::BinaryBranchIf { .. }
            | Instruction::BinaryIntBranch { .. }
            | Instruction::BinaryIntBranchIf { .. }
            | Instruction::AssignOp { .. }
            | Instruction::AssignOpTake { .. }
            | Instruction::Unary { .. }
            | Instruction::Cast { .. }
            | Instruction::JumpIfNull { .. }
            | Instruction::JumpIfNotNull { .. }
            | Instruction::NewArray { .. }
            | Instruction::ArraySet { .. }
            | Instruction::ArrayPush { .. }
            | Instruction::ArrayKeyExists { .. } => {
                self.value_step::<GUARDED>(instruction, position)
            }
            // Listed, so that the instructions further_step never takes do
            // not pay for a call to it on their way to the VM.
            Instruction::InLiteralArray { .. }
            | Instruction::CallNativeDirect { .. }
            | Instruction::AssignPath { .. }
            | Instruction::AssignPathFromLocal { .. }
            | Instruction::AssignOpPath { .. }
            | Instruction::IncDecPath { .. }
            | Instruction::UnsetPath { .. }
            | Instruction::InitCall { .. }
            | Instruction::FetchClassName { .. }
            | Instruction::FetchClassConstant { .. }
            | Instruction::InstanceOf { .. }
            | Instruction::InstanceOfBranch { .. }
            | Instruction::InstanceOfBranchIf { .. }
            | Instruction::SendPath { .. }
            | Instruction::MakeReference { .. }
            | Instruction::IterStart { .. }
            | Instruction::IterEnd { .. }
            | Instruction::FetchNamedClassConstant { .. }
            | Instruction::FetchConstant { .. }
            | Instruction::BindGlobal { .. }
            | Instruction::Assign { .. } => self.further_step::<GUARDED>(*instruction, position),
            _ => Step::Slow,
        }
    }

    /// Out-of-line fast path for `foreach ($src as $k => $v) { $dst[$k] += $v; }`
    /// so `cold_step` stays compact.
    #[cold]
    #[inline(never)]
    fn try_keyed_add_loop(
        &mut self,
        iter: phera_bytecode::IterId,
        (key, value): (Reg, Reg),
        end: Target,
        position: Position,
        ip: &mut usize,
    ) -> Option<Step> {
        let iter_ip = (*ip).checked_sub(1)?;
        let func = self.code.function(position.frame.function);
        let (dst_arr, expr_dst, clear_dst) = match_keyed_add_loop_fn(func, iter_ip, key, value)?;
        let budget = YIELD_AFTER_STEPS.saturating_sub(self.work).max(1);
        let extras = self.stack.current_extras_present()?;
        let iterators = &mut extras.iterators;
        let slots = self.registers.tail_mut(position.frame.base());
        match crate::iteration::keyed_add_loop_step(
            iter,
            (key, value),
            end,
            dst_arr,
            expr_dst,
            clear_dst,
            iter_ip,
            iterators,
            slots,
            ip,
            budget,
        ) {
            crate::iteration::KeyedAddStep::Done(spent) => {
                self.work += spent.div_ceil(crate::iteration::BULK_ADDS_PER_WORK);
                self.executed += (spent * 3) as u64;
                Some(Step::Done(*ip))
            }
            crate::iteration::KeyedAddStep::Yield => {
                self.work = 0;
                self.publish(*ip);
                Some(Step::Yield)
            }
            crate::iteration::KeyedAddStep::Fallback => None,
        }
    }

    /// Count a loop round or a call; `true` when it is time to hand over.
    #[inline(always)]
    pub(super) fn spend_work(&mut self) -> bool {
        self.work += 1;
        if self.work >= YIELD_AFTER_STEPS {
            self.work = 0;
            return true;
        }
        false
    }

    /// Store the running frame's next instruction, before anything else
    /// looks at the frame.
    pub(super) fn publish(&mut self, ip: usize) {
        if let Some(frame) = self.stack.current_mut() {
            frame.set_ip(ip);
        }
    }
}

/// What a non-simple step did.
pub(super) enum Step {
    /// Finished; continue at this instruction.
    Done(usize),
    /// Entered or left a frame; continue there.
    Switched(Position),
    /// Needs the VM.
    Slow,
    /// A call spent the rest of the budget and published the next frame.
    Yield,
}

/// Match `IterNextKeyed(iter, k, v, end)` at `iter_ip` followed by optional
/// `Move(temp, reg)` copies, `AssignOpPath(Add, dst, dst_arr[k], v)`, optional
/// `Clear(temp)*`, and `Jump(iter_ip)`.
pub(crate) fn match_keyed_add_loop_fn(
    func: &phera_bytecode::Function,
    iter_ip: usize,
    key: Reg,
    value: Reg,
) -> Option<(Reg, Reg, bool)> {
    let insts = &func.instructions;
    let locals = func.locals.len();
    let mut p = iter_ip + 1;
    let mut alias_k: Option<Reg> = None;
    let mut alias_v: Option<Reg> = None;
    // Allow up to 4 leading `Move(temp, key|value)` copies emitted by compiler.
    for _ in 0..4 {
        match insts.get(p) {
            Some(&Instruction::Move { dst, src }) if dst.index() >= locals => {
                if src == key {
                    alias_k = Some(dst);
                } else if src == value {
                    alias_v = Some(dst);
                } else {
                    break;
                }
                p += 1;
            }
            _ => break,
        }
    }
    let Instruction::AssignOpPath {
        op: BinaryOp::Add,
        dst,
        path,
        src,
    } = *insts.get(p)?
    else {
        return None;
    };
    if src != value && Some(src) != alias_v {
        return None;
    }
    p += 1;
    let mut clear_dst = false;
    while let Some(&Instruction::Clear { reg }) = insts.get(p) {
        if reg.index() < locals {
            return None;
        }
        if reg == dst {
            clear_dst = true;
        }
        p += 1;
    }
    let Some(&Instruction::Jump { target }) = insts.get(p) else {
        return None;
    };
    if target.index() != iter_ip {
        return None;
    }
    let path_def = func.paths.get(path.index())?;
    let phera_bytecode::PathBase::Register(dst_arr) = path_def.base else {
        return None;
    };
    let [phera_bytecode::Step::Index(idx_reg)] = path_def.steps.as_slice() else {
        return None;
    };
    if *idx_reg != key && Some(*idx_reg) != alias_k {
        return None;
    }
    Some((dst_arr, dst, clear_dst))
}

/// Leaves the loop for due destructors; out of line, since it is rare.
#[cold]
#[inline(never)]
fn destructors_due() -> LoopExit {
    LoopExit::Destructors
}
