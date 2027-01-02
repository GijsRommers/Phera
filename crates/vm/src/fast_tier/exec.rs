//! Tier-2 compact register VM execution engine (100% safe Rust).
//!
//! Runs 8-byte [`FastOp`] streams over raw `(tags: &mut Tags, bits: &mut Bits)`
//! windows (zero bounds checks, raw 64-bit `i64`/`f64`, zero-alloc `TAG_CONST`),
//! dispatching pure-scalar inner loops to [`scalar_loop::try_run_scalar_loop`]
//! and pure-integer self-recursion to [`int_rec::run_int_rec_entry`].
//! All slow/heap/array/string/deopt paths live in out-of-line helpers and a
//! single `materialize_deopt` exit at the end of `run_fast`.

use phera_value::Shared;
use std::sync::atomic::Ordering;

use phera_bytecode::{Reg, SymbolId, TypeMask};
use phera_value::{Object, PhpArray, PhpString, Value};
use smallvec::SmallVec;

use crate::calls::call_stack::CallStack;
use crate::calls::execution_loop::{Position, YIELD_AFTER_STEPS};
use crate::calls::frame::Frame;
use crate::calls::prepared_call::CallKind;
use crate::calls::registers::Registers;
use crate::classes::ClassTable;
use crate::code_table::{CodeTable, FunctionIndex};
use crate::fast_tier::borrowed;
use crate::fast_tier::dynamic_calls;
use crate::fast_tier::foreach;
use crate::fast_tier::int_rec::run_int_rec_entry;
use crate::fast_tier::offers::{OFFER_CALLS, offer_calls, passes_by};
use crate::fast_tier::oop::{self, NewResult, StaticEntry};
use crate::fast_tier::scalar_loop::{ScalarExit, offer_scalar_loop, try_run_scalar_loop};
use crate::fast_tier::stack::{
    Bits, Entered, FastFrame, FastStack, FreeSlots, Running, Tags, WINDOW,
};
use crate::fast_tier::{
    CALL_ASSIGNS, CALL_COPIES, CMP_EQ, CMP_GE, CMP_GT, CMP_IDENT, CMP_LE, CMP_LT, CMP_NE,
    CMP_NOT_IDENT, FastEntry, FastExit, FastFunction, FastOp, LeafBody, MAX_ARGUMENTS, Op,
    TAG_BOOL, TAG_CONST, TAG_FLOAT, TAG_HEAP, TAG_INT, TAG_NULL, TAG_UNINIT,
};
use crate::unit_caches::{PropSite, SiteOutcome, SiteRecord, StaticSlot};

const NUM_ADD: u8 = 0;
const NUM_SUB: u8 = 1;
const NUM_MUL: u8 = 2;
const NUM_DIV: u8 = 3;

#[inline(always)]
fn scalar_truthy(tag: u8, bit: u64) -> Option<bool> {
    match tag {
        TAG_NULL => Some(false),
        TAG_BOOL | TAG_INT => Some(bit != 0),
        TAG_FLOAT => {
            let float = f64::from_bits(bit);
            // A NaN coercion warns: bail to the general handlers.
            (!float.is_nan()).then_some(float != 0.0)
        }
        _ => None,
    }
}

#[inline(always)]
fn tag_type_mask(tag: u8, bit: u64, heap: &[Option<Value>], consts: &[Value]) -> Option<TypeMask> {
    match tag {
        TAG_NULL => Some(TypeMask::NULL),
        TAG_BOOL => Some(if bit != 0 {
            TypeMask::TRUE
        } else {
            TypeMask::FALSE
        }),
        TAG_INT => Some(TypeMask::INT),
        TAG_FLOAT => Some(TypeMask::FLOAT),
        TAG_CONST => {
            let val = consts.get(bit as usize)?;
            Some(crate::types::own_type(val))
        }
        TAG_HEAP => {
            let val = heap.get(bit as usize)?.as_ref()?;
            if val.is_reference() {
                None
            } else {
                Some(crate::types::own_type(val))
            }
        }
        _ => None,
    }
}

#[inline(always)]
fn return_mask_fits(
    mask: TypeMask,
    tag: u8,
    bit: u64,
    heap: &[Option<Value>],
    consts: &[Value],
) -> bool {
    if tag == TAG_NULL && mask.intersects(TypeMask::VOID) {
        return true;
    }
    tag_type_mask(tag, bit, heap, consts).is_some_and(|own| mask.intersects(own))
}

#[inline(always)]
fn compare_nums(cmp: u8, lt: u8, lb: u64, rt: u8, rb: u64) -> Option<bool> {
    if lt == TAG_INT && rt == TAG_INT {
        let a = lb as i64;
        let b = rb as i64;
        return Some(match cmp {
            CMP_EQ | CMP_IDENT => a == b,
            CMP_NE | CMP_NOT_IDENT => a != b,
            CMP_LT => a < b,
            CMP_LE => a <= b,
            CMP_GT => a > b,
            CMP_GE => a >= b,
            _ => return None,
        });
    }
    if lt == TAG_FLOAT && rt == TAG_FLOAT {
        let a = f64::from_bits(lb);
        let b = f64::from_bits(rb);
        return Some(match cmp {
            CMP_EQ | CMP_IDENT => a == b,
            CMP_NE | CMP_NOT_IDENT => a != b,
            CMP_LT => a < b,
            CMP_LE => a <= b,
            CMP_GT => a > b,
            CMP_GE => a >= b,
            _ => return None,
        });
    }
    compare_nums_slow(cmp, lt, lb, rt, rb)
}

#[inline(never)]
fn compare_nums_slow(cmp: u8, lt: u8, lb: u64, rt: u8, rb: u64) -> Option<bool> {
    if (lt == TAG_INT || lt == TAG_FLOAT) && (rt == TAG_INT || rt == TAG_FLOAT) {
        if cmp == CMP_IDENT {
            return Some(false);
        }
        if cmp == CMP_NOT_IDENT {
            return Some(true);
        }
        let a = if lt == TAG_FLOAT {
            f64::from_bits(lb)
        } else {
            (lb as i64) as f64
        };
        let b = if rt == TAG_FLOAT {
            f64::from_bits(rb)
        } else {
            (rb as i64) as f64
        };
        return Some(match cmp {
            CMP_EQ => a == b,
            CMP_NE => a != b,
            CMP_LT => a < b,
            CMP_LE => a <= b,
            CMP_GT => a > b,
            CMP_GE => a >= b,
            _ => return None,
        });
    }
    if (cmp == CMP_IDENT || cmp == CMP_NOT_IDENT)
        && lt != TAG_UNINIT
        && rt != TAG_UNINIT
        && lt < TAG_CONST
        && rt < TAG_CONST
    {
        let eq = lt == rt
            && match lt {
                TAG_NULL => true,
                TAG_BOOL | TAG_INT => lb == rb,
                TAG_FLOAT => f64::from_bits(lb) == f64::from_bits(rb),
                _ => false,
            };
        return Some(if cmp == CMP_IDENT { eq } else { !eq });
    }
    None
}

#[cold]
#[inline(never)]
fn release_dst_slot<const DUE: bool>(
    idx: u32,
    dst: usize,
    local_count: u8,
    heap: &mut [Option<Value>],
    free_heap: &mut FreeSlots<DUE>,
) -> bool {
    if dst < local_count as usize
        && heap
            .get(idx as usize)
            .and_then(Option::as_ref)
            .is_some_and(Value::is_reference)
    {
        return false;
    }
    if free_heap.keeps_slot(heap, u64::from(idx)) {
        return false;
    }
    if let Some(slot) = heap.get_mut(idx as usize) {
        *slot = None;
        free_heap.push(idx);
    }
    true
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn write_scalar<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    dst: usize,
    tag: u8,
    bit: u64,
    local_count: u8,
    heap: &mut [Option<Value>],
    free_heap: &mut FreeSlots<DUE>,
) -> bool {
    if t[dst] == TAG_HEAP && !release_dst_slot(v[dst] as u32, dst, local_count, heap, free_heap) {
        return false;
    }
    t[dst] = tag;
    v[dst] = bit;
    true
}

/// Stores the literal of a `SiteOutcome::LeafLiteral` method: a scalar in
/// the register's bits, anything else in a heap slot. Out of line, so the
/// method-call arm of the loop stays small.
#[inline(never)]
fn write_leaf_literal<const DUE: bool>(
    (t, v): (&mut Tags, &mut Bits),
    dst: usize,
    value: Option<Value>,
    local_count: u8,
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
) -> bool {
    let (tag, bits) = match value {
        Some(Value::Null) => (TAG_NULL, 0),
        Some(Value::Boolean(value)) => (TAG_BOOL, u64::from(value.get())),
        Some(value) => {
            return write_heap(t, v, dst, value, local_count, has_heap, heap, free_heap);
        }
        None => return false,
    };
    write_scalar(t, v, dst, tag, bits, local_count, heap, free_heap)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn write_heap<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    dst: usize,
    value: Value,
    local_count: u8,
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
) -> bool {
    if t[dst] == TAG_HEAP {
        let idx = v[dst] as usize;
        if dst < local_count as usize
            && heap
                .get(idx)
                .and_then(Option::as_ref)
                .is_some_and(Value::is_reference)
        {
            return false;
        }
        if free_heap.keeps_slot(heap, idx as u64) {
            return false;
        }
        if let Some(slot) = heap.get_mut(idx) {
            *slot = Some(value);
            *has_heap = true;
            return true;
        }
    }
    let idx = if let Some(slot) = free_heap.pop() {
        heap[slot as usize] = Some(value);
        slot
    } else {
        let slot = heap.len() as u32;
        heap.push(Some(value));
        slot
    };
    t[dst] = TAG_HEAP;
    v[dst] = u64::from(idx);
    *has_heap = true;
    true
}

#[inline(always)]
fn read_owned_value(tag: u8, bit: u64, heap: &[Option<Value>], consts: &[Value]) -> Option<Value> {
    match tag {
        TAG_INT => Some(Value::Int(bit as i64)),
        TAG_FLOAT => Some(Value::Float(f64::from_bits(bit))),
        TAG_BOOL => Some(Value::Bool(bit != 0)),
        TAG_NULL => Some(Value::Null),
        TAG_CONST => consts.get(bit as usize).cloned(),
        TAG_HEAP => {
            let val = heap.get(bit as usize)?.as_ref()?;
            if val.is_reference() {
                None
            } else {
                Some(val.clone())
            }
        }
        _ => None,
    }
}

#[inline(never)]
fn num_binary_slow(kind: u8, lt: u8, lb: u64, rt: u8, rb: u64) -> Option<(u8, u64)> {
    if lt == TAG_INT && rt == TAG_INT {
        let a = lb as i64;
        let b = rb as i64;
        return match kind {
            NUM_ADD => Some(match a.checked_add(b) {
                Some(s) => (TAG_INT, s as u64),
                None => (TAG_FLOAT, ((a as f64) + (b as f64)).to_bits()),
            }),
            NUM_SUB => Some(match a.checked_sub(b) {
                Some(s) => (TAG_INT, s as u64),
                None => (TAG_FLOAT, ((a as f64) - (b as f64)).to_bits()),
            }),
            NUM_MUL => Some(match a.checked_mul(b) {
                Some(p) => (TAG_INT, p as u64),
                None => (TAG_FLOAT, ((a as f64) * (b as f64)).to_bits()),
            }),
            NUM_DIV => {
                if b == 0 {
                    return None;
                }
                if a == i64::MIN && b == -1 {
                    Some((TAG_FLOAT, (-(i64::MIN as f64)).to_bits()))
                } else if a % b == 0 {
                    Some((TAG_INT, (a / b) as u64))
                } else {
                    Some((TAG_FLOAT, ((a as f64) / (b as f64)).to_bits()))
                }
            }
            _ => None,
        };
    }
    if (lt != TAG_INT && lt != TAG_FLOAT) || (rt != TAG_INT && rt != TAG_FLOAT) {
        return None;
    }
    let a = if lt == TAG_FLOAT {
        f64::from_bits(lb)
    } else {
        (lb as i64) as f64
    };
    let b = if rt == TAG_FLOAT {
        f64::from_bits(rb)
    } else {
        (rb as i64) as f64
    };
    let res = match kind {
        NUM_ADD => a + b,
        NUM_SUB => a - b,
        NUM_MUL => a * b,
        NUM_DIV => {
            if b == 0.0 {
                return None;
            }
            a / b
        }
        _ => return None,
    };
    Some((TAG_FLOAT, res.to_bits()))
}

/// `$last = $line;` when both hold a value in the heap: heap slot `to` gets
/// a copy of what slot `from` holds, and stays the register's. False for a
/// reference, whose value the interpreter reads or writes, and when giving
/// up the old value would run PHP code.
#[inline(always)]
fn copy_over<const DUE: bool>(
    heap: &mut [Option<Value>],
    free_heap: &FreeSlots<DUE>,
    (from, to): (u64, u64),
    is_variable: bool,
) -> bool {
    let Some(Some(source)) = heap.get(from as usize) else {
        return false;
    };
    let old = heap.get(to as usize);
    if source.is_reference()
        || old.is_none_or(|old| {
            is_variable && matches!(old, Some(Value::Reference(_))) || free_heap.keeps(old)
        })
    {
        return false;
    }
    let value = crate::fast::duplicate(source);
    crate::fast::write_slot(&mut heap[to as usize], Some(value));
    true
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn move_heap_slow<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    dst: usize,
    src_idx: u64,
    local_count: u8,
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
) -> bool {
    if t[dst] == TAG_HEAP {
        let is_variable = dst < local_count as usize;
        return copy_over(heap, free_heap, (src_idx, v[dst]), is_variable);
    }
    let Some(Some(value)) = heap.get(src_idx as usize) else {
        return false;
    };
    if value.is_reference() {
        return false;
    }
    let value = value.clone();
    write_heap(t, v, dst, value, local_count, has_heap, heap, free_heap)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn assign_take_heap_slow<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    dst: usize,
    src: usize,
    local_count: u8,
    has_heap: &mut bool,
    heap: &mut [Option<Value>],
    free_heap: &mut FreeSlots<DUE>,
    classes: &mut ClassTable,
) -> bool {
    let src_idx = v[src] as usize;
    if heap
        .get(src_idx)
        .and_then(Option::as_ref)
        .is_none_or(Value::is_reference)
    {
        return false;
    }
    if t[dst] == TAG_HEAP
        && dst < local_count as usize
        && heap
            .get(v[dst] as usize)
            .and_then(Option::as_ref)
            .is_some_and(Value::is_reference)
    {
        return false;
    }
    if dst != src {
        if t[dst] == TAG_HEAP && free_heap.keeps_slot(heap, v[dst]) {
            return false;
        }
        if t[dst] == TAG_HEAP
            && let Some(slot) = heap.get_mut(v[dst] as usize)
        {
            if let Some(old) = slot.take() {
                classes.recycle_object(old);
            }
            free_heap.push(v[dst] as u32);
        }
        t[dst] = TAG_HEAP;
        v[dst] = v[src];
        t[src] = TAG_UNINIT;
        *has_heap = true;
    }
    true
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn str_append_helper<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    loc: usize,
    src: usize,
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    consts: &[Value],
) -> bool {
    let lt = t[loc];
    let rt = t[src];
    let mut stack_buf = [0u8; 20];
    let rhs_bytes: &[u8] = if rt == TAG_CONST {
        match consts.get(v[src] as usize) {
            Some(Value::InternedStr(s)) => s.as_bytes(),
            Some(Value::String(s)) => s.as_bytes(),
            _ => return false,
        }
    } else if rt == TAG_HEAP {
        let r_idx = v[src] as usize;
        if lt == TAG_HEAP && (v[loc] as usize) == r_idx {
            return false;
        }
        match heap.get(r_idx) {
            Some(Some(Value::InternedStr(s))) => s.as_bytes(),
            Some(Some(Value::String(s))) => {
                // Another handle, as the left operand is in the same heap.
                let right = s.clone();
                let held = v[loc] as usize;
                // A text joined to nothing is shared, not copied.
                if lt == TAG_CONST && consts.get(held).is_some_and(is_empty_text) {
                    let slot = dynamic_calls::put(heap, free_heap, Value::String(right));
                    (t[loc], v[loc]) = (TAG_HEAP, u64::from(slot));
                    *has_heap = true;
                    return true;
                }
                if lt == TAG_HEAP
                    && let Some(Some(left)) = heap.get_mut(held)
                    && is_empty_text(left)
                {
                    *left = Value::String(right);
                    return true;
                }
                let bytes = right.as_bytes();
                return str_append_owned_bytes(t, v, loc, bytes, has_heap, heap, free_heap, consts);
            }
            _ => return false,
        }
    } else {
        match scalar_text(rt, v[src], &mut stack_buf) {
            Some(text) => text,
            None => return false,
        }
    };
    str_append_owned_bytes(t, v, loc, rhs_bytes, has_heap, heap, free_heap, consts)
}

#[inline(always)]
fn is_empty_text(value: &Value) -> bool {
    match value {
        Value::InternedStr(text) => text.as_bytes().is_empty(),
        Value::String(text) => text.as_bytes().is_empty(),
        _ => false,
    }
}

/// The text of an integer, a boolean or null. A float's depends on the
/// `precision` setting.
#[inline]
pub(crate) fn scalar_text(tag: u8, bits: u64, digits: &mut [u8; 20]) -> Option<&[u8]> {
    match tag {
        TAG_INT => {
            let integer = bits as i64;
            let mut rest = integer.unsigned_abs();
            let mut start = digits.len();
            loop {
                start -= 1;
                digits[start] = b'0' + (rest % 10) as u8;
                rest /= 10;
                if rest == 0 {
                    break;
                }
            }
            if integer < 0 {
                start -= 1;
                digits[start] = b'-';
            }
            Some(&digits[start..])
        }
        TAG_BOOL if bits != 0 => Some(b"1"),
        TAG_BOOL | TAG_NULL => Some(b""),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn str_append_owned_bytes<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    loc: usize,
    rhs_bytes: &[u8],
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    consts: &[Value],
) -> bool {
    let lt = t[loc];
    if lt == TAG_HEAP {
        let idx = v[loc] as usize;
        match heap.get_mut(idx) {
            // Nothing joined to a text leaves it as it is, also when it is
            // shared.
            Some(Some(Value::String(_) | Value::InternedStr(_))) if rhs_bytes.is_empty() => true,
            Some(Some(Value::String(s))) => {
                s.push_bytes(rhs_bytes);
                true
            }
            Some(Some(slot @ Value::InternedStr(_))) => {
                let Value::InternedStr(s) = *slot else {
                    unreachable!()
                };
                *slot = Value::String(PhpString::concat(s.as_bytes(), rhs_bytes));
                true
            }
            _ => false,
        }
    } else {
        let mut digits = [0u8; 20];
        let lhs_bytes = if lt == TAG_CONST {
            match consts.get(v[loc] as usize) {
                Some(Value::InternedStr(_) | Value::String(_)) if rhs_bytes.is_empty() => {
                    return true;
                }
                Some(Value::InternedStr(s)) => s.as_bytes(),
                Some(Value::String(s)) => s.as_bytes(),
                _ => return false,
            }
        } else {
            match scalar_text(lt, v[loc], &mut digits) {
                Some(text) => text,
                None => return false,
            }
        };
        let joined = Value::String(PhpString::concat(lhs_bytes, rhs_bytes));
        let idx = dynamic_calls::put(heap, free_heap, joined);
        t[loc] = TAG_HEAP;
        v[loc] = u64::from(idx);
        *has_heap = true;
        true
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn new_array_helper<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    dst: usize,
    cap: i32,
    local_count: u8,
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
) -> bool {
    write_heap(
        t,
        v,
        dst,
        crate::arrays::new_array(cap as u16),
        local_count,
        has_heap,
        heap,
        free_heap,
    )
}

/// Helper to read a `PhpArray` int slot using direct `list_slots()` fast path.
#[inline(always)]
fn array_get_int_fast(arr: &PhpArray, key: i64) -> Option<&Value> {
    if let Some((start, slots)) = arr.list_slots() {
        let off = key.wrapping_sub(start);
        if off >= 0 && (off as usize) < slots.len() {
            return slots[off as usize].as_ref();
        }
        return None;
    }
    arr.get_int(key)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn arr_get_int_helper<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    dst: usize,
    arr_r: usize,
    idx_r: usize,
    quiet: bool,
    local_count: u8,
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    consts: &[Value],
) -> bool {
    if t[idx_r] != TAG_INT {
        return false;
    }
    let key = v[idx_r] as i64;
    let bt = t[arr_r];

    enum Found {
        Scalar(u8, u64),
        Heap(Value),
        Bail,
    }

    let resolve_val = |val: &Value| -> Found {
        match val {
            Value::Int(i) => Found::Scalar(TAG_INT, *i as u64),
            Value::Double(f) => Found::Scalar(TAG_FLOAT, f.get().to_bits()),
            Value::Boolean(b) => Found::Scalar(TAG_BOOL, u64::from(b.get())),
            Value::Null => Found::Scalar(TAG_NULL, 0),
            other if !other.is_reference() => Found::Heap(other.clone()),
            _ => Found::Bail,
        }
    };

    let resolve_bytes = |bytes: &[u8]| -> Found {
        if key >= 0 && (key as usize) < bytes.len() {
            Found::Heap(Value::String(PhpString::from(vec![bytes[key as usize]])))
        } else {
            Found::Bail
        }
    };

    let found = if bt == TAG_HEAP {
        match heap.get(v[arr_r] as usize) {
            Some(Some(Value::Array(rc))) => match array_get_int_fast(rc, key) {
                Some(val) => resolve_val(val),
                None if quiet => Found::Scalar(TAG_NULL, 0),
                None => Found::Bail,
            },
            Some(Some(Value::InternedStr(s))) => resolve_bytes(s.as_bytes()),
            Some(Some(Value::String(s))) => resolve_bytes(s.as_bytes()),
            Some(Some(Value::Reference(cell))) => {
                if let Ok(guard) = cell.try_borrow() {
                    match &*guard {
                        Value::Array(rc) => match array_get_int_fast(rc, key) {
                            Some(val) => resolve_val(val),
                            None if quiet => Found::Scalar(TAG_NULL, 0),
                            None => Found::Bail,
                        },
                        _ => Found::Bail,
                    }
                } else {
                    Found::Bail
                }
            }
            _ => Found::Bail,
        }
    } else if bt == TAG_CONST {
        match consts.get(v[arr_r] as usize) {
            Some(Value::InternedStr(s)) => resolve_bytes(s.as_bytes()),
            Some(Value::String(s)) => resolve_bytes(s.as_bytes()),
            Some(Value::Array(rc)) => match array_get_int_fast(rc, key) {
                Some(val) => resolve_val(val),
                None if quiet => Found::Scalar(TAG_NULL, 0),
                None => Found::Bail,
            },
            _ => Found::Bail,
        }
    } else {
        Found::Bail
    };

    match found {
        Found::Scalar(tag, bit) => write_scalar(t, v, dst, tag, bit, local_count, heap, free_heap),
        Found::Heap(val) => write_heap(t, v, dst, val, local_count, has_heap, heap, free_heap),
        Found::Bail => false,
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn arr_2d_get_int_helper<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    dst: usize,
    arr_r: usize,
    idx1_r: usize,
    idx2_r: usize,
    quiet: bool,
    local_count: u8,
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
) -> bool {
    if t[arr_r] != TAG_HEAP || t[idx1_r] != TAG_INT || t[idx2_r] != TAG_INT {
        return false;
    }
    let k1 = v[idx1_r] as i64;
    let k2 = v[idx2_r] as i64;

    enum Found2 {
        Scalar(u8, u64),
        Heap(Value),
        Bail,
    }

    let found = match heap.get(v[arr_r] as usize) {
        Some(Some(Value::Array(rc1))) => match array_get_int_fast(rc1, k1) {
            Some(Value::Array(rc2)) => match array_get_int_fast(rc2, k2) {
                Some(Value::Int(i)) => Found2::Scalar(TAG_INT, *i as u64),
                Some(Value::Double(f)) => Found2::Scalar(TAG_FLOAT, f.get().to_bits()),
                Some(Value::Boolean(b)) => Found2::Scalar(TAG_BOOL, u64::from(b.get())),
                Some(Value::Null) => Found2::Scalar(TAG_NULL, 0),
                Some(other) if !other.is_reference() => Found2::Heap(other.clone()),
                None if quiet => Found2::Scalar(TAG_NULL, 0),
                _ => Found2::Bail,
            },
            None if quiet => Found2::Scalar(TAG_NULL, 0),
            _ => Found2::Bail,
        },
        _ => Found2::Bail,
    };

    match found {
        Found2::Scalar(tag, bit) => write_scalar(t, v, dst, tag, bit, local_count, heap, free_heap),
        Found2::Heap(val) => write_heap(t, v, dst, val, local_count, has_heap, heap, free_heap),
        Found2::Bail => false,
    }
}

/// Whether replacing or removing the element at `key` would run PHP code.
#[cold]
#[inline(never)]
fn element_is_kept(array: &PhpArray, key: i64) -> bool {
    array_get_int_fast(array, key).is_some_and(Value::release_runs_code)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn arr_set_int_helper<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    arr_r: usize,
    idx_r: usize,
    src_r: usize,
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    consts: &[Value],
) -> bool {
    if t[idx_r] != TAG_INT {
        return false;
    }
    let key = v[idx_r] as i64;
    let Some(val) = read_owned_value(t[src_r], v[src_r], heap, consts) else {
        return false;
    };
    // PHP auto-vivification: `$arr[$i] = $v` on undefined / `null` creates a new array!
    if t[arr_r] == TAG_UNINIT || t[arr_r] == TAG_NULL {
        let mut arr = PhpArray::new();
        if arr.insert_int_if_not_ref(key, val).is_err() {
            return false;
        }
        let slot = if let Some(free) = free_heap.pop() {
            heap[free as usize] = Some(Value::Array(Shared::new(arr)));
            free
        } else {
            let s = heap.len() as u32;
            heap.push(Some(Value::Array(Shared::new(arr))));
            s
        };
        t[arr_r] = TAG_HEAP;
        v[arr_r] = u64::from(slot);
        *has_heap = true;
        return true;
    }
    if t[arr_r] != TAG_HEAP {
        return false;
    }
    let set_in = |rc: &mut Shared<PhpArray>, val: Value| -> bool {
        let arr = Shared::make_mut(rc);
        if DUE && element_is_kept(arr, key) {
            return false;
        }
        if let Some((start, slots)) = arr.list_slots_mut() {
            let off = key.wrapping_sub(start);
            if off >= 0
                && (off as usize) < slots.len()
                && let Some(existing) = &mut slots[off as usize]
            {
                if !existing.is_reference() {
                    *existing = val;
                    return true;
                }
                return false;
            }
        }
        arr.insert_int_if_not_ref(key, val).is_ok()
    };
    match heap.get_mut(v[arr_r] as usize) {
        Some(Some(Value::Array(rc))) => set_in(rc, val),
        Some(Some(Value::Reference(cell))) => {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                match &mut *guard {
                    Value::Array(rc) => set_in(rc, val),
                    _ => false,
                }
            } else {
                false
            }
        }
        _ => false,
    }
}

/// 2D integer-indexed array write `$arr[$i1][$i2] = $src` (with auto-vivification).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn arr_2d_set_int_helper<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    arr_r: usize,
    i1_r: usize,
    i2_r: usize,
    src_r: usize,
    has_heap: &mut bool,
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    consts: &[Value],
) -> bool {
    if t[i1_r] != TAG_INT || t[i2_r] != TAG_INT {
        return false;
    }
    let k1 = v[i1_r] as i64;
    let k2 = v[i2_r] as i64;
    let Some(val) = read_owned_value(t[src_r], v[src_r], heap, consts) else {
        return false;
    };
    if t[arr_r] == TAG_UNINIT || t[arr_r] == TAG_NULL {
        let mut inner = PhpArray::new();
        if inner.insert_int_if_not_ref(k2, val).is_err() {
            return false;
        }
        let mut outer = PhpArray::new();
        if outer
            .insert_int_if_not_ref(k1, Value::Array(Shared::new(inner)))
            .is_err()
        {
            return false;
        }
        let slot = if let Some(free) = free_heap.pop() {
            heap[free as usize] = Some(Value::Array(Shared::new(outer)));
            free
        } else {
            let s = heap.len() as u32;
            heap.push(Some(Value::Array(Shared::new(outer))));
            s
        };
        t[arr_r] = TAG_HEAP;
        v[arr_r] = u64::from(slot);
        *has_heap = true;
        return true;
    }
    if t[arr_r] != TAG_HEAP {
        return false;
    }
    let Some(Some(Value::Array(outer_rc))) = heap.get_mut(v[arr_r] as usize) else {
        return false;
    };
    let outer = Shared::make_mut(outer_rc);
    if let Some(slot) = outer.get_mut_int(k1) {
        match slot {
            Value::Array(inner_rc) => {
                let inner = Shared::make_mut(inner_rc);
                if DUE && element_is_kept(inner, k2) {
                    return false;
                }
                if let Some((start, slots)) = inner.list_slots_mut() {
                    let off = k2.wrapping_sub(start);
                    if off >= 0
                        && (off as usize) < slots.len()
                        && let Some(existing) = &mut slots[off as usize]
                    {
                        if !existing.is_reference() {
                            *existing = val;
                            return true;
                        }
                        return false;
                    }
                }
                inner.insert_int_if_not_ref(k2, val).is_ok()
            }
            Value::Null => {
                let mut inner = PhpArray::new();
                if inner.insert_int_if_not_ref(k2, val).is_err() {
                    return false;
                }
                *slot = Value::Array(Shared::new(inner));
                true
            }
            _ => false,
        }
    } else {
        let mut inner = PhpArray::new();
        if inner.insert_int_if_not_ref(k2, val).is_err() {
            return false;
        }
        outer
            .insert_int_if_not_ref(k1, Value::Array(Shared::new(inner)))
            .is_ok()
    }
}

#[inline(never)]
fn arr_add_assign_int_helper(
    t: &Tags,
    v: &Bits,
    arr_r: usize,
    idx_r: usize,
    src_r: usize,
    heap: &mut [Option<Value>],
) -> bool {
    if t[arr_r] != TAG_HEAP || t[idx_r] != TAG_INT {
        return false;
    }
    let st = t[src_r];
    if st != TAG_INT && st != TAG_FLOAT {
        return false;
    }
    let key = v[idx_r] as i64;
    let rhs_bit = v[src_r];
    let Some(Some(Value::Array(rc))) = heap.get_mut(v[arr_r] as usize) else {
        return false;
    };
    let target = Shared::make_mut(rc);
    let Some(slot) = target.get_mut_int(key) else {
        return false;
    };
    match (slot, st) {
        (slot @ Value::Int(_), TAG_INT) => {
            let Value::Int(lhs) = *slot else {
                unreachable!()
            };
            let rhs = rhs_bit as i64;
            match lhs.checked_add(rhs) {
                Some(sum) => *slot = Value::Int(sum),
                None => *slot = Value::Float((lhs as f64) + (rhs as f64)),
            }
            true
        }
        (slot @ Value::Double(_), TAG_FLOAT) => {
            let Value::Double(lhs) = *slot else {
                unreachable!()
            };
            *slot = Value::Float(lhs.get() + f64::from_bits(rhs_bit));
            true
        }
        (slot @ Value::Double(_), TAG_INT) => {
            let Value::Double(lhs) = *slot else {
                unreachable!()
            };
            *slot = Value::Float(lhs.get() + (rhs_bit as i64) as f64);
            true
        }
        (slot @ Value::Int(_), TAG_FLOAT) => {
            let Value::Int(lhs) = *slot else {
                unreachable!()
            };
            *slot = Value::Float((lhs as f64) + f64::from_bits(rhs_bit));
            true
        }
        _ => false,
    }
}

#[inline(never)]
fn arr_add_from_arr_helper(
    t: &Tags,
    v: &Bits,
    dst_arr_r: usize,
    src_arr_r: usize,
    idx_r: usize,
    heap: &mut [Option<Value>],
) -> bool {
    if t[dst_arr_r] != TAG_HEAP || t[src_arr_r] != TAG_HEAP || t[idx_r] != TAG_INT {
        return false;
    }
    let key = v[idx_r] as i64;
    enum RhsNum {
        Int(i64),
        Float(f64),
    }
    let rhs = match heap.get(v[src_arr_r] as usize) {
        Some(Some(Value::Array(rc))) => match array_get_int_fast(rc, key) {
            Some(Value::Int(i)) => RhsNum::Int(*i),
            Some(Value::Double(f)) => RhsNum::Float(f.get()),
            _ => return false,
        },
        _ => return false,
    };
    let Some(Some(Value::Array(rc))) = heap.get_mut(v[dst_arr_r] as usize) else {
        return false;
    };
    let target = Shared::make_mut(rc);
    let Some(slot) = target.get_mut_int(key) else {
        return false;
    };
    match (slot, rhs) {
        (slot @ Value::Int(_), RhsNum::Int(rv)) => {
            let Value::Int(lv) = *slot else {
                unreachable!()
            };
            match lv.checked_add(rv) {
                Some(sum) => *slot = Value::Int(sum),
                None => *slot = Value::Float((lv as f64) + (rv as f64)),
            }
            true
        }
        (slot @ Value::Double(_), RhsNum::Float(rv)) => {
            let Value::Double(lv) = *slot else {
                unreachable!()
            };
            *slot = Value::Float(lv.get() + rv);
            true
        }
        (slot @ Value::Double(_), RhsNum::Int(rv)) => {
            let Value::Double(lv) = *slot else {
                unreachable!()
            };
            *slot = Value::Float(lv.get() + (rv as f64));
            true
        }
        (slot @ Value::Int(_), RhsNum::Float(rv)) => {
            let Value::Int(lv) = *slot else {
                unreachable!()
            };
            *slot = Value::Float((lv as f64) + rv);
            true
        }
        _ => false,
    }
}

enum ArrayLoopExit {
    Done(usize),
    Yield,
    Bail(usize),
}

/// Hoisted-slice inner loop for `for ($j = ...; $j >= lim; $j--) $Y[$j] += $X[$j]`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn arr_add_from_arr_loop_helper(
    t: &Tags,
    v: &mut Bits,
    dst_arr_r: usize,
    src_arr_r: usize,
    idx_r: usize,
    lim: i64,
    heap: &mut [Option<Value>],
    budget_start: usize,
) -> ArrayLoopExit {
    if t[dst_arr_r] != TAG_HEAP || t[src_arr_r] != TAG_HEAP || t[idx_r] != TAG_INT {
        return ArrayLoopExit::Bail(0);
    }
    let dst_slot = v[dst_arr_r] as usize;
    let src_slot = v[src_arr_r] as usize;
    let mut j = v[idx_r] as i64;
    let mut budget = budget_start.max(1);

    // Distinct `Storage::List` arrays: borrow both slices ONCE outside the loop!
    if dst_slot != src_slot && dst_slot < heap.len() && src_slot < heap.len() {
        let (dst_opt, src_opt) = if dst_slot < src_slot {
            let (left, right) = heap.split_at_mut(src_slot);
            (&mut left[dst_slot], &right[0])
        } else {
            let (left, right) = heap.split_at_mut(dst_slot);
            (&mut right[0], &left[src_slot])
        };
        if let (Some(Value::Array(dst_rc)), Some(Value::Array(src_rc))) = (dst_opt, src_opt) {
            let dst_arr = Shared::make_mut(dst_rc);
            if let (Some((d_start, d_slots)), Some((s_start, s_slots))) =
                (dst_arr.list_slots_mut(), src_rc.list_slots())
            {
                loop {
                    let d_off = j.wrapping_sub(d_start);
                    let s_off = j.wrapping_sub(s_start);
                    if d_off < 0
                        || s_off < 0
                        || (d_off as usize) >= d_slots.len()
                        || (s_off as usize) >= s_slots.len()
                    {
                        v[idx_r] = j as u64;
                        return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
                    }
                    match (&mut d_slots[d_off as usize], &s_slots[s_off as usize]) {
                        (Some(Value::Int(lv)), Some(Value::Int(rv))) => {
                            if let Some(sum) = lv.checked_add(*rv) {
                                *lv = sum;
                            } else {
                                d_slots[d_off as usize] =
                                    Some(Value::Float((*lv as f64) + (*rv as f64)));
                            }
                        }
                        (Some(Value::Double(lv)), Some(Value::Double(rv))) => {
                            *lv = phera_value::Double::new(lv.get() + rv.get());
                        }
                        (Some(Value::Double(lv)), Some(Value::Int(rv))) => {
                            *lv = phera_value::Double::new(lv.get() + *rv as f64);
                        }
                        (Some(Value::Int(lv)), Some(Value::Double(rv))) => {
                            let res = (*lv as f64) + rv.get();
                            d_slots[d_off as usize] = Some(Value::Float(res));
                        }
                        _ => {
                            v[idx_r] = j as u64;
                            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
                        }
                    }
                    let Some(next_j) = j.checked_sub(1) else {
                        v[idx_r] = j as u64;
                        return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
                    };
                    j = next_j;
                    if j < lim {
                        v[idx_r] = j as u64;
                        return ArrayLoopExit::Done(budget_start.saturating_sub(budget));
                    }
                    budget -= 1;
                    if budget == 0 {
                        v[idx_r] = j as u64;
                        return ArrayLoopExit::Yield;
                    }
                }
            }
        }
    }

    // Fallback (aliased arrays or `Storage::Map`): run one iteration at a time.
    loop {
        v[idx_r] = j as u64;
        if !arr_add_from_arr_helper(t, v, dst_arr_r, src_arr_r, idx_r, heap) {
            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
        }
        let Some(next_j) = j.checked_sub(1) else {
            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
        };
        j = next_j;
        if j < lim {
            v[idx_r] = j as u64;
            return ArrayLoopExit::Done(budget_start.saturating_sub(budget));
        }
        budget -= 1;
        if budget == 0 {
            v[idx_r] = j as u64;
            return ArrayLoopExit::Yield;
        }
    }
}

/// Hoisted-slice inner loop for `for ($k = ...; $k <= lim; $k += $step) unset($flags[$k])`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn arr_unset_step_loop_helper<const DUE: bool>(
    t: &Tags,
    v: &mut Bits,
    arr_r: usize,
    k_r: usize,
    step_r: usize,
    lim: i64,
    heap: &mut [Option<Value>],
    budget_start: usize,
) -> ArrayLoopExit {
    if t[arr_r] != TAG_HEAP || t[k_r] != TAG_INT || t[step_r] != TAG_INT {
        return ArrayLoopExit::Bail(0);
    }
    let step = v[step_r] as i64;
    let mut k = v[k_r] as i64;
    let mut budget = budget_start.max(1);

    if let Some(Some(Value::Array(rc))) = heap.get_mut(v[arr_r] as usize) {
        let arr = Shared::make_mut(rc);
        if let Some((start, slots, dead)) = arr.list_slots_mut_with_dead() {
            loop {
                let off = k.wrapping_sub(start);
                if off >= 0
                    && let Some(slot) = slots.get_mut(off as usize)
                {
                    if DUE && slot.as_ref().is_some_and(Value::release_runs_code) {
                        v[k_r] = k as u64;
                        return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
                    }
                    if slot.take().is_some() {
                        *dead += 1;
                    }
                }
                let Some(next_k) = k.checked_add(step) else {
                    v[k_r] = k as u64;
                    return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
                };
                k = next_k;
                if k > lim {
                    v[k_r] = k as u64;
                    return ArrayLoopExit::Done(budget_start.saturating_sub(budget));
                }
                budget -= 1;
                if budget == 0 {
                    v[k_r] = k as u64;
                    return ArrayLoopExit::Yield;
                }
            }
        }
    }
    ArrayLoopExit::Bail(0)
}

/// Hoisted-slice inner loop for `for ($k = ...; $k <= lim; $k += $step) $arr[$k] = $val`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn arr_set_reg_step_loop_helper<const DUE: bool>(
    t: &Tags,
    v: &mut Bits,
    arr_r: usize,
    k_r: usize,
    step_r: usize,
    packed_imm: i32,
    heap: &mut [Option<Value>],
    consts: &[Value],
    budget_start: usize,
) -> ArrayLoopExit {
    if t[arr_r] != TAG_HEAP || t[k_r] != TAG_INT || t[step_r] != TAG_INT {
        return ArrayLoopExit::Bail(0);
    }
    let lim = i64::from(packed_imm & 0x003f_ffff);
    let is_const = (packed_imm & (1 << 23)) != 0;
    let payload = ((packed_imm >> 24) & 0xff) as u8;
    let val = if is_const {
        Value::Int(i64::from(payload as i8))
    } else {
        let r = payload as usize;
        let Some(v_owned) = read_owned_value(t[r], v[r], heap, consts) else {
            return ArrayLoopExit::Bail(0);
        };
        v_owned
    };
    let step = v[step_r] as i64;
    let mut k = v[k_r] as i64;
    let mut budget = budget_start.max(1);

    if let Some(Some(Value::Array(rc))) = heap.get_mut(v[arr_r] as usize) {
        let arr = Shared::make_mut(rc);
        if let Some((start, slots)) = arr.list_slots_mut() {
            loop {
                let off = k.wrapping_sub(start);
                if off < 0 || (off as usize) >= slots.len() {
                    v[k_r] = k as u64;
                    return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
                }
                match &mut slots[off as usize] {
                    Some(existing)
                        if !existing.is_reference() && !(DUE && existing.release_runs_code()) =>
                    {
                        *existing = val.clone();
                    }
                    _ => {
                        v[k_r] = k as u64;
                        return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
                    }
                }
                let Some(next_k) = k.checked_add(step) else {
                    v[k_r] = k as u64;
                    return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
                };
                k = next_k;
                if k > lim {
                    v[k_r] = k as u64;
                    return ArrayLoopExit::Done(budget_start.saturating_sub(budget));
                }
                budget -= 1;
                if budget == 0 {
                    v[k_r] = k as u64;
                    return ArrayLoopExit::Yield;
                }
            }
        }
    }
    ArrayLoopExit::Bail(0)
}

/// Hoisted-slice inner loop for `for ($k = ...; $k < $cols; $k++) $acc += $m1[$i][$k] * $m2[$k][$j]`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn arr_2d_mul_add_loop_helper(
    t: &mut Tags,
    v: &mut Bits,
    acc_r: usize,
    k_r: usize,
    cols_r: usize,
    packed_imm: i32,
    heap: &[Option<Value>],
    budget_start: usize,
) -> ArrayLoopExit {
    let m1_r = (packed_imm & 0xff) as usize;
    let m2_r = ((packed_imm >> 8) & 0xff) as usize;
    let i_r = ((packed_imm >> 16) & 0xff) as usize;
    let j_r = ((packed_imm >> 24) & 0xff) as usize;
    if t[acc_r] != TAG_INT
        || t[k_r] != TAG_INT
        || t[cols_r] != TAG_INT
        || t[i_r] != TAG_INT
        || t[j_r] != TAG_INT
        || t[m1_r] != TAG_HEAP
        || t[m2_r] != TAG_HEAP
    {
        return ArrayLoopExit::Bail(0);
    }
    let i_key = v[i_r] as i64;
    let j_key = v[j_r] as i64;
    let cols = v[cols_r] as i64;
    let mut k = v[k_r] as i64;
    let mut acc = v[acc_r] as i64;
    let mut budget = budget_start.max(1);

    let (Some(Some(Value::Array(m1_rc))), Some(Some(Value::Array(m2_rc)))) =
        (heap.get(v[m1_r] as usize), heap.get(v[m2_r] as usize))
    else {
        return ArrayLoopExit::Bail(0);
    };
    let Some(Value::Array(row1_rc)) = array_get_int_fast(m1_rc, i_key) else {
        return ArrayLoopExit::Bail(0);
    };
    let (Some((r1_start, r1_slots)), Some((m2_start, m2_slots))) =
        (row1_rc.list_slots(), m2_rc.list_slots())
    else {
        return ArrayLoopExit::Bail(0);
    };

    loop {
        let o1 = k.wrapping_sub(r1_start);
        let o2 = k.wrapping_sub(m2_start);
        if o1 < 0 || o2 < 0 || (o1 as usize) >= r1_slots.len() || (o2 as usize) >= m2_slots.len() {
            v[acc_r] = acc as u64;
            v[k_r] = k as u64;
            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
        }
        let Some(Value::Int(a)) = r1_slots[o1 as usize] else {
            v[acc_r] = acc as u64;
            v[k_r] = k as u64;
            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
        };
        let Some(Value::Array(row2_rc)) = &m2_slots[o2 as usize] else {
            v[acc_r] = acc as u64;
            v[k_r] = k as u64;
            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
        };
        let Some(Value::Int(b)) = array_get_int_fast(row2_rc, j_key) else {
            v[acc_r] = acc as u64;
            v[k_r] = k as u64;
            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
        };
        let Some(prod) = a.checked_mul(*b) else {
            v[acc_r] = acc as u64;
            v[k_r] = k as u64;
            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
        };
        let Some(next_acc) = acc.checked_add(prod) else {
            v[acc_r] = acc as u64;
            v[k_r] = k as u64;
            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
        };
        acc = next_acc;
        let Some(next_k) = k.checked_add(1) else {
            v[acc_r] = acc as u64;
            v[k_r] = k as u64;
            return ArrayLoopExit::Bail(budget_start.saturating_sub(budget));
        };
        k = next_k;
        if k >= cols {
            v[acc_r] = acc as u64;
            v[k_r] = k as u64;
            return ArrayLoopExit::Done(budget_start.saturating_sub(budget));
        }
        budget -= 1;
        if budget == 0 {
            v[acc_r] = acc as u64;
            v[k_r] = k as u64;
            return ArrayLoopExit::Yield;
        }
    }
}

#[inline(never)]
fn arr_push_helper(
    t: &Tags,
    v: &Bits,
    arr_r: usize,
    src_r: usize,
    heap: &mut [Option<Value>],
    consts: &[Value],
) -> bool {
    if t[arr_r] != TAG_HEAP {
        return false;
    }
    let Some(val) = read_owned_value(t[src_r], v[src_r], heap, consts) else {
        return false;
    };
    match heap.get_mut(v[arr_r] as usize) {
        Some(Some(Value::Array(rc))) => Shared::make_mut(rc).push(val).is_ok(),
        _ => false,
    }
}

/// Fused `$dst[] = $src[$idx]` avoiding intermediate `write_heap`, extra
/// `Rc::clone`/`Rc::drop`, and `Op::Clear` (hot in merge-sort loops!).
#[inline(never)]
fn arr_push_from_arr_helper(
    t: &Tags,
    v: &Bits,
    dst_arr_r: usize,
    src_arr_r: usize,
    idx_r: usize,
    heap: &mut [Option<Value>],
) -> bool {
    if t[dst_arr_r] != TAG_HEAP || t[src_arr_r] != TAG_HEAP || t[idx_r] != TAG_INT {
        return false;
    }
    let key = v[idx_r] as i64;
    let dst_slot = v[dst_arr_r] as usize;
    let src_slot = v[src_arr_r] as usize;
    if dst_slot != src_slot && dst_slot < heap.len() && src_slot < heap.len() {
        let (dst_opt, src_opt) = if dst_slot < src_slot {
            let (left, right) = heap.split_at_mut(src_slot);
            (&mut left[dst_slot], &right[0])
        } else {
            let (left, right) = heap.split_at_mut(dst_slot);
            (&mut right[0], &left[src_slot])
        };
        let (Some(Value::Array(dst_rc)), Some(Value::Array(src_rc))) = (dst_opt, src_opt) else {
            return false;
        };
        let Some(val) = array_get_int_fast(src_rc, key) else {
            return false;
        };
        if val.is_reference() {
            return false;
        }
        let cloned = crate::fast::duplicate(val);
        return Shared::make_mut(dst_rc).push(cloned).is_ok();
    }
    let cloned = match heap.get(src_slot) {
        Some(Some(Value::Array(src_rc))) => match array_get_int_fast(src_rc, key) {
            Some(val) if !val.is_reference() => crate::fast::duplicate(val),
            _ => return false,
        },
        _ => return false,
    };
    let Some(Some(Value::Array(dst_rc))) = heap.get_mut(dst_slot) else {
        return false;
    };
    Shared::make_mut(dst_rc).push(cloned).is_ok()
}

#[inline(never)]
fn arr_unset_int_helper<const DUE: bool>(
    t: &Tags,
    v: &Bits,
    arr_r: usize,
    idx_r: usize,
    heap: &mut [Option<Value>],
) -> bool {
    if t[arr_r] != TAG_HEAP || t[idx_r] != TAG_INT {
        return false;
    }
    let key = v[idx_r] as i64;
    match heap.get_mut(v[arr_r] as usize) {
        Some(Some(Value::Array(rc))) => {
            let array = Shared::make_mut(rc);
            if DUE && element_is_kept(array, key) {
                return false;
            }
            let _ = array.remove_int(key);
            true
        }
        Some(Some(Value::Reference(cell))) => {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                match &mut *guard {
                    Value::Array(rc) => {
                        let array = Shared::make_mut(rc);
                        if DUE && element_is_kept(array, key) {
                            return false;
                        }
                        let _ = array.remove_int(key);
                        true
                    }
                    _ => false,
                }
            } else {
                false
            }
        }
        _ => false,
    }
}

/// A call that the loop makes in the same way for every kind of callee. Its
/// arguments are still in the caller's registers.
#[derive(Clone, Copy)]
struct Call<'a> {
    callee: &'a FastFunction,
    arguments: &'a [u8],
    /// One bit per argument that leaves its register. A call with more than
    /// [`MAX_ARGUMENTS`] takes all of them or none, so that bit
    /// `index % MAX_ARGUMENTS` speaks for every argument.
    taken: u16,
    /// The register to empty when the callee owns its `$this`.
    receiver: u16,
    this_slot: u32,
    entered: Entered,
    dst: u8,
    /// How many registers above the arguments are filled already, and
    /// whether one of them is not a plain scalar.
    filled: u8,
    has_heap: bool,
}

/// The [`Call::receiver`] of a call whose `$this` is in no register: one that
/// no frame reaches.
const NO_RECEIVER: u16 = WINDOW as u16 - 1;

/// Every register, in order: the arguments of a call that has them side by
/// side are a part of it.
static REGISTERS: [u8; 256 + MAX_ARGUMENTS] = {
    let mut registers = [0; 256 + MAX_ARGUMENTS];
    let mut register = 0;
    while register < 256 {
        registers[register] = register as u8;
        register += 1;
    }
    registers
};

/// What a function without a frame of its own answers, with its arguments in
/// the window from `first` on.
#[inline(always)]
fn leaf_value(leaf: LeafBody, t: &Tags, v: &Bits, first: usize) -> Option<(u8, u64)> {
    let at = |parameter: u8| (first + parameter as usize) & (WINDOW - 1);
    let arithmetic = |kind: u8, a: i64, b: i64| {
        let value = match kind {
            0 => a.checked_add(b),
            1 => a.checked_sub(b),
            _ => a.checked_mul(b),
        };
        value.map(|value| (TAG_INT, value as u64))
    };
    match leaf {
        LeafBody::ReturnParam { param } => Some((t[at(param)], v[at(param)])),
        LeafBody::ReturnInt(value) => Some((TAG_INT, i64::from(value) as u64)),
        LeafBody::ReturnNull => Some((TAG_NULL, 0)),
        LeafBody::BinParamParam { kind, lhs, rhs } => {
            if t[at(lhs)] != TAG_INT || t[at(rhs)] != TAG_INT {
                return None;
            }
            arithmetic(kind, v[at(lhs)] as i64, v[at(rhs)] as i64)
        }
        LeafBody::BinParamImm { kind, lhs, imm } => {
            if t[at(lhs)] != TAG_INT {
                return None;
            }
            arithmetic(kind, v[at(lhs)] as i64, i64::from(imm))
        }
    }
}

/// The compiled form of `function`, the function of a frame in Tier 2.
#[inline(always)]
fn compiled(table: &[FastEntry], function: FunctionIndex) -> &FastFunction {
    match &table[function.index()] {
        FastEntry::Compiled(function) => function.as_ref(),
        _ => unreachable!("caller frame must be compiled"),
    }
}

/// Whether the declared return type of `callee` takes a value that is not
/// one of the scalars in `FastFunction::returns`.
#[inline(never)]
fn return_fits(
    code: &CodeTable,
    classes: &ClassTable,
    callee: &FastFunction,
    (tag, bit): (u8, u64),
    this_slot: u32,
    heap: &[Option<Value>],
) -> bool {
    let Some(mask) = callee.return_mask else {
        return true;
    };
    return_mask_fits(mask, tag, bit, heap, &code.cache(callee.index).constants)
        || oop::return_class_fits_fast(code, classes, callee.index, tag, bit, this_slot, heap)
}

/// The value of literal `constant` in the file of `function`, for a register
/// of a function in another file.
#[cold]
#[inline(never)]
fn foreign_literal(code: &CodeTable, function: FunctionIndex, constant: u64) -> Option<Value> {
    let constants = &code.cache(function).constants;
    constants.get(constant as usize).cloned()
}

/// The frame that a return leaves.
struct Returning {
    base: usize,
    registers: u8,
    has_heap: bool,
    /// The register that is returned.
    result: Option<u8>,
    this_slot: u32,
    entered: Entered,
}

impl Returning {
    /// Whether the register at `at` holds what is the caller's.
    fn borrows(&self, at: usize) -> bool {
        let parameter = at - self.base;
        parameter < 8 && self.entered.borrowed() >> parameter & 1 != 0
    }
}

/// Whether a return would run PHP code: the frame gives up its registers and
/// its `$this`, and the result replaces what the caller has there.
///
/// It takes copies, so that nothing in `run_fast` has to live in memory for
/// it.
#[inline(never)]
fn return_runs_code<const DUE: bool>(
    fast_stack: &FastStack<DUE>,
    (stack, registers): (&CallStack, &Registers),
    (entry_frame, entry_vm_base): (Frame, usize),
    frame: Returning,
) -> bool {
    let caller = fast_stack.frames.last();
    let result = frame
        .result
        .filter(|_| !frame.entered.is_constructor())
        .map(|register| frame.base + register as usize);
    let count = match frame.has_heap || caller.is_none() {
        true => frame.registers as usize,
        false => 0,
    };
    let mut held = SmallVec::<[&Value; 8]>::new();
    let in_register = |at: usize| match fast_stack.tags[at] == TAG_HEAP {
        true => fast_stack.heap.get(fast_stack.bits[at] as usize)?.as_ref(),
        false => None,
    };
    for at in frame.base..frame.base + count {
        if Some(at) != result
            && !frame.borrows(at)
            && let Some(value) = in_register(at)
            && value.is_owned()
        {
            held.push(value);
        }
    }
    let this = fast_stack
        .heap
        .get(frame.this_slot as usize)
        .and_then(Option::as_ref);
    if let Some(caller) = caller {
        held.extend(in_register(
            caller.base as usize + caller.return_dst as usize,
        ));
        if !frame.entered.is_constructor() && frame.entered.owns_this() {
            held.extend(this);
        }
    } else {
        let destination = stack
            .caller()
            .zip(entry_frame.destination())
            .map(|(caller, destination)| caller.base() + destination.index());
        held.extend(this);
        for at in (entry_frame.start()..entry_vm_base).chain(destination) {
            held.extend(registers.value_at(at));
        }
    }
    phera_value::releases_run_code(&held)
}

/// Whether giving up what these registers hold would run PHP code.
#[inline(never)]
fn registers_run_code(
    (t, v): (&Tags, &Bits),
    heap: &[Option<Value>],
    registers: std::ops::Range<usize>,
    dst: Option<usize>,
) -> bool {
    let mut held = SmallVec::<[&Value; 8]>::new();
    for register in registers.chain(dst) {
        if t[register] == TAG_HEAP
            && let Some(Some(value)) = heap.get(v[register] as usize)
        {
            held.push(value);
        }
    }
    phera_value::releases_run_code(&held)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn call_noop_slow<const DUE: bool>(
    t: &mut Tags,
    v: &mut Bits,
    dst: usize,
    args_base: usize,
    count: usize,
    by_copy: bool,
    local_count: u8,
    heap: &mut [Option<Value>],
    free_heap: &mut FreeSlots<DUE>,
) -> bool {
    for i in 0..count {
        let at = t[args_base + i];
        if at == TAG_UNINIT {
            return false;
        }
        if at == TAG_HEAP
            && heap
                .get(v[args_base + i] as usize)
                .and_then(Option::as_ref)
                .is_none_or(Value::is_reference)
        {
            return false;
        }
    }
    let given = args_base..args_base + if by_copy { 0 } else { count };
    if DUE && registers_run_code((t, v), heap, given, Some(dst)) {
        return false;
    }
    if t[dst] == TAG_HEAP && !release_dst_slot(v[dst] as u32, dst, local_count, heap, free_heap) {
        return false;
    }
    if !by_copy {
        for i in 0..count {
            if t[args_base + i] == TAG_HEAP
                && let Some(slot) = heap.get_mut(v[args_base + i] as usize)
            {
                *slot = None;
                free_heap.push(v[args_base + i] as u32);
            }
            t[args_base + i] = TAG_UNINIT;
        }
    }
    t[dst] = TAG_NULL;
    v[dst] = 0;
    true
}

/// Run the Tier-2 compact VM starting from `position` inside `entry_fast`.
/// Out-of-line `Op::Echo` helper so string output collection never adds register
/// pressure or I-cache bloat to `run_fast`'s hot dispatch loop.
#[inline(never)]
fn exec_fast_echo(
    scratch: &mut crate::fast_tier::stack::FastScratch,
    tag: u8,
    index: usize,
    unit_consts: &[Value],
    heap: &[Option<Value>],
) -> bool {
    if !scratch.echo_open {
        return false;
    }
    let bytes = match tag {
        TAG_CONST => unit_consts.get(index).and_then(Value::as_str_bytes),
        TAG_HEAP => heap
            .get(index)
            .and_then(Option::as_ref)
            .and_then(Value::as_str_bytes),
        _ => None,
    };
    let Some(bytes) = bytes else {
        return false;
    };
    scratch.echo.extend_from_slice(bytes);
    true
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_fast<'a, const DUE: bool>(
    code: &CodeTable,
    classes: &mut ClassTable,
    fast_table: &'a [FastEntry],
    stack: &mut CallStack,
    registers: &mut Registers,
    fast_stack: &mut FastStack<DUE>,
    position: Position,
    entry_fast: &'a FastFunction,
    entry_fast_ip: usize,
    stop: usize,
    frame_limit: usize,
    work_io: &mut usize,
    executed_io: &mut u64,
    values: oop::ClassValues<'a>,
) -> FastExit {
    let entry_frame = position.frame;
    let entry_vm_base = entry_frame.base();
    let entry_depth = stack.depth();
    let entry_can_fast_return = entry_depth > stop + 1
        && matches!(entry_frame.kind(), CallKind::Function | CallKind::Method)
        && entry_frame.destination().is_some()
        && !entry_frame.has_side_state()
        && !entry_frame.keeps_arguments()
        && code.facts(entry_frame.function).local().is_some()
        && !stack.has_calls_from(entry_frame.start());

    // Ultra-fast direct entry for pure-`i64` self-recursion (`fibo_r`, `Ack`)!
    if entry_fast_ip == 0
        && entry_can_fast_return
        && entry_frame.kind() == CallKind::Function
        && let Some(ref int_rec) = entry_fast.int_rec
        && let Some(exit) = run_int_rec_entry(
            int_rec,
            entry_frame.function,
            stack,
            registers,
            &mut fast_stack.rec_regs,
            &mut fast_stack.rec_frames,
            &mut fast_stack.scratch.rec_stack,
            entry_frame,
            frame_limit.saturating_sub(entry_depth),
            YIELD_AFTER_STEPS.saturating_sub(*work_io).max(1),
            work_io,
            executed_io,
        )
    {
        return exit;
    }

    // A frame of such a function waiting for one of its self-calls (after
    // a yield materialised the kernel's frames) goes back into the kernel.
    if entry_fast_ip != 0
        && let Some(ref int_rec) = entry_fast.int_rec
        && code.facts(entry_frame.function).local().is_some()
        && let Some(exit) = crate::fast_tier::int_rec::resume_int_rec(
            int_rec,
            stack,
            registers,
            &mut fast_stack.rec_regs,
            &mut fast_stack.rec_frames,
            &mut fast_stack.scratch.rec_stack,
            position.ip,
            stop,
            frame_limit,
            YIELD_AFTER_STEPS.saturating_sub(*work_io).max(1),
            work_io,
            executed_io,
        )
    {
        return exit;
    }

    fast_stack.reset();
    debug_assert_eq!(DUE, classes.ids().has_due());
    let mut cur_has_heap = fast_stack.load_entry_from_vm(registers, entry_vm_base, entry_fast);

    let mut cur_fn: &'a FastFunction = entry_fast;
    let mut cur_ops = &cur_fn.ops[..];
    // Everything else about the running function is read from `cur_fn` where
    // an op needs it, so that a call and a return change nothing but these.
    let mut oop_tables = oop::OopTables::new(code, cur_fn, values);
    let mut cur_tables = oop::OopTables::UNKNOWN;
    let mut cur_entered = Entered::FUNCTION;
    let mut cur_this_slot: u32 = if entry_frame.kind() == CallKind::Method {
        cur_entered = Entered::owning_this(CallKind::Method);
        match registers.slot_at(entry_vm_base - 1).as_deref() {
            Some(Some(Value::Object(this))) => {
                fast_stack.alloc_heap(Value::Object(Shared::clone(this)))
            }
            _ => u32::MAX,
        }
    } else {
        u32::MAX
    };

    let mut base: usize = 0;
    let mut ip: usize = entry_fast_ip;
    let mut work: usize = *work_io;
    let work_start: usize = work;
    let max_fast_frames = frame_limit.saturating_sub(entry_depth);
    let mut yield_now = false;
    let mut structural_deopt = false;
    // A callee (not the entry frame) reached an instruction Tier 2 does not
    // lower: it would leave Tier 2 at the same place on every call.
    let mut callee_unsupported = false;
    let mut compile_callee: Option<FunctionIndex> = None;

    // The OOP tables of the running function.
    macro_rules! cur_oop {
        () => {
            oop_tables.of(code, cur_fn, &mut cur_tables)
        };
    }

    // The running frame, for a call that makes it wait.
    macro_rules! running {
        () => {
            Running {
                function: cur_fn.index,
                base,
                this_slot: cur_this_slot,
                entered: cur_entered,
                has_heap: cur_has_heap,
            }
        };
    }

    // The function whose property sites the current op uses.
    macro_rules! prop_scope {
        ($tables:expr) => {
            oop::PropScope {
                code,
                classes: &*classes,
                function: cur_fn.index,
                oop: $tables,
            }
        };
    }

    'frame_loop: loop {
        // Continues in the callee frame that a call set up above this one: its
        // state, then one unit of work, and a yield once enough units are done.
        macro_rules! enter_frame {
            ($callee:expr, $has_heap:expr, $this_slot:expr, $entered:expr) => {{
                base += cur_fn.reg_count as usize;
                cur_fn = $callee;
                cur_tables = oop::OopTables::UNKNOWN;
                cur_ops = &cur_fn.ops[..];
                cur_has_heap = $has_heap;
                cur_this_slot = $this_slot;
                cur_entered = $entered;
                ip = 0;
                work += 1;
                if work >= YIELD_AFTER_STEPS * 4 {
                    work = 0;
                    yield_now = true;
                    break 'frame_loop;
                }
                continue 'frame_loop;
            }};
        }

        // The compiled callee of a call. The first call of a function Tier 2 has
        // not looked at leaves, to compile it.
        macro_rules! callee {
            ($function:expr) => {
                match fast_table.get($function.index()) {
                    Some(FastEntry::Compiled(callee)) => callee.as_ref(),
                    None | Some(FastEntry::Unchecked) => {
                        compile_callee = Some($function);
                        structural_deopt = true;
                        break 'frame_loop;
                    }
                    Some(FastEntry::Ineligible) => break 'frame_loop,
                }
            };
        }

        fast_stack.ensure_window(base);
        let mut t: &mut Tags = (&mut fast_stack.tags[base..base + WINDOW])
            .try_into()
            .expect("window of tags");
        let v: &mut Bits = (&mut fast_stack.bits[base..base + WINDOW])
            .try_into()
            .expect("window of bits");
        let heap = &mut fast_stack.heap;
        let free_heap = &mut fast_stack.free_heap;
        let scratch = &mut fast_stack.scratch;

        // The current frame's registers, for a helper that writes one.
        macro_rules! window {
            () => {
                oop::Window {
                    t: &mut *t,
                    v: &mut *v,
                    heap: &mut *heap,
                    free_heap: &mut *free_heap,
                    local_count: cur_fn.local_count,
                    has_heap: &mut cur_has_heap,
                }
            };
        }

        // Every op but a call goes on with the next one from inside this loop.
        // It ends with a call, which the code below it makes.
        let call = 'ops: loop {
            let Some(op) = cur_ops.get(ip) else {
                break 'frame_loop;
            };

            match op.op {
                // =============================================================
                // SPECIALIZED UNBOXED INNER SCALAR LOOP KERNEL!
                // =============================================================
                Op::EnterScalarLoop => {
                    let sl = &cur_fn.scalar_loops[op.imm as usize];
                    let budget = YIELD_AFTER_STEPS.saturating_sub(work).max(1);
                    if let Some(exit) = try_run_scalar_loop(sl, t, v, budget) {
                        match exit {
                            ScalarExit::Exit {
                                next_fast_ip,
                                spent,
                            } => {
                                work += spent;
                                ip = if next_fast_ip == usize::MAX {
                                    sl.fallthrough_fast_ip as usize
                                } else {
                                    next_fast_ip
                                };
                                continue;
                            }
                            ScalarExit::Yield => {
                                work = 0;
                                yield_now = true;
                                break 'frame_loop;
                            }
                            ScalarExit::Fallback {
                                fallback_fast_ip,
                                spent,
                            } => {
                                work += spent;
                                ip = fallback_fast_ip;
                                continue;
                            }
                        }
                    }
                    // Entry guard did not match (e.g. iter 0 has TAG_INT for a
                    // float reg): fall through into the tagged ops at `ip + 1`!
                    ip += 1;
                }
                Op::OfferLoop if op.a == OFFER_CALLS => {
                    if !passes_by(&cur_fn.loop_offers, *op, t, v) {
                        let frame = (cur_entered, &fast_stack.frames[..]);
                        work = offer_calls(cur_fn, op.imm, scratch, (t, v), work, frame);
                    }
                    ip += 1;
                }
                Op::OfferLoop => {
                    let Some(ran) = offer_scalar_loop(cur_fn, ip, scratch, (t, v), work) else {
                        work = 0;
                        yield_now = true;
                        break 'frame_loop;
                    };
                    (ip, work) = ran;
                }
                Op::EnterListLoop => {
                    let ll = &cur_fn.list_loops[op.imm as usize];
                    let budget = YIELD_AFTER_STEPS.saturating_sub(work).max(1);
                    if let Some(exit) = crate::fast_tier::list_loop::try_run_list_loop(
                        ll,
                        t,
                        v,
                        heap,
                        &mut scratch.list_buf_i64,
                        &mut scratch.list_buf_f64,
                        budget,
                    ) {
                        match exit {
                            crate::fast_tier::list_loop::ListExit::Exit {
                                next_fast_ip,
                                spent,
                            } => {
                                work += spent;
                                ip = next_fast_ip;
                                continue;
                            }
                            crate::fast_tier::list_loop::ListExit::Yield {
                                resume_fast_ip, ..
                            } => {
                                ip = resume_fast_ip;
                                work = 0;
                                yield_now = true;
                                break 'frame_loop;
                            }
                            crate::fast_tier::list_loop::ListExit::Fallback {
                                fallback_fast_ip,
                                spent,
                            } => {
                                work += spent;
                                ip = fallback_fast_ip;
                                continue;
                            }
                        }
                    }
                    ip += 1;
                }

                // =============================================================
                // FUSED ROTATED-LOOP LATCHES
                // =============================================================
                Op::IncLoopLtImm => {
                    let r = op.a as usize;
                    if t[r] == TAG_INT {
                        let next = (v[r] as i64).wrapping_add(1);
                        if next != i64::MIN {
                            v[r] = next as u64;
                            if next < i64::from(op.imm) {
                                ip = (op.b as usize) | ((op.c as usize) << 8);
                                work += 1;
                                if work >= YIELD_AFTER_STEPS {
                                    work = 0;
                                    yield_now = true;
                                    break 'frame_loop;
                                }
                                continue;
                            }
                            ip += 1;
                            continue;
                        }
                    }
                    break 'frame_loop;
                }
                Op::IncLoopLeImm => {
                    let r = op.a as usize;
                    if t[r] == TAG_INT {
                        let next = (v[r] as i64).wrapping_add(1);
                        if next != i64::MIN {
                            v[r] = next as u64;
                            if next <= i64::from(op.imm) {
                                ip = (op.b as usize) | ((op.c as usize) << 8);
                                work += 1;
                                if work >= YIELD_AFTER_STEPS {
                                    work = 0;
                                    yield_now = true;
                                    break 'frame_loop;
                                }
                                continue;
                            }
                            ip += 1;
                            continue;
                        }
                    }
                    break 'frame_loop;
                }
                Op::DecLoopGeImm => {
                    let r = op.a as usize;
                    if t[r] == TAG_INT {
                        let next = (v[r] as i64).wrapping_sub(1);
                        if next != i64::MAX {
                            v[r] = next as u64;
                            if next >= i64::from(op.imm) {
                                ip = (op.b as usize) | ((op.c as usize) << 8);
                                work += 1;
                                if work >= YIELD_AFTER_STEPS {
                                    work = 0;
                                    yield_now = true;
                                    break 'frame_loop;
                                }
                                continue;
                            }
                            ip += 1;
                            continue;
                        }
                    }
                    break 'frame_loop;
                }
                Op::DecLoopGtImm => {
                    let r = op.a as usize;
                    if t[r] == TAG_INT {
                        let next = (v[r] as i64).wrapping_sub(1);
                        if next != i64::MAX {
                            v[r] = next as u64;
                            if next > i64::from(op.imm) {
                                ip = (op.b as usize) | ((op.c as usize) << 8);
                                work += 1;
                                if work >= YIELD_AFTER_STEPS {
                                    work = 0;
                                    yield_now = true;
                                    break 'frame_loop;
                                }
                                continue;
                            }
                            ip += 1;
                            continue;
                        }
                    }
                    break 'frame_loop;
                }
                Op::IncLoopLtReg => {
                    let r = op.a as usize;
                    let lim = op.b as usize;
                    if t[r] == TAG_INT && t[lim] == TAG_INT {
                        let next = (v[r] as i64).wrapping_add(1);
                        if next != i64::MIN {
                            v[r] = next as u64;
                            if next < (v[lim] as i64) {
                                ip = op.imm as usize;
                                work += 1;
                                if work >= YIELD_AFTER_STEPS {
                                    work = 0;
                                    yield_now = true;
                                    break 'frame_loop;
                                }
                                continue;
                            }
                            ip += 1;
                            continue;
                        }
                    }
                    break 'frame_loop;
                }
                Op::IncLoopLeReg => {
                    let r = op.a as usize;
                    let lim = op.b as usize;
                    if t[r] == TAG_INT && t[lim] == TAG_INT {
                        let next = (v[r] as i64).wrapping_add(1);
                        if next != i64::MIN {
                            v[r] = next as u64;
                            if next <= (v[lim] as i64) {
                                ip = op.imm as usize;
                                work += 1;
                                if work >= YIELD_AFTER_STEPS {
                                    work = 0;
                                    yield_now = true;
                                    break 'frame_loop;
                                }
                                continue;
                            }
                            ip += 1;
                            continue;
                        }
                    }
                    break 'frame_loop;
                }
                Op::DecLoopGeReg => {
                    let r = op.a as usize;
                    let lim = op.b as usize;
                    if t[r] == TAG_INT && t[lim] == TAG_INT {
                        let next = (v[r] as i64).wrapping_sub(1);
                        if next != i64::MAX {
                            v[r] = next as u64;
                            if next >= (v[lim] as i64) {
                                ip = op.imm as usize;
                                work += 1;
                                if work >= YIELD_AFTER_STEPS {
                                    work = 0;
                                    yield_now = true;
                                    break 'frame_loop;
                                }
                                continue;
                            }
                            ip += 1;
                            continue;
                        }
                    }
                    break 'frame_loop;
                }
                Op::DecLoopGtReg => {
                    let r = op.a as usize;
                    let lim = op.b as usize;
                    if t[r] == TAG_INT && t[lim] == TAG_INT {
                        let next = (v[r] as i64).wrapping_sub(1);
                        if next != i64::MAX {
                            v[r] = next as u64;
                            if next > (v[lim] as i64) {
                                ip = op.imm as usize;
                                work += 1;
                                if work >= YIELD_AFTER_STEPS {
                                    work = 0;
                                    yield_now = true;
                                    break 'frame_loop;
                                }
                                continue;
                            }
                            ip += 1;
                            continue;
                        }
                    }
                    break 'frame_loop;
                }

                // =============================================================
                // FLOAT-FIRST ARITHMETIC
                // =============================================================
                Op::AddF64 => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (rt, rb) = (t[op.c as usize], v[op.c as usize]);
                    let (dt, db) = if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        (
                            TAG_FLOAT,
                            (f64::from_bits(lb) + f64::from_bits(rb)).to_bits(),
                        )
                    } else if let Some(pair) = num_binary_slow(NUM_ADD, lt, lb, rt, rb) {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::SubF64 => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (rt, rb) = (t[op.c as usize], v[op.c as usize]);
                    let (dt, db) = if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        (
                            TAG_FLOAT,
                            (f64::from_bits(lb) - f64::from_bits(rb)).to_bits(),
                        )
                    } else if let Some(pair) = num_binary_slow(NUM_SUB, lt, lb, rt, rb) {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::MulF64 => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (rt, rb) = (t[op.c as usize], v[op.c as usize]);
                    let (dt, db) = if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        (
                            TAG_FLOAT,
                            (f64::from_bits(lb) * f64::from_bits(rb)).to_bits(),
                        )
                    } else if let Some(pair) = num_binary_slow(NUM_MUL, lt, lb, rt, rb) {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::DivF64 => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (rt, rb) = (t[op.c as usize], v[op.c as usize]);
                    let (dt, db) = if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        let y = f64::from_bits(rb);
                        if y == 0.0 {
                            break 'frame_loop;
                        }
                        (TAG_FLOAT, (f64::from_bits(lb) / y).to_bits())
                    } else if let Some(pair) = num_binary_slow(NUM_DIV, lt, lb, rt, rb) {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::MulF64Imm => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (dt, db) = if lt == TAG_FLOAT {
                        (TAG_FLOAT, (f64::from_bits(lb) * (op.imm as f64)).to_bits())
                    } else if let Some(pair) =
                        num_binary_slow(NUM_MUL, lt, lb, TAG_INT, i64::from(op.imm) as u64)
                    {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::AddF64Imm => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (dt, db) = if lt == TAG_FLOAT {
                        (TAG_FLOAT, (f64::from_bits(lb) + (op.imm as f64)).to_bits())
                    } else if let Some(pair) =
                        num_binary_slow(NUM_ADD, lt, lb, TAG_INT, i64::from(op.imm) as u64)
                    {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::SubF64Imm => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (dt, db) = if lt == TAG_FLOAT {
                        (TAG_FLOAT, (f64::from_bits(lb) - (op.imm as f64)).to_bits())
                    } else if let Some(pair) =
                        num_binary_slow(NUM_SUB, lt, lb, TAG_INT, i64::from(op.imm) as u64)
                    {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }

                // =============================================================
                // INT-FIRST ARITHMETIC
                // =============================================================
                Op::AddNum => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (rt, rb) = (t[op.c as usize], v[op.c as usize]);
                    let (dt, db) = if lt == TAG_INT && rt == TAG_INT {
                        match (lb as i64).checked_add(rb as i64) {
                            Some(s) => (TAG_INT, s as u64),
                            None => (
                                TAG_FLOAT,
                                (((lb as i64) as f64) + ((rb as i64) as f64)).to_bits(),
                            ),
                        }
                    } else if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        (
                            TAG_FLOAT,
                            (f64::from_bits(lb) + f64::from_bits(rb)).to_bits(),
                        )
                    } else if let Some(pair) = num_binary_slow(NUM_ADD, lt, lb, rt, rb) {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::SubNum => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (rt, rb) = (t[op.c as usize], v[op.c as usize]);
                    let (dt, db) = if lt == TAG_INT && rt == TAG_INT {
                        match (lb as i64).checked_sub(rb as i64) {
                            Some(s) => (TAG_INT, s as u64),
                            None => (
                                TAG_FLOAT,
                                (((lb as i64) as f64) - ((rb as i64) as f64)).to_bits(),
                            ),
                        }
                    } else if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        (
                            TAG_FLOAT,
                            (f64::from_bits(lb) - f64::from_bits(rb)).to_bits(),
                        )
                    } else if let Some(pair) = num_binary_slow(NUM_SUB, lt, lb, rt, rb) {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::MulNum => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (rt, rb) = (t[op.c as usize], v[op.c as usize]);
                    let (dt, db) = if lt == TAG_INT && rt == TAG_INT {
                        match (lb as i64).checked_mul(rb as i64) {
                            Some(p) => (TAG_INT, p as u64),
                            None => (
                                TAG_FLOAT,
                                (((lb as i64) as f64) * ((rb as i64) as f64)).to_bits(),
                            ),
                        }
                    } else if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        (
                            TAG_FLOAT,
                            (f64::from_bits(lb) * f64::from_bits(rb)).to_bits(),
                        )
                    } else if let Some(pair) = num_binary_slow(NUM_MUL, lt, lb, rt, rb) {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::DivNum => {
                    let Some((dt, db)) = num_binary_slow(
                        NUM_DIV,
                        t[op.b as usize],
                        v[op.b as usize],
                        t[op.c as usize],
                        v[op.c as usize],
                    ) else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ModInt => {
                    if t[op.b as usize] != TAG_INT || t[op.c as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    let y = v[op.c as usize] as i64;
                    if y == 0 {
                        break 'frame_loop;
                    }
                    let res = (v[op.b as usize] as i64).wrapping_rem(y);
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::BitAnd => {
                    if t[op.b as usize] != TAG_INT || t[op.c as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    let res = v[op.b as usize] & v[op.c as usize];
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::BitOr => {
                    if t[op.b as usize] != TAG_INT || t[op.c as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    let res = v[op.b as usize] | v[op.c as usize];
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::BitXor => {
                    if t[op.b as usize] != TAG_INT || t[op.c as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    let res = v[op.b as usize] ^ v[op.c as usize];
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::Shl => {
                    if t[op.b as usize] != TAG_INT || t[op.c as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    let s = v[op.c as usize] as i64;
                    if s < 0 {
                        break 'frame_loop;
                    }
                    let res = if s >= 64 {
                        0
                    } else {
                        (v[op.b as usize] as i64).wrapping_shl(s as u32)
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::Shr => {
                    if t[op.b as usize] != TAG_INT || t[op.c as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    let s = v[op.c as usize] as i64;
                    if s < 0 {
                        break 'frame_loop;
                    }
                    let a = v[op.b as usize] as i64;
                    let res = if s >= 64 { a >> 63 } else { a >> (s as u32) };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }

                // =============================================================
                // IMMEDIATE ARITHMETIC
                // =============================================================
                Op::AddImm => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (dt, db) = if lt == TAG_INT {
                        match (lb as i64).checked_add(i64::from(op.imm)) {
                            Some(s) => (TAG_INT, s as u64),
                            None => (
                                TAG_FLOAT,
                                (((lb as i64) as f64) + (op.imm as f64)).to_bits(),
                            ),
                        }
                    } else if let Some(pair) =
                        num_binary_slow(NUM_ADD, lt, lb, TAG_INT, i64::from(op.imm) as u64)
                    {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::SubImm => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (dt, db) = if lt == TAG_INT {
                        match (lb as i64).checked_sub(i64::from(op.imm)) {
                            Some(s) => (TAG_INT, s as u64),
                            None => (
                                TAG_FLOAT,
                                (((lb as i64) as f64) - (op.imm as f64)).to_bits(),
                            ),
                        }
                    } else if let Some(pair) =
                        num_binary_slow(NUM_SUB, lt, lb, TAG_INT, i64::from(op.imm) as u64)
                    {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::MulImm => {
                    let (lt, lb) = (t[op.b as usize], v[op.b as usize]);
                    let (dt, db) = if lt == TAG_INT {
                        match (lb as i64).checked_mul(i64::from(op.imm)) {
                            Some(p) => (TAG_INT, p as u64),
                            None => (
                                TAG_FLOAT,
                                (((lb as i64) as f64) * (op.imm as f64)).to_bits(),
                            ),
                        }
                    } else if let Some(pair) =
                        num_binary_slow(NUM_MUL, lt, lb, TAG_INT, i64::from(op.imm) as u64)
                    {
                        pair
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ModImm => {
                    if t[op.b as usize] != TAG_INT || op.imm == 0 {
                        break 'frame_loop;
                    }
                    let res = (v[op.b as usize] as i64).wrapping_rem(i64::from(op.imm));
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::BitAndImm => {
                    if t[op.b as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    let res = (v[op.b as usize] as i64) & i64::from(op.imm);
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::BitOrImm => {
                    if t[op.b as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    let res = (v[op.b as usize] as i64) | i64::from(op.imm);
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::BitXorImm => {
                    if t[op.b as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    let res = (v[op.b as usize] as i64) ^ i64::from(op.imm);
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ShlImm => {
                    if t[op.b as usize] != TAG_INT || op.imm < 0 {
                        break 'frame_loop;
                    }
                    let res = if op.imm >= 64 {
                        0
                    } else {
                        (v[op.b as usize] as i64).wrapping_shl(op.imm as u32)
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ShrImm => {
                    if t[op.b as usize] != TAG_INT || op.imm < 0 {
                        break 'frame_loop;
                    }
                    let a = v[op.b as usize] as i64;
                    let res = if op.imm >= 64 {
                        a >> 63
                    } else {
                        a >> (op.imm as u32)
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }

                // =============================================================
                // COMPOUND LOCAL UPDATES
                // =============================================================
                Op::AddAssign => {
                    let loc = op.a as usize;
                    let src = op.b as usize;
                    let (lt, rt) = (t[loc], t[src]);
                    if lt == TAG_INT && rt == TAG_INT {
                        match (v[loc] as i64).checked_add(v[src] as i64) {
                            Some(s) => v[loc] = s as u64,
                            None => {
                                t[loc] = TAG_FLOAT;
                                v[loc] =
                                    (((v[loc] as i64) as f64) + ((v[src] as i64) as f64)).to_bits();
                            }
                        }
                    } else if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        v[loc] = (f64::from_bits(v[loc]) + f64::from_bits(v[src])).to_bits();
                    } else if let Some((dt, db)) = num_binary_slow(NUM_ADD, lt, v[loc], rt, v[src])
                    {
                        t[loc] = dt;
                        v[loc] = db;
                    } else {
                        break 'frame_loop;
                    }
                    if op.c != 0 && loc != src {
                        t[src] = TAG_UNINIT;
                    }
                    ip += 1;
                }
                Op::SubAssign => {
                    let loc = op.a as usize;
                    let src = op.b as usize;
                    let (lt, rt) = (t[loc], t[src]);
                    if lt == TAG_INT && rt == TAG_INT {
                        match (v[loc] as i64).checked_sub(v[src] as i64) {
                            Some(s) => v[loc] = s as u64,
                            None => {
                                t[loc] = TAG_FLOAT;
                                v[loc] =
                                    (((v[loc] as i64) as f64) - ((v[src] as i64) as f64)).to_bits();
                            }
                        }
                    } else if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        v[loc] = (f64::from_bits(v[loc]) - f64::from_bits(v[src])).to_bits();
                    } else if let Some((dt, db)) = num_binary_slow(NUM_SUB, lt, v[loc], rt, v[src])
                    {
                        t[loc] = dt;
                        v[loc] = db;
                    } else {
                        break 'frame_loop;
                    }
                    if op.c != 0 && loc != src {
                        t[src] = TAG_UNINIT;
                    }
                    ip += 1;
                }
                Op::MulAssign => {
                    let loc = op.a as usize;
                    let src = op.b as usize;
                    let (lt, rt) = (t[loc], t[src]);
                    if lt == TAG_INT && rt == TAG_INT {
                        match (v[loc] as i64).checked_mul(v[src] as i64) {
                            Some(p) => v[loc] = p as u64,
                            None => {
                                t[loc] = TAG_FLOAT;
                                v[loc] =
                                    (((v[loc] as i64) as f64) * ((v[src] as i64) as f64)).to_bits();
                            }
                        }
                    } else if lt == TAG_FLOAT && rt == TAG_FLOAT {
                        v[loc] = (f64::from_bits(v[loc]) * f64::from_bits(v[src])).to_bits();
                    } else if let Some((dt, db)) = num_binary_slow(NUM_MUL, lt, v[loc], rt, v[src])
                    {
                        t[loc] = dt;
                        v[loc] = db;
                    } else {
                        break 'frame_loop;
                    }
                    if op.c != 0 && loc != src {
                        t[src] = TAG_UNINIT;
                    }
                    ip += 1;
                }
                Op::MulAddAssign => {
                    let acc = op.a as usize;
                    let lhs = op.b as usize;
                    let rhs = op.c as usize;
                    if t[acc] == TAG_INT && t[lhs] == TAG_INT && t[rhs] == TAG_INT {
                        let Some(prod) = (v[lhs] as i64).checked_mul(v[rhs] as i64) else {
                            break 'frame_loop;
                        };
                        let Some(sum) = (v[acc] as i64).checked_add(prod) else {
                            break 'frame_loop;
                        };
                        v[acc] = sum as u64;
                        ip += 1;
                    } else if t[acc] == TAG_FLOAT && t[lhs] == TAG_FLOAT && t[rhs] == TAG_FLOAT {
                        let res = f64::from_bits(v[acc])
                            + f64::from_bits(v[lhs]) * f64::from_bits(v[rhs]);
                        v[acc] = res.to_bits();
                        ip += 1;
                    } else {
                        break 'frame_loop;
                    }
                }
                Op::StrAppend => {
                    if !str_append_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        &mut cur_has_heap,
                        heap,
                        free_heap,
                        cur_oop!().consts,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }

                // =============================================================
                // CONSTANTS, MOVES, CLEARS
                // =============================================================
                Op::LoadInt => {
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        i64::from(op.imm) as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::LoadF64 => {
                    let bits = cur_fn.f64_consts[op.imm as usize].to_bits();
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_FLOAT,
                        bits,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::LoadBool => {
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_BOOL,
                        u64::from(op.b),
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::LoadNull => {
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_NULL,
                        0,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::LoadConstRef => {
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_CONST,
                        op.imm as u32 as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::NewArray => {
                    if !new_array_helper(
                        t,
                        v,
                        op.a as usize,
                        op.imm,
                        cur_fn.local_count,
                        &mut cur_has_heap,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::Move | Op::Assign => {
                    let dst = op.a as usize;
                    let src = op.b as usize;
                    let st = t[src];
                    if st == TAG_UNINIT {
                        break 'frame_loop;
                    }
                    if st != TAG_HEAP {
                        if !write_scalar(t, v, dst, st, v[src], cur_fn.local_count, heap, free_heap)
                        {
                            break 'frame_loop;
                        }
                    } else if !move_heap_slow(
                        t,
                        v,
                        dst,
                        v[src],
                        cur_fn.local_count,
                        &mut cur_has_heap,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::AssignTake => {
                    let dst = op.a as usize;
                    let src = op.b as usize;
                    let st = t[src];
                    if st == TAG_UNINIT {
                        break 'frame_loop;
                    }
                    if st != TAG_HEAP {
                        if !write_scalar(t, v, dst, st, v[src], cur_fn.local_count, heap, free_heap)
                        {
                            break 'frame_loop;
                        }
                        if dst != src {
                            t[src] = TAG_UNINIT;
                        }
                    } else if !assign_take_heap_slow(
                        t,
                        v,
                        dst,
                        src,
                        cur_fn.local_count,
                        &mut cur_has_heap,
                        heap,
                        free_heap,
                        classes,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::Clear => {
                    let r = op.a as usize;
                    if t[r] == TAG_HEAP {
                        if free_heap.keeps_slot(heap, v[r]) {
                            break 'frame_loop;
                        }
                        let idx = v[r] as u32;
                        if let Some(slot) = heap.get_mut(idx as usize) {
                            if let Some(old) = slot.take() {
                                classes.recycle_object(old);
                            }
                            free_heap.push(idx);
                        }
                    }
                    t[r] = TAG_UNINIT;
                    ip += 1;
                }

                // =============================================================
                // FOREACH BY VALUE OVER AN ARRAY
                // =============================================================
                Op::IterStart => {
                    if !foreach::start(t, v, heap, free_heap, *op, code, cur_fn) {
                        break 'frame_loop;
                    }
                    cur_has_heap = true;
                    ip += 1;
                }
                Op::IterNext => {
                    let to = foreach::next::<DUE, false>(t, v, heap, free_heap, *op, ip);
                    if to == foreach::NOT_MADE {
                        break 'frame_loop;
                    }
                    ip = to;
                }
                Op::IterNextKeyed => {
                    let to = foreach::next::<DUE, true>(t, v, heap, free_heap, *op, ip);
                    if to == foreach::NOT_MADE {
                        break 'frame_loop;
                    }
                    ip = to;
                }
                Op::IterEnd => {
                    let to = foreach::finish(t, v, heap, free_heap, *op, ip);
                    if to == foreach::NOT_MADE {
                        break 'frame_loop;
                    }
                    ip = to;
                }

                // =============================================================
                // UNARY, CASTS, BUILTINS, INC/DEC
                // =============================================================
                Op::NegNum => {
                    let st = t[op.b as usize];
                    let sb = v[op.b as usize];
                    let (dt, db) = if st == TAG_FLOAT {
                        (TAG_FLOAT, (-f64::from_bits(sb)).to_bits())
                    } else if st == TAG_INT {
                        match (sb as i64).checked_neg() {
                            Some(n) => (TAG_INT, n as u64),
                            None => (TAG_FLOAT, (-((sb as i64) as f64)).to_bits()),
                        }
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        dt,
                        db,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::NotBool => {
                    let Some(truthy) = scalar_truthy(t[op.b as usize], v[op.b as usize]) else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_BOOL,
                        u64::from(!truthy),
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::BitNotInt => {
                    if t[op.b as usize] != TAG_INT {
                        break 'frame_loop;
                    }
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        !v[op.b as usize],
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::CastInt => {
                    let st = t[op.b as usize];
                    let sb = v[op.b as usize];
                    let res = match st {
                        TAG_INT => sb,
                        TAG_FLOAT => {
                            let f = f64::from_bits(sb);
                            if f.is_finite()
                                && (-9223372036854775808.0..9223372036854775808.0).contains(&f)
                            {
                                (f as i64) as u64
                            } else {
                                break 'frame_loop;
                            }
                        }
                        TAG_NULL => 0,
                        TAG_BOOL => u64::from(sb != 0),
                        _ => break 'frame_loop,
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        res,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::CastFloat => {
                    let st = t[op.b as usize];
                    let sb = v[op.b as usize];
                    let bits = match st {
                        TAG_FLOAT => sb,
                        TAG_INT => ((sb as i64) as f64).to_bits(),
                        TAG_NULL => 0.0f64.to_bits(),
                        TAG_BOOL => (if sb != 0 { 1.0f64 } else { 0.0f64 }).to_bits(),
                        _ => break 'frame_loop,
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_FLOAT,
                        bits,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::CastBool => {
                    let Some(truthy) = scalar_truthy(t[op.b as usize], v[op.b as usize]) else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_BOOL,
                        u64::from(truthy),
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::StrLen => {
                    let st = t[op.b as usize];
                    let len = if st == TAG_CONST {
                        match cur_oop!().consts.get(v[op.b as usize] as usize) {
                            Some(Value::InternedStr(s)) => s.len(),
                            Some(Value::String(s)) => s.len(),
                            _ => break 'frame_loop,
                        }
                    } else if st == TAG_HEAP {
                        match heap.get(v[op.b as usize] as usize) {
                            Some(Some(Value::String(s))) => s.len(),
                            Some(Some(Value::InternedStr(s))) => s.len(),
                            _ => break 'frame_loop,
                        }
                    } else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        len as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                // A string goes to the collected output. Anything else, or
                // output the VM did not open, runs in the VM, as a
                // structural deopt: it says nothing about the code's types.
                Op::Echo => {
                    if !exec_fast_echo(
                        scratch,
                        t[op.a as usize],
                        v[op.a as usize] as usize,
                        cur_oop!().consts,
                        heap,
                    ) {
                        structural_deopt = true;
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::IncLocalFast => {
                    let loc = op.a as usize;
                    if t[loc] == TAG_INT {
                        let next = (v[loc] as i64).wrapping_add(1);
                        if next != i64::MIN {
                            v[loc] = next as u64;
                            ip += 1;
                            continue;
                        }
                        t[loc] = TAG_FLOAT;
                        v[loc] = ((i64::MAX as f64) + 1.0).to_bits();
                        ip += 1;
                    } else if t[loc] == TAG_FLOAT {
                        v[loc] = (f64::from_bits(v[loc]) + 1.0).to_bits();
                        ip += 1;
                    } else {
                        break 'frame_loop;
                    }
                }
                Op::DecLocalFast => {
                    let loc = op.a as usize;
                    if t[loc] == TAG_INT {
                        let next = (v[loc] as i64).wrapping_sub(1);
                        if next != i64::MAX {
                            v[loc] = next as u64;
                            ip += 1;
                            continue;
                        }
                        t[loc] = TAG_FLOAT;
                        v[loc] = ((i64::MIN as f64) - 1.0).to_bits();
                        ip += 1;
                    } else if t[loc] == TAG_FLOAT {
                        v[loc] = (f64::from_bits(v[loc]) - 1.0).to_bits();
                        ip += 1;
                    } else {
                        break 'frame_loop;
                    }
                }
                Op::IncDecLocal => {
                    let dst = op.a as usize;
                    let loc = op.b as usize;
                    let mode = op.c; // 0=PreInc, 1=PostInc, 2=PreDec, 3=PostDec
                    let old_t = t[loc];
                    let old_b = v[loc];
                    let (new_t, new_b) = if old_t == TAG_INT {
                        let cur = old_b as i64;
                        if mode < 2 {
                            match cur.checked_add(1) {
                                Some(n) => (TAG_INT, n as u64),
                                None => (TAG_FLOAT, ((cur as f64) + 1.0).to_bits()),
                            }
                        } else {
                            match cur.checked_sub(1) {
                                Some(n) => (TAG_INT, n as u64),
                                None => (TAG_FLOAT, ((cur as f64) - 1.0).to_bits()),
                            }
                        }
                    } else if old_t == TAG_FLOAT {
                        let d = if mode < 2 { 1.0 } else { -1.0 };
                        (TAG_FLOAT, (f64::from_bits(old_b) + d).to_bits())
                    } else {
                        break 'frame_loop;
                    };
                    let (rt, rb) = if (mode & 1) == 0 {
                        (new_t, new_b)
                    } else {
                        (old_t, old_b)
                    };
                    if !write_scalar(t, v, dst, rt, rb, cur_fn.local_count, heap, free_heap) {
                        break 'frame_loop;
                    }
                    t[loc] = new_t;
                    v[loc] = new_b;
                    ip += 1;
                }

                // =============================================================
                // COMPARISONS & BRANCHES
                // =============================================================
                Op::CmpNum => {
                    let Some(res) = compare_nums(
                        op.imm as u8,
                        t[op.b as usize],
                        v[op.b as usize],
                        t[op.c as usize],
                        v[op.c as usize],
                    ) else {
                        break 'frame_loop;
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_BOOL,
                        u64::from(res),
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::Jump => {
                    let target = op.imm as usize;
                    if target <= ip {
                        work += 1;
                        if work >= YIELD_AFTER_STEPS {
                            work = 0;
                            ip = target;
                            yield_now = true;
                            break 'frame_loop;
                        }
                    }
                    ip = target;
                }
                Op::JumpIf | Op::JumpIfNot => {
                    let Some(truthy) = scalar_truthy(t[op.a as usize], v[op.a as usize]) else {
                        break 'frame_loop;
                    };
                    let take = if op.op == Op::JumpIf { truthy } else { !truthy };
                    if take {
                        let target = op.imm as usize;
                        if target <= ip {
                            work += 1;
                            if work >= YIELD_AFTER_STEPS {
                                work = 0;
                                ip = target;
                                yield_now = true;
                                break 'frame_loop;
                            }
                        }
                        ip = target;
                    } else {
                        ip += 1;
                    }
                }
                Op::JumpIfNull | Op::JumpIfNotNull => {
                    let is_null = match t[op.a as usize] {
                        tag if tag == op.c => true,
                        TAG_UNINIT if op.b != 0 => true,
                        TAG_UNINIT => break 'frame_loop,
                        TAG_HEAP => match heap.get(v[op.a as usize] as usize) {
                            Some(Some(val)) if !val.is_reference() => {
                                matches!(val, Value::Null)
                            }
                            _ => break 'frame_loop,
                        },
                        _ => false,
                    };
                    let take = if op.op == Op::JumpIfNull {
                        is_null
                    } else {
                        !is_null
                    };
                    if take {
                        let target = op.imm as usize;
                        if target <= ip {
                            work += 1;
                            if work >= YIELD_AFTER_STEPS {
                                work = 0;
                                ip = target;
                                yield_now = true;
                                break 'frame_loop;
                            }
                        }
                        ip = target;
                    } else {
                        ip += 1;
                    }
                }
                Op::BranchCmp => {
                    let cmp = op.a & 0x0f;
                    let when = (op.a & 0x10) != 0;
                    let Some(res) = compare_nums(
                        cmp,
                        t[op.b as usize],
                        v[op.b as usize],
                        t[op.c as usize],
                        v[op.c as usize],
                    ) else {
                        break 'frame_loop;
                    };
                    if res == when {
                        let target = op.imm as usize;
                        if target <= ip {
                            work += 1;
                            if work >= YIELD_AFTER_STEPS {
                                work = 0;
                                ip = target;
                                yield_now = true;
                                break 'frame_loop;
                            }
                        }
                        ip = target;
                    } else {
                        ip += 1;
                    }
                }
                Op::BranchLtImm
                | Op::BranchLeImm
                | Op::BranchGtImm
                | Op::BranchGeImm
                | Op::BranchEqImm
                | Op::BranchNeImm
                | Op::BranchIdentImm
                | Op::BranchNotIdentImm => {
                    let lt = t[op.a as usize];
                    let imm = i64::from(op.imm);
                    let res = if lt == TAG_INT {
                        let a = v[op.a as usize] as i64;
                        match op.op {
                            Op::BranchLtImm => a < imm,
                            Op::BranchLeImm => a <= imm,
                            Op::BranchGtImm => a > imm,
                            Op::BranchGeImm => a >= imm,
                            Op::BranchEqImm | Op::BranchIdentImm => a == imm,
                            Op::BranchNeImm | Op::BranchNotIdentImm => a != imm,
                            _ => unreachable!(),
                        }
                    } else if lt == TAG_FLOAT {
                        let a = f64::from_bits(v[op.a as usize]);
                        let b = imm as f64;
                        match op.op {
                            Op::BranchLtImm => a < b,
                            Op::BranchLeImm => a <= b,
                            Op::BranchGtImm => a > b,
                            Op::BranchGeImm => a >= b,
                            Op::BranchEqImm => a == b,
                            Op::BranchNeImm => a != b,
                            Op::BranchIdentImm => false,
                            Op::BranchNotIdentImm => true,
                            _ => unreachable!(),
                        }
                    } else if matches!(op.op, Op::BranchIdentImm | Op::BranchNotIdentImm)
                        && lt != TAG_UNINIT
                        && lt != TAG_HEAP
                    {
                        matches!(op.op, Op::BranchNotIdentImm)
                    } else {
                        break 'frame_loop;
                    };
                    let when = (op.c & 0x80) != 0;
                    if res == when {
                        let target = (op.b as usize) | (((op.c & 0x7f) as usize) << 8);
                        if target <= ip {
                            work += 1;
                            if work >= YIELD_AFTER_STEPS {
                                work = 0;
                                ip = target;
                                yield_now = true;
                                break 'frame_loop;
                            }
                        }
                        ip = target;
                    } else {
                        ip += 1;
                    }
                }

                // =============================================================
                // IN-LOOP ARRAY OPS (DIRECT LIST SLICE + HOISTED INNER LOOPS!)
                // =============================================================
                Op::ArrGetInt => {
                    if !arr_get_int_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        op.imm != 0,
                        cur_fn.local_count,
                        &mut cur_has_heap,
                        heap,
                        free_heap,
                        cur_oop!().consts,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::Arr2DGetInt => {
                    if !arr_2d_get_int_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        (op.imm & 0xff) as usize,
                        (op.imm >> 8) != 0,
                        cur_fn.local_count,
                        &mut cur_has_heap,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ArrSetInt => {
                    if !arr_set_int_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        &mut cur_has_heap,
                        heap,
                        free_heap,
                        cur_oop!().consts,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::Arr2DSetInt => {
                    if !arr_2d_set_int_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        op.imm as usize,
                        &mut cur_has_heap,
                        heap,
                        free_heap,
                        cur_oop!().consts,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ArrAddAssignInt => {
                    if !arr_add_assign_int_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ArrAddFromArr => {
                    if !arr_add_from_arr_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ArrAddFromArrLoop => {
                    let budget = YIELD_AFTER_STEPS.saturating_sub(work).max(1);
                    match arr_add_from_arr_loop_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        i64::from(op.imm),
                        heap,
                        budget,
                    ) {
                        ArrayLoopExit::Done(spent) => {
                            work += spent;
                            ip += 1;
                        }
                        ArrayLoopExit::Yield => {
                            work = 0;
                            yield_now = true;
                            break 'frame_loop;
                        }
                        ArrayLoopExit::Bail(spent) => {
                            work += spent;
                            break 'frame_loop;
                        }
                    }
                }
                Op::Arr2DMulAddLoop => {
                    let budget = YIELD_AFTER_STEPS.saturating_sub(work).max(1);
                    match arr_2d_mul_add_loop_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        op.imm,
                        heap,
                        budget,
                    ) {
                        ArrayLoopExit::Done(spent) => {
                            work += spent;
                            ip += 1;
                        }
                        ArrayLoopExit::Yield => {
                            work = 0;
                            yield_now = true;
                            break 'frame_loop;
                        }
                        ArrayLoopExit::Bail(spent) => {
                            work += spent;
                            break 'frame_loop;
                        }
                    }
                }
                Op::ArrUnsetStepLoop => {
                    let budget = YIELD_AFTER_STEPS.saturating_sub(work).max(1);
                    match arr_unset_step_loop_helper::<DUE>(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        i64::from(op.imm),
                        heap,
                        budget,
                    ) {
                        ArrayLoopExit::Done(spent) => {
                            work += spent;
                            ip += 1;
                        }
                        ArrayLoopExit::Yield => {
                            work = 0;
                            yield_now = true;
                            break 'frame_loop;
                        }
                        ArrayLoopExit::Bail(spent) => {
                            work += spent;
                            break 'frame_loop;
                        }
                    }
                }
                Op::ArrSetRegStepLoop => {
                    let budget = YIELD_AFTER_STEPS.saturating_sub(work).max(1);
                    match arr_set_reg_step_loop_helper::<DUE>(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        op.imm,
                        heap,
                        cur_oop!().consts,
                        budget,
                    ) {
                        ArrayLoopExit::Done(spent) => {
                            work += spent;
                            ip += 1;
                        }
                        ArrayLoopExit::Yield => {
                            work = 0;
                            yield_now = true;
                            break 'frame_loop;
                        }
                        ArrayLoopExit::Bail(spent) => {
                            work += spent;
                            break 'frame_loop;
                        }
                    }
                }
                Op::ArrPush => {
                    if !arr_push_helper(t, v, op.a as usize, op.b as usize, heap, cur_oop!().consts)
                    {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ArrPushFromArr => {
                    if !arr_push_from_arr_helper(
                        t,
                        v,
                        op.a as usize,
                        op.b as usize,
                        op.c as usize,
                        heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ArrUnsetInt => {
                    if !arr_unset_int_helper::<DUE>(t, v, op.a as usize, op.b as usize, heap) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }

                // =============================================================
                // SPECIALIZED CALLS & RETURNS
                // =============================================================
                Op::CallNoop => {
                    let dst = op.a as usize;
                    let args_base = op.b as usize;
                    let by_copy = (op.c & 0x80) != 0;
                    let count = (op.c & 0x7f) as usize;
                    if count == 1
                        && t[args_base] != TAG_UNINIT
                        && t[args_base] != TAG_HEAP
                        && t[dst] != TAG_HEAP
                    {
                        if !by_copy {
                            t[args_base] = TAG_UNINIT;
                        }
                        t[dst] = TAG_NULL;
                        v[dst] = 0;
                    } else if count == 0 && t[dst] != TAG_HEAP {
                        t[dst] = TAG_NULL;
                        v[dst] = 0;
                    } else if !call_noop_slow(
                        t,
                        v,
                        dst,
                        args_base,
                        count,
                        by_copy,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::CallSelf1 => {
                    let arg_r = op.b as usize;
                    let by_copy = op.c != 0;
                    let at = t[arg_r];
                    if at == TAG_INT
                        && t[op.a as usize] != TAG_HEAP
                        && let Some(int_rec) = cur_fn.int_rec.as_ref().filter(|rec| rec.is_unary())
                        && let Some((ret, spent)) = crate::fast_tier::int_rec::try_eval_int_rec_1(
                            int_rec,
                            v[arg_r] as i64,
                            max_fast_frames.saturating_sub(fast_stack.frames.len()),
                            YIELD_AFTER_STEPS.saturating_sub(work).max(1),
                        )
                    {
                        if !by_copy {
                            t[arg_r] = TAG_UNINIT;
                        }
                        t[op.a as usize] = TAG_INT;
                        v[op.a as usize] = ret as u64;
                        work += spent;
                        ip += 1;
                        continue;
                    }
                    break 'ops Call {
                        callee: cur_fn,
                        arguments: &REGISTERS[arg_r..arg_r + 1],
                        taken: u16::from(!by_copy),
                        receiver: 0,
                        this_slot: u32::MAX,
                        entered: Entered::FUNCTION,
                        dst: op.a,
                        filled: 0,
                        has_heap: false,
                    };
                }
                Op::CallSelf2 => {
                    let a0 = op.b as usize;
                    let a1 = op.c as usize;
                    let (t0, t1) = (t[a0], t[a1]);
                    if t0 == TAG_INT
                        && t1 == TAG_INT
                        && t[op.a as usize] != TAG_HEAP
                        && let Some(int_rec) = cur_fn.int_rec.as_ref().filter(|rec| rec.is_nested())
                        && let Some((ret, spent)) = crate::fast_tier::int_rec::try_eval_int_rec_2(
                            int_rec,
                            &mut scratch.rec_stack,
                            v[a0] as i64,
                            v[a1] as i64,
                            max_fast_frames.saturating_sub(fast_stack.frames.len()),
                            YIELD_AFTER_STEPS.saturating_sub(work).max(1),
                        )
                    {
                        t[a0] = TAG_UNINIT;
                        t[a1] = TAG_UNINIT;
                        t[op.a as usize] = TAG_INT;
                        v[op.a as usize] = ret as u64;
                        work += spent;
                        ip += 1;
                        continue;
                    }
                    break 'ops Call {
                        callee: cur_fn,
                        arguments: &REGISTERS[a0..a0 + 2],
                        taken: 0b11,
                        receiver: 0,
                        this_slot: u32::MAX,
                        entered: Entered::FUNCTION,
                        dst: op.a,
                        filled: 0,
                        has_heap: false,
                    };
                }
                Op::CallFast => {
                    let function = FunctionIndex(op.imm as u32);
                    let first = op.b as usize;
                    let count = (op.c & !(CALL_COPIES | CALL_ASSIGNS)) as usize;
                    break 'ops Call {
                        callee: callee!(function),
                        arguments: &REGISTERS[first..first + count],
                        taken: if op.c & CALL_COPIES == 0 { u16::MAX } else { 0 },
                        receiver: 0,
                        this_slot: u32::MAX,
                        entered: Entered::FUNCTION,
                        dst: op.a,
                        filled: 0,
                        has_heap: false,
                    };
                }
                Op::RetIntImm | Op::ReturnReg | Op::ReturnNull => {
                    let (ret_t, ret_b) = match op.op {
                        Op::RetIntImm => (TAG_INT, i64::from(op.imm) as u64),
                        Op::ReturnNull => (TAG_NULL, 0),
                        Op::ReturnReg => {
                            let rt = t[op.a as usize];
                            if rt == TAG_UNINIT {
                                break 'frame_loop;
                            }
                            let rb = v[op.a as usize];
                            if rt == TAG_HEAP {
                                let is_ref = heap
                                    .get(rb as usize)
                                    .and_then(Option::as_ref)
                                    .is_none_or(Value::is_reference);
                                if is_ref {
                                    break 'frame_loop;
                                }
                            }
                            (rt, rb)
                        }
                        _ => unreachable!(),
                    };

                    if cur_fn.returns >> ret_t & 1 == 0
                        && !cur_entered.is_constructor()
                        && !return_fits(code, classes, cur_fn, (ret_t, ret_b), cur_this_slot, heap)
                    {
                        break 'frame_loop;
                    }

                    if DUE {
                        // Most returns give up nothing: the frame has no
                        // value in the heap, `$this` is the caller's, and a
                        // scalar is what the result replaces.
                        let releases = cur_has_heap
                            || cur_entered.holds_any()
                            || fast_stack.frames.last().is_none_or(|caller| {
                                let dst = caller.base as usize + caller.return_dst as usize;
                                fast_stack.tags[dst] == TAG_HEAP
                            });
                        if releases
                            && return_runs_code(
                                fast_stack,
                                (stack, registers),
                                (entry_frame, entry_vm_base),
                                Returning {
                                    base,
                                    registers: cur_fn.reg_count,
                                    has_heap: cur_has_heap,
                                    result: (op.op == Op::ReturnReg).then_some(op.a),
                                    this_slot: cur_this_slot,
                                    entered: cur_entered,
                                },
                            )
                        {
                            break 'frame_loop;
                        }
                        t = (&mut fast_stack.tags[base..base + WINDOW])
                            .try_into()
                            .expect("window of tags");
                    }

                    if let Some(caller) = fast_stack.frames.pop() {
                        let (mut result_t, mut result_b) = (ret_t, ret_b);
                        if cur_has_heap || cur_entered.holds_any() {
                            if cur_entered.is_constructor() {
                                (result_t, result_b) = (TAG_HEAP, u64::from(cur_this_slot));
                            } else {
                                if cur_entered.borrowed() != 0 {
                                    let result = (ret_t == TAG_HEAP).then_some(op.a);
                                    let frame = (base, cur_entered);
                                    result_b = fast_stack.give_back(frame, result, ret_b);
                                }
                                if ret_t == TAG_HEAP {
                                    fast_stack.tags[base + op.a as usize] = TAG_UNINIT;
                                }
                                if cur_entered.owns_this() {
                                    fast_stack.free_heap_slot_recycling(cur_this_slot, classes);
                                }
                            }
                            if cur_has_heap {
                                fast_stack.release_frame_heap_recycling(
                                    base,
                                    cur_fn.reg_count as usize,
                                    classes,
                                );
                            }
                            if cur_entered.keeps_closure() {
                                fast_stack.closures.pop();
                            }
                        }
                        debug_assert!(
                            !fast_stack.tags[base..base + cur_fn.reg_count as usize]
                                .contains(&TAG_HEAP),
                            "a frame that returned holds no heap value"
                        );
                        base = caller.base as usize;
                        ip = caller.return_fast_ip as usize;
                        cur_this_slot = caller.this_slot;
                        (cur_entered, cur_has_heap) = caller.entered.resumed();
                        let returned = cur_fn;
                        cur_fn = compiled(fast_table, caller.function);
                        cur_tables = oop::OopTables::UNKNOWN;
                        cur_ops = &cur_fn.ops[..];
                        if result_t == TAG_CONST
                            && cur_fn.unit != returned.unit
                            && let Some(value) = foreign_literal(code, returned.index, result_b)
                        {
                            result_t = TAG_HEAP;
                            result_b = u64::from(fast_stack.alloc_heap(value));
                        }
                        cur_has_heap |= result_t == TAG_HEAP;
                        let dst = base + caller.return_dst as usize;
                        if fast_stack.tags[dst] == TAG_HEAP {
                            let old = fast_stack.bits[dst] as u32;
                            fast_stack.free_heap_slot_recycling(old, classes);
                        }
                        fast_stack.tags[dst] = result_t;
                        fast_stack.bits[dst] = result_b;
                        continue 'frame_loop;
                    }

                    // Returning from the entry frame F0!
                    if !entry_can_fast_return {
                        structural_deopt = true;
                        break 'frame_loop;
                    }
                    let Some(caller_vm) = stack.caller().copied() else {
                        structural_deopt = true;
                        break 'frame_loop;
                    };
                    let Some(destination) = entry_frame.destination() else {
                        structural_deopt = true;
                        break 'frame_loop;
                    };
                    if ret_t == TAG_HEAP && op.op == Op::ReturnReg {
                        t[op.a as usize] = TAG_UNINIT;
                    }
                    let Some(ret_value) = fast_stack.take_value(ret_t, ret_b, cur_oop!().consts)
                    else {
                        break 'frame_loop;
                    };
                    classes.flush_recycled();
                    fast_stack.reset();
                    stack.pop_for_return();
                    registers.truncate(entry_frame.start());
                    registers.put(caller_vm.base() + destination.index(), ret_value);
                    *work_io = work;
                    *executed_io += (work.saturating_sub(work_start) as u64).max(1);
                    return FastExit::Returned(Position {
                        frame: caller_vm,
                        ip: caller_vm.ip(),
                    });
                }

                // =============================================================
                // IN-LOOP OOP: PROPERTIES, METHODS, STATIC CALLS, AND `new`
                // =============================================================
                Op::FetchProp => {
                    let tables = cur_oop!();
                    let is_this = (op.c & 1) != 0;
                    let obj_heap_idx = if is_this {
                        if cur_this_slot == u32::MAX {
                            break 'frame_loop;
                        }
                        cur_this_slot as usize
                    } else {
                        let obj_r = op.b as usize;
                        if t[obj_r] != TAG_HEAP {
                            break 'frame_loop;
                        }
                        v[obj_r] as usize
                    };
                    let (rt, rb, cached) = {
                        let Some(Some(Value::Object(object))) = heap.get(obj_heap_idx) else {
                            break 'frame_loop;
                        };
                        if classes.has_lazy_objects && object.lazy().is_some() {
                            break 'frame_loop;
                        }
                        let Some(site_cell) = tables.prop_sites.get(op.imm as usize) else {
                            break 'frame_loop;
                        };
                        let expected = tables.scope_bits | PropSite::PROP_READABLE;
                        let cached = site_cell.get();
                        if cached.class != SiteRecord::address(&object.class)
                            || (cached.scope_flags
                                & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE))
                                != expected
                        {
                            if !oop::fetch_prop_past_site(
                                prop_scope!(tables),
                                &mut window!(),
                                obj_heap_idx,
                                *op,
                            ) {
                                break 'frame_loop;
                            }
                            ip += 1;
                            continue;
                        }
                        let (rt, rb) = object.read_slot_copy_fast(cached.slot as usize);
                        (rt, rb, cached)
                    };
                    let dst = op.a as usize;
                    if rt != 0 {
                        if !write_scalar(t, v, dst, rt, rb, cur_fn.local_count, heap, free_heap) {
                            break 'frame_loop;
                        }
                    } else if !oop::fetch_prop_other_fast(
                        &mut window!(),
                        obj_heap_idx,
                        cached,
                        (op.c & 2) != 0,
                        dst,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::PropAddAssign => {
                    let tables = cur_oop!();
                    let loc = op.a as usize;
                    let obj_heap_idx = if op.c != 0 {
                        if cur_this_slot == u32::MAX {
                            break 'frame_loop;
                        }
                        cur_this_slot as usize
                    } else {
                        let obj_r = op.b as usize;
                        if t[obj_r] != TAG_HEAP {
                            break 'frame_loop;
                        }
                        v[obj_r] as usize
                    };
                    let path_idx = op.imm as usize;
                    if t[loc] == TAG_INT
                        && let Some(Some(Value::Object(object))) = heap.get(obj_heap_idx)
                        && (!classes.has_lazy_objects || object.lazy().is_none())
                        && let Some(site_cell) = tables.prop_sites.get(path_idx)
                    {
                        let cached = site_cell.get();
                        if cached.class == SiteRecord::address(&object.class)
                            && (cached.scope_flags
                                & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE))
                                == (tables.scope_bits | PropSite::PROP_READABLE)
                            && let Some(rhs) = object.read_slot_int_fast(cached.slot as usize)
                            && let Some(sum) = (v[loc] as i64).checked_add(rhs)
                        {
                            v[loc] = sum as u64;
                            ip += 1;
                            continue;
                        }
                    }
                    if !oop::prop_add_assign_slow(
                        prop_scope!(tables),
                        (obj_heap_idx, path_idx),
                        loc,
                        t,
                        v,
                        heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::AssignProp => {
                    let tables = cur_oop!();
                    let src = op.b as usize;
                    let st = t[src];
                    if st == TAG_UNINIT {
                        break 'frame_loop;
                    }
                    let obj_heap_idx = if op.c != 0 {
                        if cur_this_slot == u32::MAX {
                            break 'frame_loop;
                        }
                        cur_this_slot as usize
                    } else {
                        let obj_r = op.a as usize;
                        if t[obj_r] != TAG_HEAP {
                            break 'frame_loop;
                        }
                        v[obj_r] as usize
                    };
                    let Some(Some(Value::Object(object))) = heap.get(obj_heap_idx) else {
                        break 'frame_loop;
                    };
                    if classes.has_lazy_objects && object.lazy().is_some() {
                        break 'frame_loop;
                    }
                    let path_idx = op.imm as usize;
                    let Some(site_cell) = tables.prop_sites.get(path_idx) else {
                        break 'frame_loop;
                    };
                    let expected = tables.scope_bits | PropSite::PROP_WRITABLE;
                    let cached = site_cell.get();
                    if cached.class != SiteRecord::address(&object.class)
                        || (cached.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE))
                            != expected
                    {
                        let Some(assigned) = oop::assign_prop_past_site::<DUE>(
                            prop_scope!(tables),
                            object,
                            path_idx,
                            (st, v[src]),
                            heap,
                        ) else {
                            break 'frame_loop;
                        };
                        // As below: the operand is also the result.
                        if src >= cur_fn.local_count as usize {
                            (t[src], v[src]) = assigned;
                        }
                        ip += 1;
                        continue;
                    }
                    let fill_missing = (cached.scope_flags & PropSite::PROP_FILLS_MISSING) != 0;
                    let ok = if st == TAG_INT {
                        let iv = v[src] as i64;
                        let allows_int = (cached.scope_flags
                            & (PropSite::PROP_UNTYPED | PropSite::PROP_ALLOWS_INT))
                            != 0;
                        let wrote_scalar = if allows_int {
                            object.write_slot_int_fast(cached.slot as usize, iv, fill_missing)
                        } else {
                            cached.type_mask.intersects(TypeMask::FLOAT)
                                && object.write_slot_float_fast(
                                    cached.slot as usize,
                                    iv as f64,
                                    fill_missing,
                                )
                        };
                        let wrote = wrote_scalar
                            || oop::assign_prop_other_fast::<DUE>(
                                classes,
                                object,
                                cached,
                                st,
                                v[src],
                                heap,
                                tables.consts,
                            );
                        // The operand is also the result of the assignment:
                        // the float that a `float` property made of it.
                        if !allows_int && wrote && src >= cur_fn.local_count as usize {
                            t[src] = TAG_FLOAT;
                            v[src] = (iv as f64).to_bits();
                        }
                        wrote
                    } else if st == TAG_FLOAT {
                        if ((cached.scope_flags & PropSite::PROP_UNTYPED) != 0
                            || cached.type_mask.intersects(TypeMask::FLOAT))
                            && object.write_slot_float_fast(
                                cached.slot as usize,
                                f64::from_bits(v[src]),
                                fill_missing,
                            )
                        {
                            true
                        } else {
                            oop::assign_prop_other_fast::<DUE>(
                                classes,
                                object,
                                cached,
                                st,
                                v[src],
                                heap,
                                tables.consts,
                            )
                        }
                    } else {
                        oop::assign_prop_other_fast::<DUE>(
                            classes,
                            object,
                            cached,
                            st,
                            v[src],
                            heap,
                            tables.consts,
                        )
                    };
                    if !ok {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::IncDecProp => {
                    let tables = cur_oop!();
                    if DUE && window!().is_kept(op.a as usize) {
                        break 'frame_loop;
                    }
                    let mode = op.c & 3;
                    let is_this = (op.c & 4) != 0;
                    let obj_heap_idx = if is_this {
                        if cur_this_slot == u32::MAX {
                            break 'frame_loop;
                        }
                        cur_this_slot as usize
                    } else {
                        let obj_r = op.b as usize;
                        if t[obj_r] != TAG_HEAP {
                            break 'frame_loop;
                        }
                        v[obj_r] as usize
                    };
                    let result = {
                        let Some(Some(Value::Object(object))) = heap.get(obj_heap_idx) else {
                            break 'frame_loop;
                        };
                        if classes.has_lazy_objects && object.lazy().is_some() {
                            break 'frame_loop;
                        }
                        let Some(site_cell) = tables.prop_sites.get(op.imm as usize) else {
                            break 'frame_loop;
                        };
                        let expected = tables.scope_bits | PropSite::PROP_WRITABLE;
                        let cached = site_cell.get();
                        if cached.class != SiteRecord::address(&object.class)
                            || (cached.scope_flags
                                & (PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE))
                                != expected
                        {
                            if !oop::inc_dec_prop_past_site(
                                prop_scope!(tables),
                                &mut window!(),
                                obj_heap_idx,
                                *op,
                            ) {
                                break 'frame_loop;
                            }
                            ip += 1;
                            continue;
                        }
                        if (cached.scope_flags
                            & (PropSite::PROP_UNTYPED | PropSite::PROP_ALLOWS_INT))
                            == 0
                        {
                            break 'frame_loop;
                        }
                        let delta = if mode < 2 { 1i64 } else { -1i64 };
                        let post = (mode & 1) != 0;
                        let Some(val) =
                            object.inc_dec_slot_int_fast(cached.slot as usize, delta, post)
                        else {
                            break 'frame_loop;
                        };
                        val
                    };
                    if !write_scalar(
                        t,
                        v,
                        op.a as usize,
                        TAG_INT,
                        result as u64,
                        cur_fn.local_count,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::PropArrPush => {
                    if !oop::prop_arr_push_fast(
                        prop_scope!(cur_oop!()),
                        cur_this_slot,
                        *op,
                        t,
                        v,
                        heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::ArrPropGet => {
                    if !oop::arr_prop_get_fast(prop_scope!(cur_oop!()), &mut window!(), *op) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::StaticProp => {
                    let tables = cur_oop!();
                    if !oop::static_prop_fast(tables, &mut window!(), *op) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::NewValue => {
                    let scope = prop_scope!(cur_oop!());
                    if !oop::new_value(scope, &mut window!(), *op) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::FetchThis => {
                    if cur_this_slot == u32::MAX {
                        break 'frame_loop;
                    }
                    let Some(Some(Value::Object(this))) = heap.get(cur_this_slot as usize) else {
                        break 'frame_loop;
                    };
                    let cloned = Value::Object(Shared::clone(this));
                    if !write_heap(
                        t,
                        v,
                        op.a as usize,
                        cloned,
                        cur_fn.local_count,
                        &mut cur_has_heap,
                        heap,
                        free_heap,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::CallMethod => {
                    let tables = cur_oop!();
                    let dst = op.a as usize;
                    let recv_r = op.b as usize;
                    let receiver_taken = (op.c & 1) != 0;
                    let site_idx = op.imm as usize;
                    let Some(site) = tables.method_sites.get(site_idx) else {
                        break 'frame_loop;
                    };
                    if t[recv_r] != TAG_HEAP {
                        break 'frame_loop;
                    }
                    // The call gives up its receiver, and replaces what
                    // `dst` holds.
                    if DUE
                        && (receiver_taken || dst != recv_r && t[dst] == TAG_HEAP)
                        && registers_run_code(
                            (t, v),
                            heap,
                            recv_r..recv_r + usize::from(receiver_taken),
                            Some(dst).filter(|&dst| dst != recv_r),
                        )
                    {
                        break 'frame_loop;
                    }
                    let recv_heap_idx = v[recv_r] as u32;
                    let (recv_addr, outcome) = {
                        let Some(Some(Value::Object(object))) = heap.get(recv_heap_idx as usize)
                        else {
                            break 'frame_loop;
                        };
                        let Some(record_cell) = tables.site_records.get(site_idx) else {
                            break 'frame_loop;
                        };
                        let addr = SiteRecord::address(&object.class);
                        let record = record_cell.get();
                        let out = if record.class == addr && record.scope == tables.scope_index {
                            record.outcome
                        } else {
                            oop::resolve_method_site_fast(
                                code,
                                classes,
                                cur_fn.index,
                                tables.scope_index,
                                site,
                                object,
                                record_cell,
                            )
                        };
                        (addr, out)
                    };
                    match outcome {
                        SiteOutcome::PropGetter {
                            slot,
                            return_mask,
                            flags,
                            ..
                        } => {
                            if site.arguments != 0 {
                                break 'frame_loop;
                            }
                            let (rt, rb) = {
                                let Some(Some(Value::Object(object))) =
                                    heap.get(recv_heap_idx as usize)
                                else {
                                    break 'frame_loop;
                                };
                                if classes.has_lazy_objects && object.lazy().is_some() {
                                    break 'frame_loop;
                                }
                                object.read_slot_copy_fast(slot as usize)
                            };
                            let untyped = (flags & SiteOutcome::LEAF_UNTYPED_RETURN) != 0;
                            let ok = if rt != 0 {
                                let mask_ok = untyped
                                    || match rt {
                                        TAG_INT => return_mask.intersects(TypeMask::INT),
                                        TAG_FLOAT => return_mask.intersects(TypeMask::FLOAT),
                                        TAG_BOOL => return_mask.intersects(if rb != 0 {
                                            TypeMask::TRUE
                                        } else {
                                            TypeMask::FALSE
                                        }),
                                        TAG_NULL => return_mask.intersects(TypeMask::NULL),
                                        _ => false,
                                    };
                                mask_ok
                                    && write_scalar(
                                        t,
                                        v,
                                        dst,
                                        rt,
                                        rb,
                                        cur_fn.local_count,
                                        heap,
                                        free_heap,
                                    )
                            } else {
                                oop::prop_getter_other_fast(
                                    &mut window!(),
                                    recv_heap_idx,
                                    slot as usize,
                                    (!untyped).then_some(return_mask),
                                    dst,
                                )
                            };
                            if !ok {
                                break 'frame_loop;
                            }
                            if receiver_taken && recv_r != dst {
                                if let Some(entry) = heap.get_mut(recv_heap_idx as usize) {
                                    if let Some(old) = entry.take() {
                                        classes.recycle_object(old);
                                    }
                                    free_heap.push(recv_heap_idx);
                                }
                                t[recv_r] = TAG_UNINIT;
                            }
                            ip += 1;
                        }
                        SiteOutcome::LeafParam {
                            function,
                            param0_mask,
                            return_mask,
                            flags,
                            ..
                        } => {
                            if site.arguments != 1 {
                                break 'frame_loop;
                            }
                            let Some(arg0) = tables.site_args.get(site.first_argument as usize)
                            else {
                                break 'frame_loop;
                            };
                            let arg_r = arg0.register().index();
                            let (at, ab) = (t[arg_r], v[arg_r]);
                            if at == TAG_UNINIT {
                                break 'frame_loop;
                            }
                            let untyped_p0 = (flags & SiteOutcome::LEAF_UNTYPED_PARAM0) != 0;
                            let untyped_ret = (flags & SiteOutcome::LEAF_UNTYPED_RETURN) != 0;
                            if at != TAG_HEAP {
                                let (rt, rb) = if at == TAG_INT {
                                    if (untyped_p0 || param0_mask.intersects(TypeMask::INT))
                                        && (untyped_ret || return_mask.intersects(TypeMask::INT))
                                    {
                                        (TAG_INT, ab)
                                    } else if !untyped_p0
                                        && param0_mask.intersects(TypeMask::FLOAT)
                                        && (untyped_ret || return_mask.intersects(TypeMask::FLOAT))
                                    {
                                        (TAG_FLOAT, ((ab as i64) as f64).to_bits())
                                    } else {
                                        break 'frame_loop;
                                    }
                                } else {
                                    let Some(own) = tag_type_mask(at, ab, heap, tables.consts)
                                    else {
                                        break 'frame_loop;
                                    };
                                    if (!untyped_p0 && !param0_mask.intersects(own))
                                        || (!untyped_ret && !return_mask.intersects(own))
                                    {
                                        break 'frame_loop;
                                    }
                                    (at, ab)
                                };
                                if !write_scalar(
                                    t,
                                    v,
                                    dst,
                                    rt,
                                    rb,
                                    cur_fn.local_count,
                                    heap,
                                    free_heap,
                                ) {
                                    break 'frame_loop;
                                }
                                if receiver_taken && recv_r != dst {
                                    if let Some(entry) = heap.get_mut(recv_heap_idx as usize) {
                                        if let Some(old) = entry.take() {
                                            classes.recycle_object(old);
                                        }
                                        free_heap.push(recv_heap_idx);
                                    }
                                    t[recv_r] = TAG_UNINIT;
                                }
                            } else {
                                let cloned = {
                                    let Some(Some(val)) = heap.get(ab as usize) else {
                                        break 'frame_loop;
                                    };
                                    if val.is_reference() {
                                        break 'frame_loop;
                                    }
                                    let self_class_hit = (flags
                                        & SiteOutcome::LEAF_ARG0_IS_SELF_CLASS)
                                        != 0
                                        && matches!(
                                            val,
                                            Value::Object(arg_obj)
                                                if SiteRecord::address(&arg_obj.class) == recv_addr
                                        );
                                    if !self_class_hit {
                                        let own = crate::types::own_type(val);
                                        let p0_ok = untyped_p0 || param0_mask.intersects(own);
                                        let ret_ok = untyped_ret || return_mask.intersects(own);
                                        if (!p0_ok || !ret_ok)
                                            && !oop::leaf_param_class_matches_fast(
                                                code, classes, function, val, p0_ok, ret_ok,
                                            )
                                        {
                                            break 'frame_loop;
                                        }
                                    }
                                    crate::fast::duplicate(val)
                                };
                                if !write_heap(
                                    t,
                                    v,
                                    dst,
                                    cloned,
                                    cur_fn.local_count,
                                    &mut cur_has_heap,
                                    heap,
                                    free_heap,
                                ) {
                                    break 'frame_loop;
                                }
                                if receiver_taken && recv_r != dst {
                                    if let Some(entry) = heap.get_mut(recv_heap_idx as usize) {
                                        if let Some(old) = entry.take() {
                                            classes.recycle_object(old);
                                        }
                                        free_heap.push(recv_heap_idx);
                                    }
                                    t[recv_r] = TAG_UNINIT;
                                }
                            }
                            ip += 1;
                        }
                        SiteOutcome::LeafInt {
                            value,
                            return_mask,
                            flags,
                            ..
                        } => {
                            if site.arguments != 0
                                || ((flags & SiteOutcome::LEAF_UNTYPED_RETURN) == 0
                                    && !return_mask.intersects(TypeMask::INT))
                            {
                                break 'frame_loop;
                            }
                            if !write_scalar(
                                t,
                                v,
                                dst,
                                TAG_INT,
                                i64::from(value) as u64,
                                cur_fn.local_count,
                                heap,
                                free_heap,
                            ) {
                                break 'frame_loop;
                            }
                            if receiver_taken && recv_r != dst {
                                if let Some(entry) = heap.get_mut(recv_heap_idx as usize) {
                                    if let Some(old) = entry.take() {
                                        classes.recycle_object(old);
                                    }
                                    free_heap.push(recv_heap_idx);
                                }
                                t[recv_r] = TAG_UNINIT;
                            }
                            ip += 1;
                        }
                        SiteOutcome::Expression { expression, .. } => {
                            let extra = usize::from(matches!(
                                expression,
                                crate::unit_caches::MethodExpression::Forward { .. }
                            ));
                            if fast_stack.frames.len() + extra >= max_fast_frames
                                || (extra != 0 && work + 1 >= YIELD_AFTER_STEPS)
                                || !oop::method_expression(code, classes, tables, *op, window!())
                            {
                                break 'frame_loop;
                            }
                            // Account for entering the wrapper. Its inner
                            // expression is a leaf in this tier.
                            work += extra;
                            ip += 1;
                        }
                        SiteOutcome::LeafLiteral { function, literal } => {
                            if site.arguments != 0 {
                                break 'frame_loop;
                            }
                            let written = write_leaf_literal(
                                (t, v),
                                dst,
                                literal.value(&code.cache(function).constants),
                                cur_fn.local_count,
                                &mut cur_has_heap,
                                heap,
                                free_heap,
                            );
                            if !written {
                                break 'frame_loop;
                            }
                            if receiver_taken && recv_r != dst {
                                if let Some(entry) = heap.get_mut(recv_heap_idx as usize) {
                                    if let Some(old) = entry.take() {
                                        classes.recycle_object(old);
                                    }
                                    free_heap.push(recv_heap_idx);
                                }
                                t[recv_r] = TAG_UNINIT;
                            }
                            ip += 1;
                        }
                        SiteOutcome::Getter(getter) => {
                            if site.arguments != 0 {
                                break 'frame_loop;
                            }
                            let val = {
                                let Some(Some(Value::Object(object))) =
                                    heap.get(recv_heap_idx as usize)
                                else {
                                    break 'frame_loop;
                                };
                                let Some(val) = getter(object, &[]) else {
                                    break 'frame_loop;
                                };
                                val
                            };
                            let ok = match val {
                                Value::Int(i) => write_scalar(
                                    t,
                                    v,
                                    dst,
                                    TAG_INT,
                                    i as u64,
                                    cur_fn.local_count,
                                    heap,
                                    free_heap,
                                ),
                                Value::Double(f) => write_scalar(
                                    t,
                                    v,
                                    dst,
                                    TAG_FLOAT,
                                    f.get().to_bits(),
                                    cur_fn.local_count,
                                    heap,
                                    free_heap,
                                ),
                                Value::Boolean(b) => write_scalar(
                                    t,
                                    v,
                                    dst,
                                    TAG_BOOL,
                                    u64::from(b.get()),
                                    cur_fn.local_count,
                                    heap,
                                    free_heap,
                                ),
                                Value::Null => write_scalar(
                                    t,
                                    v,
                                    dst,
                                    TAG_NULL,
                                    0,
                                    cur_fn.local_count,
                                    heap,
                                    free_heap,
                                ),
                                other => write_heap(
                                    t,
                                    v,
                                    dst,
                                    other,
                                    cur_fn.local_count,
                                    &mut cur_has_heap,
                                    heap,
                                    free_heap,
                                ),
                            };
                            if !ok {
                                break 'frame_loop;
                            }
                            if receiver_taken && recv_r != dst {
                                if let Some(entry) = heap.get_mut(recv_heap_idx as usize) {
                                    if let Some(old) = entry.take() {
                                        classes.recycle_object(old);
                                    }
                                    free_heap.push(recv_heap_idx);
                                }
                                t[recv_r] = TAG_UNINIT;
                            }
                            ip += 1;
                        }
                        SiteOutcome::EnterPlain { function, .. } => {
                            if classes.has_lazy_objects
                                && matches!(
                                    heap.get(recv_heap_idx as usize),
                                    Some(Some(Value::Object(object))) if object.lazy().is_some()
                                )
                            {
                                break 'frame_loop;
                            }
                            // `$this` is the slot of a receiver that the call
                            // takes, or else borrowed from the caller, which
                            // keeps it until the callee returns.
                            let entered = if receiver_taken {
                                Entered::owning_this(CallKind::Method)
                            } else {
                                Entered::METHOD
                            };
                            break 'ops Call {
                                callee: callee!(function),
                                arguments: cur_fn
                                    .arguments(site.first_argument, site.arguments as usize),
                                taken: 0,
                                receiver: u16::from(op.b),
                                this_slot: recv_heap_idx,
                                entered,
                                dst: op.a,
                                filled: 0,
                                has_heap: false,
                            };
                        }
                        _ => break 'frame_loop,
                    }
                }
                Op::CallStatic => {
                    let tables = cur_oop!();
                    let Some(call) = cur_fn.static_calls.get(op.imm as usize) else {
                        break 'frame_loop;
                    };
                    let key = StaticSlot::key(cur_fn.index, call.init as usize);
                    let slot = tables
                        .cache
                        .static_slots
                        .get()
                        .map(|slots| slots[StaticSlot::place(key)].get());
                    let (function, entry) = match slot {
                        Some(slot)
                            if slot.key == key
                                && (slot.class == 0
                                    || matches!(
                                        heap.get(cur_this_slot as usize),
                                        Some(Some(Value::Object(this)))
                                            if SiteRecord::address(&this.class) == slot.class
                                    )) =>
                        {
                            (slot.function, slot.entry)
                        }
                        _ => {
                            let Some(found) = oop::resolve_static_call(
                                code,
                                classes,
                                tables,
                                heap,
                                (cur_fn.index, cur_this_slot),
                                (call.init as usize, call.arguments),
                            ) else {
                                break 'frame_loop;
                            };
                            found
                        }
                    };
                    let this_slot = match entry {
                        StaticEntry::Static => u32::MAX,
                        StaticEntry::Instance => cur_this_slot,
                        StaticEntry::Int(value) => {
                            if !window!().write_scalar(
                                op.a as usize,
                                TAG_INT,
                                i64::from(value) as u64,
                            ) {
                                break 'frame_loop;
                            }
                            ip += 1;
                            continue;
                        }
                        StaticEntry::Null => {
                            if !window!().write_scalar(op.a as usize, TAG_NULL, 0) {
                                break 'frame_loop;
                            }
                            ip += 1;
                            continue;
                        }
                    };
                    break 'ops Call {
                        callee: callee!(function),
                        arguments: cur_fn.arguments(call.first_argument, call.arguments as usize),
                        taken: call.taken,
                        receiver: 0,
                        this_slot,
                        entered: Entered::METHOD,
                        dst: op.a,
                        filled: 0,
                        has_heap: false,
                    };
                }
                Op::CallDynamic => {
                    let Some(call) = cur_fn.static_calls.get(op.imm as usize) else {
                        break 'frame_loop;
                    };
                    let callers = dynamic_calls::Callers {
                        running: cur_fn.index,
                        waiting: &fast_stack.frames,
                        closures: &mut fast_stack.closures,
                    };
                    let first = cur_fn.reg_count as usize;
                    let Some(found) = dynamic_calls::resolve(
                        (code, classes),
                        fast_table,
                        &mut oop_tables,
                        callers,
                        window!(),
                        (op.b, call.arguments as usize, first),
                    ) else {
                        break 'frame_loop;
                    };
                    break 'ops Call {
                        callee: callee!(found.function),
                        arguments: cur_fn.arguments(call.first_argument, call.arguments as usize),
                        taken: call.taken,
                        receiver: NO_RECEIVER,
                        this_slot: found.this_slot,
                        entered: found.entered,
                        dst: op.a,
                        filled: found.filled,
                        has_heap: found.has_heap,
                    };
                }
                Op::NewObj0 => {
                    let tables = cur_oop!();
                    let sym = SymbolId(op.imm as u32);
                    // Ultra-fast inline hit for no-constructor plain classes when
                    // a recycled same-class shell is waiting (zero call, zero
                    // `'frame_loop` reload, zero malloc/free!).
                    if let Some(cells) = tables.cache.resolved_new_classes.get()
                        && let Some(cell) = cells.get(sym.index())
                    {
                        let cached = cell.get();
                        if cached != 0
                            && cached < oop::NEW_CLASS_SELF
                            && (cached & oop::NEW_CLASS_NO_CTOR_BIT) != 0
                        {
                            let dst = op.a as usize;
                            if !window!().is_kept(dst) {
                                let class_idx = crate::classes::ClassIndex::from_number(
                                    (cached & oop::NEW_CLASS_NUM_MASK) - 1,
                                );
                                if let Some(object) = classes.try_take_recycled(class_idx) {
                                    let ok = classes
                                        .template(classes.class(class_idx))
                                        .is_some_and(|tpl| object.init_recycled_from_template(tpl));
                                    if ok {
                                        let new_val = Value::Object(object);
                                        if t[dst] == TAG_HEAP {
                                            let idx = v[dst] as usize;
                                            if let Some(entry) = heap.get_mut(idx)
                                                && let Some(old) = entry.replace(new_val)
                                            {
                                                classes.recycle_object(old);
                                            }
                                        } else {
                                            let idx = if let Some(slot) = free_heap.pop() {
                                                heap[slot as usize] = Some(new_val);
                                                slot
                                            } else {
                                                let slot = heap.len() as u32;
                                                heap.push(Some(new_val));
                                                slot
                                            };
                                            t[dst] = TAG_HEAP;
                                            v[dst] = u64::from(idx);
                                        }
                                        cur_has_heap = true;
                                        ip += 1;
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                    match oop::new_obj0_fast(
                        code,
                        classes,
                        fast_table,
                        fast_stack,
                        running!(),
                        cur_fn,
                        &mut cur_has_heap,
                        tables,
                        ip,
                        op.a as usize,
                        sym,
                        max_fast_frames,
                    ) {
                        NewResult::Done => {
                            ip += 1;
                            continue 'frame_loop;
                        }
                        NewResult::Enter {
                            callee,
                            has_heap,
                            this_slot,
                        } => enter_frame!(
                            callee,
                            has_heap,
                            this_slot,
                            Entered::owning_this(CallKind::Constructor)
                        ),
                        NewResult::Compile(function) => {
                            compile_callee = Some(function);
                            structural_deopt = true;
                            break 'frame_loop;
                        }
                        NewResult::Bail => break 'frame_loop,
                    }
                }
                Op::BeginNew => {
                    let tables = cur_oop!();
                    let sym = SymbolId(op.imm as u32);
                    if let Some(cells) = tables.cache.resolved_new_classes.get()
                        && let Some(cell) = cells.get(sym.index())
                    {
                        let cached = cell.get();
                        if cached != 0 && cached < oop::NEW_CLASS_SELF && op.a == 0 {
                            scratch
                                .pending_news
                                .push(crate::fast_tier::stack::PendingNew::of(
                                    crate::classes::ClassIndex::from_number(
                                        (cached & oop::NEW_CLASS_NUM_MASK) - 1,
                                    ),
                                ));
                            ip += 1;
                            continue;
                        }
                    }
                    let scope = oop::NewScope {
                        function: cur_fn.index,
                        oop: tables,
                        this_slot: cur_this_slot,
                    };
                    if !oop::begin_new(
                        code,
                        classes,
                        scope,
                        (heap, free_heap),
                        &mut scratch.pending_news,
                        *op,
                    ) {
                        break 'frame_loop;
                    }
                    ip += 1;
                }
                Op::SendNew => {
                    let src = op.a as usize;
                    let take = op.b != 0;
                    let st = t[src];
                    if st == TAG_UNINIT {
                        break 'frame_loop;
                    }
                    let Some(pending) = scratch.pending_news.last_mut() else {
                        break 'frame_loop;
                    };
                    let idx = pending.arg_count as usize;
                    if idx >= 4 {
                        break 'frame_loop;
                    }
                    if st == TAG_HEAP {
                        let slot_idx = v[src] as usize;
                        let cloned = {
                            let Some(Some(val)) = heap.get(slot_idx) else {
                                break 'frame_loop;
                            };
                            if val.is_reference() {
                                break 'frame_loop;
                            }
                            if take {
                                None
                            } else {
                                Some(crate::fast::duplicate(val))
                            }
                        };
                        if let Some(val) = cloned {
                            let new_slot = if let Some(slot) = free_heap.pop() {
                                heap[slot as usize] = Some(val);
                                slot
                            } else {
                                let slot = heap.len() as u32;
                                heap.push(Some(val));
                                slot
                            };
                            pending.arg_tags[idx] = TAG_HEAP;
                            pending.arg_bits[idx] = u64::from(new_slot);
                        } else {
                            pending.arg_tags[idx] = TAG_HEAP;
                            pending.arg_bits[idx] = v[src];
                            t[src] = TAG_UNINIT;
                        }
                    } else {
                        pending.arg_tags[idx] = st;
                        pending.arg_bits[idx] = v[src];
                        if take {
                            t[src] = TAG_UNINIT;
                        }
                    }
                    pending.arg_count += 1;
                    ip += 1;
                }
                Op::FinishNew => {
                    match oop::finish_new_fast(
                        code,
                        classes,
                        fast_table,
                        fast_stack,
                        running!(),
                        cur_fn,
                        &mut cur_has_heap,
                        cur_oop!().consts,
                        ip,
                        op.a as usize,
                        max_fast_frames,
                    ) {
                        NewResult::Done => {
                            ip += 1;
                            continue 'frame_loop;
                        }
                        NewResult::Enter {
                            callee,
                            has_heap,
                            this_slot,
                        } => enter_frame!(
                            callee,
                            has_heap,
                            this_slot,
                            Entered::owning_this(CallKind::Constructor)
                        ),
                        NewResult::Compile(function) => {
                            compile_callee = Some(function);
                            structural_deopt = true;
                            break 'frame_loop;
                        }
                        NewResult::Bail => break 'frame_loop,
                    }
                }

                // =============================================================
                // STRUCTURAL DEOPT (e.g. `echo` in `mandel2` — NOT a type deopt!)
                // =============================================================
                Op::Deopt => {
                    structural_deopt = true;
                    callee_unsupported = !fast_stack.frames.is_empty();
                    break 'frame_loop;
                }
            }
        };

        let count = call.arguments.len();
        let dst = call.dst as usize;
        if fast_stack.frames.len() >= max_fast_frames
            || !call.callee.takes(count)
            || (t[dst] == TAG_HEAP && window!().is_kept(dst))
        {
            break 'frame_loop;
        }
        // The arguments go straight into the callee's registers, which
        // start where the caller's end. A scalar that its parameter takes
        // as it is needs one test.
        let first = cur_fn.reg_count as usize;
        let foreign = call.callee.unit != cur_fn.unit;
        let as_is = if foreign { !(1 << TAG_CONST) } else { u8::MAX };
        let mut scalars = true;
        let mut index = 0;
        while index < count {
            let from = call.arguments[index] as usize;
            let to = (first + index) & (WINDOW - 1);
            let tag = t[from];
            if (call.callee.accepts[index] & as_is) >> (tag & 7) & 1 == 0 {
                scalars = false;
                break;
            }
            t[to] = tag;
            v[to] = v[from];
            index += 1;
        }
        let mut has_heap = call.has_heap;
        let mut entered = call.entered;
        if !scalars {
            // Heap values that the callee only reads stay the caller's.
            if t[call.arguments[index] as usize] == TAG_HEAP
                && borrowed::can_lend(call.callee, call.taken, index)
            {
                let arguments = (call.arguments, call.taken);
                let scope = (code, &*classes, call.callee);
                let window = (&mut *t, &mut *v, &heap[..]);
                (index, entered) =
                    borrowed::lend(scope, arguments, window, (first, index), entered);
            }
            if index < count {
                let params = oop::Params {
                    code,
                    classes,
                    func: call.callee,
                    consts: cur_oop!().consts,
                    foreign,
                };
                let Some(owned) = oop::pass_arguments(
                    params,
                    window!(),
                    (call.arguments, index),
                    call.taken,
                    first,
                ) else {
                    break 'frame_loop;
                };
                has_heap |= owned;
            }
        }

        // A body that only answers a scalar needs no frame.
        if let Some(leaf) = call.callee.leaf_body
            && !has_heap
            && !entered.holds_any()
            && t[dst] != TAG_HEAP
            && let Some((tag, bit)) = leaf_value(leaf, t, v, first)
            && call.callee.returns >> (tag & 7) & 1 != 0
            && !(foreign && tag == TAG_CONST)
        {
            if call.taken != 0 {
                for (index, &register) in call.arguments.iter().enumerate() {
                    if call.taken >> (index & 15) & 1 != 0 {
                        t[register as usize] = TAG_UNINIT;
                    }
                }
            }
            t[dst] = tag;
            v[dst] = bit;
            ip += 1;
            work += 1;
            if work >= YIELD_AFTER_STEPS {
                work = 0;
                yield_now = true;
                break 'frame_loop;
            }
            continue 'frame_loop;
        }

        if call.taken != 0 {
            for (index, &register) in call.arguments.iter().enumerate() {
                // One that was put there already is where it goes.
                if call.taken >> (index & 15) & 1 != 0 && register as usize != first + index {
                    t[register as usize] = TAG_UNINIT;
                }
            }
        }
        if entered.owns_this() {
            t[call.receiver as usize & (WINDOW - 1)] = TAG_UNINIT;
        }
        // Few callees need more empty registers than one fixed store
        // covers: no frame uses the tags above them yet.
        let from = first + count + call.filled as usize;
        let clean = first + call.callee.clean as usize;
        t[from..from + CLEARED].fill(TAG_UNINIT);
        if clean > from + CLEARED {
            t[from + CLEARED..clean].fill(TAG_UNINIT);
        }
        fast_stack
            .frames
            .push(FastFrame::waiting(running!(), ip, count, call.dst));
        enter_frame!(call.callee, has_heap, call.this_slot, entered);
    }

    // Yields and what Tier 2 is known not to run (`Op::Deopt` in the entry
    // frame) do not count. A callee does: its caller's loop would otherwise
    // come back here on every round. What follows is for the caller of this
    // function to decide, as each line here costs the loop above registers.
    let left_again =
        if !yield_now && (!structural_deopt || callee_unsupported) && compile_callee.is_none() {
            let prev = cur_fn.type_deopts.fetch_add(1, Ordering::Relaxed);
            (prev >= 1).then_some(cur_fn.index)
        } else {
            None
        };

    materialize_deopt(
        code,
        classes,
        stack,
        registers,
        fast_stack,
        fast_table,
        entry_frame,
        entry_fast,
        running!(),
        cur_fn,
        ip,
        yield_now,
        left_again,
        compile_callee,
        work_io,
        executed_io,
        work,
        (work.saturating_sub(work_start) as u64).max(1),
    )
}

/// How many of a callee's registers every call empties, with one store.
const CLEARED: usize = 32;

/// Where the interpreter goes on in `function` after the call that its op at
/// `at` made.
fn resume_at(code: &CodeTable, function: FunctionIndex, fast: &FastFunction, at: usize) -> usize {
    let op = fast.ops[at];
    let start = fast.bc_ip[at] as usize;
    match op.op {
        Op::CallMethod => {
            let site = &code.function(function).method_sites[op.imm as usize];
            site.after.index() + usize::from(op.c & 2 != 0)
        }
        Op::CallStatic | Op::CallDynamic => fast.static_calls[op.imm as usize].after as usize,
        // One that starts with an `InitCall` ends some instructions later.
        Op::CallFast => match fast
            .static_calls
            .iter()
            .find(|call| call.init as usize == start)
        {
            Some(call) => call.after as usize,
            None => start + 1 + usize::from(op.c & CALL_ASSIGNS != 0),
        },
        Op::NewObj0 => start + 2 + usize::from(op.c != 0),
        Op::FinishNew => start + 1 + usize::from(op.c != 0),
        _ => start + 1,
    }
}

/// The object that each frame above the first was called through, if it was a
/// call of a value: of the `waiting` frames, from the outermost on, and of the
/// `running` one.
fn callees_of<const DUE: bool>(
    fast_stack: &mut FastStack<DUE>,
    table: &[FastEntry],
    waiting: &[FastFrame],
    running: Running,
) -> Vec<Option<Shared<Object>>> {
    let mut kept = std::mem::take(&mut fast_stack.closures).into_iter();
    let entered = waiting.iter().skip(1).map(|frame| frame.entered);
    let mut callees = Vec::with_capacity(waiting.len());
    for (caller, entered) in waiting.iter().zip(entered.chain([running.entered])) {
        let call = call_of(table, caller);
        let of_method = call.b >= compiled(table, caller.function).reg_count;
        callees.push(if call.op != Op::CallDynamic || of_method {
            None
        } else if entered.keeps_closure() {
            kept.next()
        } else {
            // The variable that the caller called it through still holds it.
            let at = caller.base as usize + call.b as usize;
            dynamic_calls::closure_in(&fast_stack.heap, fast_stack.tags[at], fast_stack.bits[at])
        });
    }
    callees
}

/// The op that `caller` waits for.
fn call_of(table: &[FastEntry], caller: &FastFrame) -> FastOp {
    compiled(table, caller.function).ops[caller.return_fast_ip as usize - 1]
}

/// The start of the interpreter's window of a closure: `[ closure, $this |`.
fn put_closure(registers: &mut Registers, start: usize, closure: Option<Shared<Object>>) {
    debug_assert!(closure.is_some(), "the caller of a closure still has it");
    let Some(closure) = closure else { return };
    if let Some(this) = dynamic_calls::closure_this(&closure) {
        registers.put_empty(start + 1, this);
    }
    registers.put_empty(start, Value::Object(closure));
}

#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn materialize_deopt<const DUE: bool>(
    code: &CodeTable,
    classes: &mut ClassTable,
    stack: &mut CallStack,
    registers: &mut Registers,
    fast_stack: &mut FastStack<DUE>,
    fast_table: &[FastEntry],
    entry_frame: Frame,
    entry_fast: &FastFunction,
    running: Running,
    cur_fn: &FastFunction,
    cur_fast_ip: usize,
    yield_now: bool,
    left_again: Option<FunctionIndex>,
    compile_callee: Option<FunctionIndex>,
    work_io: &mut usize,
    executed_io: &mut u64,
    work: usize,
    executed: u64,
) -> FastExit {
    let cur_fn_idx = running.function;
    let cur_this_slot = running.this_slot;
    let cur_this_borrowed = !running.entered.owns_this();
    let cur_kind = running.entered.kind();
    let cur_base = running.base;
    classes.flush_recycled();
    let cur_bc_ip = cur_fn
        .bc_ip
        .get(cur_fast_ip)
        .copied()
        .map(|i| i as usize)
        .unwrap_or(cur_fn.bc_to_fast.len());
    dynamic_calls::give_back(fast_stack, cur_fn, cur_base, cur_fast_ip);

    let saved: Vec<FastFrame> = std::mem::take(&mut fast_stack.frames);
    fast_stack.own_borrowed(&saved, (running.base, running.entered));
    let mut callees = callees_of(fast_stack, fast_table, &saved, running).into_iter();
    // The copy that the interpreter's frame at `base` has of what it called.
    let put_copy = |registers: &mut Registers,
                    caller: &FastFrame,
                    base: usize,
                    callee: &Option<Shared<Object>>| {
        let call = call_of(fast_table, caller);
        if let (Op::CallDynamic, 1.., Some(callee)) = (call.op, call.c, callee) {
            registers.put_fast(base + call.c as usize, Value::Object(Shared::clone(callee)));
        }
    };

    // Pre-extract `$this` for every nested frame BEFORE `store_frame_to_vm`
    // consumes any caller registers: Pass 1 clones borrowed `$this` while its
    // owning caller slot is still live; Pass 2 takes owned `$this` slots.
    let mut saved_this: Vec<Option<Value>> = vec![None; saved.len()];
    let mut cur_this_val: Option<Value> = None;
    if !saved.is_empty() {
        for k in 1..saved.len() {
            let f = saved[k];
            if f.this_slot != u32::MAX
                && !f.entered.owns_this()
                && let Some(Some(Value::Object(obj))) = fast_stack.heap.get(f.this_slot as usize)
            {
                saved_this[k] = Some(Value::Object(Shared::clone(obj)));
            }
        }
        if cur_this_slot != u32::MAX
            && cur_this_borrowed
            && let Some(Some(Value::Object(obj))) = fast_stack.heap.get(cur_this_slot as usize)
        {
            cur_this_val = Some(Value::Object(Shared::clone(obj)));
        }
        for k in 1..saved.len() {
            let f = saved[k];
            if f.this_slot != u32::MAX && f.entered.owns_this() {
                saved_this[k] = fast_stack.take_heap_slot(f.this_slot);
            }
        }
        if cur_this_slot != u32::MAX && !cur_this_borrowed {
            cur_this_val = fast_stack.take_heap_slot(cur_this_slot);
        }
    }

    let entry_consts = &code.cache(entry_frame.function).constants;
    fast_stack.store_frame_to_vm(
        registers,
        entry_consts,
        0,
        entry_frame.base(),
        entry_fast.bytecode_registers(),
    );
    foreach::put_loops(fast_stack, stack, entry_fast, 0);

    let final_frame = if saved.is_empty() {
        let mut frame = entry_frame;
        frame.set_ip(cur_bc_ip);
        if let Some(current) = stack.current_mut() {
            current.set_ip(cur_bc_ip);
            // It may have loops again.
            frame = *current;
        }
        frame
    } else {
        let resume_ip = |frame: &FastFrame| {
            let fast = compiled(fast_table, frame.function);
            let call = frame.return_fast_ip as usize - 1;
            resume_at(code, frame.function, fast, call)
        };
        if let Some(current) = stack.current_mut() {
            current.set_ip(resume_ip(&saved[0]));
        }
        let mut caller_base = entry_frame.base();
        for k in 1..saved.len() {
            let f = saved[k];
            let prev = saved[k - 1];
            let callee = callees.next().flatten();
            put_copy(registers, &prev, caller_base, &callee);
            let kind = f.entered.kind();
            let function = compiled(fast_table, f.function);
            let registers_of = function.bytecode_registers();
            let prefix = kind.prefix();
            let start = registers.len();
            let vm_base = start + prefix;
            caller_base = vm_base;
            registers.grow_to(vm_base + registers_of);
            if kind == CallKind::Closure {
                put_closure(registers, start, callee);
            } else if let Some(this_val) = saved_this[k].take() {
                registers.put_empty(start, this_val);
            }
            let consts = &code.cache(f.function).constants;
            fast_stack.store_frame_to_vm(registers, consts, f.base as usize, vm_base, registers_of);
            let mut vm_frame = Frame::of_kind(
                f.function,
                kind,
                vm_base,
                Some(Reg(u16::from(prev.return_dst))),
            );
            if u16::from(prev.passed) < code.facts(f.function).parameters {
                vm_frame = vm_frame.with_passed(prev.passed as usize);
            }
            vm_frame.set_ip(resume_ip(&f));
            stack.push(vm_frame);
            foreach::put_loops(fast_stack, stack, function, f.base as usize);
        }
        let last = saved.last().expect("non-empty saved frames");
        let callee = callees.next().flatten();
        put_copy(registers, last, caller_base, &callee);
        let prefix = cur_kind.prefix();
        let start = registers.len();
        let inner_vm_base = start + prefix;
        registers.grow_to(inner_vm_base + cur_fn.bytecode_registers());
        if cur_kind == CallKind::Closure {
            put_closure(registers, start, callee);
        } else if let Some(this_val) = cur_this_val.take() {
            registers.put_empty(start, this_val);
        }
        let cur_consts = &code.cache(cur_fn_idx).constants;
        fast_stack.store_frame_to_vm(
            registers,
            cur_consts,
            cur_base,
            inner_vm_base,
            cur_fn.bytecode_registers(),
        );
        let mut inner_frame = Frame::of_kind(
            cur_fn_idx,
            cur_kind,
            inner_vm_base,
            Some(Reg(u16::from(last.return_dst))),
        );
        if u16::from(last.passed) < code.facts(cur_fn_idx).parameters {
            inner_frame = inner_frame.with_passed(last.passed as usize);
        }
        inner_frame.set_ip(cur_bc_ip);
        stack.push(inner_frame);
        foreach::put_loops(fast_stack, stack, cur_fn, cur_base);
        *stack.current().unwrap_or(&inner_frame)
    };

    if !fast_stack.scratch.pending_news.is_empty() {
        let cur_consts = &code.cache(cur_fn_idx).constants;
        oop::materialize_pending_news(code, classes, stack, registers, fast_stack, cur_consts);
    }

    fast_stack.reset();
    *work_io = work;
    *executed_io += executed;
    FastExit::Deopt {
        position: Position {
            frame: final_frame,
            ip: cur_bc_ip,
        },
        yield_now,
        left_again,
        compile_callee,
    }
}
