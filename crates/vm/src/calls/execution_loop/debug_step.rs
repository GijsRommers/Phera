//! A connected debugger publishes one guarded instruction at a time.
//!
//! `$this->routes = new RouteCollection;` must use the same constructor,
//! call, and register paths whether or not an IDE is attached.

use phera_bytecode::Instruction;
use phera_extension_api::NativeError;

use crate::Vm;
use crate::fast::{ScalarStep, any_index_step, clear_set, scalar_step};

use super::{BatchExit, HandedBack, Machine, Position, Step, YIELD_AFTER_STEPS};
use crate::calls::window_natives::Natives;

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
        // The debugger's step leaves native calls to the VM.
        let mut machine = self.stepping_machine(stop, *work, false);
        let progress = machine.debug_step(instruction)?;
        *work = machine.work;
        self.executed_instructions += 1;
        match progress {
            Progress::Advanced => Ok(None),
            // As the batch loop does with what the loop hands over.
            Progress::Yield => match self.call_stack.handed_back.take() {
                // A lean native call ran and raised something
                // (`calls::lean_natives`).
                Some(HandedBack::Lean(replay)) => self.replay_lean(*replay),
                // A callback returned to its built-in, which takes its next
                // step: `array_map()` has a frame again, or its result.
                Some(HandedBack::NativeLoop(turn)) => {
                    self.continue_native_loop(turn)?;
                    Ok(self.native_loop_waits().then_some(BatchExit::Handlers))
                }
                Some(HandedBack::Method(call)) => self.after_site_call::<true>(*call, work),
                Some(HandedBack::Native(value)) => Ok(Some(BatchExit::Returned(value))),
                None => {
                    self.check_execution_time()?;
                    Ok(Some(BatchExit::Yield))
                }
            },
            Progress::Slow => {
                // The VM's handlers need the description of a lean native
                // record, as after the batch loop (`calls::native_calls`).
                self.describe_native_call(&instruction);
                if self.generator_releases.is_some() {
                    self.execute::<true>(instruction, stop, work)
                } else {
                    self.execute::<false>(instruction, stop, work)
                }
            }
        }
    }

    /// A machine for single instructions, where no site tables are at hand.
    pub(super) fn stepping_machine(&mut self, stop: usize, work: usize, lean: bool) -> Machine<'_> {
        Machine {
            code: &self.code,
            classes: &mut self.classes,
            stack: &mut self.call_stack,
            captures: &mut self.closure_captures,
            registers: &mut self.registers,
            fast_stack: &mut self.fast_stack,
            work,
            tier_two_after: super::TIER_TWO_AFTER_STEPS,
            skip_aot2: true,
            executed: 0,
            stop,
            frame_limit: self.frame_limit,
            ids: &self.object_ids,
            registry: &self.registry,
            class_states: &self.class_states,
            enum_cases: &self.enum_cases,
            globals: &self.globals,
            static_variables: &self.static_variables,
            constants: &self.constants,
            property_references: &self.property_references,
            finally_stack: &mut self.finally_stack,
            exception_args: None,
            property_guards: &mut self.property_guards,
            callback_sites: &mut self.native_callback_sites,
            unset_typed_properties: &self.unset_typed_properties,
            echo: None,
            prop_sites: None,
            method_sites: None,
            pending_error: None,
            generator_releases: None,
            natives: Natives {
                registry: &self.registry,
                functions: &self.code.names,
                state: &mut self.state,
                ini_overrides: &self.ini_overrides,
                output: Some(&self.output_writer),
                property_references: &self.property_references,
                lean,
                reflection: self.reflection_cache.as_deref(),
                raised: None,
            },
            count_instructions: self.count_instructions,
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
        let slots = &mut self.registers.tail_mut(frame.base());
        let scalar = match scalar_step::<true, _>(&instruction, slots, &mut ip) {
            ScalarStep::Fallback => match instruction {
                Instruction::FetchIndex {
                    dst,
                    base,
                    index,
                    mode,
                    ..
                } => any_index_step::<true, _>(dst, base, index, mode, slots),
                Instruction::ClearSet { registers } => {
                    clear_set::<true, _>(registers, slots, &mut ip)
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
        let stepped = self.step_outlined::<true>(&instruction, &position, facts, &mut work);
        if record_hot && self.stack.depth() > previous_depth {
            self.record_new_frames(previous_depth);
        }
        self.work = work;
        Ok(match stepped {
            Step::Done(ip) => {
                self.publish(ip);
                Progress::Advanced
            }
            Step::Switched(ip) => {
                self.publish(ip);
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
