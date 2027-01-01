//! An object where PHP wants text: its `__toString()` entered from the
//! interpreter loop.
//!
//! ```php
//! $name = (string) $uuid;       // the call alone
//! $line = 'id: ' . $uuid;       // the call, then the text beside it
//! $line = "id: {$uuid}.";       // as `$line .= $uuid`
//! ```
//!
//! The method runs as the frame of an ordinary call whose result goes to the
//! register of the conversion. For a `.` that frame also knows the other
//! operand ([`Joined`]), a register of the caller that no PHP code can reach
//! until then, and the return joins the two.
//!
//! An object without a PHP method for it (`SimpleXMLElement`), a lazy one, a
//! variable that is a reference, and a variable of the main script, which
//! any function can change, are the VM's ([`Step::Slow`]), with nothing
//! changed. So is a result that is no string yet: the VM converts it and
//! then joins as here.

use phera_bytecode::{BinaryOp, CastKind, Instruction, Reg, TypeMask};
use phera_value::{Object, Shared, Value};

use crate::calls::discarded_results::frees_on_drop;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::fast_magic::MagicFrame;
use crate::calls::frame::Frame;
use crate::calls::frame_extras::Joined;
use crate::calls::prepared_call::CallKind;
use crate::calls::registers::Registers;
use crate::classes::{Class, MethodBody};
use crate::code_table::{CodeTable, FunctionIndex};
use crate::fast_values::{append_operand, plain_binary};
use crate::function_facts::FunctionShape;

/// The `__toString` of `object`, when it is a PHP method that a plain frame
/// can run.
pub(crate) fn text_method(code: &CodeTable, object: &Shared<Object>) -> Option<FunctionIndex> {
    if object.lazy().is_some() {
        return None;
    }
    let class = object.class.as_any().downcast_ref::<Class>()?;
    let MethodBody::User(function) = class.magic.as_ref()?.to_string.as_ref()?.body else {
        return None;
    };
    if object
        .class
        .cast(object, phera_value::ObjectCast::String)
        .is_some()
    {
        return None;
    }
    let facts = code.facts(function);
    let body = code.function(function);
    // The compiler gives every `__toString` the return type `string`.
    let returns = code
        .unit(facts.unit_first)
        .types
        .get(body.return_type?.index())?;
    (facts.parameters == 0
        && facts.shape == FunctionShape::Plain
        && !body.returns_reference
        && returns.mask == TypeMask::STRING)
        .then_some(function)
}

/// Whether `.` takes the value without a diagnostic or a setting.
pub(crate) fn joins(value: &Value) -> bool {
    matches!(
        value,
        Value::Int(_) | Value::InternedStr(_) | Value::String(_)
    )
}

/// `text`, which a `__toString()` returned, with the operand beside it, in
/// register `place`. `None`, with nothing changed, for operands that `.` does
/// not simply join.
pub(crate) fn join(
    registers: &mut Registers,
    place: usize,
    (first, replaces): (bool, bool),
    text: &Value,
) -> Option<Value> {
    // `$line .= $object` grows the text where it is. An integer has no room
    // to grow in.
    let grows = first
        && replaces
        && matches!(
            registers.one(place).as_slice(),
            [Some(Value::String(_) | Value::InternedStr(_))]
        );
    if grows && let Some(mut line) = registers.take_defined(place) {
        if append_operand(&mut line, text) {
            return Some(line);
        }
        registers.put(place, line);
    }
    let other = registers.value_at(place)?;
    match first {
        true => plain_binary(BinaryOp::Concat, other, text),
        false => plain_binary(BinaryOp::Concat, text, other),
    }
}

impl Machine<'_> {
    /// Enters the `__toString()` that `instruction`, a conversion to text or
    /// a `.`, needs for an operand.
    #[cold]
    #[inline(never)]
    pub(super) fn enter_text_conversion<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: Position,
    ) -> Step {
        let (destination, (left, right), takes) = match *instruction {
            Instruction::Cast {
                to: CastKind::String,
                dst,
                src,
            } => (dst, (src, None), false),
            Instruction::Binary {
                op: BinaryOp::Concat,
                dst,
                lhs,
                rhs,
            } => (dst, (lhs, Some(rhs)), false),
            Instruction::AssignOp {
                op: BinaryOp::Concat,
                local,
                src,
            } => (local, (local, Some(src)), false),
            Instruction::AssignOpTake {
                op: BinaryOp::Concat,
                local,
                src,
            } => (local, (local, Some(src)), true),
            _ => return Step::Slow,
        };
        let base = position.frame.base();
        let held = |register: Reg| self.registers.value_at(base + register.index());
        let (source, joined) = match right {
            None => (left, None),
            Some(right) => match (held(left), held(right)) {
                (Some(Value::Object(_)), Some(text)) if joins(text) => (
                    left,
                    Some(Joined {
                        other: right,
                        first: false,
                    }),
                ),
                (Some(text), Some(Value::Object(_))) if joins(text) => (
                    right,
                    Some(Joined {
                        other: left,
                        first: true,
                    }),
                ),
                _ => return Step::Slow,
            },
        };
        let Some(Value::Object(object)) = held(source) else {
            return Step::Slow;
        };
        // What the destination holds now would go too early, and a reference
        // is assigned through.
        let replaced = held(destination);
        if self.code.facts(position.frame.function).local().is_none()
            || replaced.is_some_and(Value::is_reference)
            || GUARDED && (takes || replaced.is_some_and(frees_on_drop))
            || !self.may_enter_engine_method()
        {
            return Step::Slow;
        }
        let Some(method) = text_method(self.code, object) else {
            return Step::Slow;
        };
        let this = match takes {
            true => self.registers.take(base + source.index()),
            false => Value::Object(object.clone()),
        };
        let start = self.registers.len();
        let first = start + CallKind::Method.prefix();
        self.registers
            .grow_to(first + self.code.facts(method).registers as usize);
        self.registers.put_empty(start, this);
        self.publish(position.ip);
        let kind = joined.map_or(MagicFrame::Plain, MagicFrame::Text);
        self.enter_magic_frame(method, first, Some(destination), kind)
    }

    /// The return of a `__toString()` with an operand beside it.
    #[cold]
    #[inline(never)]
    pub(super) fn leave_joined<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        caller: Frame,
        (source, destination): (Option<Reg>, Reg),
        joined: Joined,
    ) -> Step {
        let Some(text) = source
            .and_then(|source| self.registers.value_at(frame.base() + source.index()))
            .filter(|text| matches!(text, Value::String(_) | Value::InternedStr(_)))
            .cloned()
        else {
            return Step::Slow;
        };
        let place = caller.base() + joined.other.index();
        let how = (joined.first, joined.other == destination);
        let Some(text) = join(self.registers, place, how, &text) else {
            return Step::Slow;
        };
        self.stack.current_extras_mut().joined = None;
        if GUARDED {
            self.keep_collected(frame);
        }
        self.stack.pop_for_return();
        self.finish_plain_return::<GUARDED>(frame, caller, destination, text)
    }
}
