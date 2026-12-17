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
//!   together with the runtime's ABI hashes ([`NativeAbi`], one per built-in
//!   inventory) so dynamically assigned
//!   [`FunctionIndex`](crate::code_table::FunctionIndex) numbers bind cleanly
//!   at `CodeTable::load` time and stale binaries can never mismatch.
//! - Everything here is 100% safe Rust (`#![forbid(unsafe_code)]`).

use foldhash::{HashMap, HashMapExt};
use phera_bytecode::Reg;
use phera_extension_api::NativeError;
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step, YIELD_AFTER_STEPS as VM_YIELD_STEPS};
use crate::calls::frame::Frame;
use crate::function_facts::{FastCandidate, FunctionFacts};

pub mod direct;
mod values;
mod vm_ops;

/// Work-unit threshold before yielding back to Tokio so other tasks run.
pub const YIELD_AFTER_STEPS: usize = VM_YIELD_STEPS;

/// Signature of a 100%-safe-Rust AOT-compiled PHP function body, in its
/// unguarded (`G == false`) or guarded (`G == true`) form.
///
/// - `ctx`: safe execution handle exposing the current frame's canonical
///   register window and one helper per instruction. `G` says whether a live
///   object has a destructor, so a release may queue one; the unguarded form
///   has no destructor checks at all.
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

/// The compiled forms of one PHP function. `Machine::run` picks one by its
/// own `GUARDED` parameter, so the choice costs nothing at run time.
///
/// Generated crates carry only the unguarded form by default: the guarded
/// loop (some live object has a destructor) is rare on real routes, and the
/// interpreter runs it with PHP's exact destructor order. A second
/// instantiation of every body would double the generated machine code.
#[derive(Clone, Copy)]
pub struct CompiledBodyPair {
    /// The body for the loop where no live object has a destructor.
    pub unguarded: CompiledBody<false>,
    /// The body for the loop that checks for due destructors, if compiled;
    /// without it the guarded loop interprets the function.
    pub guarded: Option<CompiledBody<true>>,
    /// Whether Tier 2 (`FastVm`) runs the function instead whenever it would
    /// (see [`prefers_fast_tier`]). True for bodies lowered from bytecode by
    /// `phera-native-gen`: Tier 2's typed loop beats a lowering that calls
    /// one helper per instruction on the loops it takes.
    pub defers_to_fast_tier: bool,
    /// For a compact unguarded body (a function with a direct form, see
    /// `phera-native-gen`'s `lower`): the restart tally of its direct form.
    /// Such a body runs nothing but that form, from the entry, while the
    /// form is on; everywhere else (a frame resumed after a call, a form
    /// that turned itself off) it hands the frame straight back. The loop
    /// asks [`Self::runs_at`] first and does not leave its hot path for it.
    pub direct: Option<&'static direct::Restarts>,
    /// A compact body whose direct form calls nothing and has no loop: the
    /// interpreter runs such a function for less than an entry into native
    /// code costs, so `Machine::run` does not enter it (see
    /// [`Self::entered_at`]); native callers still run it in place.
    pub leaf: bool,
    /// For a *framed* unguarded body (a function whose code runs on Rust
    /// locals on its own frame, see `phera-native-gen`'s `direct_lower`):
    /// bitset of the positions besides the entry it resumes at, each right
    /// after an instruction it leaves to the interpreter (a call of a
    /// function without a direct form, a `new`, a `clone`...). The frame is
    /// real the whole time, so the interpreter takes over at any position
    /// and hands back at these. Empty for every other body.
    pub resumes: &'static [u64],
}

/// Whether bitset `resumes` holds position `ip`.
#[inline(always)]
fn resumes_at(resumes: &[u64], ip: usize) -> bool {
    resumes
        .get(ip / 64)
        .is_some_and(|word| word & (1 << (ip % 64)) != 0)
}

impl CompiledBodyPair {
    /// Pairs the two instantiations of one hand-written function:
    /// `CompiledBodyPair::new(f::<false>, f::<true>)`. The body always runs,
    /// also where Tier 2 could.
    pub const fn new(unguarded: CompiledBody<false>, guarded: CompiledBody<true>) -> Self {
        Self {
            unguarded,
            guarded: Some(guarded),
            defers_to_fast_tier: false,
            direct: None,
            leaf: false,
            resumes: &[],
        }
    }

    /// The unguarded body of a function lowered from bytecode, which leaves
    /// the functions Tier 2 runs to Tier 2, and the guarded loop to the
    /// interpreter.
    pub const fn lowered(unguarded: CompiledBody<false>) -> Self {
        Self {
            unguarded,
            guarded: None,
            defers_to_fast_tier: true,
            direct: None,
            leaf: false,
            resumes: &[],
        }
    }

    /// [`Self::lowered`] with a guarded body too (`phera build
    /// --emit-guarded`).
    pub const fn lowered_with_guarded(
        unguarded: CompiledBody<false>,
        guarded: CompiledBody<true>,
    ) -> Self {
        Self {
            unguarded,
            guarded: Some(guarded),
            defers_to_fast_tier: true,
            direct: None,
            leaf: false,
            resumes: &[],
        }
    }

    /// The compact unguarded body of a function with a direct form, whose
    /// direct form keeps its restart tally in `restarts`.
    pub const fn compact(
        unguarded: CompiledBody<false>,
        restarts: &'static direct::Restarts,
    ) -> Self {
        Self {
            direct: Some(restarts),
            ..Self::lowered(unguarded)
        }
    }

    /// [`Self::compact`] with a guarded body too (`phera build
    /// --emit-guarded`), which keeps the canonical code.
    pub const fn compact_with_guarded(
        unguarded: CompiledBody<false>,
        guarded: CompiledBody<true>,
        restarts: &'static direct::Restarts,
    ) -> Self {
        Self {
            direct: Some(restarts),
            ..Self::lowered_with_guarded(unguarded, guarded)
        }
    }

    /// The framed unguarded body of a function without a direct form (see
    /// [`Self::resumes`]): it runs from the entry and from each position of
    /// `resumes` while `restarts` is on.
    pub const fn framed(
        unguarded: CompiledBody<false>,
        restarts: &'static direct::Restarts,
        resumes: &'static [u64],
    ) -> Self {
        Self {
            direct: Some(restarts),
            resumes,
            ..Self::lowered(unguarded)
        }
    }

    /// [`Self::framed`] with a guarded body too (`phera build
    /// --emit-guarded`), which keeps the canonical code.
    pub const fn framed_with_guarded(
        unguarded: CompiledBody<false>,
        guarded: CompiledBody<true>,
        restarts: &'static direct::Restarts,
        resumes: &'static [u64],
    ) -> Self {
        Self {
            direct: Some(restarts),
            resumes,
            ..Self::lowered_with_guarded(unguarded, guarded)
        }
    }

    /// Marks a compact body as a leaf (see [`Self::leaf`]).
    pub const fn leaf(self) -> Self {
        Self { leaf: true, ..self }
    }

    /// Whether `Machine::run`, with guard `G`, enters this body at `ip`:
    /// [`Self::runs_at`], except for a leaf the unguarded loop interprets.
    #[inline(always)]
    pub(crate) fn entered_at<const G: bool>(self, ip: usize) -> bool {
        (G || !self.leaf) && self.runs_at::<G>(ip)
    }

    /// Whether the loop with guard `G` has anything to run at `ip`: the
    /// guarded loop needs a guarded body, and a compact unguarded body runs
    /// only its direct form, from the entry, while the form is on (a framed
    /// one also at its [`Self::resumes`]).
    #[inline(always)]
    pub(crate) fn runs_at<const G: bool>(self, ip: usize) -> bool {
        if G {
            return self.guarded.is_some();
        }
        match self.direct {
            None => true,
            Some(restarts) => (ip == 0 || resumes_at(self.resumes, ip)) && !restarts.off(),
        }
    }

    /// Whether the unguarded loop leaves the function with `facts` to the
    /// interpreter and Tier 2 instead of running this body.
    #[inline(always)]
    pub(crate) fn yields_to_fast_tier(self, facts: &FunctionFacts) -> bool {
        self.defers_to_fast_tier && prefers_fast_tier(facts)
    }

    /// The address of the form the loop with guard `G` runs (0 when there is
    /// none), so that a call generated code made to a body it names
    /// statically can check that the callee really is that body.
    #[inline(always)]
    pub(crate) fn form_address<const G: bool>(self) -> usize {
        if G {
            self.guarded.map_or(0, |body| body as usize)
        } else {
            self.unguarded as usize
        }
    }

    /// Runs the form matching `G` on `frame`, at nesting depth `depth`.
    /// Callers check [`Self::runs_at`] first; a missing guarded form
    /// interprets from `resume`.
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
            let Some(guarded) = self.guarded else {
                return CompiledExit::Interpret { ip: resume };
            };
            let mut ctx = NativeAotCtx::<'_, '_, true>::new(machine, frame, depth);
            guarded(&mut ctx, base, resume)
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
    /// Hand the whole frame to `Machine::run` at `ip`: the interpreter runs
    /// it, and compiled code takes over again only at a call or a return.
    /// The compact body of a function with a direct form leaves this way
    /// when the direct form restarts or is off.
    InterpretFrame { ip: u32 },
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

/// What a call to a body that generated code names statically found.
enum Entered<T> {
    /// The named body's frame is on top of this one: generated code calls
    /// the body itself.
    Known(Position),
    /// The call went the general way, or finished without a frame.
    Finished(Result<T, CompiledExit>),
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

/// The runtime ABI hashes a native registry was generated against, one per
/// built-in inventory. The CLI and the HTTP server publish different
/// built-ins, so a process checks only the hash of the inventory it runs
/// with, and never has to load the other one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeAbi {
    pub cli: [u8; 16],
    pub web: [u8; 16],
}

/// Process-shared registry mapping `(unit_source_hash, fn_ordinal)` to native
/// Rust [`CompiledBody`] functions, guarded by its [`NativeAbi`].
///
/// Immutable after construction and cheap to share via `Arc<NativeAotRegistry>`
/// across `Runtime`, `WebWorker`, `Vm`, and snapshot forks.
pub struct NativeAotRegistry {
    abi: NativeAbi,
    by_unit: HashMap<[u8; 16], Box<[CompiledFnEntry]>>,
    total_functions: usize,
}

impl NativeAotRegistry {
    /// Creates an empty registry tagged with `abi`.
    pub fn new(abi: NativeAbi) -> Self {
        Self {
            abi,
            by_unit: HashMap::new(),
            total_functions: 0,
        }
    }

    /// Builds a registry from a flat slice of `(unit_source_hash, fn_ordinal, body)` entries.
    pub fn from_entries(abi: NativeAbi, entries: &[([u8; 16], u32, CompiledBodyPair)]) -> Self {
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
            abi,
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

    /// The runtime ABI hashes this registry was generated against.
    #[inline]
    pub fn abi(&self) -> NativeAbi {
        self.abi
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
    #[inline(never)]
    pub fn return_at(&mut self, ip: u32, src: Option<Reg>) -> CompiledExit {
        self.machine.publish(ip as usize + 1);
        CompiledExit::Return(src)
    }

    /// Leaves the instruction at `ip` to the interpreter, its position
    /// published: generated code's exit for instructions only the VM's
    /// general handler runs.
    #[cold]
    #[inline(never)]
    pub fn interpret_at(&mut self, ip: u32) -> CompiledExit {
        self.machine.publish(ip as usize);
        CompiledExit::Interpret { ip }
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
    // Reading registers (hand-written bodies)
    // -------------------------------------------------------------------------

    /// Borrows the value stored in register `reg`, or `None` if undefined.
    #[inline(always)]
    pub fn get_reg(&self, reg: Reg) -> Option<&Value> {
        self.slot(reg).and_then(Option::as_ref)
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

    /// Takes the value out of register `reg`, leaving it undefined (`None`).
    #[inline(always)]
    pub fn take_reg(&mut self, reg: Reg) -> Option<Value> {
        self.machine.registers.take_defined(self.base + reg.index())
    }

    /// The slot of register `reg` in this frame's window.
    #[inline(always)]
    fn slot(&self, reg: Reg) -> Option<&Option<Value>> {
        self.machine.registers.slot_at(self.base + reg.index())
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

    /// Continues after the instruction at `ip` (`Ok`), unless a release in
    /// the guarded loop made a destructor due.
    #[inline(always)]
    fn done(&self, ip: u32) -> Result<(), CompiledExit> {
        if G && self.machine.ids.has_doomed() {
            Err(CompiledExit::Destructors { ip: ip + 1 })
        } else {
            Ok(())
        }
    }

    /// Runs the instruction at `ip` through `Machine::step`, in place: the
    /// general path of a helper whose own cases did not apply. An
    /// instruction `step` leaves to the VM's general handler exits to the
    /// interpreter.
    #[cold]
    #[inline(never)]
    fn general(&mut self, ip: u32) -> Result<(), CompiledExit> {
        let Some(&instruction) = self
            .machine
            .code
            .instructions(self.frame.function)
            .get(ip as usize)
        else {
            return Err(CompiledExit::Interpret { ip });
        };
        let mut work = self.machine.work;
        let facts = self.machine.code.facts(self.frame.function);
        let step =
            self.machine
                .step_outlined::<G>(&instruction, self.position(ip), facts, &mut work);
        self.machine.work = work;
        self.finish_plain(ip, step)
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
    /// compiled body for this loop, while the Rust stack has room and Tier
    /// 2 would not run the callee instead.
    #[inline(always)]
    fn nested_body(&self, next: Position) -> Option<CompiledBodyPair> {
        if self.depth >= MAX_AOT_DEPTH {
            return None;
        }
        let body = self.machine.code.compiled_body(next.frame.function)?;
        if !body.runs_at::<G>(next.ip)
            || (!G && body.yields_to_fast_tier(self.machine.code.facts(next.frame.function)))
        {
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

    /// Runs `callee`, the body of the frame `next` that a call pushed on top
    /// of this one, by a call the optimizer sees: generated code that names
    /// its callee statically calls it directly, and may inline it.
    #[inline(always)]
    fn run_known(&mut self, callee: CompiledBody<G>, next: Position) -> CompiledExit {
        let mut ctx = NativeAotCtx::<'_, '_, G> {
            machine: self.machine,
            frame: next.frame,
            base: next.frame.base(),
            stack_depth: self.stack_depth + 1,
            depth: self.depth + 1,
        };
        callee(&mut ctx, next.frame.base(), next.ip as u32)
    }

    /// Whether the step a call answered pushed the frame of the body at
    /// address `expected` on top of this one, and that body may run here:
    /// the Rust stack has room, no destructor is due, and Tier 2 would not
    /// run the callee instead. The address is a check, not a promise: a
    /// file that changed since the build, a subclass's override or a
    /// different function of the same name have another body (or none),
    /// and take the general way.
    #[inline(always)]
    fn expected_callee(&self, step: &Step, expected: usize) -> Option<Position> {
        let Step::Switched(next) = *step else {
            return None;
        };
        if self.depth >= MAX_AOT_DEPTH
            || self.machine.stack.depth() != self.stack_depth + 1
            || (G && self.machine.ids.has_doomed())
        {
            return None;
        }
        let function = next.frame.function;
        let body = self.machine.code.compiled_body(function)?;
        if body.form_address::<G>() != expected
            || (!G && body.yields_to_fast_tier(self.machine.code.facts(function)))
        {
            return None;
        }
        Some(next)
    }

    /// The callee run by [`Self::run_known`] or [`Self::call_nested`] left
    /// with `exit`: on a plain return, where this frame continues.
    #[inline(always)]
    fn returned(&mut self, exit: CompiledExit) -> Result<u32, CompiledExit> {
        match exit {
            CompiledExit::Return(source) => self.return_nested(source),
            exit => Err(exit),
        }
    }

    /// [`Self::returned`] for a call that continues at `ip + 1`.
    #[inline(never)]
    fn returned_plain(&mut self, ip: u32, exit: CompiledExit) -> Result<(), CompiledExit> {
        let next = self.returned(exit)?;
        if next == ip + 1 {
            Ok(())
        } else {
            Err(self.resume_at(next))
        }
    }

    /// [`Self::returned`] for a call that answers where it continues.
    #[inline(never)]
    fn returned_at(&mut self, exit: CompiledExit) -> Result<u32, CompiledExit> {
        self.returned(exit)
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
        let exit = body.run::<G>(self.machine, next.frame, self.depth + 1, next.ip as u32);
        self.returned(exit)
    }

    /// The callee on top returned `source`: the plain return pops it and
    /// writes the value into this frame, which continues where the call
    /// published.
    #[inline(never)]
    fn return_nested(&mut self, source: Option<Reg>) -> Result<u32, CompiledExit> {
        let Some(&callee) = self.machine.stack.current() else {
            return Err(CompiledExit::Return(source));
        };
        let facts = self.machine.code.facts(callee.function);
        match self.machine.leave_plain::<G>(callee, source, facts) {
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
