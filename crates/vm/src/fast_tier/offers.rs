//! Tier 2 offers loops with calls to native code.
//!
//! Native code takes the innermost loops with calls and properties as a whole
//! (`phera_jit::loops`), but it has to be asked at the start of a round, with
//! the frames where the VM keeps them. A loop of a function that Tier 2 called
//! never gets there by itself. So one `Op::OfferLoop` stands in front of each
//! such loop, outside its rounds. It lets the time slice end early: Tier 2
//! then stops at the next jump back, as it does for any slice. The VM takes the
//! frames over, asks native code, and lets Tier 2 go on.
//!
//! A slice that was made shorter is always settled in [`Shortened::settle`],
//! right after Tier 2 stops for whatever reason, or by the next offer.

use std::sync::atomic::{AtomicU8, AtomicU16, Ordering};

use crate::calls::execution_loop::YIELD_AFTER_STEPS;
use crate::calls::prepared_call::CallKind;
use crate::code_table::FunctionIndex;
use crate::fast_tier::scalar_loop::{fast_op_branch_target, only_counts};
use crate::fast_tier::stack::{
    Bits, Entered, FastFrame, FastScratch, OFFER_AFTER, OfferPlace, Offered, Tags,
};
use crate::fast_tier::{FastExit, FastFunction, FastOp, HandOver, Op, TAG_INT};

/// In `FastOp::a` of [`Op::OfferLoop`]: an `EnterScalarLoop`, or a loop with calls.
pub(crate) const OFFER_NUMBERS: u8 = 0;
pub(crate) const OFFER_CALLS: u8 = 1;

/// In `FastOp::b` of an offer for a loop with calls: the loop does not count
/// up to a register. Otherwise `b` counts up to `c`.
const NO_REGISTER: u8 = u8::MAX;

/// Native code must run this many rounds of a loop with calls to be worth it.
/// Going in and out costs about 2,650 cycles, a round in Tier 2 at least 100.
pub(crate) const WORTH_CALLS: usize = 32;

/// Compiling a loop costs as much as some thousands of rounds in Tier 2. So one
/// that counts has to come by with this many rounds first. Another one is
/// offered only after many rounds, which says enough.
const WARM: u16 = 1024;

/// A loop with calls that native code may go on with.
pub(crate) struct LoopOffer {
    hand_over: HandOver,
    /// The bytecode IP of the start of a round.
    start: u32,
    counter: Option<Counter>,
    /// The rounds it came by with, up to [`WARM`], for a loop that counts.
    seen: AtomicU16,
    /// Whether the last times that native code ran it were long: 0 after a
    /// short one, then up to [`TRUSTED`]. Like `hand_over`, it decides only
    /// when to stop, and stays with the code.
    trust: AtomicU8,
    /// How often in a row it came by and ended before native code got it.
    missed: AtomicU8,
    /// How often it may still come by before it is looked at again.
    rest: AtomicU8,
}

/// A loop that was always short is looked at once in so many times at least.
const LONGEST_REST: u8 = 15;

/// With this much trust a loop goes native in its first round. One that counts
/// needs one less, because it says how long it can be.
const TRUSTED: u8 = 2;

impl LoopOffer {
    fn new(start: u32, counter: Option<Counter>) -> Self {
        Self {
            hand_over: HandOver::default(),
            start,
            counter,
            seen: AtomicU16::new(0),
            trust: AtomicU8::new(TRUSTED - 1),
            missed: AtomicU8::new(0),
            rest: AtomicU8::new(0),
        }
    }

    /// What native code did with the loop: whether it `ran` at all, and then
    /// for how long.
    #[cfg_attr(
        not(all(
            feature = "runtime-jit",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        )),
        allow(dead_code)
    )]
    pub(crate) fn done(&self, ran: bool, long_enough: bool) {
        self.hand_over.done(long_enough);
        if ran {
            let trust = self.trust.load(Ordering::Relaxed);
            let trust = if long_enough {
                (trust + 1).min(TRUSTED)
            } else {
                0
            };
            self.trust.store(trust, Ordering::Relaxed);
        }
        if long_enough {
            self.missed.store(0, Ordering::Relaxed);
        }
    }

    fn rests(&self) -> bool {
        self.rest.load(Ordering::Relaxed) > 0
    }

    /// The loop was too short this time. One that is so again and again is
    /// left alone for a while, longer each time.
    fn missed(&self) {
        let missed = self.missed.load(Ordering::Relaxed).saturating_add(1);
        self.missed.store(missed, Ordering::Relaxed);
        let rest = missed.saturating_sub(4).min(LONGEST_REST);
        self.rest.store(rest, Ordering::Relaxed);
    }

    /// After how many rounds and calls to stop this time, when `left` rounds
    /// are left, if at all.
    fn stop_after(&self, left: i64) -> Option<usize> {
        let counts = left != UNKNOWN;
        let after = match self.trust.load(Ordering::Relaxed) + u8::from(counts) {
            TRUSTED.. => 1,
            _ => OFFER_AFTER,
        };
        if left < (after + WORTH_CALLS) as i64 {
            return None;
        }
        let seen = self.seen.load(Ordering::Relaxed);
        if counts && seen < WARM {
            let seen = seen.saturating_add(left.min(i64::from(WARM)) as u16);
            self.seen.store(seen, Ordering::Relaxed);
            if seen < WARM {
                return None;
            }
        }
        self.hand_over.due().then_some(after)
    }
}

/// How many rounds are left of a loop that does not count.
const UNKNOWN: i64 = i64::MAX;

/// How a loop counts to its limit.
struct Counter {
    /// The register that counts, which must hold an integer.
    register: u8,
    /// Where the limit is, if that is not `limit` itself.
    limit_register: Option<u8>,
    limit: i64,
    down: bool,
    /// 1 when the limit has a round of its own.
    last: i64,
}

impl Counter {
    /// From the op that ends each round.
    fn of(latch: FastOp) -> Option<Self> {
        let (down, last, from_register) = match latch.op {
            Op::IncLoopLtImm => (false, 0, false),
            Op::IncLoopLeImm => (false, 1, false),
            Op::DecLoopGtImm => (true, 0, false),
            Op::DecLoopGeImm => (true, 1, false),
            Op::IncLoopLtReg => (false, 0, true),
            Op::IncLoopLeReg => (false, 1, true),
            Op::DecLoopGtReg => (true, 0, true),
            Op::DecLoopGeReg => (true, 1, true),
            _ => return None,
        };
        Some(Self {
            register: latch.a,
            limit_register: from_register.then_some(latch.b),
            limit: i64::from(latch.imm),
            down,
            last,
        })
    }

    #[inline(always)]
    fn rounds_left(&self, t: &Tags, v: &Bits) -> i64 {
        let register = self.register as usize;
        let mut limit = self.limit;
        let mut ints = t[register] == TAG_INT;
        if let Some(from) = self.limit_register {
            limit = v[from as usize] as i64;
            ints &= t[from as usize] == TAG_INT;
        }
        if !ints {
            return UNKNOWN;
        }
        let at = v[register] as i64;
        let (from, to) = if self.down { (limit, at) } else { (at, limit) };
        to.saturating_sub(from).saturating_add(self.last)
    }
}

/// A slice that an offer made shorter.
#[derive(Clone, Copy)]
pub(crate) struct Shortened {
    function: FunctionIndex,
    /// The place of the loop in [`FastFunction::loop_offers`].
    index: u32,
    /// The bytecode IP of the start of a round.
    start: u32,
    /// The work that was done since the last yield.
    work: usize,
    /// The work that Tier 2 counts on from instead.
    told: usize,
}

impl Shortened {
    /// The work that was really done, when Tier 2 counts `work`.
    fn really(self, work: usize) -> usize {
        self.work + work.saturating_sub(self.told)
    }

    /// Tier 2 stopped with `exit`, and counts `work`. Returns the work that was
    /// really done and, when the slice ended because it was shorter, what the
    /// VM has to go on with.
    #[cold]
    #[inline(never)]
    pub(crate) fn settle(self, exit: &FastExit, work: usize) -> (usize, Option<Offered>) {
        let FastExit::Deopt {
            position,
            yield_now: true,
            ..
        } = exit
        else {
            return (self.really(work), None);
        };
        let at_start = position.frame.function == self.function && position.ip as u32 == self.start;
        // Calls alone end a slice too, a much longer one.
        if position.ip == 0 && !at_start {
            return (work, None);
        }
        let work = self.really(YIELD_AFTER_STEPS);
        let offered = Offered {
            function: self.function,
            place: OfferPlace::Calls(self.index as usize),
            work,
            at_start,
        };
        (work, Some(offered))
    }
}

/// Whether the loop with calls behind `op` needs no look now. Most loops are
/// short, and this is all that they pay for.
#[inline(always)]
pub(crate) fn passes_by(offers: &[LoopOffer], op: FastOp, t: &Tags, v: &Bits) -> bool {
    let (at, limit) = (op.b as usize, op.c as usize);
    if op.b != NO_REGISTER {
        // Too far apart for an integer is a long loop with a negative number
        // here. It is not offered.
        let left = (v[limit] as i64).wrapping_sub(v[at] as i64);
        return t[at] == TAG_INT && t[limit] == TAG_INT && left < WORTH_CALLS as i64;
    }
    let rest = &offers[op.imm as usize].rest;
    let left = rest.load(Ordering::Relaxed);
    if left > 0 {
        rest.store(left - 1, Ordering::Relaxed);
    }
    left > 0
}

/// The `Op::OfferLoop` for the loop with calls at `index` of `function`, whose
/// frame is `entered` and the last of the waiting `frames` called it. Returns
/// the work to go on with.
#[inline(never)]
pub(crate) fn offer_calls(
    function: &FastFunction,
    index: i32,
    scratch: &mut FastScratch,
    (t, v): (&Tags, &Bits),
    work: usize,
    (entered, frames): (Entered, &[FastFrame]),
) -> usize {
    let offer = &function.loop_offers[index as usize];
    let left = match &offer.counter {
        Some(counter) => counter.rounds_left(t, v),
        None => UNKNOWN,
    };
    if left <= WORTH_CALLS as i64 {
        offer.missed();
        return work;
    }
    if !scratch.offers {
        return work;
    }
    let short_again = scratch
        .shortened
        .is_some_and(|last| (last.function, last.index) == (function.index, index as u32));
    // Whichever loop it was for: a shorter slice must not go on while this one
    // rests, or it would end somewhere else.
    let work = scratch.settled(work);
    if short_again {
        offer.missed();
        if offer.rests() {
            return work;
        }
    }
    // The VM enters Tier 2 inside these frames only.
    let resumable = matches!(entered.kind(), CallKind::Function | CallKind::Method)
        && frames.last().is_none_or(|call| {
            u16::from(call.passed) >= u16::from(function.required) + u16::from(function.optional)
        });
    if !resumable || work >= YIELD_AFTER_STEPS - OFFER_AFTER {
        return work;
    }
    let Some(after) = offer.stop_after(left) else {
        return work;
    };
    let told = YIELD_AFTER_STEPS - after;
    scratch.shortened = Some(Shortened {
        function: function.index,
        index: index as u32,
        start: offer.start,
        work,
        told,
    });
    told
}

impl FastScratch {
    /// The work that was really done, when Tier 2 counts `work`.
    #[inline(always)]
    pub(crate) fn settled(&mut self, work: usize) -> usize {
        match self.shortened.take() {
            Some(shortened) => shortened.really(work),
            None => work,
        }
    }
}

/// Puts an `Op::OfferLoop` in front of each loop that `takes` says native code
/// may take, given where it starts in the bytecode. Returns the offers, whose
/// places are in the ops. Only loops with calls or properties: one that
/// only calculates has an offer of its own, native code does not know arrays,
/// and Tier 2 has the end of one that only counts at once.
pub(crate) fn insert(
    ops: &mut Vec<FastOp>,
    bc_ip: &mut Vec<u32>,
    bc_to_fast: &mut [u16],
    local_count: u8,
    takes: impl Fn(usize) -> bool,
) -> Vec<LoopOffer> {
    // Where each loop starts, and the last jump back to there: `continue` can
    // be another one before it.
    let mut loops: Vec<(usize, usize)> = Vec::new();
    for (end, op) in ops.iter().enumerate() {
        let Some(start) = fast_op_branch_target(*op).filter(|&start| start <= end) else {
            continue;
        };
        match loops.iter_mut().find(|known| known.0 == start) {
            Some(known) => known.1 = end,
            None => loops.push((start, end)),
        }
    }
    loops.sort_unstable();
    // The innermost only: one that starts inside another makes that one outer.
    let all = loops.clone();
    loops.retain(|&(start, end)| {
        !all.iter().any(|&(other, _)| other > start && other <= end)
            && ops[start..=end].iter().any(|op| calls(op.op))
            && !ops[start..=end].iter().any(|op| op.op == Op::Deopt)
            && !only_counts(&ops[start..=end], local_count)
            && takes(bc_ip[start] as usize)
    });
    if loops.is_empty() || ops.len() + loops.len() >= 32_767 {
        return Vec::new();
    }

    // The op to stand in front of: the first of the loop, or the jump over it
    // to the condition at its end.
    let fronts: Vec<usize> = loops
        .iter()
        .map(|&(start, end)| match start.checked_sub(1) {
            Some(before)
                if ops[before].op == Op::Jump
                    && (start..=end).contains(&(ops[before].imm as usize)) =>
            {
                before
            }
            _ => start,
        })
        .collect();
    let mut moved = Vec::with_capacity(ops.len() + 1);
    let mut new_ops = Vec::with_capacity(ops.len() + loops.len());
    let mut new_bc_ip = Vec::with_capacity(ops.len() + loops.len());
    let mut offers = Vec::with_capacity(loops.len());
    for (at, &op) in ops.iter().enumerate() {
        if fronts.get(offers.len()) == Some(&at) {
            let end = loops[offers.len()].1;
            let counter = Counter::of(ops[end]);
            let (counts, limit) = match &counter {
                Some(Counter {
                    register,
                    limit_register: Some(limit),
                    down: false,
                    ..
                }) => (*register, *limit),
                _ => (NO_REGISTER, 0),
            };
            let index = offers.len();
            new_ops.push(FastOp::new(
                Op::OfferLoop,
                OFFER_CALLS,
                counts,
                limit,
                index as i32,
            ));
            new_bc_ip.push(bc_ip[at]);
            offers.push(LoopOffer::new(bc_ip[loops[index].0], counter));
        }
        moved.push(new_ops.len());
        new_ops.push(op);
        new_bc_ip.push(bc_ip[at]);
    }
    moved.push(new_ops.len());

    for (at, op) in ops.iter().enumerate() {
        let Some(target) = fast_op_branch_target(*op) else {
            continue;
        };
        let Some(&to) = moved.get(target) else {
            continue;
        };
        // A jump to the loop from outside comes by the offer, and one to its
        // next round does not.
        let offered = fronts
            .iter()
            .position(|&front| front == target)
            .is_some_and(|index| !(loops[index].0..=loops[index].1).contains(&at));
        super::lower::set_fast_op_target(&mut new_ops[moved[at]], to - usize::from(offered));
    }
    for slot in bc_to_fast.iter_mut().filter(|slot| **slot != u16::MAX) {
        if let Some(&to) = moved.get(*slot as usize) {
            *slot = to as u16;
        }
    }
    *ops = new_ops;
    *bc_ip = new_bc_ip;
    offers
}

/// Calls and properties, which the kernels for loops over numbers and arrays
/// do not take.
fn calls(op: Op) -> bool {
    matches!(
        op,
        Op::CallSelf1
            | Op::CallSelf2
            | Op::CallNoop
            | Op::CallFast
            | Op::CallMethod
            | Op::CallStatic
            | Op::FetchProp
            | Op::PropAddAssign
            | Op::AssignProp
            | Op::IncDecProp
            | Op::NewObj0
            | Op::BeginNew
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fast_tier::{CMP_LT, TAG_FLOAT};

    fn op(op: Op, a: u8, imm: i32) -> FastOp {
        FastOp::new(op, a, 0, 0, imm)
    }

    /// An op and where it jumps to.
    type Placed = (Op, Option<usize>);

    /// The ops that `insert` makes of `ops`, each from the bytecode at its
    /// own position, with where each jump goes.
    fn inserted(ops: &[FastOp]) -> (Vec<Placed>, Vec<u32>, Vec<u16>, Vec<u32>) {
        let mut ops = ops.to_vec();
        let mut bc_ip: Vec<u32> = (0..ops.len() as u32).collect();
        let mut bc_to_fast: Vec<u16> = (0..ops.len() as u16).collect();
        let offers = insert(&mut ops, &mut bc_ip, &mut bc_to_fast, 1, |_| true);
        let ops = ops.iter().map(|&op| (op.op, fast_op_branch_target(op)));
        let starts = offers.iter().map(|offer| offer.start).collect();
        (ops.collect(), bc_ip, bc_to_fast, starts)
    }

    const BACK: u8 = 0x10 | CMP_LT;

    #[test]
    fn an_offer_stands_before_the_jump_to_the_condition() {
        let (ops, bc_ip, bc_to_fast, starts) = inserted(&[
            op(Op::LoadInt, 0, 0),
            op(Op::Jump, 0, 3),
            op(Op::CallFast, 1, 0),
            op(Op::BranchCmp, BACK, 2),
            op(Op::ReturnReg, 0, 0),
        ]);
        let expected = [
            (Op::LoadInt, None),
            (Op::OfferLoop, None),
            (Op::Jump, Some(4)),
            (Op::CallFast, None),
            (Op::BranchCmp, Some(3)),
            (Op::ReturnReg, None),
        ];
        assert_eq!(ops, expected);
        assert_eq!(bc_ip, [0, 1, 1, 2, 3, 4]);
        assert_eq!(bc_to_fast, [0, 2, 3, 4, 5]);
        assert_eq!(starts, [2]);
    }

    #[test]
    fn a_jump_from_outside_comes_by_the_offer_and_the_next_round_does_not() {
        let (ops, _, bc_to_fast, starts) = inserted(&[
            op(Op::JumpIf, 0, 2),
            op(Op::LoadInt, 0, 0),
            op(Op::CallFast, 1, 0),
            op(Op::BranchCmp, BACK, 2),
            op(Op::JumpIf, 0, 2),
            op(Op::ReturnReg, 0, 0),
        ]);
        let expected = [
            (Op::JumpIf, Some(2)),
            (Op::LoadInt, None),
            (Op::OfferLoop, None),
            (Op::CallFast, None),
            (Op::BranchCmp, Some(3)),
            (Op::JumpIf, Some(3)),
            (Op::ReturnReg, None),
        ];
        assert_eq!(ops, expected);
        assert_eq!(bc_to_fast, [0, 1, 3, 4, 5, 6]);
        assert_eq!(starts, [2]);
    }

    #[test]
    fn only_innermost_loops_with_calls_that_tier_2_runs_get_an_offer() {
        let outer = [
            op(Op::CallFast, 1, 0),
            op(Op::LoadInt, 0, 0),
            op(Op::BranchCmp, BACK, 1),
            op(Op::BranchCmp, BACK, 0),
        ];
        assert_eq!(inserted(&outer).3, [0u32; 0]);
        let inner = [
            op(Op::LoadInt, 0, 0),
            op(Op::CallFast, 1, 0),
            op(Op::BranchCmp, BACK, 1),
            op(Op::BranchCmp, BACK, 0),
        ];
        assert_eq!(inserted(&inner).3, [1]);
        let counts = [op(Op::CallNoop, 1, 0), op(Op::IncLoopLtImm, 0, 0)];
        assert_eq!(inserted(&counts).3, [0u32; 0]);
        // The first jump back of the outer loop is a `continue`.
        let continues = [
            op(Op::CallFast, 1, 0),
            op(Op::JumpIf, 0, 0),
            op(Op::CallFast, 1, 0),
            op(Op::BranchCmp, BACK, 2),
            op(Op::BranchCmp, BACK, 0),
        ];
        assert_eq!(inserted(&continues).3, [2]);
        let left = [
            op(Op::CallFast, 1, 0),
            op(Op::Deopt, 0, 0),
            op(Op::BranchCmp, BACK, 0),
        ];
        assert_eq!(inserted(&left).3, [0u32; 0]);
    }

    #[test]
    fn a_counter_says_how_many_rounds_are_left() {
        let (mut t, mut v): (Tags, Bits) = ([TAG_INT; _], [0; _]);
        (v[1], v[2]) = (3, 10);
        let left = |latch: Op, imm: i32, t: &Tags, v: &Bits| {
            let latch = FastOp::new(latch, 1, 2, 0, imm);
            Counter::of(latch).unwrap().rounds_left(t, v)
        };
        assert_eq!(left(Op::IncLoopLtReg, 0, &t, &v), 7);
        assert_eq!(left(Op::IncLoopLeReg, 0, &t, &v), 8);
        assert_eq!(left(Op::IncLoopLtImm, 5, &t, &v), 2);
        assert_eq!(left(Op::DecLoopGtImm, 0, &t, &v), 3);
        assert_eq!(left(Op::DecLoopGeImm, 0, &t, &v), 4);
        assert!(left(Op::DecLoopGtReg, 0, &t, &v) < 0);
        v[2] = i64::MIN as u64;
        assert!(left(Op::IncLoopLtReg, 0, &t, &v) < 0);
        t[2] = TAG_FLOAT;
        assert_eq!(left(Op::IncLoopLtReg, 0, &t, &v), UNKNOWN);
        assert!(Counter::of(op(Op::BranchCmp, BACK, 0)).is_none());
    }

    #[test]
    fn a_short_time_in_native_code_takes_the_trust_away() {
        let offer = LoopOffer::new(0, None);
        assert_eq!(offer.stop_after(UNKNOWN), Some(OFFER_AFTER));
        offer.done(true, true);
        assert_eq!(offer.stop_after(UNKNOWN), Some(1));
        offer.done(true, false);
        assert_eq!(offer.stop_after(UNKNOWN), Some(OFFER_AFTER));
        // A refusal says nothing about how long the loop is.
        offer.done(true, true);
        offer.done(true, true);
        offer.done(false, false);
        assert_eq!(offer.stop_after(UNKNOWN), Some(1));
    }

    #[test]
    fn a_loop_that_counts_is_trusted_after_enough_rounds() {
        let offer = LoopOffer::new(0, None);
        assert_eq!(offer.stop_after(WORTH_CALLS as i64), None);
        assert_eq!(offer.stop_after(600), None);
        assert_eq!(offer.stop_after(600), Some(1));
        offer.done(true, false);
        assert_eq!(offer.stop_after(40), None);
        assert_eq!(offer.stop_after(600), Some(OFFER_AFTER));
        assert_eq!(LoopOffer::new(0, None).stop_after(5000), Some(1));
    }

    #[test]
    fn a_loop_that_is_short_again_and_again_rests() {
        let offer = LoopOffer::new(0, None);
        let rest = || offer.rest.load(Ordering::Relaxed);
        for _ in 0..4 {
            offer.missed();
        }
        assert_eq!(rest(), 0);
        offer.missed();
        assert_eq!(rest(), 1);
        for _ in 0..300 {
            offer.missed();
        }
        assert_eq!(rest(), LONGEST_REST);
        // It passes by for that long, and then it is looked at once.
        let (t, v): (Tags, Bits) = ([TAG_INT; _], [0; _]);
        let offers = [offer];
        let op = FastOp::new(Op::OfferLoop, OFFER_CALLS, NO_REGISTER, 0, 0);
        for _ in 0..LONGEST_REST {
            assert!(passes_by(&offers, op, &t, &v));
        }
        assert!(!passes_by(&offers, op, &t, &v));
        let [offer] = offers;
        offer.done(true, true);
        offer.missed();
        assert!(!offer.rests());
    }

    #[test]
    fn a_loop_that_counts_passes_by_when_few_rounds_are_left() {
        let op = FastOp::new(Op::OfferLoop, OFFER_CALLS, 1, 2, 0);
        let (mut t, mut v): (Tags, Bits) = ([TAG_INT; _], [0; _]);
        v[2] = WORTH_CALLS as u64 - 1;
        assert!(passes_by(&[], op, &t, &v));
        v[2] += 1;
        assert!(!passes_by(&[], op, &t, &v));
        // The bits of a float say nothing about the rounds.
        (v[1], v[2]) = (0, 3);
        for float in [1, 2] {
            t[float] = TAG_FLOAT;
            assert!(!passes_by(&[], op, &t, &v));
            t[float] = TAG_INT;
        }
    }

    #[test]
    fn a_shorter_slice_does_not_change_the_work() {
        let shortened = Shortened {
            function: FunctionIndex(0),
            index: 0,
            start: 0,
            work: 500,
            told: YIELD_AFTER_STEPS - OFFER_AFTER,
        };
        assert_eq!(shortened.really(YIELD_AFTER_STEPS - OFFER_AFTER), 500);
        assert_eq!(shortened.really(YIELD_AFTER_STEPS - 10), 554);
        assert_eq!(shortened.really(YIELD_AFTER_STEPS), 500 + OFFER_AFTER);
    }
}
