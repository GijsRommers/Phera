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

/// Marks no instruction in [`Refused`].
const NONE: u32 = u32::MAX;

/// After this many exchanges in a row that ended before the producer's next
/// `yield`, a loop is left to the general path.
const MISSES: u8 = 4;

/// The loops that cannot run here, so that an exchange that goes the general
/// way does not look through them again each time.
pub(super) struct Refused {
    /// Where the caller asks for the element.
    caller: u32,
    /// Where the generator waits.
    producer: u32,
    misses: u8,
}

impl Refused {
    pub(super) const fn new() -> Self {
        Self {
            caller: NONE,
            producer: NONE,
            misses: 0,
        }
    }

    fn missed(&mut self, producer: usize) {
        self.misses += 1;
        if self.misses >= MISSES {
            self.misses = 0;
            self.producer = narrow(producer);
        }
    }
}

fn narrow(ip: usize) -> u32 {
    u32::try_from(ip).unwrap_or(NONE)
}

/// The registers of the generator's `yield`.
struct Exchanged {
    received: Reg,
    key: Option<Reg>,
    value: Reg,
}

/// How far ahead of an exchange, and of the start of its loop, to look.
const LOOKAHEAD: usize = 16;

/// The rounds of its loop that a side can go through within one exchange.
const TURNS: usize = 64;

/// The instructions from an exchange to the jump back to it.
struct Body<'a> {
    head: usize,
    start: usize,
    /// For a straight body the instructions from `start` on, without a plain
    /// jump back. Otherwise the whole loop, from `low` on.
    ops: &'a [Instruction],
    low: usize,
    unconditional: bool,
    /// Every instruction runs once, in this order.
    straight: bool,
    discard: bool,
}

/// What an instruction means for the search for a loop.
enum Role {
    /// The scalar interpreter may do it, and then goes to the next one.
    Plain,
    Branch(usize),
    Jump(usize),
    Other,
}

#[inline(always)]
fn role(op: &Instruction) -> Role {
    use Instruction::*;
    match op {
        Nop
        | Clear { .. }
        | AssignOp { .. }
        | AssignOpTake { .. }
        | AssignTake { .. }
        | Binary { .. }
        | BinaryInt { .. }
        | IncDecLocal { .. }
        | LoadInt { .. }
        | LoadBool { .. }
        | LoadNull { .. }
        | Unary { .. }
        | Assign { .. }
        | Move { .. } => Role::Plain,
        JumpIf { target, .. }
        | JumpIfNot { target, .. }
        | JumpIfNull { target, .. }
        | JumpIfNotNull { target, .. }
        | BinaryBranch { target, .. }
        | BinaryBranchIf { target, .. }
        | BinaryIntBranch { target, .. }
        | BinaryIntBranchIf { target, .. }
        | IncLocalJump { target, .. } => Role::Branch(target.index()),
        Jump { target } => Role::Jump(target.index()),
        _ => Role::Other,
    }
}

/// Whether the part of a loop before its exchange can run here.
fn leads_to_exchange(part: &[Instruction], start: usize) -> bool {
    part.len() <= LOOKAHEAD
        && part.iter().all(|op| match role(op) {
            Role::Plain => true,
            Role::Branch(target) | Role::Jump(target) => target > start,
            Role::Other => false,
        })
}

impl<'a> Body<'a> {
    /// Finds the last jump back that plain instructions lead to. A branch can
    /// skip others: `if ($x === null) return $sum;`. The loop can start before
    /// the exchange: `for (...) { if ($i % 3) continue; yield $i; }`.
    fn new(
        code: &'a [Instruction],
        head: usize,
        start: usize,
        result: Option<Reg>,
    ) -> Option<Self> {
        let discard =
            matches!(code.get(start)?, Instruction::Clear { reg } if Some(*reg) == result);
        let first = start + usize::from(discard);
        let mut low = head;
        let mut end = None;
        // The nearest place that a branch skips to.
        let mut skip_to: Option<usize> = None;
        let mut resume_at = first;
        let mut straight = true;
        let mut branches = false;
        // Bound the lookahead even on a long sequence that never loops.
        for (i, op) in code.iter().enumerate().skip(first).take(LOOKAHEAD) {
            if i < resume_at {
                continue;
            }
            let (target, mut goes_on) = match role(op) {
                Role::Plain => continue,
                Role::Branch(target) => (Some(target), true),
                Role::Jump(target) => (Some(target), false),
                Role::Other => (None, false),
            };
            skip_to = skip_to.filter(|target| *target > i);
            match target {
                Some(target) if target > i => {
                    branches = true;
                    skip_to = Some(skip_to.map_or(target, |nearest| nearest.min(target)));
                }
                Some(target)
                    if target == head
                        || target < head && leads_to_exchange(&code[target..head], target) =>
                {
                    straight = target == head && !branches && end.is_none();
                    low = low.min(target);
                    end = Some(i);
                }
                _ => goes_on = false,
            }
            if !goes_on {
                match skip_to.take() {
                    Some(target) => resume_at = target,
                    None => break,
                }
            }
        }
        let end = end?;
        let unconditional = matches!(code[end], Instruction::Jump { .. });
        Some(Self {
            head,
            start: first,
            // A plain jump has no work besides returning to the head.
            ops: if straight {
                &code[first..end + usize::from(!unconditional)]
            } else {
                &code[low..=end]
            },
            low,
            unconditional,
            straight,
            // A result immediately cleared need never be copied.
            discard,
        })
    }

    /// The exact instruction to resume, including on a failed scalar step.
    /// `STRAIGHT`: known to be a straight body.
    #[inline(always)]
    fn advance<const STRAIGHT: bool>(&self, slots: &mut Tail<'_>) -> usize {
        if !STRAIGHT && !self.straight {
            return self.follow(slots);
        }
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

    /// [`Self::advance`] for a body with branches.
    #[inline(never)]
    fn follow(&self, slots: &mut Tail<'_>) -> usize {
        let mut ip = self.start;
        let mut turns = 0;
        while ip != self.head
            && let Some(op) = ip.checked_sub(self.low).and_then(|at| self.ops.get(at))
        {
            let mut next = ip + 1;
            if scalar_step::<false, _>(op, slots, &mut next) != ScalarStep::Complete {
                break;
            }
            if next <= ip {
                turns += 1;
                if turns >= TURNS {
                    return next;
                }
            }
            ip = next;
        }
        ip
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
    let mut root = in_place::nested_generator(object)?;
    let head = position.ip.checked_sub(1)?;
    if root.refused.caller == narrow(head) || root.is_ending(code) {
        return None;
    }
    let leaf = root.delegation_leaf();
    let mut delegate = match &leaf {
        Some(leaf) => Some(in_place::nested_generator(leaf)?),
        None => None,
    };
    let result = match consumer {
        Consumer::Send { result, .. } => {
            // Only a foreach has another way to go on with its loop.
            let source = delegate.as_deref().unwrap_or(&root);
            if source.refused.producer == narrow(source.activation.frame.ip().checked_sub(1)?) {
                return None;
            }
            Some(result)
        }
        Consumer::Foreach { .. } => None,
    };
    let instructions = code.instructions(position.frame.function);
    let Some(caller) = Body::new(instructions, head, after, result) else {
        root.refused.caller = narrow(head);
        return None;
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
    /// Whether nothing but its `return` is left. Many generators end after
    /// one element, so this saves the search for a loop.
    #[inline]
    fn is_ending(&self, code: &CodeTable) -> bool {
        let frame = self.activation.frame;
        let rest = code.instructions(frame.function).get(frame.ip()..);
        matches!(
            rest,
            Some([
                Instruction::Clear { .. },
                Instruction::LoadNull { .. },
                Instruction::GeneratorReturn { .. },
                ..
            ])
        )
    }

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
            let ip = caller.advance::<false>(slots);
            next = Some(ip);
            if ip != caller.head {
                break;
            }
            *work += 1;
        }
        next
    }

    /// Finds the loop that the generator waits in, and runs it with `caller`.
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
        if self.refused.producer == narrow(head) {
            return None;
        }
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
        let Some(producer) = Body::new(instructions, head, frame.ip(), Some(received)) else {
            self.refused.producer = narrow(head);
            return None;
        };
        let exchanged = Exchanged {
            received,
            key,
            value,
        };
        // Most loops have no branches. Do not ask about it for each element.
        if caller.straight && producer.straight {
            self.exchange::<true>(
                object,
                (caller, &producer),
                exchanged,
                slots,
                consumer,
                work,
            )
        } else {
            self.exchange::<false>(
                object,
                (caller, &producer),
                exchanged,
                slots,
                consumer,
                work,
            )
        }
    }

    /// Only integer exchanges update the item in place. Both jumps return
    /// to the same instructions, so the suspended IP and yield destination
    /// stay valid until the producer leaves its loop or a scalar step fails.
    #[inline(always)]
    fn exchange<const STRAIGHT: bool>(
        &mut self,
        object: &Object,
        (caller, producer): (&Body<'_>, &Body<'_>),
        Exchanged {
            received,
            key,
            value,
        }: Exchanged,
        slots: &mut Tail<'_>,
        consumer: Consumer,
        work: &mut usize,
    ) -> Option<usize> {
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
        let before = *work;
        while *work < YIELD_AFTER_STEPS {
            if producer.discard {
                yielded.clear::<false>(received);
            } else if let Some(sent) = sent {
                store_integer::<false, _>(&mut yielded, received, sent);
            } else {
                yielded.store::<false>(received, Value::Null);
            }
            let ip = producer.advance::<STRAIGHT>(&mut yielded);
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
                if *work == before {
                    self.refused.missed(producer.head);
                }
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
            next = caller.advance::<STRAIGHT>(slots);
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
        self.refused.misses = 0;
        Some(next)
    }
}
