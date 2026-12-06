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
    BinaryOp, ConstId, FetchMode, FunctionId, IncDec, Instruction, MethodSiteId, PathId, Reg,
    UnaryOp,
};
use phera_extension_api::NativeError;
use phera_value::{Value, to_bool};

use crate::calls::execution_loop::{Machine, Position, Step, YIELD_AFTER_STEPS as VM_YIELD_STEPS};
use crate::calls::frame::Frame;
use crate::fast::{ScalarStep, scalar_step, store, store_integer, write_slot};
use crate::fast_values::value_step;
use crate::operators::fast_binary;

/// Work-unit threshold before yielding back to Tokio so other tasks run.
pub const YIELD_AFTER_STEPS: usize = VM_YIELD_STEPS;

/// Signature of a 100%-safe-Rust AOT-compiled PHP function body.
///
/// - `ctx`: safe execution handle exposing the current frame's canonical
///   register window, fast scalar/property/call helpers, guard state, and
///   work-budget counter.
/// - `base`: the current frame's base offset in the canonical register stack
///   (matches `ctx.base()`).
/// - `resume`: exact bytecode instruction offset to enter or resume at (`0` on
///   initial entry; `ip` after returning from a callee, `Interpret`,
///   `Destructors`, or `Yield`).
pub type CompiledBody = fn(&mut NativeAotCtx<'_, '_>, base: usize, resume: u32) -> CompiledExit;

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
    pub body: CompiledBody,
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
        entries: &[([u8; 16], u32, CompiledBody)],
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
    pub fn register(&mut self, unit_source_hash: [u8; 16], ordinal: u32, body: CompiledBody) {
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
    pub fn with_fn(mut self, unit_source_hash: [u8; 16], ordinal: u32, body: CompiledBody) -> Self {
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
pub struct NativeAotCtx<'a, 'b> {
    machine: &'b mut Machine<'a>,
    frame: Frame,
    guarded: bool,
}

impl<'a, 'b> NativeAotCtx<'a, 'b> {
    #[inline(always)]
    pub(crate) fn new(machine: &'b mut Machine<'a>, frame: Frame, guarded: bool) -> Self {
        Self {
            machine,
            frame,
            guarded,
        }
    }

    /// The running frame's base index in the canonical register stack.
    #[inline(always)]
    pub fn base(&self) -> usize {
        self.frame.base()
    }

    /// Whether the VM is currently in guarded destructor mode (at least one
    /// live object in this request has a `__destruct` method).
    #[inline(always)]
    pub fn is_guarded(&self) -> bool {
        self.guarded
    }

    /// Whether dropping a value has queued one or more objects for `__destruct`.
    #[inline(always)]
    pub fn has_doomed(&self) -> bool {
        self.machine.ids.has_doomed()
    }

    /// True when guarded mode is active and at least one destructor is due.
    #[inline(always)]
    pub fn destructors_due(&self) -> bool {
        self.guarded && self.machine.ids.has_doomed()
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
            .slot_at(self.frame.base() + reg.index())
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
            Some(Value::Reference(_)) | None => None,
            Some(value) => Some(to_bool(value)),
        }
    }

    /// Writes `value` directly into register `reg` (respecting guarded drops).
    /// Returns `true` if guarded mode is active and a destructor became due.
    #[inline(always)]
    pub fn set_reg(&mut self, reg: Reg, value: Value) -> bool {
        let slots = self.machine.registers.tail_mut(self.frame.base());
        let step = if self.guarded {
            store::<true, _>(slots, reg, value)
        } else {
            store::<false, _>(slots, reg, value)
        };
        self.guarded && step == ScalarStep::Released && self.machine.ids.has_doomed()
    }

    /// Takes the value out of register `reg`, leaving it undefined (`None`).
    #[inline(always)]
    pub fn take_reg(&mut self, reg: Reg) -> Option<Value> {
        self.machine
            .registers
            .take_defined(self.frame.base() + reg.index())
    }

    /// Clears register `reg` to undefined (`None`), dropping any previous value.
    /// Returns `true` if guarded mode is active and a destructor became due.
    #[inline(always)]
    pub fn clear_reg(&mut self, reg: Reg) -> bool {
        let index = self.frame.base() + reg.index();
        let Some(slot) = self.machine.registers.slot_mut_at(index) else {
            return false;
        };
        if self.guarded {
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
        let slots = self.machine.registers.tail_mut(self.frame.base());
        let step = if self.guarded {
            store_integer::<true, _>(slots, dst, value)
        } else {
            store_integer::<false, _>(slots, dst, value)
        };
        self.guarded && step == ScalarStep::Released && self.machine.ids.has_doomed()
    }

    /// Stores a PHP boolean into `dst`. Returns `true` if a destructor became due.
    #[inline(always)]
    pub fn load_bool(&mut self, dst: Reg, value: bool) -> bool {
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
        let Some(value) = self
            .machine
            .code
            .cache(self.frame.function)
            .constants
            .get(constant.index())
            .cloned()
        else {
            return StepOutcome::Fallback;
        };
        if self.set_reg(dst, value) {
            StepOutcome::Destructors
        } else {
            StepOutcome::Done
        }
    }

    /// Copies register `src` into `dst` (PHP `Move` semantics).
    #[inline]
    pub fn move_reg(&mut self, dst: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_inst(&Instruction::Move { dst, src })
    }

    /// Assigns `src` into local `local` (PHP `Assign` semantics; falls back if
    /// `local` currently holds a PHP reference).
    #[inline]
    pub fn assign_reg(&mut self, local: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_inst(&Instruction::Assign { local, src })
    }

    /// Loads `$this` into `dst` (falls back if not in a method/bound closure).
    #[inline]
    pub fn fetch_this(&mut self, dst: Reg) -> StepOutcome {
        let pos = Position {
            frame: self.frame,
            ip: self.frame.ip(),
        };
        match self.machine.fetch_this(pos, dst) {
            Step::Done(_) => {
                if self.destructors_due() {
                    StepOutcome::Destructors
                } else {
                    StepOutcome::Done
                }
            }
            _ => StepOutcome::Fallback,
        }
    }

    // -------------------------------------------------------------------------
    // Scalar binary / unary / compare / inc-dec operations
    // -------------------------------------------------------------------------

    #[inline(always)]
    fn run_scalar_inst(&mut self, instruction: &Instruction) -> StepOutcome {
        let slots = self.machine.registers.tail_mut(self.frame.base());
        let mut dummy_ip = 0;
        let step = if self.guarded {
            scalar_step::<true, _>(instruction, slots, &mut dummy_ip)
        } else {
            scalar_step::<false, _>(instruction, slots, &mut dummy_ip)
        };
        self.finish_scalar_step(step)
    }

    #[inline(always)]
    fn run_scalar_or_value_inst(&mut self, instruction: &Instruction) -> StepOutcome {
        let slots = self.machine.registers.tail_mut(self.frame.base());
        let mut dummy_ip = 0;
        let step = if self.guarded {
            match scalar_step::<true, _>(instruction, slots, &mut dummy_ip) {
                ScalarStep::Fallback => value_step::<true>(instruction, slots, &mut dummy_ip),
                other => other,
            }
        } else {
            match scalar_step::<false, _>(instruction, slots, &mut dummy_ip) {
                ScalarStep::Fallback => value_step::<false>(instruction, slots, &mut dummy_ip),
                other => other,
            }
        };
        self.finish_scalar_step(step)
    }

    #[inline(always)]
    fn finish_scalar_step(&self, step: ScalarStep) -> StepOutcome {
        match step {
            ScalarStep::Complete => StepOutcome::Done,
            ScalarStep::Released => {
                if self.guarded && self.machine.ids.has_doomed() {
                    StepOutcome::Destructors
                } else {
                    StepOutcome::Done
                }
            }
            ScalarStep::Fallback => StepOutcome::Fallback,
        }
    }

    /// Executes `dst = lhs <op> rhs` via Phera's fast scalar & value helpers.
    #[inline]
    pub fn binary_op(&mut self, op: BinaryOp, dst: Reg, lhs: Reg, rhs: Reg) -> StepOutcome {
        self.run_scalar_or_value_inst(&Instruction::Binary { op, dst, lhs, rhs })
    }

    /// Executes `dst = lhs <op> rhs` with an `i32` immediate right operand.
    #[inline]
    pub fn binary_int(&mut self, op: BinaryOp, dst: Reg, lhs: Reg, rhs: i32) -> StepOutcome {
        self.run_scalar_or_value_inst(&Instruction::BinaryInt { op, dst, lhs, rhs })
    }

    /// Executes `local <op>= src` via Phera's fast scalar & value helpers.
    #[inline]
    pub fn assign_op(&mut self, op: BinaryOp, local: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_or_value_inst(&Instruction::AssignOp { op, local, src })
    }

    /// Executes `dst = <op> src` via Phera's fast scalar & value helpers.
    #[inline]
    pub fn unary_op(&mut self, op: UnaryOp, dst: Reg, src: Reg) -> StepOutcome {
        self.run_scalar_or_value_inst(&Instruction::Unary { op, dst, src })
    }

    /// Executes PHP pre/post increment or decrement on `local`, storing the
    /// expression result into `dst`.
    #[inline]
    pub fn inc_dec_local(&mut self, mode: IncDec, dst: Reg, local: Reg) -> StepOutcome {
        self.run_scalar_inst(&Instruction::IncDecLocal { mode, dst, local })
    }

    /// Evaluates comparison `lhs <op> rhs` directly to `Some(bool)` on the fast
    /// path, or `None` when general PHP coercion/handlers are needed.
    #[inline]
    pub fn compare(&self, op: BinaryOp, lhs: Reg, rhs: Reg) -> Option<bool> {
        let left = self.get_reg(lhs)?;
        let right = self.get_reg(rhs)?;
        if let (Value::Int(l), Value::Int(r)) = (left, right) {
            return match op {
                BinaryOp::Less => Some(*l < *r),
                BinaryOp::LessEqual => Some(*l <= *r),
                BinaryOp::Greater => Some(*l > *r),
                BinaryOp::GreaterEqual => Some(*l >= *r),
                BinaryOp::Equal | BinaryOp::Identical => Some(*l == *r),
                BinaryOp::NotEqual | BinaryOp::NotIdentical => Some(*l != *r),
                _ => fast_binary(op, left, right).map(|v| to_bool(&v)),
            };
        }
        fast_binary(op, left, right).map(|v| to_bool(&v))
    }

    /// Evaluates comparison `lhs <op> rhs` (with `i32` immediate) directly to
    /// `Some(bool)` on the fast path, or `None` to fall back.
    #[inline]
    pub fn compare_int(&self, op: BinaryOp, lhs: Reg, rhs: i32) -> Option<bool> {
        let left = self.get_reg(lhs)?;
        let right = i64::from(rhs);
        if let Value::Int(l) = left {
            return match op {
                BinaryOp::Less => Some(*l < right),
                BinaryOp::LessEqual => Some(*l <= right),
                BinaryOp::Greater => Some(*l > right),
                BinaryOp::GreaterEqual => Some(*l >= right),
                BinaryOp::Equal | BinaryOp::Identical => Some(*l == right),
                BinaryOp::NotEqual | BinaryOp::NotIdentical => Some(*l != right),
                _ => fast_binary(op, left, &Value::Int(right)).map(|v| to_bool(&v)),
            };
        }
        fast_binary(op, left, &Value::Int(right)).map(|v| to_bool(&v))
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
        let pos = Position {
            frame: self.frame,
            ip: self.frame.ip(),
        };
        let step = if self.guarded {
            self.machine
                .fetch_prop_fast::<true>(pos, dst, object, path, mode, is_this)
        } else {
            self.machine
                .fetch_prop_fast::<false>(pos, dst, object, path, mode, is_this)
        };
        self.finish_prop_step(step)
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
        let pos = Position {
            frame: self.frame,
            ip: self.frame.ip(),
        };
        let step = if self.guarded {
            self.machine
                .assign_prop_fast::<true>(pos, object, src, path, is_this)
        } else {
            self.machine
                .assign_prop_fast::<false>(pos, object, src, path, is_this)
        };
        self.finish_prop_step(step)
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
        let pos = Position {
            frame: self.frame,
            ip: self.frame.ip(),
        };
        let step = if self.guarded {
            self.machine
                .inc_dec_prop_fast::<true>(pos, mode, dst, object, path, is_this)
        } else {
            self.machine
                .inc_dec_prop_fast::<false>(pos, mode, dst, object, path, is_this)
        };
        self.finish_prop_step(step)
    }

    #[inline(always)]
    fn finish_prop_step(&self, step: Step) -> StepOutcome {
        match step {
            Step::Done(_) => {
                if self.guarded && self.machine.ids.has_doomed() {
                    StepOutcome::Destructors
                } else {
                    StepOutcome::Done
                }
            }
            _ => StepOutcome::Fallback,
        }
    }

    // -------------------------------------------------------------------------
    // Direct PHP function calls and method calls
    // -------------------------------------------------------------------------

    /// Dispatches a same-unit direct PHP function call at bytecode offset `ip`.
    ///
    /// - Returns `None` if the call completed inline (e.g. empty `ReturnNull`
    ///   callee) and execution should continue at `ip + 1`.
    /// - Returns `Some(CompiledExit::Call)` when a real callee [`Frame`] was
    ///   pushed onto `CallStack` (with the caller's `ip` published as `ip + 1`).
    /// - Returns `Some(CompiledExit::Yield { .. })`, `Destructors`, or
    ///   `Interpret { ip }` when the runtime needs to yield, run destructors,
    ///   or handle the slow call path.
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
        let caller = Position {
            frame: self.frame,
            ip: ip as usize + 1,
        };
        let mut work = self.machine.work;
        let step = if self.guarded {
            self.machine.enter_direct::<true, false>(
                caller,
                unit_first,
                function,
                (args, count, by_copy),
                dst,
                &mut work,
            )
        } else {
            self.machine.enter_direct::<false, false>(
                caller,
                unit_first,
                function,
                (args, count, by_copy),
                dst,
                &mut work,
            )
        };
        self.machine.work = work;
        self.finish_call_step(ip, step)
    }

    /// Dispatches a compiled `CallMethod` site at bytecode offset `ip`.
    ///
    /// Follows the same return convention as [`Self::call_direct`].
    #[inline]
    pub fn call_method(&mut self, ip: u32, site: MethodSiteId, dst: Reg) -> Option<CompiledExit> {
        let caller = Position {
            frame: self.frame,
            ip: ip as usize + 1,
        };
        let mut work = self.machine.work;
        let step = if self.guarded {
            self.machine
                .call_method::<true, false>(caller, site, dst, &mut work)
        } else {
            self.machine
                .call_method::<false, false>(caller, site, dst, &mut work)
        };
        self.machine.work = work;
        self.finish_call_step(ip, step)
    }

    #[inline(always)]
    fn finish_call_step(&self, ip: u32, step: Step) -> Option<CompiledExit> {
        match step {
            Step::Done(_) => {
                if self.guarded && self.machine.ids.has_doomed() {
                    Some(CompiledExit::Destructors { ip: ip + 1 })
                } else {
                    None
                }
            }
            Step::Switched(_) => {
                if self.guarded && self.machine.ids.has_doomed() {
                    let cur_ip = self.machine.stack.current().map_or(0, |f| f.ip() as u32);
                    Some(CompiledExit::Destructors { ip: cur_ip })
                } else {
                    Some(CompiledExit::Call)
                }
            }
            Step::Yield => {
                let cur_ip = self.machine.stack.current().map_or(0, |f| f.ip() as u32);
                Some(CompiledExit::Yield { ip: cur_ip })
            }
            Step::Slow => Some(CompiledExit::Interpret { ip }),
        }
    }
}
