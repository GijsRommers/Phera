//! Tier-2 compact register VM (`FastVm`) in 100% safe Rust.
//!
//! Hot PHP functions (functions with a Tier-2-clean loop or clean direct
//! recursion) are lazily lowered from 16-byte general bytecode into 8-byte
//! `Copy` [`FastOp`] instructions running on raw `(tags: [u8; 512], bits: [u64; 512])`
//! register windows (zero bounds checks, raw 64-bit `i64`/`f64`, zero-alloc
//! `TAG_CONST` constants). Pure-scalar inner loops are further specialized into
//! tagless stack-array [`scalar_loop::ScalarLoop`] kernels, and pure-integer
//! self-recursive functions into raw-`i64` [`int_rec::IntRecFunc`] kernels.

mod borrowed;
pub(crate) mod dynamic_calls;
pub(crate) mod exec;
pub(crate) mod foreach;
mod inline;
pub(crate) mod int_rec;
pub(crate) mod list_loop;
pub(crate) mod lower;
pub(crate) mod named_calls;
pub(crate) mod offers;
pub(crate) mod oop;
pub(crate) mod scalar_loop;
pub(crate) mod stack;

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU16, AtomicU32, Ordering};

use phera_bytecode::TypeMask;

use crate::calls::execution_loop::Position;
use crate::code_table::FunctionIndex;

pub(crate) use stack::FastStack;

/// Dense register tag values in `FastStack::tags`.
pub(crate) const TAG_UNINIT: u8 = 0;
pub(crate) const TAG_NULL: u8 = 1;
pub(crate) const TAG_BOOL: u8 = 2;
pub(crate) const TAG_INT: u8 = 3;
pub(crate) const TAG_FLOAT: u8 = 4;
/// Immutable unit constant by `(unit_cache_const_id: u32)` — zero alloc/drop!
/// The number counts the literals of the running function's file: a literal
/// that a call or a return takes to a function of another file goes as a value.
pub(crate) const TAG_CONST: u8 = 5;
/// Heap slot index (`u32`) into `FastStack::heap` — ONLY tag that may own
/// memory or hold a PHP reference!
pub(crate) const TAG_HEAP: u8 = 6;

/// Comparison sub-opcodes encoded in `FastOp::a` (low 4 bits) or `FastOp::imm`.
pub(crate) const CMP_EQ: u8 = 0;
pub(crate) const CMP_NE: u8 = 1;
pub(crate) const CMP_IDENT: u8 = 2;
pub(crate) const CMP_NOT_IDENT: u8 = 3;
pub(crate) const CMP_LT: u8 = 4;
pub(crate) const CMP_LE: u8 = 5;
pub(crate) const CMP_GT: u8 = 6;
pub(crate) const CMP_GE: u8 = 7;

/// Compact 8-byte Tier-2 instruction (`8` instructions per 64-byte cache line).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct FastOp {
    pub(crate) op: Op,
    pub(crate) a: u8,
    pub(crate) b: u8,
    pub(crate) c: u8,
    pub(crate) imm: i32,
}

const _: () = assert!(std::mem::size_of::<FastOp>() == 8);

impl FastOp {
    #[inline(always)]
    pub(crate) const fn new(op: Op, a: u8, b: u8, c: u8, imm: i32) -> Self {
        Self { op, a, b, c, imm }
    }
}

/// Dense 1-byte Tier-2 opcode table.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    // Specialized unboxed inner-loop entry (guarded fallback to tagged ops)
    EnterScalarLoop,
    /// In front of a loop that native code can go on with (see `offers.rs`);
    /// for a loop over numbers in the place of its `EnterScalarLoop`.
    OfferLoop,
    EnterListLoop,

    // Fused rotated-loop latches
    IncLoopLtImm,
    IncLoopLeImm,
    DecLoopGeImm,
    DecLoopGtImm,
    IncLoopLtReg,
    IncLoopLeReg,
    DecLoopGeReg,
    DecLoopGtReg,

    // Float-first arithmetic
    AddF64,
    SubF64,
    MulF64,
    DivF64,
    MulF64Imm,
    AddF64Imm,
    SubF64Imm,

    // Int-first arithmetic
    AddNum,
    SubNum,
    MulNum,
    DivNum,
    ModInt,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,

    // Immediate integer arithmetic
    AddImm,
    SubImm,
    MulImm,
    ModImm,
    BitAndImm,
    BitOrImm,
    BitXorImm,
    ShlImm,
    ShrImm,

    // Compound local updates
    AddAssign,
    SubAssign,
    MulAssign,
    MulAddAssign,
    StrAppend,

    // `foreach` by value over an array (see `foreach.rs`)
    /// Starts the loop in register `b` over the array in `a`.
    IterStart,
    /// The next element of the loop in `b` goes to `a`; after the last one, on
    /// to `imm`.
    IterNext,
    /// The same, and its key goes to `c`.
    IterNextKeyed,
    /// Ends the loop in `a`.
    IterEnd,

    // Constants, moves, clears
    LoadInt,
    LoadF64,
    LoadBool,
    LoadNull,
    LoadConstRef,
    NewArray,
    Move,
    Assign,
    AssignTake,
    Clear,

    // Unary, casts, builtins
    NegNum,
    NotBool,
    BitNotInt,
    CastInt,
    CastFloat,
    CastBool,
    StrLen,
    /// `echo` of a string into [`FastStack::echo`](crate::fast_tier::FastStack),
    /// when the VM opened it for this run.
    Echo,

    // Inc/Dec
    IncLocalFast,
    DecLocalFast,
    IncDecLocal,

    // Comparisons & branches
    CmpNum,
    Jump,
    JumpIf,
    JumpIfNot,
    /// Whether register `a` has the tag `c`, which is that of null; and at the
    /// start of a function, over the code that gives a parameter its default
    /// value, that of a register without a value.
    JumpIfNull,
    JumpIfNotNull,
    BranchCmp,
    BranchLtImm,
    BranchLeImm,
    BranchGtImm,
    BranchGeImm,
    BranchEqImm,
    BranchNeImm,
    BranchIdentImm,
    BranchNotIdentImm,

    // In-loop array operations (direct `Storage::List` fast paths + COW/ref safe)
    ArrGetInt,
    Arr2DGetInt,
    ArrSetInt,
    Arr2DSetInt,
    ArrAddAssignInt,
    ArrAddFromArr,
    ArrAddFromArrLoop,
    Arr2DMulAddLoop,
    ArrUnsetStepLoop,
    ArrSetRegStepLoop,
    ArrPush,
    ArrPushFromArr,
    ArrUnsetInt,

    // In-loop direct calls & returns
    CallSelf1,
    CallSelf2,
    CallNoop,
    CallFast,
    ReturnReg,
    RetIntImm,
    ReturnNull,

    // In-loop OOP: properties, methods, static calls, and object construction
    FetchProp,
    PropAddAssign,
    AssignProp,
    IncDecProp,
    PropArrPush,
    ArrPropGet,
    /// A static property, by the path `imm`. What it does is in `c`:
    /// [`STATIC_READ`] into `a`, [`STATIC_WRITE`] of `b`, or, as in
    /// `IncDecProp`, a step up or down whose result goes to `a`.
    StaticProp,
    /// A value made outside the loop, into `a`: what `c` says
    /// ([`NEW_CLASS_CONST`] and those after it). They share an op
    /// because every arm of the loop, and every call in it, can cost all the
    /// others the register that the position is kept in.
    NewValue,
    FetchThis,
    CallMethod,
    CallStatic,
    CallDynamic,
    NewObj0,
    /// `a` is 1 to make the object first, for arguments that make or free
    /// other objects.
    BeginNew,
    SendNew,
    FinishNew,

    // Exact deoptimization escape hatch
    Deopt,
}

/// Compact descriptor for a pure straight-line scalar leaf function that
/// a call can evaluate without pushing a `FastFrame`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum LeafBody {
    /// `[ReturnReg(param)]` (`param < param_count`).
    ReturnParam { param: u8 },
    /// `[RetIntImm(value)]`.
    ReturnInt(i32),
    /// `[ReturnNull]`.
    ReturnNull,
    /// `[AddNum|SubNum|MulNum(dst, p0, p1), ReturnReg(dst)]`.
    BinParamParam { kind: u8, lhs: u8, rhs: u8 },
    /// `[AddImm|SubImm|MulImm(dst, p0, imm), ReturnReg(dst)]`.
    BinParamImm { kind: u8, lhs: u8, imm: i32 },
}

/// A static call by name, or a call of a value (`$next($request)`), whose
/// arguments the loop can work out in its own frame: its `InitStaticCall`,
/// `InitDynamicCall` or `InitMethodCall` up to its `Call` are one [`Op::CallStatic`] or
/// [`Op::CallDynamic`]. A call of a function by name (`named_calls`) is an
/// [`Op::CallFast`], and has only the two positions here.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticCall {
    /// The bytecode IP of the instruction that finds the callee.
    pub(crate) init: u32,
    /// The bytecode IP to go on at after the call.
    pub(crate) after: u32,
    /// The first of its arguments in [`FastFunction::argument_registers`].
    pub(crate) first_argument: u32,
    pub(crate) arguments: u8,
    /// One bit per argument that leaves its register.
    pub(crate) taken: u16,
}

/// `$user->grade($a * 2)`, an [`Op::CallDynamic`] whose `b` is the number of
/// this above the registers of its frame. It is not a part of [`StaticCall`]:
/// what `run_fast` reads of a call stays as small as it was.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MethodCall {
    /// The bytecode IP of its `InitMethodCall`.
    pub(crate) init: u32,
    /// The register of the object.
    pub(crate) receiver: u8,
    /// Whether that is a temporary, which the bytecode empties before the call.
    pub(crate) taken: bool,
}

/// In `FastOp::c` of [`Op::NewValue`]: a constant of a class that the code
/// names. `imm` is the position of its instruction, which has both names.
pub(crate) const NEW_CLASS_CONST: u8 = 0;
/// The text in register `imm` with that in `b` after it. Both stay there.
pub(crate) const NEW_CONCAT: u8 = 1;
/// How many elements the array in `b` has.
pub(crate) const NEW_COUNT: u8 = 2;
/// The array literal in `a`, whose element at position `imm` gets the value of
/// `b`. The first time that makes the array, from a constant with its keys.
pub(crate) const NEW_FILLED: u8 = 3;
/// The same with a temporary, which is empty afterwards.
pub(crate) const NEW_FILLED_TAKE: u8 = 4;

/// In `FastOp::c` of [`Op::StaticProp`], above the four steps up and down.
pub(crate) const STATIC_READ: u8 = 4;
pub(crate) const STATIC_WRITE: u8 = 5;

/// The most arguments of a call that Tier 2 makes.
pub(crate) const MAX_ARGUMENTS: usize = 16;

/// Above the argument count in `FastOp::c` of [`Op::CallFast`]: the arguments
/// stay in the caller's registers.
pub(crate) const CALL_COPIES: u8 = 1 << 7;
/// The same: the op also does the `AssignTake` that follows the call.
pub(crate) const CALL_ASSIGNS: u8 = 1 << 6;

/// Lazily compiled Tier-2 representation of a single PHP function.
pub(crate) struct FastFunction {
    pub(crate) index: FunctionIndex,
    pub(crate) ops: Box<[FastOp]>,
    /// Original bytecode IP for each `FastOp`, consulted only on deopt/yield.
    pub(crate) bc_ip: Box<[u32]>,
    /// Original bytecode IP -> `FastOp` index (`u16::MAX` when fused/invalid).
    pub(crate) bc_to_fast: Box<[u16]>,
    /// Flat float constant pool indexed by `Op::LoadF64::imm`.
    pub(crate) f64_consts: Box<[f64]>,
    /// Specialized unboxed inner scalar loops referenced by `Op::EnterScalarLoop`.
    pub(crate) scalar_loops: Box<[scalar_loop::ScalarLoop]>,
    /// Specialized hoisted single-list loops referenced by `Op::EnterListLoop`.
    pub(crate) list_loops: Box<[list_loop::ListLoop]>,
    /// Optional pure-`i64` self-recursion kernel (`fibo_r`, `Ack`, etc.).
    pub(crate) int_rec: Option<int_rec::IntRecFunc>,
    /// Optional pure straight-line scalar leaf body for a call without a frame.
    pub(crate) leaf_body: Option<LeafBody>,
    /// How often Tier 2 left this function for a value of a type it does not
    /// take. Only whether that is the first time counts.
    pub(crate) type_deopts: AtomicU8,
    /// For the body of a closure, the class scope it runs in here: another
    /// closure of the same body can be bound to another class
    /// (`oop::adopt_scope`).
    pub(crate) closure_scope: AtomicU32,
    /// The registers of its frame: those of the bytecode, and above them two
    /// for each `foreach` (see `foreach.rs`).
    pub(crate) reg_count: u8,
    /// How many `foreach` loops have registers.
    pub(crate) loops: u8,
    pub(crate) local_count: u8,
    pub(crate) typed_params: u64,
    /// One bit per parameter, of the first eight, that keeps its argument for
    /// as long as the function runs: the call can lend it (`borrowed.rs`).
    pub(crate) kept_params: u8,
    pub(crate) param_masks: Arc<[TypeMask]>,
    pub(crate) return_mask: Option<TypeMask>,
    /// Per parameter, one bit for each tag of which it takes every value as
    /// it is. Heap values have none: those are looked at out of line.
    pub(crate) accepts: Box<[u8]>,
    /// The same for the declared return type.
    pub(crate) returns: u8,
    /// How many arguments a call must pass at least, and how many more it
    /// may. A function that Tier 2 cannot enter asks for 255.
    pub(crate) required: u8,
    pub(crate) optional: u8,
    /// How many tags from its base on have to be empty when it starts, other
    /// than those of its arguments: its registers and, above those, the ones
    /// in which it puts arguments for a static call, and those of the functions
    /// that were put into it.
    pub(crate) clean: u16,
    /// The first function of the file it is in: `TAG_CONST` counts the
    /// literals of one file.
    pub(crate) unit: FunctionIndex,
    /// The registers of the arguments of its calls: those of its method sites
    /// (the same places as in `Function::site_arguments`), then those of
    /// `static_calls`.
    pub(crate) argument_registers: Box<[u8]>,
    pub(crate) static_calls: Box<[StaticCall]>,
    pub(crate) method_calls: Box<[MethodCall]>,
    /// For how long it is right about the functions it calls by name.
    pub(crate) bound_names: named_calls::BoundNames,
    /// For a function with a loop that native code may run.
    pub(crate) hand_over: Option<HandOver>,
    /// For each of `scalar_loops` that native code may run.
    pub(crate) offers: Box<[Option<HandOver>]>,
    /// The loops with calls that native code may run.
    pub(crate) loop_offers: Box<[offers::LoopOffer]>,
}

/// When Tier 2 stops after the first rounds of a loop to let native code go
/// on with it. Each time that native code does not, that is left out for
/// longer: for the next 8 times, then 16, up to 1024. The first time does not
/// count, because the runtime compiler waits for a second visit.
/// It stays with the code, which requests share: the next request would find
/// out the same again, and it decides only when to stop, never what runs.
#[derive(Default)]
pub(crate) struct HandOver {
    length: AtomicU16,
    left: AtomicU16,
}

impl HandOver {
    /// Whether to stop this time.
    pub(crate) fn due(&self) -> bool {
        let left = self.left.load(Ordering::Relaxed);
        self.left.store(left.saturating_sub(1), Ordering::Relaxed);
        left == 0
    }

    /// Whether native code went on with the loop.
    pub(crate) fn done(&self, accepted: bool) {
        let (length, left) = match self.length.load(Ordering::Relaxed) {
            _ if accepted => (0, 0),
            0 => (1, 0),
            length => {
                let next = (length * 2).clamp(8, 1024);
                (next, next)
            }
        };
        self.length.store(length, Ordering::Relaxed);
        self.left.store(left, Ordering::Relaxed);
    }
}

impl FastFunction {
    /// How many of its registers the bytecode knows.
    #[inline(always)]
    pub(crate) fn bytecode_registers(&self) -> usize {
        self.reg_count as usize - foreach::REGISTERS * self.loops as usize
    }

    /// Whether the rounds of the loop at the bytecode `ip` only count, so that
    /// its kernel does not go round.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    pub(crate) fn counts_at_once(&self, ip: usize) -> bool {
        self.scalar_loops.iter().any(|counted| {
            counted.ops.len() == 1
                && counted
                    .fast_ips
                    .first()
                    .and_then(|&at| self.bc_ip.get(usize::from(at)))
                    .is_some_and(|&start| start as usize == ip)
        })
    }

    /// The registers of `count` arguments from `first` on.
    #[inline(always)]
    pub(crate) fn arguments(&self, first: u32, count: usize) -> &[u8] {
        let first = first as usize;
        self.argument_registers
            .get(first..first + count)
            .unwrap_or_default()
    }

    /// The class scope of a closure with this body.
    #[inline(always)]
    pub(crate) fn closure_scope(&self) -> Option<crate::classes::ClassIndex> {
        let number = self.closure_scope.load(Ordering::Relaxed);
        let class = crate::classes::ClassIndex::from_number(number);
        class.is_valid().then_some(class)
    }

    /// Whether a call with `count` arguments can run here.
    #[inline(always)]
    pub(crate) fn takes(&self, count: usize) -> bool {
        (count as u8).wrapping_sub(self.required) <= self.optional
    }
}

/// What Tier 2 has for a function beyond its ordinary instructions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kernel {
    /// A loop over numbers or list elements.
    Loop,
    /// Recursion on integers.
    Recursion,
}

/// The functions of a file that the interpreter has a [`Kernel`] for, by their
/// place in `unit.functions`. For a build, which then compiles one only if it
/// does better.
pub fn kernel_functions(unit: &Arc<phera_bytecode::CompiledUnit>) -> Vec<(usize, Kernel)> {
    use crate::function_facts::FastCandidate;
    let mut code = None;
    let mut tier_two = |index: usize| {
        let (code, first) = code.get_or_insert_with(|| {
            let mut code = crate::code_table::CodeTable::default();
            let first = code.load(unit);
            (code, first)
        });
        let (fast, _) = lower::lower_function(code, code.declared(*first, index), true)?;
        let whole_loop = |op: &FastOp| {
            matches!(
                op.op,
                Op::ArrAddFromArr
                    | Op::ArrAddFromArrLoop
                    | Op::Arr2DMulAddLoop
                    | Op::Arr2DSetInt
                    | Op::ArrUnsetStepLoop
                    | Op::ArrSetRegStepLoop
            )
        };
        let recursion = fast.int_rec.as_ref();
        if recursion.is_some_and(|rec| rec.kernel != int_rec::RecKernel::General) {
            return Some(Kernel::Recursion);
        }
        let loops = !fast.scalar_loops.is_empty()
            || !fast.list_loops.is_empty()
            || fast.ops.iter().any(whole_loop);
        loops.then_some(Kernel::Loop)
    };
    let kernel = |(index, function): (usize, &phera_bytecode::Function)| {
        let candidate = lower::classify_fast_candidate(function, Some(index as u32));
        let found = match candidate {
            FastCandidate::None | FastCandidate::Late => None,
            _ => tier_two(index),
        };
        let found = found.or_else(|| adds_by_key(function).then_some(Kernel::Loop));
        Some((index, found?))
    };
    unit.functions
        .iter()
        .enumerate()
        .filter_map(kernel)
        .collect()
}

/// `foreach ($from as $key => $value) { $sum[$key] += $value; }`.
fn adds_by_key(function: &phera_bytecode::Function) -> bool {
    let matches_at = |(at, instruction): (usize, &phera_bytecode::Instruction)| match *instruction {
        phera_bytecode::Instruction::IterNextKeyed { key, value, .. } => {
            crate::calls::execution_loop::match_keyed_add_loop_fn(function, at, key, value)
                .is_some()
        }
        _ => false,
    };
    function.instructions.iter().enumerate().any(matches_at)
}

/// Cached compilation status of a `FunctionIndex` inside `CodeTable`.
#[derive(Clone)]
pub(crate) enum FastEntry {
    Unchecked,
    Ineligible,
    Compiled(Arc<FastFunction>),
}

/// Outcome of running a burst in `FastVm`.
pub(crate) enum FastExit {
    /// Entry frame returned cleanly to its caller in `Machine::run`.
    Returned(Position),
    /// Deoptimized back to `Vm::registers`/`Vm::call_stack` at `position`.
    Deopt {
        position: Position,
        yield_now: bool,
        /// The function that Tier 2 left for a value of a type it does not
        /// take, when that was not the first time. If it did so soon after
        /// coming in, the function has to rest (`CodeTable::rest_from_fast`).
        left_again: Option<FunctionIndex>,
        /// When `Some`, compile this newly reached Tier-2 callee method/ctor
        /// and immediately resume Tier 2 without bouncing through Tier 1.
        compile_callee: Option<FunctionIndex>,
    },
}

#[cfg(test)]
mod tests {
    /// The first refusal is free. After that native code is asked less and
    /// less often, until it takes a loop again.
    #[test]
    fn refused_loops_are_offered_less_often() {
        let hand_over = super::HandOver::default();
        let skipped = || (0..5000).take_while(|_| !hand_over.due()).count();
        assert_eq!(skipped(), 0);
        for expected in [0, 8, 16, 32, 64, 128, 256, 512, 1024, 1024] {
            hand_over.done(false);
            assert_eq!(skipped(), expected);
        }
        hand_over.done(true);
        assert_eq!(skipped(), 0);
    }
}
