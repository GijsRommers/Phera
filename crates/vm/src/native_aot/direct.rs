//! The Rust-stack calling convention of generated code ("direct" bodies)
//! built on `Copy` 8-byte [`VmVal`] handles and request-local `VmHeap` slabs.
//!
//! ```php
//! class Model {
//!     public function getKeyName() { return $this->primaryKey; }
//! }
//! $name = $model->getKeyName();
//! ```
//!
//! Every PHP local, argument, `$this`, and return value in a direct body is an
//! 8-byte `Copy` [`VmVal`] (zero `Drop`, zero `drop_in_place::<Value>`, zero
//! unwind landing pads). Live refcounted handles in `locals: [VmVal; K]` are
//! tracked in a compact bitset `rc_mask: M` (`u64` for `K <= 64`, `[u64; W]`
//! above) and released in one cold `tzcnt`/`blsr` epilogue
//! (`ctx.direct_release(&locals, rc_mask)`) on both normal return and restart.
//!
//! All call arguments (`this`, `a0..aN`) are passed **borrowed** (caller keeps
//! them alive across the call — zero `inc_ref`/`dec_ref` and zero `Lent`!).
//! Return values `Option<VmVal>` are **owned** (`Some(v)` transfers one
//! refcount to the caller; `None` restarts cleanly with nothing leaked).

use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use phera_bytecode::{
    BinaryOp, CastKind, ConstId, FetchMode, FunctionId, IncDec, MethodSiteId, PathId, Reg,
    StaticId, TypeId, UnaryOp,
};
pub use phera_bytecode::{BuiltinUnary, NameId, SymbolId, TypeMask};
pub use phera_value::Value;
use phera_value::{PhpArray, PhpString, SlotRead};

pub use crate::vm_val::VmVal;

use super::{CompiledBody, CompiledExit, NativeAotCtx};
use crate::calls::fast_calls::return_fits_vm;
use crate::calls::prepared_call::CallKind;
use crate::classes::{Class, ClassIndex};
use crate::code_table::FunctionIndex;
use crate::unit_caches::{
    NamedTarget, PropSite, SiteOutcome, SiteRecord, StaticCallMode, StaticSite,
};
use crate::vm_heap::VmHeap;

/// How many direct bodies may nest on the Rust stack, counted together with
/// the canonical bodies below them. A deeper call restarts, and the
/// canonical way runs it without Rust recursion.
pub const MAX_DIRECT_DEPTH: u32 = 64;

/// How many rounds the loops of one direct form call may run, together,
/// besides `foreach` loops (which run once per element).
pub const LOOP_BUDGET: u32 = 1 << 14;

/// Whether a direct form's `CallNativeDirect` of the built-in `name` can
/// finish there.
pub fn is_pure_native(name: &str) -> bool {
    let name = name.trim_start_matches('\\');
    let last = name.rsplit('\\').next().unwrap_or(name);
    [name, last].iter().any(|candidate| {
        crate::calls::sync_native::PureNative::for_name(&candidate.to_ascii_lowercase()).is_some()
    })
}

/// Whether a direct form may call the built-in `name` by name.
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

/// The native methods whose direct handler only reads.
pub const READING_NATIVE_METHODS: &[&str] = &[
    "format",
    "getmicrosecond",
    "getoffset",
    "gettimestamp",
    "offsetexists",
    "offsetget",
];

/// Whether a method call named `name` without a PHP target may be a
/// native method that only reads.
pub fn is_reading_native_method(name: &str) -> bool {
    READING_NATIVE_METHODS
        .iter()
        .any(|method| method.eq_ignore_ascii_case(name))
}

/// The restart tally of one direct form.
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

/// The PHP function a direct body runs as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectFn(FunctionIndex);

/// The called class (`static::`) a direct form runs with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectClass(ClassIndex);

impl DirectClass {
    /// No stored called class: `$this`'s class, else the class scope.
    pub const NONE: Self = Self(ClassIndex::INVALID);

    fn stored(index: Option<ClassIndex>) -> Self {
        Self(index.unwrap_or(ClassIndex::INVALID))
    }
}

/// How a static call (`self::f()`, `parent::f()`, `Foo::f()`) passes `$this`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectThis {
    None,
    /// An instance method called on the caller's `$this`.
    Caller,
}

// -----------------------------------------------------------------------------
// Compact `Copy` RC bitset for direct-body stack locals (`u64` or `[u64; N]`)
// -----------------------------------------------------------------------------

/// Bitset tracking which slots in a direct body's `locals: [VmVal; K]` hold
/// refcounted `VmHeap` handles.
pub trait DirectMask: Copy {
    fn is_zero(self) -> bool;
    fn set_bit(&mut self, idx: usize);
    fn clear_bit(&mut self, idx: usize);
    fn release_into(self, locals: &[VmVal], heap: &mut VmHeap);
}

impl DirectMask for u64 {
    #[inline(always)]
    fn is_zero(self) -> bool {
        self == 0
    }

    #[inline(always)]
    fn set_bit(&mut self, idx: usize) {
        *self |= 1u64 << idx;
    }

    #[inline(always)]
    fn clear_bit(&mut self, idx: usize) {
        *self &= !(1u64 << idx);
    }

    #[inline(always)]
    fn release_into(self, locals: &[VmVal], heap: &mut VmHeap) {
        let mut mask = self;
        while mask != 0 {
            let bit = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            let val = locals[bit];
            if val.is_rc() {
                heap.dec_ref_rc(val);
            }
        }
    }
}

impl<const N: usize> DirectMask for [u64; N] {
    #[inline(always)]
    fn is_zero(self) -> bool {
        let mut acc = 0u64;
        for w in self {
            acc |= w;
        }
        acc == 0
    }

    #[inline(always)]
    fn set_bit(&mut self, idx: usize) {
        self[idx >> 6] |= 1u64 << (idx & 63);
    }

    #[inline(always)]
    fn clear_bit(&mut self, idx: usize) {
        self[idx >> 6] &= !(1u64 << (idx & 63));
    }

    #[inline(always)]
    fn release_into(self, locals: &[VmVal], heap: &mut VmHeap) {
        for (word_idx, mut mask) in self.into_iter().enumerate() {
            let base = word_idx << 6;
            while mask != 0 {
                let bit = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let val = locals[base + bit];
                if val.is_rc() {
                    heap.dec_ref_rc(val);
                }
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Inline `Copy` slot operations (zero `drop_in_place::<Value>`)
// -----------------------------------------------------------------------------

/// Reads a defined `VmVal` (returns `None` on `UNDEF` to restart).
#[inline(always)]
pub fn read(val: VmVal) -> Option<VmVal> {
    val.is_defined().then_some(val)
}

/// Stores an owned `VmVal` into `locals[idx]`, updating `rc_mask` and
/// releasing any previous RC occupant out of line.
#[inline(always)]
pub fn set_slot<const G: bool, M: DirectMask>(
    ctx: &mut NativeAotCtx<'_, '_, G>,
    locals: &mut [VmVal],
    rc_mask: &mut M,
    idx: usize,
    val: VmVal,
) {
    let old = locals[idx];
    locals[idx] = val;
    if !val.is_rc() && !old.is_rc() {
        return;
    }
    ctx.direct_update_rc(rc_mask, idx, old, val);
}

/// Clears `locals[idx]` to `VmVal::UNDEF`, releasing any RC occupant.
#[inline(always)]
pub fn clear_slot<const G: bool, M: DirectMask>(
    ctx: &mut NativeAotCtx<'_, '_, G>,
    locals: &mut [VmVal],
    rc_mask: &mut M,
    idx: usize,
) {
    let old = locals[idx];
    locals[idx] = VmVal::UNDEF;
    if old.is_rc() {
        ctx.direct_clear_rc(rc_mask, idx, old);
    }
}

/// Moves an owned `VmVal` out of `locals[idx]` (zero RC traffic!).
#[inline(always)]
pub fn take_slot<M: DirectMask>(
    locals: &mut [VmVal],
    rc_mask: &mut M,
    idx: usize,
) -> Option<VmVal> {
    let val = locals[idx];
    if val.is_undef() {
        return None;
    }
    locals[idx] = VmVal::UNDEF;
    if val.is_rc() {
        rc_mask.clear_bit(idx);
    }
    Some(val)
}

/// Converts a compile-time `i64` into a `VmVal` (inline for `i48`, slab-boxed
/// outside `i48`).
#[inline(always)]
pub fn int<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, value: i64) -> VmVal {
    if let Some(v) = VmVal::try_from_i48(value) {
        v
    } else {
        ctx.direct_box_int(value)
    }
}

/// Whether a `VmVal` is null.
#[inline(always)]
pub fn is_null(val: VmVal) -> bool {
    val.is_null()
}

// -----------------------------------------------------------------------------
// NativeAotCtx direct-mode methods
// -----------------------------------------------------------------------------

impl<const G: bool> NativeAotCtx<'_, '_, G> {
    // -------------------------------------------------------------------------
    // Epilogue & RC helpers (cold, out of line)
    // -------------------------------------------------------------------------

    #[cold]
    #[inline(never)]
    pub fn direct_release<M: DirectMask>(&mut self, locals: &[VmVal], rc_mask: M) {
        rc_mask.release_into(locals, &mut self.machine.registers.heap);
    }

    #[cold]
    #[inline(never)]
    pub fn direct_update_rc<M: DirectMask>(
        &mut self,
        rc_mask: &mut M,
        idx: usize,
        old: VmVal,
        val: VmVal,
    ) {
        if val.is_rc() {
            rc_mask.set_bit(idx);
        } else {
            rc_mask.clear_bit(idx);
        }
        if old.is_rc() {
            self.machine.registers.heap.dec_ref_rc(old);
        }
    }

    #[cold]
    #[inline(never)]
    pub fn direct_clear_rc<M: DirectMask>(&mut self, rc_mask: &mut M, idx: usize, old: VmVal) {
        rc_mask.clear_bit(idx);
        self.machine.registers.heap.dec_ref_rc(old);
    }

    #[cold]
    #[inline(never)]
    pub fn direct_box_int(&mut self, value: i64) -> VmVal {
        self.machine.registers.heap.from_int(value)
    }

    /// Increments refcount of `val` if refcounted, returning `val`.
    #[inline(always)]
    pub fn direct_dup(&mut self, val: VmVal) -> VmVal {
        if val.is_rc() {
            self.machine.registers.heap.inc_ref_rc(val);
        }
        val
    }

    /// Decrements refcount of an owned `val` that was not stored into a local.
    #[inline(always)]
    pub fn direct_discard(&mut self, val: VmVal) {
        if val.is_rc() {
            self.machine.registers.heap.dec_ref_rc(val);
        }
    }

    // -------------------------------------------------------------------------
    // Entering a direct body from a canonical one (zero RC, zero Lent!)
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
                .called(self.stack_depth.saturating_sub(1)),
        )
    }

    /// The nesting depth a direct call made from this canonical body runs at.
    #[inline(always)]
    pub fn direct_depth(&self) -> u32 {
        self.depth
    }

    /// Borrows a defined non-reference `VmVal` directly from register `reg`
    /// (zero RC traffic!). Returns `None` if unset or a PHP reference.
    #[inline(always)]
    pub fn direct_peek(&self, reg: Reg) -> Option<VmVal> {
        let val = self.val(reg);
        (val.is_defined() && !val.is_ref_handle()).then_some(val)
    }

    /// Borrows a possibly-unset non-reference `VmVal` from register `reg`
    /// (for canonical-to-direct self-entry where optional params may be `UNDEF`).
    /// Returns `None` only if the slot holds a PHP reference.
    #[inline(always)]
    pub fn direct_peek_opt(&self, reg: Reg) -> Option<VmVal> {
        let val = self.val(reg);
        (!val.is_ref_handle()).then_some(val)
    }

    /// Borrows `$this` of the running canonical method (zero RC traffic!).
    #[inline(always)]
    pub fn direct_peek_this(&self) -> VmVal {
        if self.frame.kind() == CallKind::Function {
            return VmVal::UNDEF;
        }
        let Some(below) = self.base.checked_sub(1) else {
            return VmVal::UNDEF;
        };
        let val = self.machine.registers.val_at(below);
        if val.is_obj_handle() {
            val
        } else {
            VmVal::UNDEF
        }
    }

    /// Writes the owned `VmVal` result of a direct call into `dst`.
    #[inline(never)]
    pub fn direct_result_val(&mut self, ip: u32, dst: Reg, val: VmVal) -> Result<(), CompiledExit> {
        self.put_vm(ip, dst, val)
    }

    /// The canonical body was entered with a frame (by `Machine::run`) and
    /// its direct form computed the owned `VmVal` result: return it through
    /// `Reg(0)`.
    #[inline(never)]
    pub fn direct_entered_val(&mut self, ip: u32, val: VmVal) -> CompiledExit {
        if !self.machine.registers.has_window(self.base, 1) {
            if val.is_null() {
                return self.return_at(ip, None);
            }
            self.machine.registers.heap.dec_ref(val);
            return CompiledExit::Interpret { ip: 0 };
        }
        match self.put_vm(ip, Reg(0), val) {
            Ok(()) => self.return_at(ip, Some(Reg(0))),
            Err(_) => CompiledExit::Interpret { ip: 0 },
        }
    }

    /// Empties the temporary `reg` that a call's send would have moved into
    /// the callee, after a direct call succeeded.
    #[inline(always)]
    pub fn direct_consume(&mut self, reg: Reg) {
        self.machine.registers.clear_val(self.base + reg.index());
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
        receiver: VmVal,
        argc: u32,
        expected: CompiledBody<false>,
    ) -> Option<DirectFn> {
        let object = self.machine.registers.heap.as_object(receiver)?;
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
            | SiteOutcome::IssetElement { function, .. }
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
        receiver: VmVal,
        argc: u32,
        expected: CompiledBody<false>,
    ) -> Option<DirectFn> {
        let object = self.machine.registers.heap.as_object(receiver)?;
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
        this: VmVal,
        called: DirectClass,
    ) -> Option<(DirectFn, DirectThis, DirectClass)> {
        let (_, cache, facts) = self.machine.code.function_parts(caller.0);
        // A `static::` record (late binding) never matches a plain scope.
        let scope = PropSite::scope_bits(facts.class());
        let (last, before) = cache.static_sites_at(cache.site_position(facts, ip as usize + 1)?)?;
        let site = match before {
            _ if last.scope == scope => last,
            Some(before) if before.get().scope == scope => before.get(),
            _ => return None,
        };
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
        this: VmVal,
        called: DirectClass,
    ) -> Option<(DirectFn, DirectThis, DirectClass)> {
        let (_, cache, facts) = self.machine.code.function_parts(caller.0);
        let late = self.called_class(caller, this, called)?;
        let scope = PropSite::scope_bits(facts.class()) | StaticSite::LATE;
        let holds = |site: &StaticSite| site.scope == scope && site.call.called == late;
        let (last, before) = cache.static_sites_at(cache.site_position(facts, ip as usize + 1)?)?;
        let site = match before {
            _ if holds(&last) => last,
            Some(before) if holds(&before.get()) => before.get(),
            _ => return None,
        };
        self.static_target(caller, site.call, (argc, expected), this, called)
    }

    #[inline(always)]
    fn static_target(
        &self,
        caller: DirectFn,
        call: crate::unit_caches::StaticCallCache,
        (argc, expected): (u32, CompiledBody<false>),
        this: VmVal,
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
        &mut self,
        caller: DirectFn,
        (symbol, ip): (SymbolId, u32),
        args: &[VmVal],
    ) -> Option<VmVal> {
        use crate::calls::call_state::CallTarget;
        use crate::calls::callback_binding::ArgumentBinding;
        use crate::calls::pending::LinkedFunction;
        use crate::intrinsics::Intrinsic;

        if args.iter().any(|v| v.is_undef()) {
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
        let value = match link.target {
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
                crate::calls::fast_natives::eval_pure_native_vm(
                    pure,
                    args,
                    &self.machine.registers.heap,
                )?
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
                self.machine.plain_class_answer_vm(function, args)?
            }
            NamedTarget::Unknown | NamedTarget::Php(_) => return None,
        };
        Some(self.machine.registers.heap.from_value(value))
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
        &mut self,
        function: DirectFn,
        site: MethodSiteId,
        receiver: VmVal,
        args: &[VmVal],
    ) -> Option<VmVal> {
        if args.len() > 6 || args.iter().any(|v| v.is_undef()) {
            return None;
        }
        let object = self.machine.registers.heap.as_object(receiver)?;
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
        {
            return None;
        }
        let heap = &self.machine.registers.heap;
        if !crate::calls::native_signature::accepts_direct_vm(entry.params, args, heap) {
            return None;
        }
        let operands: crate::calls::registers::Operands =
            args.iter().map(|&value| heap.to_value(value)).collect();
        let out = direct(object, &operands)?;
        drop(operands);
        Some(self.machine.registers.heap.from_value(out))
    }

    /// `parent::format($f)` or `self::name()` of a native method on `$this`
    /// (`class` and `method` are symbols of `function`'s file): the value
    /// of the method's direct handler, when the method is a public instance
    /// method whose handler only reads (`MethodEntry::direct_reads_only`)
    /// and takes `args` as they are. Anything else, and a handler that
    /// declines, restarts.
    #[inline(never)]
    pub fn direct_parent_native(
        &mut self,
        function: DirectFn,
        (class, method): (SymbolId, SymbolId),
        this: VmVal,
        args: &[VmVal],
    ) -> Option<VmVal> {
        if args.len() > 6 || args.iter().any(|v| v.is_undef()) {
            return None;
        }
        let object = self.machine.registers.heap.as_object(this)?;
        if self.machine.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let entry = self
            .machine
            .relative_native_reader(function.0, class, method)?;
        let direct = entry.direct?;
        let heap = &self.machine.registers.heap;
        if !crate::calls::native_signature::accepts_direct_vm(entry.params, args, heap) {
            return None;
        }
        let operands: crate::calls::registers::Operands =
            args.iter().map(|&value| heap.to_value(value)).collect();
        let out = direct(object, &operands)?;
        drop(operands);
        Some(self.machine.registers.heap.from_value(out))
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
    // Inside a direct body: parameter / type / return checks
    // -------------------------------------------------------------------------

    /// Checks a borrowed parameter `val` against parameter `index` of `function`.
    #[inline(always)]
    pub fn direct_param_ref(&self, function: DirectFn, index: usize, val: VmVal) -> bool {
        if self.machine.accepts_argument_vm(function.0, index, val) {
            return true;
        }
        if let Some(object) = self.machine.registers.heap.as_object(val) {
            let value = Value::Object(object.clone());
            return self
                .machine
                .accepts_object_argument(function.0, index, &value);
        }
        false
    }

    /// Checks a mutable local slot `locals[slot]` against parameter `index` of
    /// `function`, widening `int -> float` in place (and updating `rc_mask`).
    #[inline(always)]
    pub fn direct_param_slot<M: DirectMask>(
        &mut self,
        function: DirectFn,
        index: usize,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        slot: usize,
    ) -> bool {
        let val = locals[slot];
        if val.is_undef() {
            return true;
        }
        if self.direct_param_ref(function, index, val) {
            return true;
        }
        if let Some(integer) = self.machine.registers.heap.as_int(val)
            && self.machine.code.facts(function.0).takes_value(index)
            && self
                .machine
                .code
                .parameter_masks(function.0)
                .get(index)
                .is_some_and(|mask| mask.intersects(TypeMask::FLOAT))
        {
            set_slot(self, locals, rc_mask, slot, VmVal::from_f64(integer as f64));
            return true;
        }
        false
    }

    /// Checks `locals[slot]` against declared type `ty` of `function`
    /// (for default parameter values), widening `int -> float` in place.
    #[inline(never)]
    pub fn direct_check_type_slot<M: DirectMask>(
        &mut self,
        function: DirectFn,
        ty: TypeId,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        slot: usize,
    ) -> bool {
        let val = locals[slot];
        if val.is_undef() {
            return false;
        }
        let Some(declared) = self.machine.code.unit(function.0).types.get(ty.index()) else {
            return false;
        };
        let heap = &self.machine.registers.heap;
        if let Some(integer) = heap.as_int(val)
            && !declared.mask.intersects(TypeMask::INT)
            && declared.mask.intersects(TypeMask::FLOAT)
        {
            set_slot(self, locals, rc_mask, slot, VmVal::from_f64(integer as f64));
            return true;
        }
        declared.classes.is_empty()
            && !val.is_ref_handle()
            && declared.mask.intersects(heap.own_type(val))
    }

    /// Checks an owned return `val` against the declared return type of
    /// `function`, widening `int -> float` in place.
    #[inline(always)]
    pub fn direct_return(&mut self, function: DirectFn, val: &mut VmVal) -> bool {
        let Some(mask) = self.machine.code.facts(function.0).return_mask else {
            return true;
        };
        let heap = &self.machine.registers.heap;
        if return_fits_vm(mask, *val, heap) {
            return true;
        }
        if let Some(integer) = heap.as_int(*val)
            && mask.intersects(TypeMask::FLOAT)
        {
            let old = *val;
            *val = VmVal::from_f64(integer as f64);
            if old.is_rc() {
                self.machine.registers.heap.dec_ref_rc(old);
            }
            return true;
        }
        false
    }

    // -------------------------------------------------------------------------
    // Constants, classes, statics, properties, pure natives
    // -------------------------------------------------------------------------

    /// Unit constant `constant` of `function`'s file.
    #[inline(never)]
    pub fn direct_const(&mut self, function: DirectFn, constant: ConstId) -> Option<VmVal> {
        let value = self
            .machine
            .code
            .cache(function.0)
            .constants
            .get(constant.index())?;
        Some(self.machine.registers.heap.from_value_ref(value))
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
        this: VmVal,
        called: DirectClass,
    ) -> Option<ClassIndex> {
        if let Some(object) = self.machine.registers.heap.as_object(this) {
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
        self.machine
            .code
            .facts(function.0)
            .builtin_bound(ip as usize + 1)
            || matches!(
                self.machine
                    .code
                    .builtin_resolution(function.0, ip as usize + 1),
                Some(crate::builtin_guards::Resolution::Builtin)
            )
    }

    /// `$value instanceof Name` (symbol `class` of `function`'s file), for
    /// a resolved name: no autoloading, as in PHP; a name no class of the
    /// request has answers `false`.
    #[inline(never)]
    pub fn direct_instance_of(
        &self,
        function: DirectFn,
        class: SymbolId,
        (this, called): (VmVal, DirectClass),
        val: VmVal,
    ) -> Option<bool> {
        let Some(object) = self.machine.registers.heap.as_object(val) else {
            return (!val.is_ref_handle()).then_some(false);
        };
        let scope = self.scope_class(function);
        let called = self.called_class(function, this, called);
        let value = Value::Object(object.clone());
        self.machine
            .direct_instance_of(function.0, class, &value, (scope, called))
    }

    /// `SOME_CONSTANT` (symbol `constant` of `function`'s file) that this
    /// site read before, while no constant has been defined since.
    #[inline(never)]
    pub fn direct_constant(&mut self, function: DirectFn, constant: SymbolId) -> Option<VmVal> {
        let value = self
            .machine
            .code
            .cache(function.0)
            .known_constant(constant.index(), self.machine.constant_epoch)?;
        Some(self.machine.registers.heap.from_value(value))
    }

    /// `Foo::class`, `self::class`, `static::class`, `parent::class`.
    #[inline(never)]
    pub fn direct_class_name(
        &mut self,
        function: DirectFn,
        class: SymbolId,
        (this, called): (VmVal, DirectClass),
    ) -> Option<VmVal> {
        let scope = self.scope_class(function);
        let called = self.called_class(function, this, called);
        let value = self
            .machine
            .direct_class_name(function.0, class, scope, called)?;
        Some(self.machine.registers.heap.from_value(value))
    }

    /// `Foo::BAR` (and `self::`, `parent::`, `static::`) when the constant
    /// is ready: evaluated, visible, not deprecated.
    #[inline(never)]
    pub fn direct_class_constant(
        &mut self,
        function: DirectFn,
        (class, name): (SymbolId, NameId),
        (this, called): (VmVal, DirectClass),
    ) -> Option<VmVal> {
        let scope = self.scope_class(function);
        let called = self.called_class(function, this, called);
        let value =
            self.machine
                .direct_named_class_constant(function.0, (class, name), scope, called)?;
        Some(self.machine.registers.heap.from_value(value))
    }

    /// `static::BAR`, `$class::BAR`, `$object::BAR` and `$object::class`,
    /// with the class value `class` already computed: a ready constant of
    /// a declared class.
    #[inline(never)]
    pub fn direct_class_constant_of(
        &mut self,
        function: DirectFn,
        class: VmVal,
        name: NameId,
        (this, called): (VmVal, DirectClass),
    ) -> Option<VmVal> {
        if class.is_ref_handle() {
            return None;
        }
        let scope = self.scope_class(function);
        let called = self.called_class(function, this, called);
        let target = self.machine.registers.heap.to_value_defined(class);
        let value =
            self.machine
                .direct_class_constant_of(function.0, &target, name, (scope, called))?;
        Some(self.machine.registers.heap.from_value(value))
    }

    /// `Foo::$bar[$k1]...` (and `self::`, `parent::`, `static::`) that
    /// `path` of `function` names, with the keys already evaluated: a read
    /// (`quiet == false`) gives an element that is there; a quiet read
    /// (`??`, `isset`, `empty`) null for a missing one. A property not
    /// declared, not visible or not initialized yet restarts.
    #[inline(never)]
    pub fn direct_static_prop(
        &mut self,
        function: DirectFn,
        path: PathId,
        (this, called): (VmVal, DirectClass),
        keys: &[VmVal],
        quiet: bool,
    ) -> Option<VmVal> {
        let body = self
            .machine
            .code
            .function(function.0)
            .paths
            .get(path.index())?;
        let heap = &self.machine.registers.heap;
        let value = self.machine.with_static_property(
            function.0,
            body,
            self.scope_class(function),
            || self.called_class(function, this, called),
            |root| {
                if keys.is_empty() {
                    Some(root.clone())
                } else {
                    elements_vm(root, keys, heap, quiet)
                }
            },
        )?;
        Some(self.machine.registers.heap.from_value(value))
    }

    /// `BindStatic` (`static $formats = [...];`) of a static variable that
    /// already has a value: a copy of it. The function's first run, which
    /// computes the initial value, restarts. Only a static whose local the
    /// form never writes is read this way (`phera-native-gen` checks).
    #[inline(never)]
    pub fn direct_static_var(&mut self, function: DirectFn, variable: StaticId) -> Option<VmVal> {
        let value = self.machine.direct_static_value(function.0, variable)?;
        Some(self.machine.registers.heap.from_value(value))
    }

    /// `CallNativeDirect` of a pure built-in (`str_contains`, `substr`,
    /// `in_array`, `implode`...) with `args`, when the built-in answers
    /// them without a diagnostic or a conversion.
    #[inline(always)]
    pub fn direct_native(
        &mut self,
        function: DirectFn,
        native: SymbolId,
        args: &[VmVal],
    ) -> Option<VmVal> {
        let value = self
            .machine
            .direct_pure_native_vm(function.0, native, args)?;
        Some(self.machine.registers.heap.from_value(value))
    }

    /// `in_array($needle, [...literal...], $strict)` against unit constant
    /// `haystack` of `function`'s file.
    #[inline(never)]
    pub fn direct_in_literal(
        &self,
        function: DirectFn,
        haystack: ConstId,
        needle: VmVal,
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
        if needle.is_ref_handle() {
            return None;
        }
        crate::calls::fast_natives::literal_contains_vm(
            values,
            needle,
            &self.machine.registers.heap,
            strict,
        )
    }

    /// The single property that `path` of `function` names, read from
    /// `object` through the path's property site: a declared property that
    /// the function's scope reads directly and that holds a value. An
    /// uninitialized or unset property, a hook, `__get`, a lazy object or a
    /// site not filled yet for this class: `None`.
    #[inline(never)]
    pub fn direct_prop(
        &mut self,
        function: DirectFn,
        path: PathId,
        object: VmVal,
    ) -> Option<VmVal> {
        let read = {
            let object = self.machine.registers.heap.as_object(object)?;
            let slot = self.direct_prop_slot(function, path, object)?.0;
            object.read_slot_fast(slot)
        };
        match read {
            SlotRead::Int(integer) => Some(self.machine.registers.heap.from_int(integer)),
            SlotRead::Float(float) => Some(VmVal::from_f64(float)),
            SlotRead::Value(value) => Some(self.machine.registers.heap.from_value(value)),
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
        &mut self,
        function: DirectFn,
        path: PathId,
        object: VmVal,
        keys: &[VmVal],
        quiet: bool,
    ) -> Option<VmVal> {
        let value = {
            let heap = &self.machine.registers.heap;
            let object = heap.as_object(object)?;
            let (slot, flags) = self.direct_prop_slot(function, path, object)?;
            let quiet_null = quiet && (flags & PropSite::PROP_QUIET_NULL) != 0;
            object
                .with_properties(|properties| match properties.slot_entry_fast(slot)? {
                    Some(root) => elements_vm(root, keys, heap, quiet),
                    None => quiet_null.then_some(Value::Null),
                })
                .flatten()?
        };
        Some(self.machine.registers.heap.from_value(value))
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
    // Property writes (`PropWrite` is `Copy` and borrows `value`!)
    // -------------------------------------------------------------------------

    /// The write of `value` into the single property that `path` of
    /// `function` names on `object`, checked and not yet made: a declared
    /// property this scope may write plainly (no hook, not readonly, no
    /// asymmetric visibility), through the path's property site, whose
    /// type takes `value` as it is (an `int` for a `float` property becomes
    /// that float), in a slot that holds no PHP reference and is filled or
    /// may be. That is exactly what the interpreter's `AssignProp` writes
    /// in place; anything else is `None` and the form restarts with
    /// nothing written. [`Self::direct_commit_prop`] then makes the write, which cannot
    /// fail: so a form can check several writes before it makes any.
    #[inline(never)]
    pub fn direct_prop_write(
        &self,
        function: DirectFn,
        path: PathId,
        object: VmVal,
        val: VmVal,
    ) -> Option<PropWrite> {
        let heap = &self.machine.registers.heap;
        let object = heap.as_object(object)?;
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
        if val.is_undef() || val.is_ref_handle() {
            return None;
        }
        let untyped = site.scope_flags & PropSite::PROP_UNTYPED != 0;
        let stored = if let Some(integer) = heap.as_int(val) {
            if untyped || site.scope_flags & PropSite::PROP_ALLOWS_INT != 0 {
                val
            } else if site.type_mask.intersects(TypeMask::FLOAT) {
                VmVal::from_f64(integer as f64)
            } else {
                return None;
            }
        } else if val.is_float() {
            if untyped || site.type_mask.intersects(TypeMask::FLOAT) {
                val
            } else {
                return None;
            }
        } else {
            if !untyped
                && !site.type_mask.intersects(heap.own_type(val))
                && !self.class_typed_accepts_vm(site, object, val)
            {
                return None;
            }
            val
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
        writable.then_some(PropWrite {
            slot,
            fill,
            value: stored,
        })
    }

    /// Whether the class-typed property of `site` on `object` takes object
    /// `value` by its class (`private ?WrapperClock $clock`), as the typed
    /// loop checks it.
    #[inline(never)]
    fn class_typed_accepts_vm(
        &self,
        site: PropSite,
        object: &phera_value::Object,
        val: VmVal,
    ) -> bool {
        if site.scope_flags & PropSite::PROP_HAS_CLASS_TYPE == 0 {
            return false;
        }
        let Some(val_obj) = self.machine.registers.heap.as_object(val) else {
            return false;
        };
        let (Some(value_class), Some(owner)) = (
            val_obj.class.as_any().downcast_ref::<Class>(),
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

    #[inline(never)]
    pub fn direct_commit_prop(&self, object: VmVal, write: PropWrite) {
        let heap = &self.machine.registers.heap;
        let Some(object) = heap.as_object(object) else {
            return;
        };
        let value = heap.to_value_defined(write.value);
        let res = object.write_slot_plain_fast(write.slot, value, write.fill);
        debug_assert!(res.is_ok(), "a checked property write failed");
    }

    /// `$object->property = $value` in one step: [`Self::direct_prop_write`],
    /// then [`Self::direct_commit_prop`].
    #[inline(always)]
    pub fn direct_assign_prop(
        &self,
        function: DirectFn,
        path: PathId,
        object: VmVal,
        val: VmVal,
    ) -> Option<()> {
        let write = self.direct_prop_write(function, path, object, val)?;
        self.direct_commit_prop(object, write);
        Some(())
    }

    // -------------------------------------------------------------------------
    // Arrays in direct-body locals
    // -------------------------------------------------------------------------

    #[inline(always)]
    pub fn direct_new_array(&mut self, capacity: u16) -> VmVal {
        if capacity == 0 {
            VmVal::EMPTY_ARR
        } else {
            self.machine
                .registers
                .heap
                .alloc_arr(Rc::new(PhpArray::with_capacity(capacity as usize)))
        }
    }

    #[inline(never)]
    pub fn direct_array_set<M: DirectMask>(
        &mut self,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        idx: usize,
        key: VmVal,
        val: VmVal,
    ) -> Option<()> {
        if val.is_undef() || val.is_ref_handle() {
            return None;
        }
        let heap = &mut self.machine.registers.heap;
        let key = vm_array_key(key, heap)?;
        let value = heap.to_value_defined(val);
        let root_val = locals[idx];
        let mut v = root_val;
        let target = heap.make_array_mut(&mut v)?;
        target.insert(key, value);
        if v != root_val {
            locals[idx] = v;
            if v.is_rc() && !root_val.is_rc() {
                rc_mask.set_bit(idx);
            }
        }
        Some(())
    }

    #[inline(never)]
    pub fn direct_array_push<M: DirectMask>(
        &mut self,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        idx: usize,
        val: VmVal,
    ) -> Option<()> {
        if val.is_undef() || val.is_ref_handle() {
            return None;
        }
        let heap = &mut self.machine.registers.heap;
        let value = heap.to_value_defined(val);
        let root_val = locals[idx];
        let mut v = root_val;
        let target = heap.make_array_mut(&mut v)?;
        let res = target.push(value);
        if v != root_val {
            locals[idx] = v;
            if v.is_rc() && !root_val.is_rc() {
                rc_mask.set_bit(idx);
            }
        }
        res.ok()?;
        Some(())
    }

    #[inline(never)]
    pub fn direct_append<M: DirectMask>(
        &mut self,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        idx: usize,
        val: VmVal,
    ) -> Option<()> {
        self.direct_array_push(locals, rc_mask, idx, val)
    }

    #[inline(never)]
    pub fn direct_assign_index<M: DirectMask>(
        &mut self,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        idx: usize,
        key: VmVal,
        val: VmVal,
    ) -> Option<()> {
        if val.is_undef() || val.is_ref_handle() {
            return None;
        }
        let heap = &mut self.machine.registers.heap;
        let key_val = heap.to_value(key)?;
        let value = heap.to_value_defined(val);
        let root_val = locals[idx];
        let mut v = root_val;
        let target = heap.make_array_rc_mut(&mut v)?;
        let res = crate::calls::fast_element_writes::write_local_index(target, &key_val, value);
        if v != root_val {
            locals[idx] = v;
            if v.is_rc() && !root_val.is_rc() {
                rc_mask.set_bit(idx);
            }
        }
        res.ok()?;
        Some(())
    }

    // -------------------------------------------------------------------------
    // Operators, casts, switches, indexing, built-ins
    // -------------------------------------------------------------------------

    #[inline(always)]
    pub fn direct_binary(&mut self, op: BinaryOp, lhs: VmVal, rhs: VmVal) -> Option<VmVal> {
        if let (Some(left), Some(right)) = (lhs.as_i48(), rhs.as_i48()) {
            let out = match op {
                BinaryOp::Add => self
                    .machine
                    .registers
                    .heap
                    .from_int(left.checked_add(right)?),
                BinaryOp::Subtract => self
                    .machine
                    .registers
                    .heap
                    .from_int(left.checked_sub(right)?),
                BinaryOp::Multiply => self
                    .machine
                    .registers
                    .heap
                    .from_int(left.checked_mul(right)?),
                BinaryOp::Less => VmVal::from_bool(left < right),
                BinaryOp::LessEqual => VmVal::from_bool(left <= right),
                BinaryOp::Greater => VmVal::from_bool(left > right),
                BinaryOp::GreaterEqual => VmVal::from_bool(left >= right),
                BinaryOp::Equal | BinaryOp::Identical => VmVal::from_bool(left == right),
                BinaryOp::NotEqual | BinaryOp::NotIdentical => VmVal::from_bool(left != right),
                _ => return self.direct_binary_general(op, lhs, rhs),
            };
            return Some(out);
        }
        if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
            && let Some(same) = lhs.fast_scalar_identical(rhs)
        {
            return Some(VmVal::from_bool(same == (op == BinaryOp::Identical)));
        }
        self.direct_binary_general(op, lhs, rhs)
    }

    #[inline(never)]
    fn direct_binary_general(&mut self, op: BinaryOp, lhs: VmVal, rhs: VmVal) -> Option<VmVal> {
        let heap = &self.machine.registers.heap;
        if lhs.is_undef() || rhs.is_undef() {
            return None;
        }
        let (mut left, mut right) = (Value::Null, Value::Null);
        let left = heap.borrow_value(lhs, &mut left);
        let right = heap.borrow_value(rhs, &mut right);
        if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
            && let Some(same) = crate::fast::identity_condition(left, right)
        {
            return Some(VmVal::from_bool(same == (op == BinaryOp::Identical)));
        }
        let value = crate::fast_values::plain_binary(op, left, right)?;
        Some(self.machine.registers.heap.from_value(value))
    }

    #[inline(always)]
    pub fn direct_holds(&self, op: BinaryOp, lhs: VmVal, rhs: VmVal) -> Option<bool> {
        if let (Some(left), Some(right)) = (lhs.as_i48(), rhs.as_i48()) {
            return Some(match op {
                BinaryOp::Less => left < right,
                BinaryOp::LessEqual => left <= right,
                BinaryOp::Greater => left > right,
                BinaryOp::GreaterEqual => left >= right,
                BinaryOp::Equal | BinaryOp::Identical => left == right,
                BinaryOp::NotEqual | BinaryOp::NotIdentical => left != right,
                _ => return self.direct_holds_general(op, lhs, rhs),
            });
        }
        if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
            && let Some(same) = lhs.fast_scalar_identical(rhs)
        {
            return Some(same == (op == BinaryOp::Identical));
        }
        self.direct_holds_general(op, lhs, rhs)
    }

    #[inline(never)]
    fn direct_holds_general(&self, op: BinaryOp, lhs: VmVal, rhs: VmVal) -> Option<bool> {
        let heap = &self.machine.registers.heap;
        if lhs.is_undef() || rhs.is_undef() {
            return None;
        }
        let (mut left, mut right) = (Value::Null, Value::Null);
        let left = heap.borrow_value(lhs, &mut left);
        let right = heap.borrow_value(rhs, &mut right);
        if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
            && let Some(same) = crate::fast::identity_condition(left, right)
        {
            return Some(same == (op == BinaryOp::Identical));
        }
        crate::fast_values::binary_condition(op, left, right)
    }

    #[inline(never)]
    pub fn direct_unary(&mut self, op: UnaryOp, val: VmVal) -> Option<VmVal> {
        if op == UnaryOp::Not {
            if val.as_f64().is_some_and(f64::is_nan) {
                return None;
            }
            return Some(VmVal::from_bool(!self.direct_truthy(val)));
        }
        if op == UnaryOp::Negate
            && let Some(i) = self.machine.registers.heap.as_int(val)
            && let Some(neg) = i.checked_neg()
        {
            return Some(self.machine.registers.heap.from_int(neg));
        }
        let value = self.machine.registers.heap.to_value(val)?;
        let out = crate::fast_values::quiet_unary(op, &value)?;
        Some(self.machine.registers.heap.from_value(out))
    }

    #[inline(never)]
    pub fn direct_cast(&mut self, kind: CastKind, val: VmVal) -> Option<VmVal> {
        let heap = &mut self.machine.registers.heap;
        Some(match kind {
            CastKind::Bool => {
                if val.is_obj_handle()
                    || val.is_res_handle()
                    || val.is_ref_handle()
                    || val.as_f64().is_some_and(f64::is_nan)
                {
                    return None;
                }
                VmVal::from_bool(heap.is_truthy(val))
            }
            CastKind::Int => {
                if let Some(i) = heap.as_int(val) {
                    heap.from_int(i)
                } else if let Some(b) = val.as_bool() {
                    VmVal::from_i48_unchecked(i64::from(b))
                } else if val.is_null() {
                    VmVal::from_i48_unchecked(0)
                } else {
                    return None;
                }
            }
            CastKind::Float => {
                if val.is_float() {
                    val
                } else {
                    let i = heap.as_int(val)?;
                    VmVal::from_f64(i as f64)
                }
            }
            CastKind::String if val.is_string() => {
                heap.inc_ref(val);
                val
            }
            _ => return None,
        })
    }

    #[inline(always)]
    pub fn direct_truthy(&self, val: VmVal) -> bool {
        if let Some(b) = val.as_bool() {
            return b;
        }
        if val.is_null() {
            return false;
        }
        if let Some(i) = val.as_i48() {
            return i != 0;
        }
        self.machine.registers.heap.is_truthy(val)
    }

    #[inline(always)]
    pub fn direct_switch_int(&self, val: VmVal) -> Option<i64> {
        self.machine.registers.heap.as_int(val)
    }

    #[inline(always)]
    pub fn direct_switch_str(&mut self, val: VmVal) -> Option<&[u8]> {
        self.machine
            .registers
            .heap
            .str_bytes(val, &mut self.small_buf)
    }

    #[inline(always)]
    pub fn direct_inc_dec<M: DirectMask>(
        &mut self,
        mode: IncDec,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        idx: usize,
    ) -> Option<VmVal> {
        let old = self.machine.registers.heap.as_int(locals[idx])?;
        let new = match mode {
            IncDec::PreIncrement | IncDec::PostIncrement => old.checked_add(1)?,
            IncDec::PreDecrement | IncDec::PostDecrement => old.checked_sub(1)?,
        };
        let new_val = self.machine.registers.heap.from_int(new);
        set_slot(self, locals, rc_mask, idx, new_val);
        let result = match mode {
            IncDec::PostIncrement | IncDec::PostDecrement => old,
            IncDec::PreIncrement | IncDec::PreDecrement => new,
        };
        Some(self.machine.registers.heap.from_int(result))
    }

    #[inline(always)]
    pub fn direct_step<M: DirectMask>(
        &mut self,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        idx: usize,
        delta: i8,
    ) -> Option<()> {
        let cur = self.machine.registers.heap.as_int(locals[idx])?;
        let next = cur.checked_add(i64::from(delta))?;
        let next_val = self.machine.registers.heap.from_int(next);
        set_slot(self, locals, rc_mask, idx, next_val);
        Some(())
    }

    #[inline(never)]
    pub fn direct_index(&mut self, base: VmVal, key: VmVal, mode: FetchMode) -> Option<VmVal> {
        self.direct_index_chain(base, &[key], mode)
    }

    #[inline(never)]
    pub fn direct_index_chain(
        &mut self,
        base: VmVal,
        keys: &[VmVal],
        mode: FetchMode,
    ) -> Option<VmVal> {
        let quiet = match mode {
            FetchMode::Read => false,
            FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty => true,
            FetchMode::Destructure => return None,
        };
        if keys.is_empty() {
            return None;
        }
        let found: Value = {
            let heap = &self.machine.registers.heap;
            if base.is_null() {
                return quiet.then_some(VmVal::NULL);
            }
            let array = heap.as_array(base)?;
            let mut current = match lookup_vm(array, keys[0], heap)? {
                Some(Value::Reference(_)) => return None,
                Some(elem) => elem,
                None if quiet => return Some(VmVal::NULL),
                None => return None,
            };
            for &key in &keys[1..] {
                match current {
                    Value::Array(inner) => match lookup_vm(inner, key, heap)? {
                        Some(Value::Reference(_)) => return None,
                        Some(elem) => current = elem,
                        None if quiet => return Some(VmVal::NULL),
                        None => return None,
                    },
                    Value::Null if quiet => return Some(VmVal::NULL),
                    _ => return None,
                }
            }
            current.clone()
        };
        Some(self.machine.registers.heap.from_value(found))
    }

    #[inline(never)]
    pub fn direct_builtin_unary(&mut self, op: BuiltinUnary, val: VmVal) -> Option<VmVal> {
        if let BuiltinUnary::GetClass = op
            && let Some(object) = self.machine.registers.heap.as_object(val)
        {
            let name = Value::from(object.class.name());
            return Some(self.machine.registers.heap.from_value(name));
        }
        crate::builtin_calls::builtin_vm_val(op, val, &mut self.machine.registers.heap)
    }

    #[inline(always)]
    pub fn direct_type_check(&self, mask: TypeMask, val: VmVal) -> Option<bool> {
        if val.is_undef() || val.is_ref_handle() {
            return None;
        }
        Some(mask.intersects(self.machine.registers.heap.own_type(val)))
    }

    #[inline(always)]
    pub fn direct_key_exists(&self, key: VmVal, array: VmVal) -> Option<bool> {
        let heap = &self.machine.registers.heap;
        let arr = heap.as_array(array)?;
        if let Some(i) = heap.as_int(key) {
            return Some(arr.get_int(i).is_some());
        }
        if let Some(b) = key.as_bool() {
            return Some(arr.get_int(i64::from(b)).is_some());
        }
        if key.is_null() {
            return Some(arr.get_str_bytes(b"").is_some());
        }
        let mut small = [0u8; 5];
        if let Some(bytes) = heap.str_bytes(key, &mut small) {
            return Some(arr.get_str_bytes(bytes).is_some());
        }
        None
    }

    // -------------------------------------------------------------------------
    // By-value `foreach` iterators (`Iter` is `Copy`; array lives in `locals[slot]`)
    // -------------------------------------------------------------------------

    #[inline(always)]
    pub fn direct_iter_start<M: DirectMask>(
        &mut self,
        iter: &mut Iter,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        slot: usize,
        val: VmVal,
    ) -> Option<()> {
        if !val.is_arr_handle() && !val.is_empty_arr() {
            return None;
        }
        let dup = self.direct_dup(val);
        set_slot(self, locals, rc_mask, slot, dup);
        iter.position = 0;
        iter.has_position = false;
        iter.started = false;
        Some(())
    }

    #[inline(always)]
    pub fn direct_iter_next<M: DirectMask>(
        &mut self,
        iter: &mut Iter,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        slot: usize,
        dst_slot: usize,
    ) -> Option<bool> {
        let entry = self.iter_step_vm(iter, locals[slot])?;
        match entry {
            Some((_, element)) => {
                let elem_vm = self.machine.registers.heap.from_value(element);
                set_slot(self, locals, rc_mask, dst_slot, elem_vm);
                Some(true)
            }
            None => Some(false),
        }
    }

    #[inline(always)]
    pub fn direct_iter_next_keyed<M: DirectMask>(
        &mut self,
        iter: &mut Iter,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        slot: usize,
        key_slot: usize,
        dst_slot: usize,
    ) -> Option<bool> {
        let entry = self.iter_step_vm(iter, locals[slot])?;
        match entry {
            Some((index, element)) => {
                let elem_vm = self.machine.registers.heap.from_value(element);
                set_slot(self, locals, rc_mask, dst_slot, elem_vm);
                let key_vm = self.machine.registers.heap.from_value(Value::from(index));
                set_slot(self, locals, rc_mask, key_slot, key_vm);
                Some(true)
            }
            None => Some(false),
        }
    }

    #[inline(always)]
    pub fn direct_iter_end<M: DirectMask>(
        &mut self,
        locals: &mut [VmVal],
        rc_mask: &mut M,
        slot: usize,
    ) {
        clear_slot(self, locals, rc_mask, slot);
    }

    #[inline(always)]
    fn iter_step_vm(
        &self,
        iter: &mut Iter,
        array_val: VmVal,
    ) -> Option<Option<(phera_value::ArrayKey, Value)>> {
        let array = self.machine.registers.heap.as_array(array_val)?;
        let position = match (iter.started, iter.has_position) {
            (true, true) => array.next_position(iter.position),
            (true, false) => None,
            (false, _) => array.first_position(),
        };
        match position {
            Some(pos) => {
                iter.position = pos;
                iter.has_position = true;
            }
            None => {
                iter.has_position = false;
            }
        }
        iter.started = true;
        let Some((key, value)) = position.and_then(|pos| array.entry_at(pos)) else {
            return Some(None);
        };
        let value = match value {
            Value::Reference(cell) => crate::fast::duplicate(&*cell.try_borrow().ok()?),
            value => crate::fast::duplicate(value),
        };
        Some(Some((key, value)))
    }
}

/// A checked property write that [`NativeAotCtx::direct_commit_prop`] makes.
/// `Copy` (zero `Drop`): borrows `value` from the caller's live local until commit.
#[derive(Clone, Copy)]
pub struct PropWrite {
    slot: usize,
    fill: bool,
    value: VmVal,
}

/// `Copy` cursor for a by-value `foreach` loop on the Rust stack.
/// The snapshot array handle itself lives in the direct body's `locals[slot]`
/// so the single `rc_mask` epilogue releases it on both normal exit and restart.
#[derive(Clone, Copy, Default)]
pub struct Iter {
    position: usize,
    has_position: bool,
    started: bool,
}

impl Iter {
    pub const fn new() -> Self {
        Self {
            position: 0,
            has_position: false,
            started: false,
        }
    }
}

const _: () = assert!(!std::mem::needs_drop::<Iter>());
const _: () = assert!(!std::mem::needs_drop::<PropWrite>());

/// `$value[$k1][$k2]...` of an array, for integer and string keys.
#[inline(never)]
fn elements_vm(root: &Value, keys: &[VmVal], heap: &VmHeap, quiet: bool) -> Option<Value> {
    let mut current = root;
    for &key in keys {
        match current {
            Value::Array(array) => match lookup_vm(array, key, heap)? {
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
fn lookup_vm<'a>(array: &'a PhpArray, key: VmVal, heap: &VmHeap) -> Option<Option<&'a Value>> {
    if let Some(integer) = heap.as_int(key) {
        return Some(array.get_int(integer));
    }
    if key.is_interned() {
        return Some(array.get_interned(key.intern_id().resolve()));
    }
    if key.is_small_str() {
        let (buf, len) = key.small_str_bytes();
        return Some(array.get_str_bytes(&buf[..len]));
    }
    if let Some(string) = heap.as_php_string(key) {
        return Some(array.get_str(string));
    }
    None
}

#[inline(always)]
fn vm_array_key(key: VmVal, heap: &VmHeap) -> Option<phera_value::ArrayKey> {
    if let Some(integer) = heap.as_int(key) {
        return Some(phera_value::ArrayKey::Int(integer));
    }
    if key.is_interned() {
        let s = key.intern_id().resolve();
        return Some(match s.numeric_key() {
            Some(i) => phera_value::ArrayKey::Int(i),
            None => phera_value::ArrayKey::Interned(s),
        });
    }
    if key.is_small_str() {
        let (buf, len) = key.small_str_bytes();
        return Some(phera_value::ArrayKey::from_string(PhpString::from(
            &buf[..len],
        )));
    }
    if let Some(string) = heap.as_php_string(key) {
        return Some(phera_value::ArrayKey::from_string(string.clone()));
    }
    None
}
