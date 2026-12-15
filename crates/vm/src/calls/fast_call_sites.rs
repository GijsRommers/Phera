//! The rest of a call that the loop has just prepared.
//!
//! ```php
//! $total = Money::add($amount, 2);   // InitStaticCall, SendLocal, LoadInt, SendValue, Call
//! $line = format_line($row, ', ');   // InitCall, SendLocal, SendConst, Call
//! $point = new Point($x, $this->y);  // New, SendLocal, SendPath, Call
//! ```
//!
//! A call is written out as the instruction that finds the callee, one
//! send per argument (after any code that computes it) and `Call`. The
//! loop leaves its inner loop for every one of them that is not a scalar
//! instruction. When the instruction that found a PHP callee has prepared
//! the call, the sends of arguments that need no code of their own (a
//! local, a literal, a property read) and the `Call` usually come straight
//! after it: [`Machine::continue_call`] runs them there, each by the
//! handler the loop has for it, in their order, at their own positions.
//! The first one that is anything else, or that needs the VM, is where the
//! loop goes on, as it would have anyway; a handler that answers that has
//! changed nothing. So PHP's order of finding the callee and evaluating the
//! arguments, every warning and every `try` range stay as they were.

use phera_bytecode::Instruction;
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};

use crate::fast::{ScalarStep, store_non_rc, store_val};
use crate::vm_val::VmVal;

impl Machine<'_> {
    /// Resume argument processing after a computed argument. A rejected
    /// first send belongs to the outer dispatch, so it must return Slow.
    #[inline(never)]
    pub(super) fn resume_sends<const GUARDED: bool>(
        &mut self,
        position: Position,
        instruction: Instruction,
        work: &mut usize,
    ) -> Step {
        let step = match instruction {
            Instruction::SendLocal { local } => match self.send(position, local) {
                Step::Slow => self.send_reference(position, local),
                step => step,
            },
            Instruction::SendTake { src, .. } => self.send_take(position, src),
            Instruction::SendValue { src, .. } => self.send(position, src),
            Instruction::SendSpread { src } => self.send_array_spread(position, src),
            Instruction::SendPath { path } => self.send_path_value(position, path),
            _ => return Step::Slow,
        };
        if !matches!(step, Step::Done(ip) if ip == position.ip) || !self.runs_lean() {
            return step;
        }
        self.work = *work;
        let done = self.continue_call::<GUARDED>(position, true);
        *work = self.work;
        done
    }

    /// After an instruction that prepared a call to a PHP function: the
    /// literal loads, sends and `Call` from `position` on, as far as they
    /// go.
    ///
    /// `enter` says whether `Call` may push the callee's frame here. It may
    /// only where the loop has handed over its count of work (calls count
    /// towards the next hand-over to other tasks); elsewhere this stops at
    /// `Call`, and the loop's own handler enters.
    #[inline(never)]
    pub(super) fn continue_call<const GUARDED: bool>(
        &mut self,
        position: Position,
        enter: bool,
    ) -> Step {
        if GUARDED && self.ids.has_doomed() {
            return Step::Done(position.ip);
        }
        let table = self.code;
        let code = table.instructions(position.frame.function);
        let mut ip = position.ip;
        loop {
            let Some(&instruction) = code.get(ip) else {
                return Step::Done(ip);
            };
            // Each handler sees the position after its own instruction, as
            // in the loop.
            let at = Position {
                frame: position.frame,
                ip: ip + 1,
            };
            let step = match instruction {
                Instruction::LoadInt { dst, value } => {
                    let base = position.frame.base();
                    let (slots, rc_bits, heap) = self.registers.tail_parts_mut(base);
                    scalar(
                        store_non_rc::<GUARDED, _>(
                            slots,
                            rc_bits,
                            base,
                            heap,
                            dst,
                            VmVal::from_i32(value),
                        ),
                        at,
                    )
                }
                Instruction::LoadNull { dst } => {
                    let base = position.frame.base();
                    let (slots, rc_bits, heap) = self.registers.tail_parts_mut(base);
                    scalar(
                        store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, dst, VmVal::NULL),
                        at,
                    )
                }
                Instruction::LoadBool { dst, value } => {
                    let base = position.frame.base();
                    let (slots, rc_bits, heap) = self.registers.tail_parts_mut(base);
                    scalar(
                        store_non_rc::<GUARDED, _>(
                            slots,
                            rc_bits,
                            base,
                            heap,
                            dst,
                            VmVal::from_bool(value),
                        ),
                        at,
                    )
                }
                Instruction::LoadConst { dst, constant } => self.load_constant(at, dst, constant),
                Instruction::SendLocal { local } => match self.send(at, local) {
                    Step::Slow => self.send_reference(at, local),
                    done => done,
                },
                Instruction::SendValue { src, .. } => self.send(at, src),
                Instruction::SendTake { src, .. } => self.send_take(at, src),
                Instruction::SendConst { .. } => self.literal_step::<GUARDED>(instruction, at),
                Instruction::SendPath { path } => self.send_path_value(at, path),
                Instruction::SendSpread { src, .. } => self.send_array_spread(at, src),
                // A completed native call can also return Done(at.ip). Stop
                // here so a following send still belongs to the outer call.
                Instruction::Call { dst, .. } if enter => {
                    return match self.enter_prepared::<GUARDED>(at, dst) {
                        Step::Slow => Step::Done(ip),
                        step => step,
                    };
                }
                _ => return Step::Done(ip),
            };
            match step {
                // A release in the guarded loop may have made a destructor
                // due: the loop runs it before the next instruction.
                Step::Done(next) if next == at.ip => {
                    if GUARDED && self.ids.has_doomed() {
                        return Step::Done(next);
                    }
                    ip = next;
                }
                // Where the loop goes on: its own handler for this
                // instruction answers the same, and the VM runs it there.
                Step::Slow => return Step::Done(ip),
                done => return done,
            }
        }
    }
}

/// What a literal load the scalar step makes means for the call.
#[inline(always)]
fn scalar(stored: ScalarStep, at: Position) -> Step {
    match stored {
        ScalarStep::Fallback => Step::Slow,
        ScalarStep::Complete | ScalarStep::Released => Step::Done(at.ip),
    }
}

impl Machine<'_> {
    /// Index operands are often copied into temporaries after resolution.
    /// Complete those scalar instructions once, advancing the fallback IP
    /// with each store so a rejected send never re-evaluates an operand.
    #[inline(never)]
    pub(super) fn path_operands(&mut self, mut position: Position) -> Position {
        use Instruction as I;
        let code = self.code.instructions(position.frame.function);
        let Some(tail) = code.get(position.ip..) else {
            return position;
        };
        let operands = match tail {
            [I::Move { .. } | I::LoadInt { .. }, I::SendPath { .. }, ..] => 1,
            [
                I::Move { .. } | I::LoadInt { .. },
                I::Move { .. } | I::LoadInt { .. },
                I::SendPath { .. },
                ..,
            ] => 2,
            _ => return position,
        };
        let base = position.frame.base();
        let (slots, rc_bits, heap) = self.registers.tail_parts_mut(base);
        for instruction in &tail[..operands] {
            let result = match *instruction {
                I::LoadInt { dst, value } => store_non_rc::<false, _>(
                    slots,
                    rc_bits,
                    base,
                    heap,
                    dst,
                    VmVal::from_i32(value),
                ),
                I::Move { dst, src } => {
                    let Some(&val) = slots.get(src.index()) else {
                        break;
                    };
                    if val.is_undef() {
                        break;
                    }
                    let copy = heap.duplicate_deref(val);
                    store_val::<false, _>(slots, rc_bits, base, heap, dst, copy)
                }
                _ => break,
            };
            if result == ScalarStep::Fallback {
                break;
            }
            position.ip += 1;
        }
        position
    }

    /// Fuse a resolved Init and a short run of positional sends through Call.
    /// Keep the original instructions as the deoptimization path (also for
    /// generated bodies). No register changes until every send has passed.
    #[inline(never)]
    pub(super) fn enter_positional(
        &mut self,
        position: Position,
        function: crate::code_table::FunctionIndex,
        kind: super::prepared_call::CallKind,
        receiver: Option<&Value>,
        called: Option<crate::classes::ClassIndex>,
    ) -> Option<Step> {
        use crate::code_table::FunctionShape;
        use Instruction as I;

        let caller = position.frame.function;
        let code = self.code.instructions(caller).get(position.ip..)?;
        let (count, dst) = match code {
            [I::Call { dst, .. }, ..] => (0, *dst),
            [_, I::Call { dst, .. }, ..] => (1, *dst),
            [_, _, I::Call { dst, .. }, ..] => (2, *dst),
            [_, _, _, I::Call { dst, .. }, ..] => (3, *dst),
            [_, _, _, _, I::Call { dst, .. }, ..] => (4, *dst),
            [_, _, _, _, _, I::Call { dst, .. }, ..] => (5, *dst),
            [_, _, _, _, _, _, I::Call { dst, .. }, ..] => (6, *dst),
            _ => return None,
        };
        let facts = self.code.facts(function);
        // The prepared path can complete a native parent-reader wrapper
        // without entering either frame. Preserve that specialization.
        if facts.shape != FunctionShape::Plain
            || facts.leaf == crate::function_facts::FunctionLeaf::ReturnParentCall
            || count < usize::from(facts.required)
            || count > usize::from(facts.parameters)
            || self.stack.depth() >= self.frame_limit
        {
            return None;
        }
        self.enter_window(position, function, kind, receiver, called, count, dst)
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn enter_window(
        &mut self,
        position: Position,
        function: crate::code_table::FunctionIndex,
        kind: super::prepared_call::CallKind,
        receiver: Option<&Value>,
        called: Option<crate::classes::ClassIndex>,
        count: usize,
        dst: phera_bytecode::Reg,
    ) -> Option<Step> {
        use super::frame::Frame;
        use crate::function_facts::FunctionFacts;
        use Instruction as I;
        let caller = position.frame.function;
        let code = self.code.instructions(caller).get(position.ip..)?;
        let facts = self.code.facts(function);
        let mut arguments = [VmVal::UNDEF; 6];
        // Bit `i` is set if `arguments[i]` holds an owned RC handle we allocated/bumped.
        let mut owned_rc = 0u8;
        let mut takes = 0u8;
        let mut ok = true;

        for (index, send) in code[..count].iter().enumerate() {
            if !facts.takes_value(index) {
                ok = false;
                break;
            }
            let mut val = match *send {
                I::SendLocal { local: src }
                | I::SendValue { src, .. }
                | I::SendTake { src, .. } => {
                    let slot = position.frame.base() + src.index();
                    let v = self.registers.val_at(slot);
                    if v.is_undef() || v.is_ref_handle() {
                        ok = false;
                        break;
                    }
                    if matches!(send, I::SendTake { .. }) {
                        // Validate before consuming any temporary. A later
                        // path can use it in the root or any index.
                        if code[index + 1..count].iter().any(|next| match next {
                            I::SendLocal { local: other }
                            | I::SendValue { src: other, .. }
                            | I::SendTake { src: other, .. } => *other == src,
                            I::SendConst { .. } => false,
                            _ => true,
                        }) {
                            ok = false;
                            break;
                        }
                        takes |= 1 << index;
                        if !facts.is_typed(index)
                            || self.code.parameter_masks(function)[index]
                                .intersects(self.registers.heap.own_type(v))
                        {
                            // Defer moving from caller slot until all sends validate.
                            continue;
                        }
                    }
                    self.registers.heap.inc_ref(v);
                    v
                }
                I::SendConst { constant } => {
                    let Some(literal) = self.code.cache(caller).constants.get(constant.index())
                    else {
                        ok = false;
                        break;
                    };
                    self.registers.heap.from_value_ref(literal)
                }
                I::SendPath { path } => {
                    let Some(v) = self.path_value(
                        Position {
                            ip: position.ip + index + 1,
                            ..position
                        },
                        path,
                    ) else {
                        ok = false;
                        break;
                    };
                    self.registers.heap.from_value(v)
                }
                _ => {
                    ok = false;
                    break;
                }
            };
            if facts.is_typed(index)
                && !self.code.parameter_masks(function)[index]
                    .intersects(self.registers.heap.own_type(val))
            {
                let mut value = self.registers.heap.take_value(val).unwrap_or_default();
                if !self.accepts_on_second_look(function, index, &mut value) {
                    ok = false;
                    break;
                }
                val = self.registers.heap.from_value(value);
            }
            arguments[index] = val;
            if val.is_rc() {
                owned_rc |= 1 << index;
            }
        }

        if !ok {
            while owned_rc != 0 {
                let i = owned_rc.trailing_zeros() as usize;
                owned_rc &= owned_rc - 1;
                self.registers.heap.dec_ref_rc(arguments[i]);
            }
            return None;
        }

        let after = Position {
            ip: position.ip + count + 1,
            ..position
        };
        while takes != 0 {
            let index = takes.trailing_zeros() as usize;
            takes &= takes - 1;
            if let I::SendTake { src, .. } = code[index] {
                let taken = self.registers.take_val(position.frame.base() + src.index());
                if arguments[index].is_undef() {
                    arguments[index] = taken;
                    if taken.is_rc() {
                        owned_rc |= 1 << index;
                    }
                } else {
                    self.registers.heap.dec_ref(taken);
                }
            }
        }
        if facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF != 0
            && let Some(value) = self.direct_leaf_value(function, facts, &arguments[..count])
        {
            while owned_rc != 0 {
                let i = owned_rc.trailing_zeros() as usize;
                owned_rc &= owned_rc - 1;
                self.registers.heap.dec_ref_rc(arguments[i]);
            }
            return Some(self.finish_leaf(after, dst, value, function));
        }
        let start = self.registers.len();
        let base = start + kind.prefix();
        // The entire newly grown window is empty. Transfer ownership in
        // one slice operation without per-argument replacement checks.
        self.registers
            .grow_to(base + super::pending::php_window(self.code, function));
        if let Some(this) = receiver {
            self.registers.put_empty(start, this.clone());
        }
        for (i, &arg) in arguments[..count].iter().enumerate() {
            self.registers.write_val_empty(base + i, arg);
        }
        self.publish(after.ip);
        let mut frame = Frame::of_kind(function, kind, base, Some(dst))
            .with_fast_return(facts.is_fast_return());
        if count < usize::from(facts.parameters) {
            frame = frame.with_passed(count);
        }
        self.stack.push(frame);
        if let Some(called) = called
            && Some(called) != facts.class()
        {
            self.stack.set_called(called);
            frame.mark_called();
        }
        Some(if self.spend_work() {
            Step::Yield
        } else {
            Step::Switched(Position { frame, ip: 0 })
        })
    }
}
