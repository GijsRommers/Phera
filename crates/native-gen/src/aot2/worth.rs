//! What a body gains over the code it replaces.
//!
//! Compiled code is fast while execution stays in it: unboxed numbers, direct
//! calls, no fetch per instruction. Where a body hands over to the rest of the
//! VM, frames are written, values change their form, and references are counted
//! twice; one such crossing costs what a hundred instructions save. A program
//! that mostly moves objects between library functions crosses all the time,
//! and is slower compiled than not. So every body has to earn its crossings:
//!
//! ```text
//! gain = runs * (saved - tolls + calls to other bodies - calls to functions without one)
//!        - entries from outside * ENTRY
//! ```
//!
//! Bodies that call each other are judged together: a small one that loses a
//! little may be what saves its callers a crossing. From all candidates, those
//! leave whose loss is larger than what their callers would lose without
//! them, then the groups that lose in total, until neither is left.
//!
//! This is for builds without a profile. With one, only the functions Tier 2
//! has a kernel for are judged here, and the rest is taken by how often it
//! ran: on Laravel that gained far more than any setting of these numbers.

use std::collections::BTreeMap;

use phera_bytecode::facts::FunctionRef;

use super::Place;

/// Cycles saved by an instruction that is compiled: its fetch and dispatch,
/// and the tag tests of its operands.
const STEP: i64 = 8;
/// The same where Tier 2 runs the function: its fetch is cheaper, and it
/// keeps numbers unboxed too. So the generic operators here cost extra.
const KERNEL_STEP: i64 = 3;
const GENERIC: i64 = 12;
const GENERICS: &[&str] = &[
    "add",
    "subtract",
    "multiply",
    "equal",
    "not_equal",
    "less",
    "less_equal",
    "greater",
    "greater_equal",
    "inc_dec",
    "truthy",
    "binary",
    "dim",
    "peek_dim",
    "array_push",
    "array_set",
    "array_fill",
    "write_dims",
];
/// A call that stays in compiled code, against a frame of the interpreter.
const CALL: i64 = 50;
/// A call to a function without a body: the waiting bodies get frames, and
/// the arguments and the result change their form.
const CALL_OUT: i64 = 600;
/// The interpreter entering a body.
const ENTRY: i64 = 300;
/// What an entry the profile saw has to save. A profile says how often a
/// function ran, but not how often its loops went round, and a guess of
/// [`ROUNDS`] makes every short loop look good.
const SEEN_ENTRY: i64 = 1500;
/// How often a loop is expected to go round.
const ROUNDS: i64 = 8;
/// How often a body that starts at a loop is expected to run. It is entered
/// when the interpreter has gone round for a while, so what is certain is
/// that there are more turns than [`ROUNDS`].
const LOOPS: i64 = 8;
/// Deeper loops count no more than this deep.
const DEEPEST: u32 = 4;
/// No body runs more often than this, whatever recursion says.
const MOST_RUNS: i64 = 1 << 30;

/// Cycles a helper call takes beyond the same work in the interpreter.
const TOLLS: &[(&str, i64)] = &[
    ("bridge", 900),
    ("slow_method", CALL_OUT),
    ("slow_named", CALL_OUT),
    ("slow_function", CALL_OUT),
    ("slow_body", CALL_OUT),
    ("slow_static", CALL_OUT),
    ("slow_value", CALL_OUT),
    ("slow_construct", CALL_OUT),
    ("slow_clone", 200),
    // A native that needs a frame, or writes to its arguments.
    ("slow_refs", 250),
    ("spread", 100),
    ("can_call_method", 20),
    ("can_call_named", 40),
    ("can_call_static", 40),
    ("class_loaded", 4),
    ("can_call_value", 20),
    ("instantiate", 20),
    ("static_prop", 20),
    ("write_static_prop", 20),
    ("peek_static_prop", 20),
    ("class_constant", 15),
    ("class_constant_of", 15),
    ("type_matches", 10),
    ("binary", 10),
    ("compare", 10),
    ("concat", 10),
    ("dim", 10),
    ("read_prop_slot", 5),
];

/// Where a step's other way begins: what follows runs when the fast way
/// declined.
pub const DECLINED: &str = "// declined";

/// Marks a call of a native, which needs no frame but does have to see the
/// arguments in the runtime's form.
pub const NATIVE: &str = "// native";
const NATIVE_CALL: i64 = 100;

/// Marks one that answers without a frame unless its arguments are unusual.
pub const TRIED: &str = "// tried";
const TRIED_CALL: i64 = 10;

/// One run of a block in each run of the body, as runs are counted.
pub const ONCE: i64 = 64;

/// How often a block runs that is in `depth` loops and in `share` of
/// [`ONCE`] runs of what is around it.
pub fn runs(depth: u32, share: i64) -> i64 {
    ROUNDS.pow(depth.min(DEEPEST)) * share
}

/// What one run of a body is expected to gain, its calls to functions of the
/// program apart.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Worth {
    /// In 1/64ths of a cycle.
    saved: i64,
    /// How often a run calls other functions, in 1/64ths.
    calls: BTreeMap<FunctionRef, i64>,
}

impl Worth {
    /// Adds an instruction that runs `runs` times ([`runs`]), of `kernel` if
    /// Tier 2 has one for the function: its generated text, and the bodies
    /// it may call directly, of which a run calls one. `None`: it calls none.
    /// None of them at all are functions that are in line.
    pub fn step(
        &mut self,
        (runs, kernel): (i64, Option<FunctionRef>),
        text: &str,
        targets: Option<&[FunctionRef]>,
    ) {
        // A call the arms nearly always cover.
        let toll = if targets.is_none() { toll(text) } else { 0 };
        let step = if kernel.is_some() {
            let generic = called(text).filter(|name| GENERICS.contains(name)).count();
            KERNEL_STEP - GENERIC * generic as i64
        } else {
            STEP
        };
        self.saved += runs * (step - toll);
        let targets = targets.unwrap_or_default();
        // Tier 2 makes its recursive calls without a frame as well.
        for &target in targets.iter().filter(|&&target| kernel != Some(target)) {
            *self.calls.entry(target).or_default() += runs / targets.len() as i64;
        }
    }

    pub fn add(&mut self, other: Self) {
        self.saved += other.saved;
        for (target, count) in other.calls {
            *self.calls.entry(target).or_default() += count;
        }
    }
}

fn toll(text: &str) -> i64 {
    let text = text.split(DECLINED).next().unwrap_or_default();
    if text.contains(NATIVE) {
        return NATIVE_CALL;
    }
    if text.contains(TRIED) {
        return TRIED_CALL;
    }
    called(text)
        .filter_map(|name| TOLLS.iter().find(|(helper, _)| *helper == name))
        .map(|&(_, toll)| toll)
        .sum()
}

/// The names in front of an opening parenthesis.
fn called(text: &str) -> impl Iterator<Item = &str> {
    let is_name = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_';
    text.match_indices('(').map(move |(at, _)| {
        let before = text.as_bytes()[..at]
            .iter()
            .rposition(|&byte| !is_name(byte));
        &text[before.map_or(0, |before| before + 1)..at]
    })
}

/// The candidates worth compiling together, and what would be lost without
/// each. `runs` says how often each was called in a profile;
/// without one, everything is called once from outside.
pub fn worthwhile(
    candidates: &[(Place, &Worth)],
    runs: Option<&dyn Fn(FunctionRef) -> i64>,
) -> Vec<(usize, i64)> {
    let mut kept: Vec<usize> = (0..candidates.len()).collect();
    loop {
        let members: Vec<_> = kept.iter().map(|&index| candidates[index]).collect();
        let set = Set::new(&members, runs);
        let values = set.values();
        let mut stays: Vec<bool> = values.iter().map(|&value| value > 0).collect();
        if stays.iter().all(|&stays| stays) {
            stays = set.in_gaining_group();
        }
        if stays.iter().all(|&stays| stays) {
            return kept.into_iter().zip(values).collect();
        }
        let mut stays = stays.into_iter();
        kept.retain(|_| stays.next().unwrap_or(false));
    }
}

/// Candidates that are all compiled.
struct Set {
    /// By member: the members it calls.
    callees: Vec<Vec<usize>>,
    /// How often the others call it.
    inner: Vec<i64>,
    gains: Vec<i64>,
}

impl Set {
    fn new(members: &[(Place, &Worth)], runs: Option<&dyn Fn(FunctionRef) -> i64>) -> Self {
        let number: BTreeMap<FunctionRef, usize> = members
            .iter()
            .enumerate()
            .filter(|(_, ((_, start), _))| start.is_none())
            .map(|(at, &((function, _), _))| (function, at))
            .collect();
        // A profile has counted the calls between the bodies already. Else
        // they add to the runs of the callee, from caller to callee a few
        // times over, which is enough for the order.
        let mut inner = vec![0_i64; members.len()];
        let from_outside: Vec<i64> = members
            .iter()
            .map(|&((function, start), _)| match (runs, start) {
                (Some(runs), _) => runs(function),
                (None, Some(_)) => LOOPS,
                (None, None) => 1,
            })
            .collect();
        let mut ran = from_outside.clone();
        for _ in 0..if runs.is_some() { 1 } else { 6 } {
            inner.fill(0);
            for (&(_, worth), &ran) in members.iter().zip(&ran) {
                for (target, count) in &worth.calls {
                    if let Some(&callee) = number.get(target) {
                        let calls = ran.saturating_mul(*count) / ONCE;
                        inner[callee] = inner[callee].saturating_add(calls).min(MOST_RUNS);
                    }
                }
            }
            if runs.is_none() {
                for ((ran, inner), first) in ran.iter_mut().zip(&inner).zip(&from_outside) {
                    *ran = (first + inner).min(MOST_RUNS);
                }
            }
        }
        let gain = |(at, &(_, worth)): (usize, &(Place, &Worth))| {
            let calls = worth.calls.iter().map(|(target, count)| {
                let inside = number.contains_key(target);
                count * if inside { CALL } else { -CALL_OUT }
            });
            let entries = match runs {
                Some(_) => (ran[at] - inner[at]).max(0).saturating_mul(SEEN_ENTRY),
                None => ENTRY,
            };
            ran[at].saturating_mul(worth.saved + calls.sum::<i64>()) / ONCE - entries
        };
        Self {
            gains: members.iter().enumerate().map(gain).collect(),
            callees: members
                .iter()
                .map(|(_, worth)| {
                    let callees = worth.calls.keys();
                    callees.filter_map(|at| number.get(at).copied()).collect()
                })
                .collect(),
            inner,
        }
    }

    /// By member: what the set would lose without it, with the calls it gets
    /// turned into calls out.
    fn values(&self) -> Vec<i64> {
        let callers = self.inner.iter().map(|calls| calls * (CALL + CALL_OUT));
        let own = self.gains.iter().zip(callers);
        own.map(|(gain, callers)| gain.saturating_add(callers))
            .collect()
    }

    /// By member: the ones it is connected to by calls gain something in
    /// total.
    fn in_gaining_group(&self) -> Vec<bool> {
        let mut group: Vec<usize> = (0..self.gains.len()).collect();
        let root = |group: &[usize], mut at: usize| {
            while group[at] != at {
                at = group[at];
            }
            at
        };
        for (caller, callees) in self.callees.iter().enumerate() {
            for &callee in callees {
                let (a, b) = (root(&group, caller), root(&group, callee));
                group[a.max(b)] = a.min(b);
            }
        }
        let mut totals = vec![0_i64; group.len()];
        for (at, gain) in self.gains.iter().enumerate() {
            let total = &mut totals[root(&group, at)];
            *total = total.saturating_add(*gain);
        }
        (0..group.len())
            .map(|at| totals[root(&group, at)] > 0)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use phera_bytecode::facts::UnitRef;

    use super::*;

    const fn function(function: u32) -> FunctionRef {
        FunctionRef {
            unit: UnitRef(0),
            function,
        }
    }

    fn arithmetic(steps: usize, depth: u32) -> Worth {
        let mut worth = Worth::default();
        for _ in 0..steps {
            worth.step((runs(depth, ONCE), None), "r1 = r1.wrapping_add(1);", None);
        }
        worth
    }

    fn bodies<'a>(candidates: &[(FunctionRef, &'a Worth)]) -> Vec<(Place, &'a Worth)> {
        let places = candidates.iter();
        places
            .map(|&(function, worth)| ((function, None), worth))
            .collect()
    }

    fn kept(candidates: &[(FunctionRef, &Worth)]) -> Vec<usize> {
        let kept = worthwhile(&bodies(candidates), None);
        kept.into_iter().map(|(index, _)| index).collect()
    }

    #[test]
    fn a_loop_is_worth_entering_and_a_getter_is_not() {
        let (long, short) = (arithmetic(10, 1), arithmetic(3, 0));
        assert_eq!(kept(&[(function(1), &long), (function(2), &short)]), [0]);
    }

    #[test]
    fn a_small_function_is_worth_it_where_a_body_calls_it() {
        let mut caller = arithmetic(2, 1);
        caller.step(
            (runs(1, ONCE), None),
            "aot2_u0_f2_a0(rt, 0)",
            Some(&[function(2)]),
        );
        let small = arithmetic(6, 0);
        assert_eq!(
            kept(&[(function(1), &caller), (function(2), &small)]),
            [0, 1]
        );
    }

    #[test]
    fn losers_take_their_callers_along() {
        let mut caller = arithmetic(10, 1);
        caller.step(
            (runs(1, ONCE), None),
            "aot2_u0_f2_a0(rt, 0)",
            Some(&[function(2)]),
        );
        let mut callee = arithmetic(4, 0);
        callee.step((runs(0, ONCE), None), "bridge(rt, &F, 0)", None);
        assert!(kept(&[(function(1), &caller), (function(2), &callee)]).is_empty());
    }

    #[test]
    fn a_profile_tells_entries_from_calls_between_bodies() {
        let mut caller = arithmetic(200, 0);
        caller.step(
            (runs(0, ONCE), None),
            "aot2_u0_f2_a0(rt, 0)",
            Some(&[function(2)]),
        );
        let callee = arithmetic(6, 0);
        let candidates = bodies(&[(function(1), &caller), (function(2), &callee)]);
        let same = |_| 100;
        let mostly_outside = |at: FunctionRef| if at.function == 2 { 10_000 } else { 100 };
        assert_eq!(worthwhile(&candidates, Some(&same)).len(), 2);
        assert!(worthwhile(&candidates, Some(&mostly_outside)).is_empty());
    }

    #[test]
    fn a_loop_entered_on_its_own_brings_its_callees_along() {
        let mut around = arithmetic(2, 1);
        around.step(
            (runs(1, ONCE), None),
            "aot2_u0_f2_a0(rt, 0)",
            Some(&[function(2)]),
        );
        let callee = arithmetic(6, 0);
        let main = ((function(0), Some(9)), &around);
        let kept = worthwhile(&[main, ((function(2), None), &callee)], None);
        assert_eq!(kept.len(), 2);
        assert!(worthwhile(&[((function(2), None), &callee)], None).is_empty());
    }

    #[test]
    fn tier_two_keeps_loops_over_values_of_unknown_type() {
        let mut worth = Worth::default();
        for _ in 0..5 {
            worth.step(
                (runs(1, ONCE), Some(function(1))),
                "let t1 = add(rt, r1, r2);",
                None,
            );
        }
        assert!(kept(&[(function(1), &worth)]).is_empty());
        let mut typed = Worth::default();
        for _ in 0..20 {
            typed.step((runs(1, ONCE), Some(function(1))), "i1 = i2 + i3;", None);
        }
        assert_eq!(kept(&[(function(1), &typed)]), [0]);
    }

    #[test]
    fn a_small_loser_stays_for_its_caller() {
        let mut caller = arithmetic(20, 1);
        caller.step(
            (runs(1, ONCE), None),
            "aot2_u0_f2_a0(rt, 0)",
            Some(&[function(2)]),
        );
        let getter = arithmetic(1, 0);
        let pair = [(function(1), &caller), (function(2), &getter)];
        assert_eq!(kept(&pair), [0, 1]);
        assert!(kept(&pair[1..]).is_empty());
    }

    #[test]
    fn what_runs_after_a_decline_costs_nothing() {
        assert_eq!(toll("rt.binary(a, b); // declined\n bridge(rt)"), 10);
        assert_eq!(toll("slow_refs(rt, &F) + unknown_bridge(1)"), 250);
    }
}
