//! The Rust-stack calling convention of generated code ("direct" bodies).
//!
//! ```php
//! class Model {
//!     public function getKeyName() { return $this->primaryKey; }
//! }
//! $name = $model->getKeyName();
//! ```
//!
//! Besides its canonical body (which runs on Phera's frames and registers),
//! `phera-native-gen` gives a small function that only computes a value a
//! second, *direct* form: `fast_u{unit}_f{ordinal}`, a plain Rust function
//! whose PHP variables are Rust locals on the Rust stack, whose arguments
//! are Rust arguments and whose result is its Rust return value. A call to
//! it pushes no [`Frame`](crate::calls::frame::Frame), grows no register
//! window and goes through no `Machine::run`, so the optimizer sees through
//! the whole call and may inline it.
//!
//! # Why that is exact
//!
//! A direct body only does what PHP code cannot observe while it happens:
//! it reads its arguments, `$this`, properties and array elements, computes
//! with operators that raise no diagnostic, calls other direct bodies and
//! returns. Every step that could be seen — a warning, an exception, a
//! write to an object, output, a stack trace, a call of anything else, a
//! destructor — is never taken: the body answers `None` ("restart") before
//! it, having changed nothing anybody else can see, and the caller then
//! makes the same call the canonical way, with a frame, from the start.
//! Nothing is ever half done, so nothing needs undoing, and every
//! backtrace, line number and error message is the interpreter's own.
//!
//! The helpers below each answer `None` (or `false`) for anything but the
//! plain case they check for; the generated code turns that into the
//! restart.

use std::sync::atomic::{AtomicU32, Ordering};

use phera_bytecode::{
    BinaryOp, CastKind, ConstId, FetchMode, FunctionId, IncDec, MethodSiteId, PathId, Reg,
    StaticId, TypeId, UnaryOp,
};
pub use phera_bytecode::{BuiltinUnary, NameId, SymbolId, TypeMask};
pub use phera_value::Value;
use phera_value::{PhpArray, SlotRead, to_bool};

use super::{CompiledBody, CompiledExit, NativeAotCtx};
use crate::calls::fast_calls::return_fits;
use crate::calls::prepared_call::CallKind;
use crate::classes::{Class, ClassIndex};
use crate::code_table::FunctionIndex;
use crate::unit_caches::{
    CachedSite, NamedTarget, PropSite, SiteOutcome, SiteRecord, StaticCallMode, StaticSite,
};

/// How many direct bodies may nest on the Rust stack, counted together with
/// the canonical bodies below them. A deeper call restarts, and the
/// canonical way runs it without Rust recursion.
pub const MAX_DIRECT_DEPTH: u32 = 64;

/// How many rounds the loops of one direct form call may run, together,
/// besides `foreach` loops (which run once per element): a loop still
/// running then restarts, and the canonical code runs it. That bounds the
/// work a restart throws away and keeps a loop that would run for ever
/// (or past `max_execution_time`) in the interpreter, which checks for it.
pub const LOOP_BUDGET: u32 = 1 << 14;

/// The bit of a framed body's exit position that asks the loop to run only
/// that one instruction ([`NativeAotCtx::framed_exit`]).
///
/// A *framed* body is the code of a function without a direct form, on Rust
/// locals like a direct form, but run on the function's own frame: it takes
/// the registers it uses out of the frame when it starts
/// ([`NativeAotCtx::framed_take`]), and wherever it cannot go on (a call of
/// a function without a direct form, a `new`, a `clone`, a value its code
/// does not take) it puts every local back ([`NativeAotCtx::framed_put`])
/// and hands the frame to the interpreter at that exact instruction. That is
/// a deopt, not a restart: whatever the body already did (property writes,
/// calls of direct forms) stays done, and the interpreter goes on from
/// there. The frame is real the whole time, so backtraces, exceptions,
/// `func_get_args()` and destructors are the interpreter's own. When the
/// call it handed over returns into the frame, the loop enters the body
/// again at the position after it
/// ([`CompiledBodyPair::resumes`](super::CompiledBodyPair::resumes)).
pub const FRAMED_STEP: u32 = 1 << 31;

/// Whether a direct form's `CallNativeDirect` of the built-in `name` can
/// finish there: only the pure built-ins (`str_contains`, `substr`,
/// `in_array`...) answer in a direct form, any other restarts on every
/// call, so `phera-native-gen` treats such a call as a restart when it
/// plans the form. A name written in a namespace counts by its last part
/// too (the global fallback the VM links).
pub fn is_pure_native(name: &str) -> bool {
    let name = name.trim_start_matches('\\');
    let last = name.rsplit('\\').next().unwrap_or(name);
    [name, last].iter().any(|candidate| {
        crate::calls::sync_native::PureNative::for_name(&candidate.to_ascii_lowercase()).is_some()
    })
}

/// Whether a direct form may call the built-in `name` by name (an
/// `InitCall` that no PHP function of the build is expected to answer):
/// a pure built-in, or a class query that reads the class table
/// (`class_uses`, `method_exists`, `get_class`, `spl_object_id`...). The
/// call restarts at run time unless the name is linked to that built-in
/// and it answers its arguments without autoloading, converting or
/// raising anything ([`NativeAotCtx::direct_named_native`]).
pub fn is_read_only_native(name: &str) -> bool {
    use crate::class_function::ClassFunction;
    let name = name.trim_start_matches('\\');
    let last = name
        .rsplit('\\')
        .next()
        .unwrap_or(name)
        .to_ascii_lowercase();
    is_pure_native(name)
        || matches!(
            ClassFunction::resolve(&last),
            Some(
                ClassFunction::GetClass
                    | ClassFunction::GetParentClass
                    | ClassFunction::MethodExists
                    | ClassFunction::IsA
                    | ClassFunction::IsSubclassOf
                    | ClassFunction::ObjectId
                    | ClassFunction::ClassParents
                    | ClassFunction::ClassImplements
                    | ClassFunction::ClassUses
            )
        )
}

/// The native methods whose direct handler only reads
/// (`MethodEntry::direct_reads_only`), by lowercase name: a direct form
/// calls such a method on an object whose class has the native method
/// itself (not a PHP override) through
/// [`NativeAotCtx::direct_native_method`], and treats any other method
/// call without a PHP target as a restart.
pub const READING_NATIVE_METHODS: &[&str] = &[
    "format",
    "getmicrosecond",
    "getoffset",
    "gettimestamp",
    "offsetexists",
    "offsetget",
];

/// Whether a method call named `name` without a PHP target may be a
/// native method that only reads (see [`READING_NATIVE_METHODS`]).
pub fn is_reading_native_method(name: &str) -> bool {
    READING_NATIVE_METHODS
        .iter()
        .any(|method| method.eq_ignore_ascii_case(name))
}

/// The restart tally of one direct form. A restart costs the work the form
/// did before it, done again the canonical way, so a form that restarts on
/// most calls (a callee that differs from call to call, an argument that is
/// always converted, a recursion deeper than [`MAX_DIRECT_DEPTH`]) turns
/// itself off: a restart adds 2, a finished call takes 1 off, and at
/// [`Restarts::LIMIT`] the form stays off for the rest of the process.
/// Relaxed loads and stores, not read-modify-write: an update lost between
/// two threads only delays the tally, and the form stays exact either way.
pub struct Restarts(AtomicU32);

impl Restarts {
    pub const LIMIT: u32 = 256;

    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self(AtomicU32::new(0))
    }

    /// Whether the form has turned itself off.
    #[inline(always)]
    pub fn off(&self) -> bool {
        self.0.load(Ordering::Relaxed) >= Self::LIMIT
    }

    /// Turns the form off at once (it recursed past the depth bound).
    #[cold]
    #[inline(never)]
    pub fn give_up(&self) {
        self.0.store(Self::LIMIT, Ordering::Relaxed);
    }

    /// Counts one call of the form: `done` when it finished, else a restart.
    #[inline(always)]
    pub fn tally(&self, done: bool) {
        let count = self.0.load(Ordering::Relaxed);
        if done {
            if count != 0 {
                self.0.store(count - 1, Ordering::Relaxed);
            }
        } else {
            self.restarted(count);
        }
    }

    #[cold]
    #[inline(never)]
    fn restarted(&self, count: u32) {
        self.0.store(count.saturating_add(2), Ordering::Relaxed);
    }
}

/// The PHP function a direct body runs as: its caches (property, method and
/// static call sites), its constants and its declared types are that
/// function's. Generated code only passes it on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectFn(FunctionIndex);

/// The called class (`static::`) a direct form runs with, when the caller
/// knows it is not derived the usual way: [`DirectClass::NONE`] means the
/// class of `$this`, else the class scope, as a frame that stores no
/// called class has it (`crate::calls::window_context`). A static method
/// called on a subclass (`Sub::create()`, or `static::create()` from one)
/// gets that class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectClass(ClassIndex);

impl DirectClass {
    /// No stored called class: `$this`'s class, else the class scope.
    pub const NONE: Self = Self(ClassIndex::INVALID);

    fn stored(index: Option<ClassIndex>) -> Self {
        Self(index.unwrap_or(ClassIndex::INVALID))
    }
}

/// A value lent out of a frame register to a direct form that borrows it
/// ([`NativeAotCtx::direct_lend`]): the value, and whether it was moved out
/// of the register (and goes back there) or is a copy (of a reference's
/// value, dropped when it comes back).
pub struct Lent(Option<Value>, bool);

impl Lent {
    const NONE: Self = Self(None, false);

    /// The lent value, as the borrowed argument of a direct form.
    #[inline(always)]
    pub fn get(&self) -> Option<&Value> {
        self.0.as_ref()
    }
}

#[inline(always)]
fn lend_slot(slot: Option<&mut Option<Value>>) -> Lent {
    match slot {
        Some(Some(Value::Reference(cell))) => match cell.try_borrow() {
            Ok(inner) => Lent(Some(crate::fast::duplicate(&inner)), false),
            Err(_) => Lent::NONE,
        },
        Some(slot) => Lent(slot.take(), true),
        None => Lent::NONE,
    }
}

#[inline(always)]
fn unlend_slot(slot: Option<&mut Option<Value>>, lent: Lent) {
    match (slot, lent) {
        (Some(slot), Lent(value, true)) => *slot = value,
        (_, Lent(value, _)) => discard_option(value),
    }
}

#[inline(always)]
fn discard_option(value: Option<Value>) {
    if crate::fast::holds_plain(&value) {
        std::mem::forget(value);
    } else {
        super::values::release(value);
    }
}

/// How a static call (`self::f()`, `parent::f()`, `Foo::f()`) passes
/// `$this` to the method it calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectThis {
    /// A static method: no `$this`.
    None,
    /// An instance method called on the caller's `$this`.
    Caller,
}

impl<const G: bool> NativeAotCtx<'_, '_, G> {
    // -------------------------------------------------------------------------
    // Entering a direct body from a canonical one
    // -------------------------------------------------------------------------

    /// The function whose canonical body is running.
    #[inline(always)]
    pub fn direct_here(&self) -> DirectFn {
        DirectFn(self.frame.function)
    }

    /// The called class of the running canonical frame when it stores one
    /// (a static method called on a subclass), for the direct form it
    /// enters with.
    #[inline(always)]
    pub fn direct_called(&self) -> DirectClass {
        if self.frame.kind() == CallKind::Function {
            return DirectClass::NONE;
        }
        DirectClass::stored(
            self.machine
                .stack
                .extras(self.stack_depth.saturating_sub(1))
                .called,
        )
    }

    /// The nesting depth a direct call made from this canonical body runs at.
    #[inline(always)]
    pub fn direct_depth(&self) -> u32 {
        self.depth
    }

    /// A copy of register `reg` for a direct call: its value as a by-value
    /// send would pass it (seen through a PHP reference). `None` when the
    /// register is unset, which the canonical send warns about.
    #[inline(always)]
    pub fn direct_copy(&self, reg: Reg) -> Option<Value> {
        match self.slot(reg)? {
            Some(Value::Reference(cell)) => {
                let inner = cell.try_borrow().ok()?;
                Some(crate::fast::duplicate(&inner))
            }
            Some(value) => Some(crate::fast::duplicate(value)),
            None => None,
        }
    }

    /// Lends the value of register `reg` to a direct form that only reads
    /// that parameter (it never writes, takes or returns the local by move):
    /// the value moves out of the frame's register into a [`Lent`] the
    /// caller borrows from, and [`Self::direct_unlend`] puts it back. That
    /// costs two moves where a copy costs a reference count up and down.
    /// Nothing reads the frame's registers while its direct form runs (the
    /// form has no frame of its own and restarts before anything that
    /// could look). A PHP reference is lent as a copy of its value, as a
    /// by-value send passes it.
    #[inline(always)]
    pub fn direct_lend(&mut self, reg: Reg) -> Lent {
        let index = self.base + reg.index();
        lend_slot(self.machine.registers.slot_mut_at(index))
    }

    /// Puts back what [`Self::direct_lend`] lent from register `reg`.
    #[inline(always)]
    pub fn direct_unlend(&mut self, reg: Reg, lent: Lent) {
        let index = self.base + reg.index();
        unlend_slot(self.machine.registers.slot_mut_at(index), lent);
    }

    /// [`Self::direct_lend`] of `$this` of the running canonical method
    /// (nothing outside a method, or when the slot holds no object).
    #[inline(always)]
    pub fn direct_lend_this(&mut self) -> Lent {
        if self.frame.kind() == CallKind::Function {
            return Lent::NONE;
        }
        let Some(index) = self.base.checked_sub(1) else {
            return Lent::NONE;
        };
        match self.machine.registers.slot_mut_at(index) {
            Some(slot @ Some(Value::Object(_))) => Lent(slot.take(), true),
            _ => Lent::NONE,
        }
    }

    /// Puts back what [`Self::direct_lend_this`] lent.
    #[inline(always)]
    pub fn direct_unlend_this(&mut self, lent: Lent) {
        if !lent.1 {
            return;
        }
        if let Some(index) = self.base.checked_sub(1) {
            unlend_slot(self.machine.registers.slot_mut_at(index), lent);
        }
    }

    /// `$this` of the running canonical method, for a direct call that
    /// passes it on.
    #[inline(always)]
    pub fn direct_this(&self) -> Option<Value> {
        if self.frame.kind() == CallKind::Function {
            return None;
        }
        match self.machine.registers.slot_at(self.base.checked_sub(1)?)? {
            Some(this @ Value::Object(_)) => Some(this.clone()),
            _ => None,
        }
    }

    /// Writes the result of a direct call into `dst`, as the `Call` at `ip`
    /// would have.
    #[inline(never)]
    pub fn direct_result(&mut self, ip: u32, dst: Reg, value: Value) -> Result<(), CompiledExit> {
        self.put(ip, dst, value)
    }

    /// The canonical body was entered with a frame (by `Machine::run`) and
    /// its direct form computed the result: the frame returns `value`,
    /// leaving through the register of its first parameter or temporary.
    #[inline(never)]
    pub fn direct_entered(&mut self, ip: u32, value: Value) -> CompiledExit {
        if self.slot(Reg(0)).is_none() {
            if value.is_null() {
                return self.return_at(ip, None);
            }
            return CompiledExit::Interpret { ip: 0 };
        }
        match self.put(ip, Reg(0), value) {
            Ok(()) => self.return_at(ip, Some(Reg(0))),
            Err(_) => CompiledExit::Interpret { ip: 0 },
        }
    }

    // -------------------------------------------------------------------------
    // Framed bodies: Rust locals on the function's own frame
    // -------------------------------------------------------------------------

    /// Moves register `reg` of the running frame into a local of its framed
    /// body (see [`FRAMED_STEP`]). A PHP reference stays in the register and
    /// sets `refs`: framed code only runs on plain values, so the body then
    /// hands the frame straight back. Nothing reads the frame's registers
    /// while the body runs: it leaves to the interpreter (putting every local
    /// back first) before anything that could look.
    #[inline(always)]
    pub fn framed_take(&mut self, reg: Reg, refs: &mut bool) -> Option<Value> {
        let slot = self
            .machine
            .registers
            .slot_mut_at(self.base + reg.index())?;
        if let Some(Value::Reference(_)) = slot {
            *refs = true;
            return None;
        }
        slot.take()
    }

    /// Puts a framed body's local back into register `reg`, which
    /// [`Self::framed_take`] emptied (a local that is unset leaves the
    /// register unset, as the interpreter would have it).
    #[inline(always)]
    pub fn framed_put(&mut self, reg: Reg, value: Value) {
        if let Some(slot) = self.machine.registers.slot_mut_at(self.base + reg.index()) {
            *slot = Some(value);
        }
    }

    /// A framed body returns `value` from the `return` at `ip`: the frame
    /// leaves through its first register, as a compact body's does.
    #[inline(never)]
    pub fn framed_return(&mut self, ip: u32, value: Value) -> CompiledExit {
        match self.machine.registers.slot_mut_at(self.base) {
            Some(slot) => {
                // The frame is leaving: whatever the register held (a
                // reference the interpreter bound) is let go of, not
                // written through.
                let old = slot.replace(value);
                discard_option(old);
                self.return_at(ip, Some(Reg(0)))
            }
            // No registers: only `return;` / `return null;` get here.
            None => self.return_at(ip, None),
        }
    }

    /// A framed body hands its frame to the interpreter at `at` (its locals
    /// already back in the registers): the whole frame from there, or with
    /// [`FRAMED_STEP`] set, only the instruction there, after which the loop
    /// resumes the body if `at + 1` is one of its resume positions.
    #[cold]
    #[inline(never)]
    pub fn framed_exit(&mut self, at: u32) -> CompiledExit {
        let ip = at & !FRAMED_STEP;
        self.machine.publish(ip as usize);
        if at & FRAMED_STEP != 0 {
            CompiledExit::Interpret { ip }
        } else {
            CompiledExit::InterpretFrame { ip }
        }
    }

    /// Empties the temporary `reg` that a call's send would have moved into
    /// the callee, after a direct call that only copied it.
    #[inline(always)]
    pub fn direct_consume(&mut self, reg: Reg) {
        if let Some(value) = self.machine.registers.take_defined(self.base + reg.index()) {
            super::values::release(Some(value));
        }
    }

    // -------------------------------------------------------------------------
    // Calls between direct bodies
    // -------------------------------------------------------------------------

    /// Whether a direct call at nesting `depth` may go ahead: only outside
    /// the guarded loop, with room on the Rust stack and below the request's
    /// frame limit. Each direct call counts as work, so that a long run of
    /// them still hands over to other tasks soon after.
    #[inline(always)]
    pub fn direct_room(&mut self, depth: u32) -> bool {
        self.machine.work += 1;
        !G && depth < MAX_DIRECT_DEPTH
            && self.machine.stack.depth() + (depth as usize) < self.machine.frame_limit
    }

    /// Whether `function` runs the canonical body `expected`: a direct call
    /// may then run the direct body generated next to it. A function of
    /// another build, a subclass's override or anything else has another
    /// body (or none), and the call goes the canonical way. So does a call
    /// of a function Tier 2 runs (recursion such as `fib`): its typed loop
    /// beats the direct form, and the canonical call leaves it to Tier 2.
    #[inline(always)]
    fn runs_body(&self, function: FunctionIndex, expected: CompiledBody<false>) -> bool {
        let code = &self.machine.code;
        code.compiled_body(function).is_some_and(|body| {
            body.unguarded as usize == expected as usize
                && !body.yields_to_fast_tier(code.facts(function))
        })
    }

    /// The method that method site `site` of `caller` calls on `receiver`
    /// with `argc` arguments, when the site's record says (for the
    /// receiver's class and the caller's scope) that it is a plain PHP
    /// method whose canonical body is `expected`. Anything else — no record
    /// yet, `__call`, a native method, too few arguments — is `None`.
    #[inline(always)]
    pub fn direct_method(
        &self,
        caller: DirectFn,
        site: MethodSiteId,
        receiver: &Value,
        argc: u32,
        expected: CompiledBody<false>,
    ) -> Option<DirectFn> {
        let Value::Object(object) = receiver else {
            return None;
        };
        let (body, cache, facts) = self.machine.code.function_parts(caller.0);
        let record = cache
            .site_records_slice(facts, body.method_sites.len())
            .get(site.index())?
            .get();
        if record.class != SiteRecord::address(&object.class) || record.scope != facts.class() {
            return None;
        }
        let function = match record.outcome {
            SiteOutcome::EnterPlain { function, .. }
            | SiteOutcome::PropGetter { function, .. }
            | SiteOutcome::LeafParam { function, .. }
            | SiteOutcome::LeafInt { function, .. }
            | SiteOutcome::LeafLiteral { function, .. }
            | SiteOutcome::Enter(function) => function,
            _ => return None,
        };
        if (self.machine.classes.has_lazy_objects && object.lazy().is_some())
            || !self.runs_body(function, expected)
            || argc < u32::from(self.machine.code.facts(function).required)
        {
            return None;
        }
        Some(DirectFn(function))
    }

    /// The method that `$receiver->name(...)` prepared by `InitMethodCall`
    /// in `caller` calls with `argc` arguments, when it is a plain PHP
    /// method the caller may call whose canonical body is `expected`
    /// (anything else — `__call`, a native method, a lazy object, too few
    /// arguments — is `None`).
    #[inline(never)]
    pub fn direct_method_named(
        &self,
        caller: DirectFn,
        name: NameId,
        receiver: &Value,
        argc: u32,
        expected: CompiledBody<false>,
    ) -> Option<DirectFn> {
        let Value::Object(object) = receiver else {
            return None;
        };
        if self.machine.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let function = self.machine.direct_named_method(caller.0, name, object)?;
        if !self.runs_body(function, expected)
            || argc < u32::from(self.machine.code.facts(function).required)
        {
            return None;
        }
        Some(DirectFn(function))
    }

    /// The method that the static call (`InitStaticCall`) at `ip` of
    /// `caller` calls, by the file's record of that site for the caller's
    /// scope, when its canonical body is `expected`; how it gets `$this`,
    /// and its called class. `this` and `called` are the caller's.
    #[inline(always)]
    pub fn direct_static(
        &self,
        caller: DirectFn,
        ip: u32,
        (argc, expected): (u32, CompiledBody<false>),
        this: Option<&Value>,
        called: DirectClass,
    ) -> Option<(DirectFn, DirectThis, DirectClass)> {
        let (_, cache, facts) = self.machine.code.function_parts(caller.0);
        let site = cache.static_site(cache.site_position(facts, ip as usize + 1)?)?;
        // A `static::` record (late binding) never matches a plain scope.
        if site.scope != PropSite::scope_bits(facts.class()) {
            return None;
        }
        self.static_target(caller, site.call, (argc, expected), this, called)
    }

    /// [`Self::direct_static`] of a `static::` call (late static binding):
    /// the file's record of the site holds for the caller's scope and the
    /// called class it was made for, which must be the caller's.
    #[inline(always)]
    pub fn direct_late_static(
        &self,
        caller: DirectFn,
        ip: u32,
        (argc, expected): (u32, CompiledBody<false>),
        this: Option<&Value>,
        called: DirectClass,
    ) -> Option<(DirectFn, DirectThis, DirectClass)> {
        let (_, cache, facts) = self.machine.code.function_parts(caller.0);
        let site = cache.static_site(cache.site_position(facts, ip as usize + 1)?)?;
        let late = self.called_class(caller, this, called)?;
        if site.scope != PropSite::scope_bits(facts.class()) | StaticSite::LATE
            || site.call.called != late
        {
            return None;
        }
        self.static_target(caller, site.call, (argc, expected), this, called)
    }

    #[inline(always)]
    fn static_target(
        &self,
        caller: DirectFn,
        call: crate::unit_caches::StaticCallCache,
        (argc, expected): (u32, CompiledBody<false>),
        this: Option<&Value>,
        called: DirectClass,
    ) -> Option<(DirectFn, DirectThis, DirectClass)> {
        if !self.runs_body(call.function, expected)
            || argc < u32::from(self.machine.code.facts(call.function).required)
        {
            return None;
        }
        Some(match call.mode {
            StaticCallMode::Static => (
                DirectFn(call.function),
                DirectThis::None,
                DirectClass(call.called),
            ),
            // `self::f()` / `parent::f()` of a static method passes the
            // caller's called class on.
            StaticCallMode::Forward => {
                let forwarded = self
                    .called_class(caller, this, called)
                    .unwrap_or(call.called);
                (
                    DirectFn(call.function),
                    DirectThis::None,
                    DirectClass(forwarded),
                )
            }
            StaticCallMode::Instance => (DirectFn(call.function), DirectThis::Caller, called),
        })
    }

    /// The PHP function that the `InitCall` of `symbol` at `ip` of `caller`
    /// calls, by the file's record of that name (and, for an unqualified
    /// name in a namespace, of that site), when its canonical body is
    /// `expected` and `argc` arguments are enough. A name not linked yet,
    /// a native function or a site that bound another function: `None`.
    #[inline(always)]
    pub fn direct_named(
        &self,
        caller: DirectFn,
        (symbol, ip): (SymbolId, u32),
        (argc, expected): (u32, CompiledBody<false>),
    ) -> Option<DirectFn> {
        let (_, cache, facts) = self.machine.code.function_parts(caller.0);
        let calls = cache.named_calls()?;
        let link = calls.links.get(symbol.index())?.get();
        if link.per_site
            && !cache
                .site_position(facts, ip as usize + 1)
                .is_some_and(|at| calls.is_bound(at))
        {
            return None;
        }
        let NamedTarget::Php(function) = link.target else {
            return None;
        };
        if !self.runs_body(function, expected)
            || argc < u32::from(self.machine.code.facts(function).required)
        {
            return None;
        }
        Some(DirectFn(function))
    }

    /// A call by name of a built-in that only reads (`class_uses($class)`,
    /// `method_exists($object, 'name')`, `spl_object_id($this)`, or a pure
    /// one such as `is_null($value)` reached through a namespace's
    /// fallback): its value, when the file's record of the name (and, for
    /// an unqualified name in a namespace, of the site of the `InitCall` at
    /// `ip`) links that built-in and it answers `args` from the class
    /// table or the values alone. A name not linked yet, a PHP function, a
    /// class to autoload, a conversion or a diagnostic: `None`.
    #[inline(never)]
    pub fn direct_named_native(
        &self,
        caller: DirectFn,
        (symbol, ip): (SymbolId, u32),
        args: &[Option<Value>],
    ) -> Option<Value> {
        use crate::calls::call_state::CallTarget;
        use crate::calls::callback_binding::ArgumentBinding;
        use crate::calls::pending::LinkedFunction;
        use crate::intrinsics::Intrinsic;

        if args.iter().any(Option::is_none) {
            return None;
        }
        let (_, cache, facts) = self.machine.code.function_parts(caller.0);
        let calls = cache.named_calls()?;
        let link = calls.links.get(symbol.index())?.get();
        let after = ip as usize + 1;
        if link.per_site
            && !cache
                .site_position(facts, after)
                .is_some_and(|at| calls.is_bound(at))
        {
            return None;
        }
        match link.target {
            NamedTarget::Native(id, _) => {
                let entry = self.machine.registry.function_at(id)?;
                let pure = crate::calls::sync_native::PureNative::for_name(entry.name)?;
                // Only by-value parameters, as the pure built-ins have.
                if args.len() > entry.params.len()
                    || entry.params[..args.len()]
                        .iter()
                        .any(|param| param.by_ref || param.variadic)
                {
                    return None;
                }
                crate::calls::fast_natives::eval_pure_native(pure, args)
            }
            NamedTarget::Other | NamedTarget::Diverged => {
                let function = self
                    .machine
                    .linked_at((caller.0, after), symbol, |linked| match linked {
                        LinkedFunction::Other(callee)
                            if matches!(
                                callee.argument_binding,
                                ArgumentBinding::Caller | ArgumentBinding::Frameless
                            ) =>
                        {
                            match callee.target {
                                CallTarget::Intrinsic(Intrinsic::Class(function)) => Some(function),
                                _ => None,
                            }
                        }
                        _ => None,
                    })
                    .flatten()?;
                self.machine.plain_class_answer(function, args)
            }
            NamedTarget::Unknown | NamedTarget::Php(_) => None,
        }
    }

    /// `$receiver->name(...)` at method site `site` of `function`, when
    /// the receiver's class has the public native instance method `name`
    /// itself and its direct handler only reads and takes `args` as they
    /// are (`$cache->offsetExists($model)` on a `WeakMap`,
    /// `$date->format('Y')` on a `DateTime`): the handler's value. A PHP
    /// method, `__call`, a lazy object, a conversion or a handler that
    /// declines restarts.
    #[inline(never)]
    pub fn direct_native_method(
        &self,
        function: DirectFn,
        site: MethodSiteId,
        receiver: &Value,
        args: &[Option<Value>],
    ) -> Option<Value> {
        let Value::Object(object) = receiver else {
            return None;
        };
        if self.machine.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let (body, _, _) = self.machine.code.function_parts(function.0);
        let method = body.method_sites.get(site.index())?.method;
        let name = self
            .machine
            .code
            .unit(function.0)
            .names
            .get(method.index())?
            .as_str();
        let class = self.machine.classes.for_object(object)?;
        let found = if name.bytes().any(|byte| byte.is_ascii_uppercase()) {
            class.methods.get(&name.to_ascii_lowercase())
        } else {
            class.methods.get(name)
        }?;
        let crate::classes::MethodBody::Native(entry) = &found.body else {
            return None;
        };
        let direct = entry.direct?;
        let required = entry.params.iter().filter(|param| !param.optional).count();
        if !entry.direct_reads_only
            || found.is_static
            || found.is_abstract
            || found.visibility != phera_bytecode::Visibility::Public
            || args.len() < required
            || args.len() > entry.params.len()
            || args.iter().any(Option::is_none)
            || !crate::calls::native_signature::accepts_direct(entry.params, args)
        {
            return None;
        }
        direct(object, args)
    }

    /// `parent::format($f)` or `self::name()` of a native method on `$this`
    /// (`class` and `method` are symbols of `function`'s file): the value
    /// of the method's direct handler, when the method is a public instance
    /// method whose handler only reads (`MethodEntry::direct_reads_only`)
    /// and takes `args` as they are. Anything else, and a handler that
    /// declines, restarts.
    #[inline(never)]
    pub fn direct_parent_native(
        &self,
        function: DirectFn,
        (class, method): (SymbolId, SymbolId),
        this: Option<&Value>,
        args: &[Option<Value>],
    ) -> Option<Value> {
        let Some(Value::Object(object)) = this else {
            return None;
        };
        if self.machine.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let symbols = &self.machine.code.unit(function.0).symbols;
        let written = symbols.get(class.index())?.written.as_str();
        let scope = self.machine.classes.class(self.scope_class(function)?);
        let target: &Class = if written.eq_ignore_ascii_case("parent") {
            scope.parent.as_deref()?
        } else if written.eq_ignore_ascii_case("self") {
            scope
        } else {
            return None;
        };
        let name = symbols.get(method.index())?.name.as_str();
        let found = if name.bytes().any(|byte| byte.is_ascii_uppercase()) {
            target.methods.get(&name.to_ascii_lowercase())
        } else {
            target.methods.get(name)
        }?;
        let crate::classes::MethodBody::Native(entry) = &found.body else {
            return None;
        };
        let direct = entry.direct?;
        let required = entry.params.iter().filter(|param| !param.optional).count();
        if !entry.direct_reads_only
            || found.is_static
            || found.is_abstract
            || found.visibility != phera_bytecode::Visibility::Public
            || args.len() < required
            || args.len() > entry.params.len()
            || args.iter().any(Option::is_none)
            || !crate::calls::native_signature::accepts_direct(entry.params, args)
        {
            return None;
        }
        direct(object, args)
    }

    /// Function `function` of the caller's file (a `CallDirect`), when its
    /// canonical body is `expected` and `argc` arguments are enough.
    #[inline(always)]
    pub fn direct_function(
        &self,
        caller: DirectFn,
        function: FunctionId,
        argc: u32,
        expected: CompiledBody<false>,
    ) -> Option<DirectFn> {
        let first = self.machine.code.facts(caller.0).unit_first;
        let target = FunctionIndex(first.0.checked_add(function.0)?.checked_add(1)?);
        if !self.runs_body(target, expected)
            || argc < u32::from(self.machine.code.facts(target).required)
        {
            return None;
        }
        Some(DirectFn(target))
    }

    // -------------------------------------------------------------------------
    // Inside a direct body
    // -------------------------------------------------------------------------

    /// Whether argument `value` passes parameter `index` of `function` as
    /// it is (an `int` for a `float` becomes that float, as PHP converts
    /// it under `strict_types` too). Any other conversion, and its
    /// diagnostics, are the canonical call's.
    #[inline(always)]
    pub fn direct_param(&self, function: DirectFn, index: usize, value: &mut Value) -> bool {
        self.machine.accepts_argument(function.0, index, value)
            || self
                .machine
                .accepts_on_second_look(function.0, index, value)
    }

    /// [`Self::direct_param`] of a borrowed parameter, which cannot change:
    /// the value passes as it is, or the form restarts (`phera-native-gen`
    /// borrows no parameter whose type an integer would widen to `float`).
    #[inline(always)]
    pub fn direct_param_ref(&self, function: DirectFn, index: usize, value: &Value) -> bool {
        self.machine.accepts_argument(function.0, index, value)
            || (matches!(value, Value::Object(_))
                && self
                    .machine
                    .accepts_object_argument(function.0, index, value))
    }

    /// Whether `value` passes the declared type `ty` of `function` as it is
    /// (a parameter's default value).
    #[inline(never)]
    pub fn direct_check_type(&self, function: DirectFn, ty: TypeId, value: &mut Value) -> bool {
        let Some(declared) = self.machine.code.unit(function.0).types.get(ty.index()) else {
            return false;
        };
        if let Some(float) = crate::types::widen_int_to_float(value, declared.mask) {
            *value = float;
            return true;
        }
        crate::types::accepts_as_is(value, declared)
    }

    /// Whether `value` passes the declared return type of `function` as it
    /// is (or as the float an `int` becomes).
    #[inline(always)]
    pub fn direct_return(&self, function: DirectFn, value: &mut Value) -> bool {
        let Some(mask) = self.machine.code.facts(function.0).return_mask else {
            return true;
        };
        if return_fits(mask, value) {
            return true;
        }
        match crate::types::widen_int_to_float(value, mask) {
            Some(float) => {
                *value = float;
                true
            }
            None => false,
        }
    }

    /// Unit constant `constant` of `function`'s file.
    #[inline(never)]
    pub fn direct_const(&self, function: DirectFn, constant: ConstId) -> Option<Value> {
        self.machine
            .code
            .cache(function.0)
            .constants
            .get(constant.index())
            .cloned()
    }

    /// The class scope (`self::`) of `function`.
    #[inline(always)]
    fn scope_class(&self, function: DirectFn) -> Option<ClassIndex> {
        self.machine.code.facts(function.0).class()
    }

    /// The called class (`static::`) of a direct form running as
    /// `function` with `this` and `called`: the stored one, else the class
    /// of `$this`, else the class scope.
    #[inline(always)]
    fn called_class(
        &self,
        function: DirectFn,
        this: Option<&Value>,
        called: DirectClass,
    ) -> Option<ClassIndex> {
        if let Some(Value::Object(object)) = this {
            return object
                .class
                .as_any()
                .downcast_ref::<Class>()
                .map(|class| class.index);
        }
        if called.0 != ClassIndex::INVALID {
            return Some(called.0);
        }
        self.scope_class(function)
    }

    /// Whether the `GuardBuiltin` at `ip` of `function` found the global
    /// built-in when its site first ran: the built-in's own instruction
    /// follows. A site that has not run yet, or that found a function of
    /// the namespace, restarts (the canonical call fills the site).
    #[inline(always)]
    pub fn direct_builtin(&self, function: DirectFn, ip: u32) -> bool {
        // The VM keys the site by the position after the instruction.
        self.machine
            .code
            .read_site(function.0, ip as usize + 1, |site| {
                matches!(
                    *site,
                    CachedSite::BuiltinGuard(crate::builtin_guards::Resolution::Builtin)
                )
            })
            .unwrap_or(false)
    }

    /// `$value instanceof Name` (symbol `class` of `function`'s file), for
    /// a resolved name: no autoloading, as in PHP; a name no class of the
    /// request has answers `false`.
    #[inline(never)]
    pub fn direct_instance_of(
        &self,
        function: DirectFn,
        class: SymbolId,
        (this, called): (Option<&Value>, DirectClass),
        value: &Value,
    ) -> Option<bool> {
        if !matches!(value, Value::Object(_)) {
            return (!value.is_reference()).then_some(false);
        }
        let scope = self.scope_class(function);
        let called = self.called_class(function, this, called);
        self.machine
            .direct_instance_of(function.0, class, value, (scope, called))
    }

    /// `SOME_CONSTANT` (symbol `constant` of `function`'s file) that this
    /// site read before, while no constant has been defined since.
    #[inline(never)]
    pub fn direct_constant(&self, function: DirectFn, constant: SymbolId) -> Option<Value> {
        self.machine
            .code
            .cache(function.0)
            .known_constant(constant.index(), self.machine.constant_epoch)
    }

    /// `Foo::class`, `self::class`, `static::class`, `parent::class`.
    #[inline(never)]
    pub fn direct_class_name(
        &self,
        function: DirectFn,
        class: SymbolId,
        (this, called): (Option<&Value>, DirectClass),
    ) -> Option<Value> {
        let scope = self.scope_class(function);
        let called = self.called_class(function, this, called);
        self.machine
            .direct_class_name(function.0, class, scope, called)
    }

    /// `Foo::BAR` (and `self::`, `parent::`, `static::`) when the constant
    /// is ready: evaluated, visible, not deprecated.
    #[inline(never)]
    pub fn direct_class_constant(
        &self,
        function: DirectFn,
        (class, name): (SymbolId, NameId),
        (this, called): (Option<&Value>, DirectClass),
    ) -> Option<Value> {
        let scope = self.scope_class(function);
        let called = self.called_class(function, this, called);
        self.machine
            .direct_named_class_constant(function.0, (class, name), scope, called)
    }

    /// `static::BAR`, `$class::BAR`, `$object::BAR` and `$object::class`,
    /// with the class value `class` already computed: a ready constant of
    /// a declared class.
    #[inline(never)]
    pub fn direct_class_constant_of(
        &self,
        function: DirectFn,
        class: &Value,
        name: NameId,
        (this, called): (Option<&Value>, DirectClass),
    ) -> Option<Value> {
        if class.is_reference() {
            return None;
        }
        let scope = self.scope_class(function);
        let called = self.called_class(function, this, called);
        self.machine
            .direct_class_constant_of(function.0, class, name, (scope, called))
    }

    /// `Foo::$bar[$k1]...` (and `self::`, `parent::`, `static::`) that
    /// `path` of `function` names, with the keys already evaluated: a read
    /// (`quiet == false`) gives an element that is there; a quiet read
    /// (`??`, `isset`, `empty`) null for a missing one. A property not
    /// declared, not visible or not initialized yet restarts.
    #[inline(never)]
    pub fn direct_static_prop(
        &self,
        function: DirectFn,
        path: PathId,
        (this, called): (Option<&Value>, DirectClass),
        keys: &[&Value],
        quiet: bool,
    ) -> Option<Value> {
        let scope = self.scope_class(function);
        let called = self.called_class(function, this, called);
        let root = self
            .machine
            .direct_static_root(function.0, path, scope, called)?;
        if keys.is_empty() {
            return Some(root);
        }
        elements(&root, keys, quiet)
    }

    /// `BindStatic` (`static $formats = [...];`) of a static variable that
    /// already has a value: a copy of it. The function's first run, which
    /// computes the initial value, restarts. Only a static whose local the
    /// form never writes is read this way (`phera-native-gen` checks).
    #[inline(never)]
    pub fn direct_static_var(&self, function: DirectFn, variable: StaticId) -> Option<Value> {
        self.machine.direct_static_value(function.0, variable)
    }

    /// `CallNativeDirect` of a pure built-in (`str_contains`, `substr`,
    /// `in_array`, `implode`...) with `args`, when the built-in answers
    /// them without a diagnostic or a conversion.
    #[inline(always)]
    pub fn direct_native(
        &self,
        function: DirectFn,
        native: SymbolId,
        args: &[Option<Value>],
    ) -> Option<Value> {
        self.machine.direct_pure_native(function.0, native, args)
    }

    /// `in_array($needle, [...literal...], $strict)` against unit constant
    /// `haystack` of `function`'s file.
    #[inline(never)]
    pub fn direct_in_literal(
        &self,
        function: DirectFn,
        haystack: ConstId,
        needle: &Value,
        strict: bool,
    ) -> Option<bool> {
        let Some(Value::Array(values)) = self
            .machine
            .code
            .cache(function.0)
            .constants
            .get(haystack.index())
        else {
            return None;
        };
        if needle.is_reference() {
            return None;
        }
        crate::calls::fast_natives::literal_contains(values, needle, strict)
    }

    /// The single property that `path` of `function` names, read from
    /// `object` through the path's property site: a declared property that
    /// the function's scope reads directly and that holds a value. An
    /// uninitialized or unset property, a hook, `__get`, a lazy object or a
    /// site not filled yet for this class: `None`.
    #[inline(never)]
    pub fn direct_prop(&self, function: DirectFn, path: PathId, object: &Value) -> Option<Value> {
        let Value::Object(object) = object else {
            return None;
        };
        let slot = self.direct_prop_slot(function, path, object)?.0;
        match object.read_slot_fast(slot) {
            SlotRead::Int(integer) => Some(Value::Int(integer)),
            SlotRead::Float(float) => Some(Value::Float(float)),
            SlotRead::Value(value) => Some(value),
            SlotRead::Missing | SlotRead::Slow => None,
        }
    }

    /// The elements `$object->property[$k1][$k2]...` that `path` of
    /// `function` names, with the keys already evaluated. A read
    /// (`quiet == false`) gives an element that is there; a quiet read
    /// (`??`, `isset`, `empty`) gives null for a missing one, as the
    /// interpreter's fast read does.
    #[inline(never)]
    pub fn direct_elements(
        &self,
        function: DirectFn,
        path: PathId,
        object: &Value,
        keys: &[&Value],
        quiet: bool,
    ) -> Option<Value> {
        let Value::Object(object) = object else {
            return None;
        };
        let (slot, flags) = self.direct_prop_slot(function, path, object)?;
        let quiet_null = quiet && (flags & PropSite::PROP_QUIET_NULL) != 0;
        object
            .with_properties(|properties| match properties.slot_entry_fast(slot)? {
                Some(root) => elements(root, keys, quiet),
                None => quiet_null.then_some(Value::Null),
            })
            .flatten()
    }

    /// The slot and flags of the property site of `path` for `object`.
    #[inline(always)]
    fn direct_prop_slot(
        &self,
        function: DirectFn,
        path: PathId,
        object: &phera_value::Object,
    ) -> Option<(usize, u32)> {
        let (body, cache, facts) = self.machine.code.function_parts(function.0);
        let site = cache
            .prop_sites_slice(facts, body.paths.len())
            .get(path.index())?
            .get();
        let expected = PropSite::scope_bits(facts.class()) | PropSite::PROP_READABLE;
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE)) != expected
            || (self.machine.classes.has_lazy_objects && object.lazy().is_some())
        {
            return self.direct_prop_resolve(function, path, object);
        }
        Some((site.slot as usize, site.scope_flags))
    }

    /// [`Self::direct_prop_slot`] for an object the site does not describe
    /// (an empty site, a subclass redeclaring the property, receivers of
    /// several classes): the site is filled for the object's class, as the
    /// canonical code fills it, and used when it says the property is a
    /// plain readable one.
    #[cold]
    #[inline(never)]
    fn direct_prop_resolve(
        &self,
        function: DirectFn,
        path: PathId,
        object: &phera_value::Object,
    ) -> Option<(usize, u32)> {
        if self.machine.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let scope = self.machine.code.facts(function.0).class();
        let site = self
            .machine
            .fill_prop_site(function.0, path, object, scope)?;
        if site.scope_flags & PropSite::PROP_READABLE == 0 {
            return None;
        }
        Some((site.slot as usize, site.scope_flags))
    }

    // -------------------------------------------------------------------------
    // Property writes (committed effects)
    // -------------------------------------------------------------------------

    /// The write of `value` into the single property that `path` of
    /// `function` names on `object`, checked and not yet made: a declared
    /// property this scope may write plainly (no hook, not readonly, no
    /// asymmetric visibility), through the path's property site, whose
    /// type takes `value` as it is (an `int` for a `float` property becomes
    /// that float), in a slot that holds no PHP reference and is filled or
    /// may be. That is exactly what the interpreter's `AssignProp` writes
    /// in place; anything else is `None` and the form restarts with
    /// nothing written. [`commit_prop`] then makes the write, which cannot
    /// fail: so a form can check several writes before it makes any.
    #[inline(never)]
    pub fn direct_prop_write(
        &self,
        function: DirectFn,
        path: PathId,
        object: &Value,
        value: &Value,
    ) -> Option<PropWrite> {
        let Value::Object(object) = object else {
            return None;
        };
        let (body, cache, facts) = self.machine.code.function_parts(function.0);
        let mut site = cache
            .prop_sites_slice(facts, body.paths.len())
            .get(path.index())?
            .get();
        let expected = PropSite::scope_bits(facts.class()) | PropSite::PROP_WRITABLE;
        if self.machine.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE)) != expected
        {
            site = self.direct_prop_write_resolve(function, path, object)?;
        }
        let untyped = site.scope_flags & PropSite::PROP_UNTYPED != 0;
        let stored = match value {
            Value::Reference(_) => return None,
            Value::Int(integer) => {
                if untyped || site.scope_flags & PropSite::PROP_ALLOWS_INT != 0 {
                    Value::Int(*integer)
                } else if site.type_mask.intersects(phera_bytecode::TypeMask::FLOAT) {
                    Value::Float(*integer as f64)
                } else {
                    return None;
                }
            }
            Value::Float(float) => {
                if untyped || site.type_mask.intersects(phera_bytecode::TypeMask::FLOAT) {
                    Value::Float(*float)
                } else {
                    return None;
                }
            }
            other => {
                if !untyped
                    && !site.type_mask.intersects(crate::types::own_type(other))
                    && !self.class_typed_accepts(site, object, other)
                {
                    return None;
                }
                crate::fast::duplicate(other)
            }
        };
        let slot = site.slot as usize;
        let fill = site.scope_flags & PropSite::PROP_FILLS_MISSING != 0;
        let writable = object
            .with_properties(|properties| match properties.slot_entry_fast(slot) {
                Some(Some(Value::Reference(_))) | None => false,
                Some(Some(_)) => true,
                Some(None) => fill,
            })
            .unwrap_or(false);
        if !writable {
            discard(stored);
            return None;
        }
        Some(PropWrite {
            slot,
            fill,
            value: stored,
        })
    }

    /// Whether the class-typed property of `site` on `object` takes object
    /// `value` by its class (`private ?WrapperClock $clock`), as the typed
    /// loop checks it.
    #[inline(never)]
    fn class_typed_accepts(
        &self,
        site: PropSite,
        object: &phera_value::Object,
        value: &Value,
    ) -> bool {
        if site.scope_flags & PropSite::PROP_HAS_CLASS_TYPE == 0 {
            return false;
        }
        let Value::Object(value) = value else {
            return false;
        };
        let (Some(value_class), Some(owner)) = (
            value.class.as_any().downcast_ref::<Class>(),
            object.class.as_any().downcast_ref::<Class>(),
        ) else {
            return false;
        };
        owner.property_table().allows_object_class(
            site.slot as usize,
            value_class,
            &*self.machine.classes,
        )
    }

    /// [`Self::direct_prop_write`] for an object the site does not describe:
    /// the site is filled for the object's class, as the canonical code
    /// fills it, and used when it says the property is plainly writable.
    #[cold]
    #[inline(never)]
    fn direct_prop_write_resolve(
        &self,
        function: DirectFn,
        path: PathId,
        object: &phera_value::Object,
    ) -> Option<PropSite> {
        let scope = self.machine.code.facts(function.0).class();
        let site = self
            .machine
            .fill_prop_site(function.0, path, object, scope)?;
        (site.scope_flags & PropSite::PROP_WRITABLE != 0).then_some(site)
    }

    /// `$object->property = $value` in one step: [`Self::direct_prop_write`],
    /// then [`commit_prop`].
    #[inline(always)]
    pub fn direct_assign_prop(
        &self,
        function: DirectFn,
        path: PathId,
        object: &Value,
        value: &Value,
    ) -> Option<()> {
        let write = self.direct_prop_write(function, path, object, value)?;
        commit_prop(object, write);
        Some(())
    }
}

/// A checked property write ([`NativeAotCtx::direct_prop_write`]) that
/// [`commit_prop`] makes.
pub struct PropWrite {
    slot: usize,
    fill: bool,
    value: Value,
}

/// Makes a write [`NativeAotCtx::direct_prop_write`] checked, on the same
/// object. Nothing between the check and this runs PHP code (no destructor
/// runs outside the guarded loop, the only loop direct forms run in), and a
/// write changes only its own slot, so the slot still takes the value.
/// The old value is let go of here.
#[inline(never)]
pub fn commit_prop(object: &Value, write: PropWrite) {
    let Value::Object(object) = object else {
        return;
    };
    match object.write_slot_plain_fast(write.slot, write.value, write.fill) {
        Ok(old) => discard_option(old),
        Err(value) => {
            debug_assert!(false, "a checked property write failed");
            discard(value);
        }
    }
}

/// `$value[$k1][$k2]...` of an array, for integer and string keys.
#[inline(never)]
fn elements(root: &Value, keys: &[&Value], quiet: bool) -> Option<Value> {
    let mut current = root;
    for key in keys {
        match current {
            Value::Array(array) => match lookup(array, key)? {
                Some(Value::Reference(_)) => return None,
                Some(element) => current = element,
                None if quiet => return Some(Value::Null),
                None => return None,
            },
            Value::Null if quiet => return Some(Value::Null),
            _ => return None,
        }
    }
    if current.is_reference() {
        return None;
    }
    Some(current.clone())
}

/// The element of `array` at an integer or string `key` (`Some(None)`
/// when there is none); `None` for any other kind of key.
#[inline(always)]
fn lookup<'a>(array: &'a PhpArray, key: &Value) -> Option<Option<&'a Value>> {
    Some(match key {
        Value::Int(integer) => array.get_int(*integer),
        Value::InternedStr(string) => array.get_interned(string),
        Value::String(string) => array.get_str(string),
        _ => return None,
    })
}

// -----------------------------------------------------------------------------
// Values on the Rust stack
// -----------------------------------------------------------------------------

/// Writes `value` into a local, releasing what it held out of line.
#[inline(always)]
pub fn set(slot: &mut Option<Value>, value: Value) {
    let old = slot.replace(value);
    if crate::fast::holds_plain(&old) {
        std::mem::forget(old);
    } else {
        super::values::release(old);
    }
}

/// Empties a local, releasing what it held out of line.
#[inline(always)]
pub fn clear(slot: &mut Option<Value>) {
    let old = slot.take();
    if crate::fast::holds_plain(&old) {
        std::mem::forget(old);
    } else {
        super::values::release(old);
    }
}

/// Lets go of a value, releasing it out of line.
#[inline(always)]
pub fn discard(value: Value) {
    let value = Some(value);
    if crate::fast::holds_plain(&value) {
        std::mem::forget(value);
    } else {
        super::values::release(value);
    }
}

/// Moves a value out of a local, which is then empty.
#[inline(always)]
pub fn take(slot: &mut Option<Value>) -> Option<Value> {
    slot.take()
}

/// A copy of a value, as an assignment or a by-value send makes it.
#[inline(always)]
pub fn copy(value: &Value) -> Value {
    crate::fast::duplicate(value)
}

// -----------------------------------------------------------------------------
// Arrays in locals
// -----------------------------------------------------------------------------
//
// A direct form's locals are Rust locals: writing an array one holds is a
// copy-on-write change of that local alone (a shared array is separated
// first), which nobody else sees, so a restart after it is as exact as one
// before it. The writes below are the interpreter's in-place ones; anything
// they do not take (a key other than an integer or a string, an element
// that is a PHP reference, a local that holds no array, the next index
// already used) restarts.

/// `[]` or the start of an array literal with room for `capacity` elements.
#[inline(always)]
pub fn new_array(capacity: u16) -> Value {
    crate::arrays::new_array(capacity)
}

/// `ArraySet` of an array literal under construction: `[$key => $value]`.
#[inline(never)]
pub fn array_set(array: &mut Option<Value>, key: &Value, value: &Value) -> Option<()> {
    let key = match key {
        Value::Int(integer) => phera_value::ArrayKey::Int(*integer),
        Value::InternedStr(string) => match string.numeric_key() {
            Some(integer) => phera_value::ArrayKey::Int(integer),
            None => phera_value::ArrayKey::Interned(string),
        },
        Value::String(string) => phera_value::ArrayKey::from_string(string.clone()),
        _ => return None,
    };
    if value.is_reference() {
        return None;
    }
    let Some(Value::Array(target)) = array else {
        return None;
    };
    discard_option(std::rc::Rc::make_mut(target).insert(key, value.clone()));
    Some(())
}

/// `ArrayPush` of an array literal under construction: `[$value]`.
#[inline(never)]
pub fn array_push(array: &mut Option<Value>, value: &Value) -> Option<()> {
    if value.is_reference() {
        return None;
    }
    let Some(Value::Array(target)) = array else {
        return None;
    };
    std::rc::Rc::make_mut(target).push(value.clone()).ok()?;
    Some(())
}

/// `$local[] = $value` (`AppendLocal`) of an array local.
#[inline(never)]
pub fn append(local: &mut Option<Value>, value: &Value) -> Option<()> {
    if value.is_reference() {
        return None;
    }
    let Some(Value::Array(target)) = local else {
        return None;
    };
    std::rc::Rc::make_mut(target)
        .push(crate::fast::duplicate(value))
        .ok()?;
    Some(())
}

/// `$local[$key] = $value` (`AssignPath` of one index) of an array local.
#[inline(never)]
pub fn assign_index(local: &mut Option<Value>, key: &Value, value: &Value) -> Option<()> {
    if value.is_reference() {
        return None;
    }
    let Some(Value::Array(target)) = local else {
        return None;
    };
    match crate::calls::fast_element_writes::write_local_index(
        target,
        key,
        crate::fast::duplicate(value),
    ) {
        Ok(old) => {
            discard_option(old);
            Some(())
        }
        Err(value) => {
            discard(value);
            None
        }
    }
}

/// `lhs <op> rhs` when it raises nothing: integers and floats inline, any
/// other plain operands out of line.
#[inline(always)]
pub fn binary(op: BinaryOp, lhs: &Value, rhs: &Value) -> Option<Value> {
    if let (Value::Int(left), Value::Int(right)) = (lhs, rhs) {
        let (left, right) = (*left, *right);
        let value = match op {
            BinaryOp::Add => Value::Int(left.checked_add(right)?),
            BinaryOp::Subtract => Value::Int(left.checked_sub(right)?),
            BinaryOp::Multiply => Value::Int(left.checked_mul(right)?),
            BinaryOp::Less => Value::Bool(left < right),
            BinaryOp::LessEqual => Value::Bool(left <= right),
            BinaryOp::Greater => Value::Bool(left > right),
            BinaryOp::GreaterEqual => Value::Bool(left >= right),
            BinaryOp::Equal | BinaryOp::Identical => Value::Bool(left == right),
            BinaryOp::NotEqual | BinaryOp::NotIdentical => Value::Bool(left != right),
            _ => return binary_general(op, lhs, rhs),
        };
        return Some(value);
    }
    binary_general(op, lhs, rhs)
}

#[inline(never)]
fn binary_general(op: BinaryOp, lhs: &Value, rhs: &Value) -> Option<Value> {
    if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
        && let Some(same) = crate::fast::identity_condition(lhs, rhs)
    {
        return Some(Value::Bool(same == (op == BinaryOp::Identical)));
    }
    crate::fast_values::plain_binary(op, lhs, rhs)
}

/// Whether `lhs <op> rhs` holds, when deciding it raises nothing.
#[inline(always)]
pub fn holds(op: BinaryOp, lhs: &Value, rhs: &Value) -> Option<bool> {
    if let (Value::Int(left), Value::Int(right)) = (lhs, rhs) {
        let (left, right) = (*left, *right);
        return Some(match op {
            BinaryOp::Less => left < right,
            BinaryOp::LessEqual => left <= right,
            BinaryOp::Greater => left > right,
            BinaryOp::GreaterEqual => left >= right,
            BinaryOp::Equal | BinaryOp::Identical => left == right,
            BinaryOp::NotEqual | BinaryOp::NotIdentical => left != right,
            _ => return holds_general(op, lhs, rhs),
        });
    }
    holds_general(op, lhs, rhs)
}

#[inline(never)]
fn holds_general(op: BinaryOp, lhs: &Value, rhs: &Value) -> Option<bool> {
    if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
        && let Some(same) = crate::fast::identity_condition(lhs, rhs)
    {
        return Some(same == (op == BinaryOp::Identical));
    }
    crate::fast_values::binary_condition(op, lhs, rhs)
}

/// `<op> value` when it raises nothing.
#[inline(never)]
pub fn unary(op: UnaryOp, value: &Value) -> Option<Value> {
    if op == UnaryOp::Not {
        return Some(Value::Bool(!truthy(value)));
    }
    crate::fast_values::quiet_unary(op, value)
}

/// `(type) value` when the conversion is plain: `(bool)` of anything a
/// condition tests, and the casts that keep a value's kind.
#[inline(never)]
pub fn cast(kind: CastKind, value: &Value) -> Option<Value> {
    Some(match (kind, value) {
        (CastKind::Bool, Value::Object(_) | Value::Resource(_) | Value::Reference(_)) => {
            return None;
        }
        (CastKind::Bool, value) => Value::Bool(truthy(value)),
        (CastKind::Int, Value::Int(integer)) => Value::Int(*integer),
        (CastKind::Int, Value::Bool(boolean)) => Value::Int(i64::from(*boolean)),
        (CastKind::Int, Value::Null) => Value::Int(0),
        (CastKind::Float, Value::Float(float)) => Value::Float(*float),
        (CastKind::Float, Value::Int(integer)) => Value::Float(*integer as f64),
        (CastKind::String, Value::InternedStr(_) | Value::String(_)) => value.clone(),
        _ => return None,
    })
}

/// Whether a value is truthy (`if ($value)`).
#[inline(always)]
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Bool(value) => *value,
        Value::Int(value) => *value != 0,
        Value::Null => false,
        other => to_bool(other),
    }
}

/// Whether a value is null (`$value ?? ...`, `=== null` branches).
#[inline(always)]
pub fn is_null(value: &Value) -> bool {
    matches!(value, Value::Null)
}

/// The integer a `switch` subject holds, for a `match` over integer cases;
/// `None` (unset or anything but an integer) runs the comparisons.
#[inline(always)]
pub fn switch_int(slot: Option<&Value>) -> Option<i64> {
    match slot {
        Some(Value::Int(value)) => Some(*value),
        _ => None,
    }
}

/// The bytes of the string a `switch` subject holds, for a `match` over
/// cases that are not numeric strings (so that `==` is byte equality);
/// `None` runs the comparisons.
#[inline(always)]
pub fn switch_str(slot: Option<&Value>) -> Option<&[u8]> {
    match slot {
        Some(Value::InternedStr(text)) => Some(text.as_bytes()),
        Some(Value::String(text)) => Some(text.as_bytes()),
        _ => None,
    }
}

/// `$local++` and friends of an integer local: the new value goes into the
/// local, the expression's value is the answer. Overflow and anything but
/// an integer are the canonical path's.
#[inline(always)]
pub fn inc_dec(mode: IncDec, slot: &mut Option<Value>) -> Option<Value> {
    let Some(Value::Int(current)) = slot else {
        return None;
    };
    let old = *current;
    let new = match mode {
        IncDec::PreIncrement | IncDec::PostIncrement => old.checked_add(1)?,
        IncDec::PreDecrement | IncDec::PostDecrement => old.checked_sub(1)?,
    };
    *current = new;
    Some(Value::Int(match mode {
        IncDec::PostIncrement | IncDec::PostDecrement => old,
        IncDec::PreIncrement | IncDec::PreDecrement => new,
    }))
}

/// The `$local += delta` of a counting loop's `IncLocalJump` on an
/// integer local, in place. Overflow (PHP's int-to-float promotion) and
/// anything but an integer are the canonical path's.
#[inline(always)]
pub fn step(slot: &mut Option<Value>, delta: i8) -> Option<()> {
    let Some(Value::Int(current)) = slot else {
        return None;
    };
    *current = current.checked_add(i64::from(delta))?;
    Some(())
}

/// `$base[$key]` of an array (or a string offset) in `mode`: a read gives
/// an element that is there, a quiet read null for a missing one.
#[inline(never)]
pub fn index(base: &Value, key: &Value, mode: FetchMode) -> Option<Value> {
    let quiet = match mode {
        FetchMode::Read => false,
        FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty => true,
        FetchMode::Destructure => return None,
    };
    match base {
        Value::Array(array) => match lookup(array, key)? {
            Some(Value::Reference(_)) => None,
            Some(element) => Some(element.clone()),
            None if quiet => Some(Value::Null),
            None => None,
        },
        Value::Null if quiet => Some(Value::Null),
        _ => None,
    }
}

/// The one-argument built-ins that only look at their operand (`strlen`,
/// `count`, `is_*`, `gettype`, `get_class`, `spl_object_id`,
/// `strtolower`): the answer when the built-in raises nothing for it.
#[inline(never)]
pub fn builtin(op: BuiltinUnary, value: &Value) -> Option<Value> {
    if let (BuiltinUnary::GetClass, Value::Object(object)) = (op, value) {
        return Some(Value::from(object.class.name()));
    }
    crate::builtin_calls::builtin_value(op, value)
}

/// `is_string($value)` and the other type checks (`TypeCheck`).
#[inline(always)]
pub fn type_check(mask: TypeMask, value: &Value) -> Option<bool> {
    if value.is_reference() {
        return None;
    }
    Some(mask.intersects(crate::types::own_type(value)))
}

/// `array_key_exists($key, $array)` of an array and an integer, boolean or
/// string key.
#[inline(always)]
pub fn key_exists(key: &Value, array: &Value) -> Option<bool> {
    crate::fast_values::key_exists(key, array)
}

/// A by-value `foreach` over an array on the Rust stack: the array the
/// loop started with (a handle on it, as PHP iterates over a copy) and the
/// position of the current element.
#[derive(Default)]
pub struct Iter {
    array: Option<Value>,
    position: Option<usize>,
    started: bool,
}

impl Iter {
    pub const fn new() -> Self {
        Self {
            array: None,
            position: None,
            started: false,
        }
    }

    /// The next element, as `IterNext` steps to it; `Some(None)` at the end.
    #[inline(always)]
    fn step(&mut self) -> Option<Option<(phera_value::ArrayKey, Value)>> {
        let Some(Value::Array(array)) = &self.array else {
            return None;
        };
        let position = match (self.started, self.position) {
            (true, Some(position)) => array.next_position(position),
            (true, None) => None,
            (false, _) => array.first_position(),
        };
        self.position = position;
        self.started = true;
        let Some((key, value)) = position.and_then(|position| array.entry_at(position)) else {
            return Some(None);
        };
        let value = match value {
            Value::Reference(cell) => crate::fast::duplicate(&*cell.try_borrow().ok()?),
            value => crate::fast::duplicate(value),
        };
        Some(Some((key, value)))
    }
}

/// `IterStart` of a by-value `foreach`: only an array is iterated here
/// (an object, a generator, anything that warns restarts).
#[inline(always)]
pub fn iter_start(iter: &mut Iter, value: &Value) -> Option<()> {
    let Value::Array(_) = value else {
        return None;
    };
    let old = iter.array.replace(crate::fast::duplicate(value));
    iter.position = None;
    iter.started = false;
    if let Some(old) = old {
        discard(old);
    }
    Some(())
}

/// `IterNext`: the next element into `value`; `false` at the end.
#[inline(always)]
pub fn iter_next(iter: &mut Iter, value: &mut Option<Value>) -> Option<bool> {
    match iter.step()? {
        Some((_, element)) => {
            set(value, element);
            Some(true)
        }
        None => Some(false),
    }
}

/// `IterNextKeyed`: the next element into `value` and its key into `key`;
/// `false` at the end.
#[inline(always)]
pub fn iter_next_keyed(
    iter: &mut Iter,
    key: &mut Option<Value>,
    value: &mut Option<Value>,
) -> Option<bool> {
    match iter.step()? {
        Some((index, element)) => {
            set(value, element);
            set(key, Value::from(index));
            Some(true)
        }
        None => Some(false),
    }
}

/// `IterEnd`: lets go of the array.
#[inline(always)]
pub fn iter_end(iter: &mut Iter) {
    if let Some(array) = iter.array.take() {
        discard(array);
    }
}
