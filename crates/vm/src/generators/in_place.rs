//! A suspended generator can execute register-only instructions in its own window.
//!
//! ```php
//! foreach ((function () { for ($i = 0; $i < 3; ++$i) yield $i; })() as $value) {}
//! ```
//!
//! The scalar interpreter cannot call back into PHP. When it encounters an
//! instruction that needs the VM, the normal resume path installs the frame
//! at that instruction, with the input to the preceding yield already bound.

use phera_bytecode::{IncDec, Instruction, Reg, RegisterSet};
use phera_extension_api::{GeneratorOperation, NativeError, NativeResult, traversal::IteratorStep};
use phera_value::{Object, Value, to_bool};

use crate::{
    Vm,
    calls::execution_loop::YIELD_AFTER_STEPS,
    fast::{ScalarStep, integer_arithmetic, integer_condition},
};

use super::{Generator, State, state};

pub(crate) type Element = (Value, Option<Value>);

impl Vm {
    pub(crate) fn resume_generator_operation(
        &mut self,
        object: &Object,
        operation: &GeneratorOperation,
    ) -> Option<NativeResult> {
        match operation {
            GeneratorOperation::Send(value) => self.resume_in_place(object, value, |generator| {
                generator
                    .item
                    .as_ref()
                    .map_or(Value::Null, |item| item.value.deref().clone())
            }),
            GeneratorOperation::Method(IteratorStep::Advance)
            | GeneratorOperation::Cursor {
                step: IteratorStep::Advance,
                ..
            } => self.resume_in_place(object, &Value::Null, |_| Value::Null),
            _ => None,
        }
    }

    pub(crate) fn resume_generator_element(
        &mut self,
        object: &Object,
        with_key: bool,
    ) -> Option<Result<Element, NativeError>> {
        self.resume_in_place(object, &Value::Null, |generator| {
            let item = generator.item.as_ref();
            let value = item.map_or(Value::Null, |item| item.value.deref().clone());
            let key = if with_key {
                item.map(|item| item.key.clone())
            } else {
                None
            };
            (value, key)
        })
    }

    fn resume_in_place<T>(
        &mut self,
        object: &Object,
        sent: &Value,
        result: impl FnOnce(&Generator) -> T,
    ) -> Option<Result<T, NativeError>> {
        // The regular driver publishes the resumed frame so a connected IDE
        // can stop before the generator's next source line.
        if self.debugger.is_some() || self.pending_callbacks || self.generator_releases_pending() {
            return None;
        }
        match state(object, |generator| {
            if let Some(leaf) = generator.delegation_leaf() {
                let outcome = state(&leaf, |leaf| {
                    self.run_in_place(leaf, sent).map(|()| result(leaf))
                })?;
                if outcome.is_some() {
                    generator.first_yield = false;
                }
                return Ok(outcome);
            }
            Ok(self.run_in_place(generator, sent).map(|()| {
                generator.first_yield = false;
                result(generator)
            }))
        })
        .and_then(|result| result)
        {
            Ok(result) => result.map(Ok),
            Err(error) => Some(Err(error)),
        }
    }

    /// The cached delegate can be shared. It qualifies only while it still has
    /// a local yield; finishing or delegating again requires the iterative driver.
    fn run_in_place(&mut self, generator: &mut Generator, sent: &Value) -> Option<()> {
        // While a destructor is due somewhere, a simple instruction may
        // release its object: the regular driver, whose loop looks, runs.
        if generator.reference || self.object_ids.has_due() {
            return None;
        }
        let State::Yielded(frame, received) = &mut generator.state else {
            return None;
        };
        let instructions = self.code.instructions(frame.frame.function);
        let mut ip = frame.frame.ip();
        let registers = frame.local_registers()?;
        *registers.get_mut(received.index())? = Some(crate::fast::duplicate(sent));

        let mut work = 0;
        let mut executed = 0;
        let yielded = loop {
            let Some(instruction) = instructions.get(ip) else {
                break None;
            };
            let mut next = ip + 1;
            if in_place_scalar_step(instruction, registers, &mut next) == ScalarStep::Complete {
                executed += 1;
                if next <= ip {
                    work += 1;
                }
                ip = next;
                if work < YIELD_AFTER_STEPS {
                    continue;
                }
                break None;
            }
            if let &Instruction::ClearSet { registers: cleared } = instruction {
                if !in_place_clear_set(cleared, registers) {
                    break None;
                }
                executed += 1;
                ip = next;
                continue;
            }
            let &Instruction::Yield { dst, key, value } = instruction else {
                break None;
            };
            let Some(key) = read_operand(key, registers) else {
                break None;
            };
            let Some(value) = read_operand(value, registers) else {
                break None;
            };
            if self.generator_releases_pending() {
                break None;
            }
            executed += 1;
            ip = next;
            break Some((dst, key, value.unwrap_or_default()));
        };
        self.executed_instructions += executed;
        frame.frame.set_ip(ip);
        if let Some((destination, key, value)) = yielded {
            *received = destination;
            generator.publish(key, value);
            Some(())
        } else {
            let old = std::mem::replace(&mut generator.state, State::Running);
            if let State::Yielded(frame, _) = old {
                generator.state = State::Ready(frame);
            }
            None
        }
    }
}

/// Compact scalar step operating directly on a suspended generator's
/// `Option<Value>` register window.
#[inline(always)]
pub(crate) fn in_place_scalar_step(
    instruction: &Instruction,
    slots: &mut [Option<Value>],
    ip: &mut usize,
) -> ScalarStep {
    let put = |slots: &mut [Option<Value>], reg: Reg, value: Value| -> ScalarStep {
        match slots.get_mut(reg.index()) {
            Some(slot) => {
                *slot = Some(value);
                ScalarStep::Complete
            }
            None => ScalarStep::Fallback,
        }
    };
    let int_at = |slots: &[Option<Value>], reg: Reg| -> Option<i64> {
        match slots.get(reg.index()) {
            Some(Some(Value::Int(i))) => Some(*i),
            _ => None,
        }
    };
    match *instruction {
        Instruction::Nop => ScalarStep::Complete,
        Instruction::LoadInt { dst, value } => put(slots, dst, Value::Int(i64::from(value))),
        Instruction::LoadNull { dst } => put(slots, dst, Value::Null),
        Instruction::LoadBool { dst, value } => put(slots, dst, Value::Bool(value)),
        Instruction::Move { dst, src } => {
            let Some(Some(value)) = slots.get(src.index()) else {
                return ScalarStep::Fallback;
            };
            let val = crate::fast::duplicate(&value.deref());
            put(slots, dst, val)
        }
        Instruction::Assign { local, src } => {
            if matches!(slots.get(local.index()), Some(Some(Value::Reference(_)))) {
                return ScalarStep::Fallback;
            }
            let Some(Some(value)) = slots.get(src.index()) else {
                return ScalarStep::Fallback;
            };
            let val = crate::fast::duplicate(&value.deref());
            put(slots, local, val)
        }
        Instruction::AssignTake { local, src } => {
            match (slots.get(local.index()), slots.get(src.index())) {
                (Some(Some(Value::Reference(_))), _)
                | (_, Some(Some(Value::Reference(_)) | None))
                | (None, _) => return ScalarStep::Fallback,
                _ => {}
            }
            let Some(value) = slots.get_mut(src.index()).and_then(Option::take) else {
                return ScalarStep::Fallback;
            };
            put(slots, local, value)
        }
        Instruction::BinaryInt { op, dst, lhs, rhs } => {
            let Some(left) = int_at(slots, lhs) else {
                return ScalarStep::Fallback;
            };
            if let Some(res) = integer_arithmetic(op, left, i64::from(rhs)) {
                return put(slots, dst, Value::Int(res));
            }
            match integer_condition(op, left, i64::from(rhs)) {
                Some(c) => put(slots, dst, Value::Bool(c)),
                None => ScalarStep::Fallback,
            }
        }
        Instruction::Binary { op, dst, lhs, rhs } => {
            let (Some(left), Some(right)) = (int_at(slots, lhs), int_at(slots, rhs)) else {
                return ScalarStep::Fallback;
            };
            if let Some(res) = integer_arithmetic(op, left, right) {
                return put(slots, dst, Value::Int(res));
            }
            match integer_condition(op, left, right) {
                Some(c) => put(slots, dst, Value::Bool(c)),
                None => ScalarStep::Fallback,
            }
        }
        Instruction::BinaryIntBranch {
            op,
            lhs,
            rhs,
            target,
        }
        | Instruction::BinaryIntBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => {
            let Some(left) = int_at(slots, lhs) else {
                return ScalarStep::Fallback;
            };
            let Some(cond) = integer_condition(op, left, i64::from(rhs)) else {
                return ScalarStep::Fallback;
            };
            if cond == matches!(instruction, Instruction::BinaryIntBranchIf { .. }) {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        Instruction::BinaryBranch {
            op,
            lhs,
            rhs,
            target,
        }
        | Instruction::BinaryBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => {
            let (Some(left), Some(right)) = (int_at(slots, lhs), int_at(slots, rhs)) else {
                return ScalarStep::Fallback;
            };
            let Some(cond) = integer_condition(op, left, right) else {
                return ScalarStep::Fallback;
            };
            if cond == matches!(instruction, Instruction::BinaryBranchIf { .. }) {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        Instruction::AssignOp { op, local, src } | Instruction::AssignOpTake { op, local, src } => {
            let (Some(left), Some(right)) = (int_at(slots, local), int_at(slots, src)) else {
                return ScalarStep::Fallback;
            };
            let Some(res) = integer_arithmetic(op, left, right) else {
                return ScalarStep::Fallback;
            };
            put(slots, local, Value::Int(res))
        }
        Instruction::IncLocalJump {
            local,
            delta,
            target,
        } => {
            let Some(Some(Value::Int(val))) = slots.get_mut(local.index()) else {
                return ScalarStep::Fallback;
            };
            let Some(next) = val.checked_add(i64::from(delta)) else {
                return ScalarStep::Fallback;
            };
            *val = next;
            *ip = target.index();
            ScalarStep::Complete
        }
        Instruction::IncDecLocal { mode, dst, local } => {
            let Some(Some(Value::Int(val))) = slots.get_mut(local.index()) else {
                return ScalarStep::Fallback;
            };
            let old = *val;
            let step = match mode {
                IncDec::PreIncrement | IncDec::PostIncrement => 1,
                IncDec::PreDecrement | IncDec::PostDecrement => -1,
            };
            let Some(new) = old.checked_add(step) else {
                return ScalarStep::Fallback;
            };
            *val = new;
            let res = match mode {
                IncDec::PostIncrement | IncDec::PostDecrement => old,
                IncDec::PreIncrement | IncDec::PreDecrement => new,
            };
            put(slots, dst, Value::Int(res))
        }
        Instruction::Jump { target } => {
            *ip = target.index();
            ScalarStep::Complete
        }
        Instruction::JumpIf { condition, target }
        | Instruction::JumpIfNot { condition, target } => {
            let Some(Some(value)) = slots.get(condition.index()) else {
                return ScalarStep::Fallback;
            };
            let truthy = match value {
                Value::Bool(b) => *b,
                other => to_bool(other),
            };
            if truthy == matches!(instruction, Instruction::JumpIf { .. }) {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        Instruction::Clear { reg } => match slots.get_mut(reg.index()) {
            Some(slot) => {
                *slot = None;
                ScalarStep::Complete
            }
            None => ScalarStep::Fallback,
        },
        _ => ScalarStep::Fallback,
    }
}

fn in_place_clear_set(registers: RegisterSet, slots: &mut [Option<Value>]) -> bool {
    for reg in registers.iter() {
        let Some(slot) = slots.get_mut(reg.index()) else {
            return false;
        };
        *slot = None;
    }
    true
}

/// Absent operands are distinct from operands referring to an undefined local.
fn read_operand(operand: Option<Reg>, registers: &[Option<Value>]) -> Option<Option<Value>> {
    match operand {
        Some(register) => {
            let value = registers.get(register.index())?.as_ref()?;
            Some(Some(match value {
                Value::Reference(_) => value.deref().clone(),
                other => crate::fast::duplicate(other),
            }))
        }
        None => Some(None),
    }
}
