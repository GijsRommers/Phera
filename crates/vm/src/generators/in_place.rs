//! A suspended generator can execute register-only instructions in its own window.
//!
//! ```php
//! foreach ((function () { for ($i = 0; $i < 3; ++$i) yield $i; })() as $value) {}
//! ```
//!
//! The scalar interpreter cannot call back into PHP. When it encounters an
//! instruction that needs the VM, the normal resume path installs the frame
//! at that instruction, with the input to the preceding yield already bound.

use phera_bytecode::{Instruction, Reg};
use phera_extension_api::{GeneratorOperation, NativeError, NativeResult, traversal::IteratorStep};
use phera_value::{Object, ObjectIds, Value};

use crate::{
    Vm,
    calls::execution_loop::YIELD_AFTER_STEPS,
    code_table::CodeTable,
    fast::{ScalarStep, clear_set, scalar_step},
    fast_values::value_step_on_window,
    iteration::{keyed_step, snapshot_step},
};

use super::{Generator, Item, State, delegation::Delegate, state};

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
        if generator.reference || generator.needs_frame || self.object_ids.has_due() {
            return None;
        }
        run(
            &self.code,
            generator,
            sent,
            (Some(&self.object_ids), &mut self.executed_instructions),
        )
    }
}

/// How far a generator came without its frame on the stack.
pub(super) enum Progress {
    /// To its next `yield`.
    Yielded,
    /// To an instruction that needs the frame, or not at all.
    Stopped,
}

/// Lets a generator, or the one it delegates to, go on in place. `take` gets
/// the element that it yields.
#[inline]
pub(super) fn resume(
    code: &CodeTable,
    object: &Object,
    sent: &Value,
    (due, executed): (Option<&ObjectIds>, &mut u64),
    take: impl FnOnce(&Item),
) -> Progress {
    let step = |generator: &mut Generator, executed: &mut u64| {
        if generator.needs_frame || generator.reference {
            return Progress::Stopped;
        }
        if run(code, generator, sent, (due, executed)).is_some()
            && let Some(item) = &generator.item
        {
            take(item);
            return Progress::Yielded;
        }
        Progress::Stopped
    };
    state(object, |generator| {
        let progress = match &generator.state {
            State::Yielded(_) => step(generator, executed),
            State::Delegating(_, Delegate::Generator(_)) => match generator.delegation_leaf() {
                Some(leaf) => {
                    state(&leaf, |leaf| step(leaf, executed)).unwrap_or(Progress::Stopped)
                }
                None => Progress::Stopped,
            },
            _ => Progress::Stopped,
        };
        if matches!(progress, Progress::Yielded) {
            generator.first_yield = false;
        }
        progress
    })
    .unwrap_or(Progress::Stopped)
}

/// Runs a generator that waits in a `yield` to its next one. `None` at an
/// instruction that needs the VM: the generator goes on from there, with its
/// frame on the stack, and has its input already. With `due` it also stops
/// there after an instruction that released an object with a destructor.
pub(super) fn run(
    code: &CodeTable,
    generator: &mut Generator,
    sent: &Value,
    (due, executed): (Option<&ObjectIds>, &mut u64),
) -> Option<()> {
    let State::Yielded(received) = &mut generator.state else {
        return None;
    };
    let instructions = code.instructions(generator.activation.frame.function);
    let mut ip = generator.activation.frame.ip();
    let (registers, iterators) = generator.activation.window()?;
    let registers = &mut { registers };
    let mut work = 0;
    // A yield statement discards the send result. The caller still owns
    // it, so clearing the destination directly has the same lifetime as
    // first duplicating the input and immediately dropping that copy.
    let destination = registers.get_mut(received.index())?;
    if matches!(instructions.get(ip), Some(Instruction::Clear { reg }) if reg == received) {
        *destination = None;
        ip += 1;
        *executed += 1;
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
            *executed += 1;
            ip = next;
            break Some((dst, key, value.unwrap_or_default()));
        }
        let complete = match *instruction {
            Instruction::IterNext { iter, value, end } => {
                snapshot_step(iter, value, end, iterators, registers, &mut next)
            }
            Instruction::IterNextKeyed {
                iter,
                key,
                value,
                end,
            } => iterators.get_mut(iter.0).is_some_and(|running| {
                keyed_step((key, value), end, running, registers, &mut next)
            }),
            Instruction::ClearSet { registers: cleared } => {
                clear_set::<false, _>(cleared, registers, &mut next) == ScalarStep::Complete
            }
            _ => {
                scalar_step::<false, _>(instruction, registers, &mut next) == ScalarStep::Complete
                    || {
                        let (step, after) =
                            value_step_on_window::<false>(instruction, registers, ip + 1);
                        next = after;
                        step == ScalarStep::Complete
                    }
            }
        };
        if complete {
            *executed += 1;
            let backward = next <= ip;
            ip = next;
            if due.is_some_and(ObjectIds::has_due) {
                break None;
            }
            if backward {
                work += 1;
                if work >= YIELD_AFTER_STEPS {
                    break None;
                }
            }
            continue;
        }
        // A body with other work than this between its yields will meet it
        // again on the next round. The start of a loop runs once for many.
        if !matches!(
            instruction,
            Instruction::GeneratorReturn { .. }
                | Instruction::IterStart { .. }
                | Instruction::IterEnd { .. }
        ) {
            generator.needs_frame = true;
        }
        break None;
    };
    generator.activation.frame.set_ip(ip);
    if let Some((destination, key, value)) = yielded {
        *received = destination;
        generator.publish(key, value);
        Some(())
    } else {
        generator.state = State::Ready;
        None
    }
}

/// Absent operands are distinct from operands referring to an undefined local.
#[inline(always)]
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
