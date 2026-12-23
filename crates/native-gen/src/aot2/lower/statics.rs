//! Static variables a function writes.
//!
//! ```php
//! static $cache = [];
//! if (isset($cache[$key])) {     // read through a copy
//!     return $cache[$key];
//! }
//! return $cache[$key] = make();  // the interpreter's, with the reference
//! ```
//!
//! The local is a reference to a value that outlives the call, and a call in
//! between can change it. So each instruction that reads the variable gets a
//! new copy, and the first one that writes it leaves. A frame made for the
//! interpreter gets the reference in place of the copy, wherever it leaves.

use phera_bytecode::facts::SoundMask;
use phera_bytecode::{Instruction as I, PathBase, Reg, StaticId};

use super::{Body, Mode, Next, Slot, State};
use crate::aot2::flow::{self, Kind, Step};

/// A local bound to a static variable that the function also writes.
#[derive(Debug, Clone)]
pub(super) struct WrittenStatic {
    local: usize,
    variable: StaticId,
    /// The steps that write it or make another reference to it.
    writes: Vec<usize>,
}

impl WrittenStatic {
    /// The register and the variable, for the function's table.
    pub(super) fn row(&self) -> (u16, u16) {
        (self.local as u16, self.variable.0)
    }
}

impl Body<'_> {
    /// Finds the static variables whose writes can be left to the
    /// interpreter.
    pub(super) fn written_statics(&self) -> Vec<WrittenStatic> {
        if self.mode != Mode::Body || self.f.dynamic_scope {
            return Vec::new();
        }
        let bound = self.f.instructions.iter().filter_map(|&op| match op {
            I::BindStatic {
                local, variable, ..
            } => Some((local, variable)),
            _ => None,
        });
        bound
            .clone()
            .filter(|&(local, _)| bound.clone().filter(|it| it.0 == local).count() == 1)
            .filter(|&(local, _)| local.index() >= self.f.parameters.len())
            .filter_map(|(local, variable)| {
                let steps = &self.flow.steps;
                let step = |&pc: &usize| steps.iter().position(|step| step.at as usize == pc);
                let writes = self.writes_of(local);
                let writes: Vec<usize> = writes.iter().map(step).collect::<Option<_>>()?;
                let binds = |step: &Step| {
                    matches!(step.kind, Kind::Op(I::BindStatic { local: it, .. }) if it == local)
                };
                let bound = steps.iter().position(binds)?;
                // Where it is another variable first, one slot is both.
                let first = *writes.iter().min()?;
                let again = steps[bound..].iter().any(|step| {
                    let target = flow::target(step.kind).and_then(|it| self.flow.step_at(it));
                    target.is_some_and(|target| target <= bound)
                });
                if first < bound || again || self.is_sent(local) {
                    return None;
                }
                Some(WrittenStatic {
                    local: local.index(),
                    variable,
                    writes,
                })
            })
            .collect()
    }

    /// Whether the variable is an argument: compiled code copies that when
    /// it calls, which can be after a nested call changed the variable.
    fn is_sent(&self, local: Reg) -> bool {
        self.f.instructions.iter().any(|&op| match op {
            I::SendLocal { local: sent } => sent == local,
            I::SendPath { path } => self.f.paths[path.index()].base == PathBase::Register(local),
            _ => false,
        })
    }

    pub(super) fn is_written_static(&self, local: Reg) -> bool {
        self.statics.iter().any(|it| it.local == local.index())
    }

    /// What has to happen to static variables before step `index`: `Some`
    /// when nothing of this body comes after it.
    pub(super) fn statics_before(&mut self, state: &mut State, index: usize) -> Option<Next> {
        for at in 0..self.statics.len() {
            let WrittenStatic {
                local,
                variable,
                ref writes,
            } = self.statics[at];
            let slot = state[local];
            if slot == Slot::UNDEF || slot == Slot::EMPTY {
                continue;
            }
            let is_write = writes.contains(&index);
            if !is_write && !self.reads_slot(index, local) {
                continue;
            }
            // Not bound on every way here.
            if slot.may_be(SoundMask::UNDEF) {
                self.failure = Some(super::SkipReason::Unsupported(self.pc()));
                return Some(Next::Ends);
            }
            if is_write {
                return Some(self.abandon(state));
            }
            let text = format!("rt.static_variable({}, {})", self.func(), variable.0);
            self.helper(state, local, Slot::VALUE, &text, &[], &[]);
        }
        None
    }

    fn reads_slot(&self, index: usize, local: usize) -> bool {
        let mut row = vec![0; self.flow.slots.div_ceil(64)];
        self.flow.reads(self.f, index, &mut row);
        let clears = matches!(
            self.flow.steps[index].kind,
            Kind::Op(I::Clear { .. } | I::ClearSet { .. })
        );
        !clears && row[local / 64] >> (local % 64) & 1 != 0
    }
}
