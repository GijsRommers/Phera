//! Lazy bytecode -> Tier-2 [`FastFunction`] lowerer with:
//! - Static clean-loop / self-recursion eligibility check (eliminates deopt
//!   thrashing on OOP, native, and HTTP workloads)
//! - Float-type-hint propagation (emits float-first `AddF64`/`SubF64`/`MulF64`
//!   ops for float-dominated loops like `mandel`/`mandel2`/`heapsort`)
//! - General peephole fusions (`IncLoop*`, `DecLoop*`, `RetIntImm`,
//!   `ArrAddFromArr`, `CallSelf1`, `CallSelf2`, `CallNoop`, producer+`Assign`)

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU32};

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallbackArguments, CastKind, CompiledUnit, Constant, FetchMode,
    Function, IncDec, Instruction as I, IterId, PathBase, PathId, Reg, Step, Target, TypeMask,
    UnaryOp,
};
use smallvec::SmallVec;

use crate::calls::execution_loop::match_keyed_add_loop_fn;
use crate::code_table::{CodeTable, FunctionIndex, FunctionShape};
use crate::fast_tier::borrowed;
use crate::fast_tier::foreach;
use crate::fast_tier::inline;
use crate::fast_tier::named_calls::{self, BoundNames, NamedCall};
use crate::fast_tier::offers;
use crate::fast_tier::{
    CALL_ASSIGNS, CALL_COPIES, CMP_EQ, CMP_GE, CMP_GT, CMP_IDENT, CMP_LE, CMP_LT, CMP_NE,
    CMP_NOT_IDENT, FastFunction, FastOp, MAX_ARGUMENTS, MethodCall, NEW_CLASS_CONST, NEW_CONCAT,
    NEW_COUNT, NEW_FILLED, NEW_FILLED_TAKE, Op, STATIC_READ, STATIC_WRITE, StaticCall, TAG_BOOL,
    TAG_CONST, TAG_FLOAT, TAG_INT, TAG_NULL, TAG_UNINIT,
};

const MAX_FAST_REGS: usize = 255;
const MAX_FAST_OPS: usize = 4096;

/// Fast static check run once at `CodeTable::load` time (zero runtime cost!).
///
/// Classifies a function into [`crate::function_facts::FastCandidate`]:
/// - `All`: has a Tier-2-clean loop or clean self-recursion AND every
///   instruction in the function is natively handled by Tier 2 (zero `Deopt`).
/// - `EntryLoop`: has a clean loop and some unsupported op later, but entry at
///   `ip == 0` reaches a clean loop without hitting any unsupported op.
/// - `Mixed`: has a clean loop AND an unsupported op reachable from `ip == 0`;
///   entered only on batch entry/yield at proven deopt-free loop IPs, never
///   re-probed on `Step::Switched` returns inside dirty loops.
/// - `None`: no Tier-2-clean loop or clean self-recursion.
pub(crate) fn classify_fast_candidate(
    function: &Function,
    self_local: Option<u32>,
) -> crate::function_facts::FastCandidate {
    use crate::function_facts::FastCandidate;

    // A loop that only counts besides its arithmetic is faster in native code,
    // which gets what Tier 2 does not take.
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    let counts = !function.instructions.iter().copied().any(counts)
        || function.instructions.iter().copied().any(is_not_native)
        || !phera_jit::entry_candidate(function);
    #[cfg(not(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )))]
    let counts = true;
    let with = |extras: Extras<'_>| classify(function, self_local, Extras { counts, ..extras });
    match with(Extras::NONE) {
        FastCandidate::None if may_run_late(function) => match with(Extras::ANY) {
            FastCandidate::None => FastCandidate::None,
            _ => FastCandidate::Late,
        },
        found => found,
    }
}

/// Whether `function` has a loop, and one of the [`Extras`].
fn may_run_late(function: &Function) -> bool {
    let instructions = &function.instructions;
    let loops = |(ip, &inst): (usize, &I)| jump_target(inst).is_some_and(|to| to.index() <= ip);
    let calls = |inst: &I| matches!(inst, I::InitCall { .. });
    (foreach_registers(function) > 0 || instructions.iter().any(calls))
        && instructions.iter().enumerate().any(loops)
}

/// What Tier 2 runs of a function besides its ordinary instructions. None of
/// it is a reason to start the function there.
#[derive(Clone, Copy)]
struct Extras<'a> {
    foreach: bool,
    /// `count($list)`.
    counts: bool,
    calls: CallsByName<'a>,
}

/// The calls by name that Tier 2 makes.
#[derive(Clone, Copy)]
enum CallsByName<'a> {
    None,
    /// Any whose arguments it can work out: the functions are not known yet.
    Any,
    Bound(&'a [NamedCall]),
}

impl Extras<'_> {
    const NONE: Self = Self {
        foreach: false,
        counts: true,
        calls: CallsByName::None,
    };
    const ANY: Self = Self {
        foreach: true,
        counts: true,
        calls: CallsByName::Any,
    };
}

/// How many registers the `foreach` loops of `function` take above its own in
/// Tier 2: none when it has no loop, or no room for them all.
fn foreach_registers(function: &Function) -> usize {
    let wanted = foreach::REGISTERS * function.iterators as usize;
    match function.registers as usize + wanted <= MAX_FAST_REGS {
        true => wanted,
        false => 0,
    }
}

/// [`classify_fast_candidate`], if Tier 2 also ran `extras`.
fn classify(
    function: &Function,
    self_local: Option<u32>,
    extras: Extras<'_>,
) -> crate::function_facts::FastCandidate {
    use crate::function_facts::FastCandidate;

    if (function.registers as usize) > MAX_FAST_REGS
        || function.instructions.is_empty()
        || function.instructions.len() > MAX_FAST_OPS
        || !function.handlers.is_empty()
        || function.is_generator
        || function.returns_reference
    {
        return FastCandidate::None;
    }

    let insts = &function.instructions;
    let n = insts.len();

    // 1. Check for any Tier-2-clean loop body `target..=ip`.
    let mut has_clean_loop = false;
    let mut clean_loop_ip = vec![false; n];
    for (ip, &inst) in insts.iter().enumerate() {
        if let Some(target) = jump_target(inst) {
            let start = target.index();
            if start <= ip && range_is_supported((function, extras), insts, start, ip + 1) {
                has_clean_loop = true;
                for slot in &mut clean_loop_ip[start..=ip] {
                    *slot = true;
                }
            }
        }
    }

    if has_clean_loop {
        if range_is_supported((function, extras), insts, 0, n) {
            return FastCandidate::All;
        }
        // Mark loops that contain an unsupported op and NO inner clean loop
        // ("dirty-only loops"): exiting such a loop to a later clean loop must
        // not make the dirty loop itself look like a safe entry point.
        let mut in_dirty_only_loop = vec![false; n];
        for (ip, &inst) in insts.iter().enumerate() {
            if let Some(target) = jump_target(inst) {
                let start = target.index();
                if start <= ip
                    && !range_is_supported((function, extras), insts, start, ip + 1)
                    && !clean_loop_ip[start..=ip].iter().any(|&c| c)
                {
                    for slot in &mut in_dirty_only_loop[start..=ip] {
                        *slot = true;
                    }
                }
            }
        }
        // Check if `ip == 0` can reach a clean loop without crossing any
        // unsupported instruction or entering a dirty-only loop.
        let mut safe = clean_loop_ip;
        loop {
            let mut changed = false;
            for i in (0..n).rev() {
                if safe[i] || in_dirty_only_loop[i] {
                    continue;
                }
                let Some(next_i) = supported_span((function, extras), insts, i, n) else {
                    continue;
                };
                let can_enter = if next_i > i + 1 {
                    next_i < n && safe[next_i]
                } else {
                    match insts[i] {
                        I::Jump { target } => target.index() < n && safe[target.index()],
                        I::Return { .. } | I::ReturnNull => false,
                        op => {
                            if let Some(t) = jump_target(op) {
                                (t.index() < n && safe[t.index()]) || (i + 1 < n && safe[i + 1])
                            } else {
                                i + 1 < n && safe[i + 1]
                            }
                        }
                    }
                };
                if can_enter {
                    safe[i] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        return if safe[0] {
            FastCandidate::EntryLoop
        } else {
            FastCandidate::Mixed
        };
    }

    // 2. Check for self-recursive plain functions (e.g. `fibo_r`, `Ack`).
    if let Some(local_id) = self_local {
        let mut calls_self = false;
        for &inst in insts.iter() {
            if let I::CallDirect {
                function: declared,
                count,
                ..
            } = inst
                && declared.0 == local_id
                && count <= 16
            {
                calls_self = true;
                break;
            }
        }
        if calls_self && range_is_supported((function, extras), insts, 0, n) {
            return FastCandidate::All;
        }
    }

    FastCandidate::None
}

/// Match a straight-line `New ... Send* ... Call` span starting at `start`
/// (`<= 4` nested `New`s, `<= 4` args each, no branches or non-Tier-2 ops),
/// with room for one register above the frame.
fn match_new_span(function: &Function, insts: &[I], start: usize, limit: usize) -> Option<usize> {
    let I::New { class } = *insts.get(start)? else {
        return None;
    };
    if class.index() > i32::MAX as usize
        || function.registers as usize + foreach_registers(function) >= MAX_FAST_REGS
    {
        return None;
    }
    let mut depth = 1usize;
    let mut args = [0u8; 4];
    let mut k = start + 1;
    while k < limit {
        match insts[k] {
            I::New { class } => {
                if depth >= 4 || class.index() > i32::MAX as usize {
                    return None;
                }
                args[depth] = 0;
                depth += 1;
            }
            I::SendPath { path } if lower_sent_path(function, 0, path).is_none() => return None,
            I::SendValue { .. }
            | I::SendLocal { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendPath { .. } => {
                if args[depth - 1] >= 4 {
                    return None;
                }
                args[depth - 1] += 1;
            }
            I::Call { .. } => {
                depth -= 1;
                if depth == 0 {
                    return Some(k + 1);
                }
            }
            I::Return { .. }
            | I::ReturnNull
            | I::Jump { .. }
            | I::JumpIf { .. }
            | I::JumpIfNot { .. }
            | I::JumpIfNull { .. }
            | I::JumpIfNotNull { .. }
            | I::BinaryBranch { .. }
            | I::BinaryBranchIf { .. }
            | I::BinaryIntBranch { .. }
            | I::BinaryIntBranchIf { .. }
            | I::IncLocalJump { .. }
            | I::CallMethod { .. }
            | I::CallDirect { .. }
            | I::InitMethodCall { .. }
            | I::InitStaticCall { .. }
            | I::InitCall { .. }
            | I::InitDynamicCall { .. } => return None,
            inst => {
                if !is_supported_in_loop(function, inst) {
                    return None;
                }
            }
        }
        k += 1;
    }
    None
}

/// Whether no object is made or freed while the arguments of a `new` are
/// worked out. `arguments` starts behind the `New` and has its `Call`.
///
/// PHP makes the object first. Tier 2 makes it last, with its properties in
/// place, which only `spl_object_id` can tell, and only when an argument
/// takes or frees an id:
///
/// ```php
/// new Line($a, $this->b, 2 * $c);  // yes
/// new Line(new Point(1, 2), $b);   // no: the line has the lower id
/// new Line($a = 1, $b);            // no: frees what `$a` held
/// ```
fn arguments_keep_ids(function: &Function, arguments: &[I]) -> bool {
    let temporary = |dst: Reg| dst.index() >= function.locals.len();
    for &inst in arguments {
        match inst {
            I::Call { .. } => return true,
            I::Nop
            | I::SendValue { .. }
            | I::SendLocal { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendPath { .. } => {}
            I::LoadInt { dst, .. }
            | I::LoadBool { dst, .. }
            | I::LoadNull { dst }
            | I::LoadConst { dst, .. }
            | I::Move { dst, .. }
            | I::Binary { dst, .. }
            | I::BinaryInt { dst, .. }
            | I::Unary { dst, .. }
            | I::Cast { dst, .. }
            | I::BuiltinUnary { dst, .. }
            | I::FetchIndex { dst, .. }
            | I::Fetch { dst, .. }
            | I::FetchProp { dst, .. }
            | I::FetchNamedClassConstant { dst, .. }
            | I::FetchThis { dst }
            // `$n++`: what the variable holds before and after is no object.
            | I::IncDecLocal { dst, .. }
                if temporary(dst) => {}
            _ => return false,
        }
    }
    false
}

/// The end of the static call, or the call by name or of a value, that starts
/// at `start`, if its arguments can be worked out more than once: the interpreter starts
/// at the first instruction again when Tier 2 cannot finish the call.
///
/// ```php
/// $sum += Point::scale($x * 2, $y);  // yes
/// $sum += Point::scale($i++);        // no: adds one again
/// $sum += Point::scale(f($x));       // no: calls `f` again
/// $sum += $scale($x * 2, $y);        // yes
/// ```
fn match_static_call(
    function: &Function,
    insts: &[I],
    start: usize,
    limit: usize,
) -> Option<usize> {
    let mut sent = 0;
    for (k, &inst) in insts.iter().enumerate().take(limit).skip(start + 1) {
        match inst {
            I::Call { .. } => {
                // The callee is read at the call.
                if let Some(callee) = called_value(insts[start])
                    && insts[start + 1..k].iter().any(|&inst| {
                        inst_overwrites_reg(inst, callee)
                            && !releases_receiver(function, inst, insts[start])
                    })
                {
                    return None;
                }
                // Room for the arguments that are put above the frame.
                let fits = function.registers as usize + foreach_registers(function) + sent
                    <= MAX_FAST_REGS;
                return (sent <= MAX_ARGUMENTS && fits).then_some(k + 1);
            }
            I::SendValue { .. }
            | I::SendLocal { .. }
            | I::SendConst { .. }
            | I::SendUserCallback {
                arguments: CallbackArguments::Positional,
                ..
            } => sent += 1,
            I::NameArgument { .. } if matches!(insts[start], I::InitCall { .. }) => {}
            I::SendPath { path }
                if matches!(insts[start], I::InitCall { .. } | I::InitMethodCall { .. })
                    && lower_sent_path(function, 0, path).is_some() =>
            {
                sent += 1
            }
            I::SendTake { src, .. } if written(insts, start + 1..k, src) => sent += 1,
            I::Clear { reg } if written(insts, start + 1..k, reg) => {}
            _ if releases_receiver(function, inst, insts[start]) => {}
            _ if repeatable_result(function, inst)
                .is_some_and(|dst| dst.index() >= function.locals.len()) => {}
            _ => return None,
        }
    }
    None
}

/// The end of the call of a variable that is copied first, if the call can
/// read the variable itself: `Move`, `InitDynamicCall`, the arguments, `Call`
/// and the release of the copy.
fn match_copied_callee(
    function: &Function,
    insts: &[I],
    start: usize,
    limit: usize,
) -> Option<usize> {
    let I::Move { dst, src } = insts[start] else {
        return None;
    };
    let callee = called_value(*insts.get(start + 1)?)?;
    let locals = function.locals.len();
    if callee != dst || dst.index() < locals || src.index() >= locals {
        return None;
    }
    // The arguments write no local variable.
    let end = match_static_call(function, insts, start + 1, limit)?;
    let released = match *insts.get(end)? {
        I::Clear { reg } => reg == dst,
        I::ClearSet { registers } => registers.iter().any(|reg| reg == dst),
        _ => false,
    };
    let used = insts[start + 2..end]
        .iter()
        .any(|&inst| inst_reads_reg(function, inst, dst) || inst_overwrites_reg(inst, dst));
    (released && !used).then_some(end)
}

/// Whether `inst`, between `init` and its `Call`, empties the temporary that
/// `init` has the receiver in: `$this->scale($x * 2)`. The callee's frame takes
/// the object then.
fn releases_receiver(function: &Function, inst: I, init: I) -> bool {
    matches!(
        (inst, init),
        (I::Clear { reg }, I::InitMethodCall { receiver, .. })
            if reg == receiver && reg.index() >= function.locals.len()
    )
}

/// The register of the value that a call calls: `$f($x)`, and
/// `call_user_func($f, $x)`, which makes the same call. For `$user->name($x)`
/// the one with the object.
fn called_value(init: I) -> Option<Reg> {
    match init {
        I::InitDynamicCall { callee }
        | I::InitUserCallback {
            callback: callee,
            arguments: CallbackArguments::Positional,
        }
        | I::InitMethodCall {
            receiver: callee, ..
        } => Some(callee),
        _ => None,
    }
}

/// Whether one of the instructions in `range` writes `reg`.
pub(super) fn written(insts: &[I], range: std::ops::Range<usize>, reg: Reg) -> bool {
    insts[range]
        .iter()
        .any(|&inst| inst_overwrites_reg(inst, reg))
}

/// Whether `reg`, which the instruction at `at` empties, can hold nothing but
/// `$this`, put there for a path that starts at it:
///
/// ```php
/// $this->total += $other->total;  // IncDecProp, FetchProp, ... of $this,
///                                 // then a Clear of the path's register
/// ```
///
/// Tier 2 reads `$this` where it is and leaves the register empty. When the
/// interpreter ran the path, the frame has one more handle on its own `$this`
/// until it ends, which PHP code cannot tell. So there is nothing to empty.
///
/// Known from the instructions before `at` that always run right before it,
/// back to the one with the path.
fn only_held_this(function: &Function, is_target: &[bool], at: usize, reg: Reg) -> bool {
    if reg.index() < function.locals.len() {
        return false;
    }
    let mut at = at;
    while at > 0 && !is_target[at] {
        at -= 1;
        let inst = function.instructions[at];
        if inst_overwrites_reg(inst, reg) {
            return false;
        }
        let path = match inst {
            I::Fetch { path, .. }
            | I::FetchProp { path, .. }
            | I::AssignProp { path, .. }
            | I::IncDecProp { path, .. }
            | I::AssignPath { path, .. } => path,
            I::LoadInt { .. }
            | I::LoadBool { .. }
            | I::LoadNull { .. }
            | I::LoadConst { .. }
            | I::Move { .. }
            | I::Binary { .. }
            | I::BinaryInt { .. }
            | I::Unary { .. }
            | I::Cast { .. }
            | I::BuiltinUnary { .. }
            | I::FetchIndex { .. }
            | I::Clear { .. }
            | I::ClearSet { .. } => continue,
            _ => return false,
        };
        let base = function.paths.get(path.index()).map(|path| path.base);
        if matches!(base, Some(PathBase::This { scratch }) if scratch == reg) {
            return true;
        }
    }
    false
}

/// The register that `inst` writes, if Tier 2 runs it, and running it a
/// second time changes nothing.
fn repeatable_result(function: &Function, inst: I) -> Option<Reg> {
    let dst = match inst {
        I::LoadInt { dst, .. }
        | I::LoadBool { dst, .. }
        | I::LoadNull { dst }
        | I::LoadConst { dst, .. }
        | I::Move { dst, .. }
        | I::BinaryInt { dst, .. }
        | I::Unary { dst, .. }
        | I::Cast { dst, .. }
        | I::BuiltinUnary { dst, .. }
        | I::FetchIndex { dst, .. }
        | I::Fetch { dst, .. }
        | I::FetchProp { dst, .. }
        | I::FetchNamedClassConstant { dst, .. }
        | I::FetchThis { dst } => dst,
        I::Binary { dst, .. } => dst,
        _ => return None,
    };
    is_supported_in_loop(function, inst).then_some(dst)
}

/// If `insts[i..next]` is natively supported in Tier 2 (including multi-instruction
/// OOP spans such as `CallMethod..site.after`, `InitStaticCall..Call`, and
/// `New..Send*..Call`), return `Some(next)`.
fn supported_span(
    (function, extras): (&Function, Extras<'_>),
    insts: &[I],
    i: usize,
    limit: usize,
) -> Option<usize> {
    let inst = *insts.get(i)?;
    let end = match inst {
        I::IterStart { .. } | I::IterNext { .. } | I::IterNextKeyed { .. } | I::IterEnd { .. } => {
            (extras.foreach && foreach_registers(function) > 0 && walks_value(function, insts, i))
                .then_some(i + 1)
        }
        I::CallMethod { site, .. } => {
            let site_def = function.method_sites.get(site.index())?;
            let after = site_def.after.index();
            if after > i && after <= limit && site.index() <= i32::MAX as usize {
                Some(after)
            } else {
                None
            }
        }
        I::InitStaticCall { .. }
        | I::InitDynamicCall { .. }
        | I::InitMethodCall { .. }
        | I::InitUserCallback {
            arguments: CallbackArguments::Positional,
            ..
        } => match_static_call(function, insts, i, limit),
        I::InitCall { .. } => match extras.calls {
            CallsByName::None => None,
            CallsByName::Any => match_static_call(function, insts, i, limit),
            CallsByName::Bound(calls) => named_calls::starting_at(calls, i)
                .map(|call| call.end)
                .filter(|&end| end <= limit),
        },
        I::New { .. } => match_new_span(function, insts, i, limit),
        _ => is_supported_in_loop(function, inst).then_some(i + 1),
    }?;
    (extras.counts || !insts[i..end].iter().copied().any(counts)).then_some(end)
}

/// Whether the instruction at `i` belongs to a `foreach` that Tier 2 runs: not
/// by reference, and not one with only `$sum[$key] += $value` in it, which the
/// interpreter runs in bulk (`iteration::keyed_add_loop_step`).
fn walks_value(function: &Function, insts: &[I], i: usize) -> bool {
    let own = match insts[i] {
        I::IterStart { iter, .. } | I::IterNext { iter, .. } | I::IterEnd { iter } => iter,
        I::IterNextKeyed {
            iter, key, value, ..
        } => {
            if match_keyed_add_loop_fn(function, i, key, value).is_some() {
                return false;
            }
            iter
        }
        _ => return false,
    };
    !insts
        .iter()
        .any(|inst| matches!(inst, I::IterStartReference { iter, .. } if *iter == own))
}

fn range_is_supported(
    function: (&Function, Extras<'_>),
    insts: &[I],
    start: usize,
    end: usize,
) -> bool {
    let mut k = start;
    while k < end {
        let Some(next_k) = supported_span(function, insts, k, end) else {
            return false;
        };
        k = next_k;
    }
    true
}

/// Whether `inst` executes natively inside Tier 2 without deopting.
fn is_supported_in_loop(function: &Function, inst: I) -> bool {
    match inst {
        I::Nop
        | I::LoadInt { .. }
        | I::LoadBool { .. }
        | I::LoadNull { .. }
        | I::LoadConst { .. }
        | I::AssignConst { .. }
        | I::NewArray { .. }
        | I::ArrayPush { .. }
        | I::ArrayFill { .. }
        | I::Move { .. }
        | I::Assign { .. }
        | I::AssignTake { .. }
        | I::Clear { .. }
        | I::ClearSet { .. }
        | I::IncDecLocal { .. }
        | I::IncLocalJump { .. }
        | I::Jump { .. }
        | I::JumpIf { .. }
        | I::JumpIfNot { .. }
        | I::JumpIfNull { .. }
        | I::JumpIfNotNull { .. }
        | I::ReceiveDefault { .. }
        | I::AppendLocal { .. }
        | I::Echo { .. }
        | I::AssignProp { .. }
        | I::IncDecProp { .. }
        | I::FetchThis { .. }
        | I::FetchNamedClassConstant { .. }
        | I::Return { .. }
        | I::ReturnNull => true,
        I::FetchProp { mode, .. } => mode != FetchMode::Destructure,
        I::Binary {
            op: BinaryOp::Concat,
            ..
        } => true,
        I::Binary { op, .. } => lower_binary(op, 0, 0, 0, false).is_some(),
        I::BinaryInt { op, .. } => lower_binary_int(op, 0, 0, 0, false).is_some(),
        I::AssignOp { op, local, src } | I::AssignOpTake { op, local, src } => {
            matches!(op, BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply)
                || (op == BinaryOp::Concat && local != src)
        }
        I::Unary { op, .. } => matches!(op, UnaryOp::Negate | UnaryOp::Not | UnaryOp::BitwiseNot),
        I::Cast { to, .. } => matches!(to, CastKind::Int | CastKind::Float | CastKind::Bool),
        I::BuiltinUnary {
            op: BuiltinUnary::Strlen | BuiltinUnary::Count | BuiltinUnary::Sizeof,
            ..
        } => true,
        I::BinaryBranch { op, .. } | I::BinaryBranchIf { op, .. } => cmp_code(op).is_some(),
        I::BinaryIntBranch { op, .. } | I::BinaryIntBranchIf { op, .. } => {
            branch_imm_op(op).is_some()
        }
        I::FetchIndex { mode, .. } => mode != FetchMode::Destructure,
        I::Fetch { path, mode, .. } => {
            is_static_property(function, path) && mode != FetchMode::Destructure
                || lower_fetch_2d(function, 0, path, mode).is_some()
        }
        I::IncDecPath { path, .. } => is_static_property(function, path),
        I::AssignPath { path, .. } => function.paths.get(path.index()).is_some_and(|def| {
            is_static_property(function, path)
                || (matches!(def.base, PathBase::Register(_))
                    && matches!(
                        def.steps.as_slice(),
                        [Step::Index(_)] | [Step::Index(_), Step::Index(_)]
                    ))
                || (matches!(def.base, PathBase::Register(_) | PathBase::This { .. })
                    && matches!(def.steps.as_slice(), [Step::Property(_), Step::Append]))
        }),
        I::UnsetPath { path } => function.paths.get(path.index()).is_some_and(|def| {
            matches!(def.base, PathBase::Register(_))
                && matches!(def.steps.as_slice(), [Step::Index(_)])
        }),
        I::AssignOpPath {
            op: BinaryOp::Add,
            path,
            ..
        } => function.paths.get(path.index()).is_some_and(|def| {
            matches!(def.base, PathBase::Register(_))
                && matches!(def.steps.as_slice(), [Step::Index(_)])
        }),
        I::CallDirect { count, .. } => count <= 16,
        _ => false,
    }
}

/// Whether `inst` counts an array, which native code does too.
fn counts(inst: I) -> bool {
    matches!(
        inst,
        I::BuiltinUnary {
            op: BuiltinUnary::Count | BuiltinUnary::Sizeof,
            ..
        }
    )
}

/// Whether native code runs no loop with `inst`, except when a method is as
/// simple as a getter.
#[cfg(all(
    feature = "runtime-jit",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn is_not_native(inst: I) -> bool {
    matches!(
        inst,
        I::CallMethod { .. }
            | I::InitMethodCall { .. }
            | I::InitStaticCall { .. }
            | I::InitDynamicCall { .. }
            | I::New { .. }
            | I::NewArray { .. }
            | I::ArrayFill { .. }
            | I::Binary {
                op: BinaryOp::Concat,
                ..
            }
    )
}

/// Whether `path` is a static property itself, and names it in the code.
fn is_static_property(function: &Function, path: PathId) -> bool {
    function.paths.get(path.index()).is_some_and(|def| {
        matches!(def.base, PathBase::NamedStaticProperty { .. }) && def.steps.is_empty()
    })
}

/// Lower `function_idx` into a [`FastFunction`], returning only known direct
/// and bound named callees for transitive compilation. Methods and constructors
/// resolve at runtime. The first call can request compilation of the resolved
/// function via `compile_callee`, even when it lives in the same unit.
pub(crate) fn lower_function(
    code: &CodeTable,
    function_idx: FunctionIndex,
    require_candidate: bool,
) -> Option<(Arc<FastFunction>, Vec<FunctionIndex>)> {
    lower_at_depth(code, function_idx, require_candidate, 0)
}

/// [`lower_function`] of one that may go into its callers (`fast_tier::inline`).
pub(super) fn lower_small(
    code: &CodeTable,
    function: FunctionIndex,
    depth: usize,
) -> Option<Arc<FastFunction>> {
    lower_at_depth(code, function, false, depth).map(|(fast, _)| fast)
}

fn lower_at_depth(
    code: &CodeTable,
    function_idx: FunctionIndex,
    require_candidate: bool,
    depth: usize,
) -> Option<(Arc<FastFunction>, Vec<FunctionIndex>)> {
    let (function, _cache, facts) = code.function_parts(function_idx);
    if require_candidate && facts.fast_candidate == crate::function_facts::FastCandidate::None {
        return None;
    }
    if (function.registers as usize) > MAX_FAST_REGS
        || function.instructions.is_empty()
        || function.instructions.len() > MAX_FAST_OPS
        || !function.handlers.is_empty()
        || function.is_generator
        || function.returns_reference
    {
        return None;
    }
    let room = MAX_FAST_REGS - function.registers as usize - foreach_registers(function);
    let named = named_calls::bind(code, function_idx, function, room, |init| {
        let instructions = &function.instructions;
        match_static_call(function, instructions, init, instructions.len())
    });
    if require_candidate && facts.fast_candidate == crate::function_facts::FastCandidate::Late {
        let extras = Extras {
            foreach: true,
            counts: true,
            calls: CallsByName::Bound(&named),
        };
        // What it calls by name in its loops are no functions for Tier 2.
        if classify(function, facts.local(), extras) == crate::function_facts::FastCandidate::None {
            return None;
        }
    }
    let unit = code.unit(function_idx);
    let (fast, direct_callees) =
        lower_body(code, function_idx, function, unit, facts, &named, depth)?;
    Some((Arc::new(fast), direct_callees))
}

fn lower_body(
    code: &CodeTable,
    self_idx: FunctionIndex,
    function: &Function,
    unit: &CompiledUnit,
    facts: &crate::function_facts::FunctionFacts,
    named: &[NamedCall],
    depth: usize,
) -> Option<(FastFunction, Vec<FunctionIndex>)> {
    let instructions = &function.instructions;
    let len = instructions.len();
    let locals = function.locals.len();
    let foreach_registers = foreach_registers(function);
    let frame_registers = function.registers as usize + foreach_registers;
    let walks_value = |at: usize| foreach_registers > 0 && walks_value(function, instructions, at);
    let loop_register =
        |iter: IterId| (function.registers as usize + foreach::REGISTERS * iter.0 as usize) as u8;

    // Mark jump targets so peephole fusions never cross a control-flow boundary.
    let mut is_target = vec![false; len + 1];
    for inst in instructions.iter() {
        if let Some(t) = jump_target(*inst)
            && t.index() < is_target.len()
        {
            is_target[t.index()] = true;
        }
    }

    // Count reads per register so we know when a temporary is unused or single-use.
    let mut reads = vec![0u32; function.registers as usize];
    for inst in instructions.iter() {
        count_reads(function, *inst, &mut reads);
    }
    let _ = &reads;

    // Flow-sensitive float-hint propagation so float-dominated loops (`mandel`,
    // `mandel2`, `heapsort`) emit float-first `AddF64`/`SubF64`/`MulF64` ops
    // without temp-register reuse poisoning integer locals like `$color`!
    let (local_float, inst_float) = infer_float_hints(function, unit);

    let mut ops: Vec<FastOp> = Vec::with_capacity(len);
    let mut bc_ip: Vec<u32> = Vec::with_capacity(len);
    let mut bc_to_fast: Vec<u16> = vec![u16::MAX; len];
    let mut f64_consts: Vec<f64> = Vec::new();
    let mut direct_callees: Vec<FunctionIndex> = Vec::new();
    let mut patch_jumps: Vec<(usize, usize, JumpPatch)> = Vec::new();
    let mut new_depth: usize = 0;
    // How many registers above the frame the arguments of a `new` need.
    let mut sent_above: usize = 0;
    let mut argument_registers: Vec<u8> = function
        .site_arguments
        .iter()
        .map(|argument| argument.register().0 as u8)
        .collect();
    let mut static_calls: Vec<StaticCall> = Vec::new();
    let mut method_calls: Vec<MethodCall> = Vec::new();
    let mut open_static: Option<OpenStaticCall> = None;
    // The call by name whose arguments are being lowered, and its first op.
    let mut open_named: Option<(&NamedCall, usize)> = None;
    let mut bound_names = BoundNames::None;

    let self_fast_recursive = facts.shape == FunctionShape::Plain
        && facts.takes_values_only()
        && facts.typed_parameters() == 0
        && facts.return_mask.is_none();

    // The local that the instruction at `at` moves the result `dst` of a call
    // into, which leaves `dst` empty: the call then writes the local.
    let assigned_to = |at: usize, dst: Reg| match instructions.get(at) {
        Some(&I::AssignTake { local, src })
            if !is_target[at] && src == dst && dst.index() >= locals =>
        {
            Some(local)
        }
        _ => None,
    };

    let mut i = 0usize;
    while i < len {
        let fast_idx = ops.len();
        if fast_idx >= 32_767 {
            return None;
        }
        // Between a call's `InitStaticCall` or `InitCall` and its `Call`, the
        // interpreter has a prepared call that Tier 2 does not know.
        if open_static.is_none() && open_named.is_none() {
            bc_to_fast[i] = fast_idx as u16;
        }
        let inst = instructions[i];
        let next = (i + 1 < len && !is_target[i + 1]).then(|| instructions[i + 1]);

        // --- Fusion 1: `LoadInt { dst: t, value }; Return { src: t }` -> `RetIntImm` ---
        if let (I::LoadInt { dst, value }, Some(I::Return { src })) = (inst, next)
            && dst == src
            && dst.index() >= locals
        {
            ops.push(FastOp::new(Op::RetIntImm, 0, 0, 0, value));
            bc_ip.push(i as u32);
            i += 2;
            continue;
        }

        // --- Fusion 1b: `LoadInt(t, !=0) / LoadBool(t, true) + JumpIf(t, target)` -> `Jump(target)` ---
        if let Some(I::JumpIf { condition, target }) = next
            && condition.index() >= locals
            && temp_dead_from(instructions, target.index(), condition, function)
            && match inst {
                I::LoadInt { dst, value } => dst == condition && value != 0,
                I::LoadBool { dst, value } => dst == condition && value,
                _ => false,
            }
        {
            let op_pos = ops.len();
            ops.push(FastOp::new(Op::Jump, 0, 0, 0, 0));
            bc_ip.push(i as u32);
            patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
            i += 2;
            continue;
        }

        // --- Fusion 1c: `LoadInt(t, imm) + Binary(Add/Mul, dst, t, rhs)` -> `AddImm/MulImm/AddF64Imm/MulF64Imm` ---
        if let (I::LoadInt { dst: ld_dst, value }, Some(I::Binary { op, dst, lhs, rhs })) =
            (inst, next)
            && matches!(op, BinaryOp::Add | BinaryOp::Multiply)
            && ld_dst.index() >= locals
            && (lhs == ld_dst || rhs == ld_dst)
            && (dst == ld_dst
                || reads[ld_dst.index()] == 1
                || temp_dead_after(instructions, &is_target, i + 1, ld_dst, function))
        {
            let other = if lhs == ld_dst { rhs } else { lhs };
            let flt = inst_float[i + 1];
            if let Some(fast) = lower_binary_int(op, dst.0 as u8, other.0 as u8, value, flt) {
                ops.push(fast);
                bc_ip.push(i as u32);
                i += 2;
                continue;
            }
        }

        // --- Fusion 2: `FetchIndex(t, X, j) + AssignOpPath(Add, dead, Y[j], t)` -> `ArrAddFromArr` ---
        if let (
            I::FetchIndex {
                dst: fetch_dst,
                base: src_arr,
                index: src_idx,
                mode: FetchMode::Read,
                ..
            },
            Some(I::AssignOpPath {
                op: BinaryOp::Add,
                dst: assign_dst,
                path,
                src,
            }),
        ) = (inst, next)
            && fetch_dst == src
            && fetch_dst.index() >= locals
            && temp_dead_after(instructions, &is_target, i + 1, fetch_dst, function)
            && assign_dst.index() >= locals
            && temp_dead_after(instructions, &is_target, i + 1, assign_dst, function)
            && let Some(def) = function.paths.get(path.index())
            && let PathBase::Register(dst_arr) = def.base
            && let [Step::Index(dst_idx)] = def.steps.as_slice()
            && *dst_idx == src_idx
        {
            ops.push(FastOp::new(
                Op::ArrAddFromArr,
                dst_arr.0 as u8,
                src_arr.0 as u8,
                src_idx.0 as u8,
                0,
            ));
            bc_ip.push(i as u32);
            i += 2;
            continue;
        }

        // --- Fusion 2b: `Binary(Multiply, t, lhs, rhs) + AssignOp(Add, acc, t)` -> `MulAddAssign` ---
        if let (
            I::Binary {
                op: BinaryOp::Multiply,
                dst: mul_dst,
                lhs,
                rhs,
            },
            Some(I::AssignOp {
                op: BinaryOp::Add,
                local: acc,
                src,
            }),
        ) = (inst, next)
            && mul_dst == src
            && mul_dst.index() >= locals
            && temp_dead_after(instructions, &is_target, i + 1, mul_dst, function)
        {
            ops.push(FastOp::new(
                Op::MulAddAssign,
                acc.0 as u8,
                lhs.0 as u8,
                rhs.0 as u8,
                0,
            ));
            bc_ip.push(i as u32);
            i += 2;
            continue;
        }

        // --- Fusion 3: Rotated loop latch `IncDecLocal(dead dst) + Binary*BranchIf` ---
        if let I::IncDecLocal { mode, dst, local } = inst
            && dst.index() >= locals
            && temp_dead_after(instructions, &is_target, i, dst, function)
        {
            let is_inc = matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement);
            match next {
                Some(I::BinaryIntBranchIf {
                    op,
                    lhs,
                    rhs,
                    target,
                }) if lhs == local => {
                    let fused = match (is_inc, op) {
                        (true, BinaryOp::Less) => Some(Op::IncLoopLtImm),
                        (true, BinaryOp::LessEqual) => Some(Op::IncLoopLeImm),
                        (false, BinaryOp::GreaterEqual) => Some(Op::DecLoopGeImm),
                        (false, BinaryOp::Greater) => Some(Op::DecLoopGtImm),
                        _ => None,
                    };
                    if let Some(fused_op) = fused {
                        let op_pos = ops.len();
                        ops.push(FastOp::new(fused_op, local.0 as u8, 0, 0, rhs));
                        bc_ip.push(i as u32);
                        patch_jumps.push((op_pos, target.index(), JumpPatch::Bc16));
                        i += 2;
                        continue;
                    }
                }
                Some(I::BinaryBranchIf {
                    op,
                    lhs,
                    rhs,
                    target,
                }) if lhs == local => {
                    let fused = match (is_inc, op) {
                        (true, BinaryOp::Less) => Some(Op::IncLoopLtReg),
                        (true, BinaryOp::LessEqual) => Some(Op::IncLoopLeReg),
                        (false, BinaryOp::GreaterEqual) => Some(Op::DecLoopGeReg),
                        (false, BinaryOp::Greater) => Some(Op::DecLoopGtReg),
                        _ => None,
                    };
                    if let Some(fused_op) = fused {
                        let op_pos = ops.len();
                        ops.push(FastOp::new(fused_op, local.0 as u8, rhs.0 as u8, 0, 0));
                        bc_ip.push(i as u32);
                        patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
                        i += 2;
                        continue;
                    }
                }
                _ => {}
            }
            let fast_op = if is_inc {
                Op::IncLocalFast
            } else {
                Op::DecLocalFast
            };
            ops.push(FastOp::new(fast_op, local.0 as u8, 0, 0, 0));
            bc_ip.push(i as u32);
            i += 1;
            continue;
        }

        // --- Fusion 4: Single-use temp producer + `Assign` / `AssignTake` ---
        let fused_assign_dst = match next {
            Some(I::Assign { local, src } | I::AssignTake { local, src })
                if src.index() >= locals
                    && (reads[src.index()] == 1
                        || temp_dead_after(instructions, &is_target, i + 1, src, function)) =>
            {
                Some((local, src))
            }
            _ => None,
        };

        if let Some((assign_local, assign_src)) = fused_assign_dst
            && let Some(fused) = try_lower_producer(
                inst,
                assign_src,
                assign_local,
                function,
                unit,
                inst_float[i],
                &mut f64_consts,
            )
        {
            ops.push(fused);
            bc_ip.push(i as u32);
            i += 2;
            continue;
        }

        // --- Standard single-instruction lowering ---
        match inst {
            I::Nop => {
                bc_to_fast[i] = ops.len() as u16;
            }
            I::LoadInt { dst, value } => {
                ops.push(FastOp::new(Op::LoadInt, dst.0 as u8, 0, 0, value));
                bc_ip.push(i as u32);
            }
            I::LoadBool { dst, value } => {
                ops.push(FastOp::new(
                    Op::LoadBool,
                    dst.0 as u8,
                    u8::from(value),
                    0,
                    0,
                ));
                bc_ip.push(i as u32);
            }
            I::LoadNull { dst } => {
                ops.push(FastOp::new(Op::LoadNull, dst.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            I::LoadConst { dst, constant } => {
                ops.push(lower_load_const(
                    dst.0 as u8,
                    constant.0,
                    unit,
                    &mut f64_consts,
                ));
                bc_ip.push(i as u32);
            }
            I::AssignConst { local, constant } => {
                ops.push(lower_load_const(
                    local.0 as u8,
                    constant.0,
                    unit,
                    &mut f64_consts,
                ));
                bc_ip.push(i as u32);
            }
            I::NewArray { dst, capacity } => {
                ops.push(FastOp::new(
                    Op::NewArray,
                    dst.0 as u8,
                    0,
                    0,
                    i32::from(capacity),
                ));
                bc_ip.push(i as u32);
            }
            // `$scale($x)` where a call can change `$scale`, such as a variable
            // of a script outside its functions: the call reads it in place.
            I::Move { dst, src }
                if let Some(end) = match_copied_callee(function, instructions, i, len)
                    && !is_target[i + 1..end].iter().any(|&t| t) =>
            {
                open_static = Some(OpenStaticCall {
                    callee: Some(src.0 as u8),
                    copy: dst.0 as u8,
                    init: i,
                    call: end - 1,
                    first_op: ops.len(),
                    registers: SmallVec::new(),
                    taken: 0,
                    method: None,
                });
                i += 2;
                continue;
            }
            I::Move { dst, src } => {
                ops.push(FastOp::new(Op::Move, dst.0 as u8, src.0 as u8, 0, 0));
                bc_ip.push(i as u32);
            }
            I::Assign { local, src } => {
                ops.push(FastOp::new(Op::Assign, local.0 as u8, src.0 as u8, 0, 0));
                bc_ip.push(i as u32);
            }
            I::AssignTake { local, src } => {
                ops.push(FastOp::new(
                    Op::AssignTake,
                    local.0 as u8,
                    src.0 as u8,
                    0,
                    0,
                ));
                bc_ip.push(i as u32);
            }
            // The call empties it.
            I::Clear { .. }
                if let Some(open) = &open_static
                    && releases_receiver(function, inst, instructions[open.init]) => {}
            I::Clear { reg } if only_held_this(function, &is_target, i, reg) => {}
            I::Clear { reg } => {
                ops.push(FastOp::new(Op::Clear, reg.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            // One `Clear` per register, so that the fusions below, which
            // look past `Clear`s, see the same ops. A deopt in the middle
            // runs the whole set again, which finds the first ones empty.
            I::ClearSet { registers } => {
                for reg in registers.iter() {
                    if only_held_this(function, &is_target, i, reg) {
                        continue;
                    }
                    ops.push(FastOp::new(Op::Clear, reg.0 as u8, 0, 0, 0));
                    bc_ip.push(i as u32);
                }
            }
            I::Binary {
                op: BinaryOp::Concat,
                dst,
                lhs,
                rhs,
            } => {
                // `$a = $a . $b` can grow the text where it is.
                let (to, right) = (dst.0 as u8, rhs.0 as u8);
                ops.push(if dst == lhs {
                    FastOp::new(Op::StrAppend, to, right, 0, 0)
                } else {
                    FastOp::new(Op::NewValue, to, right, NEW_CONCAT, i32::from(lhs.0))
                });
                bc_ip.push(i as u32);
            }
            I::Binary { op, dst, lhs, rhs } => {
                let flt = inst_float[i];
                if let Some(fast) = lower_binary(op, dst.0 as u8, lhs.0 as u8, rhs.0 as u8, flt) {
                    ops.push(fast);
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                }
                bc_ip.push(i as u32);
            }
            I::BinaryInt { op, dst, lhs, rhs } => {
                let flt = inst_float[i];
                if let Some(fast) = lower_binary_int(op, dst.0 as u8, lhs.0 as u8, rhs, flt) {
                    ops.push(fast);
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                }
                bc_ip.push(i as u32);
            }
            I::AssignOp { op, local, src } | I::AssignOpTake { op, local, src } => {
                let take = u8::from(matches!(inst, I::AssignOpTake { .. }));
                let fast = match op {
                    BinaryOp::Add => {
                        FastOp::new(Op::AddAssign, local.0 as u8, src.0 as u8, take, 0)
                    }
                    BinaryOp::Subtract => {
                        FastOp::new(Op::SubAssign, local.0 as u8, src.0 as u8, take, 0)
                    }
                    BinaryOp::Multiply => {
                        FastOp::new(Op::MulAssign, local.0 as u8, src.0 as u8, take, 0)
                    }
                    BinaryOp::Concat if local != src => {
                        FastOp::new(Op::StrAppend, local.0 as u8, src.0 as u8, 0, 0)
                    }
                    _ => FastOp::new(Op::Deopt, 0, 0, 0, 0),
                };
                ops.push(fast);
                bc_ip.push(i as u32);
                if take != 0 && fast.op == Op::StrAppend {
                    ops.push(FastOp::new(Op::Clear, src.0 as u8, 0, 0, 0));
                    bc_ip.push(i as u32);
                }
            }
            I::Unary { op, dst, src } => {
                let fast = match op {
                    UnaryOp::Negate => FastOp::new(Op::NegNum, dst.0 as u8, src.0 as u8, 0, 0),
                    UnaryOp::Not => FastOp::new(Op::NotBool, dst.0 as u8, src.0 as u8, 0, 0),
                    UnaryOp::BitwiseNot => {
                        FastOp::new(Op::BitNotInt, dst.0 as u8, src.0 as u8, 0, 0)
                    }
                    UnaryOp::Plus => FastOp::new(Op::Deopt, 0, 0, 0, 0),
                };
                ops.push(fast);
                bc_ip.push(i as u32);
            }
            I::Cast { to, dst, src } => {
                let fast = match to {
                    CastKind::Int => FastOp::new(Op::CastInt, dst.0 as u8, src.0 as u8, 0, 0),
                    CastKind::Float => FastOp::new(Op::CastFloat, dst.0 as u8, src.0 as u8, 0, 0),
                    CastKind::Bool => FastOp::new(Op::CastBool, dst.0 as u8, src.0 as u8, 0, 0),
                    _ => FastOp::new(Op::Deopt, 0, 0, 0, 0),
                };
                ops.push(fast);
                bc_ip.push(i as u32);
            }
            I::BuiltinUnary {
                op: BuiltinUnary::Strlen,
                dst,
                src,
            } => {
                ops.push(FastOp::new(Op::StrLen, dst.0 as u8, src.0 as u8, 0, 0));
                bc_ip.push(i as u32);
            }
            I::BuiltinUnary {
                op: BuiltinUnary::Count | BuiltinUnary::Sizeof,
                dst,
                src,
            } => {
                let (dst, src) = (dst.0 as u8, src.0 as u8);
                ops.push(FastOp::new(Op::NewValue, dst, src, NEW_COUNT, 0));
                bc_ip.push(i as u32);
            }
            I::IncDecLocal { mode, dst, local } => {
                ops.push(FastOp::new(
                    Op::IncDecLocal,
                    dst.0 as u8,
                    local.0 as u8,
                    step_code(mode),
                    0,
                ));
                bc_ip.push(i as u32);
            }
            I::IncLocalJump {
                local,
                delta,
                target,
            } => {
                let inc_op = if delta > 0 {
                    Op::IncLocalFast
                } else {
                    Op::DecLocalFast
                };
                ops.push(FastOp::new(inc_op, local.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
                let op_pos = ops.len();
                ops.push(FastOp::new(Op::Jump, 0, 0, 0, 0));
                bc_ip.push(i as u32);
                patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
            }
            I::Jump { target } => {
                let op_pos = ops.len();
                ops.push(FastOp::new(Op::Jump, 0, 0, 0, 0));
                bc_ip.push(i as u32);
                patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
            }
            I::JumpIf { condition, target } => {
                let op_pos = ops.len();
                ops.push(FastOp::new(Op::JumpIf, condition.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
                patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
            }
            I::JumpIfNot { condition, target } => {
                let op_pos = ops.len();
                ops.push(FastOp::new(Op::JumpIfNot, condition.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
                patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
            }
            I::JumpIfNull {
                value,
                target,
                quiet,
            } => {
                let op_pos = ops.len();
                ops.push(FastOp::new(
                    Op::JumpIfNull,
                    value.0 as u8,
                    u8::from(quiet),
                    TAG_NULL,
                    0,
                ));
                bc_ip.push(i as u32);
                patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
            }
            I::JumpIfNotNull {
                value,
                target,
                quiet,
            } => {
                let op_pos = ops.len();
                ops.push(FastOp::new(
                    Op::JumpIfNotNull,
                    value.0 as u8,
                    u8::from(quiet),
                    TAG_NULL,
                    0,
                ));
                bc_ip.push(i as u32);
                patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
            }
            I::ReceiveDefault { param, passed } => {
                let op_pos = ops.len();
                ops.push(FastOp::new(
                    Op::JumpIfNotNull,
                    param.0 as u8,
                    0,
                    TAG_UNINIT,
                    0,
                ));
                bc_ip.push(i as u32);
                patch_jumps.push((op_pos, passed.index(), JumpPatch::Imm));
            }
            I::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            } => {
                if let Some(cmp) = cmp_code(op) {
                    let op_pos = ops.len();
                    ops.push(FastOp::new(Op::BranchCmp, cmp, lhs.0 as u8, rhs.0 as u8, 0));
                    bc_ip.push(i as u32);
                    patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                    bc_ip.push(i as u32);
                }
            }
            I::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                if let Some(cmp) = cmp_code(op) {
                    let op_pos = ops.len();
                    ops.push(FastOp::new(
                        Op::BranchCmp,
                        cmp | 0x10,
                        lhs.0 as u8,
                        rhs.0 as u8,
                        0,
                    ));
                    bc_ip.push(i as u32);
                    patch_jumps.push((op_pos, target.index(), JumpPatch::Imm));
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                    bc_ip.push(i as u32);
                }
            }
            I::BinaryIntBranch {
                op,
                lhs,
                rhs,
                target,
            } => {
                if let Some(bop) = branch_imm_op(op) {
                    let op_pos = ops.len();
                    ops.push(FastOp::new(bop, lhs.0 as u8, 0, 0, rhs));
                    bc_ip.push(i as u32);
                    patch_jumps.push((op_pos, target.index(), JumpPatch::Bc15When(false)));
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                    bc_ip.push(i as u32);
                }
            }
            I::BinaryIntBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                if let Some(bop) = branch_imm_op(op) {
                    let op_pos = ops.len();
                    ops.push(FastOp::new(bop, lhs.0 as u8, 0, 0, rhs));
                    bc_ip.push(i as u32);
                    patch_jumps.push((op_pos, target.index(), JumpPatch::Bc15When(true)));
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                    bc_ip.push(i as u32);
                }
            }
            I::FetchIndex {
                dst,
                base,
                index,
                mode,
                ..
            } => {
                if mode == FetchMode::Read
                    && let Some(I::AppendLocal { local, src }) = next
                    && src == dst
                    && dst.index() >= locals
                    && temp_dead_after(instructions, &is_target, i + 1, dst, function)
                {
                    let skip_clear = matches!(
                        instructions.get(i + 2),
                        Some(I::Clear { reg }) if *reg == dst
                    ) && !is_target[i + 2];
                    ops.push(FastOp::new(
                        Op::ArrPushFromArr,
                        local.0 as u8,
                        base.0 as u8,
                        index.0 as u8,
                        0,
                    ));
                    bc_ip.push(i as u32);
                    i += if skip_clear { 3 } else { 2 };
                    continue;
                }
                let quiet = matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty);
                ops.push(FastOp::new(
                    Op::ArrGetInt,
                    dst.0 as u8,
                    base.0 as u8,
                    index.0 as u8,
                    i32::from(quiet),
                ));
                bc_ip.push(i as u32);
            }
            I::Fetch { dst, path, mode }
                if mode != FetchMode::Destructure && is_static_property(function, path) =>
            {
                let (dst, path) = (dst.0 as u8, path.0 as i32);
                ops.push(FastOp::new(Op::StaticProp, dst, 0, STATIC_READ, path));
                bc_ip.push(i as u32);
            }
            I::FetchNamedClassConstant { dst, .. } => {
                ops.push(FastOp::new(
                    Op::NewValue,
                    dst.0 as u8,
                    0,
                    NEW_CLASS_CONST,
                    i as i32,
                ));
                bc_ip.push(i as u32);
            }
            I::AssignPath { path, src } if is_static_property(function, path) => {
                let (src, path) = (src.0 as u8, path.0 as i32);
                ops.push(FastOp::new(Op::StaticProp, 0, src, STATIC_WRITE, path));
                bc_ip.push(i as u32);
            }
            I::IncDecPath { mode, dst, path } if is_static_property(function, path) => {
                let (dst, path) = (dst.0 as u8, path.0 as i32);
                ops.push(FastOp::new(Op::StaticProp, dst, 0, step_code(mode), path));
                bc_ip.push(i as u32);
            }
            I::Fetch { dst, path, mode } => {
                if let Some(fast) = lower_fetch_2d(function, dst.0 as u8, path, mode) {
                    ops.push(fast);
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                }
                bc_ip.push(i as u32);
            }
            I::AssignPath { path, src } => {
                if let Some(def) = function.paths.get(path.index()) {
                    match (def.base, def.steps.as_slice()) {
                        (PathBase::Register(arr), [Step::Index(idx)]) => ops.push(FastOp::new(
                            Op::ArrSetInt,
                            arr.0 as u8,
                            idx.0 as u8,
                            src.0 as u8,
                            0,
                        )),
                        (PathBase::Register(arr), [Step::Index(i1), Step::Index(i2)]) => {
                            ops.push(FastOp::new(
                                Op::Arr2DSetInt,
                                arr.0 as u8,
                                i1.0 as u8,
                                i2.0 as u8,
                                i32::from(src.0 as u8),
                            ))
                        }
                        (PathBase::This { .. }, [Step::Property(_), Step::Append]) => ops.push(
                            FastOp::new(Op::PropArrPush, 0, src.0 as u8, 1, path.0 as i32),
                        ),
                        (PathBase::Register(obj), [Step::Property(_), Step::Append]) => {
                            ops.push(FastOp::new(
                                Op::PropArrPush,
                                obj.0 as u8,
                                src.0 as u8,
                                0,
                                path.0 as i32,
                            ))
                        }
                        _ => ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0)),
                    }
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                }
                bc_ip.push(i as u32);
            }
            I::FetchProp {
                dst,
                object,
                path,
                mode,
                is_this,
            } if mode != FetchMode::Destructure => {
                if mode == FetchMode::Read
                    && let Some(I::AssignOpTake {
                        op: BinaryOp::Add,
                        local,
                        src,
                    }) = next
                    && src == dst
                    && dst.index() >= locals
                    && temp_dead_after(instructions, &is_target, i + 1, dst, function)
                {
                    ops.push(FastOp::new(
                        Op::PropAddAssign,
                        local.0 as u8,
                        object.0 as u8,
                        u8::from(is_this),
                        path.0 as i32,
                    ));
                    bc_ip.push(i as u32);
                    i += 2;
                    continue;
                }
                let quiet = matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty);
                let flags = u8::from(is_this) | (u8::from(quiet) << 1);
                ops.push(FastOp::new(
                    Op::FetchProp,
                    dst.0 as u8,
                    object.0 as u8,
                    flags,
                    path.0 as i32,
                ));
                bc_ip.push(i as u32);
            }
            I::AssignProp {
                object,
                src,
                path,
                is_this,
            } => {
                ops.push(FastOp::new(
                    Op::AssignProp,
                    object.0 as u8,
                    src.0 as u8,
                    u8::from(is_this),
                    path.0 as i32,
                ));
                bc_ip.push(i as u32);
            }
            I::IncDecProp {
                mode,
                dst,
                object,
                path,
                is_this,
            } => {
                let flags = step_code(mode) | (u8::from(is_this) << 2);
                ops.push(FastOp::new(
                    Op::IncDecProp,
                    dst.0 as u8,
                    object.0 as u8,
                    flags,
                    path.0 as i32,
                ));
                bc_ip.push(i as u32);
            }
            I::FetchThis { dst } => {
                ops.push(FastOp::new(Op::FetchThis, dst.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            I::CallMethod { site, dst, .. } => {
                if let Some(site_def) = function.method_sites.get(site.index())
                    && site_def.after.index() > i
                    && site_def.after.index() <= len
                    && site.index() <= i32::MAX as usize
                    && !is_target[i + 1..site_def.after.index()].iter().any(|&t| t)
                {
                    let after = site_def.after.index();
                    let (final_dst, fused_assign, next_i) =
                        if let Some(&I::AssignTake { local, src }) = instructions.get(after)
                            && !is_target[after]
                            && src == dst
                            && dst.index() >= locals
                            && temp_dead_after(instructions, &is_target, after, dst, function)
                        {
                            (local.0 as u8, true, after + 1)
                        } else {
                            (dst.0 as u8, false, after)
                        };
                    // A site on `$this` reads the receiver into its register
                    // here, as the `FetchThis` before the call did, and takes it.
                    if site_def.this {
                        ops.push(FastOp::new(
                            Op::FetchThis,
                            site_def.receiver.0 as u8,
                            0,
                            0,
                            0,
                        ));
                        bc_ip.push(i as u32);
                    }
                    let flags = u8::from(site_def.receiver_taken || site_def.this)
                        | (u8::from(fused_assign) << 1);
                    ops.push(FastOp::new(
                        Op::CallMethod,
                        final_dst,
                        site_def.receiver.0 as u8,
                        flags,
                        site.0 as i32,
                    ));
                    bc_ip.push(i as u32);
                    i = next_i;
                    continue;
                }
                ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            I::InitStaticCall { .. }
            | I::InitDynamicCall { .. }
            | I::InitMethodCall { .. }
            | I::InitUserCallback {
                arguments: CallbackArguments::Positional,
                ..
            } => {
                if let Some(end) = match_static_call(function, instructions, i, len)
                    && !is_target[i + 1..end].iter().any(|&t| t)
                {
                    let callee = called_value(inst).map(|callee| callee.0 as u8);
                    open_static = Some(OpenStaticCall {
                        callee,
                        copy: 0,
                        init: i,
                        call: end - 1,
                        first_op: ops.len(),
                        registers: SmallVec::new(),
                        taken: 0,
                        method: matches!(inst, I::InitMethodCall { .. }).then(|| MethodCall {
                            init: i as u32,
                            receiver: callee.unwrap_or(0),
                            taken: instructions[i + 1..end]
                                .iter()
                                .any(|&between| releases_receiver(function, between, inst)),
                        }),
                    });
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                    bc_ip.push(i as u32);
                }
            }
            I::InitCall { .. }
                if let Some(call) = named_calls::starting_at(named, i)
                    && !is_target[i + 1..call.end].iter().any(|&t| t) =>
            {
                bound_names = bound_names.max(call.bound);
                open_named = Some((call, ops.len()));
            }
            I::NameArgument { .. } if open_named.is_some() => {}
            I::SendValue { .. }
            | I::SendLocal { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendPath { .. }
                if let Some((call, _)) = open_named =>
            {
                if call.in_place.is_none() {
                    let sent = instructions[call.init + 1..i]
                        .iter()
                        .filter(|&&inst| is_send(inst))
                        .count();
                    let above = (frame_registers + call.positions[sent] as usize) as u8;
                    ops.push(match inst {
                        I::SendPath { path } => lower_sent_path(function, above, path)?,
                        I::SendConst { constant } => {
                            lower_load_const(above, constant.0, unit, &mut f64_consts)
                        }
                        I::SendTake { src, .. } => {
                            FastOp::new(Op::AssignTake, above, src.0 as u8, 0, 0)
                        }
                        I::SendValue { src, .. } | I::SendLocal { local: src } => {
                            FastOp::new(Op::Move, above, src.0 as u8, 0, 0)
                        }
                        _ => return None,
                    });
                    bc_ip.push(i as u32);
                }
            }
            I::Call { dst, .. } if let Some((call, first_op)) = open_named.take() => {
                for &(position, load) in &call.defaults {
                    let above = (frame_registers + position as usize) as u8;
                    ops.push(match load {
                        I::LoadInt { value, .. } => FastOp::new(Op::LoadInt, above, 0, 0, value),
                        I::LoadBool { value, .. } => {
                            FastOp::new(Op::LoadBool, above, u8::from(value), 0, 0)
                        }
                        I::LoadNull { .. } => FastOp::new(Op::LoadNull, above, 0, 0, 0),
                        I::LoadConst { constant, .. } => {
                            let theirs = code.unit(call.callee);
                            lower_load_const(above, constant.0, theirs, &mut f64_consts)
                        }
                        _ => return None,
                    });
                }
                if !direct_callees.contains(&call.callee) {
                    direct_callees.push(call.callee);
                }
                let (first, stays) = call
                    .in_place
                    .unwrap_or((Reg(frame_registers as u16), false));
                let assigned = assigned_to(i + 1, dst);
                let c = call.count as u8
                    | if stays { CALL_COPIES } else { 0 }
                    | if assigned.is_some() { CALL_ASSIGNS } else { 0 };
                ops.push(FastOp::new(
                    Op::CallFast,
                    assigned.unwrap_or(dst).0 as u8,
                    first.0 as u8,
                    c,
                    call.callee.0 as i32,
                ));
                // The interpreter starts at the `InitCall` again.
                bc_ip.truncate(first_op);
                bc_ip.resize(ops.len(), call.init as u32);
                i += 1 + usize::from(assigned.is_some());
                static_calls.push(StaticCall {
                    init: call.init as u32,
                    after: i as u32,
                    first_argument: 0,
                    arguments: 0,
                    taken: 0,
                });
                continue;
            }
            I::SendValue { src, .. }
            | I::SendLocal { local: src }
            | I::SendTake { src, .. }
            | I::SendUserCallback { src, .. }
                if let Some(open) = &mut open_static =>
            {
                let take = matches!(inst, I::SendTake { .. });
                let position = open.registers.len();
                open.taken |= u16::from(take) << position;
                if written(instructions, i + 1..open.call, src) {
                    // Another argument needs the register before the call:
                    // this one goes where the callee's frame starts.
                    let above = (frame_registers + position) as u8;
                    let op = if take { Op::AssignTake } else { Op::Move };
                    ops.push(FastOp::new(op, above, src.0 as u8, 0, 0));
                    bc_ip.push(i as u32);
                    open.taken |= 1 << position;
                    open.registers.push(above);
                } else {
                    open.registers.push(src.0 as u8);
                }
            }
            I::SendPath { path } if let Some(open) = &mut open_static => {
                let above = (frame_registers + open.registers.len()) as u8;
                ops.push(lower_sent_path(function, above, path)?);
                bc_ip.push(i as u32);
                open.taken |= 1 << open.registers.len();
                open.registers.push(above);
            }
            I::SendConst { constant } if let Some(open) = &mut open_static => {
                let above = (frame_registers + open.registers.len()) as u8;
                ops.push(lower_load_const(above, constant.0, unit, &mut f64_consts));
                bc_ip.push(i as u32);
                open.registers.push(above);
            }
            I::Call { dst, .. } if let Some(open) = open_static.take() => {
                let assigned = assigned_to(i + 1, dst);
                bc_ip.truncate(open.first_op);
                bc_ip.resize(ops.len() + 1, open.init as u32);
                let first_argument = argument_registers.len() as u32;
                argument_registers.extend_from_slice(&open.registers);
                let (op, callee) = match (open.callee, open.method) {
                    (None, _) => (Op::CallStatic, 0),
                    (Some(callee), None) => (Op::CallDynamic, callee),
                    // See `MethodCall`. A number too high for it is rare
                    // enough to leave the call to the interpreter.
                    (_, Some(method)) => {
                        method_calls.push(method);
                        match u8::try_from(frame_registers + method_calls.len() - 1) {
                            Ok(number) => (Op::CallDynamic, number),
                            Err(_) => (Op::Deopt, 0),
                        }
                    }
                };
                ops.push(FastOp::new(
                    op,
                    assigned.unwrap_or(dst).0 as u8,
                    callee,
                    open.copy,
                    static_calls.len() as i32,
                ));
                i += 1 + usize::from(assigned.is_some());
                let after = i as u32;
                // There is no copy to release, except in the interpreter.
                if open.copy != 0
                    && !is_target[i]
                    && matches!(instructions[i], I::Clear { reg } if reg.0 as u8 == open.copy)
                {
                    i += 1;
                }
                static_calls.push(StaticCall {
                    init: open.init as u32,
                    after,
                    first_argument,
                    arguments: open.registers.len() as u8,
                    taken: open.taken,
                });
                continue;
            }
            I::New { class } => {
                if let Some(I::Call { dst, .. }) = next
                    && class.index() <= i32::MAX as usize
                {
                    let (final_dst, fused_assign, next_i) =
                        if let Some(&I::AssignTake { local, src }) = instructions.get(i + 2)
                            && !is_target[i + 2]
                            && src == dst
                            && dst.index() >= locals
                            && temp_dead_after(instructions, &is_target, i + 2, dst, function)
                        {
                            (local.0 as u8, true, i + 3)
                        } else {
                            (dst.0 as u8, false, i + 2)
                        };
                    ops.push(FastOp::new(
                        Op::NewObj0,
                        final_dst,
                        0,
                        u8::from(fused_assign),
                        class.0 as i32,
                    ));
                    bc_ip.push(i as u32);
                    i = next_i;
                    continue;
                }
                if let Some(end) = match_new_span(function, instructions, i, len)
                    && !is_target[i + 1..end].iter().any(|&t| t)
                {
                    new_depth += 1;
                    let first = !arguments_keep_ids(function, &instructions[i + 1..end]);
                    let class = class.0 as i32;
                    ops.push(FastOp::new(Op::BeginNew, u8::from(first), 0, 0, class));
                    bc_ip.push(i as u32);
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                    bc_ip.push(i as u32);
                }
            }
            I::SendValue { src, .. } if new_depth > 0 => {
                ops.push(FastOp::new(Op::SendNew, src.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            I::SendLocal { local } if new_depth > 0 => {
                ops.push(FastOp::new(Op::SendNew, local.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            I::SendTake { src, .. } if new_depth > 0 => {
                ops.push(FastOp::new(Op::SendNew, src.0 as u8, 1, 0, 0));
                bc_ip.push(i as u32);
            }
            // A value that is in no register yet, such as `$this->width`,
            // goes through the first one above the frame.
            I::SendConst { .. } | I::SendPath { .. } if new_depth > 0 => {
                let above = frame_registers as u8;
                ops.push(match inst {
                    I::SendPath { path } => lower_sent_path(function, above, path)?,
                    I::SendConst { constant } => {
                        lower_load_const(above, constant.0, unit, &mut f64_consts)
                    }
                    _ => return None,
                });
                ops.push(FastOp::new(Op::SendNew, above, 1, 0, 0));
                bc_ip.resize(ops.len(), i as u32);
                sent_above = 1;
            }
            I::Call { dst, .. } if new_depth > 0 => {
                new_depth -= 1;
                if new_depth == 0
                    && let Some(&I::AssignTake { local, src }) = instructions.get(i + 1)
                    && !is_target[i + 1]
                    && src == dst
                    && dst.index() >= locals
                    && temp_dead_after(instructions, &is_target, i + 1, dst, function)
                {
                    ops.push(FastOp::new(Op::FinishNew, local.0 as u8, 0, 1, 0));
                    bc_ip.push(i as u32);
                    i += 2;
                    continue;
                }
                ops.push(FastOp::new(Op::FinishNew, dst.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            I::AssignOpPath {
                op: BinaryOp::Add,
                dst,
                path,
                src,
            } if dst.index() >= locals && reads[dst.index()] == 0 => {
                if let Some(def) = function.paths.get(path.index())
                    && let PathBase::Register(arr) = def.base
                    && let [Step::Index(idx)] = def.steps.as_slice()
                {
                    ops.push(FastOp::new(
                        Op::ArrAddAssignInt,
                        arr.0 as u8,
                        idx.0 as u8,
                        src.0 as u8,
                        0,
                    ));
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                }
                bc_ip.push(i as u32);
            }
            I::AppendLocal { local, src } | I::ArrayPush { array: local, src } => {
                ops.push(FastOp::new(Op::ArrPush, local.0 as u8, src.0 as u8, 0, 0));
                bc_ip.push(i as u32);
            }
            I::ArrayFill {
                array,
                src,
                position,
            } => {
                let released = src.index() >= function.locals.len()
                    && match next {
                        Some(I::Clear { reg }) => reg == src,
                        Some(I::ClearSet { registers }) => registers.contains(src),
                        _ => false,
                    };
                let how = if released {
                    NEW_FILLED_TAKE
                } else {
                    NEW_FILLED
                };
                let (array, src) = (array.0 as u8, src.0 as u8);
                ops.push(FastOp::new(Op::NewValue, array, src, how, position.into()));
                bc_ip.push(i as u32);
            }
            I::UnsetPath { path } => {
                if let Some(def) = function.paths.get(path.index())
                    && let PathBase::Register(arr) = def.base
                    && let [Step::Index(idx)] = def.steps.as_slice()
                {
                    ops.push(FastOp::new(Op::ArrUnsetInt, arr.0 as u8, idx.0 as u8, 0, 0));
                } else {
                    ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                }
                bc_ip.push(i as u32);
            }
            I::CallDirect {
                function: declared,
                args,
                count,
                dst,
                by_copy,
                ..
            } if count <= 16 => {
                let callee_idx = FunctionIndex(facts.unit_first.0 + 1 + declared.0);
                // Specialize self-recursive 1-arg and 2-arg untyped plain calls (`fibo_r`, `Ack`).
                if callee_idx == self_idx
                    && self_fast_recursive
                    && count == facts.parameters
                    && (count == 1 || count == 2)
                {
                    let (op, c) = if count == 1 {
                        (Op::CallSelf1, u8::from(by_copy))
                    } else {
                        (Op::CallSelf2, (args.0 + 1) as u8)
                    };
                    ops.push(FastOp::new(op, dst.0 as u8, args.0 as u8, c, 0));
                } else if let Some((_, callee_facts)) =
                    code.declared_facts(facts.unit_first, declared.index())
                    && callee_facts.shape == FunctionShape::Plain
                    && callee_facts.takes_values_only()
                    && callee_facts.typed_parameters() == 0
                    && count == callee_facts.parameters
                    && callee_facts.return_mask.is_none_or(|m| {
                        m.intersects(phera_bytecode::TypeMask::NULL)
                            || m.intersects(phera_bytecode::TypeMask::VOID)
                    })
                    && callee_facts.instructions.as_ref() == [I::ReturnNull]
                {
                    // Empty-body `[ReturnNull]` untyped plain function -> single-op CallNoop!
                    // Bit 7 of `c` carries `by_copy` so caller locals are never cleared.
                    let c = (count as u8) | if by_copy { 0x80 } else { 0 };
                    ops.push(FastOp::new(Op::CallNoop, dst.0 as u8, args.0 as u8, c, 0));
                } else {
                    if !direct_callees.contains(&callee_idx) {
                        direct_callees.push(callee_idx);
                    }
                    let assigned = assigned_to(i + 1, dst);
                    let c = (count as u8)
                        | if by_copy { CALL_COPIES } else { 0 }
                        | if assigned.is_some() { CALL_ASSIGNS } else { 0 };
                    ops.push(FastOp::new(
                        Op::CallFast,
                        assigned.unwrap_or(dst).0 as u8,
                        args.0 as u8,
                        c,
                        callee_idx.0 as i32,
                    ));
                    bc_ip.push(i as u32);
                    i += 1 + usize::from(assigned.is_some());
                    continue;
                }
                bc_ip.push(i as u32);
            }
            I::Return { src } => {
                ops.push(FastOp::new(Op::ReturnReg, src.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            I::ReturnNull => {
                ops.push(FastOp::new(Op::ReturnNull, 0, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            I::IterStart { iter, src, .. } if walks_value(i) => {
                ops.push(FastOp::new(
                    Op::IterStart,
                    src.0 as u8,
                    loop_register(iter),
                    0,
                    0,
                ));
                bc_ip.push(i as u32);
            }
            I::IterNext { iter, value, end } if walks_value(i) => {
                patch_jumps.push((ops.len(), end.index(), JumpPatch::Imm));
                ops.push(FastOp::new(
                    Op::IterNext,
                    value.0 as u8,
                    loop_register(iter),
                    0,
                    0,
                ));
                bc_ip.push(i as u32);
            }
            I::IterNextKeyed {
                iter,
                key,
                value,
                end,
            } if walks_value(i) => {
                patch_jumps.push((ops.len(), end.index(), JumpPatch::Imm));
                ops.push(FastOp::new(
                    Op::IterNextKeyed,
                    value.0 as u8,
                    loop_register(iter),
                    key.0 as u8,
                    0,
                ));
                bc_ip.push(i as u32);
            }
            I::IterEnd { iter } if walks_value(i) => {
                ops.push(FastOp::new(Op::IterEnd, loop_register(iter), 0, 0, 0));
                bc_ip.push(i as u32);
            }
            I::Echo { src } => {
                ops.push(FastOp::new(Op::Echo, src.0 as u8, 0, 0, 0));
                bc_ip.push(i as u32);
            }
            _ => {
                ops.push(FastOp::new(Op::Deopt, 0, 0, 0, 0));
                bc_ip.push(i as u32);
            }
        }
        i += 1;
    }

    // Patch all branch targets from bytecode IPs to FastOp indices.
    for (op_pos, bc_target, kind) in patch_jumps {
        let fast_target = bc_to_fast
            .get(bc_target)
            .copied()
            .filter(|&t| t != u16::MAX)
            .unwrap_or(ops.len() as u16) as usize;
        if fast_target >= 32_768 {
            return None;
        }
        match kind {
            JumpPatch::Imm => {
                ops[op_pos].imm = fast_target as i32;
            }
            JumpPatch::Bc16 => {
                ops[op_pos].b = (fast_target & 0xff) as u8;
                ops[op_pos].c = ((fast_target >> 8) & 0xff) as u8;
            }
            JumpPatch::Bc15When(when) => {
                ops[op_pos].b = (fast_target & 0xff) as u8;
                ops[op_pos].c = (((fast_target >> 8) & 0x7f) as u8) | if when { 0x80 } else { 0 };
            }
        }
    }

    let local_count = locals.min(255) as u8;

    // Post-pass -1: Thread trampoline jumps (`Branch -> Jump(X)` -> `Branch(X)`)
    // so compound `while (a && b)` back-edges target the loop header directly!
    thread_jumps(&mut ops);

    // Post-pass 0: Peel rotated-loop entry `Jump(cond)` into an inverted guard
    // branch so `cond` is no longer a jump target, unlocking `IncLoop*`/`DecLoop*`
    // and all inner-loop fusions!
    peel_rotated_loop_entries(&mut ops, &mut bc_ip, &mut bc_to_fast);

    // Post-pass 1: Fuse tight array inner loops (`ArrAddFromArrLoop`, `ArrUnsetStepLoop`).
    fuse_array_inner_loops(&mut ops, &mut bc_ip, &mut bc_to_fast, local_count);

    // Post-pass 1b: Put the functions that only calculate into their callers.
    let inlined = inline::Caller {
        index: self_idx,
        registers: frame_registers,
        room: MAX_FAST_REGS - frame_registers,
        depth,
        ops: &mut ops,
        bc_ip: &mut bc_ip,
        bc_to_fast: &mut bc_to_fast,
        f64_consts: &mut f64_consts,
    }
    .inline_calls(code);
    bound_names = bound_names.max(inlined.bound_names);

    // Post-pass 1c: Offer the loops with calls to native code.
    let loop_offers = offers::insert(
        &mut ops,
        &mut bc_ip,
        &mut bc_to_fast,
        local_count,
        |start| native_takes(code.function(self_idx), start),
    );

    // Post-pass 2: Extract unboxed `ScalarLoop` kernels and insert `EnterScalarLoop`.
    let scalar_loops = extract_scalar_loops(
        &mut ops,
        &mut bc_ip,
        &mut bc_to_fast,
        local_count,
        &f64_consts,
        &local_float,
    );

    // Post-pass 2b: Extract hoisted single-list `ListLoop` kernels (`heapsort_r`, `sieve`).
    let list_loops = if scalar_loops.is_empty() {
        extract_list_loops(&mut ops, &mut bc_ip, &mut bc_to_fast, local_count)
    } else {
        Vec::new()
    };

    // Post-pass 3: Compile pure-`i64` self-recursion kernel (`fibo_r`, `Ack`).
    let int_rec = crate::fast_tier::int_rec::try_compile_int_rec(
        &ops,
        &bc_ip,
        function.registers as u8,
        local_count,
        facts.parameters as u8,
        facts.shape == FunctionShape::Plain,
        facts.takes_values_only(),
        facts.typed_parameters(),
        facts.return_mask.is_some(),
    );

    // Post-pass 4: Prune `bc_to_fast` entry points that can reach `Op::Deopt`
    // before entering a Tier-2-clean loop so dirty loops (e.g. method calls
    // alongside a clean scalar loop) never bounce in and out of Tier 2.
    prune_deopt_entries(&ops, &mut bc_to_fast);

    let leaf_body = detect_leaf_body(
        &ops,
        // What a closure captured follows its arguments.
        facts.parameters.saturating_add(function.captures).min(255) as u8,
        facts.required == facts.parameters
            && facts.shape == FunctionShape::Plain
            && facts.takes_values_only(),
    );

    let kept_params = borrowed::kept_parameters(
        &ops,
        &static_calls,
        &argument_registers,
        facts.parameters as usize,
    );

    // Last, as the passes above look for `EnterScalarLoop`.
    let mut number_offers: Vec<Option<crate::fast_tier::HandOver>> = Vec::new();
    number_offers.resize_with(scalar_loops.len(), Option::default);
    for (op, &start) in ops.iter_mut().zip(&bc_ip) {
        let index = op.imm as usize;
        if op.op == Op::EnterScalarLoop
            // One instruction is counted, without running the rounds.
            && scalar_loops[index].ops.len() > 1
            && native_takes(code.function(self_idx), start as usize)
        {
            op.op = Op::OfferLoop;
            op.a = offers::OFFER_NUMBERS;
            number_offers[index] = Some(crate::fast_tier::HandOver::default());
        }
    }

    let enterable = facts.shape == FunctionShape::Plain
        && facts.takes_values_only()
        && facts.parameters as usize <= MAX_FAST_REGS;
    Some((
        FastFunction {
            index: self_idx,
            ops: ops.into_boxed_slice(),
            bc_ip: bc_ip.into_boxed_slice(),
            bc_to_fast: bc_to_fast.into_boxed_slice(),
            f64_consts: f64_consts.into_boxed_slice(),
            scalar_loops: scalar_loops.into_boxed_slice(),
            list_loops: list_loops.into_boxed_slice(),
            int_rec,
            leaf_body,
            type_deopts: AtomicU8::new(0),
            closure_scope: AtomicU32::new(u32::MAX),
            reg_count: frame_registers as u8,
            loops: (foreach_registers / foreach::REGISTERS) as u8,
            local_count,
            typed_params: facts.typed_parameters(),
            kept_params,
            param_masks: code.cold_facts(self_idx).parameter_masks.clone(),
            return_mask: facts.return_mask,
            accepts: accepted_tags(facts, &code.cold_facts(self_idx).parameter_masks),
            returns: facts.return_mask.map_or(ALL_TAGS, |mask| {
                // A plain `return;` answers a `void` function's caller null.
                let null = mask.intersects(TypeMask::VOID);
                tags_of(mask) | u8::from(null) << TAG_NULL
            }),
            required: if enterable {
                facts.required as u8
            } else {
                u8::MAX
            },
            optional: if enterable {
                (facts.parameters - facts.required) as u8
            } else {
                0
            },
            clean: (frame_registers
                + if static_calls.is_empty() {
                    inlined.registers.max(sent_above)
                } else {
                    inlined.registers.max(MAX_ARGUMENTS)
                }) as u16,
            unit: facts.unit_first,
            argument_registers: argument_registers.into_boxed_slice(),
            static_calls: static_calls.into_boxed_slice(),
            method_calls: method_calls.into_boxed_slice(),
            bound_names,
            hand_over: has_native_loop(code.function(self_idx))
                .then(crate::fast_tier::HandOver::default),
            offers: number_offers.into_boxed_slice(),
            loop_offers: loop_offers.into_boxed_slice(),
        },
        direct_callees,
    ))
}

/// Whether native code may take the loop at `start` as a whole.
fn native_takes(function: &Function, start: usize) -> bool {
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    return phera_jit::runtime_enabled() && phera_jit::loops::may_take(function, start);
    #[cfg(not(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )))]
    {
        let _ = (function, start);
        false
    }
}

/// Whether native code may go on with a loop of `function`.
fn has_native_loop(function: &Function) -> bool {
    #[cfg(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    return phera_jit::loop_candidate(function);
    #[cfg(not(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )))]
    {
        let _ = function;
        false
    }
}

/// Whether `inst` passes an argument, of those in a [`NamedCall`].
fn is_send(inst: I) -> bool {
    matches!(
        inst,
        I::SendValue { .. }
            | I::SendLocal { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendPath { .. }
    )
}

/// The static call, or the call of a value, whose instructions are being
/// lowered.
struct OpenStaticCall {
    /// The register with the value that is called.
    callee: Option<u8>,
    /// The register that the interpreter copies that value to first, for as
    /// long as the call runs, or 0.
    copy: u8,
    /// The bytecode IPs of its `InitStaticCall` and of its `Call`.
    init: usize,
    call: usize,
    /// The first op that works out an argument.
    first_op: usize,
    /// Where each argument is at the call, and one bit per argument that
    /// leaves its register.
    registers: SmallVec<[u8; MAX_ARGUMENTS]>,
    taken: u16,
    /// For the call of a method.
    method: Option<MethodCall>,
}

/// One bit per tag of a value that is not in the heap.
const ALL_TAGS: u8 = 1 << TAG_NULL | 1 << TAG_BOOL | 1 << TAG_INT | 1 << TAG_FLOAT | 1 << TAG_CONST;

/// The tags of which `mask` takes every value as it is.
fn tags_of(mask: TypeMask) -> u8 {
    [
        (TypeMask::NULL, TAG_NULL),
        (TypeMask::BOOL, TAG_BOOL),
        (TypeMask::INT, TAG_INT),
        (TypeMask::FLOAT, TAG_FLOAT),
    ]
    .into_iter()
    .filter(|&(types, _)| mask.contains(types))
    .fold(0, |tags, (_, tag)| tags | 1 << tag)
}

/// [`FastFunction::accepts`].
fn accepted_tags(facts: &crate::function_facts::FunctionFacts, masks: &[TypeMask]) -> Box<[u8]> {
    (0..facts.parameters as usize)
        .map(|index| match masks.get(index) {
            _ if !facts.is_typed(index) => ALL_TAGS,
            Some(&mask) => tags_of(mask),
            None => 0,
        })
        .collect()
}

/// Detect pure straight-line scalar leaf functions (`return $x;`, `return 42;`,
/// `return $a + $b;`, `return $x + 1;`) that a call evaluates without a frame.
/// The call puts a value in each of the first `param_count` registers.
fn detect_leaf_body(
    ops: &[FastOp],
    param_count: u8,
    takes_all: bool,
) -> Option<crate::fast_tier::LeafBody> {
    use crate::fast_tier::LeafBody;
    if !takes_all {
        return None;
    }
    // Strip the trailing unreachable `Op::ReturnNull` appended to PHP functions.
    let body = match ops {
        [
            head @ ..,
            FastOp {
                op: Op::ReturnNull, ..
            },
        ] if !head.is_empty() => head,
        slice => slice,
    };
    match body {
        [
            FastOp {
                op: Op::ReturnReg,
                a,
                ..
            },
        ] if *a < param_count => Some(LeafBody::ReturnParam { param: *a }),
        [
            FastOp {
                op: Op::RetIntImm,
                imm,
                ..
            },
        ] => Some(LeafBody::ReturnInt(*imm)),
        [
            FastOp {
                op: Op::ReturnNull, ..
            },
        ] => Some(LeafBody::ReturnNull),
        [
            FastOp {
                op: bin_op,
                a: dst,
                b: lhs,
                c: rhs,
                ..
            },
            FastOp {
                op: Op::ReturnReg,
                a: ret,
                ..
            },
        ] if *dst == *ret && *lhs < param_count && *rhs < param_count => {
            let kind = match bin_op {
                Op::AddNum => 0,
                Op::SubNum => 1,
                Op::MulNum => 2,
                _ => return None,
            };
            Some(LeafBody::BinParamParam {
                kind,
                lhs: *lhs,
                rhs: *rhs,
            })
        }
        [
            FastOp {
                op: bin_op,
                a: dst,
                b: lhs,
                imm,
                ..
            },
            FastOp {
                op: Op::ReturnReg,
                a: ret,
                ..
            },
        ] if *dst == *ret && *lhs < param_count => {
            let kind = match bin_op {
                Op::AddImm => 0,
                Op::SubImm => 1,
                Op::MulImm => 2,
                _ => return None,
            };
            Some(LeafBody::BinParamImm {
                kind,
                lhs: *lhs,
                imm: *imm,
            })
        }
        _ => None,
    }
}

/// Remove `bc_to_fast` entry points from which control can reach an `Op::Deopt`
/// without first entering a Tier-2-clean loop.
///
/// Functions with zero `Op::Deopt` keep every entry point. Mixed functions
/// (e.g., a method-call loop beside a clean scalar loop) only permit Tier-2
/// entry inside or strictly leading into their clean loops, eliminating
/// per-iteration Tier-2 entry/deopt thrashing.
fn prune_deopt_entries(ops: &[FastOp], bc_to_fast: &mut [u16]) {
    let n = ops.len();
    if !ops.iter().any(|op| op.op == Op::Deopt) {
        return;
    }

    // 1. Mark all Tier-2-clean loop anchors.
    let mut safe = vec![false; n];
    for (i, op) in ops.iter().enumerate() {
        if matches!(op.op, Op::EnterScalarLoop | Op::EnterListLoop) {
            safe[i] = true;
            continue;
        }
        if let Some(target) = crate::fast_tier::scalar_loop::fast_op_branch_target(*op)
            && target <= i
            && !ops[target..=i].iter().any(|o| o.op == Op::Deopt)
        {
            for slot in &mut safe[target..=i] {
                *slot = true;
            }
        }
    }

    // 1b. Mark dirty-only loops (contain `Op::Deopt` and NO inner clean loop):
    // an IP inside a dirty-only loop must never re-enter Tier 2 even if a later
    // clean loop follows the loop exit.
    let mut in_dirty_only_loop = vec![false; n];
    for (i, op) in ops.iter().enumerate() {
        if let Some(target) = crate::fast_tier::scalar_loop::fast_op_branch_target(*op)
            && target <= i
            && ops[target..=i].iter().any(|o| o.op == Op::Deopt)
            && !safe[target..=i].iter().any(|&c| c)
        {
            for slot in &mut in_dirty_only_loop[target..=i] {
                *slot = true;
            }
        }
    }

    // 2. Propagate backwards: non-Deopt ops outside dirty-only loops that can
    // reach a clean loop before hitting `Op::Deopt` are safe entry points.
    loop {
        let mut changed = false;
        for i in (0..n).rev() {
            if safe[i] || in_dirty_only_loop[i] || ops[i].op == Op::Deopt {
                continue;
            }
            let op = ops[i].op;
            if matches!(op, Op::ReturnReg | Op::RetIntImm | Op::ReturnNull) {
                continue;
            }
            let can_enter = if op == Op::Jump {
                let target = ops[i].imm as usize;
                target < n && safe[target]
            } else if let Some(target) =
                crate::fast_tier::scalar_loop::fast_op_branch_target(ops[i])
            {
                (target < n && safe[target]) || (i + 1 < n && safe[i + 1])
            } else {
                i + 1 < n && safe[i + 1]
            };
            if can_enter {
                safe[i] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    for slot in bc_to_fast.iter_mut() {
        if *slot != u16::MAX && !safe.get(*slot as usize).copied().unwrap_or(false) {
            *slot = u16::MAX;
        }
    }
}

/// Thread trampoline jumps: if any branch or jump targets an unconditional
/// `Op::Jump`, redirect it straight to the final destination (up to 8 hops).
fn thread_jumps(ops: &mut [FastOp]) {
    let n = ops.len();
    for i in 0..n {
        let Some(mut target) = crate::fast_tier::scalar_loop::fast_op_branch_target(ops[i]) else {
            continue;
        };
        let orig = target;
        for _ in 0..8 {
            if target < n && ops[target].op == Op::Jump {
                let next = ops[target].imm as usize;
                if next == target || next >= 32_768 {
                    break;
                }
                target = next;
            } else {
                break;
            }
        }
        if target != orig {
            set_fast_op_branch_target(&mut ops[i], target);
        }
    }
}

fn set_fast_op_branch_target(op: &mut FastOp, target: usize) {
    match op.op {
        Op::Jump
        | Op::JumpIf
        | Op::JumpIfNot
        | Op::JumpIfNull
        | Op::JumpIfNotNull
        | Op::BranchCmp
        | Op::IncLoopLtReg
        | Op::IncLoopLeReg
        | Op::DecLoopGeReg
        | Op::DecLoopGtReg
        | Op::IterNext
        | Op::IterNextKeyed => {
            op.imm = target as i32;
        }
        Op::IncLoopLtImm | Op::IncLoopLeImm | Op::DecLoopGeImm | Op::DecLoopGtImm => {
            op.b = (target & 0xff) as u8;
            op.c = ((target >> 8) & 0xff) as u8;
        }
        Op::BranchLtImm
        | Op::BranchLeImm
        | Op::BranchGtImm
        | Op::BranchGeImm
        | Op::BranchEqImm
        | Op::BranchNeImm
        | Op::BranchIdentImm
        | Op::BranchNotIdentImm => {
            let when = op.c & 0x80;
            op.b = (target & 0xff) as u8;
            op.c = (((target >> 8) & 0x7f) as u8) | when;
        }
        _ => {}
    }
}

/// Peel `Jump(cond)` -> inverted guard at entry of bottom-tested rotated loops,
/// then fuse `IncLocalFast/DecLocalFast + Branch*` -> `IncLoop*`/`DecLoop*`.
fn peel_rotated_loop_entries(ops: &mut Vec<FastOp>, bc_ip: &mut Vec<u32>, bc_to_fast: &mut [u16]) {
    let n = ops.len();
    // Step 1: Invert `Jump(cond)` where `ops[cond]` branches back to `j + 1`.
    for j in 0..n {
        if ops[j].op != Op::Jump {
            continue;
        }
        let cond = ops[j].imm as usize;
        if cond <= j + 1 || cond >= n || cond + 1 >= 32_768 {
            continue;
        }
        let exit_target = cond + 1;
        let cond_op = ops[cond];
        let inverted = match cond_op.op {
            Op::BranchCmp if cond_op.imm as usize == j + 1 => Some(FastOp::new(
                Op::BranchCmp,
                cond_op.a ^ 0x10,
                cond_op.b,
                cond_op.c,
                exit_target as i32,
            )),
            Op::BranchLtImm
            | Op::BranchLeImm
            | Op::BranchGtImm
            | Op::BranchGeImm
            | Op::BranchEqImm
            | Op::BranchNeImm
            | Op::BranchIdentImm
            | Op::BranchNotIdentImm => {
                let target = (cond_op.b as usize) | (((cond_op.c & 0x7f) as usize) << 8);
                if target == j + 1 {
                    let inv_when = (cond_op.c & 0x80) ^ 0x80;
                    Some(FastOp::new(
                        cond_op.op,
                        cond_op.a,
                        (exit_target & 0xff) as u8,
                        (((exit_target >> 8) & 0x7f) as u8) | inv_when,
                        cond_op.imm,
                    ))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(guard) = inverted {
            ops[j] = guard;
            bc_ip[j] = bc_ip[cond];
        }
    }

    // Step 2: Recompute jump targets and fuse `IncLocalFast/DecLocalFast + Branch*`.
    let mut is_target = vec![false; n + 1];
    for &op in ops.iter() {
        if let Some(t) = crate::fast_tier::scalar_loop::fast_op_branch_target(op)
            && t < is_target.len()
        {
            is_target[t] = true;
        }
    }

    let mut fused_at: Vec<usize> = Vec::new();
    let mut i = 0usize;
    while i + 1 < n {
        if !is_target[i + 1] && matches!(ops[i].op, Op::IncLocalFast | Op::DecLocalFast) {
            let is_inc = ops[i].op == Op::IncLocalFast;
            let local = ops[i].a;
            let next = ops[i + 1];
            let fused = match next.op {
                Op::BranchLtImm | Op::BranchLeImm | Op::BranchGeImm | Op::BranchGtImm
                    if next.a == local && (next.c & 0x80) != 0 =>
                {
                    let target = (next.b as usize) | (((next.c & 0x7f) as usize) << 8);
                    let fop = match (is_inc, next.op) {
                        (true, Op::BranchLtImm) => Some(Op::IncLoopLtImm),
                        (true, Op::BranchLeImm) => Some(Op::IncLoopLeImm),
                        (false, Op::BranchGeImm) => Some(Op::DecLoopGeImm),
                        (false, Op::BranchGtImm) => Some(Op::DecLoopGtImm),
                        _ => None,
                    };
                    fop.map(|op| {
                        FastOp::new(
                            op,
                            local,
                            (target & 0xff) as u8,
                            ((target >> 8) & 0xff) as u8,
                            next.imm,
                        )
                    })
                }
                Op::BranchCmp if (next.a & 0x10) != 0 && next.b == local => {
                    let cmp = next.a & 0x0f;
                    let fop = match (is_inc, cmp) {
                        (true, CMP_LT) => Some(Op::IncLoopLtReg),
                        (true, CMP_LE) => Some(Op::IncLoopLeReg),
                        (false, CMP_GE) => Some(Op::DecLoopGeReg),
                        (false, CMP_GT) => Some(Op::DecLoopGtReg),
                        _ => None,
                    };
                    fop.map(|op| FastOp::new(op, local, next.c, 0, next.imm))
                }
                // Top-tested `for` loop (`head: Branch*(when=false, local, exit=i+2);
                // body...; IncLocalFast(local); Jump(head); exit:`): fuse the latch
                // directly into `IncLoop*`/`DecLoop*` targeting `head + 1`, keeping
                // `ops[head]` as the entry guard!
                Op::Jump => {
                    let head = next.imm as usize;
                    let exit = i + 2;
                    if head < i && head + 1 < 32_768 {
                        let body_start = head + 1;
                        let guard = ops[head];
                        match guard.op {
                            Op::BranchCmp
                                if (guard.a & 0x10) == 0
                                    && guard.b == local
                                    && guard.imm as usize == exit =>
                            {
                                let cmp = guard.a & 0x0f;
                                let fop = match (is_inc, cmp) {
                                    (true, CMP_LT) => Some(Op::IncLoopLtReg),
                                    (true, CMP_LE) => Some(Op::IncLoopLeReg),
                                    (false, CMP_GE) => Some(Op::DecLoopGeReg),
                                    (false, CMP_GT) => Some(Op::DecLoopGtReg),
                                    _ => None,
                                };
                                fop.map(|op| FastOp::new(op, local, guard.c, 0, body_start as i32))
                            }
                            Op::BranchLtImm
                            | Op::BranchLeImm
                            | Op::BranchGeImm
                            | Op::BranchGtImm
                                if guard.a == local && (guard.c & 0x80) == 0 =>
                            {
                                let target =
                                    (guard.b as usize) | (((guard.c & 0x7f) as usize) << 8);
                                if target == exit {
                                    let fop = match (is_inc, guard.op) {
                                        (true, Op::BranchLtImm) => Some(Op::IncLoopLtImm),
                                        (true, Op::BranchLeImm) => Some(Op::IncLoopLeImm),
                                        (false, Op::BranchGeImm) => Some(Op::DecLoopGeImm),
                                        (false, Op::BranchGtImm) => Some(Op::DecLoopGtImm),
                                        _ => None,
                                    };
                                    fop.map(|op| {
                                        FastOp::new(
                                            op,
                                            local,
                                            (body_start & 0xff) as u8,
                                            ((body_start >> 8) & 0xff) as u8,
                                            guard.imm,
                                        )
                                    })
                                } else {
                                    None
                                }
                            }
                            _ => None,
                        }
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(fop) = fused {
                ops[i] = fop;
                fused_at.push(i + 1);
                i += 2;
                continue;
            }
        }
        i += 1;
    }

    if fused_at.is_empty() {
        return;
    }

    // Compact away the fused second instructions and remap all targets + `bc_to_fast`.
    let mut skip = vec![false; n];
    for idx in fused_at {
        skip[idx] = true;
    }
    let mut old_to_new = vec![0usize; n + 1];
    let mut new_ops = Vec::with_capacity(n);
    let mut new_bc_ip = Vec::with_capacity(n);
    for idx in 0..n {
        old_to_new[idx] = new_ops.len();
        if !skip[idx] {
            new_ops.push(ops[idx]);
            new_bc_ip.push(bc_ip[idx]);
        }
    }
    old_to_new[n] = new_ops.len();

    for op in &mut new_ops {
        remap_fast_op_target(op, &old_to_new);
    }
    for slot in bc_to_fast.iter_mut() {
        if *slot != u16::MAX && (*slot as usize) < old_to_new.len() {
            if skip[*slot as usize] {
                *slot = u16::MAX;
            } else {
                *slot = old_to_new[*slot as usize] as u16;
            }
        }
    }
    *ops = new_ops;
    *bc_ip = new_bc_ip;
}

fn fuse_array_inner_loops(
    ops: &mut Vec<FastOp>,
    bc_ip: &mut Vec<u32>,
    bc_to_fast: &mut [u16],
    local_count: u8,
) {
    let n = ops.len();
    let mut is_target = vec![false; n + 1];
    for &op in ops.iter() {
        if let Some(t) = crate::fast_tier::scalar_loop::fast_op_branch_target(op)
            && t < is_target.len()
        {
            is_target[t] = true;
        }
    }

    let mut skip = vec![false; n];
    let mut changed = false;
    let mut i = 0usize;
    while i < n {
        // Pattern 1a: `ArrAddFromArr(Y, X, j) + [Clear* ] + DecLoopGeImm(j, target=i, lim)`
        // Pattern 1b: `[Move(t_idx, j)] + ArrGetInt(t_val, X, t_idx|j) + ArrAddAssignInt(Y, j, t_val) + [Clear* ] + DecLoopGeImm(j, target=i, lim)`
        if let Some((y_reg, x_reg, j_reg, end_idx, lim)) =
            match_arr_add_loop(ops, &is_target, i, local_count)
        {
            ops[i] = FastOp::new(Op::ArrAddFromArrLoop, y_reg, x_reg, j_reg, lim);
            skip[(i + 1)..=end_idx].fill(true);
            changed = true;
            i = end_idx + 1;
            continue;
        }

        // Pattern 2: `ArrUnsetInt(flags, k) + [Clear* ] + AddAssign(k, step) + [Clear* ] + BranchLeImm(k, when=true, target=i, lim)`
        if let Some((arr_reg, k_reg, step_reg, end_idx, lim)) =
            match_arr_unset_step_loop(ops, &is_target, i, local_count)
        {
            ops[i] = FastOp::new(Op::ArrUnsetStepLoop, arr_reg, k_reg, step_reg, lim);
            skip[(i + 1)..=end_idx].fill(true);
            changed = true;
            i = end_idx + 1;
            continue;
        }

        // Pattern 3: `[LoadInt(t, c)] + ArrSetInt(flags, k, t|v) + [Clear* ] + AddAssign(k, step) + [Clear* ] + BranchLeImm(k, when=true, target=i, lim)`
        if let Some((arr_reg, k_reg, step_reg, end_idx, packed_imm)) =
            match_arr_set_step_loop(ops, &is_target, i, local_count)
        {
            ops[i] = FastOp::new(Op::ArrSetRegStepLoop, arr_reg, k_reg, step_reg, packed_imm);
            skip[(i + 1)..=end_idx].fill(true);
            changed = true;
            i = end_idx + 1;
            continue;
        }

        // Pattern 3b: `Arr2DGetInt(t1, m1, i, k) + Arr2DGetInt(t2, m2, k, j) + Mul(t3, t1, t2) + AddAssign(acc, t3) + IncLoopLtReg(k, cols, target=i)`
        if let Some((acc_reg, k_reg, cols_reg, end_idx, packed_imm)) =
            match_arr_2d_mul_add_loop(ops, &is_target, i, local_count)
        {
            ops[i] = FastOp::new(Op::Arr2DMulAddLoop, acc_reg, k_reg, cols_reg, packed_imm);
            skip[(i + 1)..=end_idx].fill(true);
            changed = true;
            i = end_idx + 1;
            continue;
        }

        // Pattern 4: `LoadConstRef(t, id) + CallNoop(dead_dst, t, 1)` -> `CallNoop(dead_dst, 0, 0)`
        if i + 1 < n
            && !is_target[i + 1]
            && ops[i].op == Op::LoadConstRef
            && ops[i].a >= local_count
            && ops[i + 1].op == Op::CallNoop
            && ops[i + 1].c == 1
            && ops[i + 1].b == ops[i].a
            && ops[i + 1].a >= local_count
        {
            ops[i] = FastOp::new(Op::CallNoop, ops[i + 1].a, 0, 0, 0);
            skip[i + 1] = true;
            changed = true;
            i += 2;
            continue;
        }

        // Pattern 5: `Move(t, src) + ArrGetInt(dst, arr, t)` -> `ArrGetInt(dst, arr, src)`
        // (when `t` is a temp overwritten or cleared immediately after)
        if i + 1 < n
            && !is_target[i + 1]
            && ops[i].op == Op::Move
            && ops[i].a >= local_count
            && ops[i + 1].op == Op::ArrGetInt
            && ops[i + 1].c == ops[i].a
            && ops[i + 1].b != ops[i].a
            && fast_temp_dead_after(ops, &is_target, i + 1, ops[i].a)
        {
            let mut g = ops[i + 1];
            g.c = ops[i].b;
            ops[i] = g;
            skip[i + 1] = true;
            changed = true;
            i += 2;
            continue;
        }

        // Pattern 6: `Move(t, src) + ArrSetInt(arr, idx, t)` -> `ArrSetInt(arr, idx, src)`
        if i + 1 < n
            && !is_target[i + 1]
            && ops[i].op == Op::Move
            && ops[i].a >= local_count
            && ops[i + 1].op == Op::ArrSetInt
            && ops[i + 1].c == ops[i].a
            && ops[i + 1].a != ops[i].a
            && ops[i + 1].b != ops[i].a
            && fast_temp_dead_after(ops, &is_target, i + 1, ops[i].a)
        {
            let mut s = ops[i + 1];
            s.c = ops[i].b;
            ops[i] = s;
            skip[i + 1] = true;
            changed = true;
            i += 2;
            continue;
        }
        i += 1;
    }

    if !changed {
        return;
    }

    let mut old_to_new = vec![0usize; n + 1];
    let mut new_ops = Vec::with_capacity(n);
    let mut new_bc_ip = Vec::with_capacity(n);
    for idx in 0..n {
        old_to_new[idx] = new_ops.len();
        if !skip[idx] {
            new_ops.push(ops[idx]);
            new_bc_ip.push(bc_ip[idx]);
        }
    }
    old_to_new[n] = new_ops.len();
    for op in &mut new_ops {
        remap_fast_op_target(op, &old_to_new);
    }
    for slot in bc_to_fast.iter_mut() {
        if *slot != u16::MAX && (*slot as usize) < old_to_new.len() {
            if skip[*slot as usize] {
                *slot = u16::MAX;
            } else {
                *slot = old_to_new[*slot as usize] as u16;
            }
        }
    }
    *ops = new_ops;
    *bc_ip = new_bc_ip;
}

fn fast_temp_dead_after(ops: &[FastOp], is_target: &[bool], after: usize, reg: u8) -> bool {
    let mut k = after + 1;
    while k < ops.len() {
        if is_target[k] {
            return false;
        }
        let op = ops[k];
        if op.op == Op::Clear && op.a == reg {
            return true;
        }
        // Their arguments are not in the op itself.
        if matches!(
            op.op,
            Op::CallMethod | Op::CallStatic | Op::CallDynamic | Op::CallFast
        ) {
            return false;
        }
        if matches!(
            op.op,
            Op::ArrGetInt
                | Op::Arr2DGetInt
                | Op::LoadInt
                | Op::LoadF64
                | Op::LoadBool
                | Op::LoadNull
                | Op::LoadConstRef
                | Op::NewArray
        ) && op.a == reg
        {
            // Check if op reads `reg` before overwriting it.
            let reads_self = match op.op {
                Op::ArrGetInt => op.b == reg || op.c == reg,
                Op::Arr2DGetInt => op.b == reg || op.c == reg || (op.imm & 0xff) as u8 == reg,
                _ => false,
            };
            return !reads_self;
        }
        if crate::fast_tier::list_loop::fast_op_reads_reg_pub(op, reg) {
            return false;
        }
        if matches!(op.op, Op::Move | Op::Assign | Op::AssignTake) && op.a == reg {
            return op.b != reg;
        }
        if matches!(
            op.op,
            Op::AddNum
                | Op::SubNum
                | Op::MulNum
                | Op::AddImm
                | Op::SubImm
                | Op::ShlImm
                | Op::ShrImm
        ) && op.a == reg
        {
            return true;
        }
        if crate::fast_tier::scalar_loop::fast_op_branch_target(op).is_some()
            || matches!(op.op, Op::ReturnNull | Op::ReturnReg | Op::RetIntImm)
        {
            return matches!(op.op, Op::ReturnNull | Op::RetIntImm);
        }
        k += 1;
    }
    true
}

fn match_arr_add_loop(
    ops: &[FastOp],
    is_target: &[bool],
    start: usize,
    local_count: u8,
) -> Option<(u8, u8, u8, usize, i32)> {
    let n = ops.len();
    let (y_reg, x_reg, j_reg, mut p) = if ops[start].op == Op::ArrAddFromArr {
        (ops[start].a, ops[start].b, ops[start].c, start + 1)
    } else {
        // Optional `Move(t_idx, j)`
        let mut q = start;
        let (idx_alias, orig_j) = if q < n && ops[q].op == Op::Move && ops[q].a >= local_count {
            let pair = (ops[q].a, ops[q].b);
            q += 1;
            if q >= n || is_target[q] {
                return None;
            }
            (Some(pair.0), Some(pair.1))
        } else {
            (None, None)
        };
        if q + 1 >= n || ops[q].op != Op::ArrGetInt || ops[q].imm != 0 || ops[q].a < local_count {
            return None;
        }
        let t_val = ops[q].a;
        let x_reg = ops[q].b;
        let get_idx = ops[q].c;
        let j_reg = if Some(get_idx) == idx_alias {
            orig_j?
        } else if idx_alias.is_none() {
            get_idx
        } else {
            return None;
        };
        q += 1;
        if is_target[q]
            || ops[q].op != Op::ArrAddAssignInt
            || ops[q].b != j_reg
            || ops[q].c != t_val
        {
            return None;
        }
        (ops[q].a, x_reg, j_reg, q + 1)
    };

    // Skip any `Clear(temp)` ops before the latch.
    while p < n && !is_target[p] && ops[p].op == Op::Clear && ops[p].a >= local_count {
        p += 1;
    }
    if p < n
        && !is_target[p]
        && ops[p].op == Op::DecLoopGeImm
        && ops[p].a == j_reg
        && ((ops[p].b as usize) | ((ops[p].c as usize) << 8)) == start
    {
        Some((y_reg, x_reg, j_reg, p, ops[p].imm))
    } else {
        None
    }
}

fn match_arr_unset_step_loop(
    ops: &[FastOp],
    is_target: &[bool],
    start: usize,
    local_count: u8,
) -> Option<(u8, u8, u8, usize, i32)> {
    let n = ops.len();
    if ops[start].op != Op::ArrUnsetInt {
        return None;
    }
    let arr_reg = ops[start].a;
    let k_reg = ops[start].b;
    let mut p = start + 1;
    while p < n && !is_target[p] && ops[p].op == Op::Clear && ops[p].a >= local_count {
        p += 1;
    }
    if p >= n || is_target[p] || ops[p].op != Op::AddAssign || ops[p].a != k_reg {
        return None;
    }
    let step_reg = ops[p].b;
    p += 1;
    while p < n && !is_target[p] && ops[p].op == Op::Clear && ops[p].a >= local_count {
        p += 1;
    }
    if p < n
        && !is_target[p]
        && ops[p].op == Op::BranchLeImm
        && ops[p].a == k_reg
        && (ops[p].c & 0x80) != 0
        && ((ops[p].b as usize) | (((ops[p].c & 0x7f) as usize) << 8)) == start
    {
        Some((arr_reg, k_reg, step_reg, p, ops[p].imm))
    } else {
        None
    }
}

fn match_arr_set_step_loop(
    ops: &[FastOp],
    is_target: &[bool],
    start: usize,
    local_count: u8,
) -> Option<(u8, u8, u8, usize, i32)> {
    let n = ops.len();
    let mut p = start;
    // Optional `LoadInt(t, small_i8)` right before `ArrSetInt(arr, k, t)`
    let const_pair = if p + 1 < n
        && !is_target[p + 1]
        && ops[p].op == Op::LoadInt
        && ops[p].a >= local_count
        && (-128..=127).contains(&ops[p].imm)
    {
        let pair = (ops[p].a, ops[p].imm as i8);
        p += 1;
        Some(pair)
    } else {
        None
    };

    if p >= n || ops[p].op != Op::ArrSetInt {
        return None;
    }
    let arr_reg = ops[p].a;
    let k_reg = ops[p].b;
    let val_reg = ops[p].c;
    let (is_const, payload_u8) = match const_pair {
        Some((t_reg, c_val)) if t_reg == val_reg => (true, c_val as u8),
        None => (false, val_reg),
        _ => return None,
    };
    p += 1;
    while p < n && !is_target[p] && ops[p].op == Op::Clear && ops[p].a >= local_count {
        p += 1;
    }
    if p >= n || is_target[p] || ops[p].op != Op::AddAssign || ops[p].a != k_reg {
        return None;
    }
    let step_reg = ops[p].b;
    p += 1;
    while p < n && !is_target[p] && ops[p].op == Op::Clear && ops[p].a >= local_count {
        p += 1;
    }
    if p < n
        && !is_target[p]
        && ops[p].op == Op::BranchLeImm
        && ops[p].a == k_reg
        && (ops[p].c & 0x80) != 0
        && ((ops[p].b as usize) | (((ops[p].c & 0x7f) as usize) << 8)) == start
        && ops[p].imm >= 0
        && ops[p].imm <= 0x003f_ffff
    {
        let packed =
            ops[p].imm | if is_const { 1 << 23 } else { 0 } | (i32::from(payload_u8) << 24);
        Some((arr_reg, k_reg, step_reg, p, packed))
    } else {
        None
    }
}

fn match_arr_2d_mul_add_loop(
    ops: &[FastOp],
    is_target: &[bool],
    start: usize,
    local_count: u8,
) -> Option<(u8, u8, u8, usize, i32)> {
    let n = ops.len();
    let mut alias = [0u8; 256];
    for (idx, slot) in alias.iter_mut().enumerate() {
        *slot = idx as u8;
    }
    let mut p = start;
    // Allow optional `Move(temp, reg)` index copies before each `Arr2DGetInt`.
    while p < n && (p == start || !is_target[p]) && ops[p].op == Op::Move && ops[p].a >= local_count
    {
        alias[ops[p].a as usize] = alias[ops[p].b as usize];
        p += 1;
    }
    if p >= n
        || (p > start && is_target[p])
        || ops[p].op != Op::Arr2DGetInt
        || (ops[p].imm >> 8) != 0
    {
        return None;
    }
    let g1 = ops[p];
    if g1.a < local_count {
        return None;
    }
    p += 1;
    while p < n && !is_target[p] && ops[p].op == Op::Move && ops[p].a >= local_count {
        alias[ops[p].a as usize] = alias[ops[p].b as usize];
        p += 1;
    }
    if p >= n || is_target[p] || ops[p].op != Op::Arr2DGetInt || (ops[p].imm >> 8) != 0 {
        return None;
    }
    let g2 = ops[p];
    if g2.a < local_count {
        return None;
    }
    p += 1;
    if p >= n || is_target[p] {
        return None;
    }
    let acc_reg = if ops[p].op == Op::MulAddAssign
        && ((ops[p].b == g1.a && ops[p].c == g2.a) || (ops[p].b == g2.a && ops[p].c == g1.a))
    {
        let acc = ops[p].a;
        p += 1;
        acc
    } else if p + 1 < n
        && !is_target[p + 1]
        && matches!(ops[p].op, Op::MulNum | Op::MulF64)
        && ops[p].a >= local_count
        && ((ops[p].b == g1.a && ops[p].c == g2.a) || (ops[p].b == g2.a && ops[p].c == g1.a))
    {
        let mul_dst = ops[p].a;
        let add = ops[p + 1];
        let acc = match add.op {
            Op::AddAssign if add.b == mul_dst => add.a,
            Op::AddNum | Op::AddF64
                if (add.b == add.a && add.c == mul_dst) || (add.c == add.a && add.b == mul_dst) =>
            {
                add.a
            }
            _ => return None,
        };
        p += 2;
        acc
    } else {
        return None;
    };
    while p < n && !is_target[p] && ops[p].op == Op::Clear && ops[p].a >= local_count {
        p += 1;
    }
    if p >= n || is_target[p] || ops[p].op != Op::IncLoopLtReg || (ops[p].imm as usize) != start {
        return None;
    }
    let k_reg = ops[p].a;
    let cols_reg = ops[p].b;
    let m1 = alias[g1.b as usize];
    let i_reg = alias[g1.c as usize];
    let k1 = alias[(g1.imm & 0xff) as usize];
    let m2 = alias[g2.b as usize];
    let k2 = alias[g2.c as usize];
    let j_reg = alias[(g2.imm & 0xff) as usize];
    if k1 != k_reg || k2 != k_reg {
        return None;
    }
    let packed =
        i32::from(m1) | (i32::from(m2) << 8) | (i32::from(i_reg) << 16) | (i32::from(j_reg) << 24);
    Some((acc_reg, k_reg, cols_reg, p, packed))
}

fn extract_list_loops(
    ops: &mut Vec<FastOp>,
    bc_ip: &mut Vec<u32>,
    bc_to_fast: &mut [u16],
    local_count: u8,
) -> Vec<crate::fast_tier::list_loop::ListLoop> {
    use crate::fast_tier::list_loop::try_compile_list_loop;
    use crate::fast_tier::scalar_loop::fast_op_branch_target;

    // Collect all backward-branch spans, sorted largest-span-first so outer
    // single-array loops (`heapsort_r`'s `while (1)`, `sieve`'s `for ($i...)`)
    // hoist the array borrow across their inner loops!
    let mut raw_spans: Vec<(usize, usize)> = Vec::new();
    for (end, &op) in ops.iter().enumerate() {
        let Some(start) = fast_op_branch_target(op) else {
            continue;
        };
        if start <= end && end - start <= 128 {
            raw_spans.push((start, end));
        }
    }
    raw_spans.sort_by_key(|&(s, e)| std::cmp::Reverse(e - s));

    let mut candidates: Vec<(usize, usize)> = Vec::new();
    for (start, end) in raw_spans {
        if candidates.iter().any(|&(s, e)| !(end < s || start > e)) {
            continue;
        }
        if try_compile_list_loop(ops, start, end, start, local_count).is_some() {
            candidates.push((start, end));
        }
    }
    if candidates.is_empty() || ops.len() + candidates.len() >= 16_383 {
        return Vec::new();
    }
    candidates.sort_by_key(|&(s, _)| s);

    let old_len = ops.len();
    let mut old_to_new = vec![0usize; old_len + 1];
    let mut new_ops = Vec::with_capacity(old_len + candidates.len());
    let mut new_bc_ip = Vec::with_capacity(old_len + candidates.len());
    let mut new_spans: Vec<(usize, usize)> = Vec::with_capacity(candidates.len());

    let mut cand_i = 0usize;
    for old_i in 0..old_len {
        if cand_i < candidates.len() && candidates[cand_i].0 == old_i {
            let header_pos = new_ops.len();
            old_to_new[old_i] = header_pos;
            new_ops.push(FastOp::new(Op::EnterListLoop, 0, 0, 0, cand_i as i32));
            new_bc_ip.push(bc_ip[old_i]);
            new_spans.push((header_pos, 0));
            cand_i += 1;
        } else {
            old_to_new[old_i] = new_ops.len();
        }
        let pushed_pos = new_ops.len();
        new_ops.push(ops[old_i]);
        new_bc_ip.push(bc_ip[old_i]);
        if cand_i > 0 && candidates[cand_i - 1].1 == old_i {
            new_spans[cand_i - 1].1 = pushed_pos;
        }
    }
    old_to_new[old_len] = new_ops.len();

    for op in &mut new_ops {
        remap_fast_op_target(op, &old_to_new);
    }
    for slot in bc_to_fast.iter_mut() {
        if *slot != u16::MAX && (*slot as usize) < old_to_new.len() {
            *slot = old_to_new[*slot as usize] as u16;
        }
    }

    let mut loops = Vec::with_capacity(new_spans.len());
    for &(header_pos, end_pos) in &new_spans {
        let Some(compiled) =
            try_compile_list_loop(&new_ops, header_pos + 1, end_pos, header_pos, local_count)
        else {
            return Vec::new();
        };
        loops.push(compiled);
    }

    *ops = new_ops;
    *bc_ip = new_bc_ip;
    loops
}

fn extract_scalar_loops(
    ops: &mut Vec<FastOp>,
    bc_ip: &mut Vec<u32>,
    bc_to_fast: &mut [u16],
    local_count: u8,
    f64_consts: &[f64],
    float_hints: &[bool],
) -> Vec<crate::fast_tier::scalar_loop::ScalarLoop> {
    use crate::fast_tier::scalar_loop::{fast_op_branch_target, try_compile_scalar_loop};

    // 1. Find disjoint innermost candidate loops `(start, end)` that compile cleanly.
    let mut candidates: Vec<(usize, usize)> = Vec::new();
    for (end, &op) in ops.iter().enumerate() {
        let Some(start) = fast_op_branch_target(op) else {
            continue;
        };
        if start > end {
            continue;
        }
        // Only disjoint innermost loops (skip if overlaps an existing candidate).
        if candidates.iter().any(|&(s, e)| !(end < s || start > e)) {
            continue;
        }
        if try_compile_scalar_loop(
            ops,
            start,
            start,
            end,
            start,
            local_count,
            f64_consts,
            float_hints,
        )
        .is_some()
        {
            candidates.push((start, end));
        }
    }
    if candidates.is_empty() || ops.len() + candidates.len() >= 32_767 {
        return Vec::new();
    }
    candidates.sort_by_key(|&(s, _)| s);

    // 2. Insert `Op::EnterScalarLoop(id)` before each `start`, keeping a complete
    //    `old_to_new` map to patch every jump target and `bc_to_fast` cleanly.
    let old_len = ops.len();
    let mut old_to_new = vec![0usize; old_len + 1];
    let mut new_ops = Vec::with_capacity(old_len + candidates.len());
    let mut new_bc_ip = Vec::with_capacity(old_len + candidates.len());
    let mut new_spans: Vec<(usize, usize)> = Vec::with_capacity(candidates.len());

    let mut cand_i = 0usize;
    for old_i in 0..old_len {
        if cand_i < candidates.len() && candidates[cand_i].0 == old_i {
            let header_pos = new_ops.len();
            old_to_new[old_i] = header_pos;
            new_ops.push(FastOp::new(Op::EnterScalarLoop, 0, 0, 0, cand_i as i32));
            new_bc_ip.push(bc_ip[old_i]);
            new_spans.push((header_pos, 0));
            cand_i += 1;
        } else {
            old_to_new[old_i] = new_ops.len();
        }
        let pushed_pos = new_ops.len();
        new_ops.push(ops[old_i]);
        new_bc_ip.push(bc_ip[old_i]);
        if cand_i > 0 && candidates[cand_i - 1].1 == old_i {
            new_spans[cand_i - 1].1 = pushed_pos;
        }
    }
    old_to_new[old_len] = new_ops.len();

    // 3. Remap every jump target in `new_ops` and every entry in `bc_to_fast`.
    for op in &mut new_ops {
        remap_fast_op_target(op, &old_to_new);
    }
    for slot in bc_to_fast.iter_mut() {
        if *slot != u16::MAX && (*slot as usize) < old_to_new.len() {
            *slot = old_to_new[*slot as usize] as u16;
        }
    }

    // 4. Compile each `ScalarLoop` directly from the FINAL `new_ops` slice!
    let mut loops = Vec::with_capacity(new_spans.len());
    for &(header_pos, end_pos) in &new_spans {
        let Some(compiled) = try_compile_scalar_loop(
            &new_ops,
            header_pos,
            header_pos + 1,
            end_pos,
            header_pos,
            local_count,
            f64_consts,
            float_hints,
        ) else {
            return Vec::new();
        };
        loops.push(compiled);
    }

    *ops = new_ops;
    *bc_ip = new_bc_ip;
    loops
}

pub(super) fn remap_fast_op_target(op: &mut FastOp, old_to_new: &[usize]) {
    if let Some(target) = crate::fast_tier::scalar_loop::fast_op_branch_target(*op)
        && let Some(&mapped) = old_to_new.get(target)
    {
        set_fast_op_target(op, mapped);
    }
}

/// Makes `op`, a jump or a branch, go to the op at `target`.
pub(super) fn set_fast_op_target(op: &mut FastOp, target: usize) {
    match op.op {
        Op::Jump
        | Op::JumpIf
        | Op::JumpIfNot
        | Op::JumpIfNull
        | Op::JumpIfNotNull
        | Op::BranchCmp
        | Op::IncLoopLtReg
        | Op::IncLoopLeReg
        | Op::DecLoopGeReg
        | Op::DecLoopGtReg
        | Op::IterNext
        | Op::IterNextKeyed => op.imm = target as i32,
        Op::IncLoopLtImm | Op::IncLoopLeImm | Op::DecLoopGeImm | Op::DecLoopGtImm => {
            op.b = (target & 0xff) as u8;
            op.c = ((target >> 8) & 0xff) as u8;
        }
        Op::BranchLtImm
        | Op::BranchLeImm
        | Op::BranchGtImm
        | Op::BranchGeImm
        | Op::BranchEqImm
        | Op::BranchNeImm
        | Op::BranchIdentImm
        | Op::BranchNotIdentImm => {
            op.b = (target & 0xff) as u8;
            op.c = (((target >> 8) & 0x7f) as u8) | (op.c & 0x80);
        }
        _ => {}
    }
}

/// Propagate float-type hints across three linear passes so float arithmetic
/// (`mandel`, `mandel2`, `heapsort`) uses float-first `AddF64`/`SubF64`/`MulF64`.
///
/// Named locals (`r < locals`) are tracked monotonically across passes, while
/// temporary registers (`r >= locals`) are tracked flow-sensitively per
/// instruction so reusing a temp register across float and integer statements
/// never taints integer locals like `$color`, `$x`, `$y`.
/// Soundness never depends on this hint: every float-first op still handles
/// ints and mixed operands via its out-of-line slow helper!
fn infer_float_hints(function: &Function, unit: &CompiledUnit) -> (Vec<bool>, Vec<bool>) {
    let regs = function.registers as usize;
    let locals = function.locals.len();
    let mut local_float = vec![false; regs];
    let mut inst_float = vec![false; function.instructions.len()];
    for _ in 0..3 {
        let mut cur_float = local_float.clone();
        let mut changed = false;
        for (idx, &inst) in function.instructions.iter().enumerate() {
            let set_reg =
                |cur: &mut [bool], loc: &mut [bool], dst: Reg, val: bool, changed: &mut bool| {
                    let d = dst.index();
                    if d < locals {
                        if val && !loc[d] {
                            loc[d] = true;
                            *changed = true;
                        }
                        cur[d] = loc[d];
                    } else if d < cur.len() {
                        cur[d] = val;
                    }
                };
            match inst {
                I::LoadConst { dst, constant }
                | I::AssignConst {
                    local: dst,
                    constant,
                } => {
                    let is_f = matches!(
                        unit.constants.get(constant.index()),
                        Some(Constant::Float(_))
                    );
                    set_reg(&mut cur_float, &mut local_float, dst, is_f, &mut changed);
                }
                I::LoadInt { dst, .. }
                | I::LoadBool { dst, .. }
                | I::LoadNull { dst }
                | I::NewArray { dst, .. }
                | I::Clear { reg: dst } => {
                    set_reg(&mut cur_float, &mut local_float, dst, false, &mut changed);
                }
                I::ClearSet { registers } => {
                    for dst in registers.iter() {
                        set_reg(&mut cur_float, &mut local_float, dst, false, &mut changed);
                    }
                }
                I::Cast { to, dst, .. } => {
                    set_reg(
                        &mut cur_float,
                        &mut local_float,
                        dst,
                        to == CastKind::Float,
                        &mut changed,
                    );
                }
                I::Move { dst, src }
                | I::Assign { local: dst, src }
                | I::AssignTake { local: dst, src }
                | I::Unary {
                    op: UnaryOp::Negate,
                    dst,
                    src,
                } => {
                    let f = cur_float.get(src.index()).copied().unwrap_or(false);
                    set_reg(&mut cur_float, &mut local_float, dst, f, &mut changed);
                }
                I::Binary { op, dst, lhs, rhs } => {
                    let lf = cur_float.get(lhs.index()).copied().unwrap_or(false);
                    let rf = cur_float.get(rhs.index()).copied().unwrap_or(false);
                    let flt = op == BinaryOp::Divide
                        || (matches!(op, BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply)
                            && (lf || rf));
                    inst_float[idx] = flt;
                    set_reg(&mut cur_float, &mut local_float, dst, flt, &mut changed);
                }
                I::BinaryInt { op, dst, lhs, .. } => {
                    let lf = cur_float.get(lhs.index()).copied().unwrap_or(false);
                    let flt = op == BinaryOp::Divide
                        || (matches!(op, BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply)
                            && lf);
                    inst_float[idx] = flt;
                    set_reg(&mut cur_float, &mut local_float, dst, flt, &mut changed);
                }
                I::AssignOp { op, local, src } | I::AssignOpTake { op, local, src } => {
                    let lf = cur_float.get(local.index()).copied().unwrap_or(false);
                    let sf = cur_float.get(src.index()).copied().unwrap_or(false);
                    if matches!(op, BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply)
                        && (lf || sf)
                    {
                        set_reg(&mut cur_float, &mut local_float, local, true, &mut changed);
                    }
                }
                I::IncDecLocal { dst, local, .. } => {
                    let lf = cur_float.get(local.index()).copied().unwrap_or(false);
                    set_reg(&mut cur_float, &mut local_float, dst, lf, &mut changed);
                }
                I::FetchIndex { dst, .. }
                | I::Fetch { dst, .. }
                | I::IncDecPath { dst, .. }
                | I::FetchNamedClassConstant { dst, .. }
                | I::CallDirect { dst, .. }
                | I::CallNativeDirect { dst, .. }
                | I::CallMethod { dst, .. }
                | I::Call { dst, .. }
                | I::BuiltinUnary { dst, .. } => {
                    set_reg(&mut cur_float, &mut local_float, dst, false, &mut changed);
                }
                _ => {}
            }
        }
        if !changed {
            break;
        }
    }
    (local_float, inst_float)
}

#[derive(Clone, Copy)]
enum JumpPatch {
    Imm,
    Bc16,
    Bc15When(bool),
}

fn try_lower_producer(
    inst: I,
    expected_dst: Reg,
    target_local: Reg,
    function: &Function,
    unit: &CompiledUnit,
    inst_is_float: bool,
    f64_consts: &mut Vec<f64>,
) -> Option<FastOp> {
    let dst_u8 = target_local.0 as u8;
    match inst {
        I::LoadInt { dst, value } if dst == expected_dst => {
            Some(FastOp::new(Op::LoadInt, dst_u8, 0, 0, value))
        }
        I::LoadBool { dst, value } if dst == expected_dst => {
            Some(FastOp::new(Op::LoadBool, dst_u8, u8::from(value), 0, 0))
        }
        I::LoadNull { dst } if dst == expected_dst => {
            Some(FastOp::new(Op::LoadNull, dst_u8, 0, 0, 0))
        }
        I::LoadConst { dst, constant } if dst == expected_dst => {
            Some(lower_load_const(dst_u8, constant.0, unit, f64_consts))
        }
        I::Move { dst, src } if dst == expected_dst => {
            Some(FastOp::new(Op::Assign, dst_u8, src.0 as u8, 0, 0))
        }
        I::Binary { op, dst, lhs, rhs } if dst == expected_dst => {
            lower_binary(op, dst_u8, lhs.0 as u8, rhs.0 as u8, inst_is_float)
        }
        I::BinaryInt { op, dst, lhs, rhs } if dst == expected_dst => {
            lower_binary_int(op, dst_u8, lhs.0 as u8, rhs, inst_is_float)
        }
        I::Unary {
            op: UnaryOp::Negate,
            dst,
            src,
        } if dst == expected_dst => Some(FastOp::new(Op::NegNum, dst_u8, src.0 as u8, 0, 0)),
        I::Cast { to, dst, src } if dst == expected_dst => match to {
            CastKind::Int => Some(FastOp::new(Op::CastInt, dst_u8, src.0 as u8, 0, 0)),
            CastKind::Float => Some(FastOp::new(Op::CastFloat, dst_u8, src.0 as u8, 0, 0)),
            CastKind::Bool => Some(FastOp::new(Op::CastBool, dst_u8, src.0 as u8, 0, 0)),
            _ => None,
        },
        I::FetchIndex {
            dst,
            base,
            index,
            mode,
            ..
        } if dst == expected_dst => {
            let quiet = matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty);
            Some(FastOp::new(
                Op::ArrGetInt,
                dst_u8,
                base.0 as u8,
                index.0 as u8,
                i32::from(quiet),
            ))
        }
        I::Fetch { dst, path, mode } if dst == expected_dst => {
            lower_fetch_2d(function, dst_u8, path, mode)
        }
        _ => None,
    }
}

fn lower_load_const(
    dst: u8,
    const_id: u32,
    unit: &CompiledUnit,
    f64_consts: &mut Vec<f64>,
) -> FastOp {
    match unit.constants.get(const_id as usize) {
        Some(Constant::Null) => FastOp::new(Op::LoadNull, dst, 0, 0, 0),
        Some(Constant::Bool(b)) => FastOp::new(Op::LoadBool, dst, u8::from(*b), 0, 0),
        Some(Constant::Int(v)) => {
            if let Ok(i) = i32::try_from(*v) {
                FastOp::new(Op::LoadInt, dst, 0, 0, i)
            } else {
                FastOp::new(Op::LoadConstRef, dst, 0, 0, const_id as i32)
            }
        }
        Some(Constant::Float(f)) => {
            let bits = f.to_bits();
            let idx = if let Some(pos) = f64_consts.iter().position(|x| x.to_bits() == bits) {
                pos
            } else {
                let pos = f64_consts.len();
                f64_consts.push(*f);
                pos
            };
            FastOp::new(Op::LoadF64, dst, 0, 0, idx as i32)
        }
        Some(Constant::Array(arr)) if arr.is_empty() => FastOp::new(Op::NewArray, dst, 0, 0, 0),
        Some(_) => FastOp::new(Op::LoadConstRef, dst, 0, 0, const_id as i32),
        None => FastOp::new(Op::Deopt, 0, 0, 0, 0),
    }
}

/// The two bits for `mode` in the ops that step a value up or down.
fn step_code(mode: IncDec) -> u8 {
    match mode {
        IncDec::PreIncrement => 0,
        IncDec::PostIncrement => 1,
        IncDec::PreDecrement => 2,
        IncDec::PostDecrement => 3,
    }
}

/// `f($a[$i])` and `f($this->x)`, of a function that takes no references: a
/// read into `dst`.
fn lower_sent_path(function: &Function, dst: u8, path: phera_bytecode::PathId) -> Option<FastOp> {
    let def = function.paths.get(path.index())?;
    let property =
        |object, is_this| FastOp::new(Op::FetchProp, dst, object, is_this, path.0 as i32);
    match (def.base, def.steps.as_slice()) {
        (PathBase::Register(array), [Step::Index(index)]) => {
            let (array, index) = (array.0 as u8, index.0 as u8);
            Some(FastOp::new(Op::ArrGetInt, dst, array, index, 0))
        }
        (PathBase::Register(object), [Step::Property(_)]) => Some(property(object.0 as u8, 0)),
        (PathBase::This { .. }, [Step::Property(_)]) => Some(property(0, 1)),
        _ => lower_fetch_2d(function, dst, path, FetchMode::Read),
    }
}

fn lower_fetch_2d(
    function: &Function,
    dst: u8,
    path: phera_bytecode::PathId,
    mode: FetchMode,
) -> Option<FastOp> {
    if mode == FetchMode::Destructure {
        return None;
    }
    let def = function.paths.get(path.index())?;
    let PathBase::Register(base) = def.base else {
        return None;
    };
    let quiet = matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty);
    match def.steps.as_slice() {
        [Step::Index(i1), Step::Index(i2)] => {
            let imm = i32::from(i2.0 as u8) | (i32::from(quiet) << 8);
            Some(FastOp::new(
                Op::Arr2DGetInt,
                dst,
                base.0 as u8,
                i1.0 as u8,
                imm,
            ))
        }
        [Step::Index(idx), Step::Property(_)] if path.index() < (1 << 24) => {
            let imm = (path.0 as i32) | (i32::from(quiet) << 24);
            Some(FastOp::new(
                Op::ArrPropGet,
                dst,
                base.0 as u8,
                idx.0 as u8,
                imm,
            ))
        }
        _ => None,
    }
}

fn lower_binary(op: BinaryOp, dst: u8, lhs: u8, rhs: u8, float_hint: bool) -> Option<FastOp> {
    let fast_op = match op {
        BinaryOp::Add => {
            if float_hint {
                Op::AddF64
            } else {
                Op::AddNum
            }
        }
        BinaryOp::Subtract => {
            if float_hint {
                Op::SubF64
            } else {
                Op::SubNum
            }
        }
        BinaryOp::Multiply => {
            if float_hint {
                Op::MulF64
            } else {
                Op::MulNum
            }
        }
        BinaryOp::Divide => {
            if float_hint {
                Op::DivF64
            } else {
                Op::DivNum
            }
        }
        BinaryOp::Modulo => Op::ModInt,
        BinaryOp::BitwiseAnd => Op::BitAnd,
        BinaryOp::BitwiseOr => Op::BitOr,
        BinaryOp::BitwiseXor => Op::BitXor,
        BinaryOp::ShiftLeft => Op::Shl,
        BinaryOp::ShiftRight => Op::Shr,
        _ => {
            let cmp = cmp_code(op)?;
            return Some(FastOp::new(Op::CmpNum, dst, lhs, rhs, i32::from(cmp)));
        }
    };
    Some(FastOp::new(fast_op, dst, lhs, rhs, 0))
}

fn lower_binary_int(op: BinaryOp, dst: u8, lhs: u8, rhs: i32, float_hint: bool) -> Option<FastOp> {
    let fast_op = match op {
        BinaryOp::Add => {
            if float_hint {
                Op::AddF64Imm
            } else {
                Op::AddImm
            }
        }
        BinaryOp::Subtract => {
            if float_hint {
                Op::SubF64Imm
            } else {
                Op::SubImm
            }
        }
        BinaryOp::Multiply => {
            if float_hint {
                Op::MulF64Imm
            } else {
                Op::MulImm
            }
        }
        BinaryOp::Modulo => Op::ModImm,
        BinaryOp::BitwiseAnd => Op::BitAndImm,
        BinaryOp::BitwiseOr => Op::BitOrImm,
        BinaryOp::BitwiseXor => Op::BitXorImm,
        BinaryOp::ShiftLeft => Op::ShlImm,
        BinaryOp::ShiftRight => Op::ShrImm,
        _ => return None,
    };
    Some(FastOp::new(fast_op, dst, lhs, 0, rhs))
}

fn cmp_code(op: BinaryOp) -> Option<u8> {
    match op {
        BinaryOp::Equal => Some(CMP_EQ),
        BinaryOp::NotEqual => Some(CMP_NE),
        BinaryOp::Identical => Some(CMP_IDENT),
        BinaryOp::NotIdentical => Some(CMP_NOT_IDENT),
        BinaryOp::Less => Some(CMP_LT),
        BinaryOp::LessEqual => Some(CMP_LE),
        BinaryOp::Greater => Some(CMP_GT),
        BinaryOp::GreaterEqual => Some(CMP_GE),
        _ => None,
    }
}

fn branch_imm_op(op: BinaryOp) -> Option<Op> {
    match op {
        BinaryOp::Less => Some(Op::BranchLtImm),
        BinaryOp::LessEqual => Some(Op::BranchLeImm),
        BinaryOp::Greater => Some(Op::BranchGtImm),
        BinaryOp::GreaterEqual => Some(Op::BranchGeImm),
        BinaryOp::Equal => Some(Op::BranchEqImm),
        BinaryOp::NotEqual => Some(Op::BranchNeImm),
        BinaryOp::Identical => Some(Op::BranchIdentImm),
        BinaryOp::NotIdentical => Some(Op::BranchNotIdentImm),
        _ => None,
    }
}

/// Where `inst` may go on, other than at the next instruction.
pub(crate) fn jump_target(inst: I) -> Option<Target> {
    match inst {
        I::Jump { target }
        | I::IncLocalJump { target, .. }
        | I::JumpIf { target, .. }
        | I::JumpIfNot { target, .. }
        | I::JumpIfNull { target, .. }
        | I::JumpIfNotNull { target, .. }
        | I::BinaryBranch { target, .. }
        | I::BinaryBranchIf { target, .. }
        | I::BinaryIntBranch { target, .. }
        | I::BinaryIntBranchIf { target, .. }
        | I::InstanceOfBranch { target, .. }
        | I::InstanceOfBranchIf { target, .. }
        | I::FinallyCall { target, .. } => Some(target),
        I::IterStart { end, .. }
        | I::IterStartReference { end, .. }
        | I::IterNext { end, .. }
        | I::IterNextKeyed { end, .. } => Some(end),
        I::ReceiveDefault { passed, .. } => Some(passed),
        I::GuardBuiltin { call, .. } => Some(call),
        _ => None,
    }
}

fn temp_dead_after(
    instructions: &[I],
    _is_target: &[bool],
    after_idx: usize,
    reg: Reg,
    function: &Function,
) -> bool {
    temp_dead_from(instructions, after_idx + 1, reg, function)
}

/// Exact forward CFG liveness: `reg` is dead at `start` iff no reachable path
/// from there reads `reg` before overwriting it.
fn temp_dead_from(instructions: &[I], start: usize, reg: Reg, function: &Function) -> bool {
    let len = instructions.len();
    if start >= len {
        return true;
    }
    let mut visited = vec![false; len];
    let mut stack = Vec::with_capacity(16);
    stack.push(start);
    while let Some(mut k) = stack.pop() {
        while k < len {
            if visited[k] {
                break;
            }
            visited[k] = true;
            let inst = instructions[k];
            if inst_reads_reg(function, inst, reg) {
                return false;
            }
            if inst_overwrites_reg(inst, reg) {
                break;
            }
            if matches!(
                inst,
                I::Return { .. }
                    | I::ReturnNull
                    | I::Throw { .. }
                    | I::Exit { .. }
                    | I::FinallyReturn { .. }
            ) {
                break;
            }
            if let I::Jump { target } = inst {
                k = target.index();
                continue;
            }
            if let Some(target) = jump_target(inst)
                && target.index() < len
            {
                stack.push(target.index());
            }
            k += 1;
        }
    }
    true
}

fn inst_reads_reg(function: &Function, inst: I, reg: Reg) -> bool {
    let mut found = false;
    let mut check = |r: Reg| {
        if r == reg {
            found = true;
        }
    };
    visit_reads(function, inst, &mut check);
    found
}

#[inline(always)]
pub(crate) fn inst_overwrites_reg(inst: I, reg: Reg) -> bool {
    match inst {
        I::LoadInt { dst, .. }
        | I::LoadBool { dst, .. }
        | I::LoadNull { dst }
        | I::LoadConst { dst, .. }
        | I::AssignConst { local: dst, .. }
        | I::NewArray { dst, .. }
        | I::Move { dst, .. }
        | I::Assign { local: dst, .. }
        | I::AssignTake { local: dst, .. }
        | I::Clear { reg: dst }
        | I::Binary { dst, .. }
        | I::BinaryInt { dst, .. }
        | I::Unary { dst, .. }
        | I::Cast { dst, .. }
        | I::BuiltinUnary { dst, .. }
        | I::IncDecLocal { dst, .. }
        | I::FetchIndex { dst, .. }
        | I::Fetch { dst, .. }
        | I::FetchProp { dst, .. }
        | I::IncDecProp { dst, .. }
        | I::IncDecPath { dst, .. }
        | I::FetchNamedClassConstant { dst, .. }
        | I::FetchThis { dst }
        | I::CallDirect { dst, .. }
        | I::CallNativeDirect { dst, .. }
        | I::CallMethod { dst, .. }
        | I::Call { dst, .. } => dst == reg,
        I::ClearSet { registers } => registers.contains(reg),
        _ => false,
    }
}

fn count_reads(function: &Function, inst: I, reads: &mut [u32]) {
    visit_reads(function, inst, &mut |r: Reg| {
        if let Some(slot) = reads.get_mut(r.index()) {
            *slot += 1;
        }
    });
}

pub(crate) fn visit_reads(function: &Function, inst: I, read: &mut impl FnMut(Reg)) {
    match inst {
        I::Move { src, .. }
        | I::Assign { src, .. }
        | I::AssignTake { src, .. }
        | I::Unary { src, .. }
        | I::Cast { src, .. }
        | I::Return { src }
        | I::GeneratorReturn { src }
        | I::Throw { source: src }
        | I::CheckReturn { source: src }
        | I::ReturnChecked { source: src }
        | I::YieldFrom { src, .. }
        | I::SendValue { src, .. }
        | I::SendTake { src, .. }
        | I::SendUserCallback { src, .. }
        | I::Echo { src }
        | I::Exit { src }
        | I::Eval { source: src, .. }
        | I::Include { path: src, .. }
        | I::BuiltinUnary { src, .. }
        | I::NamespacedBuiltin { src, .. }
        | I::InLiteralArray { needle: src, .. }
        | I::Capture { src, .. }
        | I::InitDynamicCall { callee: src }
        | I::InitUserCallback { callback: src, .. }
        | I::InstanceOf { src, .. }
        | I::InstanceOfBranch { src, .. }
        | I::InstanceOfBranchIf { src, .. }
        | I::FetchClassConstant { class: src, .. }
        | I::IterStart { src, .. }
        | I::BindDynamicGlobal { name: src } => read(src),
        I::Clone { src, with, .. } => {
            read(src);
            if let Some(w) = with {
                read(w);
            }
        }
        I::Yield { key, value, .. } => {
            if let Some(k) = key {
                read(k);
            }
            if let Some(v) = value {
                read(v);
            }
        }
        I::SendLocal { local }
        | I::IssetLocal { local, .. }
        | I::IncDecLocal { local, .. }
        | I::IncLocalJump { local, .. }
        | I::CheckType { local, .. } => read(local),
        I::AssignOp { local, src, .. }
        | I::AssignOpTake { local, src, .. }
        | I::AppendLocal { local, src } => {
            read(local);
            read(src);
        }
        I::Binary { lhs, rhs, .. }
        | I::BinaryBranch { lhs, rhs, .. }
        | I::BinaryBranchIf { lhs, rhs, .. } => {
            read(lhs);
            read(rhs);
        }
        I::BinaryInt { lhs, .. }
        | I::BinaryIntBranch { lhs, .. }
        | I::BinaryIntBranchIf { lhs, .. } => read(lhs),
        I::JumpIf { condition, .. } | I::JumpIfNot { condition, .. } => read(condition),
        I::JumpIfNull { value, .. } | I::JumpIfNotNull { value, .. } => read(value),
        I::ArrayPush { array, src }
        | I::ArrayFill { array, src, .. }
        | I::ArrayPushReference { array, src }
        | I::ArraySpread { array, src } => {
            read(array);
            read(src);
        }
        I::ArraySet { array, key, src } | I::ArraySetReference { array, key, src } => {
            read(array);
            read(key);
            read(src);
        }
        I::ArrayKeyExists { key, array, .. } => {
            read(key);
            read(array);
        }
        I::FetchIndex { base, index, .. } => {
            read(base);
            read(index);
        }
        I::FetchProp {
            object, is_this, ..
        }
        | I::IncDecProp {
            object, is_this, ..
        } => {
            if !is_this {
                read(object);
            }
        }
        I::AssignProp {
            object,
            src,
            is_this,
            ..
        } => {
            if !is_this {
                read(object);
            }
            read(src);
        }
        I::Fetch { path, .. }
        | I::MakeReference { path, .. }
        | I::IncDecPath { path, .. }
        | I::UnsetPath { path }
        | I::IssetPath { path, .. }
        | I::SendPath { path }
        | I::IterStartReference { path, .. } => count_path_reads(function, path, read),
        I::AssignPath { path, src }
        | I::AssignPathFromLocal { path, src, .. }
        | I::AssignOpPath { path, src, .. }
        | I::BindReference { path, src } => {
            count_path_reads(function, path, read);
            read(src);
        }
        I::CallDirect { args, count, .. } | I::CallNativeDirect { args, count, .. } => {
            for offset in 0..count {
                read(Reg(args.0 + offset));
            }
        }
        I::InitMethodCall { receiver, .. } => read(receiver),
        I::CallMethod { site, .. } => {
            if let Some(site_def) = function.method_sites.get(site.index()) {
                if !site_def.this {
                    read(site_def.receiver);
                }
                for arg in &function.site_arguments[site_def.argument_range()] {
                    read(arg.register());
                }
            }
        }
        I::StaticCall { class, method, .. } => {
            read(class);
            read(method);
        }
        I::FinallyReturn { state } | I::FinallyDiscard { state } => read(state),
        _ => {}
    }
}

fn count_path_reads(function: &Function, path: phera_bytecode::PathId, read: &mut impl FnMut(Reg)) {
    let Some(def) = function.paths.get(path.index()) else {
        return;
    };
    match def.base {
        PathBase::Register(r) | PathBase::Named(r) => read(r),
        PathBase::StaticProperty { class, name, .. } => {
            read(class);
            read(name);
        }
        PathBase::This { .. }
        | PathBase::NamedStaticProperty { .. }
        | PathBase::GlobalNamed { .. }
        | PathBase::Globals => {}
    }
    for step in &def.steps {
        match *step {
            Step::Index(r) | Step::DynamicProperty(r) => read(r),
            Step::Append | Step::Property(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code_table::CodeTable;
    use crate::fast_tier::scalar_loop::SOp;

    fn lower_fn(php: &str, fn_name: &str) -> Arc<FastFunction> {
        let unit = Arc::new(phera_compiler::compile(php, "t.php").expect("compile"));
        let mut code = CodeTable::default();
        let first = code.load(&unit);
        let idx = unit
            .functions
            .iter()
            .position(|f| f.name == fn_name)
            .expect("function present");
        let f_idx = code.declared(first, idx);
        let (fast, _) = lower_function(&code, f_idx, true).expect("lowered");
        fast
    }

    /// The ops of every scalar kernel of `fast`, in order.
    fn kernel_ops(fast: &FastFunction) -> Vec<SOp> {
        fast.scalar_loops
            .iter()
            .flat_map(|sl| sl.ops.iter().map(|op| op.op))
            .collect()
    }

    #[test]
    fn specializations_fire_on_standard_loop_and_recursion_shapes() {
        let simple = lower_fn(
            "<?php function simple() { $a = 0; for ($i = 0; $i < 1000; $i++) $a++; return $a; }",
            "simple",
        );
        assert!(
            !simple.scalar_loops.is_empty(),
            "simple should extract ScalarLoop; ops={:?}",
            simple.ops
        );

        let fibo = lower_fn(
            "<?php function fibo_r($n) { return ($n < 2) ? 1 : fibo_r($n - 2) + fibo_r($n - 1); }",
            "fibo_r",
        );
        assert!(
            fibo.int_rec.is_some(),
            "fibo_r should compile IntRecFunc; ops={:?}",
            fibo.ops
        );

        // An `if` without `else` leaves a jump behind its `return`.
        let fib = lower_fn(
            "<?php function fib($n) { if ($n < 2) return $n; return fib($n - 1) + fib($n - 2); }",
            "fib",
        );
        assert!(fib.int_rec.as_ref().is_some_and(|rec| rec.is_unary()));

        let ack = lower_fn(
            "<?php function Ack($m, $n) { if ($m == 0) return $n + 1; if ($n == 0) return Ack($m - 1, 1); return Ack($m - 1, Ack($m, $n - 1)); }",
            "Ack",
        );
        assert!(
            ack.int_rec.is_some(),
            "Ack should compile IntRecFunc; ops={:?}",
            ack.ops
        );

        let mandel = lower_fn(
            "<?php function mandel_inner($x, $y) { $cr = $y - 0.5; $ci = $x; $zi = 0.0; $zr = 0.0; $i = 0; while (1) { $i++; $temp = $zr * $zi; $zr2 = $zr * $zr; $zi2 = $zi * $zi; $zr = $zr2 - $zi2 + $cr; $zi = $temp + $temp + $ci; if ($zi2 + $zr2 > 16) return $i; if ($i > 1000) return 0; } }",
            "mandel_inner",
        );
        assert!(
            !mandel.scalar_loops.is_empty(),
            "mandel_inner should extract ScalarLoop; ops={:?}",
            mandel.ops
        );

        let mandel2 = lower_fn(
            "<?php function mandel2_inner($cr, $ci) { $zr = 0.0; $zi = 0.0; for ($i = 0; $i < 50; $i++) { $zr2 = $zr * $zr; $zi2 = $zi * $zi; if ($zr2 + $zi2 > 4.0) break; $zi = 2 * $zr * $zi + $ci; $zr = $zr2 - $zi2 + $cr; } return $i; }",
            "mandel2_inner",
        );
        assert!(
            !mandel2.scalar_loops.is_empty(),
            "mandel2_inner should extract ScalarLoop; ops={:?}",
            mandel2.ops
        );

        let ary3 = lower_fn(
            "<?php function ary3($n) { $X = []; $Y = []; for ($i = 0; $i < $n; $i++) { $X[$i] = $i; $Y[$i] = 0; } for ($k = 0; $k < 10; $k++) for ($j = $n - 1; $j >= 0; $j--) $Y[$j] += $X[$j]; return $Y[0]; }",
            "ary3",
        );
        assert!(
            ary3.ops.iter().any(|o| o.op == Op::ArrAddFromArrLoop),
            "ary3 should fuse ArrAddFromArrLoop; ops={:?}",
            ary3.ops
        );

        let sieve = lower_fn(
            "<?php function sieve($n) { $flags = []; for ($i = 2; $i <= 8192; $i++) $flags[$i] = 1; $c = 0; for ($i = 2; $i <= 8192; $i++) { if (isset($flags[$i])) { for ($k = $i + $i; $k <= 8192; $k += $i) unset($flags[$k]); $c++; } } return $c; }",
            "sieve",
        );
        assert!(
            sieve.ops.iter().any(|o| o.op == Op::ArrUnsetStepLoop),
            "sieve should fuse ArrUnsetStepLoop; ops={:?}",
            sieve.ops
        );

        let zend_mandel = lower_fn(
            r#"<?php
            function mandel() {
                $w1=50; $h1=150; $recen=-.45; $imcen=0.0; $r=0.7; $s=0; $rec=0; $imc=0; $re=0; $im=0; $re2=0; $im2=0;
                $x=0; $y=0; $w2=0; $h2=0; $color=0; $s=2*$r/$w1; $w2=40; $h2=12;
                for ($y=0 ; $y<=$w1; $y=$y+1) {
                    $imc=$s*($y-$h2)+$imcen;
                    for ($x=0 ; $x<=$h1; $x=$x+1) {
                        $rec=$s*($x-$w2)+$recen;
                        $re=$rec; $im=$imc; $color=1000; $re2=$re*$re; $im2=$im*$im;
                        while(((($re2+$im2)<1000000) && $color>0)) {
                            $im=$re*$im*2+$imc;
                            $re=$re2-$im2+$rec;
                            $re2=$re*$re;
                            $im2=$im*$im;
                            $color=$color-1;
                        }
                    }
                }
            }
            "#,
            "mandel",
        );
        assert!(
            !zend_mandel.scalar_loops.is_empty(),
            "Zend mandel should extract ScalarLoop; ops={:?}",
            zend_mandel.ops
        );
        // `$re*$im*2+$imc` doubles the product; `$re2=$re*$re` squares the
        // value the op before it made.
        let mandel_sops = kernel_ops(&zend_mandel);
        assert!(
            [SOp::MulDblAddF64, SOp::SubAddSqrF64]
                .iter()
                .all(|op| mandel_sops.contains(op)),
            "Zend mandel should fuse MulDblAddF64 and SubAddSqrF64; sops={mandel_sops:?}"
        );

        let zend_mandel2 = lower_fn(
            r#"<?php
            function mandel2() {
                $b = " .:,;!/>)|&IH%*#";
                for ($y=30; printf("\n"), $C = $y*0.1 - 1.5, $y--;){
                    for ($x=0; $c = $x*0.04 - 2, $z=0, $Z=0, $x++ < 75;){
                        for ($r=$c, $i=$C, $k=0; $t = $z*$z - $Z*$Z + $r, $Z = 2*$z*$Z + $i, $z=$t, $k<5000; $k++)
                            if ($z*$z + $Z*$Z > 500000) break;
                        echo $b[$k%16];
                    }
                }
            }
            "#,
            "mandel2",
        );
        assert!(
            !zend_mandel2.scalar_loops.is_empty(),
            "Zend mandel2 should extract ScalarLoop; ops={:?}",
            zend_mandel2.ops
        );
        // `$z*$z - $Z*$Z + $r` and `$z*$z + $Z*$Z` are two-product ops.
        let mandel2_sops = kernel_ops(&zend_mandel2);
        assert!(
            [SOp::MulMulSubAddF64, SOp::MulMulAddF64]
                .iter()
                .all(|op| mandel2_sops.contains(op)),
            "Zend mandel2 should fuse MulMulSubAddF64 and MulMulAddF64; sops={mandel2_sops:?}"
        );

        let zend_sieve = lower_fn(
            r#"<?php
            function sieve($n) {
                $count = 0;
                while ($n-- > 0) {
                    $count = 0;
                    $flags = range(0, 8192);
                    for ($i=2; $i<8193; $i++) {
                        if ($flags[$i] > 0) {
                            for ($k=$i+$i; $k <= 8192; $k+=$i) {
                                $flags[$k] = 0;
                            }
                            $count++;
                        }
                    }
                }
                return $count;
            }
            "#,
            "sieve",
        );
        assert!(
            zend_sieve.ops.iter().any(|o| o.op == Op::ArrSetRegStepLoop),
            "Zend sieve should fuse ArrSetRegStepLoop; ops={:?}",
            zend_sieve.ops
        );

        let zend_mkmatrix = lower_fn(
            r#"<?php
            function mkmatrix($rows, $cols) {
                $count = 1;
                $mx = array();
                for ($i=0; $i<$rows; $i++) {
                    for ($j=0; $j<$cols; $j++) {
                        $mx[$i][$j] = $count++;
                    }
                }
                return $mx;
            }
            "#,
            "mkmatrix",
        );
        assert!(
            zend_mkmatrix.ops.iter().any(|o| o.op == Op::Arr2DSetInt),
            "Zend mkmatrix should emit Arr2DSetInt; ops={:?}",
            zend_mkmatrix.ops
        );

        let zend_ary3 = lower_fn(
            r#"<?php
            function ary3($n) {
                for ($i=0; $i<$n; $i++) {
                    $X[$i] = $i + 1;
                    $Y[$i] = 0;
                }
                $last = $n - 1;
                for ($k=0; $k<1000; $k++) {
                    for ($i=$last; $i>=0; $i--) {
                        $Y[$i] += $X[$i];
                    }
                }
                return $Y[0];
            }
            "#,
            "ary3",
        );
        assert!(
            zend_ary3.ops.iter().any(|o| o.op == Op::ArrAddFromArrLoop),
            "Zend ary3 should fuse ArrAddFromArrLoop; ops={:?}",
            zend_ary3.ops
        );

        let zend_ucall = lower_fn(
            r#"<?php
            function hallo($a) {}
            function simpleucall() {
                for ($i = 0; $i < 1000000; $i++) hallo("hallo");
            }
            "#,
            "simpleucall",
        );
        assert!(
            !zend_ucall.scalar_loops.is_empty(),
            "Zend simpleucall should extract ScalarLoop; ops={:?}",
            zend_ucall.ops
        );

        assert!(
            matches!(
                fibo.int_rec.as_ref().map(|r| r.kernel),
                Some(crate::fast_tier::int_rec::RecKernel::UnaryBinOp { .. })
            ),
            "fibo_r should compile to RecKernel::UnaryBinOp; rec={:?}",
            fibo.int_rec.as_ref().map(|r| r.kernel)
        );
        assert!(
            matches!(
                ack.int_rec.as_ref().map(|r| r.kernel),
                Some(crate::fast_tier::int_rec::RecKernel::BinaryNested { .. })
            ),
            "Ack should compile to RecKernel::BinaryNested; ops={:?}",
            ack.int_rec.as_ref().map(|r| &r.ops)
        );
        assert!(
            !zend_sieve.list_loops.is_empty(),
            "Zend sieve should extract ListLoop; ops={:?}",
            zend_sieve.ops
        );

        let zend_mmult = lower_fn(
            r#"<?php
            function mmult($rows, $cols, $m1, $m2) {
                $m3 = array();
                for ($i=0; $i<$rows; $i++) {
                    for ($j=0; $j<$cols; $j++) {
                        $x = 0;
                        for ($k=0; $k<$cols; $k++) {
                            $x += $m1[$i][$k] * $m2[$k][$j];
                        }
                        $m3[$i][$j] = $x;
                    }
                }
                return $m3;
            }
            "#,
            "mmult",
        );
        assert!(
            zend_mmult.ops.iter().any(|o| o.op == Op::Arr2DMulAddLoop),
            "Zend mmult should fuse Arr2DMulAddLoop; ops={:?}",
            zend_mmult.ops
        );

        let zend_heapsort = lower_fn(
            r#"<?php
            function heapsort_r($n, &$ra) {
                $l = ($n >> 1) + 1;
                $ir = $n;
                while (1) {
                    if ($l > 1) {
                        $rra = $ra[--$l];
                    } else {
                        $rra = $ra[$ir];
                        $ra[$ir] = $ra[1];
                        if (--$ir == 1) {
                            $ra[1] = $rra;
                            return;
                        }
                    }
                    $i = $l;
                    $j = $l << 1;
                    while ($j <= $ir) {
                        if (($j < $ir) && ($ra[$j] < $ra[$j+1])) {
                            $j++;
                        }
                        if ($rra < $ra[$j]) {
                            $ra[$i] = $ra[$j];
                            $i = $j;
                            $j += $i;
                        } else {
                            $j = $ir + 1;
                        }
                    }
                    $ra[$i] = $rra;
                }
            }
            "#,
            "heapsort_r",
        );
        assert!(
            !zend_heapsort.list_loops.is_empty(),
            "Zend heapsort_r should extract ListLoop; ops={:?}",
            zend_heapsort.ops
        );

        let hash2_unit = phera_compiler::compile(
            r#"<?php
            function hash2($n) {
                for ($i = 0; $i < 10000; $i++) {
                    $hash1["foo_$i"] = $i;
                }
                for ($i = $n; $i > 0; $i--) {
                    foreach ($hash1 as $key => $value) $hash2[$key] += $value;
                }
            }
            "#,
            "h2.php",
        )
        .expect("compile hash2");
        let hash2_fn = hash2_unit
            .functions
            .iter()
            .find(|f| f.name == "hash2")
            .expect("hash2 fn");
        let matched_hash2 = hash2_fn.instructions.iter().enumerate().any(|(ip, inst)| {
            if let phera_bytecode::Instruction::IterNextKeyed { key, value, .. } = *inst {
                crate::calls::execution_loop::match_keyed_add_loop_fn(hash2_fn, ip, key, value)
                    .is_some()
            } else {
                false
            }
        });
        assert!(
            matched_hash2,
            "Zend hash2 should match match_keyed_add_loop_fn; insts={:?}",
            hash2_fn.instructions
        );
    }

    #[tokio::test]
    async fn method_loop_beside_clean_loop_does_not_thrash_fast_tier() {
        use crate::function_facts::FastCandidate;
        use phera_extension_api::{Extension, Registry};

        // 1. Static check: a dirty loop containing a Tier-2-unsupported op
        // (a static call whose argument calls a function) next to a clean scalar loop
        // must classify as `Mixed` and prune every `bc_to_fast` entry inside
        // the dirty loop so it never thrashes Tier 2.
        let dirty_alone_src = r#"<?php
class C { public static function id(int $x): int { return $x; } }
function same($x) { return $x; }
function run(int $n): int { $acc = 0; for ($k = 0; $k < $n; $k++) { $acc += C::id(same($k)); } return $acc; }
echo run(100000), "\n";
"#;
        let dirty_with_clean_src = r#"<?php
class C { public static function id(int $x): int { return $x; } }
function same($x) { return $x; }
function run(int $n): int { $acc = 0; for ($k = 0; $k < $n; $k++) { $acc += C::id(same($k)); } for ($j = 0; $j < 3; $j++) { $acc += $j; } return $acc; }
echo run(100000), "\n";
"#;
        let shapes_oop_src = r#"<?php
function f($x) { return $x; }
class P { public $p = 1; function get($x) { return $x; } }
function run(string $what, int $n): int {
    $acc = 0; $o = new P;
    switch ($what) {
        case 'loop': for ($k = 0; $k < $n; $k++) { $acc += $k; } break;
        case 'function': for ($k = 0; $k < $n; $k++) { $acc += f($k); } break;
        case 'method': for ($k = 0; $k < $n; $k++) { $acc += $o->get($k); } break;
        case 'property': for ($k = 0; $k < $n; $k++) { $acc += $o->p; } break;
    }
    return $acc;
}
echo run('method', 100000), ':', run('property', 100000), "\n";
"#;

        {
            let unit =
                Arc::new(phera_compiler::compile(dirty_with_clean_src, "thrash.php").unwrap());
            let mut table = CodeTable::default();
            let first = table.load(&unit);
            let run_pos = unit
                .functions
                .iter()
                .position(|f| f.name == "run")
                .expect("run");
            let run_idx = FunctionIndex(first.0 + 1 + run_pos as u32);
            assert_eq!(
                table.facts(run_idx).fast_candidate,
                FastCandidate::Mixed,
                "dirty-with-clean-loop: run() must classify as Mixed"
            );
            let (fast, _) = lower_function(&table, run_idx, true).expect("lowered");
            let run_fn = &unit.functions[run_pos];
            let static_ip = run_fn
                .instructions
                .iter()
                .position(|i| matches!(i, phera_bytecode::Instruction::InitStaticCall { .. }))
                .expect("InitStaticCall in run()");
            assert_eq!(
                fast.bc_to_fast[static_ip],
                u16::MAX,
                "InitStaticCall IP inside dirty loop must not be a Tier-2 entry"
            );
            assert_eq!(
                fast.bc_to_fast[static_ip + 1],
                u16::MAX,
                "return IP after InitStaticCall inside dirty loop must not re-enter Tier 2"
            );
        }

        // 2. Runtime regression bound: dirty loop beside clean loop never thrashes,
        // and OOP loops (`shapes('method')`, `shapes('property')`) classify as `All`
        // and run cleanly in Tier 2 with exact output.
        async fn run_case(src: &str) -> (String, u64, bool) {
            let mut registry = Registry::new();
            phera_ext_core::Core.register(&mut registry);
            let unit = Arc::new(phera_compiler::compile(src, "thrash.php").unwrap());
            let mut vm = crate::Vm::new(Arc::new(registry));
            vm.count_instructions = true;
            let status = vm.run(unit).await;
            assert_eq!(status, 0);
            (
                String::from_utf8_lossy(&vm.output).into_owned(),
                vm.executed_instructions,
                vm.fast_stack.is_some(),
            )
        }

        let (out_alone, exec_alone, fast_alone) = run_case(dirty_alone_src).await;
        let (out_clean, exec_clean, fast_clean) = run_case(dirty_with_clean_src).await;
        let (out_shapes, _, fast_shapes) = run_case(shapes_oop_src).await;

        assert_eq!(out_alone, "4999950000\n");
        assert_eq!(out_clean, "4999950003\n");
        assert_eq!(out_shapes, "4999950000:100000\n");
        assert!(!fast_alone);
        assert!(
            !fast_clean,
            "dirty-with-clean-loop must not bounce through Tier 2 during its dirty loop"
        );
        assert!(
            fast_shapes,
            "shapes OOP loops should execute natively in Tier 2"
        );
        assert!(
            exec_clean <= exec_alone + exec_alone / 50,
            "dirty-with-clean-loop executed {exec_clean} vs dirty-alone {exec_alone}"
        );
    }

    #[tokio::test]
    async fn by_copy_direct_call_survives_fast_tier_transition() {
        use phera_extension_api::{Extension, Registry};
        use std::sync::Arc;

        // Crosses the 65,536-step yield boundary inside a mixed function's
        // clean direct-call loop, exercising `CallDirect { by_copy: true }`
        // in both Tier 1 and Tier 2 (`Op::CallFast` and `Op::CallNoop`).
        let src = r#"<?php
function f($x) { return $x; }
function noop($x) {}
class P { public $p = 1; function get($x) { return $x; } }
function run(string $what, int $n): int {
    $acc = 0; $o = new P;
    switch ($what) {
        case 'loop': for ($k = 0; $k < $n; $k++) { $acc += $k; } break;
        case 'function': for ($k = 0; $k < $n; $k++) { $acc += f($k); } break;
        case 'noop': for ($k = 0; $k < $n; $k++) { noop($k); $acc += $k; } break;
        case 'method': for ($k = 0; $k < $n; $k++) { $acc += $o->get($k); } break;
        case 'property': for ($k = 0; $k < $n; $k++) { $acc += $o->p; } break;
    }
    return $acc;
}
echo run('function', 100000), ':', run('noop', 100000), ':', run('property', 100000), "\n";
"#;
        let mut registry = Registry::new();
        phera_ext_core::Core.register(&mut registry);
        let unit = Arc::new(phera_compiler::compile(src, "by_copy_tier2.php").unwrap());
        let mut vm = crate::Vm::new(Arc::new(registry));
        let status = vm.run(unit).await;
        assert_eq!(status, 0);
        let out = String::from_utf8_lossy(&vm.output);
        assert_eq!(out, "4999950000:4999950000:100000\n");
    }

    async fn boot_snapshot(src: &str) -> Box<crate::Snapshot> {
        let unit = Arc::new(phera_compiler::compile(src, "calls.php").unwrap());
        let mut boot = crate::Vm::new(Arc::new(phera_extension_api::Registry::new()));
        let crate::BootOutcome::Snapshot(snapshot) = boot.boot(unit).await else {
            panic!("expected snapshot");
        };
        snapshot
    }

    /// Lower the loop in run() and inspect which functions it has pulled in.
    fn compiled_for_run(vm: &crate::Vm) -> Vec<Arc<FastFunction>> {
        use crate::fast_tier::FastEntry;

        let run = vm.code.names.get(b"run").unwrap();
        vm.code
            .ensure_fast(run)
            .unwrap()
            .iter()
            .filter_map(|entry| match entry {
                FastEntry::Compiled(fast) => Some(Arc::clone(fast)),
                _ => None,
            })
            .collect()
    }

    #[tokio::test]
    async fn snapshot_compiles_only_resolved_methods_and_reuses_their_code() {
        let src = r#"<?php
            class First {
                public int $calls = 0;
                function step($x) { $this->calls++; return $x + $this->calls; }
            }
            class Second {
                public int $calls = 0;
                function step($x) { $this->calls++; return $x - $this->calls; }
            }
            function unrelated() { return 7; }
            function run($obj) {
                $sum = 0;
                for ($i = 0; $i < 200; $i++) $sum += $obj->step($i);
                return $sum;
            }
            $a = new First;
            $b = new Second;
            Phera\snapshot();
            echo run($GLOBALS['second'] ? $b : $a), ':', $a->calls, ':', $b->calls;
        "#;
        let snapshot = boot_snapshot(src).await;
        let mut previous = Vec::new();
        for (second, expected, count) in [
            (false, "40000:200:0", 2),
            (true, "-200:0:200", 3),
            (false, "40000:200:0", 3),
        ] {
            let mut vm = snapshot.fork().unwrap();
            let before = compiled_for_run(&vm);
            if previous.is_empty() {
                assert_eq!(before.len(), 1, "only the caller is known");
                assert!(before[0].ops.iter().any(|op| op.op == Op::CallMethod));
            } else {
                assert_eq!(before.len(), previous.len());
                for (old, new) in previous.iter().zip(&before) {
                    assert!(Arc::ptr_eq(old, new));
                }
            }
            vm.set_global("second", phera_value::Value::Bool(second));
            assert_eq!(vm.resume().await, 0);
            assert_eq!(vm.output, expected.as_bytes());
            previous = compiled_for_run(&vm);
            assert_eq!(previous.len(), count);
            vm.recycle();
        }
    }

    #[tokio::test]
    async fn first_constructor_call_preserves_evaluated_arguments_across_forks() {
        let src = r#"<?php
            class Item {
                public int $value;
                function __construct($x) { $this->value = $x + 1; }
            }
            function run() {
                $n = 0;
                $sum = 0;
                for ($i = 0; $i < 200; $i++) {
                    $item = new Item($n++);
                    $sum += $item->value;
                }
                echo $n, ':', $sum;
            }
            Phera\snapshot();
            run();
        "#;
        let snapshot = boot_snapshot(src).await;
        for count in [1, 2] {
            let mut vm = snapshot.fork().unwrap();
            let before = compiled_for_run(&vm);
            assert_eq!(before.len(), count);
            if count == 1 {
                assert!(before[0].ops.iter().any(|op| op.op == Op::BeginNew));
            }
            assert_eq!(vm.resume().await, 0);
            assert_eq!(vm.output, b"200:20100");
            assert_eq!(compiled_for_run(&vm).len(), 2);
            vm.recycle();
        }
    }

    #[tokio::test]
    async fn tier2_oop_properties_methods_new_promoted_and_deopt() {
        use phera_extension_api::{Extension, Registry};
        use std::sync::Arc;

        let src = r#"<?php
class Base {
    public int $n = 0;
    public array $items = [];
    public static function tag(): int { return 7; }
    public function add(int $x): int {
        $this->n++;
        return $this->n + $x + self::tag();
    }
    public function push(int $v): void {
        $this->items[] = $v;
    }
}
class Sub extends Base {
    public static function tag(): int { return 11; }
    public function baseTag(): int { return parent::tag(); }
}
class Vec2 {
    public function __construct(public float $x, public float $y) {}
    public function scale(float $k): static {
        return new static($this->x * $k, $this->y * $k);
    }
    public function sum(): float { return $this->x + $this->y; }
}
class Pair {
    public function __construct(public int $a, public int $b) {}
}
class Guarded {
    public static int $drops = 0;
    public function __destruct() { self::$drops++; }
}
function run(): string {
    $a = new Base();
    $b = new Sub();
    $objs = [$a, $b];
    $acc = 0;
    for ($i = 0; $i < 200; $i++) {
        $o = $objs[$i & 1];
        $acc += $o->add($i);
        $o->push($i);
    }
    $v = new Vec2(3, 4);
    $vsum = 0.0;
    for ($i = 0; $i < 50; $i++) {
        $w = $v->scale(2.0);
        $vsum += $w->sum();
    }
    // Mid-`new` deopt with weak string-to-int coercion must preserve exact PHP semantics.
    $p = null;
    for ($i = 0; $i < 4; $i++) {
        $x = ($i === 3) ? "10" : $i;
        $p = new Pair($x, 5);
    }
    // Destructor class must bail cleanly and fire in exact order.
    for ($i = 0; $i < 3; $i++) {
        $g = new Guarded();
        $g = null;
    }
    return $acc . ':' . $b->baseTag() . ':' . count($a->items) . ':' . (int)$vsum . ':' . ($p->a + $p->b) . ':' . Guarded::$drops;
}
echo run(), "\n";
"#;
        let mut registry = Registry::new();
        phera_ext_core::Core.register(&mut registry);
        let unit = Arc::new(phera_compiler::compile(src, "tier2_oop.php").unwrap());
        let mut vm = crate::Vm::new(Arc::new(registry));
        let status = vm.run(unit).await;
        assert_eq!(status, 0);
        let out = String::from_utf8_lossy(&vm.output);
        // acc = sum(i=0..200 of i) + 2*(sum(1..=100)) + 200*7 = 19900 + 10100 + 1400 = 31400
        // baseTag = 7, count(a.items) = 100, vsum = 50 * 14 = 700, p.a+p.b = 15, drops = 3
        assert_eq!(out, "31400:7:100:700:15:3\n");
        assert!(vm.fast_stack.is_some(), "run() should execute in Tier 2");
    }

    #[tokio::test]
    async fn tier2_borrowed_this_deopt_and_arr_push_from_arr() {
        use phera_extension_api::{Extension, Registry};
        use std::sync::Arc;

        let src = r#"<?php
class Node {
    public function __construct(public int $val) {}
    public function inner($x): int {
        // Trigger a clean Tier-1 deopt on iteration 10 via `get_class`, while
        // `$this` is borrowed from both `outer()` and `run()`.
        if ($x === 10) {
            return $this->val + (get_class($this) === 'Node' ? 5 : 0);
        }
        return $this->val + $x;
    }
    public function outer($x): int {
        return $this->inner($x) + 1;
    }
}
function run(): string {
    $items = [];
    for ($i = 0; $i < 20; $i++) {
        $items[] = new Node($i);
    }
    // Exercise `Op::ArrPushFromArr` (`$copied[] = $items[$i]`).
    $copied = [];
    for ($i = 0; $i < 20; $i++) {
        $copied[] = $items[$i];
    }
    // Exercise self-append (`$nums[] = $nums[$i]`).
    $nums = [3, 5, 7];
    for ($i = 0; $i < 3; $i++) {
        $nums[] = $nums[$i];
    }
    // Exercise borrowed `$this` across nested calls + mid-call deopt.
    $sum = 0;
    for ($i = 0; $i < 20; $i++) {
        $n = $copied[$i];
        $sum += $n->outer($i);
    }
    // Confirm `$copied[10]` is still intact after deopt!
    return $sum . ':' . $copied[10]->val . ':' . count($nums) . ':' . $nums[5];
}
echo run(), "\n";
"#;
        let mut registry = Registry::new();
        phera_ext_core::Core.register(&mut registry);
        let unit = Arc::new(phera_compiler::compile(src, "tier2_borrowed_this.php").unwrap());
        let mut vm = crate::Vm::new(Arc::new(registry));
        let status = vm.run(unit).await;
        let out = String::from_utf8_lossy(&vm.output);
        assert_eq!(status, 0, "unexpected output: {out}");
        // sum(i=0..20 of 2*i + 1) = 2*190 + 20 = 400; at i=10 inner returns 10+5 instead of 10+10 (-5) -> 395
        assert_eq!(out, "395:10:6:7\n");
        assert!(vm.fast_stack.is_some(), "run() should execute in Tier 2");
    }
}
