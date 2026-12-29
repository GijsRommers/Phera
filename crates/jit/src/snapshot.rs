//! Drive native foreach bodies against a borrowed, immutable array snapshot.
//! No VM cursor or register is changed until the whole prefix is committed.

use super::{Code, I, Layout, REGS, UNDEF, Window, duplicate_for_return};
use phera_value::{PhpArray, Value};

#[derive(Clone, Copy)]
pub struct Snapshot<'a> {
    pub array: &'a PhpArray,
    pub next: usize,
    /// The VM found a Tier 2 candidate, independently of native entry.
    pub tier_two: bool,
}

pub(super) struct Iteration {
    start: usize,
    keyed: bool,
    pub(super) backedge: Option<usize>,
}

impl Iteration {
    pub fn new(code: &Code, start: usize, end: usize) -> Self {
        Self {
            start,
            keyed: matches!(code[start], I::IterNextKeyed { .. }),
            backedge: matches!(code.get(end), Some(I::Jump { target }) if target.index() == start)
                .then_some(end),
        }
    }

    /// The only allowed body instructions produce scalars. Each counted
    /// value stays in its own destination until the next successful round.
    /// A missing slot marks exhaustion, distinct from a PHP null element.
    fn stage(&self, window: &mut Window, snapshot: Snapshot<'_>) -> Option<usize> {
        let entry = if self.keyed {
            snapshot
                .array
                .live_entry(snapshot.next)
                .map(|(i, k, v)| (i, Some(Value::from(k)), v))
        } else {
            snapshot
                .array
                .live_value(snapshot.next)
                .map(|(i, v)| (i, None, v))
        };
        let Some((i, key, value)) = entry else {
            window.tags[REGS] = UNDEF;
            return Some(usize::MAX);
        };
        // A reference declines before overwriting either retained owner.
        window.stage(0, duplicate_for_return(value)?)?;
        if let Some(key) = key {
            window.stage(1, key)?;
        }
        Some(i + 1)
    }
}

impl Layout {
    /// Share the same cursor and work accounting between JIT and AOT.
    /// A body that reaches a plain jump back to this header can keep its
    /// register window. Every other exit returns the exact VM resume IP.
    pub(super) fn invoke(
        &self,
        window: &mut Window,
        snapshot: Option<Snapshot<'_>>,
        mut budget: u64,
        mut run: impl FnMut(&mut Window, u64) -> u64,
    ) -> Option<(u64, Option<usize>)> {
        let Some(iteration) = &self.iteration else {
            let result = run(window, budget);
            if result as u32 != 0
                && let Some(expr) = self.expression
                && matches!(expr.kind, super::expression::Kind::Concat)
            {
                expr.join(window, self.inputs.len())?;
            }
            return Some((result, None));
        };
        let mut snapshot = snapshot?;
        let resume =
            |budget: u64, next| Some(((budget << 32) | iteration.start as u64, Some(next)));
        loop {
            let Some(next) = iteration.stage(window, snapshot) else {
                return resume(budget, snapshot.next);
            };
            let result = run(window, budget);
            let ip = result as u32 as usize;
            if ip == iteration.start {
                return resume(budget, snapshot.next);
            }
            if iteration.backedge != Some(ip) || next == usize::MAX {
                return Some((result, Some(next)));
            }
            budget -= 1;
            if budget == 0 {
                return resume(0, next);
            }
            snapshot.next = next;
        }
    }
}
