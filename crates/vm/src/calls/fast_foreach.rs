//! The start and end of a `foreach` over an array, in the interpreter loop.
//!
//! ```php
//! foreach ($rows as $row) { ... }   // IterStart, IterNext..., IterEnd
//! ```
//!
//! A `foreach` by value over an array iterates over the array as it was
//! when the loop started: the iterator keeps its own owner of it, in the
//! frame's slot for that loop (`FrameExtras::iterators`, one slot per
//! `foreach` of the function, by the compiler's number). The loop's
//! `IterNext` step already walks that owner; these two steps make and drop
//! it, as `Vm::iter_start` and `Vm::end_iterator` do.
//!
//! Everything else answers [`Step::Slow`] having changed nothing: objects
//! (their own iteration, hooks, `Traversable`), values that are not arrays
//! (PHP's warning), undefined variables and PHP references, a slot still
//! in use, a by-reference loop's state, and the guarded loop, where the
//! array let go of at the end could leave a destructor due.

use phera_bytecode::{IterId, Reg};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::{IteratorState, TraversalMode};

impl Machine<'_> {
    /// `IterStart` of an array. Making the frame's side table marks the
    /// frame, so the step continues with the frame as it now is.
    pub(super) fn start_array_iteration<const GUARDED: bool>(
        &mut self,
        position: Position,
        iterator: IterId,
        source: Reg,
    ) -> Step {
        let slot = position.frame.base() + source.index();
        let snapshot = match self.registers.window(slot, 1) {
            [Some(Value::EmptyArray)] => {
                // Fast-skip `foreach ([] as ...)` without touching FrameExtras or iterators!
                let instructions = self.code.instructions(position.frame.function);
                let skip_end = match instructions.get(position.ip) {
                    Some(
                        phera_bytecode::Instruction::IterNext { iter, end, .. }
                        | phera_bytecode::Instruction::IterNextKeyed { iter, end, .. },
                    ) if *iter == iterator => match instructions.get(end.index()) {
                        Some(phera_bytecode::Instruction::IterEnd { iter: end_iter })
                            if *end_iter == iterator =>
                        {
                            Some(end.index() + 1)
                        }
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(after_end) = skip_end {
                    return Step::Done(after_end);
                }
                None
            }
            [Some(Value::Array(array))] => Some(array.clone()),
            _ => return Step::Slow,
        };
        let extras = self.stack.current_extras_mut();
        if !extras.iterators.is_free(iterator.0) {
            return Step::Slow;
        }
        extras.iterators.insert(
            iterator.0,
            IteratorState {
                snapshot,
                traversal: None,
                traversal_mode: TraversalMode::Value,
                property_hooks: None,
                source: None,
                position: None,
                started: false,
                bulk_resume: false,
            },
        );
        let Some(&frame) = self.stack.frames().last() else {
            return Step::Slow;
        };
        Step::Switched(Position {
            frame,
            ip: position.ip,
        })
    }

    /// `IterEnd` of a loop over an array snapshot.
    pub(super) fn end_array_iteration<const GUARDED: bool>(
        &mut self,
        position: Position,
        iterator: IterId,
    ) -> Step {
        if !position.frame.has_extras() {
            return Step::Slow;
        }
        let Some(extras) = self.stack.current_extras_present() else {
            return Step::Slow;
        };
        match extras.iterators.take_by_value(iterator.0) {
            Some(state) => {
                drop(state);
                Step::Done(position.ip)
            }
            None => Step::Slow,
        }
    }
}
