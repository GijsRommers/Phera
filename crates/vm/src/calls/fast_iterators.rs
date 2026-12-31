//! `foreach` over an object with PHP iterator methods, in the interpreter
//! loop.
//!
//! ```php
//! foreach (new Counter(3) as $number) { ... }
//! // IterStart; IterNext: rewind(), valid(), current(); body;
//! //            IterNext: next(), valid(), current(); body; ...
//! ```
//!
//! `IterNext` pushes the frame of one method at a time. The frame returns to
//! that `IterNext`, which finds the result in the loop's temporary and
//! goes on with the next method (see [`crate::iterator_objects`]). An
//! exception, a backtrace and a suspended fiber find an ordinary call.

use phera_bytecode::{IterId, Reg, Target};
use phera_value::Shared;
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::{Frame, IteratorState, Walked};
use crate::calls::prepared_call::CallKind;
use crate::code_table::FunctionIndex;
use crate::generators::looped::{FirstRun, Landing, first_run};
use crate::iterator_objects::{IteratorLoop, IteratorMethod, Round, Stage};

impl Machine<'_> {
    /// `IterStart` of an object whose iterator methods are PHP code. It
    /// calls none of them: the first `IterNext` does.
    #[cold]
    #[inline(never)]
    pub(super) fn start_iterated(
        &mut self,
        position: Position,
        iterator: IterId,
        source: Reg,
    ) -> Step {
        let Some(object) = self.object_in(position, source) else {
            return Step::Slow;
        };
        if !object.class.is_traversable() {
            return Step::Slow;
        }
        let Some(walk) = IteratorLoop::start((self.code, &*self.classes), &object) else {
            return Step::Slow;
        };
        let loops = self.stack.current_iterators_mut();
        if !loops.is_free(iterator.0) {
            return Step::Slow;
        }
        // A temporary is the loop's from here on. The compiler can also name
        // the variable itself.
        let locals = self.code.function(position.frame.function).locals.len();
        let owns = walk.is_aggregate() && source.index() >= locals;
        loops.insert(iterator.0, IteratorState::over(Walked::Iterator(walk)));
        if owns {
            drop((
                object,
                self.registers.take(position.frame.base() + source.index()),
            ));
        }
        match position.frame.has_iterators() {
            true => Step::Done(position.ip),
            false => Step::Switched(position.ip),
        }
    }

    /// `IterNext` of such a loop.
    #[inline(never)]
    pub(crate) fn next_iterated<const GUARDED: bool>(
        &mut self,
        position: Position,
        iterator: IterId,
        (key, value): (Option<Reg>, Reg),
        end: Target,
    ) -> Step {
        let base = position.frame.base();
        let enters = self.echo.is_some() && self.may_enter_engine_method();
        let Some(state) = self
            .stack
            .current_iterators_present()
            .and_then(|loops| loops.get_mut(iterator.0))
        else {
            return Step::Slow;
        };
        let Walked::Iterator(walk) = &mut state.walked else {
            return Step::Slow;
        };
        let mut round = match walk.stage {
            Stage::Body => Round::Call(IteratorMethod::Next),
            Stage::Calls(method) => Round::Call(method),
            Stage::Opens => Round::Open,
            Stage::Runs => {
                // Its first element is the loop's next step, after the
                // destructor of the object that nothing else held.
                let Some(running) = walk.running_generator() else {
                    return Step::Slow;
                };
                *state = running;
                return Step::Done(position.ip - 1);
            }
            Stage::Ready => Round::Element,
            Stage::Awaits(method) => {
                let answer = self.registers.take(base + Reg(iterator.0).index());
                let round = walk.answer(method, answer, key.is_some());
                if GUARDED && self.ids.has_doomed() {
                    // The destructor of a result that nothing else held runs
                    // now, and then this instruction again.
                    walk.stage = round.pending();
                    return Step::Done(match round {
                        Round::End => end.index(),
                        _ => position.ip - 1,
                    });
                }
                round
            }
        };
        // A short method needs no frame: its answer is there at once.
        while enters
            && let Round::Call(method) = round
            && let Some(leaf) = walk.plan.leaf(method)
            && let Some(answer) =
                leaf.answer((self.code, &*self.classes, self.registry), &walk.object)
        {
            round = walk.answer(method, answer, key.is_some());
            if GUARDED && self.ids.has_doomed() {
                walk.stage = round.pending();
                return Step::Done(match round {
                    Round::End => end.index(),
                    _ => position.ip - 1,
                });
            }
        }
        match round {
            Round::Call(method) => {
                let Some(callee) = walk.plan.function(method).filter(|_| enters) else {
                    walk.stage = Stage::Calls(method);
                    return Step::Slow;
                };
                // IterInit allocates a temporary for the iterator ID. The
                // compiler can trim it from the window, since array loops
                // never store a value there. Only borrow an empty temporary.
                let result = Reg(iterator.0);
                let caller = self.code.function(position.frame.function);
                if result.0 >= caller.registers
                    || result.index() < caller.locals.len()
                    || !matches!(self.registers.stored_at(base + result.index()), Some(None))
                {
                    walk.stage = Stage::Calls(method);
                    return Step::Slow;
                }
                walk.stage = Stage::Awaits(method);
                let object = walk.object.clone();
                self.enter_iterator_method(position, callee, object, result)
            }
            Round::Element => {
                let assigns = |register: Reg| {
                    matches!(
                        self.registers.stored_at(base + register.index()),
                        Some(Some(Value::Reference(_)))
                    )
                };
                // A variable that is a reference is assigned to as such.
                if assigns(value) || key.is_some_and(assigns) {
                    walk.stage = Stage::Ready;
                    return Step::Slow;
                }
                walk.stage = Stage::Body;
                let element = std::mem::take(&mut walk.value);
                self.registers.put(base + value.index(), element);
                if let Some(key) = key {
                    let index = std::mem::take(&mut walk.key);
                    self.registers.put(base + key.index(), index);
                }
                Step::Done(position.ip)
            }
            Round::Open => match walk.opened((self.code, &*self.classes)) {
                Some(opened) => {
                    *walk = opened;
                    Step::Done(position.ip - 1)
                }
                None => {
                    walk.stage = Stage::Opens;
                    self.open_generator(position, iterator)
                }
            },
            Round::End => Step::Done(end.index()),
        }
    }

    /// `getIterator()` returned something without PHP iterator methods. A
    /// generator runs to its first `yield` as this instruction's next step.
    #[inline(never)]
    fn open_generator(&mut self, position: Position, iterator: IterId) -> Step {
        let enters = self.resumes_generators();
        let Some(IteratorState {
            walked: Walked::Iterator(walk),
            ..
        }) = self
            .stack
            .current_iterators_present()
            .and_then(|loops| loops.get_mut(iterator.0))
        else {
            return Step::Slow;
        };
        let Value::Object(object) = &walk.value else {
            return Step::Slow;
        };
        match first_run(object) {
            Some(FirstRun::Pending) if enters => {
                let generator = object.clone();
                walk.stage = Stage::Runs;
                self.run_to_first_yield(position.ip - 1, generator, Landing::Start)
            }
            Some(FirstRun::Over) => {
                walk.stage = Stage::Runs;
                Step::Done(position.ip - 1)
            }
            _ => Step::Slow,
        }
    }

    /// Pushes the frame of `callee`, a method without parameters, which
    /// returns to the running instruction with its result in `result`.
    #[inline(always)]
    fn enter_iterator_method(
        &mut self,
        position: Position,
        callee: FunctionIndex,
        object: Shared<phera_value::Object>,
        result: Reg,
    ) -> Step {
        let registers = self.code.facts(callee).registers as usize;
        let start = self.registers.len();
        let first = start + CallKind::Method.prefix();
        self.registers.grow_to(first + registers);
        self.registers.put_empty(start, Value::Object(object));
        self.publish(position.ip - 1);
        let frame = Frame::of_kind(callee, CallKind::Method, first, Some(result));
        self.stack.push(frame);
        Step::Switched(0)
    }
}
