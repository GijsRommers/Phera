//! How the interpreter loop goes from one callback of a native loop to the
//! next.
//!
//! ```php
//! array_map(function ($x) { $y = $x + 1; return $y; }, range(1, 50));
//! ```
//!
//! A callback's `return` hands its value to the built-in, whose next step
//! (`calls::native_loop_steps`) usually asks for the same function again. So
//! the frame stays: its variables are released, as a return releases them,
//! the next arguments and the captured variables are written, and it runs
//! from its first instruction. Fifty elements cost one frame, not fifty.
//!
//! A frame that keeps more than its registers (`foreach` loops it returned
//! from, `$$name`), or released an object whose destructor must run first,
//! is left as usual. Whatever the loop cannot do itself goes to the VM as a
//! [`LoopTurn`]: a warning, an argument that has to be converted, the end of
//! the built-in.

use phera_bytecode::Reg;
use phera_value::Value;
use smallvec::SmallVec;

use crate::Vm;
use crate::calls::callback_bodies::BodyEnd;
use crate::calls::execution_loop::{HandedBack, Machine, Step};
use crate::calls::fast_calls::return_fits;
use crate::calls::frame::Frame;
use crate::calls::native_loop_callbacks::{
    DirectLoopEnv, argument_type_fits, argument_types_fit, enter_loop_target, place_arguments,
    put_captures,
};
use crate::calls::native_loop_steps::{LoopArguments, LoopTurn};
use crate::calls::native_loops::Repeat;
use crate::calls::prepared_call::CallKind;
use crate::closures::ClosureState;

impl Machine<'_> {
    /// A plain return of a callback of a native loop (`array_map`'s
    /// closure), and the built-in's next step. The cases `leave_to_native`
    /// leaves to the VM stay with it here too.
    #[inline(never)]
    pub(super) fn leave_to_native_loop<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        source: Option<Reg>,
    ) -> Step {
        if let Some(step) = self.repeat_callback::<GUARDED>(frame, source) {
            return step;
        }
        let facts = self.code.facts(frame.function);
        let depth = self.stack.depth();
        let function = self.code.function(frame.function);
        if facts.local().is_none()
            || function.is_generator
            || function.returns_reference
            || (frame.has_side_state()
                && (self.stack.extras(depth - 1).holds_magic_entry()
                    || !self.releases_on_return::<GUARDED>(frame, depth)))
            || self.stack.has_calls_from(frame.start())
        {
            return Step::Slow;
        }
        let operand = source.map(|source| self.registers.one(frame.base() + source.index()));
        let value = match &operand {
            Some(slot) => match slot.as_slice() {
                [Some(value)] if !value.is_reference() => value,
                _ => return Step::Slow,
            },
            None => &Value::Null,
        };
        if let Some(mask) = facts.return_mask()
            && !return_fits(mask, value)
            && !function
                .return_type
                .is_some_and(|declared| self.class_type_matches(frame.function, declared, value))
        {
            return Step::Slow;
        }
        let quiet = self
            .stack
            .native_loops
            .last()
            .is_some_and(|state| state.steps_quietly(depth, value));
        let stays = quiet && !frame.has_iterators() && self.keeps_only_registers(frame, depth);
        let value = match source {
            Some(source) => self.registers.take(frame.base() + source.index()),
            None => Value::Null,
        };
        if GUARDED {
            self.keep_collected(frame);
        }
        self.registers
            .release_locals::<GUARDED>(self.ids, frame.base());
        if !stays {
            self.drop_callback_frame(frame);
        }
        if !quiet || (GUARDED && self.ids.has_doomed()) {
            if stays {
                self.drop_callback_frame(frame);
            }
            return self.hand_to_native_loop(LoopTurn::Returned(value));
        }
        let Some(state) = self.stack.native_loops.last_mut() else {
            return Step::Slow;
        };
        let turn = match state.advance(value, self.natives.state) {
            Ok(Some(mut arguments)) => {
                // The step may have dropped the last handle on an object.
                let settled = !GUARDED || !self.ids.has_doomed();
                if stays && settled && self.run_frame_again(frame, &mut arguments) {
                    // The first frame of a function given by its name was
                    // not entered here.
                    if self
                        .stack
                        .native_loops
                        .last()
                        .is_some_and(|state| state.repeat.is_none())
                    {
                        self.remember_repeat(frame, arguments.as_mut_slice().len());
                    }
                    return self.callback_entered(frame);
                }
                if stays {
                    self.drop_callback_frame(frame);
                }
                if settled && let Some(frame) = self.enter_next_callback(&mut arguments) {
                    return self.callback_entered(frame);
                }
                return self.hand_to_native_loop(LoopTurn::Call(arguments));
            }
            Ok(None) => None,
            Err(error) => Some(LoopTurn::Failed(error)),
        };
        if stays {
            self.drop_callback_frame(frame);
        }
        match turn {
            Some(turn) => self.hand_to_native_loop(turn),
            None => self.finish_loop(),
        }
    }

    /// The same for a frame the loop entered itself (see [`Repeat`]). `None`,
    /// with nothing changed, for what needs the closer look above.
    ///
    /// A callback with a short body goes on running here, element after
    /// element (`calls::callback_bodies`).
    #[inline]
    fn repeat_callback<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        source: Option<Reg>,
    ) -> Option<Step> {
        let depth = self.stack.depth();
        let repeat = self.stack.native_loops.last()?.repeat?;
        let Repeat {
            base,
            parameters,
            window,
            surplus,
            ..
        } = repeat;
        if base != frame.base()
            || (frame.has_side_state()
                && (frame.has_iterators() || !self.keeps_only_registers(frame, depth)))
            || (surplus != 0 && !frame.keeps_arguments())
            || self.stack.has_calls_from(frame.start())
        {
            return None;
        }
        // Whoever watches single instructions watches those of a body too.
        let runs_bodies = repeat.short && !self.count_instructions && self.echo.is_some();
        if runs_bodies
            && let Some(source) = source
            && let Some(step) = self.run_sort::<GUARDED>(frame, &repeat, source)
        {
            return Some(step);
        }
        let mut source = source;
        // Where the `return` is, once a body has run here.
        let mut returns_at = None;
        loop {
            if !self.steps_plainly::<GUARDED>(depth, &repeat, source) {
                return returns_at.map(Step::Switched);
            }
            let value = match source {
                Some(source) => self.registers.take(base + source.index()),
                None => Value::Null,
            };
            self.registers.release_locals::<GUARDED>(self.ids, base);
            if GUARDED && self.ids.has_doomed() {
                self.drop_callback_frame(frame);
                return Some(self.hand_to_native_loop(LoopTurn::Returned(value)));
            }
            let state = self.stack.native_loops.last_mut()?;
            let registers = &mut *self.registers;
            registers.grow_to(base + window + surplus);
            let step = state.advance_into(value, self.natives.state, |index, argument| {
                registers.put_empty(repeat.place(index), argument);
            });
            match step {
                Ok(true) => {}
                Ok(false) => {
                    self.drop_callback_frame(frame);
                    return Some(self.finish_loop());
                }
                Err(error) => {
                    self.drop_callback_frame(frame);
                    return Some(self.hand_to_native_loop(LoopTurn::Failed(error)));
                }
            }
            if repeat.typed && !self.window_types_fit(frame, &repeat) {
                let mut values: [Value; 3] = Default::default();
                for (index, value) in values.iter_mut().enumerate().take(repeat.arguments) {
                    *value = self.registers.take(repeat.place(index));
                }
                self.drop_callback_frame(frame);
                let arguments = LoopArguments::of(values, repeat.arguments);
                return Some(self.hand_to_native_loop(LoopTurn::Call(arguments)));
            }
            if repeat.captures {
                self.put_captures_again(frame, base + parameters);
            }
            if self.spend_work() {
                self.publish(0);
                return Some(Step::Yield);
            }
            if !runs_bodies {
                return Some(Step::Switched(0));
            }
            let facts = self.code.facts(frame.function);
            match self.run_callback_body::<GUARDED>(frame, facts) {
                BodyEnd::Returned { source: from, next } => {
                    source = from;
                    returns_at = Some(next - 1);
                }
                BodyEnd::Left(step) => return Some(step),
            }
        }
    }

    /// Whether the built-in's step can take what register `source` of the
    /// callback's frame holds, and needs no look at anything else.
    #[inline]
    fn steps_plainly<const GUARDED: bool>(
        &self,
        depth: usize,
        repeat: &Repeat,
        source: Option<Reg>,
    ) -> bool {
        let null = Value::Null;
        let value = match source {
            Some(source) => match self.registers.stored_at(repeat.base + source.index()) {
                Some(Some(value)) if !value.is_reference() => value,
                _ => return false,
            },
            None => &null,
        };
        repeat.returns.is_none_or(|mask| return_fits(mask, value))
            && self.stack.native_loops.last().is_some_and(|state| {
                state.steps_quietly(depth, value)
                    // The step must not release what has a destructor.
                    && (!GUARDED
                        || (state.steps_without_release()
                            && !matches!(
                                value,
                                Value::Array(_) | Value::Object(_) | Value::Resource(_)
                            )))
            })
    }

    /// Whether the arguments in the window of `frame` have the types that
    /// the callback declares.
    #[inline(never)]
    pub(super) fn window_types_fit(&self, frame: Frame, repeat: &Repeat) -> bool {
        let facts = self.code.facts(frame.function);
        (0..repeat.arguments.min(repeat.parameters)).all(|index| {
            !facts.is_typed(index)
                || self
                    .registers
                    .value_at(repeat.place(index))
                    .is_some_and(|value| {
                        let (code, classes) = (self.code, &*self.classes);
                        argument_type_fits(code, classes, frame.function, index, &value.deref())
                    })
        })
    }

    /// Remembers what [`Machine::repeat_callback`] need not ask again about
    /// `frame`, which was just entered.
    fn remember_repeat(&mut self, frame: Frame, arguments: usize) {
        let facts = self.code.facts(frame.function);
        let function = self.code.function(frame.function);
        if facts.local().is_none()
            || function.is_generator
            || function.returns_reference
            || self.code.records_hot()
        {
            return;
        }
        let captures = frame.kind() == CallKind::Closure
            && matches!(self.registers.value_at(frame.start()), Some(Value::Object(closure))
                if closure.native.borrow().as_ref()
                    .and_then(|state| state.downcast_ref::<ClosureState>())
                    .is_none_or(|state| !state.captures.is_empty()));
        let parameters = usize::from(facts.parameters);
        let repeat = Repeat {
            base: frame.base(),
            parameters,
            arguments,
            typed: facts.typed_parameters() != 0,
            short: facts.has_short_body(),
            window: super::pending::php_window(self.code, frame.function),
            surplus: arguments.saturating_sub(parameters),
            returns: facts.return_mask(),
            captures,
        };
        if let Some(state) = self.stack.native_loops.last_mut() {
            state.repeat = Some(repeat);
        }
    }

    /// Whether the side table has nothing of `frame`, at `depth - 1`, that
    /// a second call in the same frame would have to do without.
    #[inline]
    fn keeps_only_registers(&self, frame: Frame, depth: usize) -> bool {
        !frame.has_extras() || self.stack.extras(depth - 1).holds_only_argument_counts()
    }

    /// Takes a callback's frame, whose own registers are released, off the
    /// stack, and lets go of the closure or `$this` below them.
    pub(super) fn drop_callback_frame(&mut self, frame: Frame) {
        self.stack.pop_for_return();
        self.registers.truncate(frame.start());
    }

    pub(super) fn hand_to_native_loop(&mut self, turn: LoopTurn) -> Step {
        self.stack.handed_back = Some(HandedBack::NativeLoop(turn));
        Step::Yield
    }

    fn callback_entered(&mut self, frame: Frame) -> Step {
        self.code.record_hot_if_enabled(frame.function);
        if self.spend_work() {
            self.publish(0);
            return Step::Yield;
        }
        Step::Switched(0)
    }

    /// Fills the window of `frame` for its next call. `false`, with nothing
    /// changed, when an argument has to be converted.
    fn run_frame_again(&mut self, frame: Frame, arguments: &mut LoopArguments) -> bool {
        let function = frame.function;
        let arguments = arguments.as_mut_slice();
        if !argument_types_fit(self.code, self.classes, function, arguments) {
            return false;
        }
        let parameters = usize::from(self.code.facts(function).parameters);
        if arguments.len() > parameters && frame.arguments(parameters) != arguments.len() {
            return false;
        }
        let window = super::pending::php_window(self.code, function);
        let base = frame.base();
        place_arguments(self.registers, parameters, (base, window), arguments);
        if frame.kind() == CallKind::Closure {
            self.put_captures_again(frame, base + parameters);
        }
        true
    }

    /// Writes the captured variables of a closure's frame again: the last
    /// call may have changed its copies.
    pub(super) fn put_captures_again(&mut self, frame: Frame, first: usize) {
        let Some(Value::Object(closure)) = self.registers.value_at(frame.start()) else {
            return;
        };
        let closure = closure.clone();
        let native = closure.native.borrow();
        if let Some(state) = native
            .as_ref()
            .and_then(|state| state.downcast_ref::<ClosureState>())
        {
            put_captures(self.registers, first, state);
        }
    }

    /// Copies of the variables that the closure of `frame` captured, by the
    /// number of the capture.
    pub(super) fn captures_of(&self, frame: Frame) -> SmallVec<[(usize, Value); 4]> {
        let Some(Value::Object(closure)) = self.registers.value_at(frame.start()) else {
            return SmallVec::new();
        };
        let native = closure.native.borrow();
        let state = native
            .as_ref()
            .and_then(|state| state.downcast_ref::<ClosureState>());
        let captures = state.iter().flat_map(|state| state.captures.iter());
        captures
            .enumerate()
            .filter_map(|(index, value)| Some((index, crate::fast::duplicate(value.as_ref()?))))
            .collect()
    }

    /// Enters the next callback in a frame of its own.
    pub(super) fn enter_next_callback(&mut self, arguments: &mut LoopArguments) -> Option<Frame> {
        let mut env = DirectLoopEnv {
            code: self.code,
            classes: self.classes,
            stack: self.stack,
            registers: self.registers,
            frame_limit: self.frame_limit,
        };
        let frame = enter_loop_target(&mut env, arguments.as_mut_slice())?;
        self.remember_repeat(frame, arguments.as_mut_slice().len());
        Some(frame)
    }
}

/// What a built-in does with what a compiled callback returned.
pub(crate) enum CompiledStep {
    /// It calls back with this many arguments.
    Next(usize),
    /// It has not looked at the value, for which it needs the whole VM.
    Unasked(Value),
    /// It goes on another way.
    Turn(LoopTurn),
}

impl Vm {
    /// The built-in's next step after a compiled body returned `value` from
    /// the callback in `frame`, the current one, whose registers it emptied.
    /// `None` when the frame now holds the arguments of the next callback;
    /// otherwise it is gone.
    pub(crate) fn next_compiled_callback(
        &mut self,
        frame: Frame,
        value: Value,
    ) -> Option<LoopTurn> {
        let depth = self.call_stack.depth();
        let settled = !self.object_ids.has_due()
            && !self.destructors_due()
            && !self.pending_callbacks
            && !self.generator_releases_pending();
        let turn = match self.call_stack.native_loops.last_mut() {
            Some(state) if settled && state.steps_quietly(depth, &value) => {
                match state.advance(value, &mut self.state) {
                    Ok(Some(mut arguments)) => {
                        if self.fill_callback_frame(frame, &mut arguments) {
                            return None;
                        }
                        LoopTurn::Call(arguments)
                    }
                    Ok(None) => LoopTurn::Finished,
                    Err(error) => LoopTurn::Failed(error),
                }
            }
            _ => LoopTurn::Returned(value),
        };
        self.drop_compiled_callback(frame);
        Some(turn)
    }

    /// Takes the callback in `frame`, the current one, whose registers are
    /// empty, off the stack.
    pub(crate) fn drop_compiled_callback(&mut self, frame: Frame) {
        self.call_stack.pop_for_return();
        self.registers.truncate(frame.start());
    }

    /// Gives `value`, which the callback in `frame` returned, to the
    /// built-in, and writes what it calls back with next to `arguments`.
    #[inline]
    pub(crate) fn step_compiled_loop(
        &mut self,
        frame: Frame,
        value: Value,
        arguments: &mut [Value; 3],
    ) -> CompiledStep {
        let depth = self.call_stack.depth();
        let state = match self.call_stack.native_loops.last_mut() {
            Some(state) if state.steps_quietly(depth, &value) => state,
            _ => return CompiledStep::Unasked(value),
        };
        let mut sent = 0;
        let step = state.advance_into(value, &mut self.state, |index, argument| {
            arguments[index] = argument;
            sent = index + 1;
        });
        match step {
            Ok(true) => {}
            Ok(false) => return CompiledStep::Turn(LoopTurn::Finished),
            Err(error) => return CompiledStep::Turn(LoopTurn::Failed(error)),
        }
        let function = frame.function;
        if argument_types_fit(&self.code, &self.classes, function, &arguments[..sent]) {
            return CompiledStep::Next(sent);
        }
        let arguments = std::mem::take(arguments);
        CompiledStep::Turn(LoopTurn::Call(LoopArguments::of(arguments, sent)))
    }

    /// [`Machine::run_frame_again`] for a frame without surplus arguments.
    fn fill_callback_frame(&mut self, frame: Frame, arguments: &mut LoopArguments) -> bool {
        let function = frame.function;
        let arguments = arguments.as_mut_slice();
        let parameters = usize::from(self.code.facts(function).parameters);
        if arguments.len() > parameters
            || !argument_types_fit(&self.code, &self.classes, function, arguments)
        {
            return false;
        }
        let window = super::pending::php_window(&self.code, function);
        let base = frame.base();
        place_arguments(&mut self.registers, parameters, (base, window), arguments);
        if frame.kind() == CallKind::Closure
            && let Some(Value::Object(closure)) = self.registers.value_at(frame.start())
        {
            let closure = closure.clone();
            let native = closure.native.borrow();
            if let Some(state) = native
                .as_ref()
                .and_then(|state| state.downcast_ref::<ClosureState>())
            {
                put_captures(&mut self.registers, base + parameters, state);
            }
        }
        // The body noted where it made calls of its own.
        if let Some(frame) = self.call_stack.current_mut() {
            frame.set_ip(0);
        }
        true
    }
}
