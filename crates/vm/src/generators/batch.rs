//! Run two scalar loops that exchange values at the same two instructions.
//!
//! ```php
//! function rows($n) { while ($n > 0) { yield $n; --$n; } }
//! $s = 0;
//! foreach (rows(20) as $v) { $s += $v * $v; }
//! ```
//!
//! Between back edges neither frame can call PHP. Keep both windows borrowed
//! and the delegate resolved until either loop exits, an operation needs the
//! VM, or we owe the scheduler a turn. No code or operands survive the batch.

use phera_bytecode::{Instruction, Reg};
use phera_value::{Object, Value};

use super::{Generator, State, in_place};
use crate::{
    calls::{
        execution_loop::{Position, YIELD_AFTER_STEPS},
        registers::{Registers, Tail},
    },
    code_table::CodeTable,
    fast::{ScalarStep, duplicate, scalar_step, store_integer},
};

#[derive(Clone, Copy)]
pub(super) enum Consumer {
    Foreach {
        value: Reg,
        key: Option<Reg>,
    },
    Send {
        input: Reg,
        result: Reg,
        receiver: Reg,
    },
}

/// A straight-line sequence with a single jump back to the exchange.
struct Body<'a> {
    head: usize,
    start: usize,
    ops: &'a [Instruction],
    unconditional: bool,
    discard: bool,
}

impl<'a> Body<'a> {
    fn new(
        code: &'a [Instruction],
        head: usize,
        start: usize,
        result: Option<Reg>,
    ) -> Option<Self> {
        use Instruction::*;
        let tail = code.get(start..)?;
        // Bound the lookahead even on a long sequence that never loops.
        for (i, op) in tail.iter().take(16).enumerate() {
            match *op {
                Nop
                | Clear { .. }
                | AssignOp { .. }
                | AssignOpTake { .. }
                | Binary { .. }
                | BinaryInt { .. }
                | IncDecLocal { .. }
                | LoadInt { .. }
                | Assign { .. }
                | Move { .. } => continue,
                Jump { target }
                | JumpIf { target, .. }
                | JumpIfNot { target, .. }
                | BinaryBranch { target, .. }
                | BinaryBranchIf { target, .. }
                | BinaryIntBranch { target, .. }
                | BinaryIntBranchIf { target, .. }
                | IncLocalJump { target, .. }
                    if target.index() == head =>
                {
                    // A plain jump has no work besides returning to the head.
                    // A result immediately cleared need never be copied.
                    let unconditional = matches!(op, Jump { .. });
                    let discard = matches!(tail[0], Clear { reg } if Some(reg) == result);
                    let skip = usize::from(discard);
                    return Some(Self {
                        head,
                        start: start + skip,
                        ops: &tail[skip..i + usize::from(!unconditional)],
                        unconditional,
                        discard,
                    });
                }
                _ => break,
            }
        }
        None
    }

    /// The exact instruction to resume, including on a failed scalar step.
    fn advance(&self, slots: &mut Tail<'_>) -> usize {
        let mut ip = self.start;
        for op in self.ops {
            let mut next = ip + 1;
            if scalar_step::<false, _>(op, slots, &mut next) != ScalarStep::Complete {
                return ip;
            }
            ip = next;
        }
        if self.unconditional { self.head } else { ip }
    }
}

/// Only entered in the unguarded interpreter, with no pending destructors.
/// A method receiver is retained once for the batch, then checked after
/// each caller back edge in case an assignment changed it.
pub(super) fn resume(
    code: &CodeTable,
    object: &Object,
    registers: &mut Registers,
    position: Position,
    after: usize,
    consumer: Consumer,
    work: &mut usize,
) -> Option<usize> {
    if code.records_hot() || *work >= YIELD_AFTER_STEPS {
        return None;
    }
    let caller = Body::new(
        code.instructions(position.frame.function),
        position.ip.checked_sub(1)?,
        after,
        match consumer {
            Consumer::Send { result, .. } => Some(result),
            Consumer::Foreach { .. } => None,
        },
    )?;
    let mut root = in_place::nested_generator(object)?;
    let leaf = root.delegation_leaf();
    let mut delegate = match &leaf {
        Some(leaf) => Some(in_place::nested_generator(leaf)?),
        None => None,
    };
    let source = delegate.as_deref_mut().unwrap_or(&mut root);
    let mut slots = registers.tail_mut(position.frame.base());
    let next = source
        .run_batch(code, object, &caller, &mut slots, consumer, work)
        .or_else(|| {
            let Consumer::Foreach { value, key } = consumer else {
                return None;
            };
            source.consume_in_place(code, &caller, &mut slots, value, key, work)
        })?;
    // Only the generator being advanced loses its right to rewind. A
    // delegate keeps the state it had before the outer generator used it.
    root.first_yield = false;
    Some(next)
}

impl Generator {
    /// Keep the general resume path out of the integer exchange loop.
    #[inline(never)]
    fn consume_in_place(
        &mut self,
        code: &CodeTable,
        caller: &Body<'_>,
        slots: &mut Tail<'_>,
        value: Reg,
        key: Option<Reg>,
        work: &mut usize,
    ) -> Option<usize> {
        // A generator over an array or a nested foreach can still keep
        // its consumer in the loop. Let the usual in-place runner handle
        // the producer, including a partial resume that leaves it Ready.
        let mut next = None;
        let mut executed = 0;
        while *work < YIELD_AFTER_STEPS
            && in_place::run::<false>(code, self, &Value::Null, &mut executed, 0).is_some()
            && let Some(item) = &self.item
        {
            slots.store::<false>(value, duplicate(&item.value));
            if let Some(key) = key {
                slots.store::<false>(key, duplicate(&item.key));
            }
            let ip = caller.advance(slots);
            next = Some(ip);
            if ip != caller.head {
                break;
            }
            *work += 1;
        }
        next
    }

    /// Only integer exchanges update the item in place. Both jumps return
    /// to the same instructions, so the suspended IP and yield destination
    /// stay valid until the producer leaves its loop or a scalar step fails.
    #[inline(never)]
    fn run_batch(
        &mut self,
        code: &CodeTable,
        object: &Object,
        caller: &Body<'_>,
        slots: &mut Tail<'_>,
        consumer: Consumer,
        work: &mut usize,
    ) -> Option<usize> {
        let State::Yielded(received) = self.state else {
            return None;
        };
        let frame = self.activation.frame;
        let instructions = code.instructions(frame.function);
        let head = frame.ip().checked_sub(1)?;
        let Instruction::Yield {
            dst,
            key,
            value: Some(value),
        } = *instructions.get(head)?
        else {
            return None;
        };
        if dst != received {
            return None;
        }
        let producer = Body::new(instructions, head, frame.ip(), Some(received))?;
        let item = self.item.as_mut()?;
        let (Value::Int(last), Value::Int(last_key)) = (&mut item.value, &mut item.key) else {
            return None;
        };
        let (mut yielded, _) = self.activation.window()?;
        let mut sent = match consumer {
            Consumer::Send { input, .. } => Some(slots.integer(input)?),
            Consumer::Foreach { .. } => None,
        };
        let mut next = caller.head;
        while *work < YIELD_AFTER_STEPS {
            if producer.discard {
                yielded.clear::<false>(received);
            } else if let Some(sent) = sent {
                store_integer::<false, _>(&mut yielded, received, sent);
            } else {
                yielded.store::<false>(received, Value::Null);
            }
            let ip = producer.advance(&mut yielded);
            let element = if ip == producer.head {
                yielded.integer(value).zip(match key {
                    Some(key) => yielded.integer(key),
                    None => Some(self.largest_key.wrapping_add(1)),
                })
            } else {
                None
            };
            let Some((number, index)) = element else {
                // The input is bound. Re-enter the caller's operation with
                // the producer ready to continue, never to bind it again.
                self.activation.frame.set_ip(ip);
                self.state = State::Ready;
                return Some(caller.head);
            };
            *last = number;
            *last_key = index;
            self.largest_key = if key.is_some() {
                self.largest_key.max(index)
            } else {
                index
            };
            match consumer {
                Consumer::Foreach { value, key } => {
                    store_integer::<false, _>(slots, value, number);
                    if let Some(key) = key {
                        store_integer::<false, _>(slots, key, index);
                    }
                }
                Consumer::Send { result, .. } if caller.discard => {
                    slots.clear::<false>(result);
                }
                Consumer::Send { result, .. } => {
                    store_integer::<false, _>(slots, result, number);
                }
            }
            next = caller.advance(slots);
            if next != caller.head {
                break;
            }
            *work += 1;
            if let Consumer::Send {
                receiver, input, ..
            } = consumer
            {
                if !matches!(slots.stored(receiver), Some(Value::Object(current)) if std::ptr::eq(current.as_ref(), object))
                {
                    break;
                }
                sent = slots.integer(input);
                if sent.is_none() {
                    break;
                }
            }
        }
        Some(next)
    }
}
