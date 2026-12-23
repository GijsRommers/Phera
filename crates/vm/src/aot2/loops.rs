//! Entering compiled code where a loop starts its next turn.
//!
//! ```php
//! for ($i = 0; $i < 1_000_000; $i++) { $total += area($shapes[$i % 8]); }
//! ```
//!
//! A body is entered with its function. The loops of `{main}` have no such
//! moment, and a body that left before its loop leaves that loop to the
//! interpreter. So a loop has a body of its own ([`super::LoopRow`]), and the
//! interpreter, which stops after every `YIELD_AFTER_STEPS` turns anyway, looks
//! then whether it stands at one:
//!
//! ```text
//! interpreter  … turn 65536 | registers match? ─> body: turn 65537 … end
//! ```
//!
//! The same happens when a body leaves in the middle of such a loop, but
//! without the wait: a function that is called once and leaves once would run
//! interpreted to its end.
//!
//! What the body relies on is what the registers hold, and that is checked
//! here, once, before anything moves. Leaving is what leaving a function's
//! body is: the frame is still there and gets its registers back.

use phera_bytecode::facts::SoundMask;
use phera_extension_api::NativeError;
use phera_value::Value;

use super::abi::{Aot2Val, CELL};
use super::frames::Leave;
use super::program::{LoopRow, Wanted};
use crate::Vm;
use crate::calls::execution_loop::{BatchExit, YIELD_AFTER_STEPS};
use crate::calls::frame::{Frame, IteratorState, TraversalMode};
use crate::classes::Class;
use crate::code_table::FunctionIndex;

/// How many turns and calls the interpreter runs one by one to come to a
/// loop's start, from wherever its budget ran out.
const STEPS: usize = 64;
/// Which of the innermost frames are looked at for a loop worth that.
const FRAMES: usize = 4;
/// A body that went round this often is entered again as soon as it left.
const PAID_TURNS: u32 = 256;
/// The same for one that was entered because a body of its function left.
/// That is all the compiled code will see of a function called once.
const WORTH_TURNS: u32 = 16;
/// After so many times in vain in a row, a function's loops are only looked
/// for when the budget runs out. This also ends the retries of a body that
/// leaves where it starts.
const PATIENCE: u8 = 8;

/// How many instructions the interpreter may run on the way back to a loop.
const STEPS_AFTER_LEAVING: u32 = 1024;

/// The frame of a function with a compiled loop whose body has left.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct LeftLoop {
    /// How many frames there are up to it. Zero: none.
    pub depth: usize,
    pub function: Option<FunctionIndex>,
    /// How many instructions are left of [`STEPS_AFTER_LEAVING`].
    pub steps: u32,
}

/// What came of a look at the current instruction.
enum Look {
    Ran(Option<Leave>),
    /// No loop starts here.
    Elsewhere,
    /// The loop's body wants something else.
    Refused,
}

impl Vm {
    /// Notes that a body of the current frame's function left, if there is
    /// one for a loop of it.
    pub(super) fn note_loop(&mut self, number: u32) {
        let (Some(frame), Some(code)) = (self.call_stack.current(), self.code.aot2()) else {
            return;
        };
        let in_vain = self.aot2.in_vain.get(number as usize);
        if !code.program.loops_of(number).is_empty()
            && in_vain.is_none_or(|&count| count < PATIENCE)
        {
            self.aot2.left = LeftLoop {
                depth: self.call_stack.depth(),
                function: Some(frame.function),
                steps: STEPS_AFTER_LEAVING,
            };
        }
    }

    /// Whether [`Self::note_loop`] noted a frame above `stop`.
    #[inline(always)]
    pub(crate) fn may_return_to_loop(&self, stop: usize) -> bool {
        self.aot2.left.depth > stop
    }

    /// Whether that is the current frame.
    #[inline(always)]
    pub(crate) fn has_left_loop(&self, stop: usize) -> bool {
        self.may_return_to_loop(stop) && self.aot2.left.depth == self.call_stack.depth()
    }

    /// Goes on in compiled code after a body with a loop left. `None`: the
    /// interpreter goes on where it stands.
    #[cold]
    #[inline(never)]
    pub(crate) fn return_to_aot2_loop(
        &mut self,
        stop: usize,
        work: &mut usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        let done = *work + 1;
        while self.aot2.left.depth > stop {
            let LeftLoop {
                depth,
                function,
                steps,
            } = self.aot2.left;
            let noted = self.call_stack.frames().get(depth - 1);
            let above = self.call_stack.depth().saturating_sub(depth);
            if noted.map(|frame| frame.function) != function {
                // It returned, or an exception went through it.
                self.aot2.left = LeftLoop::default();
                break;
            }
            if above > FRAMES {
                break;
            }
            let looked = match (above, steps) {
                (_, 0) => Look::Refused,
                (0, _) => {
                    // The body may leave again.
                    let left = std::mem::take(&mut self.aot2.left);
                    let turns = self.aot2.rounds;
                    let looked = self.run_aot2_loop(stop);
                    if matches!(looked, Look::Elsewhere) {
                        self.aot2.left = left;
                    } else {
                        let turns = self.aot2.rounds.wrapping_sub(turns);
                        self.weigh_return(function, turns);
                    }
                    looked
                }
                _ => Look::Elsewhere,
            };
            match looked {
                Look::Ran(Some(leave)) => {
                    *work = done;
                    return leave.map(Some);
                }
                Look::Ran(None) => continue,
                Look::Refused => {
                    if steps == 0 {
                        self.weigh_return(function, 0);
                    }
                    self.aot2.left = LeftLoop::default();
                    break;
                }
                Look::Elsewhere => {}
            }
            self.aot2.left.steps -= 1;
            *work = YIELD_AFTER_STEPS - 1;
            let exit = self.run_batch_steps(stop, work);
            *work = done;
            let exit = exit?;
            if !matches!(exit, BatchExit::Yield) {
                return Ok(Some(exit));
            }
        }
        *work = done;
        Ok(None)
    }

    /// Counts whether it was worth it to look for a loop of `function`.
    fn weigh_return(&mut self, function: Option<FunctionIndex>, turns: u32) {
        let code = self.code.aot2();
        let Some(number) = function.and_then(|function| code?.number(function)) else {
            return;
        };
        let place = number as usize;
        if self.aot2.in_vain.len() <= place {
            self.aot2.in_vain.resize(place + 1, 0);
        }
        let count = &mut self.aot2.in_vain[place];
        *count = match turns >= WORTH_TURNS {
            true => 0,
            false => count.saturating_add(1),
        };
    }

    /// Goes on in compiled code after a [`BatchExit::Yield`], if a loop's
    /// start is near.
    #[cold]
    #[inline(never)]
    pub(crate) fn enter_aot2_loop(
        &mut self,
        stop: usize,
        work: &mut usize,
    ) -> Result<BatchExit, NativeError> {
        for _ in 0..STEPS {
            if !self.near_aot2_loop(stop) {
                break;
            }
            let turns = self.aot2.rounds;
            match self.run_aot2_loop(stop) {
                Look::Ran(leave) => {
                    if self.aot2.rounds.wrapping_sub(turns) >= PAID_TURNS {
                        *work = YIELD_AFTER_STEPS - 1;
                    }
                    return leave.unwrap_or(Ok(BatchExit::Yield));
                }
                Look::Refused => break,
                Look::Elsewhere => {}
            }
            *work = YIELD_AFTER_STEPS - 1;
            let exit = self.run_batch_steps(stop, work)?;
            if !matches!(exit, BatchExit::Yield) {
                *work = 0;
                return Ok(exit);
            }
        }
        *work = 0;
        Ok(BatchExit::Yield)
    }

    /// Whether one of the innermost frames of this run has a loop with a
    /// body.
    fn near_aot2_loop(&self, stop: usize) -> bool {
        let Some(code) = self.code.aot2() else {
            return false;
        };
        let own = self.call_stack.frames().get(stop..).unwrap_or_default();
        let mut near = own.iter().rev().take(FRAMES);
        near.any(|frame| !code.loops(frame.function).is_empty())
    }

    /// Runs the body that starts where the current frame stands.
    fn run_aot2_loop(&mut self, stop: usize) -> Look {
        let (Some(&frame), Some(code)) = (self.call_stack.current(), self.code.aot2()) else {
            return Look::Refused;
        };
        let rows = code.loops(frame.function);
        let at = rows.binary_search_by_key(&(frame.ip() as u32), |row| row.pc);
        let (Some(number), Ok(at)) = (code.number(frame.function), at) else {
            return Look::Elsewhere;
        };
        let row = &rows[at];
        if !self.aot2_world_holds()
            || self.object_ids.has_due()
            || !self.stands_in(frame)
            || !self.is_loop_state(frame, row)
        {
            return Look::Refused;
        }
        let Some(this) = self.entered_as(frame) else {
            return Look::Refused;
        };
        let regs = self.take_loop_state(frame, row.wants);
        if let Some(code) = self.code.aot2() {
            code.program.count_loop();
        }
        let entry = |vm: &mut Self, handle| (row.entry)(vm, handle, &regs);
        Look::Ran(self.run_body(frame, number, this, entry, stop, true))
    }

    /// Whether the frame holds what the loop's body takes over, and nothing
    /// that would be lost.
    fn is_loop_state(&mut self, frame: Frame, row: &LoopRow) -> bool {
        let base = frame.base();
        let body = self.code.function(frame.function);
        let (locals, registers) = (body.locals.len(), usize::from(body.registers));
        // The variables of the script are nobody else's only while no file
        // runs in its scope.
        let is_main = self.code.facts(frame.function).unit_first == frame.function;
        if is_main && self.call_stack.depth() != 1
            || self.call_stack.has_calls_from(base)
            || self
                .finally_stack
                .last()
                .is_some_and(|saved| saved.frame_base >= base)
        {
            return false;
        }
        let wanted = |slot: usize| {
            let mut wants = row.wants.iter();
            wants.any(|want| usize::from(want.slot & !CELL) == slot)
        };
        let is_cell = |slot: u16| row.wants.iter().any(|want| want.slot == slot | CELL);
        let is_set = |slot| matches!(self.registers.stored_at(base + slot), Some(Some(_)));
        if (0..locals).any(|slot| is_set(slot) && !wanted(slot)) {
            return false;
        }
        row.wants.iter().all(|want| {
            let slot = usize::from(want.slot & !CELL);
            if want.slot & CELL != 0 {
                let value = self.registers.stored_at(base + slot);
                return matches!(value, Some(Some(Value::Reference(_))))
                    || want.mask & SoundMask::UNDEF.0 != 0;
            }
            if slot >= registers {
                let loops = self.call_stack.current_iterators_present();
                let state = loops.and_then(|loops| loops.get_mut((slot - registers) as u16));
                return state.is_some_and(|state| walks_array(state));
            }
            match self.registers.stored_at(base + slot) {
                Some(Some(Value::Reference(_))) if is_cell(want.slot) => {
                    want.mask & SoundMask::UNDEF.0 != 0
                }
                Some(Some(value)) => self.is_wanted(value, want),
                _ => want.mask & SoundMask::UNDEF.0 != 0,
            }
        })
    }

    /// Whether the registers from `base` on hold what a body takes its
    /// parameters to be.
    #[inline(always)]
    pub(super) fn are_wanted(&self, base: usize, wants: &[Wanted]) -> bool {
        wants.is_empty()
            || wants.iter().all(
                |want| match self.registers.stored_at(base + want.slot as usize) {
                    Some(Some(value)) => self.is_wanted(value, want),
                    _ => want.mask & SoundMask::UNDEF.0 != 0,
                },
            )
    }

    /// [`Self::are_wanted`] for the words a compiled caller sends.
    #[inline(always)]
    pub(super) fn are_wanted_words(&self, words: &[Aot2Val], wants: &[Wanted]) -> bool {
        wants.is_empty()
            || wants.iter().all(|want| {
                let word = words[want.slot as usize];
                if word == Aot2Val::UNDEF {
                    return want.mask & SoundMask::UNDEF.0 != 0;
                }
                if !word.is_object() || want.class.is_none() {
                    return u32::from(want.mask) & self.aot2_mask(word) != 0;
                }
                self.is_wanted(self.request_heap().cell(word.handle()), want)
            })
    }

    pub(super) fn is_wanted(&self, value: &Value, want: &Wanted) -> bool {
        let kind = match value {
            Value::Null => SoundMask::NULL,
            Value::Boolean(flag) if !flag.get() => SoundMask::FALSE,
            Value::Boolean(_) => SoundMask::TRUE,
            Value::Int(_) => SoundMask::INT,
            Value::Double(_) => SoundMask::FLOAT,
            Value::String(_) | Value::InternedStr(_) => SoundMask::STRING,
            Value::Array(_) => SoundMask::ARRAY,
            Value::Object(_) => SoundMask::OBJECT,
            // A reference, or what no body knows.
            _ => return false,
        };
        if want.mask & kind.0 == 0 {
            return false;
        }
        let (Value::Object(object), Some((exact, class))) = (value, want.class) else {
            return true;
        };
        let own = object.class.as_any().downcast_ref::<Class>();
        let (Some(own), Some(class)) = (own, self.aot2.class_index(class)) else {
            return false;
        };
        own.index == class || !exact && own.derives_from_index(class)
    }

    /// Empties the frame's registers into the list the body takes.
    fn take_loop_state(&mut self, frame: Frame, wants: &[Wanted]) -> Vec<Aot2Val> {
        let base = frame.base();
        let registers = usize::from(self.code.function(frame.function).registers);
        let mut regs = Vec::with_capacity(wants.len());
        for want in wants {
            let slot = usize::from(want.slot & !CELL);
            let is_reference = slot < registers
                && matches!(
                    self.registers.stored_at(base + slot),
                    Some(Some(Value::Reference(_)))
                );
            let word = if is_reference != (want.slot & CELL != 0) {
                // The reference belongs to the other of the two.
                Aot2Val::UNDEF
            } else if slot >= registers {
                let loops = self.call_stack.current_iterators_mut();
                let state = loops.remove(&((slot - registers) as u16));
                state.map_or(Aot2Val::UNDEF, |state| {
                    self.request_heap_mut().continue_iter(state)
                })
            } else {
                let value = self.registers.take_defined(base + slot);
                value.map_or(Aot2Val::UNDEF, |value| {
                    self.request_heap_mut().import_any(value)
                })
            };
            regs.push(word);
        }
        self.call_stack.settle_iterators();
        // Temporaries nothing reads any more.
        let window = crate::calls::pending::php_window(&self.code, frame.function);
        self.registers.clear_arguments(base, window);
        regs
    }
}

fn walks_array(state: &IteratorState) -> bool {
    state.snapshot.is_some()
        && state.traversal.is_none()
        && state.traversal_mode == TraversalMode::Value
        && state.property_hooks.is_none()
        && state.source.is_none()
}
