//! The callbacks of a built-in over an array, one after the other in compiled
//! code.
//!
//! ```php
//! array_map(function ($x) { $y = $x + 1; return $y * 2; }, range(1, 50));
//! ```
//!
//! The built-in is a native loop (`crate::calls::native_loops`), and its
//! callback has a frame of the interpreter, so that traces, exceptions and a
//! body that leaves find what they always do. While the callbacks only
//! return, that frame stays: the built-in takes the answer and gives the next
//! arguments, and the body is entered again with those. Whatever else comes
//! up goes to the VM with the frame as [`Vm::return_to_native_loop`] leaves
//! it.

use phera_value::Value;

use super::abi::Aot2Val;
use super::frames::Leave;
use super::program::{CompiledBody, Wanted};
use crate::Vm;
use crate::calls::execution_loop::BatchExit;
use crate::calls::frame::Frame;
use crate::calls::native_loop_returns::CompiledStep;
use crate::calls::native_loop_steps::{LoopArguments, LoopTurn};

/// What stays the same from one callback in a frame to the next.
#[derive(Clone, Copy)]
pub(super) struct CallbackRepeat {
    frame: Frame,
    parameters: usize,
    wants: &'static [Wanted],
}

impl Vm {
    /// Whether the current frame is a callback of a native loop that has not
    /// begun, and compiled code may run it.
    #[inline]
    pub(super) fn at_callback_start(&self) -> bool {
        !self.aot2.skip
            && !self.object_ids.has_due()
            && self
                .call_stack
                .current()
                .is_some_and(|frame| frame.returns_to_native_loop() && frame.ip() == 0)
    }

    /// `None` for a callback that takes an argument by reference, whose
    /// calls each go through the registers. `references` has a bit for each
    /// word that is one, the captured variables behind the parameters too.
    pub(super) fn callback_repeat(
        &self,
        frame: Frame,
        body: &CompiledBody,
        references: u64,
    ) -> Option<CallbackRepeat> {
        let parameters = usize::from(self.code.facts(frame.function).parameters);
        let by_reference = references & ((1 << parameters) - 1) != 0;
        (!by_reference).then_some(CallbackRepeat {
            frame,
            parameters,
            wants: body.wants,
        })
    }

    /// Gives `answer` to the built-in and puts what the next callback gets
    /// in `args`. When that callback cannot follow at once, the answer is
    /// what the body then returned: `answer` as it was, or anything when the
    /// built-in has taken it and `Aot2State::turn` says what comes next.
    #[inline]
    pub(super) fn next_callback(
        &mut self,
        repeat: &CallbackRepeat,
        answer: Aot2Val,
        args: &mut [Aot2Val],
    ) -> Option<Aot2Val> {
        if answer.is_ref()
            || self.aot2.skip
            || self.object_ids.has_due()
            || self.due_work().is_some()
            || !self.aot2_world_holds()
        {
            return Some(answer);
        }
        self.aot2.flushed = self.aot2.shadows.len();
        self.settle_objects();
        let value = self.request_heap_mut().take(answer);
        let mut values = [Value::Null, Value::Null, Value::Null];
        let sent = match self.step_compiled_loop(repeat.frame, value, &mut values) {
            CompiledStep::Next(sent) => sent,
            CompiledStep::Unasked(value) => return Some(self.request_heap_mut().import(value)),
            CompiledStep::Turn(turn) => return Some(self.turn_to(turn)),
        };
        if sent > repeat.parameters || values[..sent].iter().any(Value::is_reference) {
            return Some(self.turn_to(LoopTurn::Call(LoopArguments::of(values, sent))));
        }
        let (words, captured) = args.split_at_mut(repeat.parameters);
        for (word, value) in words.iter_mut().zip(&mut values[..sent]) {
            *word = self.request_heap_mut().import(std::mem::take(value));
        }
        words[sent..].fill(Aot2Val::UNDEF);
        if !captured.is_empty() {
            self.capture_again(repeat.frame, captured);
        }
        if self.are_wanted_words(args, repeat.wants) {
            return None;
        }
        // The body was compiled for other types: the interpreter's turn.
        for (value, word) in values.iter_mut().zip(&args[..sent]) {
            *value = self.request_heap_mut().take(*word);
        }
        for &word in &args[repeat.parameters..] {
            if word.is_rc() {
                self.request_heap_mut().dec(word);
            }
        }
        Some(self.turn_to(LoopTurn::Call(LoopArguments::of(values, sent))))
    }

    #[cold]
    fn turn_to(&mut self, turn: LoopTurn) -> Aot2Val {
        self.aot2.turn = Some(turn);
        Aot2Val::NULL
    }

    /// The words of the variables the closure in `frame` captured.
    fn capture_again(&mut self, frame: Frame, words: &mut [Aot2Val]) {
        words.fill(Aot2Val::UNDEF);
        let Some(Value::Object(closure)) = self.registers.value_at(frame.start()) else {
            return;
        };
        let closure = closure.clone();
        let native = closure.native.borrow();
        let Some(state) = native
            .as_ref()
            .and_then(|state| state.downcast_ref::<crate::closures::ClosureState>())
        else {
            return;
        };
        for (word, value) in words.iter_mut().zip(&state.captures) {
            if let Some(value) = value {
                let value = crate::fast::duplicate(value);
                *word = self.request_heap_mut().import_any(value);
            }
        }
    }

    /// Hands what a callback returned to its built-in. `None`: the next
    /// callback, or the caller of the built-in, goes on.
    #[inline(never)]
    pub(super) fn return_to_native_loop(
        &mut self,
        frame: Frame,
        value: Value,
        stop: usize,
    ) -> Option<Leave> {
        let turn = match self.aot2.turn.take() {
            Some(turn) => {
                self.drop_compiled_callback(frame);
                turn
            }
            None => {
                let value = match value {
                    reference @ Value::Reference(_) => reference.deref().clone(),
                    value => value,
                };
                self.next_compiled_callback(frame, value)?
            }
        };
        if let Err(error) = self.continue_native_loop(turn) {
            return Some(Err(error));
        }
        if self.native_loop_waits() {
            return Some(Ok(BatchExit::Handlers));
        }
        if self.call_stack.depth() <= stop {
            // The built-in is done, and compiled code made the call.
            return Some(Ok(BatchExit::Returned(Value::Null)));
        }
        self.due_work()
    }
}
