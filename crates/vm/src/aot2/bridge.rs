//! Instructions a compiled body leaves to the interpreter one at a time.
//!
//! ```text
//! body F ──bridge(19..23)──> F's own frame: r5, r6 in ──> four instructions
//!        <── r5, r6 out ──── frame gone again, F goes on at 23
//! ```
//!
//! The frame is a real one while that lasts, so the instructions do exactly
//! what they always do: warn, call `__get`, throw, load a class. Where the
//! interpreter cannot go on by itself, it keeps the frame: F and its callers
//! hand over their registers, and [`Vm::rebuild`] puts F where it stopped.

use phera_bytecode::Reg;
use phera_value::Value;
use std::cell::RefCell;
use std::rc::Rc;

use super::abi::{Aot2Exit, Aot2Val, CELL};
use super::calls::LEFT;
use super::frames::{Leave, call_at};
use crate::Vm;
use crate::calls::execution_loop::BatchExit;
use crate::calls::frame_extras::IssetEntry;
use crate::exceptions::Thrown;

impl Vm {
    /// See [`super::abi::Aot2Runtime::interpret`].
    #[inline(never)]
    pub(super) fn run_bridged(
        &mut self,
        end: usize,
        written: usize,
        slots: &[u16],
        regs: &mut [Aot2Val],
    ) -> Aot2Exit {
        let Some((function, frame)) = self.calling() else {
            return Aot2Exit::DECLINED;
        };
        if let Some(exit) = self.call_getter((function, frame), end, (written, slots), regs) {
            return exit;
        }
        self.flush_shadows();
        let Some(base) = self.call_stack.current().map(|frame| frame.base()) else {
            return Aot2Exit::DECLINED;
        };
        for (index, (&slot, word)) in slots.iter().zip(regs.iter_mut()).enumerate() {
            let place = base + usize::from(slot & !CELL);
            if word.is_undef() {
                self.registers.clear_arguments(place, 1);
                continue;
            }
            let value = if index < written {
                self.request_heap_mut()
                    .take(std::mem::replace(word, Aot2Val::UNDEF))
            } else {
                self.request_heap().export(*word)
            };
            self.registers.put(place, value);
        }
        let first = frame.resume_pc as usize;
        self.set_position(first);
        let mut exit = self.run_instructions(first, end);
        let mut shared = false;
        for (&slot, word) in slots.iter().zip(regs.iter_mut()).take(written) {
            let register = usize::from(slot & !CELL);
            *word = match self.registers.take_defined(base + register) {
                None => Aot2Val::UNDEF,
                Some(Value::Reference(cell)) => {
                    match Rc::try_unwrap(cell).map(RefCell::into_inner) {
                        Ok(value) => self.request_heap_mut().import(value),
                        Err(cell) => {
                            shared |= slot & CELL == 0;
                            self.request_heap_mut().import_reference(cell)
                        }
                    }
                }
                Some(value) => self.request_heap_mut().import(value),
            };
        }
        // This variable is one the body only has code for as a value.
        if shared {
            if let Aot2Exit::Return(_) = exit {
                exit = LEFT;
            } else if exit == Aot2Exit::Exception
                && let Some(Value::Object(object)) = self.aot2.exception.take()
            {
                self.aot2.leave = Some(Err(Thrown::from_object(object).into_error()));
                exit = LEFT;
            }
        }
        if exit == LEFT {
            self.aot2.resume = self.call_stack.current().map(|frame| (frame.ip(), base));
        }
        exit
    }

    /// Runs the current frame up to the instruction `end`, calls included.
    fn run_instructions(&mut self, first: usize, end: usize) -> Aot2Exit {
        let place = (self.call_stack.depth(), self.registers.len());
        loop {
            let Some(&frame) = self.call_stack.current() else {
                return LEFT;
            };
            let at = frame.ip();
            if at == end {
                return match self.aot2_goes_on() {
                    true => Aot2Exit::Return(Aot2Val::NULL),
                    false => LEFT,
                };
            }
            if !(first..end).contains(&at) {
                // A jump out of the range: the interpreter follows it.
                return LEFT;
            }
            let mut work = std::mem::take(&mut self.aot2.work);
            let result = self.run_range(&(first..end), place.0, &mut work);
            self.aot2.work = work;
            let called = self.call_stack.depth() > place.0;
            let left = match result {
                Ok(None | Some(BatchExit::Yield | BatchExit::GeneratorTracking)) if !called => {
                    continue;
                }
                Ok(None | Some(BatchExit::Yield | BatchExit::GeneratorTracking)) => None,
                Ok(Some(exit)) => return self.suspend(place, Ok(exit)),
                Err(error) => Some(Err(error)),
            };
            if let Some(exit) = self.finish_bridged_call(place, frame.function, left) {
                return exit;
            }
        }
    }

    /// Whether nothing has to run, and nothing was declared, that compiled
    /// code does not know of.
    fn aot2_goes_on(&mut self) -> bool {
        self.due_work().is_none() && !self.object_ids.has_due() && self.aot2_world_holds()
    }

    /// Runs what the last instruction called, and stores the result.
    fn finish_bridged_call(
        &mut self,
        place: (usize, usize),
        function: crate::code_table::FunctionIndex,
        first: Option<Leave>,
    ) -> Option<Aot2Exit> {
        let mut destination = None;
        let mut native = None;
        // The frame stands behind the instruction that made the call.
        let frame = place.0.checked_sub(1).and_then(|at| self.call_stack.at(at));
        let at = frame.map_or(0, |frame| frame.ip().saturating_sub(1));
        if let Some(&callee) = self.call_stack.at(place.0) {
            let extras = self.call_stack.extras(place.0);
            if extras.property_hook.is_some()
                || matches!(extras.isset, IssetEntry::Empty | IssetEntry::Coalesce)
            {
                // More than a value comes back from this one.
                self.lift(place.0, place.1);
                self.aot2.leave = match first {
                    Some(Err(error)) => Some(Err(error)),
                    _ => None,
                };
                return Some(LEFT);
            }
            if callee.returns_to_native_loop() {
                native = call_at(&self.code, function, at).map(|call| call.dst);
                if native.is_none() {
                    self.lift(place.0, place.1);
                    return Some(LEFT);
                }
            } else if !callee.discards_result() {
                destination = callee.destination();
            }
        }
        let exit = self.run_callee(place, first, native);
        match exit {
            Aot2Exit::Return(word) => {
                let value = self.request_heap_mut().take(word);
                self.store_bridged(native.or(destination), value);
                None
            }
            Aot2Exit::Exception => {
                // What the frame had sent for calls that are not made now.
                self.abandon_calls_unconstructed(place.1);
                self.registers.truncate(place.1);
                if self.aot2_goes_on() {
                    return Some(exit);
                }
                let error = match self.aot2.exception.take() {
                    Some(Value::Object(object)) => Thrown::from_object(object).into_error(),
                    _ => internal_error!("no exception is pending"),
                };
                self.aot2.leave = Some(Err(error));
                Some(LEFT)
            }
            Aot2Exit::Deopt { .. } => {
                if let Some(value) = self.aot2.answer.take() {
                    self.store_bridged(native.or(destination), value);
                }
                // What is still prepared, when no frame had to be lifted.
                if self.aot2.lifted.is_none() {
                    self.lift(place.0, place.1);
                }
                Some(LEFT)
            }
        }
    }

    fn store_bridged(&mut self, destination: Option<Reg>, value: Value) {
        if let Some(destination) = destination
            && let Some(frame) = self.call_stack.current()
        {
            self.registers
                .put(frame.base() + destination.index(), value);
        }
    }
}
