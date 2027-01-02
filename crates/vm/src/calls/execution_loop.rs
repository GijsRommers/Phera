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
#[cfg(all(
    feature = "runtime-jit",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
mod jit;
mod range;

use phera_bytecode::{BinaryOp, Instruction, PathId, Reg, RegisterSet, Target};
use phera_extension_api::NativeError;
use phera_value::Value;

use crate::Vm;
use crate::calls::call_stack::CallStack;
use crate::calls::frame::{Frame, Walked};
use crate::calls::prepared_call::CallKind;
use crate::calls::registers::{Registers, WINDOW};
use crate::calls::window_natives::Natives;
use crate::classes::ClassTable;
use crate::code_table::{CodeTable, FunctionIndex};
use crate::fast::scalar_step_with_reads;
use crate::fast::{
    ScalarStep, any_index_step, array_index_step, assign_literal, quiet_index_step, scalar_step,
};
use crate::function_facts::FastState;
use crate::object_iteration::property_step;
use crate::unit_caches::PropSiteCell;

/// How many loop rounds or calls a script may run before it lets other tasks
/// on the same thread have a turn.
///
/// Handing over is not free: the scheduler asks the operating system whether
/// any socket or timer is ready, which is a system call. At 4,096 that cost
/// 15 percent of a plain loop's time. 65,536 loop rounds are about a
/// millisecond, which is still far shorter than anyone waiting for a response
/// can notice.
pub(crate) const YIELD_AFTER_STEPS: usize = 65_536;

/// After this many backward jumps the interpreter asks whether Tier 2 can
/// take over the running loop. A function that Tier 2 runs only in part
/// (`FastCandidate::Mixed`) comes back to the interpreter for what Tier 2
/// lacks, such as a built-in, and its next loop may be a hot one again.
/// Each time that Tier 2 cannot, the distance doubles, up to
/// [`TIER_TWO_AT_MOST`].
const TIER_TWO_AFTER_STEPS: usize = 64;
const TIER_TWO_AT_MOST: usize = 4096;
/// Going into Tier 2 and out again costs about what this many rounds or calls
/// in it save.
const WORTH_ENTERING: usize = 64;
// The first rounds have a budget of `WORTH_ENTERING`. Nothing may be offered in
// them: the next run of Tier 2 would take the offer for its own, with a wrong
// position and wrong work.
const _: () = assert!(crate::fast_tier::stack::OFFER_AFTER >= WORTH_ENTERING);
/// The same for native code: 12 to 16 rounds of a loop when its code is warm
/// in the processor's caches, about 64 when it is not.
#[cfg(all(
    feature = "runtime-jit",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
const WORTH_COMPILED: usize = 24;
/// And for a `foreach`, which native code goes through Rust for. Each element
/// counts for two there.
#[cfg(all(
    feature = "runtime-jit",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
const WORTH_COMPILED_FOREACH: usize = 64;

/// How many more rounds or calls Tier 2 does at most to get to the start of a
/// loop, where native code can go on with it.
const TO_LOOP_START: usize = 8;

/// How the VM comes to the place where Tier 2 or native code may take over.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arrival {
    /// By a call or a return.
    Called,
    /// From a loop that has run for a while.
    Looping,
    /// The same, after the first rounds in Tier 2, which came from this function.
    HandedOver(FunctionIndex),
    /// Tier 2 stopped in a loop that native code takes as a whole.
    #[cfg_attr(
        not(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        )),
        allow(dead_code)
    )]
    Offered,
    /// Tier 2 goes on until it is at the start of a loop.
    Aligning,
}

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
    /// A compiled body staged an explicit [`NativeError`] on `Machine::pending_error`.
    Error,
    /// The instruction pointer left the function's code.
    Invalid,
    /// The current frame, at its first instruction, has an AOT 2.0 body.
    Aot2,
    /// [`Machine::run_range`] is where it was asked to stop, or in a callee.
    Outside,
}

/// The parts of the VM the loop borrows, and its counters.
/// A value the loop hands to the batch loop when it leaves as if yielding
/// (see `CallStack::handed_back`).
pub(crate) enum HandedBack {
    /// The function native code called returned it (`Machine::leave_to_native`).
    Native(Value),
    /// What a native loop needs next (`Machine::leave_to_native_loop`).
    NativeLoop(crate::calls::native_loop_steps::LoopTurn),
    /// A lean native call ran in the loop and raised something for the VM
    /// to publish (`calls::lean_natives`).
    Lean(Box<crate::calls::lean_natives::LeanReplay>),
    /// A method site's call of a native method for the VM to run
    /// (`calls::native_sites`).
    Method(Box<crate::calls::native_sites::SiteCall>),
}

pub(crate) struct Machine<'a> {
    pub(crate) code: &'a CodeTable,
    pub(crate) classes: &'a mut ClassTable,
    pub(crate) stack: &'a mut CallStack,
    pub(crate) captures: &'a mut Vec<crate::closures::PendingCapture>,
    pub(crate) registers: &'a mut Registers,
    pub(super) fast_stack: &'a mut Option<Box<crate::fast_tier::FastStack>>,
    /// Loop rounds and calls since the last hand-over.
    pub(crate) work: usize,
    /// How much more work until the loop asks for Tier 2 again.
    tier_two_after: usize,
    /// The next AOT 2.0 body is interpreted: the VM did not enter it.
    skip_aot2: bool,
    /// Instructions run, for `Vm::executed_instructions`: counted by the
    /// loop only when `Vm::count_instructions` is set (`run`'s `COUNT`).
    pub(crate) executed: u64,
    /// The depth at which the function that native code called returns.
    pub(crate) stop: usize,
    pub(crate) frame_limit: usize,
    /// The request's object ids, which say whether a destructor is due.
    pub(crate) ids: &'a phera_value::ObjectIds,
    pub(crate) registry: &'a phera_extension_api::Registry,
    /// The request's evaluated class constants, read by the loop's
    /// class constant reads.
    pub(super) class_states: &'a crate::classes::class_state::ClassStates,
    /// The request's validated enum cases, read by class constants and
    /// `Enum::from`/`Enum::tryFrom`.
    pub(super) enum_cases: &'a crate::classes::enums::EnumCases,
    /// The request's global variables that no frame holds, read by
    /// `global $name`.
    pub(super) globals: &'a crate::globals::Globals,
    pub(super) static_variables: &'a crate::static_variables::StaticVariables,
    /// The request's constants; the table's epoch says which cached constant
    /// reads still hold.
    pub(crate) constants: &'a crate::constant_table::ConstantTable,
    /// Borrowed lazily only when `Assign` targets an actual PHP reference,
    /// avoiding a `RefCell::borrow()` on every `run_batch_loop` iteration.
    pub(super) property_references:
        &'a std::rc::Rc<std::cell::RefCell<crate::reference_holders::ReferenceHolders>>,
    /// Whether a construction trace includes arguments. None when the VM
    /// must supply extra frames or a diagnostic location.
    pub(super) exception_args: Option<bool>,
    /// Active `finally` continuations for in-loop non-throwing `FinallyCall` /
    /// `FinallyReturn` / `FinallyDiscard` without exiting to `Vm::execute`.
    pub(crate) finally_stack: &'a mut Vec<crate::finally::SavedFinally>,
    /// The request's `__get`/`__set`/`__isset`/`__unset` recursion guards:
    /// a `__get` the loop enters pushes one, its return pops it (see
    /// `calls::fast_magic`).
    pub(super) property_guards: &'a mut Vec<crate::magic_properties::PropertyGuard>,
    /// The built-ins whose callbacks run now, for traces: a native loop has
    /// its entry here from its start to its end
    /// (`calls::native_loop_starts`).
    pub(super) callback_sites: &'a mut Vec<crate::error_traces::NativeCallbackSite>,
    /// Objects whose typed properties were `unset()`, which a clone copies
    /// (`Vm::copy_unset_properties`); the loop's clone leaves those to the VM.
    pub(super) unset_typed_properties:
        &'a foldhash::HashMap<u32, crate::magic_properties::UnsetProperties>,
    /// What decides whether `echo` in Tier 2 may collect its output; `None`
    /// under the debugger, which sees every write.
    pub(crate) echo: Option<crate::output::EchoGate<'a>>,
    /// Explicit error staged by a native AOT [`CompiledBody`] before returning
    /// `CompiledExit::Unwind`.
    pub(crate) pending_error: Option<Box<NativeError>>,
    /// What the generators of the request share, once it has made one.
    pub(crate) generator_releases: Option<&'a std::rc::Rc<crate::generators::cleanup::Releases>>,
    /// What a built-in called in the loop may use.
    pub(super) natives: Natives<'a>,
    pub(crate) count_instructions: bool,
}

impl<'a> Machine<'a> {
    /// The property site of path `path` of `function`.
    #[inline(always)]
    pub(super) fn prop_site(
        &self,
        function: FunctionIndex,
        path: PathId,
    ) -> Option<&'a PropSiteCell> {
        let facts = self.code.facts(function);
        self.code.unit_cache(facts).prop_site(facts, path)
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
        let exit = loop {
            if self.may_return_to_loop(stop)
                && let Some(exit) = self.return_to_aot2_loop(stop, work)?
            {
                break exit;
            }
            let exit = self.run_batch_steps(stop, work)?;
            let is_spent = *work >= YIELD_AFTER_STEPS;
            if is_spent || !matches!(exit, BatchExit::Yield) || !self.has_left_loop(stop) {
                break exit;
            }
        };
        if matches!(exit, BatchExit::Yield) || *work >= YIELD_AFTER_STEPS {
            *work = 0;
            self.check_execution_time()?;
            self.check_memory_limit()?;
            if matches!(exit, BatchExit::Yield)
                && self
                    .code
                    .aot2()
                    .is_some_and(crate::aot2::Aot2Code::has_loops)
            {
                return self.enter_aot2_loop(stop, work);
            }
        }
        Ok(exit)
    }

    #[inline(always)]
    pub(crate) fn run_batch_steps(
        &mut self,
        stop: usize,
        work: &mut usize,
    ) -> Result<BatchExit, NativeError> {
        if self.generator_releases.is_some() {
            self.run_batch_loop::<true>(stop, work)
        } else {
            self.run_batch_loop::<false>(stop, work)
        }
    }

    #[inline(never)]
    fn run_batch_loop<const TRACK_GENERATORS: bool>(
        &mut self,
        stop: usize,
        work: &mut usize,
    ) -> Result<BatchExit, NativeError> {
        let count_instructions = self.count_instructions;
        // The calls here pass PHP's own arguments, unless the VM runs the
        // loop for a callback or an attribute (see `Vm::strict_types`).
        let lean = self.argument_origin == crate::calls::callback_binding::ArgumentOrigin::Php;
        loop {
            let exception_args = self.construction_trace_args();
            let mut machine = Machine {
                code: &self.code,
                classes: &mut self.classes,
                stack: &mut self.call_stack,
                captures: &mut self.closure_captures,
                registers: &mut self.registers,
                fast_stack: &mut self.fast_stack,
                work: *work,
                tier_two_after: TIER_TWO_AFTER_STEPS,
                skip_aot2: std::mem::take(&mut self.aot2.skip),
                executed: 0,
                stop,
                frame_limit: self.frame_limit,
                ids: &self.object_ids,
                registry: &self.registry,
                class_states: &self.class_states,
                enum_cases: &self.enum_cases,
                globals: &self.globals,
                static_variables: &self.static_variables,
                constants: &self.constants,
                property_references: &self.property_references,
                finally_stack: &mut self.finally_stack,
                exception_args,
                property_guards: &mut self.property_guards,
                callback_sites: &mut self.native_callback_sites,
                unset_typed_properties: &self.unset_typed_properties,
                echo: Some(crate::output::EchoGate {
                    reporter: &self.diagnostic_reporter,
                    output: &self.output_writer,
                }),
                pending_error: None,
                generator_releases: self.generator_releases.as_ref(),
                natives: Natives {
                    registry: &self.registry,
                    functions: &self.code.names,
                    state: &mut self.state,
                    ini_overrides: &self.ini_overrides,
                    output: Some(&self.output_writer),
                    property_references: &self.property_references,
                    lean,
                    reflection: self.reflection_cache.as_deref(),
                    raised: None,
                },
                count_instructions,
            };
            // While no live object has a destructor due, no release can
            // make one due, and the loop is the plain one (see
            // `crate::destructors`). Making such an object leaves the loop,
            // so the next batch is guarded.
            let guarded = self.object_ids.has_due();
            let hot = self.code.records_hot();
            let compiled = !hot
                && self.code.has_compiled_bodies()
                && (!guarded || self.code.has_guarded_bodies());
            let exit = if hot || count_instructions {
                machine.run_instrumented(guarded, count_instructions, compiled, hot)
            } else if compiled {
                machine.run_compiled(guarded)
            } else if guarded {
                machine.run_guarded()
            } else {
                machine.run::<false, false>()
            };
            *work = machine.work;
            self.executed_instructions += machine.executed;
            let pending_error = machine.pending_error.take();
            // Catch a failed allocation before committing queued output or
            // handing control to a handler, even in a short final batch.
            if phera_value::memory::is_exceeded() {
                return Err(self.memory_error());
            }
            if self
                .fast_stack
                .as_deref()
                .is_some_and(|fast_stack| !fast_stack.scratch.echo.is_empty())
            {
                self.write_fast_echo();
                self.check_buffer_limit()?;
            }
            let instruction = match exit {
                LoopExit::Slow(instruction) => instruction,
                LoopExit::Yield => {
                    match self.call_stack.handed_back.take() {
                        Some(HandedBack::NativeLoop(turn)) => {
                            // The built-in's next step (`calls::native_loops`).
                            self.continue_native_loop(turn)?;
                            if self.native_loop_waits() {
                                return Ok(BatchExit::Handlers);
                            }
                            if self.call_stack.depth() <= stop {
                                // The built-in is done, and compiled code
                                // made the call (`crate::aot2::calls`).
                                return Ok(BatchExit::Returned(Value::Null));
                            }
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
                            match self.after_lean::<TRACK_GENERATORS>(*replay, work)? {
                                Some(exit) => return Ok(exit),
                                None => continue,
                            }
                        }
                        Some(HandedBack::Method(call)) => {
                            match self.after_site_call::<TRACK_GENERATORS>(*call, work)? {
                                Some(exit) => return Ok(exit),
                                None => continue,
                            }
                        }
                        None => return Ok(BatchExit::Yield),
                    }
                }
                LoopExit::Destructors => return Ok(BatchExit::Destructors),
                LoopExit::Error => {
                    let error = *pending_error
                        .unwrap_or_else(|| Box::new(internal_error!("missing pending error")));
                    self.catch_in_loop(error, stop)?;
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
                LoopExit::Invalid | LoopExit::Outside => {
                    return Err(internal_error!("invalid IP"));
                }
                LoopExit::Aot2 => {
                    *work += 1;
                    match self.run_aot2(stop) {
                        Some(leave) => return leave,
                        None if self.has_left_loop(stop) => return Ok(BatchExit::Yield),
                        None => continue,
                    }
                }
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
            let exit = match exit {
                Ok(exit) => exit,
                Err(error) => {
                    self.catch_in_loop(error, stop)?;
                    None
                }
            };
            if let Some(exit) = exit
                && let Some(exit) = self.settle_below(exit, stop)?
            {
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

    /// The loop when at least one loaded function has a native AOT compiled
    /// body. Out of line so the plain loop (`COMPILED == false`) compiles with
    /// zero AOT dispatch checks or register pressure.
    #[cold]
    #[inline(never)]
    fn run_compiled(&mut self, guarded: bool) -> LoopExit {
        if guarded {
            self.run::<true, true>()
        } else {
            self.run::<false, true>()
        }
    }

    /// The caller can yield immediately after pushing a frame, before the
    /// callee's first opcode. Returns never re-count the caller or a native
    /// loop's next callback (that path records its own entries). Nor is a
    /// generator that goes on: its call was counted.
    #[cold]
    #[inline(never)]
    pub(super) fn record_new_frames(&self, previous_depth: usize) {
        let new = self.stack.frames().iter().enumerate().skip(previous_depth);
        for (depth, frame) in new {
            if !self.stack.resumed_at(depth) {
                self.code.record_hot(frame.function);
            }
        }
    }

    /// Scalar step helper for the cold instrumented loop so it does not
    /// duplicate the hot `Machine::run` body.
    #[cold]
    #[inline(never)]
    fn scalar_step_instrumented(
        &mut self,
        guarded: bool,
        instruction: &Instruction,
        base: usize,
        ip: &mut usize,
    ) -> ScalarStep {
        let slots = &mut self.registers.tail_mut(base);
        if guarded {
            match scalar_step::<true, _>(instruction, slots, ip) {
                ScalarStep::Fallback => match *instruction {
                    Instruction::FetchIndex {
                        dst,
                        base,
                        index,
                        mode,
                        ..
                    } => any_index_step::<true, _>(dst, base, index, mode, slots),
                    Instruction::ClearSet { registers } => {
                        crate::fast::clear_set::<true, _>(registers, slots, ip)
                    }
                    _ => ScalarStep::Fallback,
                },
                complete => complete,
            }
        } else {
            match scalar_step::<false, _>(instruction, slots, ip) {
                ScalarStep::Fallback => match *instruction {
                    Instruction::FetchIndex {
                        dst,
                        base,
                        index,
                        mode,
                        ..
                    } => any_index_step::<false, _>(dst, base, index, mode, slots),
                    Instruction::ClearSet { registers } => {
                        crate::fast::clear_set::<false, _>(registers, slots, ip)
                    }
                    _ => ScalarStep::Fallback,
                },
                complete => complete,
            }
        }
    }

    /// Diagnostic / offline-profiling loop for `PHERA_INSTRUCTION_COUNT` and
    /// `--record-hot`. Kept as a single cold copy so diagnostic modes never
    /// multiply the hot `Machine::run` machine code or pollute L1I layout.
    #[cold]
    #[inline(never)]
    fn run_instrumented(
        &mut self,
        guarded: bool,
        count: bool,
        compiled: bool,
        hot: bool,
    ) -> LoopExit {
        let [.., frame] = self.stack.frames() else {
            return LoopExit::Invalid;
        };
        let mut frame = *frame;
        let mut ip = frame.ip();
        if compiled {
            let res = if guarded {
                self.try_run_compiled_chain::<true>(Position { frame, ip }, count)
            } else {
                self.try_run_compiled_chain::<false>(Position { frame, ip }, count)
            };
            match res {
                Ok(next) => {
                    frame = next.frame;
                    ip = next.ip;
                }
                Err(exit) => return exit,
            }
        }
        let mut facts = self.code.facts(frame.function);
        if !hot && facts.resumes_fast(ip) {
            let position = Position { frame, ip };
            let looping = facts.fast_candidate.only_native();
            let after = match guarded {
                true => self.try_run_fast_chain::<true>(position, compiled, count, looping),
                false => self.try_run_fast_chain::<false>(position, compiled, count, looping),
            };
            match after {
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

        loop {
            let instructions: &'a [Instruction] = &facts.instructions;
            let Some(instruction) = instructions.get(ip) else {
                self.executed += executed;
                self.work = work;
                self.publish(ip);
                return LoopExit::Invalid;
            };
            let previous = ip;
            ip += 1;
            if count {
                executed += 1;
            }
            if hot {
                self.code.record_step(frame.function, |class| {
                    self.classes.class(class).name.clone()
                });
            }
            let scalar = self.scalar_step_instrumented(guarded, instruction, frame.base(), &mut ip);
            if scalar != ScalarStep::Fallback {
                if guarded && scalar == ScalarStep::Released && self.ids.has_doomed() {
                    self.executed += executed;
                    self.work = work;
                    self.publish(ip);
                    return destructors_due();
                }
                if ip <= previous {
                    work += 1;
                    if work >= YIELD_AFTER_STEPS {
                        self.executed += executed;
                        self.work = 0;
                        self.publish(ip);
                        return LoopExit::Yield;
                    }
                }
                continue;
            }
            let previous_depth = if hot { self.stack.depth() } else { 0 };
            let step = if guarded {
                self.step_outlined::<true>(instruction, &Position { frame, ip }, facts, &mut work)
            } else {
                self.step_outlined::<false>(instruction, &Position { frame, ip }, facts, &mut work)
            };
            if hot && self.stack.depth() > previous_depth {
                self.record_new_frames(previous_depth);
            }
            match step {
                Step::Done(next_ip) => {
                    if guarded && self.ids.has_doomed() {
                        self.executed += executed;
                        self.work = work;
                        self.publish(next_ip);
                        return destructors_due();
                    }
                    ip = next_ip;
                }
                Step::Switched(next_ip) => {
                    if guarded && self.ids.has_doomed() {
                        self.executed += executed;
                        self.work = work;
                        return destructors_due();
                    }
                    let next = self.switched_position(next_ip);
                    let same_function = next.frame.function == frame.function
                        && next.frame.kind() != CallKind::Closure;
                    frame = next.frame;
                    ip = next.ip;
                    if !same_function {
                        if compiled {
                            self.executed += executed;
                            executed = 0;
                            self.work = work;
                            let res = if guarded {
                                self.try_run_compiled_chain::<true>(Position { frame, ip }, count)
                            } else {
                                self.try_run_compiled_chain::<false>(Position { frame, ip }, count)
                            };
                            match res {
                                Ok(after) => {
                                    frame = after.frame;
                                    ip = after.ip;
                                    work = self.work;
                                }
                                Err(exit) => return exit,
                            }
                        }
                        facts = self.code.facts(frame.function);
                        if !hot && facts.fast_state.get() == FastState::Active {
                            let fc = facts.fast_candidate;
                            if fc >= crate::function_facts::FastCandidate::EntryLoop
                                && (fc == crate::function_facts::FastCandidate::All || ip == 0)
                            {
                                self.executed += executed;
                                executed = 0;
                                self.work = work;
                                let position = Position { frame, ip };
                                let after = match guarded {
                                    true => self.try_run_fast_chain::<true>(
                                        position, compiled, count, false,
                                    ),
                                    false => self.try_run_fast_chain::<false>(
                                        position, compiled, count, false,
                                    ),
                                };
                                match after {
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
                    return LoopExit::Slow(*instruction);
                }
                Step::Yield => {
                    self.executed += executed;
                    self.work = work;
                    return LoopExit::Yield;
                }
            }
        }
    }

    /// Unified interpreter loop: scalar instructions, inline property sites,
    /// direct calls, monomorphic method calls, and plain returns run inside
    /// one `'frames` loop with `ip`, `work`, and the property sites
    /// kept in registers across calls and returns.
    ///
    /// Monomorphized only on `(GUARDED, COMPILED)` (4 hot/AOT copies total);
    /// diagnostic counting and `--record-hot` run in
    /// [`Machine::run_instrumented`].
    fn run<const GUARDED: bool, const COMPILED: bool>(&mut self) -> LoopExit {
        'enter: loop {
            let [.., frame] = self.stack.frames() else {
                return LoopExit::Invalid;
            };
            // Where the running frame is, for the steps outside the scalar loop.
            // It stays in memory: a frame switch writes `frame`, a step only
            // `ip`, and every step borrows it instead of getting a copy.
            let mut position = Position {
                frame: *frame,
                ip: frame.ip(),
            };
            let mut ip = position.ip;
            if COMPILED {
                match self.try_run_compiled_chain::<GUARDED>(Position { ip, ..position }, false) {
                    Ok(next) => {
                        position.frame = next.frame;
                        ip = next.ip;
                    }
                    Err(exit) => return exit,
                }
            }
            let mut facts = self.code.facts(position.frame.function);
            if facts.resumes_fast(ip) {
                // Tier 2 goes on with the functions that it can run, and
                // offers their loops to native code itself.
                match self.try_run_fast_chain::<GUARDED>(
                    Position { ip, ..position },
                    COMPILED,
                    false,
                    facts.fast_candidate.only_native(),
                ) {
                    Ok(next) => {
                        position.frame = next.frame;
                        ip = next.ip;
                        facts = self.code.facts(position.frame.function);
                    }
                    Err(exit) => return exit,
                }
            }
            let mut work = self.work;
            let mut limit = self.work_limit();

            // A non-scalar step can reallocate the register stack, but the
            // instruction slice stays valid until we switch functions.
            let mut stream: &'a [Instruction] = &facts.instructions;
            if facts.registers as usize > WINDOW {
                self.work = work;
                match self.run_wide::<GUARDED>(Position { ip, ..position }) {
                    Some(exit) => return exit,
                    None => continue 'enter,
                }
            }
            'frames: loop {
                let op = {
                    let Some(ref mut slots) = self.registers.window_at(position.frame.base())
                    else {
                        self.work = work;
                        self.publish(ip);
                        return LoopExit::Invalid;
                    };
                    loop {
                        let Some(current) = stream.get(ip) else {
                            self.work = work;
                            self.publish(ip);
                            return LoopExit::Invalid;
                        };
                        let previous = ip;
                        ip += 1;
                        let receiver = |window: &super::registers::Window| {
                            if position.frame.kind() == CallKind::Function {
                                return None;
                            }
                            let Some(Value::Object(this)) = window.receiver() else {
                                return None;
                            };
                            Some(Value::Object(this.clone()))
                        };
                        let literal = |constant: phera_bytecode::ConstId| {
                            self.code
                                .unit_cache(facts)
                                .constants
                                .get(constant.index())
                                .cloned()
                        };
                        // A closure here loads the registry, state, code and
                        // reference holders before *every* opcode dispatch.
                        // Borrow those fields only at a sequence entry.
                        macro_rules! run_sequence {
                            () => {
                                super::sequences::run(
                                    self.registry,
                                    self.natives.state,
                                    self.code,
                                    facts,
                                    (!position.frame.has_extras()
                                        && !self.count_instructions
                                        && self.echo.is_some())
                                    .then_some((position.frame.function, self.property_references)),
                                    previous,
                                    &mut slots.lent(),
                                )
                            };
                        }
                        let step = 'scalar: {
                            let instruction = current;
                            let scalar = scalar_step_with_reads::<GUARDED, _>(
                                instruction,
                                slots,
                                &mut ip,
                                receiver,
                                literal,
                            );
                            match scalar {
                                ScalarStep::Fallback => match *instruction {
                                    // The plain read is by far the most common.
                                    Instruction::FetchIndex {
                                        dst,
                                        base,
                                        index,
                                        mode: phera_bytecode::FetchMode::Read,
                                        ..
                                    } => array_index_step::<GUARDED, _>(
                                        dst,
                                        base,
                                        index,
                                        slots.lent(),
                                    ),
                                    // Stay in the scalar loop for a proven global binding.
                                    // The guard must run before any argument side effects.
                                    Instruction::GuardBuiltin { .. } => {
                                        let global = ip;
                                        if !facts.builtin_bound(ip) {
                                            let Some(next) = self.code.guard_target(
                                                self.natives.functions,
                                                self.registry,
                                                position.frame.function,
                                                ip,
                                            ) else {
                                                break 'scalar ScalarStep::Fallback;
                                            };
                                            ip = next;
                                        }
                                        if !GUARDED && ip == global && self.natives.lean {
                                            // The entry guard itself has already run.
                                            ip = run_sequence!().max(global);
                                        }
                                        ScalarStep::Complete
                                    }
                                    // `isset()`, `??` and `empty()`, with the
                                    // test after them.
                                    Instruction::FetchIndex {
                                        dst,
                                        base,
                                        index,
                                        mode,
                                        ..
                                    } if !mode.warns() => {
                                        let operands = (dst, base, index);
                                        let (step, next) = quiet_index_step::<GUARDED, _>(
                                            operands,
                                            stream,
                                            slots.lent(),
                                            ip,
                                        );
                                        ip = next;
                                        step
                                    }
                                    Instruction::FetchIndex {
                                        dst, base, index, ..
                                    } => array_index_step::<GUARDED, _>(
                                        dst,
                                        base,
                                        index,
                                        slots.lent(),
                                    ),
                                    Instruction::CallNativeDirect { .. } => {
                                        // Lent a copy: with its own address
                                        // taken, `ip` would live in memory
                                        // for every instruction of the loop.
                                        let mut next = ip;
                                        let step =
                                            super::window_natives::call_in_window::<GUARDED, _>(
                                                &mut self.natives,
                                                self.code,
                                                self.classes,
                                                facts,
                                                instruction,
                                                (!self.count_instructions).then_some(&mut next),
                                                &mut slots.lent(),
                                            );
                                        ip = next;
                                        step
                                    }
                                    _ => ScalarStep::Fallback,
                                },
                                complete => complete,
                            }
                        };
                        if step == ScalarStep::Fallback {
                            break current;
                        }
                        // Only the guarded loop's writes answer `Released`: freeing
                        // what a register held may have queued a destructor.
                        if GUARDED && step == ScalarStep::Released && self.ids.has_doomed() {
                            self.work = work;
                            self.publish(ip);
                            return destructors_due();
                        }
                        // Only backward jumps count as work; comparing positions
                        // also covers fused compare-and-branch instructions.
                        if ip <= previous {
                            work += 1;
                            if work >= limit {
                                self.work = work;
                                match self
                                    .at_work_limit::<GUARDED>(Position { ip, ..position }, COMPILED)
                                {
                                    Ok(next) => {
                                        position.frame = next.frame;
                                        ip = next.ip;
                                    }
                                    Err(exit) => return exit,
                                }
                                work = self.work;
                                limit = self.work_limit();
                                facts = self.code.facts(position.frame.function);
                                if facts.registers as usize > WINDOW {
                                    self.work = work;
                                    match self.run_wide::<GUARDED>(Position { ip, ..position }) {
                                        Some(exit) => return exit,
                                        None => continue 'enter,
                                    }
                                }
                                stream = &facts.instructions;
                                continue 'frames;
                            }
                        }
                    }
                };

                // Calls may grow the register file. End the fixed-window borrow
                // before dispatching the call, including for large frames.
                position.ip = ip;
                let step = self.step::<GUARDED>(op, &position, facts, &mut work);

                match step {
                    Step::Done(next_ip) => {
                        if GUARDED && self.ids.has_doomed() {
                            self.work = work;
                            self.publish(next_ip);
                            return destructors_due();
                        }
                        ip = next_ip;
                    }
                    Step::Switched(next_ip) => {
                        if GUARDED && self.ids.has_doomed() {
                            self.work = work;
                            return destructors_due();
                        }
                        let next = self.switched_position(next_ip);
                        let same_function = next.frame.function == position.frame.function
                            && next.frame.kind() != CallKind::Closure;
                        position.frame = next.frame;
                        ip = next.ip;
                        if !same_function {
                            // Out of line only when there is a body to run here:
                            // a compact body (see `CompiledBodyPair::direct`)
                            // has nothing for a frame a return resumes.
                            if COMPILED
                                && self
                                    .code
                                    .runs_compiled::<GUARDED>(position.frame.function, ip)
                            {
                                self.work = work;
                                match self.try_run_compiled_chain::<GUARDED>(
                                    Position { ip, ..position },
                                    false,
                                ) {
                                    Ok(after) => {
                                        position.frame = after.frame;
                                        ip = after.ip;
                                        work = self.work;
                                    }
                                    Err(exit) => return exit,
                                }
                            }
                            facts = self.code.facts(position.frame.function);
                            if facts.fast_state.get() == FastState::Active {
                                let fc = facts.fast_candidate;
                                if fc >= crate::function_facts::FastCandidate::EntryLoop
                                    && (fc == crate::function_facts::FastCandidate::All || ip == 0)
                                {
                                    self.work = work;
                                    match self.try_run_fast_chain::<GUARDED>(
                                        Position { ip, ..position },
                                        COMPILED,
                                        false,
                                        false,
                                    ) {
                                        Ok(after) => {
                                            position.frame = after.frame;
                                            ip = after.ip;
                                            work = self.work;
                                            facts = self.code.facts(position.frame.function);
                                        }
                                        Err(exit) => return exit,
                                    }
                                }
                            }
                            if facts.registers as usize > WINDOW {
                                self.work = work;
                                match self.run_wide::<GUARDED>(Position { ip, ..position }) {
                                    Some(exit) => return exit,
                                    None => continue 'enter,
                                }
                            }
                            stream = &facts.instructions;
                        }
                    }
                    Step::Slow => {
                        if self.dissolve_operands(op, position.frame) {
                            ip -= 1;
                            continue 'frames;
                        }
                        self.work = work;
                        self.publish(ip);
                        return LoopExit::Slow(*op);
                    }
                    Step::Yield => {
                        self.work = work;
                        return LoopExit::Yield;
                    }
                }
                continue 'frames;
            }
        }
    }

    /// Runs a function with more registers than the window holds, until
    /// another function's frame is on top. Then `None`: that frame's position
    /// is stored, and `run` enters it like the first one.
    #[cold]
    #[inline(never)]
    fn run_wide<const GUARDED: bool>(&mut self, mut position: Position) -> Option<LoopExit> {
        let function = position.frame.function;
        while position.frame.function == function {
            position = match self.interpret_one::<GUARDED>(position.frame, position.ip, false) {
                Ok(next) => next,
                Err(exit) => return Some(exit),
            };
        }
        self.publish(position.ip);
        None
    }

    /// The arms of [`Machine::step`] that the routes rarely run: kept out of
    /// its line, so that `step`, which `run` inlines, stays small (see the
    /// rule for `step`'s arms in `LOOP-PLAN.md`).
    #[inline(never)]
    fn cold_step<const GUARDED: bool>(
        &mut self,
        instruction: Instruction,
        position: &Position,
    ) -> Step {
        let position = *position;
        match instruction {
            Instruction::AppendLocal { local, src } => {
                match self.append_through_reference(position, local, src) {
                    Step::Slow => {}
                    done => return done,
                }
                match self.write_native_dimension(position, local, None, src) {
                    Step::Slow => self
                        .enter_offset_set(position, local, None, src)
                        .unwrap_or(Step::Slow),
                    done => done,
                }
            }
            Instruction::StaticCall {
                class,
                method,
                binding,
            } => self.prepare_dynamic_static::<GUARDED>(position, class, method, binding),
            Instruction::CheckType { local, ty } => self.check_type(position, local, ty),
            Instruction::New { class } => self.new_object::<GUARDED>(position, class),
            Instruction::NewDynamic { class } => {
                self.new_dynamic_object::<GUARDED>(position, class)
            }
            Instruction::Clone {
                dst,
                src,
                with: None,
            } if !GUARDED => self.clone_object(position, dst, src),
            Instruction::InitDynamicCall { callee }
            | Instruction::InitUserCallback {
                callback: callee, ..
            } => self.init_dynamic_call::<GUARDED>(position, callee),
            Instruction::MakeCallable { dst } => self.make_callable(position, dst),
            Instruction::SendUserCallback { src, arguments } => {
                self.send_user_callback::<GUARDED>(position, (src, arguments))
            }
            Instruction::DynamicMethodCall { receiver, method } => {
                self.prepare_dynamic_method::<GUARDED>(position, receiver, method)
            }
            Instruction::NameArgument { .. } => {
                let name = Position {
                    ip: position.ip - 1,
                    ..position
                };
                self.continue_wide::<GUARDED>(name, self.runs_lean())
            }
            Instruction::BindStatic {
                local,
                variable,
                initialized,
            } => self.bind_initialized_static::<GUARDED, true>(
                position,
                local,
                variable,
                initialized,
            ),
            _ => Step::Slow,
        }
    }

    /// The instructions around a `finally` body.
    #[inline(never)]
    fn finally_step(&mut self, instruction: Instruction, position: &Position) -> Step {
        let position = *position;
        match instruction {
            Instruction::FinallyCall {
                state,
                target,
                reason,
            } => self.finally_call(position, state, target, reason),
            Instruction::FinallyReturn { state } => self.finally_return(position, state),
            Instruction::FinallyDiscard { state } => self.finally_discard(position, state),
            _ => Step::Slow,
        }
    }

    /// `FinallyCall`: remembers where to continue and enters the `finally`
    /// body at `target`.
    #[inline(always)]
    pub(super) fn finally_call(
        &mut self,
        position: Position,
        state: Reg,
        target: Target,
        reason: phera_bytecode::FinallyEntry,
    ) -> Step {
        let target_ip = target.index();
        if target_ip > self.code.instructions(position.frame.function).len() {
            return Step::Slow;
        }
        self.finally_stack.push(crate::finally::SavedFinally {
            frame_base: position.frame.base(),
            state,
            start: target_ip,
            continuation: crate::finally::Continuation::Resume {
                target: position.ip,
                reason,
            },
        });
        Step::Done(target_ip)
    }

    /// `FinallyReturn` of a `finally` body entered by `FinallyCall`: goes on
    /// where that call said. Anything else (a pending return or exception)
    /// is the general path's.
    #[inline(always)]
    pub(super) fn finally_return(&mut self, position: Position, state: Reg) -> Step {
        if let Some(last) = self.finally_stack.last()
            && last.frame_base == position.frame.base()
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

    /// `FinallyDiscard`: drops the continuation of a `finally` body left by
    /// a jump.
    #[inline(always)]
    pub(super) fn finally_discard(&mut self, position: Position, state: Reg) -> Step {
        if let Some(last) = self.finally_stack.last()
            && last.frame_base == position.frame.base()
            && last.state == state
        {
            self.finally_stack.pop();
            Step::Done(position.ip)
        } else {
            Step::Slow
        }
    }

    /// `AssignConst` and `SendConst`: a literal of the file assigned or sent
    /// where it is read. Out of line: inlined, these two arms grew `step`
    /// enough to raise the routes (`LOOP-PLAN.md`, the bisect of
    /// 2026-11-22).
    #[inline(never)]
    pub(super) fn literal_step<const GUARDED: bool>(
        &mut self,
        instruction: Instruction,
        position: &Position,
    ) -> Step {
        let position = *position;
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
                        let slots = &mut self.registers.tail_mut(base);
                        match assign_literal::<GUARDED, _>(slots, local, literal) {
                            ScalarStep::Fallback => {
                                self.store_through_reference(position, local, literal.clone())
                            }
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

    /// Runs compiled native bodies ([`CompiledBodyPair`]) from `position`
    /// until the frame on top has none, out of line so `Machine::run`'s hot
    /// loop and stack frame stay lean. A body may run callees in place and
    /// leave one of them on top when it exits, so every exit is taken for the
    /// frame on top of the stack. Outside the guarded loop a function Tier 2
    /// runs is left to `run` when its body defers to Tier 2
    /// (see [`crate::native_aot::CompiledBodyPair::defers_to_fast_tier`]).
    ///
    /// [`CompiledBodyPair`]: crate::native_aot::CompiledBodyPair
    #[cold]
    #[inline(never)]
    fn try_run_compiled_chain<const GUARDED: bool>(
        &mut self,
        mut position: Position,
        count: bool,
    ) -> Result<Position, LoopExit> {
        use crate::native_aot::CompiledExit;
        loop {
            let Some(body) = self.code.compiled_body(position.frame.function) else {
                return Ok(position);
            };
            if body.hosted && !GUARDED && position.ip == 0 {
                if body.defers_to_fast_tier && position.frame.has_extras() {
                    // No body stands in for such a frame (`Vm::stands_in`).
                    return Ok(position);
                }
                if std::mem::take(&mut self.skip_aot2) {
                    return Ok(position);
                }
                self.publish(0);
                return Err(LoopExit::Aot2);
            }
            if !body.runs_at::<GUARDED>(position.ip)
                || (!GUARDED && body.yields_to_fast_tier(self.code.facts(position.frame.function)))
            {
                return Ok(position);
            }
            let exit = body.run::<GUARDED>(self, position.frame, 0, position.ip as u32);
            let Some(&top) = self.stack.current() else {
                return Err(LoopExit::Invalid);
            };
            match exit {
                CompiledExit::Return(src) => {
                    match self.leave_plain::<GUARDED>(&top, src, self.code.facts(top.function)) {
                        Step::Switched(next_ip) => {
                            if GUARDED && self.ids.has_doomed() {
                                return Err(destructors_due());
                            }
                            position = self.switched_position(next_ip);
                        }
                        Step::Yield => return Err(LoopExit::Yield),
                        Step::Done(next_ip) => {
                            if GUARDED && self.ids.has_doomed() {
                                self.publish(next_ip);
                                return Err(destructors_due());
                            }
                            position = Position {
                                frame: self.stack.current().copied().unwrap_or(top),
                                ip: next_ip,
                            };
                        }
                        Step::Slow => {
                            let inst = match src {
                                Some(src) => Instruction::Return { src },
                                None => Instruction::ReturnNull,
                            };
                            return Err(LoopExit::Slow(inst));
                        }
                    }
                }
                CompiledExit::Call => {
                    if GUARDED && self.ids.has_doomed() {
                        return Err(destructors_due());
                    }
                    position = Position {
                        frame: top,
                        ip: top.ip(),
                    };
                }
                CompiledExit::Yield { ip } => {
                    self.publish(ip as usize);
                    return Err(LoopExit::Yield);
                }
                CompiledExit::Destructors { ip } => {
                    self.publish(ip as usize);
                    return Err(destructors_due());
                }
                CompiledExit::Unwind { ip } => {
                    if self.pending_error.is_some() {
                        self.publish(ip as usize + 1);
                        return Err(LoopExit::Error);
                    }
                    let Some(&instruction) = self.code.instructions(top.function).get(ip as usize)
                    else {
                        self.publish(ip as usize);
                        return Err(LoopExit::Invalid);
                    };
                    self.publish(ip as usize + 1);
                    return Err(LoopExit::Slow(instruction));
                }
                CompiledExit::Interpret { ip } => {
                    position = self.interpret_one::<GUARDED>(top, ip as usize, count)?;
                }
                CompiledExit::InterpretFrame { ip } => {
                    return Ok(Position {
                        frame: top,
                        ip: ip as usize,
                    });
                }
            }
        }
    }

    /// Runs the one instruction at `ip` of `frame` (on top of the stack) that
    /// compiled code left to the interpreter, and answers where to go on.
    #[inline(never)]
    fn interpret_one<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        ip: usize,
        count: bool,
    ) -> Result<Position, LoopExit> {
        let Some(&instruction) = self.code.instructions(frame.function).get(ip) else {
            self.publish(ip);
            return Err(LoopExit::Invalid);
        };
        let mut next_ip = ip + 1;
        if count {
            self.executed += 1;
        }
        let step = {
            let slots = &mut self.registers.tail_mut(frame.base());
            match scalar_step::<GUARDED, _>(&instruction, slots, &mut next_ip) {
                ScalarStep::Fallback => match instruction {
                    Instruction::FetchIndex {
                        dst,
                        base,
                        index,
                        mode,
                        ..
                    } => any_index_step::<GUARDED, _>(dst, base, index, mode, slots),
                    _ => ScalarStep::Fallback,
                },
                complete => complete,
            }
        };
        match step {
            ScalarStep::Complete | ScalarStep::Released => {
                if GUARDED && step == ScalarStep::Released && self.ids.has_doomed() {
                    self.publish(next_ip);
                    return Err(destructors_due());
                }
                if next_ip <= ip && self.spend_work() {
                    self.publish(next_ip);
                    return Err(LoopExit::Yield);
                }
                return Ok(Position { frame, ip: next_ip });
            }
            ScalarStep::Fallback => {}
        }
        let mut work = self.work;
        let facts = self.code.facts(frame.function);
        let step = self.step_outlined::<GUARDED>(
            &instruction,
            &Position { frame, ip: next_ip },
            facts,
            &mut work,
        );
        self.work = work;
        match step {
            Step::Done(after_ip) => {
                if GUARDED && self.ids.has_doomed() {
                    self.publish(after_ip);
                    return Err(destructors_due());
                }
                Ok(Position {
                    frame: self.stack.current().copied().unwrap_or(frame),
                    ip: after_ip,
                })
            }
            Step::Switched(next_ip) => {
                if GUARDED && self.ids.has_doomed() {
                    return Err(destructors_due());
                }
                Ok(self.switched_position(next_ip))
            }
            Step::Slow => {
                if self.dissolve_operands(&instruction, frame) {
                    return Ok(Position { frame, ip });
                }
                self.publish(next_ip);
                Err(LoopExit::Slow(instruction))
            }
            Step::Yield => Err(LoopExit::Yield),
        }
    }

    /// The work at which the loop looks up next, see [`Self::at_work_limit`].
    #[inline(always)]
    fn work_limit(&self) -> usize {
        (self.work + self.tier_two_after).min(YIELD_AFTER_STEPS)
    }

    /// What the loop does when its work reaches [`Self::work_limit`]: it hands over
    /// to the VM after [`YIELD_AFTER_STEPS`], and before that it lets Tier 2
    /// go on with the running loop, if it can.
    #[cold]
    #[inline(never)]
    fn at_work_limit<const GUARDED: bool>(
        &mut self,
        position: Position,
        compiled: bool,
    ) -> Result<Position, LoopExit> {
        if self.work >= YIELD_AFTER_STEPS {
            self.work = 0;
            self.publish(position.ip);
            return Err(LoopExit::Yield);
        }
        let work = self.work;
        let facts = self.code.facts(position.frame.function);
        let function = position.frame.function;
        let state = facts.fast_state.get();
        let depth = self.stack.depth();
        let late = facts.fast_candidate == crate::function_facts::FastCandidate::Late;
        let next = if facts.fast_candidate == crate::function_facts::FastCandidate::None
            || state == FastState::Disabled
            || (state == FastState::Resting
                && self.code.still_rests(function, self.tier_two_after, late))
        {
            position
        } else {
            self.try_run_fast_chain::<GUARDED>(position, compiled, false, true)?
        };
        // It ran long enough, or to the end of the function: the values that
        // Tier 2 does not take may be gone. The end of a function that is
        // late says nothing: its loops may be too short to come in for.
        let long_enough = self.work.saturating_sub(work) >= WORTH_ENTERING;
        if state == FastState::Resting && (long_enough || (!late && self.stack.depth() < depth)) {
            let facts = self.code.facts(function);
            if !facts.only_loops_native() {
                facts.fast_state.set(FastState::Active);
            } else if long_enough {
                facts.fast_state.set(FastState::Looping);
            }
        } else if late && !long_enough && self.work != work {
            self.code.rest_from_fast(function, function);
        }
        self.tier_two_after = if self.work == work {
            (self.tier_two_after * 2).min(TIER_TWO_AT_MOST)
        } else {
            TIER_TWO_AFTER_STEPS
        };
        Ok(next)
    }

    /// Try running a chain of Tier-2 candidate frames without taking `&mut position`
    /// so `position` stays 100% register-allocated inside `Machine::run`.
    /// With `COMPILED`, a frame Tier 2 cannot run that has a compiled body
    /// goes on in the compiled chain. `looping` says that `position` may be
    /// inside a loop that has run for a while.
    #[cold]
    #[inline(never)]
    fn try_run_fast_chain<const GUARDED: bool>(
        &mut self,
        mut position: Position,
        compiled: bool,
        count: bool,
        mut looping: bool,
    ) -> Result<Position, LoopExit> {
        let start = position;
        loop {
            let (entered, work) = (position.frame.function, self.work);
            let was_looping = std::mem::take(&mut looping);
            let arrival = match was_looping && position.ip != 0 {
                true => Arrival::Looping,
                false => Arrival::Called,
            };
            let exit = self.try_run_fast(position, arrival);
            #[cfg(all(
                feature = "runtime-jit",
                target_os = "linux",
                target_pointer_width = "64",
                any(target_arch = "x86_64", target_arch = "aarch64")
            ))]
            let exit = if exit.is_none()
                && position.ip == 0
                && matches!(
                    position.frame.kind(),
                    CallKind::Closure | CallKind::Constructor
                )
                && phera_jit::aot::installed()
                && self.code.facts(entered).starts_native()
            {
                self.packaged_frame_entry(position)
            } else {
                exit
            };
            let Some(exit) = exit else {
                return self.after_fast_chain::<GUARDED>(position, start, compiled, count);
            };
            match exit {
                crate::fast_tier::FastExit::Returned(next) => {
                    position = next;
                    let next_facts = self.code.facts(next.frame.function);
                    if next_facts.fast_candidate == crate::function_facts::FastCandidate::All
                        && next_facts.fast_state.get() == FastState::Active
                    {
                        continue;
                    }
                    return self.after_fast_chain::<GUARDED>(position, start, compiled, count);
                }
                crate::fast_tier::FastExit::Deopt {
                    position: next,
                    yield_now,
                    left_again,
                    compile_callee,
                } => {
                    position = next;
                    if let Some(callee_idx) = compile_callee {
                        self.code.compile_fast_callee(callee_idx);
                        looping = was_looping;
                        continue;
                    }
                    if let Some(left) = left_again
                        && self.work.saturating_sub(work) < WORTH_ENTERING
                    {
                        self.code.rest_from_fast(left, entered);
                    }
                    if yield_now {
                        // A terminal native store can release the last
                        // owner. Its successor has already been published.
                        if GUARDED && self.ids.has_doomed() {
                            return Err(destructors_due());
                        }
                        return Err(LoopExit::Yield);
                    }
                    return self.after_fast_chain::<GUARDED>(position, start, compiled, count);
                }
            }
        }
    }

    /// Where Tier 2 stopped: the interpreter goes on at `position`, or, with
    /// `compiled`, the compiled chain when the frame has a compiled body. The
    /// VM has refused the AOT 2.0 body of a frame that Tier 2 left where it
    /// was, at `start`, and would refuse it for ever.
    #[inline(always)]
    fn after_fast_chain<const GUARDED: bool>(
        &mut self,
        position: Position,
        start: Position,
        compiled: bool,
        count: bool,
    ) -> Result<Position, LoopExit> {
        if compiled
            && self
                .code
                .runs_compiled::<GUARDED>(position.frame.function, position.ip)
        {
            let function = position.frame.function;
            if position.ip == 0
                && start.ip == 0
                && position.frame.base() == start.frame.base()
                && self
                    .code
                    .compiled_body(function)
                    .is_some_and(|body| body.hosted)
            {
                return Ok(position);
            }
            return self.try_run_compiled_chain::<GUARDED>(position, count);
        }
        Ok(position)
    }

    /// Try to run the current frame on the Tier-2 compact register VM, or in
    /// native code: from the start, or from inside a loop that has run for a
    /// while.
    #[cold]
    #[inline(never)]
    fn try_run_fast(
        &mut self,
        position: Position,
        arrival: Arrival,
    ) -> Option<crate::fast_tier::FastExit> {
        #[cfg(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ))]
        let depth = self.stack.depth();
        #[allow(unused_mut)]
        let mut exit = self.run_fast_once(position, arrival)?;
        #[cfg(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ))]
        while let Some(offered) = self
            .fast_stack
            .as_mut()
            .and_then(|stack| stack.scratch.offered.take())
        {
            exit = self.after_offer(exit, offered);
            // The functions that Tier 2 had called from `position` on are the
            // VM's now. It goes on with each that is returned to.
            while let crate::fast_tier::FastExit::Returned(next) = exit
                && self.stack.depth() >= depth
                && !self.ids.has_doomed()
                && let Some(ran) = self.run_fast_once(next, Arrival::Aligning)
            {
                exit = ran;
            }
        }
        Some(exit)
    }

    /// Tier 2 stopped for a loop that has run for a while. Native code goes on
    /// with it, and Tier 2 after it, or else Tier 2 at once.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    fn after_offer(
        &mut self,
        exit: crate::fast_tier::FastExit,
        offered: crate::fast_tier::stack::Offered,
    ) -> crate::fast_tier::FastExit {
        use crate::fast_tier::FastExit;
        use crate::fast_tier::offers::WORTH_CALLS;
        use crate::fast_tier::stack::{OfferPlace, WORTH_OFFERING};
        let FastExit::Deopt { position, .. } = exit else {
            return exit;
        };
        self.work = offered.work;
        if self.ids.has_doomed() {
            return exit;
        }
        let work = self.work;
        let native = match offered.at_start {
            true => self.run_native_loop(position, Arrival::Offered),
            false => None,
        };
        let worth = match offered.place {
            OfferPlace::Numbers(_) => WORTH_OFFERING,
            OfferPlace::Calls(_) => WORTH_CALLS,
        };
        let long_enough = match &native {
            None => false,
            Some(FastExit::Deopt {
                yield_now: false, ..
            }) => self.work.saturating_sub(work) >= worth,
            // It used up the budget.
            Some(_) => true,
        };
        self.code.offered(offered, native.is_some(), long_enough);
        let next = match native {
            None => position,
            Some(FastExit::Deopt {
                position,
                yield_now: false,
                ..
            }) => position,
            Some(exit) => return exit,
        };
        let stopped = FastExit::Deopt {
            position: next,
            yield_now: false,
            left_again: None,
            compile_callee: None,
        };
        self.run_fast_once(next, Arrival::Aligning)
            .unwrap_or(stopped)
    }

    /// One run of [`Machine::try_run_fast`]: until native code or Tier 2 stops.
    #[inline(always)]
    fn run_fast_once(
        &mut self,
        mut position: Position,
        arrival: Arrival,
    ) -> Option<crate::fast_tier::FastExit> {
        let frame = position.frame;
        let extras_blocked = frame.has_called()
            || (frame.has_extras()
                && self
                    .stack
                    .depth()
                    .checked_sub(1)
                    .map(|depth| self.stack.extras(depth))
                    .is_some_and(|extras| {
                        extras.called.is_some()
                            || extras.property_hook.is_some()
                            || extras.holds_magic_entry()
                    }));
        if extras_blocked
            || (frame.passed().is_some() && position.ip != 0)
            || matches!(frame.kind(), CallKind::Closure | CallKind::Constructor)
            || self.stack.has_calls_from(frame.start())
        {
            return None;
        }
        #[cfg(not(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        )))]
        let native = false;
        #[cfg(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ))]
        let native =
            !self.count_instructions && !self.ids.has_doomed() && phera_jit::native_enabled();
        #[cfg(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ))]
        if native {
            let facts = self.code.facts(frame.function);
            let looks = match position.ip {
                0 => facts.starts_native(),
                _ => !matches!(arrival, Arrival::Called | Arrival::Aligning),
            };
            if looks && let Some(exit) = self.run_native_loop(position, arrival) {
                return Some(exit);
            }
            use crate::function_facts::FastCandidate;
            let candidate = facts.fast_candidate;
            if candidate == FastCandidate::Native
                || candidate == FastCandidate::NativeLoop && position.ip == 0
            {
                if facts.fast_state.get() == FastState::Looping {
                    facts.fast_state.set(FastState::Resting);
                }
                return None;
            }
        }
        // Only the native entry handles omitted arguments here.
        if frame.passed().is_some() {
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
        // The first rounds of a loop that native code may go on with: Tier 2
        // stops when its work reaches the limit.
        let (before, depth) = (self.work, self.stack.depth());
        let first_rounds = native
            && match arrival {
                Arrival::Called => true,
                Arrival::Looping => !self.starts_loop(position),
                Arrival::HandedOver(_) | Arrival::Offered | Arrival::Aligning => false,
            }
            && before + WORTH_ENTERING < YIELD_AFTER_STEPS
            && entry_fast.hand_over.as_ref().is_some_and(|it| it.due());
        let fast_stack = self
            .fast_stack
            .get_or_insert_with(|| Box::new(crate::fast_tier::FastStack::new()));
        fast_stack.scratch.echo_open = self.echo.is_some_and(crate::output::EchoGate::allows);
        fast_stack.scratch.offers = native;
        let waiting = cfg!(debug_assertions) && self.ids.holds_released();
        if first_rounds {
            self.work = YIELD_AFTER_STEPS - WORTH_ENTERING;
        }
        if frame.has_iterators() && entry_fast.loops > 0 {
            let loops = &mut fast_stack.scratch.loops;
            position.frame =
                crate::fast_tier::foreach::take_loops(loops, self.stack, entry_fast, frame);
        }
        macro_rules! run_fast {
            ($stack:expr) => {
                crate::fast_tier::exec::run_fast(
                    self.code,
                    self.classes,
                    &table,
                    self.stack,
                    self.registers,
                    $stack,
                    position,
                    entry_fast,
                    fast_ip as usize,
                    self.stop,
                    self.frame_limit,
                    &mut self.work,
                    &mut self.executed,
                    crate::fast_tier::oop::ClassValues {
                        states: self.class_states,
                        cases: self.enum_cases,
                    },
                )
            };
        }
        let exit = if self.ids.has_due() {
            let plain = std::mem::replace(&mut **fast_stack, crate::fast_tier::FastStack::new());
            let mut guarded = plain.with_due::<true>();
            let exit = run_fast!(&mut guarded);
            **fast_stack = guarded.with_due();
            exit
        } else {
            run_fast!(&mut **fast_stack)
        };
        if let Some(shortened) = fast_stack.scratch.shortened.take() {
            (self.work, fast_stack.scratch.offered) = shortened.settle(&exit, self.work);
        }
        debug_assert!(
            waiting || !self.ids.holds_released(),
            "Tier 2 leaves every release that runs a destructor to the interpreter"
        );
        if first_rounds {
            drop(table);
            return Some(self.after_first_rounds(exit, (before, depth), frame.function));
        }
        Some(exit)
    }

    /// Whether native code could go on with a loop from `position`.
    fn starts_loop(&self, position: Position) -> bool {
        #[cfg(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ))]
        return phera_jit::starts_loop(
            &self.code.facts(position.frame.function).instructions,
            position.ip,
        );
        #[cfg(not(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        )))]
        {
            let _ = position;
            false
        }
    }

    /// Tier 2 ran `entered`, at `depth` on the stack, for at most
    /// [`WORTH_ENTERING`] rounds and calls, with `work` done before that. A
    /// loop that is still running goes on in native code, or else in Tier 2.
    fn after_first_rounds(
        &mut self,
        mut exit: crate::fast_tier::FastExit,
        (mut work, depth): (usize, usize),
        entered: FunctionIndex,
    ) -> crate::fast_tier::FastExit {
        use crate::fast_tier::FastExit;
        let mut allowed = WORTH_ENTERING;
        let mut left = TO_LOOP_START;
        loop {
            let position = match exit {
                FastExit::Deopt {
                    position,
                    yield_now: true,
                    ..
                } => {
                    if self.ids.has_doomed() {
                        return exit;
                    }
                    work += allowed;
                    position
                }
                _ => {
                    work += self.work.saturating_sub(YIELD_AFTER_STEPS - allowed);
                    match exit {
                        // Out of a function that the loop called.
                        FastExit::Returned(position) if self.stack.depth() >= depth => position,
                        _ => {
                            self.work = work;
                            return exit;
                        }
                    }
                }
            };
            self.work = work;
            let stopped = FastExit::Deopt {
                position,
                yield_now: false,
                left_again: None,
                compile_callee: None,
            };
            // A call counts too: Tier 2 can stop halfway through a round.
            let at_start = self.stack.depth() == depth
                && position.frame.function == entered
                && self.starts_loop(position);
            if at_start || left == 0 {
                self.code.handed_over(entered, false);
                let arrival = match at_start {
                    true => Arrival::HandedOver(entered),
                    false => Arrival::Aligning,
                };
                return self.try_run_fast(position, arrival).unwrap_or(stopped);
            }
            left -= 1;
            allowed = 1;
            self.work = YIELD_AFTER_STEPS - allowed;
            let Some(next) = self.try_run_fast(position, Arrival::Aligning) else {
                self.work = work;
                self.code.handed_over(entered, false);
                return stopped;
            };
            exit = next;
        }
    }

    /// Out-of-line entry to [`Machine::step`] for cold callers (`interpret_one`,
    /// `debug_step`, `run_instrumented`, AOT fallbacks) so they do not each
    /// inline their own copy of `step`.
    #[inline(never)]
    pub(crate) fn step_outlined<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &crate::function_facts::FunctionFacts,
        work: &mut usize,
    ) -> Step {
        self.step::<GUARDED>(instruction, position, facts, work)
    }

    /// The instructions that are not simple but need only the borrowed
    /// state: `foreach` over a snapshot, direct calls and plain returns.
    #[inline(always)]
    pub(crate) fn step<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &crate::function_facts::FunctionFacts,
        work: &mut usize,
    ) -> Step {
        match *instruction {
            Instruction::IterNext { iter, value, end } => {
                self.next_element::<GUARDED>(*position, iter, value, end, work)
            }
            Instruction::IterNextKeyed {
                iter,
                key,
                value,
                end,
            } => {
                self.work = *work;
                let step = self.next_keyed_element::<GUARDED>(*position, (iter, key, value, end));
                *work = self.work;
                step
            }
            // Rare on the routes: out of `step`'s line (see `cold_step`).
            Instruction::AppendLocal { .. }
            | Instruction::StaticCall { .. }
            | Instruction::CheckType { .. }
            | Instruction::New { .. }
            | Instruction::NewDynamic { .. }
            | Instruction::Clone { with: None, .. }
            | Instruction::InitDynamicCall { .. }
            | Instruction::InitUserCallback { .. }
            | Instruction::SendUserCallback { .. }
            | Instruction::MakeCallable { .. }
            | Instruction::DynamicMethodCall { .. }
            | Instruction::BindStatic { .. }
            | Instruction::NameArgument { .. } => {
                self.work = *work;
                let step = self.cold_step::<GUARDED>(*instruction, position);
                *work = self.work;
                step
            }
            Instruction::Yield { .. }
            | Instruction::YieldFrom { .. }
            | Instruction::GeneratorStart
            | Instruction::GeneratorReturn { .. } => {
                self.work = *work;
                let step = self.generator_step::<GUARDED>(*instruction, position);
                *work = self.work;
                step
            }
            Instruction::FinallyCall { .. }
            | Instruction::FinallyReturn { .. }
            | Instruction::FinallyDiscard { .. } => self.finally_step(*instruction, position),
            Instruction::Throw { source } => self.throw_step::<GUARDED>(position, source),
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
            Instruction::InitCall { function } => {
                self.work = *work;
                let step = self.init_call::<GUARDED>(position, function);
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
            Instruction::FetchIndex {
                dst,
                base,
                index,
                mode,
                ..
            } => self.fetch_index::<GUARDED>(position, (dst, base, index, mode)),
            Instruction::Fetch { dst, path, mode } => {
                self.fetch_path::<GUARDED>(instruction, position, (dst, path, mode))
            }
            Instruction::CallDirect {
                function,
                args,
                count,
                dst,
                by_copy,
                ..
            } => {
                let unit_first = facts.unit_first;
                self.enter_direct::<GUARDED>(
                    *position,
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
                self.call_method::<GUARDED>(position, facts, site, dst, work)
            }
            Instruction::SendValue { .. }
            | Instruction::SendLocal { .. }
            | Instruction::SendTake { .. }
            | Instruction::SendPath { .. }
            | Instruction::SendSpread { .. } => {
                self.resume_sends::<GUARDED>(position, *instruction, work)
            }
            Instruction::AssignConst { .. } | Instruction::SendConst { .. } => {
                self.literal_step::<GUARDED>(*instruction, position)
            }
            Instruction::ReceiveDefault { param, passed } => {
                self.receive_default(*position, param, passed)
            }
            Instruction::LoadConst { dst, constant } => {
                self.load_constant(*position, dst, constant)
            }
            Instruction::Call { dst, .. } => {
                self.work = *work;
                let step = self.enter_prepared::<GUARDED>(position, dst);
                *work = self.work;
                step
            }
            Instruction::FetchThis { dst } | Instruction::ThisOrNull { dst } => {
                self.fetch_this(position, dst)
            }
            Instruction::Return { .. } | Instruction::ReturnNull => {
                let source = match *instruction {
                    Instruction::Return { src } => Some(src),
                    _ => None,
                };
                self.leave_plain::<GUARDED>(&position.frame, source, facts)
            }
            Instruction::MakeReference { dst, path } => {
                self.make_local_reference(position, dst, path, !GUARDED)
            }
            // The loop has tried it in the window. What is left to do here is
            // to publish what it raised, or to run a built-in that calls back.
            Instruction::CallNativeDirect { .. } if facts.registers as usize <= WINDOW => {
                self.start_direct_loop(position, facts, instruction)
            }
            Instruction::CallNativeDirect { .. } => {
                self.call_native_direct::<GUARDED>(position, facts, instruction)
            }
            Instruction::AssignPath { .. }
            | Instruction::AssignPathFromLocal { .. }
            | Instruction::AssignOpPath { .. }
            | Instruction::IncDecPath { .. }
            | Instruction::UnsetPath { .. } => {
                self.write_place::<GUARDED>(instruction, position, facts)
            }
            Instruction::ArraySpread { .. } => {
                self.unpack_arrays::<GUARDED>(instruction, position, facts)
            }
            Instruction::NewArray { .. }
            | Instruction::ArraySet { .. }
            | Instruction::ArrayFill { .. }
            | Instruction::ArrayPush { .. } => {
                self.work = *work;
                let step = self.build_array::<GUARDED>(instruction, position, facts);
                *work = self.work;
                step
            }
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
            | Instruction::ArrayKeyExists { .. } => {
                self.work = *work;
                let step = self.value_step::<GUARDED>(instruction, position);
                *work = self.work;
                step
            }
            // Listed, so that the instructions further_step never takes do
            // not pay for a call to it on their way to the VM.
            Instruction::GuardBuiltin { .. }
            | Instruction::BindReference { .. }
            | Instruction::DynamicInstanceOfBranch { .. }
            | Instruction::DynamicInstanceOfBranchIf { .. }
            | Instruction::CheckReturn { .. }
            | Instruction::ReturnChecked { .. }
            | Instruction::ReturnReference { .. }
            | Instruction::MakeClosure { .. }
            | Instruction::BuiltinFrame { .. }
            | Instruction::Capture { .. }
            | Instruction::InLiteralArray { .. }
            | Instruction::FetchClassName { .. }
            | Instruction::FetchClassConstant { .. }
            | Instruction::InstanceOf { .. }
            | Instruction::InstanceOfBranch { .. }
            | Instruction::InstanceOfBranchIf { .. }
            | Instruction::IterStart { .. }
            | Instruction::IterStartReference { .. }
            | Instruction::IterEnd { .. }
            | Instruction::FetchNamedClassConstant { .. }
            | Instruction::FetchConstant { .. }
            | Instruction::BindGlobal { .. }
            | Instruction::BuiltinUnary { .. }
            | Instruction::NamespacedBuiltin { .. }
            | Instruction::AssignTake { .. }
            | Instruction::IncDecLocal { .. }
            | Instruction::JumpIf { .. }
            | Instruction::JumpIfNot { .. }
            | Instruction::Assign { .. } => self.further_step::<GUARDED>(instruction, position),
            _ => Step::Slow,
        }
    }

    /// `IterNext`: the next element of a `foreach` without a key.
    #[inline(never)]
    pub(crate) fn next_element<const GUARDED: bool>(
        &mut self,
        position: Position,
        iterator: phera_bytecode::IterId,
        value: Reg,
        end: Target,
        work: &mut usize,
    ) -> Step {
        if !position.frame.has_iterators() {
            return Step::Slow;
        }
        let Some(state) = self
            .stack
            .current_iterators_present()
            .and_then(|iterators| iterators.get_mut(iterator.0))
        else {
            return Step::Slow;
        };
        // Arrays pay for one look at what the loop walks, and no more.
        if !matches!(state.walked, Walked::Array { .. }) {
            if state.walks_generator() {
                self.work = *work;
                let step = self.next_generated::<GUARDED>(position, iterator, (None, value), end);
                *work = self.work;
                return step;
            }
            match state.walked {
                Walked::Object { .. } => {
                    let slots = &mut self.registers.tail_mut(position.frame.base());
                    let next = (position.ip, end);
                    return match property_step(state, (None, value), slots, next, None) {
                        Some(ip) => Step::Done(ip),
                        None => self.next_property(position, iterator, (None, value), end),
                    };
                }
                Walked::Reference { .. } => {
                    return self.next_reference(position, iterator, (None, value), end);
                }
                Walked::Iterator(_) => {
                    return self.next_iterated::<GUARDED>(position, iterator, (None, value), end);
                }
                _ => {}
            }
        }
        let mut ip = position.ip;
        let slots = &mut self.registers.tail_mut(position.frame.base());
        match crate::iteration::snapshot_step(value, end, state, slots, &mut ip) {
            true => Step::Done(ip),
            false => Step::Slow,
        }
    }

    /// `IterNextKeyed`: the next key and element of a `foreach`.
    #[inline(never)]
    fn next_keyed_element<const GUARDED: bool>(
        &mut self,
        position: Position,
        (iter, key, value, end): (phera_bytecode::IterId, Reg, Reg, Target),
    ) -> Step {
        match self.next_keyed::<GUARDED>(position, (iter, key, value, end)) {
            Step::Slow => self.next_reference(position, iter, (Some(key), value), end),
            done => done,
        }
    }

    /// Advance the same iterator for interpreted and compiled keyed loops.
    #[inline]
    pub(crate) fn next_keyed<const GUARDED: bool>(
        &mut self,
        position: Position,
        (iter, key, value, end): (phera_bytecode::IterId, Reg, Reg, Target),
    ) -> Step {
        if !position.frame.has_iterators() {
            return Step::Slow;
        }
        let Some(state) = self
            .stack
            .current_iterators_present()
            .and_then(|it| it.get_mut(iter.0))
        else {
            return Step::Slow;
        };
        let Walked::Array { bulk_resume, .. } = state.walked else {
            return self.next_keyed_other::<GUARDED>(position, (iter, key, value, end));
        };
        let mut ip = position.ip;
        let slots = &mut self.registers.tail_mut(position.frame.base());
        if state.next == 1 && !self.count_instructions && self.natives.lean {
            let budget = YIELD_AFTER_STEPS.saturating_sub(self.work);
            self.work += state.skip_key_misses(self.code, position, slots, (key, value), budget);
        }
        // Once an ordinary step has run, the loop cannot enter the bulk
        // operation. Only a bulk yield can resume one partway through.
        if !GUARDED
            && (!state.has_started() || bulk_resume)
            && let Some(iter_ip) = ip.checked_sub(1)
        {
            let budget = YIELD_AFTER_STEPS.saturating_sub(self.work).max(1);
            match crate::iteration::keyed_add_loop_step(
                (key, value),
                end,
                (self.code.function(position.frame.function), iter_ip),
                state,
                slots,
                &mut ip,
                budget,
            ) {
                crate::iteration::KeyedAddStep::Done(spent) => {
                    self.work += spent.div_ceil(crate::iteration::BULK_ADDS_PER_WORK);
                    self.executed += (spent * 3) as u64;
                    return Step::Done(ip);
                }
                crate::iteration::KeyedAddStep::Yield => {
                    self.work = 0;
                    self.publish(ip);
                    return Step::Yield;
                }
                crate::iteration::KeyedAddStep::Fallback => {}
            }
        }
        match crate::iteration::keyed_step((key, value), end, state, slots, &mut ip) {
            true => Step::Done(ip),
            false => Step::Slow,
        }
    }

    /// [`Self::next_keyed`] of a loop that walks no array.
    #[inline(never)]
    fn next_keyed_other<const GUARDED: bool>(
        &mut self,
        position: Position,
        (iter, key, value, end): (phera_bytecode::IterId, Reg, Reg, Target),
    ) -> Step {
        let Some(state) = self
            .stack
            .current_iterators_present()
            .and_then(|it| it.get_mut(iter.0))
        else {
            return Step::Slow;
        };
        if state.walks_generator() {
            return self.next_generated::<GUARDED>(position, iter, (Some(key), value), end);
        }
        match state.walked {
            Walked::Object { .. } => {
                let slots = &mut self.registers.tail_mut(position.frame.base());
                let next = (position.ip, end);
                return match property_step(state, (Some(key), value), slots, next, None) {
                    Some(ip) => Step::Done(ip),
                    None => self.next_property(position, iter, (Some(key), value), end),
                };
            }
            Walked::Reference { .. } => {
                return self.next_reference(position, iter, (Some(key), value), end);
            }
            Walked::Iterator(_) => {
                return self.next_iterated::<GUARDED>(position, iter, (Some(key), value), end);
            }
            _ => {}
        }
        let slots = &mut self.registers.tail_mut(position.frame.base());
        match crate::iteration::keyed_native_step((key, value), state, slots) {
            true => Step::Done(position.ip),
            false => Step::Slow,
        }
    }

    /// Count a loop round or a call; `true` when it is time to hand over.
    #[inline(always)]
    pub(crate) fn spend_work(&mut self) -> bool {
        self.work += 1;
        if self.work >= YIELD_AFTER_STEPS {
            self.work = 0;
            return true;
        }
        false
    }

    /// Store the running frame's next instruction, before anything else
    /// looks at the frame.
    pub(crate) fn publish(&mut self, ip: usize) {
        if let Some(frame) = self.stack.current_mut() {
            frame.set_ip(ip);
        }
    }
}

impl Machine<'_> {
    /// A frame switch always leaves a live frame on the stack. Read it
    /// once here, including any marks set after the frame was pushed.
    #[inline(always)]
    pub(crate) fn switched_position(&self, ip: usize) -> Position {
        Position {
            frame: *self.stack.current().expect("frame after VM step"),
            ip,
        }
    }
}

// Return even the out-of-line steps in two machine words. Returning a
// second copy of the active frame here forces every step to use a result
// buffer, including native calls that never change frames.
const _: () = assert!(size_of::<Step>() <= 2 * size_of::<usize>());

/// What a non-simple step did.
pub(crate) enum Step {
    /// Finished; continue at this instruction.
    Done(usize),
    /// The stack now holds the new or updated frame. Only the resume
    /// offset travels back to the loop (foreach can change frame flags
    /// without publishing the running instruction pointer).
    Switched(usize),
    /// Needs the VM.
    Slow,
    /// A call spent the rest of the budget and published the next frame.
    Yield,
}

/// Match `IterNextKeyed(iter, k, v, end)` at `iter_ip` followed by optional
/// `Move(temp, reg)` copies, `AssignOpPath(Add, dst, dst_arr[k], v)`, optional
/// `Clear(temp)*` or `ClearSet`s of temporaries, and `Jump(iter_ip)`.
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
    loop {
        let registers = match insts.get(p) {
            Some(&Instruction::Clear { reg }) => RegisterSet::new(reg),
            Some(&Instruction::ClearSet { registers }) => registers,
            _ => break,
        };
        if registers.first.index() < locals {
            return None;
        }
        if registers.contains(dst) {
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
