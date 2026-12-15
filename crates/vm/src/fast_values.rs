//! Simple instructions on values other than inline integers, operating directly
//! on `&mut [VmVal]` + `&mut VmHeap` with zero `drop_in_place::<Value>`.

use std::cell::Cell;

use phera_bytecode::{BinaryOp, CastKind, FetchMode, Instruction, Reg, Target, UnaryOp};
use phera_value::{ArrayKey, Diagnostics, PhpArray, PhpString, StrRef, Value, to_bool};

use crate::calls::registers::set_rc_bit_slice;
use crate::fast::{ScalarStep, store_non_rc, store_val, store_value};
use crate::vm_heap::VmHeap;
use crate::vm_val::VmVal;

/// `(string) $value` for an integer, a string, a boolean or null.
fn cast_to_string_vm(val: VmVal, heap: &mut VmHeap) -> Option<VmVal> {
    if val.is_undef() || val.is_ref_handle() {
        return None;
    }
    if val.is_any_string() {
        heap.inc_ref(val);
        return Some(val);
    }
    if val.is_null() {
        return Some(VmVal::from_interned(phera_value::InternedStr::empty()));
    }
    if let Some(b) = val.as_bool() {
        return Some(if b {
            VmVal::from_interned(phera_value::InternedStr::byte(b'1'))
        } else {
            VmVal::from_interned(phera_value::InternedStr::empty())
        });
    }
    if let Some(i) = heap.as_int(val) {
        let digits = phera_value::integer_digits(i);
        return Some(heap.from_bytes(&digits.0[digits.1..]));
    }
    None
}

/// `(bool) $value` for anything but an object, a resource, a reference, and NaN.
fn cast_to_bool_vm(val: VmVal, heap: &VmHeap) -> Option<VmVal> {
    if val.is_undef() || val.is_obj_handle() || val.is_res_handle() || val.is_ref_handle() {
        return None;
    }
    if let Some(f) = val.as_f64()
        && f.is_nan()
    {
        return None;
    }
    Some(VmVal::from_bool(heap.is_truthy(val)))
}

/// `(int) $value` for null, bool, int, finite in-range float, string, or array.
fn cast_to_int_vm(val: VmVal, heap: &mut VmHeap) -> Option<VmVal> {
    if val.is_undef() || val.is_obj_handle() || val.is_res_handle() || val.is_ref_handle() {
        return None;
    }
    if let Some(i) = heap.as_int(val) {
        return Some(heap.alloc_int(i));
    }
    if let Some(f) = val.as_f64() {
        if f.is_finite() && (-9223372036854775808.0..9223372036854775808.0).contains(&f) {
            return Some(heap.alloc_int(f as i64));
        }
        return None;
    }
    if val.is_null() {
        return Some(VmVal::from_i32(0));
    }
    if let Some(b) = val.as_bool() {
        return Some(VmVal::from_i32(i32::from(b)));
    }
    if val.is_empty_arr() {
        return Some(VmVal::from_i32(0));
    }
    if val.is_arr_handle() {
        return Some(VmVal::from_i32(i32::from(
            heap.as_array(val).is_some_and(|array| !array.is_empty()),
        )));
    }
    let value = heap.to_value_defined(val);
    let i = phera_value::to_int(&value, &mut phera_value::NoDiagnostics).ok()?;
    Some(heap.alloc_int(i))
}

/// Keep the large operator dispatch outside the scalar loop. Pass the IP
/// by value so the caller can keep its copy in a register across the call.
#[inline(never)]
pub(crate) fn value_step_on_window<const GUARDED: bool>(
    instruction: &Instruction,
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    mut ip: usize,
) -> (ScalarStep, usize) {
    let result = value_step::<GUARDED>(instruction, slots, rc_bits, base, heap, &mut ip);
    (result, ip)
}

/// Runs `instruction` if it is one of the cases above; `Fallback`, with
/// nothing changed, for anything else. Shared by window and general dispatch.
///
/// Each case is its own function, so that native AOT code
/// (`crate::native_aot`), which knows its instruction already, calls the
/// case without building an `Instruction` or passing this `match`.
#[inline(always)]
pub(crate) fn value_step<const GUARDED: bool>(
    instruction: &Instruction,
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    ip: &mut usize,
) -> ScalarStep {
    match *instruction {
        Instruction::Binary { op, dst, lhs, rhs } => {
            binary_value::<GUARDED>(slots, rc_bits, base, heap, op, dst, (lhs, rhs))
        }
        Instruction::BinaryInt { op, dst, lhs, rhs } => {
            binary_int_value::<GUARDED>(slots, rc_bits, base, heap, op, dst, (lhs, rhs))
        }
        Instruction::AssignOp { op, local, src } => {
            assign_op_value::<GUARDED>(slots, rc_bits, base, heap, op, local, src, false)
        }
        Instruction::AssignOpTake { op, local, src } => {
            assign_op_value::<GUARDED>(slots, rc_bits, base, heap, op, local, src, true)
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
            let (Some(&left_v), Some(&right_v)) = (slots.get(lhs.index()), slots.get(rhs.index()))
            else {
                return ScalarStep::Fallback;
            };
            if left_v.is_undef() || right_v.is_undef() {
                return ScalarStep::Fallback;
            }
            let when = matches!(instruction, Instruction::BinaryBranchIf { .. });
            branch_on_binary_vm(op, left_v, right_v, heap, target, when, ip)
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
            let Some(&left_v) = slots.get(lhs.index()) else {
                return ScalarStep::Fallback;
            };
            if left_v.is_undef() {
                return ScalarStep::Fallback;
            }
            let when = matches!(instruction, Instruction::BinaryIntBranchIf { .. });
            branch_on_binary_vm(op, left_v, VmVal::from_i32(rhs), heap, target, when, ip)
        }
        Instruction::Unary { op, dst, src } => {
            unary_value::<GUARDED>(slots, rc_bits, base, heap, op, dst, src)
        }
        Instruction::Cast { to, dst, src } => {
            cast_value::<GUARDED>(slots, rc_bits, base, heap, to, dst, src)
        }
        Instruction::JumpIfNull { value, target } => {
            jump_on_null(slots, heap, value, target, true, ip)
        }
        Instruction::JumpIfNotNull { value, target } => {
            jump_on_null(slots, heap, value, target, false, ip)
        }
        Instruction::NewArray { dst, capacity } => {
            if capacity == 0 {
                store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, dst, VmVal::EMPTY_ARR)
            } else {
                let arr = crate::arrays::new_array(capacity);
                store_value::<GUARDED, _>(slots, rc_bits, base, heap, dst, arr)
            }
        }
        Instruction::ArraySet { array, key, src } => {
            array_set(slots, rc_bits, base, heap, array, key, src)
        }
        Instruction::ArrayPush { array, src } => array_push(slots, rc_bits, base, heap, array, src),
        Instruction::ArrayKeyExists { dst, key, array } => {
            array_key_exists::<GUARDED>(slots, rc_bits, base, heap, dst, key, array)
        }
        Instruction::FetchIndex {
            dst,
            base: arr_reg,
            index,
            mode,
            ..
        } => fetch_index_value::<GUARDED>(slots, rc_bits, base, heap, dst, (arr_reg, index), mode),
        _ => ScalarStep::Fallback,
    }
}

/// Fast `===`, `!==`, `==`, `!=` on `VmVal` strings without `Value` materialization.
#[inline(always)]
pub(crate) fn string_comparison_vm(
    op: BinaryOp,
    left: VmVal,
    right: VmVal,
    heap: &VmHeap,
) -> Option<bool> {
    let (equal, loose) = match op {
        BinaryOp::Identical => (true, false),
        BinaryOp::NotIdentical => (false, false),
        BinaryOp::Equal => (true, true),
        BinaryOp::NotEqual => (false, true),
        _ => return None,
    };
    // O(1) bit equality for two interned strings or two small strings!
    if left.bits() == right.bits() && (left.is_interned() || left.is_small_str()) {
        return Some(equal);
    }
    if !left.is_any_string() || !right.is_any_string() {
        return None;
    }
    Some(equal_strings(left, right, loose, heap)? == equal)
}

/// Whether two string registers hold the same bytes; `None` for a loose
/// comparison that may have to compare numbers.
#[inline(never)]
fn equal_strings(left: VmVal, right: VmVal, loose: bool, heap: &VmHeap) -> Option<bool> {
    let (mut lbuf, mut rbuf) = ([0u8; 5], [0u8; 5]);
    let lb = heap.str_bytes(left, &mut lbuf)?;
    let rb = heap.str_bytes(right, &mut rbuf)?;
    if loose && may_be_numeric(lb) && may_be_numeric(rb) {
        return None;
    }
    Some(lb == rb)
}

/// `Binary`: `$left . $right`, `$a === $b`, `$x + $y` on plain values.
#[inline(always)]
pub(crate) fn binary_value<const GUARDED: bool>(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    op: BinaryOp,
    dst: Reg,
    (lhs, rhs): (Reg, Reg),
) -> ScalarStep {
    if op == BinaryOp::Concat && dst == lhs && concat_in_place(slots, rc_bits, base, heap, lhs, rhs)
    {
        return ScalarStep::Complete;
    }
    let (Some(&left_v), Some(&right_v)) = (slots.get(lhs.index()), slots.get(rhs.index())) else {
        return ScalarStep::Fallback;
    };
    if left_v.is_undef() || right_v.is_undef() {
        return ScalarStep::Fallback;
    }
    // Fast VmVal-native string comparison & scalar identity without Value conversion!
    if !left_v.is_ref_handle() && !right_v.is_ref_handle() {
        if let Some(equal) = string_comparison_vm(op, left_v, right_v, heap) {
            return store_non_rc::<GUARDED, _>(
                slots,
                rc_bits,
                base,
                heap,
                dst,
                VmVal::from_bool(equal),
            );
        }
        if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
            && let Some(same) = left_v.fast_scalar_identical(right_v)
        {
            let res = if op == BinaryOp::Identical {
                same
            } else {
                !same
            };
            return store_non_rc::<GUARDED, _>(
                slots,
                rc_bits,
                base,
                heap,
                dst,
                VmVal::from_bool(res),
            );
        }
        if op == BinaryOp::Concat
            && let Some(val) = concat_vm_vals(left_v, right_v, heap)
        {
            return store_val::<GUARDED, _>(slots, rc_bits, base, heap, dst, val);
        }
    }
    match binary_through_values(op, left_v, right_v, heap) {
        Some(value) => store_val::<GUARDED, _>(slots, rc_bits, base, heap, dst, value),
        None => ScalarStep::Fallback,
    }
}

/// [`plain_binary`] of two registers, for operands the loop has no
/// instruction-level case for. One copy for every binary instruction.
#[inline(never)]
fn binary_through_values(
    op: BinaryOp,
    left: VmVal,
    right: VmVal,
    heap: &mut VmHeap,
) -> Option<VmVal> {
    let (mut left_scratch, mut right_scratch) = (Value::Null, Value::Null);
    let value = if let (Some(left), Some(right)) = (
        heap.borrow_plain(left, &mut left_scratch),
        heap.borrow_plain(right, &mut right_scratch),
    ) {
        plain_binary(op, left, right)?
    } else {
        plain_binary(
            op,
            &heap.to_value_deref(left)?,
            &heap.to_value_deref(right)?,
        )?
    };
    Some(heap.from_value(value))
}

/// Fast `VmVal` string/int concatenation without `Value` materialization.
#[inline(never)]
fn concat_vm_vals(left_v: VmVal, right_v: VmVal, heap: &mut VmHeap) -> Option<VmVal> {
    let mut lbuf = [0u8; 5];
    let mut rbuf = [0u8; 5];
    let ldigits;
    let rdigits;
    let lb: &[u8] = if let Some(b) = heap.str_bytes(left_v, &mut lbuf) {
        b
    } else {
        let i = heap.as_int(left_v)?;
        ldigits = phera_value::integer_digits(i);
        &ldigits.0[ldigits.1..]
    };
    let rb: &[u8] = if let Some(b) = heap.str_bytes(right_v, &mut rbuf) {
        b
    } else {
        let i = heap.as_int(right_v)?;
        rdigits = phera_value::integer_digits(i);
        &rdigits.0[rdigits.1..]
    };
    if lb.is_empty() && right_v.is_any_string() {
        heap.inc_ref(right_v);
        return Some(right_v);
    }
    if rb.is_empty() && left_v.is_any_string() {
        heap.inc_ref(left_v);
        return Some(left_v);
    }
    let total = lb.len() + rb.len();
    if total <= 5 {
        let mut out = [0u8; 5];
        out[..lb.len()].copy_from_slice(lb);
        out[lb.len()..total].copy_from_slice(rb);
        return Some(heap.from_bytes(&out[..total]));
    }
    let s = PhpString::concat(lb, rb);
    Some(heap.alloc_str(s))
}

/// `BinaryInt`: a binary operator with an integer literal on the right.
#[inline(always)]
pub(crate) fn binary_int_value<const GUARDED: bool>(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    op: BinaryOp,
    dst: Reg,
    (lhs, rhs): (Reg, i32),
) -> ScalarStep {
    let Some(&left_v) = slots.get(lhs.index()) else {
        return ScalarStep::Fallback;
    };
    match binary_through_values(op, left_v, VmVal::from_i32(rhs), heap) {
        Some(value) => store_val::<GUARDED, _>(slots, rc_bits, base, heap, dst, value),
        None => ScalarStep::Fallback,
    }
}

/// `AssignOp` (`taking == false`) or `AssignOpTake`.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn assign_op_value<const GUARDED: bool>(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    op: BinaryOp,
    local: Reg,
    src: Reg,
    taking: bool,
) -> ScalarStep {
    if local == src && op == BinaryOp::Concat {
        return ScalarStep::Fallback;
    }
    if taking
        && GUARDED
        && slots
            .get(src.index())
            .is_some_and(|v| v.may_queue_destructor())
    {
        return ScalarStep::Fallback;
    }
    let step = if op == BinaryOp::Add
        && slots.get(local.index()).is_some_and(|v| v.is_any_array())
        && crate::operators::assign_array_union_vm(slots, rc_bits, base, heap, local, src)
    {
        ScalarStep::Complete
    } else if op == BinaryOp::Concat {
        assign_concat_plain(slots, rc_bits, base, heap, local, src)
    } else {
        let (Some(&left_v), Some(&right_v)) = (slots.get(local.index()), slots.get(src.index()))
        else {
            return ScalarStep::Fallback;
        };
        if left_v.is_undef() || right_v.is_undef() || left_v.is_ref_handle() {
            return ScalarStep::Fallback;
        }
        match binary_through_values(op, left_v, right_v, heap) {
            Some(value) => store_val::<GUARDED, _>(slots, rc_bits, base, heap, local, value),
            None => return ScalarStep::Fallback,
        }
    };
    if taking && step != ScalarStep::Fallback {
        let _ = store_non_rc::<false, _>(slots, rc_bits, base, heap, src, VmVal::UNDEF);
    }
    step
}

/// `Unary`: `!$x`, `-$x`, `~$x`, `+$x` on a plain value.
#[inline(always)]
pub(crate) fn unary_value<const GUARDED: bool>(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    op: UnaryOp,
    dst: Reg,
    src: Reg,
) -> ScalarStep {
    let Some(&val) = slots.get(src.index()) else {
        return ScalarStep::Fallback;
    };
    if val.is_undef() {
        return ScalarStep::Fallback;
    }
    if op == UnaryOp::Not && !val.is_obj_handle() && !val.is_res_handle() && !val.is_ref_handle() {
        if let Some(f) = val.as_f64()
            && f.is_nan()
        {
            // PHP 8.5 warns when a condition coerces NAN.
            return ScalarStep::Fallback;
        }
        return store_non_rc::<GUARDED, _>(
            slots,
            rc_bits,
            base,
            heap,
            dst,
            VmVal::from_bool(!heap.is_truthy(val)),
        );
    }
    let Some(value) = heap.to_value_deref(val) else {
        return ScalarStep::Fallback;
    };
    match quiet_unary(op, &value) {
        Some(res) => store_value::<GUARDED, _>(slots, rc_bits, base, heap, dst, res),
        None => ScalarStep::Fallback,
    }
}

/// `Cast` to a string, an integer, a boolean, a float, or an array.
#[inline(always)]
pub(crate) fn cast_value<const GUARDED: bool>(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    to: CastKind,
    dst: Reg,
    src: Reg,
) -> ScalarStep {
    let Some(&val) = slots.get(src.index()) else {
        return ScalarStep::Fallback;
    };
    if val.is_undef() || val.is_ref_handle() {
        return ScalarStep::Fallback;
    }
    if dst == src
        && match to {
            CastKind::String => val.is_string(),
            CastKind::Array => val.is_any_array(),
            CastKind::Bool => val.as_bool().is_some(),
            CastKind::Int => val.is_i48() || val.is_boxed_int_handle(),
            CastKind::Float => val.is_float(),
            _ => false,
        }
    {
        return ScalarStep::Complete;
    }
    let res = match to {
        CastKind::String => cast_to_string_vm(val, heap),
        CastKind::Int => cast_to_int_vm(val, heap),
        CastKind::Bool => cast_to_bool_vm(val, heap),
        CastKind::Float => {
            if val.is_float() {
                Some(val)
            } else {
                heap.as_int(val).map(|i| VmVal::from_f64(i as f64))
            }
        }
        CastKind::Array => {
            if val.is_any_array() {
                heap.inc_ref(val);
                Some(val)
            } else if val.is_null() {
                Some(VmVal::EMPTY_ARR)
            } else if !val.is_obj_handle() && !val.is_res_handle() {
                let v = heap.to_value_defined(val);
                Some(heap.alloc_arr(std::rc::Rc::new(PhpArray::from_values([v], 1))))
            } else {
                None
            }
        }
        _ => None,
    };
    match res {
        Some(v) => store_val::<GUARDED, _>(slots, rc_bits, base, heap, dst, v),
        None => ScalarStep::Fallback,
    }
}

/// `FetchIndex` of an array element or string offset by an integer or string key.
#[inline(always)]
pub(crate) fn fetch_index_value<const GUARDED: bool>(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    dst: Reg,
    (arr_reg, index): (Reg, Reg),
    mode: FetchMode,
) -> ScalarStep {
    let Some(val) = array_element_vm(slots, heap, arr_reg, index, mode) else {
        return ScalarStep::Fallback;
    };
    store_val::<GUARDED, _>(slots, rc_bits, base, heap, dst, val)
}

/// The bytes of a string operand, readable while the heap changes: `shared`
/// gets a second handle on a heap string, so no bytes are copied.
#[inline(always)]
fn detached_bytes<'a>(
    val: VmVal,
    heap: &VmHeap,
    shared: &'a mut Option<PhpString>,
    small: &'a mut [u8; 5],
) -> Option<&'a [u8]> {
    if let Some(interned) = val.as_interned() {
        return Some(interned.as_bytes());
    }
    if val.is_small_str() {
        let (bytes, len) = val.small_str_bytes();
        *small = bytes;
        return Some(&small[..len]);
    }
    let text = heap.as_php_string(val)?;
    Some(shared.insert(text.clone()).as_bytes())
}

/// `$local .= $src` in-place for plain non-reference strings.
#[inline(never)]
pub(crate) fn assign_concat_plain(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    local: Reg,
    src: Reg,
) -> ScalarStep {
    let (Some(&target_v), Some(&source_v)) = (slots.get(local.index()), slots.get(src.index()))
    else {
        return ScalarStep::Fallback;
    };
    if !target_v.is_any_string() || !source_v.is_any_string() {
        return ScalarStep::Fallback;
    }
    let (mut shared, mut rbuf) = (None, [0u8; 5]);
    let rb = detached_bytes(source_v, heap, &mut shared, &mut rbuf).expect("checked string");
    let right_empty = rb.is_empty();
    let mut lbuf = [0u8; 5];
    let left_empty = heap
        .str_bytes(target_v, &mut lbuf)
        .expect("checked string")
        .is_empty();
    if left_empty {
        heap.inc_ref(source_v);
        let _ = store_val::<false, _>(slots, rc_bits, base, heap, local, source_v);
        return ScalarStep::Complete;
    }
    if right_empty {
        return ScalarStep::Complete;
    }
    let mut slot_val = target_v;
    let s = heap.make_string_mut(&mut slot_val).expect("checked string");
    s.push_bytes(rb);
    if slot_val != target_v {
        slots[local.index()] = slot_val;
        if slot_val.is_rc() && !target_v.is_rc() {
            set_rc_bit_slice(rc_bits, base + local.index(), true);
        }
    }
    ScalarStep::Complete
}

/// Appends a string to a `Value` (kept for general/slow VM callers).
pub(crate) fn assign_concat_strings(target: &mut Value, source: &Value) -> bool {
    let (Some(left), Some(right)) = (target.as_str_bytes(), source.as_str_bytes()) else {
        return false;
    };
    if left.is_empty() {
        *target = source.clone();
    } else if !right.is_empty() {
        if let Value::String(text) = target {
            text.push_bytes(right);
        } else {
            *target = Value::String(PhpString::concat(left, right));
        }
    }
    true
}

/// `Binary Concat` whose result replaces its left operand (`$r = $r . $x`).
pub(crate) fn concat_in_place(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    target: Reg,
    operand: Reg,
) -> bool {
    if target == operand {
        return false;
    }
    let (Some(&target_v), Some(&op_v)) = (slots.get(target.index()), slots.get(operand.index()))
    else {
        return false;
    };
    if !target_v.is_any_string() {
        return false;
    }
    let mut lbuf = [0u8; 5];
    let left_len = heap
        .str_bytes(target_v, &mut lbuf)
        .expect("checked string")
        .len();
    if left_len == 0 {
        let replacement = if let Some(i) = heap.as_int(op_v) {
            let digits = phera_value::integer_digits(i);
            heap.from_bytes(&digits.0[digits.1..])
        } else if op_v.is_any_string() {
            heap.inc_ref(op_v);
            op_v
        } else {
            return false;
        };
        let _ = store_val::<false, _>(slots, rc_bits, base, heap, target, replacement);
        return true;
    }
    // Extract the right-hand bytes without keeping a borrow on `heap`.
    let (mut shared, mut rbuf) = (None, [0u8; 5]);
    let digits;
    let more_slice: &[u8] = if let Some(bytes) = detached_bytes(op_v, heap, &mut shared, &mut rbuf)
    {
        bytes
    } else if let Some(i) = heap.as_int(op_v) {
        digits = phera_value::integer_digits(i);
        &digits.0[digits.1..]
    } else {
        return false;
    };
    if more_slice.is_empty() {
        return true;
    }
    let mut slot_val = target_v;
    if slot_val.is_str_handle() {
        let s = heap.make_string_mut(&mut slot_val).expect("checked string");
        s.append_growing(more_slice);
    } else {
        let mut lbuf2 = [0u8; 5];
        let lb = heap
            .str_bytes(target_v, &mut lbuf2)
            .expect("checked string");
        let combined = PhpString::concat_growing(lb, more_slice);
        slot_val = heap.alloc_str(combined);
    }
    if slot_val != target_v {
        slots[target.index()] = slot_val;
        if slot_val.is_rc() && !target_v.is_rc() {
            set_rc_bit_slice(rc_bits, base + target.index(), true);
        }
    }
    true
}

/// `ArraySet`: `$array[$key] = $src` during array literal construction.
#[inline(never)]
pub(crate) fn array_set(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    array: Reg,
    key: Reg,
    src: Reg,
) -> ScalarStep {
    let (Some(&arr_v), Some(&key_v), Some(&src_v)) = (
        slots.get(array.index()),
        slots.get(key.index()),
        slots.get(src.index()),
    ) else {
        return ScalarStep::Fallback;
    };
    if !arr_v.is_any_array() || src_v.is_undef() {
        return ScalarStep::Fallback;
    }
    let array_key = if let Some(i) = heap.as_int(key_v) {
        ArrayKey::Int(i)
    } else if let Some(s) = key_v.as_interned() {
        s.to_array_key()
    } else if key_v.is_small_str() {
        let (buf, len) = key_v.small_str_bytes();
        ArrayKey::from_string(PhpString::from(&buf[..len]))
    } else if let Some(s) = heap.as_php_string(key_v) {
        ArrayKey::from_string(s.clone())
    } else {
        return ScalarStep::Fallback;
    };
    let Some(value) = heap.to_value_deref(src_v) else {
        return ScalarStep::Fallback;
    };
    let mut slot_val = arr_v;
    let arr = heap.make_array_mut(&mut slot_val).expect("checked array");
    arr.insert(array_key, value);
    if slot_val != arr_v {
        slots[array.index()] = slot_val;
        if slot_val.is_rc() && !arr_v.is_rc() {
            set_rc_bit_slice(rc_bits, base + array.index(), true);
        }
    }
    ScalarStep::Complete
}

/// `ArrayPush`: `$array[] = $src` during array literal construction.
#[inline(never)]
pub(crate) fn array_push(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    array: Reg,
    src: Reg,
) -> ScalarStep {
    let (Some(&arr_v), Some(&src_v)) = (slots.get(array.index()), slots.get(src.index())) else {
        return ScalarStep::Fallback;
    };
    if !arr_v.is_any_array() || src_v.is_undef() {
        return ScalarStep::Fallback;
    }
    let Some(value) = heap.to_value_deref(src_v) else {
        return ScalarStep::Fallback;
    };
    let mut slot_val = arr_v;
    let arr = heap.make_array_mut(&mut slot_val).expect("checked array");
    let pushed = arr.push(value).is_ok();
    if slot_val != arr_v {
        slots[array.index()] = slot_val;
        if slot_val.is_rc() && !arr_v.is_rc() {
            set_rc_bit_slice(rc_bits, base + array.index(), true);
        }
    }
    // After the write-back: see `AppendLocal` in `crate::fast`.
    if pushed {
        ScalarStep::Complete
    } else {
        ScalarStep::Fallback
    }
}

/// `array_key_exists($key, $array)` on `Value`s (kept for AOT/legacy callers).
#[inline]
pub(crate) fn key_exists(key: &Value, array: &Value) -> Option<bool> {
    let Value::Array(array) = array else {
        return None;
    };
    Some(match key {
        Value::Int(integer) => array.get_int(*integer).is_some(),
        Value::Bool(boolean) => array.get_int(i64::from(*boolean)).is_some(),
        Value::InternedStr(string) => array.contains_interned(string),
        Value::String(string) => array.get_str(string).is_some(),
        _ => return None,
    })
}

/// `ArrayKeyExists`: `array_key_exists($key, $array)` directly on `VmVal`.
#[inline(always)]
pub(crate) fn array_key_exists<const GUARDED: bool>(
    slots: &mut [VmVal],
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    dst: Reg,
    key: Reg,
    array: Reg,
) -> ScalarStep {
    let (Some(&key_v), Some(&arr_v)) = (slots.get(key.index()), slots.get(array.index())) else {
        return ScalarStep::Fallback;
    };
    if key_v.is_undef() || arr_v.is_undef() {
        return ScalarStep::Fallback;
    }
    let found = if !key_v.is_ref_handle() && !arr_v.is_ref_handle() {
        let Some(arr) = heap.as_array(arr_v) else {
            return ScalarStep::Fallback;
        };
        if let Some(i) = heap.as_int(key_v) {
            arr.get_int(i).is_some()
        } else if let Some(b) = key_v.as_bool() {
            arr.get_int(i64::from(b)).is_some()
        } else if let Some(s) = key_v.as_interned() {
            arr.contains_interned(s)
        } else if key_v.is_small_str() {
            let (buf, len) = key_v.small_str_bytes();
            arr.get_str(&PhpString::from(&buf[..len])).is_some()
        } else if let Some(s) = heap.as_php_string(key_v) {
            arr.get_str(s).is_some()
        } else {
            return ScalarStep::Fallback;
        }
    } else {
        let (Some(k), Some(a)) = (heap.to_value_deref(key_v), heap.to_value_deref(arr_v)) else {
            return ScalarStep::Fallback;
        };
        match key_exists(&k, &a) {
            Some(found) => found,
            None => return ScalarStep::Fallback,
        }
    };
    store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, dst, VmVal::from_bool(found))
}

/// `JumpIfNull` (`when_null`) or `JumpIfNotNull`. An unset register falls
/// back: the general handler reads it as null, warning when it is a named
/// local, as in PHP for `$undef === null` (a `??` always tests a register a
/// quiet read filled).
#[inline(always)]
fn jump_on_null(
    slots: &[VmVal],
    heap: &VmHeap,
    register: Reg,
    target: Target,
    when_null: bool,
    ip: &mut usize,
) -> ScalarStep {
    let Some(&val) = slots.get(register.index()) else {
        return ScalarStep::Fallback;
    };
    if val.is_undef() {
        return ScalarStep::Fallback;
    }
    let is_null = match heap.as_ref_cell(val) {
        Some(cell) => cell.borrow().is_null(),
        None => val.is_null(),
    };
    if is_null == when_null {
        *ip = target.index();
    }
    ScalarStep::Complete
}

/// `$array[$key]` or `$string[$int_index]` directly on `VmVal` + `VmHeap`.
#[inline(never)]
pub(crate) fn array_element_vm(
    slots: &[VmVal],
    heap: &mut VmHeap,
    base: Reg,
    index: Reg,
    mode: FetchMode,
) -> Option<VmVal> {
    let quiet = match mode {
        FetchMode::Read | FetchMode::Destructure => false,
        FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty => true,
    };
    let key_v = *slots.get(index.index())?;
    if !key_v.is_any_int() && !key_v.is_any_string() {
        return None;
    }
    let base_v = *slots.get(base.index())?;
    if base_v.is_any_array() {
        let arr = heap.as_array(base_v)?;
        let found = array_lookup_key_vm(arr, key_v, heap, quiet)?;
        return Some(heap.from_value(found));
    }
    if let Some(cell) = heap.as_ref_cell(base_v) {
        let cell = cell.clone();
        let borrowed = cell.try_borrow().ok()?;
        let found = match &*borrowed {
            Value::Array(arr) => array_lookup_key_vm(arr, key_v, heap, quiet)?,
            _ => return None,
        };
        drop(borrowed);
        return Some(heap.from_value(found));
    }
    if base_v.is_any_string() && mode != FetchMode::Destructure {
        let idx = heap.as_int(key_v)?;
        let mut sbuf = [0u8; 5];
        let bytes = heap.str_bytes(base_v, &mut sbuf)?;
        let from_start = if idx < 0 {
            (bytes.len() as i64).checked_add(idx)?
        } else {
            idx
        };
        return match usize::try_from(from_start)
            .ok()
            .and_then(|pos| bytes.get(pos))
        {
            Some(&byte) => Some(VmVal::from_interned(phera_value::InternedStr::byte(byte))),
            None if quiet => Some(VmVal::NULL),
            None => None,
        };
    }
    if (base_v.is_undef() || base_v.is_null()) && quiet {
        return Some(VmVal::NULL);
    }
    None
}

#[inline(always)]
fn array_lookup_key_vm(
    array: &PhpArray,
    key_v: VmVal,
    heap: &VmHeap,
    quiet: bool,
) -> Option<Value> {
    let found = if let Some(i) = heap.as_int(key_v) {
        array.get_int(i)
    } else if let Some(s) = key_v.as_interned() {
        array.get_interned(s)
    } else if key_v.is_small_str() {
        let (buf, len) = key_v.small_str_bytes();
        array.get_str(&PhpString::from(&buf[..len]))
    } else {
        let s = heap.as_php_string(key_v)?;
        array.get_str(s)
    };
    match found {
        Some(value) => Some(crate::fast::duplicate(&value.deref())),
        None if quiet => Some(Value::Null),
        None => None,
    }
}

/// Whether a `Value` is handled by the value layer alone.
#[inline(always)]
fn is_plain(value: &Value) -> bool {
    matches!(
        value,
        Value::Null
            | Value::Bool(_)
            | Value::Int(_)
            | Value::Float(_)
            | Value::InternedStr(_)
            | Value::String(_)
    )
}

/// A binary operator on `Value`s without diagnostics.
#[inline(always)]
pub(crate) fn plain_binary(op: BinaryOp, left: &Value, right: &Value) -> Option<Value> {
    match op {
        BinaryOp::Identical | BinaryOp::NotIdentical | BinaryOp::Equal | BinaryOp::NotEqual => {
            if let Some(equal) = simple_comparison(op, left, right) {
                return Some(Value::Bool(equal));
            }
        }
        // Strings and integers convert without a diagnostic or the
        // `precision` setting; anything else goes through `quiet_binary`.
        BinaryOp::Concat
            if matches!(
                left,
                Value::String(_) | Value::InternedStr(_) | Value::Int(_)
            ) && matches!(
                right,
                Value::String(_) | Value::InternedStr(_) | Value::Int(_)
            ) =>
        {
            return phera_value::concat(left, right, &mut phera_value::NoDiagnostics).ok();
        }
        _ => {}
    }
    numeric_or_quiet_binary(op, left, right)
}

/// An integer or float operator, or else the general operator with a
/// silent sink.
#[inline(always)]
fn numeric_or_quiet_binary(op: BinaryOp, left: &Value, right: &Value) -> Option<Value> {
    if let Some(value) = crate::operators::fast_numeric_binary(op, left, right) {
        return Some(value);
    }
    quiet_binary(op, left, right)
}

/// A binary operator on two plain values, if it raises nothing.
pub(crate) fn quiet_binary(operator: BinaryOp, left: &Value, right: &Value) -> Option<Value> {
    // Identity runs no PHP code on any operands: objects are compared by
    // identity, arrays element by element with `===`.
    let identity = matches!(operator, BinaryOp::Identical | BinaryOp::NotIdentical);
    if !identity && (!is_plain(left) || !is_plain(right)) {
        return None;
    }
    let mut sink = Silent::default();
    let value = crate::ops::binary(operator, left, right, &mut sink).ok()?;
    sink.quiet().then_some(value)
}

/// A unary operator on a plain value, if it raises nothing. `!` takes an
/// array too: it only asks whether the array is empty.
pub(crate) fn quiet_unary(operator: UnaryOp, value: &Value) -> Option<Value> {
    if operator == UnaryOp::Not && matches!(value, Value::Array(_)) {
        return Some(Value::Bool(!to_bool(value)));
    }
    if !is_plain(value) {
        return None;
    }
    let mut sink = Silent::default();
    let value = crate::ops::unary(operator, value, &mut sink).ok()?;
    sink.quiet().then_some(value)
}

/// A diagnostics sink that only remembers whether anything was raised, or
/// whether the answer depended on the `precision` setting.
#[derive(Default)]
struct Silent {
    raised: Cell<bool>,
}

impl Silent {
    fn quiet(&self) -> bool {
        !self.raised.get()
    }
}

impl Diagnostics for Silent {
    fn float_precision(&self) -> i32 {
        self.raised.set(true);
        14
    }

    fn warning(&mut self, _message: String) {
        self.raised.set(true);
    }

    fn notice(&mut self, _message: String) {
        self.raised.set(true);
    }

    fn deprecated(&mut self, _message: String) {
        self.raised.set(true);
    }
}

/// Decide strict comparisons directly on borrowed leaves. Different
/// arrays still need recursive comparison. Loose string equality can only
/// compare bytes directly when at least one operand cannot be numeric.
#[inline(always)]
fn simple_comparison(op: BinaryOp, left: &Value, right: &Value) -> Option<bool> {
    let equal = match op {
        BinaryOp::Identical | BinaryOp::NotIdentical => {
            return phera_value::try_identical_leaf(left, right)
                .map(|same| same == (op == BinaryOp::Identical));
        }
        BinaryOp::Equal => true,
        BinaryOp::NotEqual => false,
        _ => return None,
    };
    match (left, right) {
        (Value::Null, Value::Null) => return Some(equal),
        (Value::Bool(a), Value::Bool(b)) => return Some((a == b) == equal),
        (Value::Int(a), Value::Int(b)) => return Some((a == b) == equal),
        _ => {}
    }
    let (left, right) = (left.str_ref()?, right.str_ref()?);
    if matches!((left, right), (StrRef::Interned(a), StrRef::Interned(b)) if std::ptr::eq(a, b)) {
        return Some(equal);
    }
    if may_be_numeric(left.as_bytes()) && may_be_numeric(right.as_bytes()) {
        return None;
    }
    Some((left == right) == equal)
}

/// Whether a string could be numeric: a numeric string starts with
/// whitespace, a sign, a dot or a digit. An empty string is not numeric.
#[inline(always)]
fn may_be_numeric(bytes: &[u8]) -> bool {
    matches!(
        bytes.first(),
        Some(b'0'..=b'9' | b'+' | b'-' | b'.' | b' ' | b'\t' | b'\n' | b'\r' | b'\x0b' | b'\x0c')
    )
}

/// Run a comparison in the value tier and jump when its truthiness equals `when`.
#[inline(always)]
fn branch_on_binary_vm(
    op: BinaryOp,
    left_v: VmVal,
    right_v: VmVal,
    heap: &VmHeap,
    target: Target,
    when: bool,
    ip: &mut usize,
) -> ScalarStep {
    if !left_v.is_ref_handle() && !right_v.is_ref_handle() {
        if let Some(holds) = string_comparison_vm(op, left_v, right_v, heap) {
            if holds == when {
                *ip = target.index();
            }
            return ScalarStep::Complete;
        }
        if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
            && let Some(same) = left_v.fast_scalar_identical(right_v)
        {
            let holds = if op == BinaryOp::Identical {
                same
            } else {
                !same
            };
            if holds == when {
                *ip = target.index();
            }
            return ScalarStep::Complete;
        }
    }
    match condition_through_values(op, left_v, right_v, heap) {
        Some(holds) => {
            if holds == when {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        None => ScalarStep::Fallback,
    }
}

/// [`binary_condition`] of two registers.
#[inline(never)]
fn condition_through_values(
    op: BinaryOp,
    left: VmVal,
    right: VmVal,
    heap: &VmHeap,
) -> Option<bool> {
    let (mut left_scratch, mut right_scratch) = (Value::Null, Value::Null);
    if let (Some(left), Some(right)) = (
        heap.borrow_plain(left, &mut left_scratch),
        heap.borrow_plain(right, &mut right_scratch),
    ) {
        return binary_condition(op, left, right);
    }
    binary_condition(
        op,
        &heap.to_value_deref(left)?,
        &heap.to_value_deref(right)?,
    )
}

/// Whether `left <op> right` holds, for a comparison the value tier
/// decides without a diagnostic; `None` for the general handler.
#[inline(always)]
pub(crate) fn binary_condition(op: BinaryOp, left: &Value, right: &Value) -> Option<bool> {
    if let Some(holds) = simple_comparison(op, left, right) {
        return Some(holds);
    }
    numeric_or_quiet_binary(op, left, right).map(|value| to_bool(&value))
}
