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

use crate::calls::execution_loop::YIELD_AFTER_STEPS;
use crate::calls::prepared_call::CallKind;
use crate::code_table::FunctionIndex;
use crate::fast_tier::scalar_loop::{fast_op_branch_target, offer_scalar_loop, only_counts};
use crate::fast_tier::stack::{
    Bits, Entered, FastFrame, FastScratch, OFFER_AFTER, OfferPlace, Offered, Tags,
};
use crate::fast_tier::{FastExit, FastFunction, FastOp, HandOver, Op, TAG_INT};

/// In `FastOp::a` of [`Op::OfferLoop`]: an `EnterScalarLoop`, or a loop with calls.
pub(crate) const OFFER_NUMBERS: u8 = 0;
const OFFER_CALLS: u8 = 1;

/// Native code must run this many rounds of a loop with calls to be worth it.
/// Going in and out costs about 2,650 cycles, a round in Tier 2 at least 100.
pub(crate) const WORTH_CALLS: usize = 32;

/// A loop with calls that native code may go on with.
pub(crate) struct LoopOffer {
    hand_over: HandOver,
    /// The bytecode IP of the start of a round.
    start: u32,
    /// The op that ends each round, for a loop that counts.
    latch: Option<FastOp>,
}

impl LoopOffer {
    /// Whether native code `accepted` the loop and ran it for long.
    pub(crate) fn done(&self, accepted: bool) {
        self.hand_over.done(accepted);
    }

    /// How many rounds are left, when the loop counts to a limit.
    fn rounds_left(&self, t: &Tags, v: &Bits) -> Option<i64> {
        let latch = self.latch?;
        let int = |register: u8| {
            let register = register as usize;
            (t[register] == TAG_INT).then(|| v[register] as i64)
        };
        let at = int(latch.a)?;
        let limit = match latch.op {
            Op::IncLoopLtImm | Op::IncLoopLeImm | Op::DecLoopGtImm | Op::DecLoopGeImm => {
                i64::from(latch.imm)
            }
            _ => int(latch.b)?,
        };
        Some(match latch.op {
            Op::IncLoopLtImm | Op::IncLoopLtReg => limit.saturating_sub(at),
            Op::IncLoopLeImm | Op::IncLoopLeReg => limit.saturating_sub(at).saturating_add(1),
            Op::DecLoopGtImm | Op::DecLoopGtReg => at.saturating_sub(limit),
            _ => at.saturating_sub(limit).saturating_add(1),
        })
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
    /// The work that was done since the last yield, when Tier 2 was told
    /// [`TOLD`].
    work: usize,
}

/// The work that Tier 2 starts an offered loop with: it stops after
/// [`OFFER_AFTER`] rounds and calls.
const TOLD: usize = YIELD_AFTER_STEPS - OFFER_AFTER;

impl Shortened {
    /// The work that was really done, when Tier 2 counts `work`.
    fn really(self, work: usize) -> usize {
        self.work + work.saturating_sub(TOLD)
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

/// The `Op::OfferLoop` at `ip` of `function`, whose frame is `entered` and was
/// `called` by another. Returns where to go on and the work to go on with, or
/// `None` to stop at `ip`.
#[inline(never)]
pub(crate) fn offer_loop(
    function: &FastFunction,
    ip: usize,
    scratch: &mut FastScratch,
    (t, v): (&mut Tags, &mut Bits),
    mut work: usize,
    (entered, called): (Entered, Option<&FastFrame>),
) -> Option<(usize, usize)> {
    if let Some(shortened) = scratch.shortened.take() {
        work = shortened.really(work);
    }
    let op = function.ops[ip];
    if op.a == OFFER_NUMBERS {
        return offer_scalar_loop(function, ip, scratch, (t, v), work);
    }
    let index = op.imm as usize;
    let offer = &function.loop_offers[index];
    // The VM enters Tier 2 inside these frames only.
    let resumable = matches!(entered.kind(), CallKind::Function | CallKind::Method)
        && called.is_none_or(|call| {
            u16::from(call.passed) >= u16::from(function.required) + u16::from(function.optional)
        });
    let worth = (OFFER_AFTER + WORTH_CALLS) as i64;
    if scratch.offers
        && resumable
        && work < TOLD
        && offer.rounds_left(t, v).is_none_or(|rounds| rounds >= worth)
        && offer.hand_over.due()
    {
        scratch.shortened = Some(Shortened {
            function: function.index,
            index: index as u32,
            start: offer.start,
            work,
        });
        work = TOLD;
    }
    Some((ip + 1, work))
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
    // Where each loop starts and ends, the innermost only.
    let mut loops: Vec<(usize, usize)> = Vec::new();
    for (end, op) in ops.iter().enumerate() {
        let Some(start) = fast_op_branch_target(*op).filter(|&start| start <= end) else {
            continue;
        };
        match loops.last_mut() {
            Some(last) if last.0 == start => last.1 = end,
            Some(last) if last.0 > start => {}
            _ => loops.push((start, end)),
        }
    }
    // A later jump back to before a loop is that of a loop around it, which
    // is not in the list. One that starts inside another makes that one outer.
    let inner = loops.clone();
    loops.retain(|&(start, end)| {
        !inner
            .iter()
            .any(|&(other, _)| other > start && other <= end)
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
            new_ops.push(FastOp::new(
                Op::OfferLoop,
                OFFER_CALLS,
                0,
                0,
                offers.len() as i32,
            ));
            new_bc_ip.push(bc_ip[at]);
            offers.push(LoopOffer {
                hand_over: HandOver::default(),
                start: bc_ip[loops[offers.len()].0],
                latch: counts(ops[end].op).then_some(ops[end]),
            });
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

fn counts(op: Op) -> bool {
    matches!(
        op,
        Op::IncLoopLtImm
            | Op::IncLoopLeImm
            | Op::DecLoopGtImm
            | Op::DecLoopGeImm
            | Op::IncLoopLtReg
            | Op::IncLoopLeReg
            | Op::DecLoopGtReg
            | Op::DecLoopGeReg
    )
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
