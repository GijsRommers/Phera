//! What a call needs to know about the function it enters.
//!
//! ```php
//! function scale(int $value, float $by = 2.0, &$log = null): float { ... }
//! ```
//!
//! For `scale` the record says: 3 parameters, 1 required, parameter 0 typed
//! `int` and parameter 1 `float` (one bit each, and the type's built-in
//! mask for a one-bit check of an argument), parameter 2 by reference, the
//! return type `float`, how many registers a frame needs. It is made once,
//! when the file is loaded, and read on every call, so it is kept to one
//! aligned 64-byte record ([`FunctionFacts`]). It also holds the function's
//! instructions, shared with the compiled file, so that a call or a return
//! reaches them from here.
//!
//! What only a typed argument check or a by-reference send reads (each
//! parameter's built-in type mask, the by-reference bits) is kept in a
//! parallel record ([`ColdFacts`]) at the same number in the code table, so
//! that it does not crowd the line every call reads.

mod guarded;

use guarded::GuardedReturn;
use std::sync::Arc;

pub(crate) use phera_bytecode::FunctionShape;
use phera_bytecode::{Code, FunctionSignature, TypeMask};

use crate::classes::ClassIndex;
use crate::code_table::{FunctionIndex, UnitIndex};

/// Tier-2 eligibility classification computed once at unit load time.
///
/// Kept in 1 byte so `FunctionFacts` stays compact, and ordered so the
/// `Step::Switched` fast check (`fc >= FastCandidate::EntryLoop`) rejects
/// `None`, `Late` and `Mixed` in a single comparison.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum FastCandidate {
    /// Never enters Tier 2.
    #[default]
    None = 0,
    /// Has no loop that Tier 2 runs but a `foreach`. Most of those are short,
    /// so Tier 2 takes one over only once it has run for a while, and never
    /// starts the function.
    Late = 1,
    /// Contains both a Tier-2-clean loop and unsupported ops (`Op::Deopt`)
    /// reachable from function entry. Entered only on batch start/yield at
    /// `bc_to_fast` IPs proven not to reach `Op::Deopt` before a clean loop,
    /// never re-probed on `Step::Switched` returns inside dirty loops.
    Mixed = 2,
    /// Function entry (`ip == 0`) reaches a Tier-2-clean loop without hitting
    /// `Op::Deopt`, though later code (e.g. trailing `echo`) may deopt.
    /// Entered on batch start/yield and on `Step::Switched` at `ip == 0`.
    EntryLoop = 3,
    /// Every instruction is natively handled by Tier 2 (zero `Op::Deopt`).
    /// Safe to enter on any call entry or return.
    All = 4,
    /// A function with a native entry, including a packaged file whose
    /// first native instruction follows VM-owned class declarations.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    Native = 5,
    /// Entry may set up a native array snapshot. Still allow the existing
    /// Tier 2 loop when execution later reaches a work limit.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    NativeLoop = 6,
}

/// Where Tier 2 may take over a function that [`FastCandidate`] lets it run.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FastState {
    /// At its start, after a call, and from inside a loop.
    Active,
    /// Only from inside a loop, and not before that has run for a while:
    /// Tier 2 left the function soon after coming in, for a value of a type
    /// it does not take, and may well have to every time
    /// (see `CodeTable::rest_from_fast`).
    Resting,
    /// From inside a loop, also when the VM comes back to the function there:
    /// native code, which runs only its loops, did so for long the last time.
    Looping,
    /// Nowhere: Tier 2 cannot run it.
    Disabled,
}

impl FastCandidate {
    /// Computed once per worker and unit revision, including native leaves.
    /// The second answer says whether native code can start with the function.
    pub(crate) fn classify(body: &phera_bytecode::Function, local: Option<u32>) -> (Self, bool) {
        let candidate = crate::fast_tier::lower::classify_fast_candidate(body, local);
        #[cfg(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ))]
        // Native entry leaves PHP return, throw and finally dispatch
        // in the VM. Tier 2 keeps its own handler exclusion.
        if (body.handlers.is_empty() || body.name != "{main}")
            && !body.is_generator
            && !body.returns_reference
        {
            let starts = phera_jit::entry_candidate(body);
            let kind = match candidate {
                Self::None if starts || phera_jit::loop_candidate(body) => Self::Native,
                Self::Late if starts && body.iterators > 0 => Self::NativeLoop,
                other => other,
            };
            return (kind, starts && kind != Self::Late);
        }
        (candidate, false)
    }

    #[inline(always)]
    pub(crate) const fn from_bits(bits: u8) -> Self {
        match bits {
            1 => Self::Late,
            2 => Self::Mixed,
            3 => Self::EntryLoop,
            4 => Self::All,
            #[cfg(all(
                feature = "runtime-jit",
                target_pointer_width = "64",
                any(target_arch = "x86_64", target_arch = "aarch64")
            ))]
            5 => Self::Native,
            #[cfg(all(
                feature = "runtime-jit",
                target_pointer_width = "64",
                any(target_arch = "x86_64", target_arch = "aarch64")
            ))]
            6 => Self::NativeLoop,
            _ => Self::None,
        }
    }

    /// Whether native code runs such a function and Tier 2 does not.
    #[inline(always)]
    pub(crate) fn only_native(self) -> bool {
        #[cfg(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ))]
        return self == Self::Native;
        #[cfg(not(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        )))]
        false
    }

    /// Where Tier 2 may take such a function over at first.
    pub(crate) fn first_state(self) -> FastState {
        match self {
            Self::Late => FastState::Resting,
            _ => FastState::Active,
        }
    }
}

/// Compact leaf-body classification computed once at unit load time so direct,
/// static, and monomorphic method calls can elide trivial frames cleanly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FunctionLeaf {
    #[default]
    None,
    /// `[ReturnNull]`
    ReturnNull,
    /// `[LoadInt { dst, value }, Return { src }]` with `dst == src`
    ReturnInt(i32),
    /// `[LoadBool { dst, value }, Return { src }]` with `dst == src`
    ReturnBool(bool),
    /// `[LoadNull { dst }, Return { src }]` with `dst == src`: an explicit
    /// `return null;`, unlike [`FunctionLeaf::ReturnNull`], which may also be
    /// a body that ends without a return.
    ReturnExplicitNull,
    /// `[LoadConst { dst, constant }, Return { src }]` with `dst == src`: a
    /// literal string or float of the function's own file.
    ReturnConst(phera_bytecode::ConstId),
    /// `[Return { src }]` with `src < parameters`
    ReturnParam(u8),
    /// `[FetchProp { dst, path, mode: Read, is_this: true }, Return { src }]` with `dst == src`
    ReturnThisProp(phera_bytecode::PathId),
    /// `return isset($this->map[$key]);` when the path resolves to a plain slot.
    ReturnIsset(phera_bytecode::PathId),
    /// `return $this->map[$key];`, or any other path read as it is.
    ReturnPath(phera_bytecode::PathId),
    /// A strict comparison of the sole parameter to a literal selects a
    /// plain path read. Only that arm can skip the method frame.
    ReturnPathIfKey {
        path: phera_bytecode::PathId,
        literal: u16,
        equal: bool,
    },
    /// The non-null arm of a quiet fetch returns its result directly.
    ReturnNonNullPath(phera_bytecode::PathId),
    /// `return $this->map[$key] ?? null;`
    ReturnPathOrNull(phera_bytecode::PathId),
    /// `if (isset($this->map[$key])) { return $this->map[$key]; }`, then
    /// anything: the path returned. The first instruction has the one tested.
    ReturnIfIsset(phera_bytecode::PathId),
    /// `$this->map[$key] = $value;` and no more, of a method with exactly
    /// those two parameters.
    AssignPath(phera_bytecode::PathId),
    /// `unset($this->map[$key]);` and no more.
    UnsetPath(phera_bytecode::PathId),
    /// A non-object first argument takes the false arm of instanceof and returns unchanged.
    ReturnNonObjectParam,
    /// The sole argument goes to a parent method whose result is returned unchanged.
    ReturnParentCall,
    /// One arm of a pure integer comparison returns a literal or its input.
    GuardedReturn(GuardedReturn),
    /// A single argument combined with a literal integer.
    ReturnBinaryInt(phera_bytecode::BinaryOp, i32),
    /// One scalar binary operation over parameters or closure captures.
    ReturnBinary(
        phera_bytecode::BinaryOp,
        phera_bytecode::Reg,
        phera_bytecode::Reg,
    ),
}

/// What a call needs to know about the function it enters, read on every
/// call: one 64-byte record, aligned so that it is one cache line's worth
/// and never straddles two. What fewer calls read is in [`ColdFacts`].
#[derive(Clone)]
#[repr(align(64))]
pub(crate) struct FunctionFacts {
    /// The function's instructions, which the interpreter loop runs.
    pub(crate) instructions: Code,
    pub(crate) unit: UnitIndex,
    /// The function's number within its file, [`Self::NO_LOCAL`] for the
    /// file's top-level code (see [`FunctionFacts::local`]).
    local: u32,
    /// The file's top-level code, from which `CallDirect` counts.
    pub(crate) unit_first: FunctionIndex,
    pub(crate) registers: u16,
    pub(crate) parameters: u16,
    /// Parameters before the last one without a default value.
    pub(crate) required: u16,
    /// One bit per parameter with a declared type (see [`Self::MASKED`]).
    typed: u32,
    /// One bit per parameter that takes a reference or is variadic (see
    /// [`Self::MASKED`]): a `Send` to it is not a plain copy.
    special: u32,
    /// Where the function's method sites start among its file's
    /// ([`crate::unit_caches::UnitCache::method_sites`]).
    pub(crate) first_site: u32,
    /// Where the function's paths and their property sites start among its
    /// file's ([`crate::flat_paths`]).
    pub(crate) first_path: u32,
    /// The declared return type's built-in types, when there is a return type.
    pub(crate) return_mask: Option<TypeMask>,
    pub(crate) shape: FunctionShape,
    /// Packed call and return flags.
    pub(crate) call_flags: std::cell::Cell<u8>,
    /// Global first bindings grouped by post-instruction offset.
    pub(crate) bound_groups: std::cell::Cell<u16>,
    /// Tier-2 eligibility computed once at unit load time so non-candidate
    /// routes and dirty loops inside mixed functions pay zero Tier-2 overhead.
    pub(crate) fast_candidate: FastCandidate,
    /// Where Tier 2 may take this function over.
    pub(crate) fast_state: std::cell::Cell<FastState>,
    /// Leaf-body shape computed once at unit load time.
    pub(crate) leaf: FunctionLeaf,
    /// The class that declares this function as a method (a method frame's
    /// class scope), [`ClassIndex::INVALID`] for none (see
    /// [`FunctionFacts::class`]).
    class: ClassIndex,
}

const _: () = assert!(std::mem::size_of::<FunctionFacts>() == 64);

/// What a call reads about the function it enters only for some arguments:
/// kept at the same number as the [`FunctionFacts`], in a table of its own.
#[derive(Clone)]
pub(crate) struct ColdFacts {
    /// The declared built-in types of each parameter, for the one-bit check.
    pub(crate) parameter_masks: Arc<[TypeMask]>,
    /// One bit per parameter that takes a reference (the first 64).
    pub(crate) by_reference: u64,
}

impl ColdFacts {
    /// Whether parameter `index` is declared, by reference and not variadic.
    /// Asked only after [`FunctionFacts::takes_value`] said no.
    pub(crate) fn takes_reference(&self, facts: &FunctionFacts, index: usize) -> bool {
        index < facts.parameters as usize && index < 64 && self.by_reference & (1 << index) != 0
    }
}

impl FunctionFacts {
    const NO_LOCAL: u32 = u32::MAX;

    /// How many parameters [`Self::typed`] and [`Self::special`] have a bit
    /// for. A function with more is never [`FunctionShape::Plain`]: the
    /// binder takes its arguments, as it does a variadic function's.
    pub(crate) const MASKED: usize = u32::BITS as usize;

    /// Set only after every guard in the group has bound globally. The
    /// separate bitmap fits in the padding of the 64-byte facts record.
    pub(crate) const GUARD_GROUPS: usize = u16::BITS as usize;

    #[inline(always)]
    pub(crate) fn builtin_bit(ip: usize) -> u16 {
        1 << (ip % Self::GUARD_GROUPS)
    }

    #[inline(always)]
    pub(crate) fn builtin_bound(&self, ip: usize) -> bool {
        self.bound_groups.get() & Self::builtin_bit(ip) != 0
    }

    pub(crate) const CALL_PLAIN: u8 = 1 << 0;
    pub(crate) const CALL_UNTYPED: u8 = 1 << 1;
    pub(crate) const CALL_FAST_RETURN: u8 = 1 << 2;

    /// A direct call can return a value without entering its frame: the body
    /// is a [`FunctionLeaf`], and it is no generator and returns no reference.
    pub(crate) const CALL_DIRECT_LEAF: u8 = 1 << 3;

    /// The function's file declares `strict_types=1`: what a native function
    /// it calls reads as the caller's mode, without a look at the body.
    pub(crate) const CALL_STRICT_TYPES: u8 = 1 << 4;

    /// [`Self::CALL_SHORT_BODY`] says whether a callback's body is one that
    /// `calls::callback_bodies` runs: it has been looked at.
    pub(crate) const CALL_BODY_SEEN: u8 = 1 << 5;
    pub(crate) const CALL_SHORT_BODY: u8 = 1 << 6;

    /// Native code can start with the function: with a loop, and what comes
    /// before it. No other function looks for native code when it is called.
    pub(crate) const STARTS_NATIVE: u8 = 1 << 7;

    /// See [`Self::STARTS_NATIVE`].
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    pub(crate) fn starts_native(&self) -> bool {
        self.call_flags.get() & Self::STARTS_NATIVE != 0
    }

    /// Records what [`crate::worker_code::FastCandidates`] found.
    pub(crate) fn set_candidate(&mut self, (kind, native): (FastCandidate, bool)) {
        self.fast_candidate = kind;
        if native {
            *self.call_flags.get_mut() |= Self::STARTS_NATIVE;
        }
        self.reset_state();
    }

    /// Where Tier 2 or native code may take the function over at first.
    pub(crate) fn reset_state(&self) {
        self.fast_state.set(match self.only_loops_native() {
            true => FastState::Resting,
            false => self.fast_candidate.first_state(),
        });
    }

    /// Only native code runs the function, and only from inside a loop.
    pub(crate) fn only_loops_native(&self) -> bool {
        self.fast_candidate.only_native() && self.call_flags.get() & Self::STARTS_NATIVE == 0
    }

    /// Whether Tier 2 or native code looks at `ip` when the VM comes back to
    /// the function there.
    #[inline(always)]
    pub(crate) fn resumes_fast(&self, ip: usize) -> bool {
        self.fast_candidate > FastCandidate::Late
            && match self.fast_state.get() {
                FastState::Active => true,
                FastState::Looping => ip != 0,
                FastState::Resting | FastState::Disabled => false,
            }
    }

    /// Whether the function's file declares `strict_types=1`.
    #[inline(always)]
    pub(crate) fn strict_types(&self) -> bool {
        self.call_flags.get() & Self::CALL_STRICT_TYPES != 0
    }

    /// Records the `strict_types` of the function's file (see
    /// [`Self::CALL_STRICT_TYPES`]).
    fn with_strict_types(self, strict_types: bool) -> Self {
        if strict_types {
            self.call_flags
                .set(self.call_flags.get() | Self::CALL_STRICT_TYPES);
        }
        self
    }

    #[inline(always)]
    pub(crate) fn is_fast_return(&self) -> bool {
        self.call_flags.get() & Self::CALL_FAST_RETURN != 0
    }

    /// Declared-type bits for a caller checking positional arguments in order.
    pub(crate) fn typed_parameters(&self) -> u64 {
        u64::from(self.typed)
    }

    /// Whether parameter `index` has a declared type. Also true for every
    /// parameter of a function with more than [`Self::MASKED`]: their
    /// `parameter_masks` tell.
    pub(crate) fn is_typed(&self, index: usize) -> bool {
        index >= Self::MASKED || self.typed & (1 << index) != 0
    }

    /// `None` for a file's top-level code, else the function's number
    /// within the file.
    #[inline(always)]
    pub(crate) fn local(&self) -> Option<u32> {
        (self.local != Self::NO_LOCAL).then_some(self.local)
    }

    /// The class that declares this function as a method: a method frame's
    /// class scope.
    #[inline(always)]
    pub(crate) fn class(&self) -> Option<ClassIndex> {
        self.class.is_valid().then_some(self.class)
    }

    /// Makes this function a method of `class`.
    pub(crate) fn set_class(&mut self, class: ClassIndex) {
        debug_assert!(class.is_valid());
        self.class = class;
    }

    /// Makes the record of a function that an earlier request loaded what it
    /// was before that request ran it: a function of file `unit`, of no class
    /// until its class is declared.
    ///
    /// It names every field, so that a new one has to be sorted in here: what
    /// a request can change is written again, and the rest stays.
    pub(crate) fn renew(&mut self, unit: UnitIndex) {
        let Self {
            unit: file,
            class,
            fast_candidate: _,
            // Written again below.
            fast_state: _,
            bound_groups,
            // Only facts about the code are added while requests run
            // (`CALL_BODY_SEEN`, `CALL_SHORT_BODY`). They stay true, and
            // `STARTS_NATIVE` never changes.
            call_flags: _,
            instructions: _,
            local: _,
            unit_first: _,
            registers: _,
            parameters: _,
            required: _,
            typed: _,
            special: _,
            first_site: _,
            first_path: _,
            return_mask: _,
            shape: _,
            leaf: _,
        } = self;
        *file = unit;
        *class = ClassIndex::INVALID;
        debug_assert_eq!(bound_groups.get(), 0, "only a snapshot fills it");
        // Also a function that Tier 2 gave up on, or left to rest, gets its
        // chance again, as when each request made its own record.
        self.reset_state();
    }

    /// Whether every declared parameter takes a copy of its argument (none
    /// is by reference or variadic), so that no argument can be one a
    /// reference was expected for.
    pub(crate) fn takes_values_only(&self) -> bool {
        self.special == 0 && self.parameters as usize <= Self::MASKED
    }

    /// The same for every parameter but the first.
    pub(crate) fn takes_values_after_first(&self) -> bool {
        self.special & !1 == 0 && self.parameters as usize <= Self::MASKED
    }

    /// Whether parameter `index` is declared and takes a copy of its
    /// argument: it is neither by reference nor variadic.
    pub(crate) fn takes_value(&self, index: usize) -> bool {
        index < (self.parameters as usize).min(Self::MASKED) && self.special & (1 << index) == 0
    }

    /// The facts at a number of a function the request has not loaded: no
    /// unit, no code. They are never run (see `crate::code_table::CodeTable`).
    pub(crate) fn placeholder() -> (Self, ColdFacts) {
        Self::bind(
            (UnitIndex(u32::MAX), FunctionIndex(u32::MAX), None),
            FunctionSignature {
                registers: 0,
                parameters: 0,
                required: 0,
                typed: 0,
                special: 0,
                by_reference: 0,
                parameter_masks: std::sync::Arc::from([]),
                return_mask: None,
                shape: phera_bytecode::FunctionShape::Plain,
            },
            (Default::default(), false, false),
        )
    }

    pub(crate) fn bind(
        (unit, unit_first, local): (UnitIndex, FunctionIndex, Option<u32>),
        signature: FunctionSignature,
        (instructions, strict_types, returns_value): (Code, bool, bool),
    ) -> (Self, ColdFacts) {
        let (facts, cold) = Self::bind_code((unit, unit_first, local), signature, instructions);
        if !returns_value {
            let flags = facts.call_flags.get();
            facts.call_flags.set(flags & !Self::CALL_DIRECT_LEAF);
        }
        (facts.with_strict_types(strict_types), cold)
    }

    fn bind_code(
        (unit, unit_first, local): (UnitIndex, FunctionIndex, Option<u32>),
        mut signature: FunctionSignature,
        instructions: Code,
    ) -> (Self, ColdFacts) {
        if signature.parameters as usize > Self::MASKED {
            signature.shape = FunctionShape::General;
            signature.typed = u64::MAX;
        }
        let mut call_flags = 0u8;
        if signature.shape == FunctionShape::Plain {
            call_flags |= Self::CALL_PLAIN;
        }
        if signature.typed == 0 {
            call_flags |= Self::CALL_UNTYPED;
        }
        if local.is_some() && signature.return_mask.is_none() {
            call_flags |= Self::CALL_FAST_RETURN;
        }
        let leaf = if signature.shape == FunctionShape::Plain {
            use phera_bytecode::{FetchMode, Instruction as I};
            // Every compiled PHP function ends with a trailing fallback `ReturnNull`;
            // strip it when preceded by an unconditional return sequence.
            let body = match instructions.as_ref() {
                [head @ .., I::ReturnNull] if !head.is_empty() => head,
                slice => slice,
            };
            match body {
                [I::ReturnNull] => FunctionLeaf::ReturnNull,
                [I::LoadInt { dst, value }, I::Return { src }] if dst == src => {
                    FunctionLeaf::ReturnInt(*value)
                }
                [I::LoadBool { dst, value }, I::Return { src }] if dst == src => {
                    FunctionLeaf::ReturnBool(*value)
                }
                [I::LoadNull { dst }, I::Return { src }] if dst == src => {
                    FunctionLeaf::ReturnExplicitNull
                }
                [I::LoadConst { dst, constant }, I::Return { src }] if dst == src => {
                    FunctionLeaf::ReturnConst(*constant)
                }
                [I::Return { src }]
                    if src.index() < signature.parameters as usize
                        && src.index() <= u8::MAX as usize =>
                {
                    FunctionLeaf::ReturnParam(src.0 as u8)
                }
                [
                    I::FetchProp {
                        dst,
                        path,
                        mode: FetchMode::Read,
                        is_this: true,
                        ..
                    },
                    I::Return { src },
                ] if dst == src => FunctionLeaf::ReturnThisProp(*path),
                [
                    I::Fetch {
                        dst,
                        path,
                        mode: FetchMode::Read,
                    },
                    I::Return { src },
                ] if dst == src => FunctionLeaf::ReturnPath(*path),
                [
                    I::LoadBool {
                        dst: result,
                        value: false,
                    },
                    I::Fetch {
                        dst,
                        path,
                        mode: FetchMode::Isset,
                    },
                    I::JumpIfNull { value, target, .. },
                    I::LoadBool {
                        dst: yes,
                        value: true,
                    },
                    I::Return { src },
                ] if result == yes
                    && result.index() >= usize::from(signature.parameters)
                    && src == result
                    && dst == value
                    && dst != result
                    && target.index() == 4 =>
                {
                    FunctionLeaf::ReturnIsset(*path)
                }
                [
                    I::Fetch {
                        dst,
                        path,
                        mode: FetchMode::Quiet,
                    },
                    I::JumpIfNull { value, target, .. },
                    I::Jump { target: done },
                    ..,
                ] if dst == value
                    && target.index() == 3
                    && matches!(body.get(done.index()), Some(I::Return { src }) if src == dst) =>
                {
                    FunctionLeaf::ReturnNonNullPath(*path)
                }
                [
                    I::Fetch {
                        dst,
                        path,
                        mode: FetchMode::Quiet,
                    },
                    I::JumpIfNotNull { value, target, .. },
                    otherwise @ ..,
                ] if dst == value
                    && matches!(body.get(target.index()), Some(I::Return { src }) if src == dst) =>
                {
                    match otherwise {
                        [I::LoadNull { dst: null }, I::Return { .. }]
                            if null == dst && target.index() == 3 =>
                        {
                            FunctionLeaf::ReturnPathOrNull(*path)
                        }
                        _ => FunctionLeaf::ReturnNonNullPath(*path),
                    }
                }
                [
                    I::Fetch {
                        dst: tested,
                        mode: FetchMode::Isset,
                        ..
                    },
                    I::JumpIfNull { value, .. },
                    I::Clear { reg },
                    I::Fetch {
                        dst,
                        path,
                        mode: FetchMode::Read,
                    },
                    I::Return { src },
                    ..,
                ] if value == tested && reg == tested && src == dst => {
                    FunctionLeaf::ReturnIfIsset(*path)
                }
                [
                    I::AssignPath { path, src, .. } | I::AssignPathFromLocal { path, src, .. },
                    I::Clear { .. } | I::ClearSet { .. },
                ] if src.index() == 1 && signature.parameters == 2 => {
                    FunctionLeaf::AssignPath(*path)
                }
                [I::UnsetPath { path }] => FunctionLeaf::UnsetPath(*path),
                [I::InstanceOfBranch { src, target, .. }, ..]
                    if src.index() == 0
                        && signature.parameters == 1
                        && matches!(body.get(target.index()), Some(I::Return { src: result }) if result == src) =>
                {
                    FunctionLeaf::ReturnNonObjectParam
                }
                [
                    I::InitStaticCall {
                        binding: phera_bytecode::ClassBinding::Forward,
                        ..
                    },
                    I::SendLocal { local },
                    I::Call {
                        dst,
                        result: phera_bytecode::CallResult::Used,
                    },
                    I::Return { src },
                ] if signature.parameters == 1 && local.index() == 0 && dst == src => {
                    FunctionLeaf::ReturnParentCall
                }
                [I::BinaryInt { op, dst, lhs, rhs }, I::Return { src }]
                    if signature.parameters == 1 && lhs.index() == 0 && dst == src =>
                {
                    FunctionLeaf::ReturnBinaryInt(*op, *rhs)
                }
                [I::Binary { op, dst, lhs, rhs }, I::Return { src }] if dst == src => {
                    FunctionLeaf::ReturnBinary(*op, *lhs, *rhs)
                }
                [
                    I::LoadConst { .. },
                    I::BinaryBranch { .. } | I::BinaryBranchIf { .. },
                    ..,
                ] if signature.parameters == 1 => {
                    guarded::keyed_path(body).unwrap_or(FunctionLeaf::None)
                }
                _ if signature.parameters != 0 => {
                    GuardedReturn::classify(body, signature.parameters)
                        .map_or(FunctionLeaf::None, FunctionLeaf::GuardedReturn)
                }
                _ => FunctionLeaf::None,
            }
        } else {
            FunctionLeaf::None
        };
        if signature.special == 0
            && matches!(
                leaf,
                FunctionLeaf::ReturnParam(_)
                    | FunctionLeaf::ReturnNonObjectParam
                    | FunctionLeaf::GuardedReturn(_)
                    | FunctionLeaf::ReturnBinary(..)
                    | FunctionLeaf::ReturnBinaryInt(..)
                    | FunctionLeaf::ReturnNull
                    | FunctionLeaf::ReturnExplicitNull
                    | FunctionLeaf::ReturnInt(_)
                    | FunctionLeaf::ReturnConst(_)
                    | FunctionLeaf::ReturnBool(_)
            )
        {
            call_flags |= Self::CALL_DIRECT_LEAF;
        }
        let hot = Self {
            instructions,
            unit,
            local: local.unwrap_or(Self::NO_LOCAL),
            unit_first,
            registers: signature.registers,
            parameters: signature.parameters,
            required: signature.required,
            // The low bits: of a function with more parameters, `typed` is
            // all ones and `takes_values_only` is false.
            typed: signature.typed as u32,
            special: signature.special as u32,
            first_site: 0,
            first_path: 0,
            return_mask: signature.return_mask,
            shape: signature.shape,
            call_flags: std::cell::Cell::new(call_flags),
            bound_groups: std::cell::Cell::new(0),
            fast_candidate: FastCandidate::None,
            fast_state: std::cell::Cell::new(FastState::Active),
            leaf,
            class: ClassIndex::INVALID,
        };
        let cold = ColdFacts {
            parameter_masks: signature.parameter_masks,
            by_reference: signature.by_reference,
        };
        (hot, cold)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// Every field of a record, by name. `CALL_BODY_SEEN` and
    /// `CALL_SHORT_BODY` are left out: they may outlive a request.
    fn fields(facts: &FunctionFacts) -> Vec<(&'static str, String)> {
        macro_rules! list {
            ($($name:ident),*) => {{
                let FunctionFacts { instructions, call_flags, $($name),* } = facts;
                let kept = FunctionFacts::CALL_BODY_SEEN | FunctionFacts::CALL_SHORT_BODY;
                vec![
                    ("instructions", format!("{:p}", instructions.as_ref())),
                    ("call_flags", format!("{:?}", call_flags.get() & !kept)),
                    $((stringify!($name), format!("{:?}", $name))),*
                ]
            }};
        }
        list!(
            unit,
            local,
            unit_first,
            registers,
            parameters,
            required,
            typed,
            special,
            first_site,
            first_path,
            return_mask,
            shape,
            bound_groups,
            fast_candidate,
            fast_state,
            leaf,
            class
        )
    }

    /// `renew` gives a file's next request the record that loading the file
    /// for the first time gives, whatever the last request did.
    #[test]
    fn a_renewed_record_is_like_a_new_one() {
        let php = r#"<?php
            class Post {
                public $title = 'a';
                function title() { return $this->title; }
                function sum(int $n, &$out, ...$more): int {
                    for ($i = 0; $i < $n; $i++) $out += $i;
                    return $out;
                }
            }
            function first($a, $b = 1) { return $a; }
            function smaller($a, $b) { return $a['n'] <=> $b['n']; }
            foreach ([1, 2] as $n) { strlen($n); }
        "#;
        let unit = Arc::new(phera_compiler::compile(php, "post.php").unwrap());
        let mut code = crate::code_table::CodeTable::default();
        let first = code.load(&unit);
        let mut states = Vec::new();
        for number in 0..=unit.functions.len() as u32 {
            let new = code.facts(FunctionIndex(first.0 + number)).clone();
            for state in [
                FastState::Active,
                FastState::Resting,
                FastState::Disabled,
                new.fast_state.get(),
            ] {
                let mut used = new.clone();
                used.unit = UnitIndex(new.unit.0 + 3);
                used.set_class(ClassIndex::from_number(5));
                used.fast_state.set(state);
                let seen = FunctionFacts::CALL_BODY_SEEN | FunctionFacts::CALL_SHORT_BODY;
                used.call_flags.set(used.call_flags.get() | seen);
                assert_ne!(fields(&used), fields(&new));
                used.renew(new.unit);
                assert_eq!(fields(&used), fields(&new));
            }
            states.push(new.fast_state.get());
        }
        states.dedup();
        assert!(states.len() > 1, "all functions start alike: {states:?}");
    }
}
