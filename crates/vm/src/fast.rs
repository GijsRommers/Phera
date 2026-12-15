//! Execute scalar instructions directly on `Copy` 8-byte `VmVal(u64)` windows
//! with zero `drop_in_place::<Value>` and zero unwind landing pads.

use phera_bytecode::{BinaryOp, IncDec, Instruction, Reg, RegisterSet, Target};
use phera_value::Value;

use crate::calls::registers::{Slots, set_rc_bit_slice};
use crate::vm_heap::VmHeap;
use crate::vm_val::VmVal;

/// A fast instruction either completes or delegates PHP coercion to the slow handler.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScalarStep {
    Complete,
    /// Complete, in the guarded loop, and the write dropped the last slab
    /// handle on an array, object, resource or PHP reference: a destructor
    /// may now be waiting, which the loop asks about before the next
    /// instruction.
    Released,
    Fallback,
}

/// The inline 48-bit integer in a register, if that is what it holds.
#[inline(always)]
fn i48_at<S: Slots + ?Sized>(slots: &S, register: Reg) -> Option<i64> {
    slots.get_val(register)?.as_i48()
}

/// A copy of a `Value` read by a non-VmVal helper (kept for cold/legacy callers).
#[inline(always)]
pub(crate) fn duplicate(value: &Value) -> Value {
    match value {
        Value::Null => Value::Null,
        Value::Bool(boolean) => Value::Bool(*boolean),
        Value::Int(integer) => Value::Int(*integer),
        Value::Float(float) => Value::Float(*float),
        Value::InternedStr(string) => Value::InternedStr(string),
        Value::String(string) => Value::String(string.clone()),
        Value::Array(array) => Value::Array(array.clone()),
        Value::Object(object) => Value::Object(object.clone()),
        Value::Resource(resource) => Value::Resource(resource.clone()),
        Value::Reference(cell) => Value::Reference(cell.clone()),
    }
}

/// Cold out-of-line release when overwriting or clearing a refcounted `VmVal`
/// with a non-RC `VmVal`. Keeps the hot scalar loop completely free of slab
/// `dec_ref` and `Drop` code!
#[cold]
#[inline(never)]
pub(crate) fn clear_and_release<const GUARDED: bool>(
    rc_bits: &mut [u64],
    abs_idx: usize,
    heap: &mut VmHeap,
    old: VmVal,
) -> ScalarStep {
    set_rc_bit_slice(rc_bits, abs_idx, false);
    let freed = heap.dec_ref_rc(old);
    if GUARDED && freed {
        ScalarStep::Released
    } else {
        ScalarStep::Complete
    }
}

/// Cold out-of-line release when overwriting an RC `VmVal` with another RC `VmVal`.
#[cold]
#[inline(never)]
pub(crate) fn release_rc_old<const GUARDED: bool>(heap: &mut VmHeap, old: VmVal) -> ScalarStep {
    let freed = heap.dec_ref_rc(old);
    if GUARDED && freed {
        ScalarStep::Released
    } else {
        ScalarStep::Complete
    }
}

/// Stores a KNOWN non-RC `VmVal` (`UNDEF`, `NULL`, `BOOL`, `INT48`, `FLOAT`,
/// `EMPTY_ARR`, `INTERNED`, `SMALLSTR`) into `register`.
///
/// Hot path (non-RC over non-RC): 4 machine instructions, zero `rc_bits` write,
/// zero drop glue, zero unwind pads!
#[inline(always)]
pub(crate) fn store_non_rc<const GUARDED: bool, S: Slots + ?Sized>(
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    register: Reg,
    val: VmVal,
) -> ScalarStep {
    debug_assert!(!val.is_rc());
    let Some(idx) = slots.reg_index(register) else {
        return ScalarStep::Fallback;
    };
    let slot = slots.get_val_mut(register).expect("checked index");
    let old = *slot;
    *slot = val;
    if old.is_rc() {
        return clear_and_release::<GUARDED>(rc_bits, base + idx, heap, old);
    }
    ScalarStep::Complete
}

/// Stores any `VmVal` (RC or non-RC) into `register`, maintaining `rc_bits` and
/// decrementing any previous RC occupant.
#[inline(always)]
pub(crate) fn store_val<const GUARDED: bool, S: Slots + ?Sized>(
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    register: Reg,
    val: VmVal,
) -> ScalarStep {
    let Some(idx) = slots.reg_index(register) else {
        return ScalarStep::Fallback;
    };
    let slot = slots.get_val_mut(register).expect("checked index");
    let old = *slot;
    *slot = val;
    if val.is_rc() {
        if !old.is_rc() {
            set_rc_bit_slice(rc_bits, base + idx, true);
        }
        if old.is_rc() {
            return release_rc_old::<GUARDED>(heap, old);
        }
    } else if old.is_rc() {
        return clear_and_release::<GUARDED>(rc_bits, base + idx, heap, old);
    }
    ScalarStep::Complete
}

/// Stores an `i64` into `register` (inline `INT48` fast path; boxed int fallback).
#[inline(always)]
pub(crate) fn store_integer<const GUARDED: bool, S: Slots + ?Sized>(
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    register: Reg,
    integer: i64,
) -> ScalarStep {
    match VmVal::from_i48(integer) {
        Some(v) => store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, register, v),
        None => {
            let v = heap.alloc_boxed_int(integer);
            store_val::<GUARDED, _>(slots, rc_bits, base, heap, register, v)
        }
    }
}

/// Stores a `Value` into `register` by converting into `VmVal`.
#[inline(always)]
pub(crate) fn store_value<const GUARDED: bool, S: Slots + ?Sized>(
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    register: Reg,
    value: Value,
) -> ScalarStep {
    let val = heap.from_value(value);
    store_val::<GUARDED, _>(slots, rc_bits, base, heap, register, val)
}

/// Whether dropping `slot` could free an object (for `Option<Value>` callers).
#[inline(always)]
pub(crate) fn frees_on_drop(slot: &Option<Value>) -> bool {
    match slot {
        Some(Value::Array(array)) => std::rc::Rc::strong_count(array) == 1,
        Some(Value::Object(object)) => std::rc::Rc::strong_count(object) == 1,
        Some(Value::Resource(resource)) => std::rc::Rc::strong_count(resource) == 1,
        Some(Value::Reference(cell)) => std::rc::Rc::strong_count(cell) == 1,
        _ => false,
    }
}

/// Builtins with no coercion can read the `VmVal` local directly.
#[inline(never)]
pub(crate) fn builtin_step<const GUARDED: bool, S: Slots + ?Sized>(
    operation: phera_bytecode::BuiltinUnary,
    destination: Reg,
    source: Reg,
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
) -> ScalarStep {
    let Some(val) = slots.get_val(source) else {
        return ScalarStep::Fallback;
    };
    match crate::builtin_calls::builtin_vm_val(operation, val, heap) {
        Some(res) => store_val::<GUARDED, _>(slots, rc_bits, base, heap, destination, res),
        None => ScalarStep::Fallback,
    }
}

/// `+`, `-`, `*` and `%` on two integers, when the result is an integer,
/// and the bitwise operators and shifts through [`integer_bits`].
#[inline(always)]
pub(crate) fn integer_arithmetic(operator: BinaryOp, left: i64, right: i64) -> Option<i64> {
    match operator {
        BinaryOp::Add => left.checked_add(right),
        BinaryOp::Subtract => left.checked_sub(right),
        BinaryOp::Multiply => left.checked_mul(right),
        BinaryOp::Modulo if right == -1 => Some(0),
        BinaryOp::Modulo if right != 0 => Some(left % right),
        BinaryOp::BitwiseAnd
        | BinaryOp::BitwiseOr
        | BinaryOp::BitwiseXor
        | BinaryOp::ShiftLeft
        | BinaryOp::ShiftRight => integer_bits(operator, left, right),
        _ => None,
    }
}

/// `&`, `|`, `^`, `<<` and `>>` on two integers.
#[inline(never)]
fn integer_bits(operator: BinaryOp, left: i64, right: i64) -> Option<i64> {
    match operator {
        BinaryOp::BitwiseAnd => Some(left & right),
        BinaryOp::BitwiseOr => Some(left | right),
        BinaryOp::BitwiseXor => Some(left ^ right),
        BinaryOp::ShiftLeft if right >= 0 => Some(
            u32::try_from(right)
                .ok()
                .and_then(|by| left.checked_shl(by))
                .unwrap_or(0),
        ),
        BinaryOp::ShiftRight if right >= 0 => Some(
            u32::try_from(right)
                .ok()
                .and_then(|by| left.checked_shr(by))
                .unwrap_or(if left < 0 { -1 } else { 0 }),
        ),
        _ => None,
    }
}

/// A binary operator on two integers: arithmetic gives an integer, a
/// comparison gives a boolean. Anything else falls back.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn integer_binary<const GUARDED: bool, S: Slots + ?Sized>(
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    operator: BinaryOp,
    destination: Reg,
    left: i64,
    right: i64,
) -> ScalarStep {
    if let Some(result) = integer_arithmetic(operator, left, right) {
        return store_integer::<GUARDED, _>(slots, rc_bits, base, heap, destination, result);
    }
    match integer_condition(operator, left, right) {
        Some(condition) => store_non_rc::<GUARDED, _>(
            slots,
            rc_bits,
            base,
            heap,
            destination,
            VmVal::from_bool(condition),
        ),
        None => ScalarStep::Fallback,
    }
}

/// Runs one simple instruction directly on the `VmVal` register window.
#[inline(always)]
pub(crate) fn scalar_step<const GUARDED: bool, S: Slots + ?Sized>(
    instruction: &Instruction,
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    ip: &mut usize,
) -> ScalarStep {
    scalar_step_with_reads::<GUARDED, _>(
        instruction,
        slots,
        rc_bits,
        base,
        heap,
        ip,
        || None,
        |_| None,
    )
}

/// Read the receiver and literals in the scalar opcode match. Decoding them
/// in a second match on every fallback adds another indirect branch to calls.
///
/// `receiver` lends the handle on `$this` that the caller's window owns.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn scalar_step_with_reads<'c, const GUARDED: bool, S: Slots + ?Sized>(
    instruction: &Instruction,
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    ip: &mut usize,
    receiver: impl FnOnce() -> Option<VmVal>,
    literal: impl FnOnce(phera_bytecode::ConstId) -> Option<&'c Value>,
) -> ScalarStep {
    match *instruction {
        Instruction::FetchThis { dst } | Instruction::ThisOrNull { dst } => {
            let Some(this) = receiver() else {
                return ScalarStep::Fallback;
            };
            heap.inc_ref(this);
            store_val::<GUARDED, _>(slots, rc_bits, base, heap, dst, this)
        }
        Instruction::LoadConst { dst, constant } => {
            let Some(value) = literal(constant) else {
                return ScalarStep::Fallback;
            };
            let value = heap.from_value_ref(value);
            store_val::<GUARDED, _>(slots, rc_bits, base, heap, dst, value)
        }
        Instruction::Nop => ScalarStep::Complete,
        Instruction::LoadInt { dst, value } => {
            store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, dst, VmVal::from_i32(value))
        }
        Instruction::LoadNull { dst } => {
            store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, dst, VmVal::NULL)
        }
        Instruction::LoadBool { dst, value } => {
            store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, dst, VmVal::from_bool(value))
        }
        Instruction::BuiltinUnary { op, dst, src }
        | Instruction::NamespacedBuiltin { op, dst, src } => {
            builtin_step::<GUARDED, _>(op, dst, src, slots, rc_bits, base, heap)
        }
        Instruction::Unary {
            op: phera_bytecode::UnaryOp::Negate,
            dst,
            src,
        } => {
            let Some(negative) = i48_at(slots, src).and_then(i64::checked_neg) else {
                return ScalarStep::Fallback;
            };
            store_integer::<GUARDED, _>(slots, rc_bits, base, heap, dst, negative)
        }
        Instruction::Move { dst, src } => {
            let Some(val) = slots.get_val(src) else {
                return ScalarStep::Fallback;
            };
            if val.is_undef() {
                return ScalarStep::Fallback;
            }
            if !val.is_rc() {
                return store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, dst, val);
            }
            let copy = heap.duplicate_deref(val);
            store_val::<GUARDED, _>(slots, rc_bits, base, heap, dst, copy)
        }
        Instruction::Assign { local, src } => {
            let Some(dst_old) = slots.get_val(local) else {
                return ScalarStep::Fallback;
            };
            if dst_old.is_ref_handle() {
                return ScalarStep::Fallback;
            }
            let Some(val) = slots.get_val(src) else {
                return ScalarStep::Fallback;
            };
            if val.is_undef() {
                return ScalarStep::Fallback;
            }
            if !val.is_rc() {
                return store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, local, val);
            }
            let copy = heap.duplicate_deref(val);
            store_val::<GUARDED, _>(slots, rc_bits, base, heap, local, copy)
        }
        // A temporary read once moves into the local: no copy now, and no
        // release by a `Clear` later. A reference in either takes the
        // general path, as `Assign` does.
        Instruction::AssignTake { local, src } => {
            let (Some(dst_old), Some(val)) = (slots.get_val(local), slots.get_val(src)) else {
                return ScalarStep::Fallback;
            };
            if dst_old.is_ref_handle() || val.is_undef() || val.is_ref_handle() {
                return ScalarStep::Fallback;
            }
            let src_idx = slots.reg_index(src).expect("checked src");
            *slots.get_val_mut(src).expect("checked src") = VmVal::UNDEF;
            if val.is_rc() {
                set_rc_bit_slice(rc_bits, base + src_idx, false);
            }
            store_val::<GUARDED, _>(slots, rc_bits, base, heap, local, val)
        }
        Instruction::AppendLocal { local, src } => {
            let Some(val) = slots.get_val(src) else {
                return ScalarStep::Fallback;
            };
            if val.is_undef() {
                return ScalarStep::Fallback;
            }
            let Some(local_idx) = slots.reg_index(local) else {
                return ScalarStep::Fallback;
            };
            let local_val = slots.get_val(local).expect("checked local");
            if !local_val.is_any_array() {
                return ScalarStep::Fallback;
            }
            let Some(value) = heap.to_value_deref(val) else {
                return ScalarStep::Fallback;
            };
            let mut slot_val = local_val;
            let Some(arr) = heap.make_array_mut(&mut slot_val) else {
                return ScalarStep::Fallback;
            };
            let pushed = arr.push(value).is_ok();
            if slot_val != local_val {
                *slots.get_val_mut(local).expect("checked local") = slot_val;
                if slot_val.is_rc() && !local_val.is_rc() {
                    set_rc_bit_slice(rc_bits, base + local_idx, true);
                }
            }
            // Only after the separated array is in the register, which gave up
            // its share of the old one: the general handler throws.
            if pushed {
                ScalarStep::Complete
            } else {
                ScalarStep::Fallback
            }
        }
        Instruction::BinaryIntBranch {
            op,
            lhs,
            rhs,
            target,
        } => binary_int_branch_step::<false, _>(slots, op, lhs, rhs, target, ip),
        Instruction::BinaryIntBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => binary_int_branch_step::<true, _>(slots, op, lhs, rhs, target, ip),
        Instruction::BinaryInt { op, dst, lhs, rhs } => {
            let Some(left) = i48_at(slots, lhs) else {
                return ScalarStep::Fallback;
            };
            integer_binary::<GUARDED, _>(slots, rc_bits, base, heap, op, dst, left, i64::from(rhs))
        }
        Instruction::Binary { op, dst, lhs, rhs } => {
            let (Some(left_v), Some(right_v)) = (slots.get_val(lhs), slots.get_val(rhs)) else {
                return ScalarStep::Fallback;
            };
            if let (Some(left), Some(right)) = (left_v.as_i48(), right_v.as_i48()) {
                return integer_binary::<GUARDED, _>(
                    slots, rc_bits, base, heap, op, dst, left, right,
                );
            }
            if left_v.is_float() && right_v.is_float() {
                return match float_binary(op, left_v.f64_unchecked(), right_v.f64_unchecked()) {
                    Some(v) => store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, dst, v),
                    None => ScalarStep::Fallback,
                };
            }
            ScalarStep::Fallback
        }
        Instruction::BinaryBranch {
            op,
            lhs,
            rhs,
            target,
        } => binary_branch_step::<false, _>(slots, heap, op, lhs, rhs, target, ip),
        Instruction::BinaryBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => binary_branch_step::<true, _>(slots, heap, op, lhs, rhs, target, ip),
        Instruction::AssignOp { op, local, src } | Instruction::AssignOpTake { op, local, src } => {
            let (Some(left_v), Some(right_v)) = (slots.get_val(local), slots.get_val(src)) else {
                return ScalarStep::Fallback;
            };
            if let (Some(left), Some(right)) = (left_v.as_i48(), right_v.as_i48()) {
                let Some(result) = integer_arithmetic(op, left, right) else {
                    return ScalarStep::Fallback;
                };
                if let Some(encoded) = VmVal::from_i48(result) {
                    // Already i48 -> i48: zero RC traffic!
                    *slots.get_val_mut(local).expect("checked local") = encoded;
                    return ScalarStep::Complete;
                }
                let boxed = heap.alloc_boxed_int(result);
                return store_val::<GUARDED, _>(slots, rc_bits, base, heap, local, boxed);
            }
            if left_v.is_float() && right_v.is_float() {
                let l = left_v.f64_unchecked();
                let r = right_v.f64_unchecked();
                let result = match op {
                    BinaryOp::Add => l + r,
                    BinaryOp::Subtract => l - r,
                    BinaryOp::Multiply => l * r,
                    _ => return ScalarStep::Fallback,
                };
                *slots.get_val_mut(local).expect("checked local") = VmVal::from_f64(result);
                return ScalarStep::Complete;
            }
            ScalarStep::Fallback
        }
        Instruction::IncLocalJump {
            local,
            delta,
            target,
        } => {
            let Some(slot) = slots.get_val_mut(local) else {
                return ScalarStep::Fallback;
            };
            let Some(cur) = slot.as_i48() else {
                return ScalarStep::Fallback;
            };
            let Some(next) = cur.checked_add(i64::from(delta)) else {
                return ScalarStep::Fallback;
            };
            let Some(encoded) = VmVal::from_i48(next) else {
                return ScalarStep::Fallback;
            };
            *slot = encoded;
            *ip = target.index();
            ScalarStep::Complete
        }
        Instruction::IncDecLocal { mode, dst, local } => {
            let Some(cur) = i48_at(slots, local) else {
                return ScalarStep::Fallback;
            };
            let step = match mode {
                IncDec::PreIncrement | IncDec::PostIncrement => 1,
                IncDec::PreDecrement | IncDec::PostDecrement => -1,
            };
            let Some(new) = cur.checked_add(step) else {
                return ScalarStep::Fallback;
            };
            let Some(new_val) = VmVal::from_i48(new) else {
                return ScalarStep::Fallback;
            };
            let result_val = match mode {
                IncDec::PostIncrement | IncDec::PostDecrement => VmVal::from_i48(cur).unwrap(),
                IncDec::PreIncrement | IncDec::PreDecrement => new_val,
            };
            *slots.get_val_mut(local).expect("checked local") = new_val;
            store_non_rc::<false, _>(slots, rc_bits, base, heap, dst, result_val)
        }
        Instruction::Jump { target } => {
            *ip = target.index();
            ScalarStep::Complete
        }
        Instruction::JumpIf { condition, target }
        | Instruction::JumpIfNot { condition, target } => {
            let Some(val) = slots.get_val(condition) else {
                return ScalarStep::Fallback;
            };
            if val.is_undef() {
                return ScalarStep::Fallback;
            }
            let truthy = if let Some(b) = val.as_bool() {
                b
            } else {
                heap.is_truthy(val)
            };
            if truthy == matches!(instruction, Instruction::JumpIf { .. }) {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        Instruction::JumpIfNull { value, target }
        | Instruction::JumpIfNotNull { value, target } => {
            let Some(val) = slots.get_val(value) else {
                return ScalarStep::Fallback;
            };
            if val.is_undef() {
                return ScalarStep::Fallback;
            }
            let is_null = if val.is_null() {
                true
            } else if val.is_ref_handle() {
                heap.refs.get(val.handle()).borrow().is_null()
            } else {
                false
            };
            if is_null == matches!(instruction, Instruction::JumpIfNull { .. }) {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        Instruction::UnsetLocal { local } => {
            let Some(val) = slots.get_val(local) else {
                return ScalarStep::Fallback;
            };
            if val.is_any_array() || val.is_obj_handle() || val.is_ref_handle() {
                return ScalarStep::Fallback;
            }
            store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, local, VmVal::UNDEF)
        }
        Instruction::Clear { reg: register } => {
            store_non_rc::<GUARDED, _>(slots, rc_bits, base, heap, register, VmVal::UNDEF)
        }
        Instruction::ClearSet { registers } if S::RUNS_CLEAR_SETS => {
            clear_set::<GUARDED, _>(registers, slots, rc_bits, base, heap, ip)
        }
        _ => ScalarStep::Fallback,
    }
}

/// `ClearSet`, as its `Clear`s one after another.
#[inline(always)]
pub(crate) fn clear_set<const GUARDED: bool, S: Slots + ?Sized>(
    registers: RegisterSet,
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    ip: &mut usize,
) -> ScalarStep {
    let mut step = ScalarStep::Complete;
    let mut register = registers.first;
    let mut others = registers.others;
    loop {
        let Some(val) = slots.get_val(register) else {
            return ScalarStep::Fallback;
        };
        if GUARDED && val.may_queue_destructor() {
            if step == ScalarStep::Released {
                *ip -= 1;
                return step;
            }
            step = store_non_rc::<true, _>(slots, rc_bits, base, heap, register, VmVal::UNDEF);
        } else {
            let _ = store_non_rc::<false, _>(slots, rc_bits, base, heap, register, VmVal::UNDEF);
        }
        if others == 0 {
            return step;
        }
        let offset = others.trailing_zeros() as u16;
        // Drops the lowest set bit.
        others &= others - 1;
        register = Reg(registers.first.0 + 1 + offset);
    }
}

/// Integer comparisons returning a boolean.
#[inline(always)]
pub(crate) fn integer_condition(operator: BinaryOp, left: i64, right: i64) -> Option<bool> {
    Some(match operator {
        BinaryOp::Less => left < right,
        BinaryOp::LessEqual => left <= right,
        BinaryOp::Greater => left > right,
        BinaryOp::GreaterEqual => left >= right,
        BinaryOp::Equal | BinaryOp::Identical => left == right,
        BinaryOp::NotEqual | BinaryOp::NotIdentical => left != right,
        _ => return None,
    })
}

/// Float arithmetic and ordered comparisons returning a non-RC `VmVal`.
#[inline(always)]
fn float_binary(operator: BinaryOp, left: f64, right: f64) -> Option<VmVal> {
    Some(match operator {
        BinaryOp::Add => VmVal::from_f64(left + right),
        BinaryOp::Subtract => VmVal::from_f64(left - right),
        BinaryOp::Multiply => VmVal::from_f64(left * right),
        BinaryOp::Less => VmVal::from_bool(left < right),
        BinaryOp::LessEqual => VmVal::from_bool(left <= right),
        BinaryOp::Greater => VmVal::from_bool(left > right),
        BinaryOp::GreaterEqual => VmVal::from_bool(left >= right),
        _ => return None,
    })
}

#[inline(always)]
fn float_condition(operator: BinaryOp, left: f64, right: f64) -> Option<bool> {
    Some(match operator {
        BinaryOp::Less => left < right,
        BinaryOp::LessEqual => left <= right,
        BinaryOp::Greater => left > right,
        BinaryOp::GreaterEqual => left >= right,
        _ => return None,
    })
}

/// Compare a register to an integer literal and branch. `WHEN` selects the
/// `BinaryIntBranch`/`BinaryIntBranchIf` pair, so each arm compiles like the
/// plain false case.
#[inline(always)]
fn binary_int_branch_step<const WHEN: bool, S: Slots + ?Sized>(
    slots: &S,
    op: BinaryOp,
    lhs: Reg,
    rhs: i32,
    target: Target,
    ip: &mut usize,
) -> ScalarStep {
    if let Some(left) = i48_at(slots, lhs)
        && let Some(condition) = integer_condition(op, left, i64::from(rhs))
    {
        if condition == WHEN {
            *ip = target.index();
        }
        return ScalarStep::Complete;
    }
    ScalarStep::Fallback
}

/// Compare two registers and branch on the result.
#[inline(always)]
fn binary_branch_step<const WHEN: bool, S: Slots + ?Sized>(
    slots: &S,
    heap: &VmHeap,
    op: BinaryOp,
    lhs: Reg,
    rhs: Reg,
    target: Target,
    ip: &mut usize,
) -> ScalarStep {
    let (Some(left_v), Some(right_v)) = (slots.get_val(lhs), slots.get_val(rhs)) else {
        return ScalarStep::Fallback;
    };
    if let (Some(left), Some(right)) = (left_v.as_i48(), right_v.as_i48())
        && let Some(condition) = integer_condition(op, left, right)
    {
        if condition == WHEN {
            *ip = target.index();
        }
        return ScalarStep::Complete;
    }
    if left_v.is_float()
        && right_v.is_float()
        && let Some(condition) =
            float_condition(op, left_v.f64_unchecked(), right_v.f64_unchecked())
    {
        if condition == WHEN {
            *ip = target.index();
        }
        return ScalarStep::Complete;
    }
    // Identity needs no coercion. References and distinct arrays can
    // still require a borrow or a recursive comparison in the value tier.
    if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
        && let Some(same) = identity_condition_vm(left_v, right_v, heap)
    {
        let condition = if op == BinaryOp::Identical {
            same
        } else {
            !same
        };
        if condition == WHEN {
            *ip = target.index();
        }
        return ScalarStep::Complete;
    }
    ScalarStep::Fallback
}

/// Shared by the interpreter and native branches. Keep the leaf type
/// dispatch out of the two inlined branch polarities.
#[inline(never)]
pub(crate) fn identity_condition_vm(left: VmVal, right: VmVal, heap: &VmHeap) -> Option<bool> {
    left.fast_scalar_identical(right)
        .or_else(|| heap.identical_leaf(left, right))
}

/// [`identity_condition_vm`] for two `Value`s.
#[inline(never)]
pub(crate) fn identity_condition(left: &Value, right: &Value) -> Option<bool> {
    phera_value::try_identical_leaf(left, right)
}

/// `AssignConst`: a copy of the file's literal into `local`. A reference
/// in the local takes the general path, as `Assign` does.
#[inline(always)]
pub(crate) fn assign_literal<const GUARDED: bool, S: Slots + ?Sized>(
    slots: &mut S,
    rc_bits: &mut [u64],
    base: usize,
    heap: &mut VmHeap,
    local: Reg,
    literal: &Value,
) -> ScalarStep {
    match slots.get_val(local) {
        Some(v) if !v.is_ref_handle() => {
            let val = heap.from_value_ref(literal);
            store_val::<GUARDED, _>(slots, rc_bits, base, heap, local, val)
        }
        _ => ScalarStep::Fallback,
    }
}

/// Fast integer-key array index read directly on `VmVal` + `VmHeap`.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub(crate) fn array_index_step<const GUARDED: bool, S: Slots + ?Sized>(
    destination: Reg,
    base_reg: Reg,
    index_reg: Reg,
    mode: phera_bytecode::FetchMode,
    slots: &mut S,
    rc_bits: &mut [u64],
    frame_base: usize,
    heap: &mut VmHeap,
) -> ScalarStep {
    let (Some(arr_v), Some(idx_v)) = (slots.get_val(base_reg), slots.get_val(index_reg)) else {
        return ScalarStep::Fallback;
    };
    // Keep quiet string reads on the path that fuses their null test.
    let Some(array) = heap.as_array(arr_v) else {
        return ScalarStep::Fallback;
    };
    let element = if let Some(index) = heap.as_int(idx_v) {
        crate::array_slots::read_integer(array, index)
    } else if mode != phera_bytecode::FetchMode::Read {
        return ScalarStep::Fallback;
    } else if let Some(key) = idx_v.as_interned() {
        array.get_interned(key)
    } else {
        let mut small = [0u8; 5];
        let Some(key) = heap.str_bytes(idx_v, &mut small) else {
            return ScalarStep::Fallback;
        };
        array.get_str_bytes(key)
    };
    let Some(value) = element else {
        return if matches!(
            mode,
            phera_bytecode::FetchMode::Quiet
                | phera_bytecode::FetchMode::Isset
                | phera_bytecode::FetchMode::Empty
        ) {
            store_non_rc::<GUARDED, _>(slots, rc_bits, frame_base, heap, destination, VmVal::NULL)
        } else {
            ScalarStep::Fallback
        };
    };
    if let Value::Int(integer) = value {
        return store_integer::<GUARDED, _>(
            slots,
            rc_bits,
            frame_base,
            heap,
            destination,
            *integer,
        );
    }
    let cloned = duplicate(&value.deref());
    let val = heap.from_value(cloned);
    store_val::<GUARDED, _>(slots, rc_bits, frame_base, heap, destination, val)
}
