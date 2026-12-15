//! A call whose arguments need no call of their own, entered in one step.
//!
//! ```php
//! $row = $this->find($id, 10, static::class);
//! // InitMethodCall, SendLocal, LoadInt, SendValue, FetchClassName, SendTake, Call
//! ```
//!
//! The instruction that finds a PHP callee reserves the callee's window and
//! goes on with what follows it: each send writes its argument straight to
//! its parameter's register, and the loads between them (a literal, a copied
//! variable, a class name, an array element) run in place. When that reaches
//! the `Call`, the frame is pushed around the window: no record of a call
//! being prepared was made, and no argument was moved twice.
//!
//! The first instruction that is anything else (another call among the
//! arguments, an undefined variable, a type to convert, a reference) stops
//! it. Every instruction before that one has run, once and for good, so the
//! window becomes the prepared call it would have been
//! (`calls::prepared_call`) and the loop goes on there as it always did.

use phera_bytecode::{Instruction, Reg};
use phera_value::{Object, Value};
use std::rc::Rc;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::prepared_call::{CallKind, PreparedCall, PreparedCallee};
use crate::classes::ClassIndex;
use crate::code_table::{FunctionIndex, FunctionShape};
use crate::fast::{store_non_rc, store_val};
use crate::function_facts::{FunctionFacts, FunctionLeaf};
use crate::vm_val::VmVal;

impl Machine<'_> {
    /// Call the PHP function `function`, found by the instruction before
    /// `position`: run its sends and its `Call`, as far as they go.
    /// `receiver` is a method's `$this`, owned by the call; a static method has its called
    /// class in `called` instead.
    ///
    /// Only for the loop in which no live object has a destructor: what a
    /// load overwrites is released without looking at whose turn it is.
    #[inline(never)]
    pub(super) fn enter_with_sends(
        &mut self,
        position: Position,
        function: FunctionIndex,
        kind: CallKind,
        receiver: Option<VmVal>,
        called: Option<ClassIndex>,
    ) -> Step {
        use Instruction as I;
        let table = self.code;
        let caller = position.frame.function;
        let caller_base = position.frame.base();
        let code = table.instructions(caller);
        let facts = table.facts(function);
        let start = self.registers.len();
        let base = start + kind.prefix();
        self.registers
            .grow_to(base + super::pending::php_window(table, function));
        let is_static = receiver.is_none();
        if let Some(this) = receiver {
            self.registers.write_val_empty(start, this);
        }
        let mut sent = 0;
        let mut ip = position.ip;
        let destination = loop {
            let Some(instruction) = code.get(ip) else {
                break None;
            };
            let at = Position {
                ip: ip + 1,
                ..position
            };
            // Where the argument came from, if its register gave it up.
            let mut emptied = None;
            let argument = match *instruction {
                I::SendLocal { local: src } | I::SendValue { src, .. } => {
                    let value = self.registers.val_at(caller_base + src.index());
                    if value.is_undef() || value.is_ref_handle() {
                        None
                    } else {
                        self.registers.heap.inc_ref(value);
                        Some(value)
                    }
                }
                I::SendTake { src, .. } => {
                    let slot = caller_base + src.index();
                    emptied = Some(slot);
                    self.registers.take_non_ref_val(slot)
                }
                I::SendConst { constant } => {
                    let literal = table.cache(caller).constants.get(constant.index());
                    literal.map(|literal| self.registers.heap.from_value_ref(literal))
                }
                I::SendPath { path } => {
                    let value = self.path_value(at, path);
                    value.map(|value| self.registers.heap.from_value(value))
                }
                I::LoadInt { dst, value } => {
                    let (slots, rc_bits, heap) = self.registers.tail_parts_mut(caller_base);
                    let value = VmVal::from_i32(value);
                    let _ = store_non_rc::<false, _>(slots, rc_bits, caller_base, heap, dst, value);
                    ip += 1;
                    continue;
                }
                I::Call { dst, .. }
                    if facts.shape == FunctionShape::Plain
                        && sent >= usize::from(facts.required)
                        && self.stack.depth() < self.frame_limit =>
                {
                    break Some(dst);
                }
                _ => match self.operand(at, instruction) {
                    Some((dst, value)) => {
                        let (slots, rc_bits, heap) = self.registers.tail_parts_mut(caller_base);
                        let _ =
                            store_val::<false, _>(slots, rc_bits, caller_base, heap, dst, value);
                        ip += 1;
                        continue;
                    }
                    None => break None,
                },
            };
            let Some(mut value) = argument else {
                break None;
            };
            if !facts.takes_value(sent)
                || (facts.is_typed(sent)
                    && !table.parameter_masks(function)[sent]
                        .intersects(self.registers.heap.own_type(value))
                    && !self.accepts_converted(function, sent, &mut value))
            {
                match emptied {
                    Some(slot) => self.registers.write_val_empty(slot, value),
                    None => {
                        self.registers.heap.dec_ref(value);
                    }
                }
                break None;
            }
            self.registers.write_val_empty(base + sent, value);
            sent += 1;
            ip += 1;
        };
        let at = Position { ip, ..position };
        let Some(destination) = destination else {
            let mut call = PreparedCall::of_kind(PreparedCallee::Php(function), kind, start);
            if sent > 0 {
                call.mark_sent(sent - 1, true);
            }
            if is_static && called != facts.class() {
                call.called = called;
            }
            return self.prepare_from(at, call);
        };
        let after = Position { ip: ip + 1, ..at };
        if kind != CallKind::Constructor
            && let Some(value) = self.entered_leaf(function, facts, (start, base, sent))
        {
            self.registers.release_prepared(start, base + sent);
            return self.finish_leaf(after, destination, value, function);
        }
        self.publish(after.ip);
        let mut frame = Frame::of_kind(function, kind, base, Some(destination))
            .with_fast_return(kind != CallKind::Constructor && facts.is_fast_return());
        if sent < usize::from(facts.parameters) {
            frame = frame.with_passed(sent);
        }
        self.stack.push(frame);
        if is_static
            && let Some(called) = called
            && Some(called) != facts.class()
        {
            self.stack.set_called(called);
            frame.mark_called();
        }
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(Position { frame, ip: 0 })
    }

    /// [`Self::accepts_on_second_look`] of an owned register value, which
    /// becomes the float an `int` is passed as.
    #[inline(never)]
    fn accepts_converted(
        &mut self,
        function: FunctionIndex,
        index: usize,
        argument: &mut VmVal,
    ) -> bool {
        let mut value = self.registers.heap.to_value_defined(*argument);
        if !self.accepts_on_second_look(function, index, &mut value) {
            return false;
        }
        if let Value::Float(float) = value {
            self.registers.heap.dec_ref(*argument);
            *argument = VmVal::from_f64(float);
        }
        true
    }

    /// The register and owned value of a load that feeds a later send, when
    /// the loop itself would finish it without the VM. Nothing is stored yet.
    #[inline(never)]
    pub(super) fn operand(
        &mut self,
        position: Position,
        load: &Instruction,
    ) -> Option<(Reg, VmVal)> {
        use Instruction as I;
        let caller = position.frame.function;
        let base = position.frame.base();
        Some(match *load {
            I::Move { dst, src } => {
                let value = self.registers.val_at(base + src.index());
                if value.is_undef() {
                    return None;
                }
                (dst, self.registers.heap.duplicate_deref(value))
            }
            I::FetchClassName { dst, class } => {
                let name = self.class_name(position, class)?;
                (dst, self.registers.heap.from_value(name))
            }
            I::FetchIndex {
                dst,
                base: array,
                index,
                mode,
                ..
            } => {
                let (slots, _, heap) = self.registers.tail_parts_mut(base);
                (
                    dst,
                    crate::fast_values::array_element_vm(slots, heap, array, index, mode)?,
                )
            }
            I::LoadConst { dst, constant } => {
                let constants = &self.code.cache(caller).constants;
                let literal = constants.get(constant.index())?;
                (dst, self.registers.heap.from_value_ref(literal))
            }
            I::LoadNull { dst } => (dst, VmVal::NULL),
            I::LoadBool { dst, value } => (dst, VmVal::from_bool(value)),
            _ => return None,
        })
    }

    /// Records the call whose window [`Self::enter_with_sends`] has begun to
    /// fill, and goes on at the instruction it stopped at: a send that binds
    /// a reference or spreads an array runs here too.
    #[inline(never)]
    fn prepare_from(&mut self, position: Position, call: PreparedCall) -> Step {
        self.stack.push_call(call, None);
        match self
            .code
            .instructions(position.frame.function)
            .get(position.ip)
        {
            Some(
                Instruction::SendLocal { .. }
                | Instruction::SendValue { .. }
                | Instruction::SendTake { .. }
                | Instruction::SendPath { .. }
                | Instruction::SendSpread { .. },
            ) => self.continue_call::<false>(position, true),
            _ => Step::Done(position.ip),
        }
    }

    /// The result of a call that needs no frame. Its window starts at
    /// register `start`; the `count` arguments, checked, are from `base` up.
    #[inline(always)]
    fn entered_leaf(
        &self,
        function: FunctionIndex,
        facts: &FunctionFacts,
        (start, base, count): (usize, usize, usize),
    ) -> Option<Value> {
        if facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF != 0 {
            let arguments = self.registers.window_vals(base, count);
            return self.direct_leaf_value(function, facts, arguments);
        }
        if facts.leaf == FunctionLeaf::ReturnParentCall
            && count == 1
            && let Some(this) = self.registers.object_at(start)
            && self.stack.depth().saturating_add(1) < self.frame_limit
        {
            return self.parent_reader_value(function, this, self.registers.val_at(base));
        }
        None
    }

    /// `return parent::offsetGet($key);` where the parent's method is a
    /// native read of the object: its result, without either frame.
    #[inline(never)]
    pub(super) fn parent_reader_value(
        &self,
        function: FunctionIndex,
        this: &Rc<Object>,
        argument: VmVal,
    ) -> Option<Value> {
        let facts = self.code.facts(function);
        let (handler, mask) = self.parent_reader(function)?;
        if (self.classes.has_lazy_objects && this.lazy().is_some())
            || !this
                .class
                .as_any()
                .downcast_ref::<crate::classes::Class>()?
                .derives_from_index(facts.class()?)
        {
            return None;
        }
        let argument = self.registers.heap.to_value(argument)?;
        if !mask.intersects(super::native_signature::native_type(&argument)) {
            return None;
        }
        let value = handler(this, &[Some(argument)])?;
        facts
            .return_mask
            .is_none_or(|mask| super::fast_calls::return_fits(mask, &value))
            .then_some(value)
    }
}
