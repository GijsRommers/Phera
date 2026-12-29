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
    calls::{
        execution_loop::YIELD_AFTER_STEPS,
        frame::{IteratorState, TraversalMode, Walked},
        registers::Tail,
    },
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
        if generator.reference || generator.needs_frame {
            return None;
        }
        let executed = &mut self.executed_instructions;
        match self.object_ids.has_due() {
            true => run::<true>(&self.code, generator, sent, executed, 0),
            false => run::<false>(&self.code, generator, sent, executed, 0),
        }
    }
}

/// How far a generator came without its frame on the stack.
pub(super) enum Progress {
    /// To its next `yield`.
    Yielded,
    /// To an instruction that needs the frame, or not at all.
    Stopped,
    /// To what may be its `return`, for [`finish`].
    Returning,
}

/// Lets a generator, or the one it delegates to, go on in place. `take` gets
/// the element that it yields. `DUE` as for [`run`].
#[inline]
pub(super) fn resume<const DUE: bool>(
    code: &CodeTable,
    object: &Object,
    sent: &Value,
    executed: &mut u64,
    take: impl FnOnce(&Item),
) -> Progress {
    let step = |generator: &mut Generator, executed: &mut u64| {
        if generator.needs_frame || generator.reference {
            return Progress::Stopped;
        }
        if run::<DUE>(code, generator, sent, executed, 0).is_some()
            && let Some(item) = &generator.item
        {
            take(item);
            return Progress::Yielded;
        }
        Progress::Stopped
    };
    state(object, |generator| {
        let progress = match &generator.state {
            State::Yielded(_) | State::Delegating(_, Delegate::Array { .. }) => {
                step(generator, executed)
            }
            State::Delegating(_, Delegate::Generator(_)) => match generator.delegation_leaf() {
                Some(leaf) => {
                    state(&leaf, |leaf| step(leaf, executed)).unwrap_or(Progress::Stopped)
                }
                None => Progress::Stopped,
            },
            _ => Progress::Stopped,
        };
        match progress {
            Progress::Yielded => generator.first_yield = false,
            // A body that calls something stops there on every round, and
            // is marked as one that needs its frame.
            _ if !generator.needs_frame && matches!(generator.state, State::Ready) => {
                return Progress::Returning;
            }
            _ => {}
        }
        progress
    })
    .unwrap_or(Progress::Stopped)
}

/// Ends a generator that stopped at its `return` ([`Progress::Returning`]),
/// without its frame on the stack. `false`, with nothing changed, for one
/// that stopped elsewhere or that another generator delegates to.
///
/// ```php
/// function one() { yield 1; }     // after the yield: LoadNull, GeneratorReturn
/// ```
#[inline]
pub(super) fn finish<const GUARDED: bool>(
    code: &CodeTable,
    ids: &phera_value::ObjectIds,
    object: &Object,
) -> bool {
    state(object, |generator| {
        if !matches!(generator.state, State::Ready) {
            return false;
        }
        let frame = generator.activation.frame;
        let rest = code.instructions(frame.function).get(frame.ip()..);
        let source = match rest {
            Some([Instruction::GeneratorReturn { src }, ..]) => Some(*src),
            Some(
                [
                    Instruction::LoadNull { dst },
                    Instruction::GeneratorReturn { src },
                    ..,
                ],
            ) if dst == src => None,
            _ => return false,
        };
        let Some(value) = generator.activation.finish::<GUARDED>(ids, source) else {
            return false;
        };
        generator.first_yield = false;
        generator.state = State::Returned(value);
        true
    })
    .unwrap_or(false)
}

/// Share one copy of scalar dispatch between the two versions of `run`
/// and the comparison following a loop update. As in `value_step_on_window`,
/// pass the IP by value so the caller can keep its copy in a register.
#[inline(never)]
fn scalar_on_window(
    instruction: &Instruction,
    slots: &mut Tail<'_>,
    mut next: usize,
) -> Option<usize> {
    (scalar_step::<false, _>(instruction, slots, &mut next) == ScalarStep::Complete).then_some(next)
}

/// Runs a generator that waits in a `yield` to its next one. `None` at an
/// instruction that needs the VM: the generator goes on from there, with its
/// frame on the stack, and has its input already. `DUE`: a destructor is due
/// somewhere, so it also stops before an instruction whose release would run
/// one.
pub(super) fn run<const DUE: bool>(
    code: &CodeTable,
    generator: &mut Generator,
    sent: &Value,
    executed: &mut u64,
    depth: u8,
) -> Option<()> {
    let received = match &mut generator.state {
        State::Yielded(received) => received,
        State::Delegating(_, Delegate::Array { values, position })
            if !DUE && !generator.activation.is_silenced() =>
        {
            // The caller copies the yielded value directly. A referenced
            // element requires the slow path's dereference. Leave the last
            // position untouched when the driver must finish delegation.
            let value = values.value_at((*position)?)?;
            if value.is_reference() {
                return None;
            }
            generator.item = Some(super::delegation::next_array_item(values, position)?);
            return Some(());
        }
        _ => return None,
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
    if DUE && destination.as_ref().is_some_and(Value::release_runs_code) {
        return None;
    }
    if matches!(instructions.get(ip), Some(Instruction::Clear { reg }) if reg == received) {
        crate::fast::write_slot(destination, None);
        ip += 1;
        *executed += 1;
    } else {
        crate::fast::write_slot(destination, Some(crate::fast::duplicate(sent)));
    }
    while let Some(instruction) = instructions.get(ip) {
        let mut next = ip + 1;
        if let &Instruction::Yield { dst, key, value } = instruction {
            // The element before this one goes now.
            if DUE
                && generator
                    .item
                    .as_ref()
                    .is_some_and(|item| phera_value::releases_run_code(&[&item.key, &item.value]))
            {
                break;
            }
            let Some(key) = read_operand(key, registers) else {
                break;
            };
            let Some(value) = read_operand(value, registers) else {
                break;
            };
            *executed += 1;
            generator.activation.frame.set_ip(next);
            *received = dst;
            generator.publish(key, value.unwrap_or_default());
            return Some(());
        }
        if DUE && release_runs_code(instruction, registers) {
            break;
        }
        let complete = match *instruction {
            Instruction::IncDecLocal { .. }
                if matches!(
                    instructions.get(next),
                    Some(
                        Instruction::BinaryBranchIf { .. }
                            | Instruction::BinaryIntBranchIf { .. }
                            | Instruction::BinaryBranch { .. }
                            | Instruction::BinaryIntBranch { .. }
                    )
                ) =>
            {
                // A loop's update and test have no intervening effects. Let
                // the scalar interpreter handle both while the window is hot.
                if scalar_step::<false, _>(instruction, registers, &mut next)
                    != ScalarStep::Complete
                {
                    break;
                }
                *executed += 1;
                ip = next;
                let Some(after) = scalar_on_window(&instructions[ip], registers, ip + 1) else {
                    continue;
                };
                next = after;
                true
            }
            Instruction::IterNext { iter, value, end } => {
                iterators.get_mut(iter.0).is_some_and(|running| {
                    snapshot_step(value, end, running, registers, &mut next)
                        || (!DUE
                            && nested_element(
                                code,
                                running,
                                (None, value),
                                registers,
                                executed,
                                depth,
                            ))
                })
            }
            Instruction::IterNextKeyed {
                iter,
                key,
                value,
                end,
            } => iterators.get_mut(iter.0).is_some_and(|running| {
                keyed_step((key, value), end, running, registers, &mut next)
                    || (!DUE
                        && nested_element(
                            code,
                            running,
                            (Some(key), value),
                            registers,
                            executed,
                            depth,
                        ))
            }),
            Instruction::ClearSet { registers: cleared } => {
                clear_set::<false, _>(cleared, registers, &mut next) == ScalarStep::Complete
            }
            _ => match scalar_on_window(instruction, registers, next) {
                Some(after) => {
                    next = after;
                    true
                }
                None => {
                    let (step, after) = value_step_on_window::<false>(instruction, registers, next);
                    next = after;
                    step == ScalarStep::Complete
                }
            },
        };
        if complete {
            *executed += 1;
            let backward = next <= ip;
            ip = next;
            if backward {
                work += 1;
                if work >= YIELD_AFTER_STEPS {
                    break;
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
        break;
    }
    generator.activation.frame.set_ip(ip);
    generator.state = State::Ready;
    None
}

/// A suspended foreach can pull from another suspended generator without
/// installing either window on the VM stack. Only follow a bounded number
/// of edges here. Deep chains and pending destructors use the normal driver.
///
/// If the inner generator stops at a call or its return, run leaves its IP
/// on that instruction with the input already bound. The outer IP stays on
/// IterNext, which resumes the inner frame in State::Ready exactly once.
#[inline(never)]
fn nested_element(
    code: &CodeTable,
    running: &IteratorState,
    (key, value): (Option<Reg>, Reg),
    registers: &mut Tail<'_>,
    executed: &mut u64,
    depth: u8,
) -> bool {
    if depth >= 4 || !running.has_started() {
        return false;
    }
    let Walked::Traversal {
        cursor,
        mode: TraversalMode::Generator,
    } = &running.walked
    else {
        return false;
    };
    let Some(object) = cursor.generator() else {
        return false;
    };
    let writable = |reg: Reg| {
        registers
            .get(reg.index())
            .is_some_and(|old| !matches!(old.as_ref(), Some(Value::Reference(_))))
    };
    if !writable(value) || key.is_some_and(|reg| !writable(reg)) {
        return false;
    }
    let Some(mut inner) = nested_generator(object) else {
        return false;
    };
    // A delegate can be shared. Only resume a local yield, leaving a
    // changed or exhausted chain to the ordinary driver.
    let leaf = inner.delegation_leaf();
    let mut delegate = match &leaf {
        Some(leaf) => match nested_generator(leaf) {
            Some(generator) if matches!(generator.state, State::Yielded(_)) => Some(generator),
            _ => return false,
        },
        None => None,
    };
    let source = delegate.as_deref_mut().unwrap_or(&mut inner);
    if run::<false>(code, source, &Value::Null, executed, depth + 1).is_none() {
        return false;
    }
    let Some(item) = &source.item else {
        return false;
    };
    registers.store::<false>(value, crate::fast::duplicate(&item.value));
    if let Some(key) = key {
        registers.store::<false>(key, crate::fast::duplicate(&item.key));
    }
    inner.first_yield = false;
    true
}

#[inline]
pub(super) fn nested_generator(object: &Object) -> Option<std::cell::RefMut<'_, Generator>> {
    std::cell::RefMut::filter_map(object.native.try_borrow_mut().ok()?, |storage| {
        let generator = storage.as_mut()?.downcast_mut::<Generator>()?;
        if generator.reference || generator.needs_frame || generator.activation.is_silenced() {
            return None;
        }
        Some(generator)
    })
    .ok()
}

/// Whether what one of the instructions that run in place gives up would run
/// PHP code; the ones not listed here count as if it did.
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
        | I::BinaryInt { dst, .. }
        | I::Cast { dst, .. }
        | I::NewArray { dst, .. }
        | I::ArrayKeyExists { dst, .. }
        | I::FetchIndex { dst, .. } => runs(dst),
        I::Assign { local, .. } | I::AssignTake { local, .. } => runs(local),
        // `$all += [new Lock]` drops the elements that `$all` has already.
        I::AssignOp { local, src, .. } | I::AssignOpTake { local, src, .. } => {
            runs(local) || runs(src)
        }
        I::Clear { reg } => runs(reg),
        I::IterNext { value, .. } => runs(value),
        I::IterNextKeyed { key, value, .. } => runs(key) || runs(value),
        // Two registers may hold the last two owners of one value.
        I::ClearSet { registers: cleared } => {
            let others = (0..RegisterSet::SPAN)
                .filter(|&offset| cleared.others >> offset & 1 != 0)
                .map(|offset| Reg(cleared.first.0 + 1 + offset));
            let held: smallvec::SmallVec<[_; 8]> = std::iter::once(cleared.first)
                .chain(others)
                .filter_map(|register| registers.get(register.index()))
                .collect();
            let values = held.iter().filter_map(|value| (**value).as_ref());
            phera_value::releases_run_code(&values.collect::<smallvec::SmallVec<[_; 8]>>())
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
        | I::IncLocalJump { .. }
        | I::IncDecLocal { .. }
        | I::AppendLocal { .. }
        | I::UnsetLocal { .. } => false,
        _ => true,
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
