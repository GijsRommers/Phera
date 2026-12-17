//! Compact dispatch for unguarded interpreter batches. One record per original
//! instruction keeps jump targets, diagnostics and slow-path IPs unchanged.
//! Guarded, compiled and instrumented batches retain their own execution loops.

use super::*;
use crate::function_facts::{FastCandidate, FunctionFacts};
use phera_bytecode::{FetchMode, FunctionId, MethodSiteId, PathId};
use std::cell::OnceCell;
use std::rc::Rc;
use std::sync::LazyLock;

pub(super) fn enabled() -> bool {
    static ENABLED: LazyLock<bool> = LazyLock::new(|| {
        std::env::var_os("PHERA_TAILCALL").is_some_and(|s| s == "1")
            && std::env::var_os("PHERA_DISABLE_TAILCALL").is_none()
    });
    *ENABLED
}

type Body = OnceCell<Box<[Op]>>;

/// A unit and its snapshot forks share immutable lowered bodies. Trait copies
/// use the declaring function's local index. No request values live here.
#[derive(Clone)]
pub(crate) struct Streams(Option<Rc<[Body]>>);

impl Streams {
    pub(crate) fn new(count: usize) -> Self {
        Self(enabled().then(|| (0..count).map(|_| OnceCell::new()).collect()))
    }

    fn get(&self, facts: &FunctionFacts) -> &[Op] {
        let local = facts.local().map_or(0, |i| i as usize + 1);
        self.0.as_ref().expect("threading enabled")[local].get_or_init(|| {
            facts
                .instructions
                .iter()
                .map(|&i| {
                    if facts.registers as usize <= WINDOW {
                        lower(i)
                    } else {
                        Op::wide()
                    }
                })
                .collect()
        })
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Op {
    tag: u8,
    a: u8,
    b: u8,
    c: u8,
    imm: u32,
}
const _: () = assert!(size_of::<Op>() == 8);

impl Op {
    fn wide() -> Self {
        Self {
            tag: Tag::Wide as u8,
            a: 0,
            b: 0,
            c: 0,
            imm: 0,
        }
    }
    fn a(self) -> Reg {
        Reg(self.a.into())
    }
    fn b(self) -> Reg {
        Reg(self.b.into())
    }
    fn c(self) -> Reg {
        Reg(self.c.into())
    }
}

// The original instruction is the side table for uncommon operands. In
// particular never truncate a sentinel register, even in a small function.
fn lower(i: Instruction) -> Op {
    use Instruction::*;
    let (tag, a, b, c, imm) = match i {
        Move { dst, src } => (Tag::Move, dst.0, src.0, 0, 0),
        Assign { local, src } => (Tag::Assign, local.0, src.0, 0, 0),
        AssignTake { local, src } => (Tag::AssignTake, local.0, src.0, 0, 0),
        Clear { reg } => (Tag::Clear, reg.0, 0, 0, 0),
        LoadInt { dst, value } => (Tag::Int, dst.0, 0, 0, value as u32),
        LoadNull { dst } => (Tag::Null, dst.0, 0, 0, 0),
        LoadBool { dst, value } => (Tag::Bool, dst.0, value as u16, 0, 0),
        LoadConst { dst, constant } => (Tag::Const, dst.0, 0, 0, constant.0),
        Jump { target } => (Tag::Jump, 0, 0, 0, target.0),
        JumpIfNot { condition, target } => (Tag::False, condition.0, 0, 0, target.0),
        JumpIf { condition, target } => (Tag::True, condition.0, 0, 0, target.0),
        JumpIfNull { value, target } => (Tag::IfNull, value.0, 0, 0, target.0),
        JumpIfNotNull { value, target } => (Tag::NotNull, value.0, 0, 0, target.0),
        Binary { op, dst, lhs, rhs } => {
            let tag = match op {
                BinaryOp::Add => Tag::Add,
                BinaryOp::Identical => Tag::Ident,
                BinaryOp::Equal => Tag::Eq,
                _ => return Op::wide(),
            };
            (tag, dst.0, lhs.0, rhs.0, 0)
        }
        FetchProp {
            dst,
            object,
            path,
            mode: FetchMode::Read,
            is_this,
        } => (Tag::Prop, dst.0, object.0, is_this as u16, path.0),
        FetchIndex {
            dst,
            base,
            index,
            mode: FetchMode::Read,
            ..
        } => (Tag::Index, dst.0, base.0, index.0, 0),
        CallMethod { site, dst, .. } => (Tag::Method, dst.0, 0, 0, site.0),
        CallDirect {
            function,
            args,
            count,
            dst,
            by_copy: false,
            ..
        } => (Tag::Direct, dst.0, args.0, count, function.0),
        Call { dst, .. } => (Tag::Call, dst.0, 0, 0, 0),
        Return { src } => (Tag::Return, src.0, 0, 0, 0),
        ReturnNull => (Tag::Return, 0, 1, 0, 0),
        CallNativeDirect {
            function,
            args,
            count,
            dst,
            ..
        } => (Tag::Native, dst.0, args.0, count, function.0),
        FetchThis { dst } | ThisOrNull { dst } => (Tag::This, dst.0, 0, 0, 0),
        ReceiveDefault { param, passed } => (Tag::Default, param.0, 0, 0, passed.0),
        Fetch {
            dst,
            path,
            mode: FetchMode::Read,
        } => (Tag::Fetch, dst.0, 0, 0, path.0),
        SendValue { src, .. } => (Tag::Send, src.0, 0, 0, 0),
        SendTake { src, .. } => (Tag::Take, src.0, 0, 0, 0),
        // Only these remaining instructions can still complete on the
        // scalar window. Other opcodes can skip its match entirely.
        Nop
        | BuiltinUnary { .. }
        | NamespacedBuiltin { .. }
        | Unary { .. }
        | AppendLocal { .. }
        | BinaryIntBranch { .. }
        | BinaryIntBranchIf { .. }
        | BinaryInt { .. }
        | BinaryBranch { .. }
        | BinaryBranchIf { .. }
        | AssignOp { .. }
        | AssignOpTake { .. }
        | IncLocalJump { .. }
        | IncDecLocal { .. }
        | UnsetLocal { .. }
        | ClearSet { .. }
        | FetchIndex { .. } => return Op::wide(),
        _ => (Tag::General, 0, 0, 0, 0),
    };
    if (a | b | c) > u8::MAX.into() {
        return Op::wide();
    }
    Op {
        tag: tag as u8,
        a: a as u8,
        b: b as u8,
        c: c as u8,
        imm,
    }
}

struct State<'m, 'a> {
    vm: &'m mut Machine<'a>,
    frame: Frame,
    facts: &'a FunctionFacts,
    constants: &'a [Value],
    ops: &'a [Op],
    left: usize,
    restart: usize,
    exit: Option<LoopExit>,
}

// Keep the restart IP and exit payload in State. Returning even a two-word
// Option<usize> can add moves after the indirect call and inhibit tail calls.
// Keep the handlers separate even under PGO. Inlining a predicted target
// duplicates its body at every dispatch site and can defeat sibling calls.
type Handler = fn(&mut State<'_, '_>, &[Op], usize, usize, usize);
macro_rules! table {
    ($($tag:ident => $handler:ident),* $(,)?) => {
        #[repr(u8)]
        enum Tag { Wide, $($tag),* }
        static HANDLERS: [Handler;256] = {
            let mut table = [h_wide as Handler;256];
            $(table[Tag::$tag as usize] = $handler;)*
            table
        };
    }
}
table! {
    General=>general, Native=>h_call_native_direct, This=>h_this, Default=>h_default, Fetch=>h_fetch,
    Move=>h_move, Assign=>h_assign, AssignTake=>h_assign_take, Clear=>h_clear,
    Int=>h_int, Null=>h_null, Bool=>h_bool, Const=>h_load_const,
    Jump=>h_jmp, True=>h_jmp_true, False=>h_jmp_false, IfNull=>h_if_null, NotNull=>h_not_null,
    Add=>h_add, Eq=>h_eq, Ident=>h_ident, Prop=>h_fetch_prop, Index=>h_fetch_index,
    Method=>h_call_method, Direct=>h_call_direct, Call=>h_call, Return=>h_return,
    Send=>h_send, Take=>h_take,
}

pub(super) fn run(vm: &mut Machine<'_>) -> LoopExit {
    let Some(&frame) = vm.stack.current() else {
        return LoopExit::Invalid;
    };
    let mut pos = Position {
        frame,
        ip: frame.ip(),
    };
    let mut facts = vm.code.facts(frame.function);
    if facts.fast_candidate != FastCandidate::None && !facts.fast_disabled.get() {
        pos = match vm.try_run_fast_chain(pos, false, false) {
            Ok(pos) => pos,
            Err(exit) => return exit,
        };
        facts = vm.code.facts(pos.frame.function);
    }
    let unit = vm.code.loaded(pos.frame.function);
    let mut state = State {
        vm,
        frame: pos.frame,
        facts,
        constants: &unit.cache.constants,
        ops: unit.streams.get(facts),
        left: 0,
        restart: pos.ip,
        exit: None,
    };
    loop {
        // Stable Rust permits sibling calls but does not guarantee them.
        // Bound stack use even without optimization. This internal restart
        // never spends PHP work, publishes a frame or re-enters Tier 2.
        state.left = if cfg!(debug_assertions) { 1 } else { 64 };
        let ops = state.ops;
        let work = state.vm.work;
        let base = state.frame.base();
        let ip = state.restart;
        dispatch(&mut state, ops, ip, base, work);
        if let Some(exit) = state.exit {
            return exit;
        }
    }
}

#[inline(always)]
fn dispatch(s: &mut State<'_, '_>, ops: &[Op], ip: usize, base: usize, work: usize) {
    if s.left == 0 {
        s.vm.work = work;
        s.restart = ip;
        return;
    }
    s.left -= 1;
    let Some(next) = ops.get(ip) else {
        s.vm.publish(ip);
        return stop(s, work, LoopExit::Invalid);
    };
    HANDLERS[usize::from(next.tag)](s, ops, ip, base, work)
}

#[cold]
#[inline(never)]
fn stop(s: &mut State<'_, '_>, work: usize, exit: LoopExit) {
    s.vm.work = work;
    s.exit = Some(exit);
}

#[inline(never)]
fn switch(s: &mut State<'_, '_>, ip: usize, work: usize) -> Option<usize> {
    let mut pos = Position { frame: s.frame, ip };
    let vm = &mut s.vm;
    vm.work = work;
    let mut facts = vm.code.facts(pos.frame.function);
    let fc = facts.fast_candidate;
    if fc >= FastCandidate::EntryLoop
        && (fc == FastCandidate::All || pos.ip == 0)
        && !facts.fast_disabled.get()
    {
        pos = match vm.try_run_fast_chain(pos, false, false) {
            Ok(next) => next,
            Err(exit) => {
                stop(s, s.vm.work, exit);
                return None;
            }
        };
        facts = vm.code.facts(pos.frame.function);
    }
    s.facts = facts;
    let unit = vm.code.loaded(pos.frame.function);
    s.constants = &unit.cache.constants;
    s.ops = unit.streams.get(facts);
    s.frame = pos.frame;
    Some(pos.ip)
}

#[inline(always)]
fn finish(s: &mut State<'_, '_>, ops: &[Op], ip: usize, base: usize, work: usize, step: Step) {
    // Join both success paths before dispatch. Passing Position by value to
    // an outlined helper would expose a stack slot across the indirect call.
    let (ops, ip, base, work) = match step {
        Step::Done(next) => (ops, next, base, work),
        Step::Switched(pos) => {
            let same =
                pos.frame.function == s.frame.function && pos.frame.kind() != CallKind::Closure;
            s.frame = pos.frame;
            if same {
                (ops, pos.ip, pos.frame.base(), work)
            } else {
                let Some(next) = switch(s, pos.ip, work) else {
                    return;
                };
                (s.ops, next, s.frame.base(), s.vm.work)
            }
        }
        Step::Slow => {
            s.vm.publish(ip + 1);
            return stop(s, work, LoopExit::Slow(s.facts.instructions[ip]));
        }
        Step::Yield => return stop(s, work, LoopExit::Yield),
    };
    dispatch(s, ops, ip, base, work)
}

#[inline(never)]
fn general(s: &mut State<'_, '_>, ops: &[Op], ip: usize, base: usize, mut work: usize) {
    let pos = Position {
        frame: s.frame,
        ip: ip + 1,
    };
    let step =
        s.vm.step_outlined::<false>(&s.facts.instructions[ip], pos, s.facts, &mut work);
    finish(s, ops, ip, base, work, step)
}

#[inline(always)]
fn advance(
    s: &mut State<'_, '_>,
    ops: &[Op],
    ip: usize,
    base: usize,
    mut work: usize,
    next: usize,
) {
    if next <= ip {
        work += 1;
        if work >= YIELD_AFTER_STEPS {
            s.vm.publish(next);
            return stop(s, 0, LoopExit::Yield);
        }
    }
    dispatch(s, ops, next, base, work)
}

#[inline(never)]
fn h_wide(s: &mut State<'_, '_>, ops: &[Op], ip: usize, base: usize, work: usize) {
    if s.facts.registers as usize <= WINDOW {
        let mut next = ip + 1;
        let i = &s.facts.instructions[ip];
        let slots = s.vm.registers.window_at(base).expect("frame window");
        let step = match i {
            Instruction::FetchIndex {
                dst,
                base,
                index,
                mode,
                ..
            } => array_index_step::<false, _>(*dst, *base, *index, *mode, slots),
            _ => scalar_step::<false, _>(i, slots, &mut next),
        };
        if step != ScalarStep::Fallback {
            return advance(s, ops, ip, base, work, next);
        }
    }
    general(s, ops, ip, base, work)
}

// A constant instruction discriminant lets scalar_step inline just its
// matching arm. Keep PHP reference, float and overflow rules in one place.
macro_rules! scalar {
    ($name:ident, $op:ident, $instruction:expr) => {
        #[inline(never)]
        fn $name(s: &mut State<'_, '_>, ops: &[Op], ip: usize, base: usize, work: usize) {
            let $op = ops[ip];
            let mut next = ip + 1;
            let slots = s.vm.registers.window_at(base).expect("frame window");
            if scalar_step::<false, _>(&$instruction, slots, &mut next) == ScalarStep::Fallback {
                return general(s, ops, ip, base, work);
            }
            advance(s, ops, ip, base, work, next)
        }
    };
}

scalar!(
    h_move,
    o,
    Instruction::Move {
        dst: o.a(),
        src: o.b()
    }
);
scalar!(
    h_assign,
    o,
    Instruction::Assign {
        local: o.a(),
        src: o.b()
    }
);
scalar!(
    h_assign_take,
    o,
    Instruction::AssignTake {
        local: o.a(),
        src: o.b()
    }
);
scalar!(h_clear, o, Instruction::Clear { reg: o.a() });
scalar!(
    h_int,
    o,
    Instruction::LoadInt {
        dst: o.a(),
        value: o.imm as i32
    }
);
scalar!(
    h_bool,
    o,
    Instruction::LoadBool {
        dst: o.a(),
        value: o.b != 0
    }
);
scalar!(h_null, o, Instruction::LoadNull { dst: o.a() });
scalar!(
    h_jmp_true,
    o,
    Instruction::JumpIf {
        condition: o.a(),
        target: Target(o.imm)
    }
);
scalar!(
    h_jmp_false,
    o,
    Instruction::JumpIfNot {
        condition: o.a(),
        target: Target(o.imm)
    }
);
scalar!(
    h_if_null,
    o,
    Instruction::JumpIfNull {
        value: o.a(),
        target: Target(o.imm)
    }
);
scalar!(
    h_not_null,
    o,
    Instruction::JumpIfNotNull {
        value: o.a(),
        target: Target(o.imm)
    }
);
scalar!(
    h_add,
    o,
    Instruction::Binary {
        op: BinaryOp::Add,
        dst: o.a(),
        lhs: o.b(),
        rhs: o.c()
    }
);
scalar!(
    h_eq,
    o,
    Instruction::Binary {
        op: BinaryOp::Equal,
        dst: o.a(),
        lhs: o.b(),
        rhs: o.c()
    }
);
scalar!(
    h_ident,
    o,
    Instruction::Binary {
        op: BinaryOp::Identical,
        dst: o.a(),
        lhs: o.b(),
        rhs: o.c()
    }
);

#[inline(never)]
fn h_jmp(s: &mut State<'_, '_>, ops: &[Op], ip: usize, base: usize, work: usize) {
    advance(s, ops, ip, base, work, ops[ip].imm as usize)
}

#[inline(never)]
fn h_load_const(s: &mut State<'_, '_>, ops: &[Op], ip: usize, base: usize, work: usize) {
    let o = ops[ip];
    let Some(value) = s.constants.get(o.imm as usize) else {
        return general(s, ops, ip, base, work);
    };
    s.vm.registers.put_fast(base + o.a as usize, value.clone());
    dispatch(s, ops, ip + 1, base, work)
}

#[inline(never)]
fn h_fetch_index(s: &mut State<'_, '_>, ops: &[Op], ip: usize, base: usize, work: usize) {
    let o = ops[ip];
    let slots = s.vm.registers.window_at(base).expect("frame window");
    if array_index_step::<false, _>(o.a(), o.b(), o.c(), FetchMode::Read, slots)
        == ScalarStep::Fallback
    {
        return general(s, ops, ip, base, work);
    }
    dispatch(s, ops, ip + 1, base, work)
}

macro_rules! handler {
    ($name:ident, |$s:ident,$o:ident,$pos:ident,$work:ident| $body:expr) => {
        #[inline(never)]
        fn $name($s: &mut State<'_, '_>, ops: &[Op], ip: usize, base: usize, work: usize) {
            let $o = ops[ip];
            let $pos = Position {
                frame: $s.frame,
                ip: ip + 1,
            };
            let mut budget = work;
            let $work = &mut budget;
            let step = $body;
            finish($s, ops, ip, base, budget, step)
        }
    };
}

handler!(h_fetch_prop, |s, o, pos, _work| s
    .vm
    .fetch_prop_fast::<false>(
        pos,
        o.a(),
        o.b(),
        PathId(o.imm),
        FetchMode::Read,
        o.c != 0
    ));
handler!(h_call_method, |s, o, pos, work| s.vm.call_method::<false>(
    pos,
    MethodSiteId(o.imm),
    o.a(),
    work
));
handler!(h_call_direct, |s, o, pos, work| s.vm.enter_direct::<false>(
    pos,
    s.facts.unit_first,
    FunctionId(o.imm),
    (o.b(), o.c.into(), false),
    o.a(),
    work
));
handler!(h_call, |s, o, pos, work| {
    s.vm.work = *work;
    let step = s.vm.enter_prepared::<false>(pos, o.a());
    *work = s.vm.work;
    step
});
// Keep the return value, frame teardown and Step storage entirely outside
// the dispatch frame. Even a live stack slot for the Step result can
// prevent LLVM from selecting a sibling jump on the return edge.
#[inline(never)]
fn leave(s: &mut State<'_, '_>, ip: usize, work: usize) -> Option<usize> {
    let op = s.ops[ip];
    let step = if op.b == 0 {
        s.vm.leave_plain::<false>(s.frame, Some(op.a()), s.facts)
    } else {
        s.vm.leave_plain_general::<false>(s.frame, None)
    };
    s.vm.work = work;
    match step {
        Step::Switched(pos) => {
            let same =
                pos.frame.function == s.frame.function && pos.frame.kind() != CallKind::Closure;
            s.frame = pos.frame;
            if same {
                Some(pos.ip)
            } else {
                switch(s, pos.ip, work)
            }
        }
        Step::Done(next) => Some(next),
        Step::Slow => {
            s.vm.publish(ip + 1);
            stop(s, work, LoopExit::Slow(s.facts.instructions[ip]));
            None
        }
        Step::Yield => {
            stop(s, work, LoopExit::Yield);
            None
        }
    }
}

#[inline(never)]
fn h_return(s: &mut State<'_, '_>, _ops: &[Op], ip: usize, _base: usize, work: usize) {
    if let Some(next) = leave(s, ip, work) {
        dispatch(s, s.ops, next, s.frame.base(), s.vm.work)
    }
}

handler!(h_call_native_direct, |s, o, pos, _work| s
    .vm
    .call_native_direct::<false>(
        pos,
        phera_bytecode::SymbolId(o.imm),
        (o.b(), o.c.into()),
        o.a()
    ));
handler!(h_this, |s, o, pos, _work| s.vm.fetch_this(pos, o.a()));
handler!(h_default, |s, o, pos, _work| s.vm.receive_default(
    pos,
    o.a(),
    Target(o.imm)
));
handler!(h_fetch, |s, o, pos, _work| s.vm.fetch_path::<false>(
    &s.facts.instructions[pos.ip - 1],
    pos,
    (o.a(), PathId(o.imm), FetchMode::Read)
));
handler!(h_send, |s, o, pos, _work| s.vm.send(pos, o.a()));
handler!(h_take, |s, o, pos, _work| s.vm.send_take(pos, o.a()));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowering_preserves_full_width_operands() {
        let op = lower(Instruction::JumpIfNot {
            condition: Reg(255),
            target: Target(u32::MAX),
        });
        assert_eq!(
            (op.tag, op.a(), op.imm),
            (Tag::False as u8, Reg(255), u32::MAX)
        );
        for src in [Reg(256), Reg(u16::MAX)] {
            assert_eq!(
                lower(Instruction::Move { dst: Reg(0), src }).tag,
                Tag::Wide as u8
            );
        }
        let negative = lower(Instruction::LoadInt {
            dst: Reg(0),
            value: i32::MIN,
        });
        assert_eq!(negative.imm as i32, i32::MIN);
    }
}
