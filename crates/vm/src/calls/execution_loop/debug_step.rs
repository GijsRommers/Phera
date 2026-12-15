//! A connected debugger publishes one guarded instruction at a time.
//!
//! `$this->routes = new RouteCollection;` must use the same constructor,
//! call, and register paths whether or not an IDE is attached.

use phera_bytecode::Instruction;
use phera_extension_api::NativeError;

use crate::Vm;
use crate::fast::{ScalarStep, array_index_step, clear_set, scalar_step};

use super::{BatchExit, Machine, Position, Step, YIELD_AFTER_STEPS};

enum Progress {
    Advanced,
    Slow,
    Yield,
}

impl Vm {
    /// The request's debugger has already checked whether to stop at this instruction.
    #[cold]
    #[inline(never)]
    pub(crate) fn debug_instruction(
        &mut self,
        instruction: Instruction,
        stop: usize,
        work: &mut usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        let constant_epoch = self.constants.epoch();
        let mut machine = Machine {
            code: &self.code,
            classes: &mut self.classes,
            stack: &mut self.call_stack,
            captures: &mut self.closure_captures,
            registers: &mut self.registers,
            fast_stack: &mut self.fast_stack,
            work: *work,
            executed: 0,
            stop,
            frame_limit: self.frame_limit,
            ids: &self.object_ids,
            registry: &self.registry,
            functions: &self.function_table,
            class_states: &self.class_states,
            enum_cases: &self.enum_cases,
            globals: &self.globals,
            static_variables: &self.static_variables,
            constant_epoch,
            property_references: &self.property_references,
            finally_stack: &mut self.finally_stack,
            property_guards: &mut self.property_guards,
            unset_typed_properties: &self.unset_typed_properties,
            echo: None,
            prop_sites: None,
            method_sites: None,
            pending_error: None,
            reflection: self.reflection_cache.as_deref(),
            state: &mut self.state,
            ini_overrides: &self.ini_overrides,
            // The debugger's step leaves native calls to the VM.
            lean: false,
            count_instructions: self.count_instructions,
        };
        let progress = machine.debug_step(instruction)?;
        *work = machine.work;
        self.executed_instructions += 1;
        match progress {
            Progress::Advanced => Ok(None),
            // A lean native call ran and raised something
            // (`calls::lean_natives`).
            Progress::Yield
                if matches!(
                    self.call_stack.handed_back,
                    Some(super::HandedBack::Lean(_))
                ) =>
            {
                let Some(super::HandedBack::Lean(replay)) = self.call_stack.handed_back.take()
                else {
                    return Err(internal_error!("lean replay"));
                };
                self.replay_lean(*replay)
            }
            Progress::Yield => {
                self.check_execution_time()?;
                Ok(Some(BatchExit::Yield))
            }
            Progress::Slow if self.generator_releases.is_some() => {
                self.execute::<true>(instruction, stop, work)
            }
            Progress::Slow => self.execute::<false>(instruction, stop, work),
        }
    }
}

impl Machine<'_> {
    fn debug_step(&mut self, instruction: Instruction) -> Result<Progress, NativeError> {
        let [.., frame] = self.stack.frames() else {
            return Err(internal_error!("missing debug frame"));
        };
        let frame = *frame;
        let previous = frame.ip();
        let mut ip = previous + 1;
        let base = frame.base();
        let (slots, rc_bits, heap) = self.registers.tail_parts_mut(base);
        let scalar = match scalar_step::<true, _>(&instruction, slots, rc_bits, base, heap, &mut ip)
        {
            ScalarStep::Fallback => match instruction {
                Instruction::FetchIndex {
                    dst,
                    base: array_base,
                    index,
                    mode,
                    ..
                } => array_index_step::<true, _>(
                    dst,
                    array_base,
                    index,
                    mode,
                    slots,
                    rc_bits,
                    base,
                    heap,
                ),
                Instruction::ClearSet { registers } => {
                    clear_set::<true, _>(registers, slots, rc_bits, base, heap, &mut ip)
                }
                _ => ScalarStep::Fallback,
            },
            complete => complete,
        };
        if scalar != ScalarStep::Fallback {
            self.publish(ip);
            if ip <= previous {
                self.work += 1;
                if self.work >= YIELD_AFTER_STEPS {
                    self.work = 0;
                    return Ok(Progress::Yield);
                }
            }
            return Ok(Progress::Advanced);
        }
        let mut work = self.work;
        let facts = self.code.facts(frame.function);
        let position = Position { frame, ip };
        let record_hot = self.code.records_hot();
        let previous_depth = if record_hot { self.stack.depth() } else { 0 };
        let stepped = self.step_outlined::<true>(&instruction, position, facts, &mut work);
        if record_hot && self.stack.depth() > previous_depth {
            self.record_new_frames(previous_depth);
        }
        self.work = work;
        Ok(match stepped {
            Step::Done(ip) => {
                self.publish(ip);
                Progress::Advanced
            }
            Step::Switched(next) => {
                self.publish(next.ip);
                Progress::Advanced
            }
            Step::Slow => {
                self.publish(ip);
                Progress::Slow
            }
            Step::Yield => Progress::Yield,
        })
    }
}
