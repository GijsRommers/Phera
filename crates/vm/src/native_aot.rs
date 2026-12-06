//! Safe-Rust AOT native execution ABI (`CompiledBody` / `CompiledExit`),
//! [`NativeAotCtx`] execution handle, and unit-hash-keyed [`NativeAotRegistry`].
//!
//! # Architecture
//!
//! Every AOT-compiled PHP function operates directly on Phera's canonical
//! [`Registers`](crate::calls::registers::Registers) window and 16-byte
//! [`Frame`](crate::calls::frame::Frame) on [`CallStack`](crate::calls::call_stack::CallStack).
//! Because every PHP-visible local lives in its canonical register slot:
//!
//! - Leaving compiled code at any point (`Interpret`, `Call`, `Yield`,
//!   `Destructors`, `Unwind`) simply publishes `ip` and returns a
//!   [`CompiledExit`] enum — zero frame reconstruction, exact
//!   `debug_backtrace()`, exact exception line numbers, `static::`, `$this`,
//!   references, and PHP 8.5 destructor ordering.
//! - Compiled functions are registered by `(unit_source_hash, fn_ordinal)`
//!   together with the runtime's 16-byte `runtime_abi_hash` so dynamically
//!   assigned [`FunctionIndex`](crate::code_table::FunctionIndex) numbers bind
//!   cleanly at `CodeTable::load` time and stale binaries can never mismatch.
//! - Everything here is 100% safe Rust (`#![forbid(unsafe_code)]`).

use foldhash::{HashMap, HashMapExt};
use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, CastKind, ClassBinding, ConstId, FetchMode, FinallyEntry,
    FunctionId, IncDec, Instruction, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target,
    TypeId, UnaryOp,
};
use phera_extension_api::NativeError;
use phera_value::{Value, to_bool};

use crate::calls::execution_loop::{Machine, Position, Step, YIELD_AFTER_STEPS as VM_YIELD_STEPS};
use crate::calls::frame::Frame;
use crate::fast::{
    ScalarStep, array_index_step, assign_literal, scalar_step, store, store_integer, write_slot,
};
use crate::fast_values::value_step;
use crate::function_facts::{FastCandidate, FunctionFacts};
use crate::operators::fast_binary;

/// Work-unit threshold before yielding back to Tokio so other tasks run.
pub const YIELD_AFTER_STEPS: usize = VM_YIELD_STEPS;

/// Signature of a 100%-safe-Rust AOT-compiled PHP function body, in its
/// unguarded (`G == false`) or guarded (`G == true`) form.
///
/// - `ctx`: safe execution handle exposing the current frame's canonical
///   register window, fast scalar/property/call helpers, and work-budget
///   counter. `G` says whether a live object has a destructor, so a release
///   may queue one; the unguarded form has no destructor checks at all.
/// - `base`: the current frame's base offset in the canonical register stack
///   (matches `ctx.base()`).
/// - `resume`: exact bytecode instruction offset to enter or resume at (`0` on
///   initial entry; `ip` after returning from a callee, `Interpret`,
///   `Destructors`, or `Yield`).
pub type CompiledBody<const G: bool> =
    fn(&mut NativeAotCtx<'_, '_, G>, base: usize, resume: u32) -> CompiledExit;

/// How many compiled PHP calls may nest on the Rust stack before a call goes
/// back to `Machine::run`, which runs deeper calls without Rust recursion.
pub const MAX_AOT_DEPTH: u32 = 32;

/// Both forms of one compiled PHP function. `Machine::run` picks one by its
/// own `GUARDED` parameter, so the choice costs nothing at run time.
#[derive(Clone, Copy)]
pub struct CompiledBodyPair {
    /// The body for the loop where no live object has a destructor.
    pub unguarded: CompiledBody<false>,
    /// The body for the loop that checks for due destructors.
    pub guarded: CompiledBody<true>,
    /// Whether Tier 2 (`FastVm`) runs the function instead whenever it would
    /// (see [`prefers_fast_tier`]). True for bodies lowered from bytecode by
    /// `phera-native-gen`: Tier 2's typed loop beats a lowering that calls
    /// one helper per instruction on the loops it takes.
    pub defers_to_fast_tier: bool,
}

impl CompiledBodyPair {
    /// Pairs the two instantiations of one function:
    /// `CompiledBodyPair::new(f::<false>, f::<true>)`. The body always runs,
    /// also where Tier 2 could.
    pub const fn new(unguarded: CompiledBody<false>, guarded: CompiledBody<true>) -> Self {
        Self {
            unguarded,
            guarded,
            defers_to_fast_tier: false,
        }
    }

    /// Pairs the two instantiations of a function lowered from bytecode,
    /// which leaves the functions Tier 2 runs to Tier 2 outside the guarded
    /// loop.
    pub const fn lowered(unguarded: CompiledBody<false>, guarded: CompiledBody<true>) -> Self {
        Self {
            unguarded,
            guarded,
            defers_to_fast_tier: true,
        }
    }

    /// Whether the unguarded loop leaves the function with `facts` to the
    /// interpreter and Tier 2 instead of running this body.
    #[inline(always)]
    pub(crate) fn yields_to_fast_tier(self, facts: &FunctionFacts) -> bool {
        self.defers_to_fast_tier && prefers_fast_tier(facts)
    }

    /// Runs the form matching `G` on `frame`, at nesting depth `depth`.
    #[inline(always)]
    pub(crate) fn run<const G: bool>(
        self,
        machine: &mut Machine<'_>,
        frame: Frame,
        depth: u32,
        resume: u32,
    ) -> CompiledExit {
        let base = frame.base();
        if G {
            let mut ctx = NativeAotCtx::<'_, '_, true>::new(machine, frame, depth);
            (self.guarded)(&mut ctx, base, resume)
        } else {
            let mut ctx = NativeAotCtx::<'_, '_, false>::new(machine, frame, depth);
            (self.unguarded)(&mut ctx, base, resume)
        }
    }
}

/// Control-flow exit returned by a [`CompiledBody`] to `Machine::run`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompiledExit {
    /// Frame returned a value (or null) via normal return path; caller/VM pops frame.
    Return(Option<Reg>),
    /// Hand off to `Machine::run` starting at exact bytecode `ip` (for unsupported ops or deopt).
    Interpret { ip: u32 },
    /// A callee frame was pushed onto `CallStack` (with caller's resume `ip`
    /// already published); switch execution to the new top frame iteratively
    /// without Rust stack recursion.
    Call,
    /// Yield work budget back to Tokio at `ip` and resume compiled body after.
    Yield { ip: u32 },
    /// A heap release queued a destructor in GUARDED mode; run destructors and resume at `ip`.
    Destructors { ip: u32 },
    /// Throw / unwind exception (exception already staged via [`NativeAotCtx::stage_error`]
    /// or slow op at `ip` triggers throw).
    Unwind { ip: u32 },
}

/// Outcome of an inline fast helper invoked through [`NativeAotCtx`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    /// Operation completed cleanly with no pending destructors.
    Done,
    /// Operation completed, and a heap release queued a destructor in guarded
    /// mode; caller must return `CompiledExit::Destructors { ip: next_ip }`.
    Destructors,
    /// Operands or runtime state require the general VM path; caller must
    /// return `CompiledExit::Interpret { ip }`.
    Fallback,
}

impl StepOutcome {
    /// Converts a non-`Done` outcome directly into a [`CompiledExit`] for the
    /// bytecode instruction at `ip` (whose successor is `ip + 1`).
    #[inline(always)]
    pub fn into_exit(self, ip: u32) -> Option<CompiledExit> {
        match self {
            Self::Done => None,
            Self::Destructors => Some(CompiledExit::Destructors { ip: ip + 1 }),
            Self::Fallback => Some(CompiledExit::Interpret { ip }),
        }
    }
}

/// One compiled PHP function entry within a unit's compiled table.
#[derive(Clone, Copy)]
pub struct CompiledFnEntry {
    /// Function ordinal within the unit: `0` = unit `main`,
    /// `1..=N` = `unit.functions[ordinal - 1]`.
    pub ordinal: u32,
    /// Safe-Rust native function body.
    pub body: CompiledBodyPair,
}

/// Process-shared registry mapping `(unit_source_hash, fn_ordinal)` to native
/// Rust [`CompiledBody`] functions, guarded by `runtime_abi_hash`.
///
/// Immutable after construction and cheap to share via `Arc<NativeAotRegistry>`
/// across `Runtime`, `WebWorker`, `Vm`, and snapshot forks.
pub struct NativeAotRegistry {
    runtime_abi_hash: [u8; 16],
    by_unit: HashMap<[u8; 16], Box<[CompiledFnEntry]>>,
    total_functions: usize,
}

impl NativeAotRegistry {
    /// Creates an empty registry tagged with `runtime_abi_hash`.
    pub fn new(runtime_abi_hash: [u8; 16]) -> Self {
        Self {
            runtime_abi_hash,
            by_unit: HashMap::new(),
            total_functions: 0,
        }
    }

    /// Builds a registry from a flat slice of `(unit_source_hash, fn_ordinal, body)` entries.
    pub fn from_entries(
        runtime_abi_hash: [u8; 16],
        entries: &[([u8; 16], u32, CompiledBodyPair)],
    ) -> Self {
        let mut grouped: HashMap<[u8; 16], Vec<CompiledFnEntry>> = HashMap::new();
        for &(unit_hash, ordinal, body) in entries {
            let bucket = grouped.entry(unit_hash).or_default();
            if let Some(existing) = bucket.iter_mut().find(|e| e.ordinal == ordinal) {
                existing.body = body;
            } else {
                bucket.push(CompiledFnEntry { ordinal, body });
            }
        }
        let mut total_functions = 0;
        let by_unit = grouped
            .into_iter()
            .map(|(hash, mut list)| {
                list.sort_unstable_by_key(|e| e.ordinal);
                total_functions += list.len();
                (hash, list.into_boxed_slice())
            })
            .collect();
        Self {
            runtime_abi_hash,
            by_unit,
            total_functions,
        }
    }

    /// Registers one compiled function for `(unit_source_hash, fn_ordinal)`.
    /// Replaces any prior entry with the same key.
    pub fn register(&mut self, unit_source_hash: [u8; 16], ordinal: u32, body: CompiledBodyPair) {
        let mut list = self
            .by_unit
            .remove(&unit_source_hash)
            .map(Vec::from)
            .unwrap_or_default();
        if let Some(existing) = list.iter_mut().find(|e| e.ordinal == ordinal) {
            existing.body = body;
        } else {
            list.push(CompiledFnEntry { ordinal, body });
            list.sort_unstable_by_key(|e| e.ordinal);
            self.total_functions += 1;
        }
        self.by_unit
            .insert(unit_source_hash, list.into_boxed_slice());
    }

    /// Builder-style helper chaining [`Self::register`].
    pub fn with_fn(
        mut self,
        unit_source_hash: [u8; 16],
        ordinal: u32,
        body: CompiledBodyPair,
    ) -> Self {
        self.register(unit_source_hash, ordinal, body);
        self
    }

    /// The 16-byte runtime ABI hash this registry was compiled against.
    #[inline]
    pub fn runtime_abi_hash(&self) -> [u8; 16] {
        self.runtime_abi_hash
    }

    /// Whether this registry matches `expected` runtime ABI hash.
    #[inline]
    pub fn matches_abi(&self, expected: [u8; 16]) -> bool {
        self.runtime_abi_hash == expected
    }

    /// Total number of compiled functions registered across all units.
    #[inline]
    pub fn len(&self) -> usize {
        self.total_functions
    }

    /// Whether the registry contains no compiled functions.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.total_functions == 0
    }

    /// Looks up all compiled function entries belonging to a unit by its
    /// BLAKE2b-128 source hash.
    #[inline]
    pub fn unit_entries(&self, unit_source_hash: &[u8; 16]) -> Option<&[CompiledFnEntry]> {
        self.by_unit.get(unit_source_hash).map(Box::as_ref)
    }
}

/// Safe public execution context passed to every [`CompiledBody`].
///
/// Wraps Phera's internal `Machine<'a>` so generated crates outside `phera-vm`
/// can operate directly on canonical registers, fast scalar/property ops, and
/// PHP calls without touching private VM internals.
///
/// `G` is the loop's guard: `true` while a live object has a destructor, so
/// that a release may queue one. With `G == false` every destructor check
/// below is a constant `false` and compiles away.
pub struct NativeAotCtx<'a, 'b, const G: bool> {
    machine: &'b mut Machine<'a>,
    frame: Frame,
    /// `frame.base()`, read once.
    base: usize,
    /// The call-stack depth with this frame on top. Every instruction that
    /// pushes a frame either runs it to its return here or leaves compiled
    /// code, so the depth holds for the whole body.
    stack_depth: usize,
    /// How many compiled bodies run below this one on the Rust stack.
    depth: u32,
}

impl<'a, 'b, const G: bool> NativeAotCtx<'a, 'b, G> {
    #[inline(always)]
    pub(crate) fn new(machine: &'b mut Machine<'a>, frame: Frame, depth: u32) -> Self {
        let stack_depth = machine.stack.depth();
        Self {
            machine,
            frame,
            base: frame.base(),
            stack_depth,
            depth,
        }
    }

    /// The running frame's base index in the canonical register stack.
    #[inline(always)]
    pub fn base(&self) -> usize {
        self.base
    }

    /// Whether this body runs in guarded destructor mode (at least one live
    /// object in this request has a `__destruct` method).
    #[inline(always)]
    pub fn is_guarded(&self) -> bool {
        G
    }

    /// How many compiled bodies run below this one on the Rust stack.
    #[inline(always)]
    pub fn depth(&self) -> u32 {
        self.depth
    }

    /// Whether dropping a value has queued one or more objects for `__destruct`.
    #[inline(always)]
    pub fn has_doomed(&self) -> bool {
        self.machine.ids.has_doomed()
    }

    /// True when guarded mode is active and at least one destructor is due.
    #[inline(always)]
    pub fn destructors_due(&self) -> bool {
        G && self.machine.ids.has_doomed()
    }

    /// Stores `ip` on the active [`Frame`] so traces, backtraces, and handlers
    /// observe the exact bytecode position.
    #[inline(always)]
    pub fn publish_ip(&mut self, ip: u32) {
        self.machine.publish(ip as usize);
    }

    /// Publishes `ip + 1` (the standard Phera post-fetch IP convention for the
    /// instruction at `ip`) and returns `CompiledExit::Return(src)`.
    #[inline(always)]
    pub fn return_at(&mut self, ip: u32, src: Option<Reg>) -> CompiledExit {
        self.machine.publish(ip as usize + 1);
        CompiledExit::Return(src)
    }

    /// Stages a [`NativeError`] to be unwound when returning
    /// `CompiledExit::Unwind { ip }`.
    #[inline]
    pub fn stage_error(&mut self, error: NativeError) {
        self.machine.pending_error = Some(Box::new(error));
    }

    /// Current cooperative work counter within the slice.
    #[inline(always)]
    pub fn work(&self) -> usize {
        self.machine.work
    }

    /// Bumps the cooperative work counter by 1; returns `true` (and resets the
    /// counter) when [`YIELD_AFTER_STEPS`] has been reached.
    #[inline(always)]
    pub fn bump_work(&mut self) -> bool {
        self.machine.spend_work()
    }

    /// Bumps work and returns `Some(CompiledExit::Yield { ip })` if it is time
    /// to yield back to Tokio.
    #[inline(always)]
    pub fn check_yield(&mut self, ip: u32) -> Option<CompiledExit> {
        if self.machine.spend_work() {
            Some(CompiledExit::Yield { ip })
        } else {
            None
        }
    }

    // -------------------------------------------------------------------------
    // Canonical register window operations
    // -------------------------------------------------------------------------

    /// Borrows the value stored in register `reg`, or `None` if undefined.
    #[inline(always)]
    pub fn get_reg(&self, reg: Reg) -> Option<&Value> {
        self.machine
            .registers
            .slot_at(self.base + reg.index())
            .and_then(Option::as_ref)
    }

    /// Reads an integer directly from `reg`, or `None` if not a plain `Value::Int`.
    #[inline(always)]
    pub fn get_int(&self, reg: Reg) -> Option<i64> {
        match self.get_reg(reg) {
            Some(Value::Int(v)) => Some(*v),
            _ => None,
        }
    }

    /// Reads a float directly from `reg`, or `None` if not a plain `Value::Float`.
    #[inline(always)]
    pub fn get_float(&self, reg: Reg) -> Option<f64> {
        match self.get_reg(reg) {
            Some(Value::Float(v)) => Some(*v),
            _ => None,
        }
    }

    /// Reads a boolean directly from `reg`, or `None` if not a plain `Value::Bool`.
    #[inline(always)]
    pub fn get_bool(&self, reg: Reg) -> Option<bool> {
        match self.get_reg(reg) {
            Some(Value::Bool(v)) => Some(*v),
            _ => None,
        }
    }

    /// Evaluates PHP truthiness of a defined non-reference value in `reg`.
    /// Returns `None` if `reg` is undefined or holds a reference (caller should
    /// fall back via `CompiledExit::Interpret`).
    #[inline(always)]
    pub fn is_truthy(&self, reg: Reg) -> Option<bool> {
        match self.get_reg(reg) {
            Some(Value::Bool(b)) => Some(*b),
            Some(Value::Int(i)) => Some(*i != 0),
            Some(Value::Reference(_)) | None => None,
            Some(value) => Some(to_bool(value)),
        }
    }

    /// Evaluates whether `reg` holds PHP `null` (following PHP references).
    /// Returns `None` if `reg` is undefined (caller should fall back so PHP's
    /// undefined-variable warning can run).
    #[inline(always)]
    pub fn is_null(&self, reg: Reg) -> Option<bool> {
        match self.get_reg(reg) {
            Some(Value::Null) => Some(true),
            Some(Value::Int(_) | Value::Float(_) | Value::Bool(_)) => Some(false),
            Some(value) => Some(value.deref().is_null()),
            None => None,
        }
    }

    /// Writes `value` directly into register `reg` (respecting guarded drops).
    /// Returns `true` if guarded mode is active and a destructor became due.
    #[inline(always)]
    pub fn set_reg(&mut self, reg: Reg, value: Value) -> bool {
        let slots = self.machine.registers.tail_mut(self.base);
        let step = store::<G, _>(slots, reg, value);
        G && step == ScalarStep::Released && self.machine.ids.has_doomed()
    }

    /// Takes the value out of register `reg`, leaving it undefined (`None`).
    #[inline(always)]
    pub fn take_reg(&mut self, reg: Reg) -> Option<Value> {
        self.machine.registers.take_defined(self.base + reg.index())
    }

    /// Clears register `reg` to undefined (`None`), dropping any previous value.
    /// Returns `true` if guarded mode is active and a destructor became due.
    #[inline(always)]
    pub fn clear_reg(&mut self, reg: Reg) -> bool {
        let index = self.base + reg.index();
        let Some(slot) = self.machine.registers.slot_mut_at(index) else {
            return false;
        };
        if G {
            *slot = None;
            self.machine.ids.has_doomed()
        } else {
            write_slot(slot, None);
            false
        }
    }

    /// Stores a PHP integer into `dst` (fast in-place path when `dst` already
    /// holds an `Int`). Returns `true` if a destructor became due in guarded mode.
    #[inline(always)]
    pub fn load_int(&mut self, dst: Reg, value: i64) -> bool {
        let index = self.base + dst.index();
        match self.machine.registers.slot_mut_at(index) {
            Some(Some(Value::Int(target))) => *target = value,
            // A temporary written for the first time in this frame: nothing
            // to release.
            Some(slot @ None) => *slot = Some(Value::Int(value)),
            _ => return self.load_int_cold(dst, value),
        }
        false
    }

    #[cold]
    #[inline(never)]
    fn load_int_cold(&mut self, dst: Reg, value: i64) -> bool {
        let slots = self.machine.registers.tail_mut(self.base);
        let step = store_integer::<G, _>(slots, dst, value);
        G && step == ScalarStep::Released && self.machine.ids.has_doomed()
    }

    /// Stores a PHP boolean into `dst`. Returns `true` if a destructor became due.
    #[inline(always)]
    pub fn load_bool(&mut self, dst: Reg, value: bool) -> bool {
        let index = self.base + dst.index();
        if let Some(Some(Value::Bool(target))) = self.machine.registers.slot_mut_at(index) {
            *target = value;
            return false;
        }
        self.set_reg(dst, Value::Bool(value))
    }

    /// Stores PHP `null` into `dst`. Returns `true` if a destructor became due.
    #[inline(always)]
    pub fn load_null(&mut self, dst: Reg) -> bool {
        self.set_reg(dst, Value::Null)
    }

    /// Stores a PHP float into `dst`. Returns `true` if a destructor became due.
    #[inline(always)]
    pub fn load_float(&mut self, dst: Reg, value: f64) -> bool {
        self.set_reg(dst, Value::Float(value))
    }

    /// Loads unit constant `constant` into `dst`.
    #[inline]
    pub fn load_const(&mut self, dst: Reg, constant: ConstId) -> StepOutcome {
        let position = self.position(0);
        let step = self.machine.aot_load_constant(position, dst, constant);
        self.outcome(step)
    }

    /// Assigns unit constant `constant` into `local` (falls back if `local` is a reference).
    #[inline]
    pub fn assign_const(&mut self, local: Reg, constant: ConstId) -> StepOutcome {
        let Some(literal) = self
            .machine
            .code
            .cache(self.frame.function)
            .constants
            .get(constant.index())
        else {
            return StepOutcome::Fallback;
        };
        let slots = self.machine.registers.tail_mut(self.base);
        let step = assign_literal::<G, _>(slots, local, literal);
        self.finish_scalar_step(step)
    }

    /// Copies register `src` into `dst` (PHP `Move` semantics).
    #[inline(always)]
    pub fn move_reg(&mut self, dst: Reg, src: Reg) -> StepOutcome {
        if let Some(v) = self.get_int(src) {
            return self.int_outcome(dst, v);
        }
        self.run_scalar_inst_cold(Instruction::Move { dst, src })
    }

    /// Assigns `src` into local `local` (PHP `Assign` semantics; falls back if
    /// `local` currently holds a PHP reference).
    #[inline(always)]
    pub fn assign_reg(&mut self, local: Reg, src: Reg) -> StepOutcome {
        if let Some(v) = self.get_int(src)
            && !matches!(self.get_reg(local), Some(Value::Reference(_)))
        {
            return self.int_outcome(local, v);
        }
        self.run_scalar_inst_cold(Instruction::Assign { local, src })
    }

    /// Moves temporary `src` into `local` and empties `src` (PHP `AssignTake`).
    #[inline(always)]
    pub fn assign_take(&mut self, local: Reg, src: Reg) -> StepOutcome {
        if let Some(v) = self.get_int(src)
            && !matches!(self.get_reg(local), Some(Value::Reference(_)))
        {
            if let Some(slot) = self.machine.registers.slot_mut_at(self.base + src.index()) {
                *slot = None;
            }
            return self.int_outcome(local, v);
        }
        self.run_scalar_inst_cold(Instruction::AssignTake { local, src })
    }

    /// Unsets local variable `local` on the plain scalar fast path.
    #[inline]
    pub fn unset_local(&mut self, local: Reg) -> StepOutcome {
        self.run_scalar_inst_cold(Instruction::UnsetLocal { local })
    }

    /// Loads `$this` into `dst` (falls back if not in a method/bound closure).
    #[inline]
    pub fn fetch_this(&mut self, dst: Reg) -> StepOutcome {
        let position = self.position(0);
        let step = self.machine.fetch_this(position, dst);
        self.outcome(step)
    }

    /// Loads `$this`, or null outside an object context, into `dst`
    /// (`ThisOrNull`; the general path writes the null).
    #[inline]
    pub fn this_or_null(&mut self, dst: Reg) -> StepOutcome {
        self.fetch_this(dst)
    }

    #[inline(always)]
    fn int_outcome(&mut self, dst: Reg, value: i64) -> StepOutcome {
        if self.load_int(dst, value) {
            StepOutcome::Destructors
        } else {
            StepOutcome::Done
        }
    }

    // -------------------------------------------------------------------------
    // Scalar binary / unary / compare / inc-dec operations
    // -------------------------------------------------------------------------

    #[cold]
    #[inline(never)]
    fn run_scalar_inst_cold(&mut self, instruction: Instruction) -> StepOutcome {
        let slots = self.machine.registers.tail_mut(self.base);
        let mut dummy_ip = 0;
        let step = scalar_step::<G, _>(&instruction, slots, &mut dummy_ip);
        self.finish_scalar_step(step)
    }

    #[cold]
    #[inline(never)]
    fn run_scalar_or_value_inst_cold(&mut self, instruction: Instruction) -> StepOutcome {
        let slots = self.machine.registers.tail_mut(self.base);
        let mut dummy_ip = 0;
        let step = match scalar_step::<G, _>(&instruction, slots, &mut dummy_ip) {
            ScalarStep::Fallback => value_step::<G>(&instruction, slots, &mut dummy_ip),
            other => other,
        };
        self.finish_scalar_step(step)
    }

    #[inline(always)]
    fn finish_scalar_step(&self, step: ScalarStep) -> StepOutcome {
        match step {
            ScalarStep::Complete => StepOutcome::Done,
            ScalarStep::Released => {
                if G && self.machine.ids.has_doomed() {
                    StepOutcome::Destructors
                } else {
                    StepOutcome::Done
                }
            }
            ScalarStep::Fallback => StepOutcome::Fallback,
        }
    }

    /// Executes `dst = lhs <op> rhs` via inline integer fast path and cold
    /// scalar/value fallback.
    #[inline(always)]
    pub fn binary_op(&mut self, op: BinaryOp, dst: Reg, lhs: Reg, rhs: Reg) -> StepOutcome {
        if let (Some(l), Some(r)) = (self.get_int(lhs), self.get_int(rhs)) {
            if let Some(v) = int_arithmetic(op, l, r) {
                return self.int_outcome(dst, v);
            }
            if let Some(b) = int_comparison(op, l, r) {
                return if self.load_bool(dst, b) {
                    StepOutcome::Destructors
                } else {
                    StepOutcome::Done
                };
            }
        }
        self.run_scalar_or_value_inst_cold(Instruction::Binary { op, dst, lhs, rhs })
    }

    /// Executes `dst = lhs <op> rhs` with an `i32` immediate right operand.
    #[inline(always)]
    pub fn binary_int(&mut self, op: BinaryOp, dst: Reg, lhs: Reg, rhs: i32) -> StepOutcome {
        if let Some(l) = self.get_int(lhs) {
            let r = i64::from(rhs);
            if let Some(v) = int_arithmetic(op, l, r) {
                return self.int_outcome(dst, v);
            }
            if let Some(b) = int_comparison(op, l, r) {
                return if self.load_bool(dst, b) {
                    StepOutcome::Destructors
                } else {
                    StepOutcome::Done
                };
            }
        }
        self.run_scalar_or_value_inst_cold(Instruction::BinaryInt { op, dst, lhs, rhs })
    }

    /// Executes `local <op>= src` via inline integer fast path and cold fallback.
    #[inline(always)]
    pub fn assign_op(&mut self, op: BinaryOp, local: Reg, src: Reg) -> StepOutcome {
        if let Some(r) = self.get_int(src)
            && let Some(Some(Value::Int(l))) = self
                .machine
                .registers
                .slot_mut_at(self.base + local.index())
            && let Some(v) = int_arithmetic(op, *l, r)
        {
            *l = v;
            return StepOutcome::Done;
        }
        self.run_scalar_or_value_inst_cold(Instruction::AssignOp { op, local, src })
    }

    /// Executes `local <op>= src` consuming dead temporary `src` (`AssignOpTake`).
    #[inline(always)]
    pub fn assign_op_take(&mut self, op: BinaryOp, local: Reg, src: Reg) -> StepOutcome {
        if let Some(r) = self.get_int(src)
            && let Some(Some(Value::Int(l))) = self
                .machine
                .registers
                .slot_mut_at(self.base + local.index())
            && let Some(v) = int_arithmetic(op, *l, r)
        {
            *l = v;
            return StepOutcome::Done;
        }
        self.run_scalar_or_value_inst_cold(Instruction::AssignOpTake { op, local, src })
    }

    /// Executes `dst = <op> src` via Phera's fast scalar & value helpers.
    #[inline]
    pub fn unary_op(&mut self, op: UnaryOp, dst: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_or_value_inst_cold(Instruction::Unary { op, dst, src })
    }

    /// Executes `(type) src` into `dst` via Phera's fast scalar & value helpers.
    #[inline]
    pub fn cast(&mut self, to: CastKind, dst: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_or_value_inst_cold(Instruction::Cast { to, dst, src })
    }

    /// Executes PHP pre/post increment or decrement on `local`, storing the
    /// expression result into `dst`.
    #[inline(always)]
    pub fn inc_dec_local(&mut self, mode: IncDec, dst: Reg, local: Reg) -> StepOutcome {
        let local_idx = self.base + local.index();
        if let Some(Some(Value::Int(cur))) = self.machine.registers.slot_mut_at(local_idx) {
            let old = *cur;
            let step = match mode {
                IncDec::PreIncrement | IncDec::PostIncrement => 1,
                IncDec::PreDecrement | IncDec::PostDecrement => -1,
            };
            if let Some(new) = old.checked_add(step) {
                let result = match mode {
                    IncDec::PostIncrement | IncDec::PostDecrement => old,
                    IncDec::PreIncrement | IncDec::PreDecrement => new,
                };
                *cur = new;
                return self.int_outcome(dst, result);
            }
        }
        self.run_scalar_inst_cold(Instruction::IncDecLocal { mode, dst, local })
    }

    /// Executes fused dead-result `IncLocalJump`: adds `delta` to integer
    /// `local` in place, returning `true` on success or `false` to fall back.
    #[inline(always)]
    pub fn inc_local(&mut self, local: Reg, delta: i8) -> bool {
        let idx = self.base + local.index();
        if let Some(Some(Value::Int(cur))) = self.machine.registers.slot_mut_at(idx)
            && let Some(next) = cur.checked_add(i64::from(delta))
        {
            *cur = next;
            return true;
        }
        false
    }

    /// Evaluates comparison `lhs <op> rhs` directly to `Some(bool)` on the fast
    /// path, or `None` when general PHP coercion/handlers are needed.
    #[inline]
    pub fn compare(&self, op: BinaryOp, lhs: Reg, rhs: Reg) -> Option<bool> {
        let left = self.get_reg(lhs)?;
        let right = self.get_reg(rhs)?;
        if let (Value::Int(l), Value::Int(r)) = (left, right)
            && let Some(b) = int_comparison(op, *l, *r)
        {
            return Some(b);
        }
        fast_binary(op, left, right).map(|v| to_bool(&v))
    }

    /// Evaluates comparison `lhs <op> rhs` (with `i32` immediate) directly to
    /// `Some(bool)` on the fast path, or `None` to fall back.
    #[inline]
    pub fn compare_int(&self, op: BinaryOp, lhs: Reg, rhs: i32) -> Option<bool> {
        let left = self.get_reg(lhs)?;
        let right = i64::from(rhs);
        if let Value::Int(l) = left
            && let Some(b) = int_comparison(op, *l, right)
        {
            return Some(b);
        }
        fast_binary(op, left, &Value::Int(right)).map(|v| to_bool(&v))
    }

    /// Evaluates `lhs <op> rhs` for fused compare-and-branch instructions,
    /// covering integers inline plus strings, floats, identity, and plain value
    /// comparisons via `value_step` before falling back.
    #[inline(always)]
    pub fn compare_branch(&mut self, op: BinaryOp, lhs: Reg, rhs: Reg) -> Option<bool> {
        if let (Some(l), Some(r)) = (self.get_int(lhs), self.get_int(rhs))
            && let Some(b) = int_comparison(op, l, r)
        {
            return Some(b);
        }
        self.compare_branch_cold(Instruction::BinaryBranchIf {
            op,
            lhs,
            rhs,
            target: Target(1),
        })
    }

    /// Evaluates `lhs <op> rhs` (immediate `i32`) for fused compare-and-branch
    /// instructions, covering integers inline plus float/string/value cases.
    #[inline(always)]
    pub fn compare_int_branch(&mut self, op: BinaryOp, lhs: Reg, rhs: i32) -> Option<bool> {
        if let Some(l) = self.get_int(lhs)
            && let Some(b) = int_comparison(op, l, i64::from(rhs))
        {
            return Some(b);
        }
        self.compare_branch_cold(Instruction::BinaryIntBranchIf {
            op,
            lhs,
            rhs,
            target: Target(1),
        })
    }

    #[cold]
    #[inline(never)]
    fn compare_branch_cold(&mut self, instruction: Instruction) -> Option<bool> {
        let slots = self.machine.registers.tail_mut(self.base);
        let mut jumped = 0usize;
        let step = match scalar_step::<false, _>(&instruction, slots, &mut jumped) {
            ScalarStep::Fallback => value_step::<false>(&instruction, slots, &mut jumped),
            other => other,
        };
        match step {
            ScalarStep::Fallback => None,
            _ => Some(jumped == 1),
        }
    }

    // -------------------------------------------------------------------------
    // Arrays and unary built-ins
    // -------------------------------------------------------------------------

    /// Allocates a new PHP array with `capacity` in `dst`.
    #[inline]
    pub fn new_array(&mut self, dst: Reg, capacity: u16) -> StepOutcome {
        self.run_scalar_or_value_inst_cold(Instruction::NewArray { dst, capacity })
    }

    /// Appends `src` to array literal register `array` (`ArrayPush`).
    #[inline]
    pub fn array_push(&mut self, array: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_or_value_inst_cold(Instruction::ArrayPush { array, src })
    }

    /// Inserts `array[key] = src` during array literal construction (`ArraySet`).
    #[inline]
    pub fn array_set(&mut self, array: Reg, key: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_or_value_inst_cold(Instruction::ArraySet { array, key, src })
    }

    /// Appends `src` to local array variable `local` (`AppendLocal`).
    #[inline]
    pub fn append_local(&mut self, local: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_inst_cold(Instruction::AppendLocal { local, src })
    }

    /// Tests `array_key_exists(key, array)` into `dst`.
    #[inline]
    pub fn array_key_exists(&mut self, dst: Reg, key: Reg, array: Reg) -> StepOutcome {
        self.run_scalar_or_value_inst_cold(Instruction::ArrayKeyExists { dst, key, array })
    }

    /// Runs a unary built-in (`strlen`, `count`, `is_null`, etc.) on `src`.
    #[inline]
    pub fn builtin_unary(&mut self, op: BuiltinUnary, dst: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_inst_cold(Instruction::BuiltinUnary { op, dst, src })
    }

    /// Runs a namespaced unary built-in (behind a `GuardBuiltin`) on `src`.
    #[inline]
    pub fn namespaced_builtin(&mut self, op: BuiltinUnary, dst: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_inst_cold(Instruction::NamespacedBuiltin { op, dst, src })
    }

    /// Reads an array/string element `$base[$index]` (`FetchIndex`) with fast
    /// integer-index, string-key, and native-dimension paths.
    #[inline]
    pub fn fetch_index_at(
        &mut self,
        ip: u32,
        dst: Reg,
        base: Reg,
        index: Reg,
        path: PathId,
        mode: FetchMode,
    ) -> Result<(), CompiledExit> {
        let slots = self.machine.registers.tail_mut(self.base);
        let step = array_index_step::<G, _>(dst, base, index, mode, slots);
        match self.finish_scalar_step(step) {
            StepOutcome::Done => Ok(()),
            StepOutcome::Destructors => Err(CompiledExit::Destructors { ip: ip + 1 }),
            StepOutcome::Fallback => {
                let step = self
                    .machine
                    .aot_fetch_index::<G>(self.position(ip), (dst, base, index, path, mode));
                self.finish_plain(ip, step)
            }
        }
    }

    // -------------------------------------------------------------------------
    // Declared object property operations via cached PropSites
    // -------------------------------------------------------------------------

    /// Reads an object property via `Machine`'s cached `PropSite` table.
    #[inline]
    pub fn fetch_prop(
        &mut self,
        dst: Reg,
        object: Reg,
        path: PathId,
        mode: FetchMode,
        is_this: bool,
    ) -> StepOutcome {
        let position = self.position(self.frame.ip() as u32);
        let step = self
            .machine
            .fetch_prop_fast::<G>(position, dst, object, path, mode, is_this);
        self.prop_outcome(step)
    }

    /// Reads an object property at bytecode offset `ip` via cached `PropSite`,
    /// preserving exact `ip + 1` resume semantics for magic `__get` dispatch.
    #[inline]
    pub fn fetch_prop_at(
        &mut self,
        ip: u32,
        dst: Reg,
        object: Reg,
        path: PathId,
        mode: FetchMode,
        is_this: bool,
    ) -> Result<(), CompiledExit> {
        let step =
            self.machine
                .fetch_prop_fast::<G>(self.position(ip), dst, object, path, mode, is_this);
        self.finish_plain(ip, step)
    }

    /// Writes an object property via `Machine`'s cached `PropSite` table.
    #[inline]
    pub fn assign_prop(
        &mut self,
        object: Reg,
        src: Reg,
        path: PathId,
        is_this: bool,
    ) -> StepOutcome {
        let position = self.position(self.frame.ip() as u32);
        let step = self
            .machine
            .assign_prop_fast::<G>(position, object, src, path, is_this);
        self.prop_outcome(step)
    }

    /// Writes an object property at bytecode offset `ip` via cached `PropSite`.
    #[inline]
    pub fn assign_prop_at(
        &mut self,
        ip: u32,
        object: Reg,
        src: Reg,
        path: PathId,
        is_this: bool,
    ) -> Result<(), CompiledExit> {
        let step =
            self.machine
                .assign_prop_fast::<G>(self.position(ip), object, src, path, is_this);
        self.finish_plain(ip, step)
    }

    /// Pre/post-increments or decrements an object property via cached `PropSite`.
    #[inline]
    pub fn inc_dec_prop(
        &mut self,
        mode: IncDec,
        dst: Reg,
        object: Reg,
        path: PathId,
        is_this: bool,
    ) -> StepOutcome {
        let position = self.position(self.frame.ip() as u32);
        let step = self
            .machine
            .inc_dec_prop_fast::<G>(position, mode, dst, object, path, is_this);
        self.prop_outcome(step)
    }

    /// Pre/post-increments or decrements an object property at `ip` via cached `PropSite`.
    #[inline]
    pub fn inc_dec_prop_at(
        &mut self,
        ip: u32,
        mode: IncDec,
        dst: Reg,
        object: Reg,
        path: PathId,
        is_this: bool,
    ) -> Result<(), CompiledExit> {
        let step = self.machine.inc_dec_prop_fast::<G>(
            self.position(ip),
            mode,
            dst,
            object,
            path,
            is_this,
        );
        self.finish_plain(ip, step)
    }

    #[inline(always)]
    fn prop_outcome(&self, step: Step) -> StepOutcome {
        match step {
            Step::Done(_) => self.done_outcome(),
            _ => StepOutcome::Fallback,
        }
    }

    // -------------------------------------------------------------------------
    // Paths: properties, local array elements and static properties
    // -------------------------------------------------------------------------

    /// `Fetch` of a path (`$this->items[$key]`, `$row['id'] ?? null`,
    /// `self::$cache`).
    #[inline]
    pub fn fetch_path(
        &mut self,
        ip: u32,
        dst: Reg,
        path: PathId,
        mode: FetchMode,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_fetch_path::<G>(self.position(ip), (dst, path, mode));
        self.finish_plain(ip, step)
    }

    /// `AssignPath`: `$this->items[$key] = $src`, `$list[] = $src`.
    #[inline]
    pub fn assign_path(&mut self, ip: u32, path: PathId, src: Reg) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_assign_path::<G>(self.position(ip), path, src);
        self.finish_plain(ip, step)
    }

    /// `AssignPathFromLocal`: an assignment through a path whose result is used.
    #[inline]
    pub fn assign_path_from_local(
        &mut self,
        ip: u32,
        path: PathId,
        src: Reg,
        dst: Reg,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_assign_path_from_local::<G>(self.position(ip), (path, src, dst));
        self.finish_plain(ip, step)
    }

    /// `AssignOpPath`: `$this->total += $src`.
    #[inline]
    pub fn assign_op_path(
        &mut self,
        ip: u32,
        op: BinaryOp,
        dst: Reg,
        path: PathId,
        src: Reg,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_assign_op_path::<G>(self.position(ip), (op, dst, path, src));
        self.finish_plain(ip, step)
    }

    /// `IncDecPath`: `$this->count++`, `--$list[$key]`.
    #[inline]
    pub fn inc_dec_path(
        &mut self,
        ip: u32,
        mode: IncDec,
        dst: Reg,
        path: PathId,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_inc_dec_path::<G>(self.position(ip), (mode, dst, path));
        self.finish_plain(ip, step)
    }

    /// `UnsetPath`: `unset($this->items[$key])`.
    #[inline]
    pub fn unset_path(&mut self, ip: u32, path: PathId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_unset_path::<G>(self.position(ip), path);
        self.finish_plain(ip, step)
    }

    // -------------------------------------------------------------------------
    // Objects, classes, constants, type checks
    // -------------------------------------------------------------------------

    /// `New`: allocates the object and prepares its constructor call. The
    /// VM may skip the following `Call` (`ip + 2`) when there is no
    /// constructor, so this answers where to continue.
    #[inline]
    pub fn new_object(&mut self, ip: u32, class: SymbolId) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_new_object::<G>(self.position(ip), class);
        self.finish_at(ip, step)
    }

    /// `Clone` without `with`.
    #[inline]
    pub fn clone_object(&mut self, ip: u32, dst: Reg, src: Reg) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_clone_object::<G>(self.position(ip), dst, src);
        self.finish_plain(ip, step)
    }

    /// `CheckType` of a parameter.
    #[inline]
    pub fn check_type(&mut self, ip: u32, local: Reg, ty: TypeId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_check_type(self.position(ip), local, ty);
        self.finish_plain(ip, step)
    }

    /// `FetchClassName`: `Foo::class`, `static::class`.
    #[inline]
    pub fn fetch_class_name(
        &mut self,
        ip: u32,
        dst: Reg,
        class: SymbolId,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_fetch_class_name::<G>(self.position(ip), dst, class);
        self.finish_plain(ip, step)
    }

    /// `FetchClassConstant` of a class in a register.
    #[inline]
    pub fn fetch_class_constant(
        &mut self,
        ip: u32,
        dst: Reg,
        class: Reg,
        name: NameId,
    ) -> Result<(), CompiledExit> {
        let step =
            self.machine
                .aot_fetch_class_constant::<G>(self.position(ip), dst, (class, name));
        self.finish_plain(ip, step)
    }

    /// `FetchNamedClassConstant`: `Foo::BAR`.
    #[inline]
    pub fn fetch_named_class_constant(
        &mut self,
        ip: u32,
        dst: Reg,
        class: SymbolId,
        name: NameId,
    ) -> Result<(), CompiledExit> {
        let step =
            self.machine
                .aot_fetch_named_class_constant::<G>(self.position(ip), dst, (class, name));
        self.finish_plain(ip, step)
    }

    /// `FetchConstant` of a global constant this site read before.
    #[inline]
    pub fn fetch_constant(
        &mut self,
        ip: u32,
        dst: Reg,
        constant: SymbolId,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_fetch_constant::<G>(self.position(ip), dst, constant);
        self.finish_plain(ip, step)
    }

    /// `InstanceOf` into a register.
    #[inline]
    pub fn instance_of(
        &mut self,
        ip: u32,
        dst: Reg,
        src: Reg,
        class: SymbolId,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_instance_of::<G>(self.position(ip), (dst, src, class));
        self.finish_plain(ip, step)
    }

    /// `InstanceOfBranch` (`jump_if == false`) or `InstanceOfBranchIf`
    /// (`jump_if == true`): answers `target` or `ip + 1`.
    #[inline]
    pub fn instance_of_branch(
        &mut self,
        ip: u32,
        src: Reg,
        class: SymbolId,
        target: Target,
        jump_if: bool,
    ) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_instance_of_branch::<G>(
            self.position(ip),
            (src, class, target),
            jump_if,
        );
        self.finish_at(ip, step)
    }

    /// `InLiteralArray`: `in_array($x, [...])` against a literal of the file.
    #[inline]
    pub fn in_literal_array(
        &mut self,
        ip: u32,
        dst: Reg,
        needle: Reg,
        haystack: ConstId,
        strict: bool,
    ) -> Result<(), CompiledExit> {
        let step = self.machine.aot_in_literal_array::<G>(
            self.position(ip),
            dst,
            (needle, haystack, strict),
        );
        self.finish_plain(ip, step)
    }

    /// `GuardBuiltin`: answers `ip + 1` (the inlined built-in) or `call`
    /// (the general call sequence).
    #[inline]
    pub fn guard_builtin(&mut self, ip: u32) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_guard_builtin(self.position(ip));
        self.finish_at(ip, step)
    }

    /// `FinallyCall`: enters the `finally` body at `target` (the answer),
    /// remembering to continue at `ip + 1`.
    #[inline]
    pub fn finally_call(
        &mut self,
        ip: u32,
        state: Reg,
        target: Target,
        reason: FinallyEntry,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_finally_call(self.position(ip), (state, target, reason));
        self.finish_at(ip, step)
    }

    /// `FinallyReturn`: the position after the `FinallyCall` that entered
    /// this `finally` body. A pending return or exception is left to the
    /// interpreter.
    #[inline]
    pub fn finally_return(&mut self, ip: u32, state: Reg) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_finally_return(self.position(ip), state);
        self.finish_at(ip, step)
    }

    /// `FinallyDiscard`: forgets the continuation of a `finally` body that
    /// a jump leaves.
    #[inline]
    pub fn finally_discard(&mut self, ip: u32, state: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_finally_discard(self.position(ip), state);
        self.finish_plain(ip, step)
    }

    /// `ReceiveDefault`: answers `passed` when the argument was passed,
    /// otherwise `ip + 1` (the default's code).
    #[inline]
    pub fn receive_default(
        &mut self,
        ip: u32,
        param: Reg,
        passed: Target,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_receive_default(self.position(ip), param, passed);
        self.finish_at(ip, step)
    }

    // -------------------------------------------------------------------------
    // `foreach` over arrays
    // -------------------------------------------------------------------------

    /// `IterStart` over an array.
    #[inline]
    pub fn iter_start(&mut self, ip: u32, iter: IterId, src: Reg) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_iter_start::<G>(self.position(ip), iter, src);
        self.finish_plain(ip, step)
    }

    /// `IterNext`: answers `ip + 1` (the body) or `end`.
    #[inline]
    pub fn iter_next(
        &mut self,
        ip: u32,
        iter: IterId,
        value: Reg,
        end: Target,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_iter_next(self.position(ip), (iter, value, end));
        self.finish_at(ip, step)
    }

    /// `IterNextKeyed`: answers `ip + 1` (the body) or `end`.
    #[inline]
    pub fn iter_next_keyed(
        &mut self,
        ip: u32,
        iter: IterId,
        key: Reg,
        value: Reg,
        end: Target,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_iter_next_keyed::<G>(self.position(ip), (iter, key, value, end));
        self.finish_at(ip, step)
    }

    /// `IterEnd` over an array snapshot.
    #[inline]
    pub fn iter_end(&mut self, ip: u32, iter: IterId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_iter_end::<G>(self.position(ip), iter);
        self.finish_plain(ip, step)
    }

    // -------------------------------------------------------------------------
    // Calls: preparing, sending arguments, entering PHP and native functions
    // -------------------------------------------------------------------------

    /// `InitMethodCall`: answers `ip + 1`, or `ip + 2` when the VM finished
    /// the call (`Call` skipped).
    #[inline]
    pub fn init_method_call(
        &mut self,
        ip: u32,
        receiver: Reg,
        method: NameId,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_init_method_call::<G>(self.position(ip), receiver, method);
        self.finish_at(ip, step)
    }

    /// `InitCall` of a function by name.
    #[inline]
    pub fn init_call(&mut self, ip: u32, function: SymbolId) -> Result<u32, CompiledExit> {
        let step = self.machine.aot_init_call(self.position(ip), function);
        self.finish_at(ip, step)
    }

    /// `InitStaticCall`: `Foo::bar(...)`, `parent::bar(...)`.
    #[inline]
    pub fn init_static_call(
        &mut self,
        ip: u32,
        class: SymbolId,
        method: SymbolId,
        binding: ClassBinding,
    ) -> Result<u32, CompiledExit> {
        let step =
            self.machine
                .aot_init_static_call::<G>(self.position(ip), (class, method), binding);
        self.finish_at(ip, step)
    }

    /// `InitDynamicCall`: `$callback(...)`.
    #[inline]
    pub fn init_dynamic_call(&mut self, ip: u32, callee: Reg) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_init_dynamic_call(self.position(ip), callee);
        self.finish_at(ip, step)
    }

    /// `StaticCall` with class and method in registers.
    #[inline]
    pub fn static_call(
        &mut self,
        ip: u32,
        class: Reg,
        method: Reg,
        binding: ClassBinding,
    ) -> Result<u32, CompiledExit> {
        let step = self
            .machine
            .aot_static_call::<G>(self.position(ip), (class, method), binding);
        self.finish_at(ip, step)
    }

    /// `SendValue` into the prepared call.
    #[inline]
    pub fn send_value(&mut self, ip: u32, src: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_value(self.position(ip), src);
        self.finish_plain(ip, step)
    }

    /// `SendTake`: moves a temporary into the prepared call.
    #[inline]
    pub fn send_take(&mut self, ip: u32, src: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_take(self.position(ip), src);
        self.finish_plain(ip, step)
    }

    /// `SendLocal`: a local by value, or by reference where the parameter is.
    #[inline]
    pub fn send_local(&mut self, ip: u32, local: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_local(self.position(ip), local);
        self.finish_plain(ip, step)
    }

    /// `SendConst`: a literal of the file.
    #[inline]
    pub fn send_const(&mut self, ip: u32, constant: ConstId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_const(self.position(ip), constant);
        self.finish_plain(ip, step)
    }

    /// `SendPath`: `f($this->items)`.
    #[inline]
    pub fn send_path(&mut self, ip: u32, path: PathId) -> Result<(), CompiledExit> {
        let step = self.machine.aot_send_path(self.position(ip), path);
        self.finish_plain(ip, step)
    }

    /// `Call` of the prepared call: a PHP callee with a compiled body runs
    /// right here on the Rust stack (see [`Self::call_direct`]).
    #[inline]
    pub fn call_prepared(&mut self, ip: u32, dst: Reg) -> Result<(), CompiledExit> {
        let step = self.machine.aot_call_prepared(self.position(ip), dst);
        self.finish_plain(ip, step)
    }

    /// `CallNativeDirect`: a built-in function called without a prepared call.
    #[inline]
    pub fn call_native_direct(
        &mut self,
        ip: u32,
        function: SymbolId,
        args: Reg,
        count: u16,
        dst: Reg,
        result: CallResult,
    ) -> Result<(), CompiledExit> {
        let step = self
            .machine
            .aot_call_native_direct::<G>(self.position(ip), (function, args, count, dst, result));
        self.finish_plain(ip, step)
    }

    /// Dispatches a same-unit direct PHP function call at bytecode offset `ip`.
    ///
    /// When the callee has a compiled body, it runs right here on the Rust
    /// stack (up to [`MAX_AOT_DEPTH`] nested bodies) and returns into this
    /// frame without going back to `Machine::run`.
    ///
    /// - Returns `None` when the call completed and execution continues at
    ///   `ip + 1`.
    /// - Returns `Some(CompiledExit::Call)` when a callee [`Frame`] is left on
    ///   top of `CallStack` for `Machine::run` (with the caller's `ip + 1`
    ///   already published).
    /// - Returns `Some(CompiledExit::Yield { .. })`, `Destructors`,
    ///   `Interpret { .. }`, `Unwind { .. }` or `Return(..)` when the runtime
    ///   needs to yield, run destructors, or handle the slow path, for this
    ///   frame or for the callee frame left on top.
    #[inline]
    pub fn call_direct(
        &mut self,
        ip: u32,
        function: FunctionId,
        args: Reg,
        count: u16,
        by_copy: bool,
        dst: Reg,
    ) -> Option<CompiledExit> {
        let unit_first = self.machine.code.facts(self.frame.function).unit_first;
        let mut work = self.machine.work;
        let step = self.machine.enter_direct::<G>(
            self.position(ip),
            unit_first,
            function,
            (args, count, by_copy),
            dst,
            &mut work,
        );
        self.machine.work = work;
        self.finish_plain(ip, step).err()
    }

    /// [`Self::call_direct`] of a function of the same file whose generated
    /// body is `callee`: the body is called directly, not through the code
    /// table, so the optimizer may inline it here.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn call_direct_compiled(
        &mut self,
        ip: u32,
        function: FunctionId,
        args: Reg,
        count: u16,
        by_copy: bool,
        dst: Reg,
        callee: CompiledBody<G>,
    ) -> Option<CompiledExit> {
        let unit_first = self.machine.code.facts(self.frame.function).unit_first;
        let mut work = self.machine.work;
        let step = self.machine.enter_direct::<G>(
            self.position(ip),
            unit_first,
            function,
            (args, count, by_copy),
            dst,
            &mut work,
        );
        self.machine.work = work;
        let next = match step {
            Step::Switched(next)
                if self.machine.stack.depth() == self.stack_depth + 1
                    && self.runs_in_place(next) =>
            {
                self.call_known(callee, next)
            }
            other => self.finish_at(ip, other),
        };
        match next {
            Ok(next) if next == ip + 1 => None,
            Ok(next) => Some(self.resume_at(next)),
            Err(exit) => Some(exit),
        }
    }

    /// Dispatches a compiled `CallMethod` site at bytecode offset `ip`.
    ///
    /// Follows the same return convention as [`Self::call_direct`], for
    /// sites whose inline hit continues at `ip + 1`.
    #[inline]
    pub fn call_method(&mut self, ip: u32, site: MethodSiteId, dst: Reg) -> Option<CompiledExit> {
        self.call_method_at(ip, site, dst)
            .and_then(|next| {
                if next == ip + 1 {
                    Ok(())
                } else {
                    Err(self.resume_at(next))
                }
            })
            .err()
    }

    /// Dispatches a compiled `CallMethod` site at `ip`, returning `Ok(next_ip)`
    /// (`site.after` on inline hit, or `ip + 1` to run the fallback call
    /// sequence) or `Err(CompiledExit)` (`Call`, `Yield`, `Destructors`, or
    /// `Interpret`).
    #[inline]
    pub fn call_method_at(
        &mut self,
        ip: u32,
        site: MethodSiteId,
        dst: Reg,
    ) -> Result<u32, CompiledExit> {
        let mut work = self.machine.work;
        let step = self
            .machine
            .call_method::<G>(self.position(ip), site, dst, &mut work);
        self.machine.work = work;
        self.finish_at(ip, step)
    }

    /// Executes any VM instruction at `ip` through `Machine::step`, with exact
    /// fallback to `CompiledExit::Interpret { ip }`. Generated code calls the
    /// direct helpers above instead; this stays for hand-written bodies and
    /// instructions without a helper.
    #[inline]
    pub fn vm_step(&mut self, ip: u32, instruction: Instruction) -> Result<u32, CompiledExit> {
        let mut work = self.machine.work;
        let step = self
            .machine
            .step::<G>(&instruction, self.position(ip), &mut work);
        self.machine.work = work;
        self.finish_at(ip, step)
    }

    // -------------------------------------------------------------------------
    // Finishing a VM step: continue, leave, or run a callee in place
    // -------------------------------------------------------------------------

    /// The VM position of the instruction at `ip`: this frame, and the
    /// instruction after it (the loop's convention).
    #[inline(always)]
    fn position(&self, ip: u32) -> Position {
        Position {
            frame: self.frame,
            ip: ip as usize + 1,
        }
    }

    #[inline(always)]
    fn done_outcome(&self) -> StepOutcome {
        if G && self.machine.ids.has_doomed() {
            StepOutcome::Destructors
        } else {
            StepOutcome::Done
        }
    }

    #[inline(always)]
    fn outcome(&self, step: Step) -> StepOutcome {
        match step {
            Step::Done(_) => self.done_outcome(),
            _ => StepOutcome::Fallback,
        }
    }

    /// The instruction position stored on the frame on top of the stack.
    #[inline]
    fn top_ip(&self) -> u32 {
        self.machine.stack.current().map_or(0, |f| f.ip() as u32)
    }

    /// Continues the frame on top of the stack at `ip` through
    /// `Machine::run` (an unusual continuation compiled code does not
    /// follow itself).
    #[cold]
    #[inline(never)]
    fn resume_at(&mut self, ip: u32) -> CompiledExit {
        self.machine.publish(ip as usize);
        CompiledExit::Call
    }

    /// The exit that continues this frame at `ip` (an instruction position
    /// generated code did not expect a step to answer): `Machine::run`
    /// enters the body again there.
    #[cold]
    #[inline(never)]
    pub fn resume_exit(&mut self, ip: u32) -> CompiledExit {
        self.resume_at(ip)
    }

    /// Where compiled code continues after the VM step at `ip` answered
    /// `step`: the next instruction (`Ok`), or an exit.
    #[inline(always)]
    fn finish_at(&mut self, ip: u32, step: Step) -> Result<u32, CompiledExit> {
        match step {
            Step::Done(next_ip) => {
                if G && self.machine.ids.has_doomed() {
                    Err(CompiledExit::Destructors { ip: next_ip as u32 })
                } else {
                    Ok(next_ip as u32)
                }
            }
            Step::Switched(next) => self.switched(next),
            Step::Yield => Err(CompiledExit::Yield { ip: self.top_ip() }),
            Step::Slow => Err(CompiledExit::Interpret { ip }),
        }
    }

    /// [`Self::finish_at`] for an instruction that continues at `ip + 1`.
    #[inline(always)]
    fn finish_plain(&mut self, ip: u32, step: Step) -> Result<(), CompiledExit> {
        let next = self.finish_at(ip, step)?;
        if next == ip + 1 {
            Ok(())
        } else {
            Err(self.resume_at(next))
        }
    }

    /// A step entered a frame (`Step::Switched`): the same frame with new
    /// side state, or a callee pushed on top of this one, which runs here
    /// when it has a compiled body.
    #[inline(always)]
    fn switched(&mut self, next: Position) -> Result<u32, CompiledExit> {
        let depth = self.machine.stack.depth();
        if depth == self.stack_depth && next.frame.base() == self.base {
            self.frame = next.frame;
            if G && self.machine.ids.has_doomed() {
                return Err(CompiledExit::Destructors { ip: next.ip as u32 });
            }
            return Ok(next.ip as u32);
        }
        if depth == self.stack_depth + 1
            && let Some(body) = self.nested_body(next)
        {
            return self.call_nested(body, next);
        }
        Err(self.leave_for(next))
    }

    /// The body to run in place for the callee at `next`: one that has a
    /// compiled body, while the Rust stack has room and Tier 2 would not run
    /// the callee instead.
    #[inline(always)]
    fn nested_body(&self, next: Position) -> Option<CompiledBodyPair> {
        if self.depth >= MAX_AOT_DEPTH {
            return None;
        }
        let body = self.machine.code.compiled_body(next.frame.function)?;
        if !G && body.yields_to_fast_tier(self.machine.code.facts(next.frame.function)) {
            return None;
        }
        Some(body)
    }

    /// Whether the lowered callee at `next` may run in place: the Rust stack
    /// has room, and outside the guarded loop Tier 2 would not run it instead.
    #[inline(always)]
    fn runs_in_place(&self, next: Position) -> bool {
        self.depth < MAX_AOT_DEPTH
            && (G || !prefers_fast_tier(self.machine.code.facts(next.frame.function)))
    }

    /// Hands the frame on top of the stack, at `next`, to `Machine::run`.
    #[cold]
    #[inline(never)]
    fn leave_for(&mut self, next: Position) -> CompiledExit {
        self.machine.publish(next.ip);
        if G && self.machine.ids.has_doomed() {
            CompiledExit::Destructors { ip: next.ip as u32 }
        } else {
            CompiledExit::Call
        }
    }

    /// [`Self::call_nested`] for a callee whose body is known statically.
    #[inline(always)]
    fn call_known(&mut self, callee: CompiledBody<G>, next: Position) -> Result<u32, CompiledExit> {
        if G && self.machine.ids.has_doomed() {
            return Err(self.leave_for(next));
        }
        let exit = {
            let mut ctx = NativeAotCtx::<'_, '_, G>::new(self.machine, next.frame, self.depth + 1);
            callee(&mut ctx, next.frame.base(), next.ip as u32)
        };
        match exit {
            CompiledExit::Return(source) => self.return_nested(source),
            exit => Err(exit),
        }
    }

    /// Runs the callee pushed on top of this frame on the Rust stack, and
    /// on its plain return continues here at the position it returns to.
    /// Any other exit leaves the callee on top, its position published,
    /// and goes up to `Machine::run`, which resumes this frame once the
    /// callee has returned.
    #[inline(never)]
    fn call_nested(&mut self, body: CompiledBodyPair, next: Position) -> Result<u32, CompiledExit> {
        if G && self.machine.ids.has_doomed() {
            return Err(self.leave_for(next));
        }
        match body.run::<G>(self.machine, next.frame, self.depth + 1, next.ip as u32) {
            CompiledExit::Return(source) => self.return_nested(source),
            exit => Err(exit),
        }
    }

    /// The callee on top returned `source`: the plain return pops it and
    /// writes the value into this frame, which continues where the call
    /// published.
    #[inline(never)]
    fn return_nested(&mut self, source: Option<Reg>) -> Result<u32, CompiledExit> {
        let Some(&callee) = self.machine.stack.current() else {
            return Err(CompiledExit::Return(source));
        };
        match self.machine.leave_plain::<G>(callee, source) {
            Step::Switched(back)
                if self.machine.stack.depth() == self.stack_depth
                    && back.frame.base() == self.base =>
            {
                self.frame = back.frame;
                if G && self.machine.ids.has_doomed() {
                    return Err(CompiledExit::Destructors { ip: back.ip as u32 });
                }
                Ok(back.ip as u32)
            }
            // Nothing changed: `Machine::run` returns from the callee.
            Step::Slow => Err(CompiledExit::Return(source)),
            other => Err(self.after_unusual_return(other)),
        }
    }

    #[cold]
    #[inline(never)]
    fn after_unusual_return(&mut self, step: Step) -> CompiledExit {
        match step {
            Step::Switched(back) => self.leave_for(back),
            Step::Done(next_ip) => self.leave_for(Position {
                frame: self.frame,
                ip: next_ip,
            }),
            Step::Yield => CompiledExit::Yield { ip: self.top_ip() },
            Step::Slow => CompiledExit::Call,
        }
    }
}

/// Whether `facts`' function is one Tier 2 (`FastVm`) runs: it has a loop
/// (or recursion) Tier 2 compiles, and Tier 2 has not given up on it. Outside
/// the guarded loop such a function runs as the interpreter runs it, with
/// Tier 2 entered where the interpreter enters it, not as compiled code.
#[inline(always)]
pub(crate) fn prefers_fast_tier(facts: &FunctionFacts) -> bool {
    facts.fast_candidate != FastCandidate::None && !facts.fast_disabled.get()
}

/// `l <op> r` for the integer operators whose result is an integer, or
/// `None` on overflow (PHP turns it into a float) or another operator.
#[inline(always)]
fn int_arithmetic(op: BinaryOp, l: i64, r: i64) -> Option<i64> {
    match op {
        BinaryOp::Add => l.checked_add(r),
        BinaryOp::Subtract => l.checked_sub(r),
        BinaryOp::Multiply => l.checked_mul(r),
        BinaryOp::Modulo if r == -1 => Some(0),
        BinaryOp::Modulo if r != 0 => Some(l % r),
        BinaryOp::BitwiseAnd => Some(l & r),
        BinaryOp::BitwiseOr => Some(l | r),
        BinaryOp::BitwiseXor => Some(l ^ r),
        _ => None,
    }
}

/// `l <op> r` for the comparisons of two integers.
#[inline(always)]
fn int_comparison(op: BinaryOp, l: i64, r: i64) -> Option<bool> {
    match op {
        BinaryOp::Less => Some(l < r),
        BinaryOp::LessEqual => Some(l <= r),
        BinaryOp::Greater => Some(l > r),
        BinaryOp::GreaterEqual => Some(l >= r),
        BinaryOp::Equal | BinaryOp::Identical => Some(l == r),
        BinaryOp::NotEqual | BinaryOp::NotIdentical => Some(l != r),
        _ => None,
    }
}
