//! A few instructions of the current frame, for a compiled body that has no
//! code for them (`crate::aot2::bridge`).

use std::ops::Range;

use phera_bytecode::Instruction;
use phera_extension_api::NativeError;

use super::{BatchExit, HandedBack, LoopExit, Machine, Position, YIELD_AFTER_STEPS};
use crate::Vm;

impl Vm {
    /// Runs instructions of the current frame, the one at depth `stop`, as
    /// [`Vm::run_batch`] does. `None`: the frame stands outside `range`, or
    /// one it called is on top of it.
    pub(crate) fn run_range(
        &mut self,
        range: &Range<usize>,
        stop: usize,
        work: &mut usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        loop {
            let mut machine = self.stepping_machine(stop, *work, true);
            let exit = machine.run_range(range);
            *work = machine.work;
            let pending_error = machine.pending_error.take();
            let instruction = match exit {
                LoopExit::Outside => return Ok(None),
                LoopExit::Slow(instruction) => instruction,
                LoopExit::Destructors => return Ok(Some(BatchExit::Destructors)),
                LoopExit::Yield => match self.call_stack.handed_back.take() {
                    Some(HandedBack::Lean(replay)) => {
                        match self.after_lean::<true>(*replay, work)? {
                            Some(exit) => return Ok(Some(exit)),
                            None => continue,
                        }
                    }
                    Some(HandedBack::Method(call)) => {
                        match self.after_site_call::<true>(*call, work)? {
                            Some(exit) => return Ok(Some(exit)),
                            None => continue,
                        }
                    }
                    // A built-in with callbacks that the loop started: this
                    // frame called it, so it goes on here once that is done.
                    Some(HandedBack::NativeLoop(turn)) => {
                        self.continue_native_loop(turn)?;
                        if self.native_loop_waits() {
                            return Ok(Some(BatchExit::Handlers));
                        }
                        if self.destructors_due() {
                            return Ok(Some(BatchExit::Destructors));
                        }
                        if self.pending_callbacks || self.generator_releases_pending() {
                            return Ok(Some(BatchExit::Handlers));
                        }
                        continue;
                    }
                    Some(HandedBack::Native(_)) => {
                        return Err(internal_error!("a return out of a range"));
                    }
                    None => {
                        *work = 0;
                        return Ok(Some(BatchExit::Yield));
                    }
                },
                LoopExit::Error => {
                    return Err(pending_error
                        .map_or_else(|| internal_error!("missing pending error"), |error| *error));
                }
                LoopExit::Invalid | LoopExit::Aot2 => {
                    return Err(internal_error!("invalid IP"));
                }
            };
            *work += 1;
            let exit = match instruction {
                Instruction::Call { dst, .. } if self.calls_plain_native() => {
                    self.call_lean_native(dst)
                }
                Instruction::CallNativeDirect {
                    function,
                    args,
                    count,
                    dst,
                    ..
                } => self.call_native_direct(function, args, count, dst),
                _ => {
                    if self.call_stack.last_call().is_some_and(|call| {
                        matches!(
                            call.callee,
                            crate::calls::prepared_call::PreparedCallee::Native(_)
                        )
                    }) {
                        self.describe_native_call(&instruction);
                    }
                    if self.generator_releases.is_some() {
                        self.execute::<true>(instruction, stop, work)
                    } else {
                        self.execute::<false>(instruction, stop, work)
                    }
                }
            };
            if let Some(exit) = exit?
                && let Some(exit) = self.settle_below(exit, stop)?
            {
                return Ok(Some(exit));
            }
            if self.destructors_due() {
                return Ok(Some(BatchExit::Destructors));
            }
            if self.pending_callbacks || self.generator_releases_pending() {
                return Ok(Some(BatchExit::Handlers));
            }
            if *work >= YIELD_AFTER_STEPS {
                *work = 0;
                return Ok(Some(BatchExit::Yield));
            }
        }
    }
}

impl Machine<'_> {
    #[inline(never)]
    fn run_range(&mut self, range: &Range<usize>) -> LoopExit {
        loop {
            let Some(&frame) = self.stack.current() else {
                return LoopExit::Invalid;
            };
            let ip = frame.ip();
            if self.stack.depth() != self.stop || !range.contains(&ip) {
                return LoopExit::Outside;
            }
            // Releasing an object can only need a destructor once one is due.
            let next = match self.ids.has_due() {
                true => self.interpret_one::<true>(frame, ip, false),
                false => self.interpret_one::<false>(frame, ip, false),
            };
            match next {
                Ok(Position { ip, .. }) => self.publish(ip),
                Err(exit) => return exit,
            }
        }
    }
}
