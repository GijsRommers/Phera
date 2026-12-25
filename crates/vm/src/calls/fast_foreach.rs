//! The start and end of a `foreach` over an array, in the interpreter loop.
//!
//! ```php
//! foreach ($rows as $row) { ... }   // IterStart, IterNext..., IterEnd
//! ```
//!
//! A `foreach` by value over an array iterates over the array as it was
//! when the loop started: the iterator keeps its own owner of it, in the
//! frame's slot for that loop (`CallStack::iterators`, one slot per
//! `foreach` of the function, by the compiler's number). The loop's
//! `IterNext` step already walks that owner; these two steps make and drop
//! it, as `Vm::iter_start` and `Vm::end_iterator` do.
//!
//! Everything else answers [`Step::Slow`] having changed nothing: objects
//! (their own iteration, hooks, `Traversable`), values that are not arrays
//! (PHP's warning), undefined variables, a slot still in use and a
//! by-reference loop's state (`fast_references`).

use phera_bytecode::{Instruction, IterId, Reg};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};

impl Machine<'_> {
    /// `IterStart` of an array. The frame's first loop marks the frame, so
    /// the step then continues with the frame as it now is. With
    /// `skips_empty`, a loop over no elements goes to its end at once and
    /// needs no state: its `IterEnd` finds none.
    pub(super) fn start_array_iteration<const GUARDED: bool>(
        &mut self,
        position: Position,
        iterator: IterId,
        source: Reg,
        skips_empty: bool,
    ) -> Step {
        let slot = position.frame.base() + source.index();
        let operand = self.registers.one(slot);
        let [Some(value)] = operand.as_slice() else {
            return Step::Slow;
        };
        let held;
        let array = match value {
            Value::Array(array) => array,
            Value::Reference(cell) => {
                held = cell.try_borrow();
                match held.as_deref() {
                    Ok(Value::Array(array)) => array,
                    _ => return Step::Slow,
                }
            }
            _ => return Step::Slow,
        };
        if skips_empty
            && array.is_empty()
            && let Some(end) = self.end_of_first_round(position, iterator)
        {
            return Step::Done(end);
        }
        if !self
            .stack
            .current_iterators_mut()
            .start_array(iterator.0, array)
        {
            return Step::Slow;
        }
        match position.frame.has_iterators() {
            true => Step::Done(position.ip),
            false => Step::Switched(position.ip),
        }
    }

    /// Where the loop ends, from the first round that comes next. (The
    /// `end` of `IterStart` itself is not filled in by the compiler.)
    #[inline(always)]
    fn end_of_first_round(&self, position: Position, iterator: IterId) -> Option<usize> {
        let function = self.code.function(position.frame.function);
        match *function.instructions.get(position.ip)? {
            Instruction::IterNext { iter, end, .. }
            | Instruction::IterNextKeyed { iter, end, .. }
                if iter == iterator =>
            {
                Some(end.index())
            }
            _ => None,
        }
    }

    /// `IterEnd` of a loop over an array snapshot. The frame's last loop
    /// takes its mark off the frame, which then returns plainly, so the step
    /// continues with the frame as it now is.
    pub(super) fn end_array_iteration<const GUARDED: bool>(
        &mut self,
        position: Position,
        iterator: IterId,
    ) -> Step {
        // A `break` ends the loop before the end of the loop does again.
        if !position.frame.has_iterators() {
            return Step::Done(position.ip);
        }
        let Some(iterators) = self.stack.current_iterators_present() else {
            return Step::Slow;
        };
        let Some(state) = iterators.take_by_value(iterator.0) else {
            return Step::Slow;
        };
        let last = iterators.is_empty();
        drop(state);
        if !last {
            return Step::Done(position.ip);
        }
        let Some(frame) = self.stack.current_mut() else {
            return Step::Slow;
        };
        frame.unmark_iterators();
        // The guarded loop may leave for a destructor the array's release
        // made due: it goes on after this instruction.
        frame.set_ip(position.ip);
        Step::Switched(position.ip)
    }
}
