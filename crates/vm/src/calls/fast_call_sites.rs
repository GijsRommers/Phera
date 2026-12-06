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

use phera_bytecode::{Instruction, SymbolId};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::prepared_call::PreparedCallee;
use crate::fast::{ScalarStep, store, store_integer};

impl Machine<'_> {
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
                    let slots = self.registers.tail_mut(position.frame.base());
                    scalar(
                        store_integer::<GUARDED, _>(slots, dst, i64::from(value)),
                        at,
                    )
                }
                Instruction::LoadNull { dst } => {
                    let slots = self.registers.tail_mut(position.frame.base());
                    scalar(store::<GUARDED, _>(slots, dst, Value::Null), at)
                }
                Instruction::LoadBool { dst, value } => {
                    let slots = self.registers.tail_mut(position.frame.base());
                    scalar(store::<GUARDED, _>(slots, dst, Value::Bool(value)), at)
                }
                Instruction::LoadConst { dst, constant } => self.load_constant(at, dst, constant),
                Instruction::SendLocal { local } => match self.send(at, local) {
                    Step::Slow => self.send_reference(at, local),
                    done => done,
                },
                Instruction::SendValue { src, .. } => self.send(at, src),
                Instruction::SendTake { src, .. } => self.send_take(at, src),
                Instruction::SendConst { .. } => self.literal_step::<GUARDED>(instruction, at),
                Instruction::SendPath { path } => self.send_path_value(at, path),
                // A PHP function, or `new` of a class without a
                // constructor. Any other callee's `Call` mostly needs the
                // VM: the loop takes it there itself.
                Instruction::Call { dst, .. }
                    if enter
                        && self.stack.last_call().is_some_and(|call| {
                            matches!(
                                call.callee,
                                PreparedCallee::Php(_) | PreparedCallee::Constructed
                            )
                        }) =>
                {
                    self.enter_prepared::<GUARDED>(at, dst)
                }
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

impl Machine<'_> {
    /// `InitCall`: the call prepared by name, and for a function written in
    /// PHP, its sends and `Call` too. The loop has handed over its count of
    /// work, so the function may be entered here.
    #[inline(never)]
    pub(super) fn init_call<const GUARDED: bool>(
        &mut self,
        position: Position,
        symbol: SymbolId,
    ) -> Step {
        match self.prepare_named_call(position, symbol) {
            Step::Done(_) if self.prepared_php_call() => {
                self.continue_call::<GUARDED>(position, true)
            }
            step => step,
        }
    }

    /// Whether the innermost prepared call is to a function written in PHP.
    #[inline(always)]
    pub(super) fn prepared_php_call(&self) -> bool {
        self.stack
            .last_call()
            .is_some_and(|call| matches!(call.callee, PreparedCallee::Php(_)))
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
