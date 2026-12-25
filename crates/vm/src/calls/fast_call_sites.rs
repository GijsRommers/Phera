//! The rest of a call that the loop has just prepared.
//!
//! ```php
//! $total = Money::add($amount, 2);   // InitStaticCall, SendLocal, LoadInt, SendValue, Call
//! $line = format_line($row, ', ');   // InitCall, SendLocal, SendConst, Call
//! $point = new Point($x, $this->y);  // New, SendLocal, SendPath, Call
//! ```
//!
//! A call is written out as the instruction that finds the callee, one
//! send per argument (after any code that computes it) and `Call`. The
//! loop leaves its inner loop for every one of them that is not a scalar
//! instruction. When the instruction that found a PHP callee has prepared
//! the call, the sends of arguments that need no code of their own (a
//! local, a literal, a property read) and the `Call` usually come straight
//! after it: [`Machine::continue_call`] runs them there, each by the
//! handler the loop has for it, in their order, at their own positions.
//! The first one that is anything else, or that needs the VM, is where the
//! loop goes on, as it would have anyway; a handler that answers that has
//! changed nothing. So PHP's order of finding the callee and evaluating the
//! arguments, every warning and every `try` range stay as they were.

use phera_bytecode::Instruction;
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};

use crate::fast::{ScalarStep, store, store_integer};

impl Machine<'_> {
    /// Resume argument processing after a computed argument. A rejected
    /// first send belongs to the outer dispatch, so it must return Slow.
    #[inline(never)]
    pub(super) fn resume_sends<const GUARDED: bool>(
        &mut self,
        position: &Position,
        instruction: Instruction,
        work: &mut usize,
    ) -> Step {
        let position = *position;
        if !GUARDED
            && self.runs_lean()
            && let Some((function, call)) = self.plain_php_call()
        {
            let first = Position {
                ip: position.ip - 1,
                ..position
            };
            self.work = *work;
            let step = self.fill_window(first, function, call, true);
            *work = self.work;
            return match step {
                Step::Done(ip) if ip == first.ip => Step::Slow,
                step => step,
            };
        }
        let step = match self.send_one(position, instruction) {
            Step::Slow => {
                let first = Position {
                    ip: position.ip - 1,
                    ..position
                };
                self.work = *work;
                let step = self.continue_wide::<GUARDED>(first, self.runs_lean());
                *work = self.work;
                return step;
            }
            step => step,
        };
        if !matches!(step, Step::Done(ip) if ip == position.ip) || !self.runs_lean() {
            return step;
        }
        self.work = *work;
        let done = self.continue_call::<GUARDED>(position, true);
        *work = self.work;
        done
    }

    /// One send to the innermost prepared call, of any kind. `position` is
    /// after the instruction; [`Step::Slow`] for one that is not a send, or
    /// that needs the VM, with nothing changed.
    #[inline]
    pub(super) fn send_one(&mut self, position: Position, instruction: Instruction) -> Step {
        match instruction {
            Instruction::SendLocal { local } => match self.send(position, local) {
                Step::Slow => self.send_reference(position, local),
                step => step,
            },
            Instruction::SendTake { src, .. } => self.send_take(position, src),
            Instruction::SendValue { src, .. } => self.send(position, src),
            Instruction::SendSpread { src } => self.send_array_spread(position, src),
            Instruction::SendPath { path } => self.send_path_value(position, path),
            _ => Step::Slow,
        }
    }

    /// After an instruction that prepared a call to a PHP function: the
    /// literal loads, sends and `Call` from `position` on, as far as they
    /// go.
    ///
    /// `enter` says whether `Call` may push the callee's frame here. It may
    /// only where the loop has handed over its count of work (calls count
    /// towards the next hand-over to other tasks); elsewhere this stops at
    /// `Call`, and the loop's own handler enters.
    #[inline(never)]
    pub(super) fn continue_call<const GUARDED: bool>(
        &mut self,
        position: Position,
        enter: bool,
    ) -> Step {
        if GUARDED && self.ids.has_doomed() {
            return Step::Done(position.ip);
        }
        if !GUARDED
            && enter
            && let Some((function, call)) = self.plain_php_call()
        {
            return self.fill_window(position, function, call, true);
        }
        let table = self.code;
        let code = table.instructions(position.frame.function);
        let mut ip = position.ip;
        loop {
            let Some(&instruction) = code.get(ip) else {
                return Step::Done(ip);
            };
            // Each handler sees the position after its own instruction, as
            // in the loop.
            let at = Position {
                frame: position.frame,
                ip: ip + 1,
            };
            let step = match instruction {
                Instruction::LoadInt { dst, value } => {
                    let slots = &mut self.registers.tail_mut(position.frame.base());
                    scalar(
                        store_integer::<GUARDED, _>(slots, dst, i64::from(value)),
                        at,
                    )
                }
                Instruction::LoadNull { dst } => {
                    let slots = &mut self.registers.tail_mut(position.frame.base());
                    scalar(store::<GUARDED, _>(slots, dst, Value::Null), at)
                }
                Instruction::LoadBool { dst, value } => {
                    let slots = &mut self.registers.tail_mut(position.frame.base());
                    scalar(store::<GUARDED, _>(slots, dst, Value::Bool(value)), at)
                }
                Instruction::LoadConst { dst, constant } => self.load_constant(at, dst, constant),
                Instruction::SendLocal { local } => match self.send(at, local) {
                    Step::Slow => self.send_reference(at, local),
                    done => done,
                },
                Instruction::SendValue { src, .. } => self.send(at, src),
                Instruction::SendTake { src, .. } => self.send_take(at, src),
                Instruction::SendConst { .. } => self.literal_step::<GUARDED>(instruction, &at),
                Instruction::SendPath { path } => self.send_path_value(at, path),
                Instruction::SendSpread { src, .. } => self.send_array_spread(at, src),
                // A completed native call can also return Done(at.ip). Stop
                // here so a following send still belongs to the outer call.
                Instruction::Call { dst, .. } if enter => {
                    return match self.enter_prepared::<GUARDED>(&at, dst) {
                        Step::Slow => Step::Done(ip),
                        step => step,
                    };
                }
                // A load that feeds a later send.
                _ if !GUARDED => match self.operand(at, &instruction) {
                    Some((dst, value)) => {
                        let slots = &mut self.registers.tail_mut(position.frame.base());
                        scalar(store::<GUARDED, _>(slots, dst, value), at)
                    }
                    None => return Step::Done(ip),
                },
                _ => return Step::Done(ip),
            };
            match step {
                // A release in the guarded loop may have made a destructor
                // due: the loop runs it before the next instruction.
                Step::Done(next) if next == at.ip => {
                    if GUARDED && self.ids.has_doomed() {
                        return Step::Done(next);
                    }
                    ip = next;
                }
                // Where the loop goes on: its own handler for this
                // instruction answers the same, and the VM runs it there.
                Step::Slow => return Step::Done(ip),
                done => return done,
            }
        }
    }
}

/// What a literal load the scalar step makes means for the call.
#[inline(always)]
fn scalar(stored: ScalarStep, at: Position) -> Step {
    match stored {
        ScalarStep::Fallback => Step::Slow,
        ScalarStep::Complete | ScalarStep::Released => Step::Done(at.ip),
    }
}
