//! Strings made of constants only.
//!
//! ```php
//! preg_match('/^' . self::WORD . '$/', $text);   // one string per request
//! ```
//!
//! PHP reads the constant and joins the parts each time. Nothing that can
//! happen in between changes the result, so a body asks for the string it
//! made the first time and makes it only once.

use phera_bytecode::{BinaryOp, Constant, Instruction as I, Reg};

use super::{Body, Mode, Next, Slot, State};
use crate::aot2::flow::Kind;

impl Body<'_> {
    /// The instructions from step `start` that join constants, if there are
    /// any: their last step, with everything up to there emitted.
    pub(super) fn joined_constants(&mut self, state: &mut State, start: usize) -> Option<usize> {
        if self.mode != Mode::Body {
            return None;
        }
        let (last, dst, written) = self.constant_chain(start)?;
        // Both ways into the code behind the chain leave only its result.
        for &slot in &written {
            self.release(state, slot);
        }
        let place = format!("{}, {}", self.func(), self.flow.steps[start].pc);
        let made = self.temp();
        self.line(&format!("let {made} = rt.joined({place});"));
        self.line(&format!("if {made}.is_undef() {{"));
        self.depth += 1;
        let outer = self.at;
        for step in start..=last {
            self.at = step;
            self.load_operands(state, step);
            if !matches!(self.step(state, step), Next::Continue) {
                self.failure = Some(super::SkipReason::Malformed);
            }
        }
        for &slot in &written {
            if slot != dst {
                self.release(state, slot);
            }
        }
        let bare = self.bare(state, dst);
        self.line(&format!("r{dst} = rt.join({place}, {bare});"));
        self.depth -= 1;
        self.line("} else {");
        self.depth += 1;
        self.line(&format!("r{dst} = {made};"));
        self.depth -= 1;
        self.line("}");
        self.at = outer;
        state[dst] = Slot {
            counted: false,
            owned: false,
            ..Slot::STRING
        };
        self.note_rep(dst, state[dst]);
        Some(last)
    }

    /// The last step of a chain, its result, and the registers it writes.
    fn constant_chain(&self, start: usize) -> Option<(usize, usize, Vec<usize>)> {
        let mut known: Vec<Reg> = Vec::new();
        let mut found = None;
        let mut reads_class = false;
        let mut index = start;
        while let Some(step) = self.flow.steps.get(index) {
            let Kind::Op(op) = step.kind else { break };
            let dst = match op {
                I::LoadConst { dst, constant, .. }
                    if matches!(
                        self.unit.constants.get(constant.index()),
                        Some(Constant::String(_))
                    ) =>
                {
                    dst
                }
                // `static::X` can be another constant on each call.
                I::FetchNamedClassConstant { dst, class, .. }
                    if self.class_word(class).is_none() =>
                {
                    reads_class = true;
                    dst
                }
                I::Binary {
                    op: BinaryOp::Concat,
                    dst,
                    lhs,
                    rhs,
                } if known.contains(&lhs) && known.contains(&rhs) => {
                    found = Some((index, dst, known.clone()));
                    dst
                }
                _ => break,
            };
            if !self.is_temp(dst.index()) {
                break;
            }
            if !known.contains(&dst) {
                known.push(dst);
            }
            if step.next != index + 1 || self.flow.is_start(step.next) {
                break;
            }
            index = step.next;
        }
        let (last, dst, mut written) = found.filter(|_| reads_class)?;
        if !written.contains(&dst) {
            written.push(dst);
        }
        let written: Vec<usize> = written.iter().map(|reg| reg.index()).collect();
        let next = self.flow.steps[last].next;
        let free = written
            .iter()
            .all(|&slot| slot == dst.index() || !self.flow.live.contains(next, slot));
        free.then(|| (last, dst.index(), written))
    }
}
