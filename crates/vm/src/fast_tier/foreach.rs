//! `foreach` by value over an array, in Tier 2.
//!
//! ```php
//! foreach ($rows as $key => $row) { ... }   // IterStart, IterNext..., IterEnd
//! ```
//!
//! A running loop is two registers of its frame, above those that the
//! bytecode knows: the loop's own handle of the array, and the position at
//! which its next round starts. The handle is a heap value like any other, so
//! a write to the array in the loop copies it, and a return or a recursive
//! call needs nothing more for the loops that run. Tier 2 takes the loops of
//! the frame it enters out of [`Iterators`](crate::iterators::Iterators), and
//! puts back those that run when it leaves.
//!
//! Every other loop stays there: over an object, by reference, or over what
//! cannot be iterated. Its handle is `TAG_NULL` here, and each op that needs
//! it leaves Tier 2 with nothing changed.

use phera_value::Shared;

use phera_value::{ArrayKey, PhpArray, Value};

use crate::calls::call_stack::CallStack;
use crate::calls::frame::{Frame, IteratorState, Walked};
use crate::code_table::CodeTable;
use crate::fast_tier::stack::{Bits, FastStack, FreeSlots, Tags};
use crate::fast_tier::{
    FastFunction, FastOp, Op, TAG_BOOL, TAG_CONST, TAG_FLOAT, TAG_HEAP, TAG_INT, TAG_NULL,
    TAG_UNINIT,
};

/// The registers of a loop: its handle and its position.
pub(crate) const REGISTERS: usize = 2;

/// Instead of the op to go on with: nothing was done.
pub(crate) const NOT_MADE: usize = usize::MAX;

/// `IterStart`: whether the loop in `b` now runs over the array in `a`.
#[inline(never)]
pub(crate) fn start<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    op: FastOp,
    code: &CodeTable,
    function: &FastFunction,
) -> bool {
    let (source, handle) = (op.a as usize, op.b as usize);
    let value = match t[source] {
        TAG_HEAP => heap.get(v[source] as usize).and_then(Option::as_ref),
        TAG_CONST => code.cache(function.index).constants.get(v[source] as usize),
        _ => None,
    };
    let array = match value {
        Some(Value::Array(array)) => Shared::clone(array),
        Some(Value::Reference(cell)) => match cell.try_borrow().as_deref() {
            Ok(Value::Array(array)) => Shared::clone(array),
            _ => return false,
        },
        _ => return false,
    };
    if t[handle] != TAG_UNINIT {
        return false;
    }
    let array = Some(Value::Array(array));
    let slot = match free_heap.pop() {
        Some(slot) => {
            heap[slot as usize] = array;
            slot
        }
        None => {
            heap.push(array);
            heap.len() as u32 - 1
        }
    };
    (t[handle], v[handle]) = (TAG_HEAP, u64::from(slot));
    (t[handle + 1], v[handle + 1]) = (TAG_INT, 0);
    true
}

/// A key as an array has it.
#[derive(Clone, Copy)]
enum Key<'a> {
    Number(i64),
    Name(&'a ArrayKey),
}

/// The slot of `array` at `position`: `None` past the last one, and a value of
/// `None` for a hole.
#[inline(always)]
fn slot(array: &PhpArray, position: usize) -> Option<(Key<'_>, Option<&Value>)> {
    if let Some((first, slots)) = array.list_slots() {
        let element = slots.get(position)?.as_ref();
        return Some((Key::Number(first.wrapping_add(position as i64)), element));
    }
    let (key, element) = array.map_slot(position)?;
    let key = match key {
        ArrayKey::Int(number) => Key::Number(*number),
        name => Key::Name(name),
    };
    Some((key, element))
}

/// `IterNext` and `IterNextKeyed` at `ip`: writes the value, then the key, as
/// PHP does, and answers the op to go on with, or [`NOT_MADE`]. This is the round
/// over numbers; [`next_held`] is the one over values that others hold too, and
/// [`next_any`] the one in which a register changes from one to the other.
///
/// What it takes fits in the processor's registers, and the other two take the
/// same, so that going to them is a jump. A `Window` would go through memory,
/// and reading one that was just written stalls longer than the rest of a round
/// takes.
#[inline(never)]
pub(crate) fn next<const DUE: bool, const KEYED: bool>(
    t: &mut Tags,
    v: &mut Bits,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    op: FastOp,
    ip: usize,
) -> usize {
    let (value, key, handle) = (op.a as usize, op.c as usize, op.b as usize);
    if t[handle] != TAG_HEAP || t[value] == TAG_HEAP || (KEYED && t[key] == TAG_HEAP) {
        return next_held::<DUE, KEYED>(t, v, heap, free_heap, op, ip);
    }
    let Some(Some(Value::Array(array))) = heap.get(v[handle] as usize) else {
        return NOT_MADE;
    };
    let position = v[handle + 1] as usize;
    let Some((found, element)) = slot(array, position) else {
        v[handle + 1] = IteratorState::END as u64;
        return op.imm as usize;
    };
    let (tag, bits) = match element {
        Some(Value::Int(number)) => (TAG_INT, *number as u64),
        Some(Value::Double(number)) => (TAG_FLOAT, number.get().to_bits()),
        Some(Value::Boolean(truth)) => (TAG_BOOL, u64::from(truth.get())),
        _ => return next_held::<DUE, KEYED>(t, v, heap, free_heap, op, ip),
    };
    if KEYED {
        let Key::Number(number) = found else {
            return next_held::<DUE, KEYED>(t, v, heap, free_heap, op, ip);
        };
        (t[value], v[value]) = (tag, bits);
        (t[key], v[key]) = (TAG_INT, number as u64);
    } else {
        (t[value], v[value]) = (tag, bits);
    }
    v[handle + 1] = position as u64 + 1;
    ip + 1
}

/// [`next`] where each register keeps what it has: a number, or a value
/// on the heap.
#[inline(never)]
fn next_held<const DUE: bool, const KEYED: bool>(
    t: &mut Tags,
    v: &mut Bits,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    op: FastOp,
    ip: usize,
) -> usize {
    let (value, key, handle) = (op.a as usize, op.c as usize, op.b as usize);
    if t[handle] != TAG_HEAP {
        return NOT_MADE;
    }
    let Some(Some(Value::Array(array))) = heap.get(v[handle] as usize) else {
        return NOT_MADE;
    };
    let position = v[handle + 1] as usize;
    let Some((found, element)) = slot(array, position) else {
        v[handle + 1] = IteratorState::END as u64;
        return op.imm as usize;
    };
    let Some(element) = element else {
        return next_any(t, v, heap, free_heap, op, ip);
    };
    let on_heap = match element {
        Value::Null | Value::Int(_) | Value::Double(_) | Value::Boolean(_) => false,
        Value::Reference(_) => return next_any(t, v, heap, free_heap, op, ip),
        _ => true,
    };
    let (name, number) = match found {
        _ if !KEYED => (None, None),
        Key::Name(name) => (Some(name), None),
        Key::Number(number) => (None, Some(number)),
    };
    if !stays::<DUE>(t, v, heap, value, on_heap)
        || KEYED && (key == value || !stays::<DUE>(t, v, heap, key, name.is_some()))
    {
        return next_any(t, v, heap, free_heap, op, ip);
    }
    let name = name.map(|name| Value::from(name.clone()));
    match Stored::of(element) {
        Stored::Scalar(tag, bits) => (t[value], v[value]) = (tag, bits),
        Stored::Heap(element) => replace(heap, v[value], element),
    }
    if let Some(name) = name {
        replace(heap, v[key], name);
    }
    if let Some(number) = number {
        (t[key], v[key]) = (TAG_INT, number as u64);
    }
    v[handle + 1] = position as u64 + 1;
    ip + 1
}

/// Whether `register` can get a value on the heap, or one that is not, by
/// writing that alone: it has one of the same kind, which may go.
#[inline(always)]
fn stays<const DUE: bool>(
    t: &Tags,
    v: &Bits,
    heap: &[Option<Value>],
    register: usize,
    on_heap: bool,
) -> bool {
    match t[register] {
        TAG_HEAP => on_heap && heap.get(v[register] as usize).is_some_and(may_go::<DUE>),
        _ => !on_heap,
    }
}

/// Whether a round may replace `old`: a PHP reference is written through, and
/// the release of a value with a destructor runs PHP code.
#[inline(always)]
fn may_go<const DUE: bool>(old: &Option<Value>) -> bool {
    !old.as_ref()
        .is_some_and(|old| old.is_reference() || (DUE && old.release_runs_code()))
}

#[inline(always)]
fn replace(heap: &mut [Option<Value>], slot: u64, value: Value) {
    if let Some(slot) = heap.get_mut(slot as usize) {
        *slot = Some(value);
    }
}

/// [`next`] for every round over an array.
#[inline(never)]
fn next_any<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    op: FastOp,
    ip: usize,
) -> usize {
    let keyed = op.op == Op::IterNextKeyed;
    let handle = op.b as usize;
    if t[handle] != TAG_HEAP {
        return NOT_MADE;
    }
    let (value, key) = (op.a as usize, op.c as usize);
    if !takes::<DUE>(t, v, heap, value) || (keyed && !takes::<DUE>(t, v, heap, key)) {
        return NOT_MADE;
    }
    let Some(Some(Value::Array(array))) = heap.get(v[handle] as usize) else {
        return NOT_MADE;
    };
    let from = v[handle + 1] as usize;
    let (position, element_key, element) = if keyed {
        match array.live_entry(from) {
            Some((position, key, element)) => (position, Some(key), Stored::of(element)),
            None => {
                v[handle + 1] = IteratorState::END as u64;
                return op.imm as usize;
            }
        }
    } else {
        match array.live_value(from) {
            Some((position, element)) => (position, None, Stored::of(element)),
            None => {
                v[handle + 1] = IteratorState::END as u64;
                return op.imm as usize;
            }
        }
    };
    v[handle + 1] = position as u64 + 1;
    let mut put = |register: usize, stored: Stored| match stored {
        Stored::Scalar(tag, bits) => {
            if t[register] == TAG_HEAP {
                let old = v[register] as u32;
                if let Some(slot) = heap.get_mut(old as usize) {
                    *slot = None;
                    free_heap.push(old);
                }
            }
            (t[register], v[register]) = (tag, bits);
        }
        // The frame is known to have values on the heap: its loop has one.
        Stored::Heap(value) => {
            if t[register] == TAG_HEAP
                && let Some(slot) = heap.get_mut(v[register] as usize)
            {
                *slot = Some(value);
                return;
            }
            let slot = match free_heap.pop() {
                Some(slot) => {
                    heap[slot as usize] = Some(value);
                    slot
                }
                None => {
                    heap.push(Some(value));
                    heap.len() as u32 - 1
                }
            };
            (t[register], v[register]) = (TAG_HEAP, u64::from(slot));
        }
    };
    put(value, element);
    match element_key {
        Some(ArrayKey::Int(number)) => put(key, Stored::Scalar(TAG_INT, number as u64)),
        Some(name) => put(key, Stored::Heap(name.into())),
        None => {}
    }
    ip + 1
}

/// Whether a round may replace the value of `register`.
#[inline(always)]
fn takes<const DUE: bool>(t: &Tags, v: &Bits, heap: &[Option<Value>], register: usize) -> bool {
    t[register] != TAG_HEAP || heap.get(v[register] as usize).is_some_and(may_go::<DUE>)
}

/// A value as Tier 2 has it.
enum Stored {
    Scalar(u8, u64),
    Heap(Value),
}

impl Stored {
    /// What a round gets of an element: that of a reference is its value.
    #[inline(always)]
    fn of(element: &Value) -> Self {
        match element {
            Value::Int(number) => Self::Scalar(TAG_INT, *number as u64),
            Value::Double(number) => Self::Scalar(TAG_FLOAT, number.get().to_bits()),
            Value::Boolean(truth) => Self::Scalar(TAG_BOOL, u64::from(truth.get())),
            Value::Null => Self::Scalar(TAG_NULL, 0),
            Value::Reference(cell) => Self::of_reference(&cell.borrow()),
            other => Self::Heap(other.clone()),
        }
    }

    #[cold]
    fn of_reference(value: &Value) -> Self {
        match value {
            Value::Reference(_) => Self::Heap(value.clone()),
            value => Self::of(value),
        }
    }
}

/// `IterEnd`: whether the loop in `handle` is over, as it is after a `break`
/// that ended it before. An array whose release runs PHP code is left to the
/// interpreter.
#[inline(never)]
#[expect(clippy::ptr_arg, reason = "a slice is one more argument in `run_fast`")]
pub(crate) fn finish<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    op: FastOp,
    ip: usize,
) -> usize {
    let handle = op.a as usize;
    match t[handle] {
        TAG_UNINIT => ip + 1,
        TAG_HEAP if !free_heap.keeps_slot(heap, v[handle]) => {
            let slot = v[handle] as u32;
            t[handle] = TAG_UNINIT;
            if let Some(held) = heap.get_mut(slot as usize) {
                *held = None;
                free_heap.push(slot);
            }
            ip + 1
        }
        _ => NOT_MADE,
    }
}

/// A running loop before it has registers (see `FastScratch::loops`).
pub(crate) struct Waiting {
    number: u8,
    /// Its array and where it goes on; `None` when Tier 2 does not run it.
    walked: Option<(Shared<PhpArray>, usize)>,
}

/// Takes the loops that run in `frame`, the innermost one, for
/// [`load_loops`], and answers the frame as it then is. A loop that is not by
/// value over an array stays.
#[cold]
#[inline(never)]
pub(crate) fn take_loops(
    loops: &mut Vec<Waiting>,
    stack: &mut CallStack,
    function: &FastFunction,
    frame: Frame,
) -> Frame {
    let Some(iterators) = stack.current_iterators_present() else {
        return frame;
    };
    for number in 0..function.loops {
        let walked = match iterators.take_array(u16::from(number)) {
            Some(None) => continue,
            taken => taken.flatten(),
        };
        loops.push(Waiting { number, walked });
    }
    stack.settle_iterators();
    stack.current().copied().unwrap_or(frame)
}

/// Puts what [`take_loops`] took in the registers of the entry frame, whether
/// there was anything.
#[inline(always)]
pub(crate) fn load_loops<const DUE: bool>(
    fast_stack: &mut FastStack<DUE>,
    function: &FastFunction,
) -> bool {
    !fast_stack.scratch.loops.is_empty() && load_each(fast_stack, function)
}

#[cold]
#[inline(never)]
fn load_each<const DUE: bool>(fast_stack: &mut FastStack<DUE>, function: &FastFunction) -> bool {
    while let Some(Waiting { number, walked }) = fast_stack.scratch.loops.pop() {
        let handle = function.bytecode_registers() + REGISTERS * number as usize;
        let Some((array, next)) = walked else {
            fast_stack.tags[handle] = TAG_NULL;
            continue;
        };
        let slot = fast_stack.alloc_heap(Value::Array(array));
        fast_stack.tags[handle] = TAG_HEAP;
        fast_stack.bits[handle] = u64::from(slot);
        fast_stack.tags[handle + 1] = TAG_INT;
        fast_stack.bits[handle + 1] = next as u64;
    }
    true
}

/// Gives the innermost frame of the interpreter, which was made from the one
/// at `base`, the loops that run in it.
pub(crate) fn put_loops<const DUE: bool>(
    fast_stack: &mut FastStack<DUE>,
    stack: &mut CallStack,
    function: &FastFunction,
    base: usize,
) {
    for number in 0..function.loops {
        let handle = base + function.bytecode_registers() + REGISTERS * number as usize;
        let tag = std::mem::replace(&mut fast_stack.tags[handle], TAG_UNINIT);
        fast_stack.tags[handle + 1] = TAG_UNINIT;
        if tag != TAG_HEAP {
            continue;
        }
        let slot = fast_stack.bits[handle] as u32;
        let Some(Value::Array(array)) = fast_stack.take_heap_slot(slot) else {
            continue;
        };
        let state = running(array, fast_stack.bits[handle + 1] as usize);
        stack
            .current_iterators_mut()
            .insert(u16::from(number), state);
    }
}

/// The interpreter's state of a loop over `array`.
fn running(array: Shared<PhpArray>, next: usize) -> IteratorState {
    IteratorState {
        walked: Walked::Array {
            array,
            bulk_resume: false,
        },
        next,
    }
}
