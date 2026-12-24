//! A suspended generator can execute register-only instructions in its own window.
//!
//! ```php
//! foreach ((function () { for ($i = 0; $i < 3; ++$i) yield $i; })() as $value) {}
//! ```
//!
//! The scalar interpreter cannot call back into PHP. When it encounters an
//! instruction that needs the VM, the normal resume path installs the frame
//! at that instruction, with the input to the preceding yield already bound.

use phera_bytecode::{Instruction, Reg, RegisterSet};
use phera_extension_api::{GeneratorOperation, NativeError, NativeResult, traversal::IteratorStep};
use phera_value::{Object, Value};

use crate::{
    Vm,
    calls::execution_loop::YIELD_AFTER_STEPS,
    fast::{ScalarStep, clear_set, scalar_step},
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
                    self.resume_window(leaf, sent).map(|()| result(leaf))
                })?;
                if outcome.is_some() {
                    generator.first_yield = false;
                }
                return Ok(outcome);
            }
            Ok(self.resume_window(generator, sent).map(|()| {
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

    #[inline]
    fn resume_window(&mut self, generator: &mut Generator, sent: &Value) -> Option<()> {
        match self.object_ids.has_due() {
            true => self.run_in_place::<true>(generator, sent),
            false => self.run_in_place::<false>(generator, sent),
        }
    }

    /// The cached delegate can be shared. It qualifies only while it still has
    /// a local yield; finishing or delegating again requires the iterative driver.
    /// `DUE`: a destructor is due somewhere, so an instruction whose release
    /// would run one is left to the regular driver.
    fn run_in_place<const DUE: bool>(
        &mut self,
        generator: &mut Generator,
        sent: &Value,
    ) -> Option<()> {
        if generator.reference {
            return None;
        }
        let State::Yielded(frame, received) = &mut generator.state else {
            return None;
        };
        let instructions = self.code.instructions(frame.frame.function);
        let mut ip = frame.frame.ip();
        let registers = &mut frame.local_registers()?;
        let mut work = 0;
        let mut executed = 0;
        // A yield statement discards the send result. The caller still owns
        // it, so clearing the destination directly has the same lifetime as
        // first duplicating the input and immediately dropping that copy.
        let destination = registers.get_mut(received.index())?;
        if DUE && destination.as_ref().is_some_and(Value::release_runs_code) {
            return None;
        }
        if matches!(instructions.get(ip), Some(Instruction::Clear { reg }) if reg == received) {
            *destination = None;
            ip += 1;
            executed += 1;
        } else {
            *destination = Some(crate::fast::duplicate(sent));
        }
        let yielded = loop {
            let Some(instruction) = instructions.get(ip) else {
                break None;
            };
            let mut next = ip + 1;
            if let &Instruction::Yield { dst, key, value } = instruction {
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
            }
            if DUE && release_runs_code(instruction, registers) {
                break None;
            }
            if scalar_step::<false, _>(instruction, registers, &mut next) == ScalarStep::Complete {
                executed += 1;
                let backward = next <= ip;
                ip = next;
                if backward {
                    work += 1;
                    if work >= YIELD_AFTER_STEPS {
                        break None;
                    }
                }
                continue;
            }
            if let &Instruction::ClearSet { registers: cleared } = instruction {
                if clear_set::<false, _>(cleared, registers, &mut next) != ScalarStep::Complete {
                    break None;
                }
                executed += 1;
                ip = next;
                continue;
            }
            break None;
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

/// Whether what one of the instructions `scalar_step` and `clear_set` know
/// gives up would run PHP code.
fn release_runs_code(
    instruction: &Instruction,
    registers: &crate::calls::registers::Tail<'_>,
) -> bool {
    use Instruction as I;
    let runs = |register: Reg| {
        let old = registers.get(register.index());
        old.as_deref()
            .and_then(Option::as_ref)
            .is_some_and(Value::release_runs_code)
    };
    match *instruction {
        I::LoadInt { dst, .. }
        | I::LoadNull { dst }
        | I::LoadBool { dst, .. }
        | I::BuiltinUnary { dst, .. }
        | I::NamespacedBuiltin { dst, .. }
        | I::Unary { dst, .. }
        | I::Move { dst, .. }
        | I::Binary { dst, .. }
        | I::BinaryInt { dst, .. } => runs(dst),
        I::Assign { local, .. } | I::AssignTake { local, .. } => runs(local),
        I::Clear { reg } => runs(reg),
        // Two registers may hold the last two owners of one value.
        I::ClearSet { registers: cleared } => {
            let others = (0..RegisterSet::SPAN)
                .filter(|&offset| cleared.others >> offset & 1 != 0)
                .map(|offset| Reg(cleared.first.0 + 1 + offset));
            let held: smallvec::SmallVec<[_; 8]> = std::iter::once(cleared.first)
                .chain(others)
                .filter_map(|register| registers.get(register.index()))
                .collect();
            phera_value::releases_run_code(held.iter().filter_map(|value| (**value).as_ref()))
        }
        // These release numbers and strings at most.
        I::Nop
        | I::Jump { .. }
        | I::JumpIf { .. }
        | I::JumpIfNot { .. }
        | I::JumpIfNull { .. }
        | I::JumpIfNotNull { .. }
        | I::BinaryIntBranch { .. }
        | I::BinaryIntBranchIf { .. }
        | I::BinaryBranch { .. }
        | I::BinaryBranchIf { .. }
        | I::AssignOp { .. }
        | I::AssignOpTake { .. }
        | I::IncLocalJump { .. }
        | I::IncDecLocal { .. }
        | I::AppendLocal { .. }
        | I::UnsetLocal { .. } => false,
        _ => true,
    }
}

/// Absent operands are distinct from operands referring to an undefined local.
fn read_operand(
    operand: Option<Reg>,
    registers: &crate::calls::registers::Tail<'_>,
) -> Option<Option<Value>> {
    match operand {
        Some(register) => {
            let operand = registers.get(register.index());
            let value = operand.as_deref()?.as_ref()?;
            Some(Some(match value {
                Value::Reference(_) => value.deref().clone(),
                other => crate::fast::duplicate(other),
            }))
        }
        None => Some(None),
    }
}
