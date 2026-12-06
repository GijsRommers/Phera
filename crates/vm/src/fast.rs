//! Execute scalar instructions while retaining the current code and register window.
//!
//! A local Arc owns the borrowed instruction slice independently of the VM. The
//! frame IP is published before diagnostics, calls, returns, or suspension.
//!
//! A simple instruction never frees an object: a write over a register that
//! holds an array, an object or a PHP reference falls back. The loop's next
//! tier ([`releasing_step`]) then does the write with the old value taken
//! out, drops it and tests for a due destructor (see `crate::destructors`);
//! a PHP reference goes on to the general handler, which writes through it.
//! So the simple loop itself never tests for due destructors.

use phera_bytecode::{BinaryOp, IncDec, Instruction, Reg, RegisterSet, Target};
use phera_value::{Value, to_bool};

use crate::operators::fast_binary;

/// A fast instruction either completes or delegates PHP coercion to the slow handler.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScalarStep {
    Complete,
    /// Complete, in the guarded loop, and the write dropped the last
    /// handle on an array, object, resource or PHP reference: a destructor
    /// may now be waiting, which the loop asks about before the next
    /// instruction.
    Released,
    Fallback,
}

/// The integer in a register, if that is what it holds. A PHP reference, a
/// float or an unset variable gives `None` and the caller falls back.
#[inline(always)]
fn integer_at<S: crate::calls::registers::Slots + ?Sized>(slots: &S, register: Reg) -> Option<i64> {
    match slots.slot(register) {
        Some(Some(Value::Int(integer))) => Some(*integer),
        _ => None,
    }
}

/// A copy of a value read by a simple instruction. The same as
/// `Value::clone`, written out so that it is always inlined into the loop:
/// with two copies of the loop (see `execution_loop`), the derived `clone`
/// has enough callers that the compiler stops inlining it.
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

/// Stores an integer result.
///
/// When the register already holds an integer, only the number is replaced.
/// That is the usual case in a loop, and it spares the general "drop the old
/// value, write the new one", which has to ask whether the old value owns
/// memory.
///
/// `GUARDED` (see [`scalar_step`]): a register that holds an array, object
/// or reference is written out of line, where its release is looked at.
#[inline(always)]
pub(crate) fn store_integer<const GUARDED: bool, S: crate::calls::registers::Slots + ?Sized>(
    slots: &mut S,
    register: Reg,
    integer: i64,
) -> ScalarStep {
    match slots.slot_mut(register) {
        Some(Some(Value::Int(target))) => *target = integer,
        Some(slot) if GUARDED && owns_heap_values(slot) => {
            return replace(slot, Value::Int(integer));
        }
        Some(slot) => {
            // A register that holds an integer already is the common case in
            // a loop; saying so keeps its test first in the compiled code
            // (measured: two instructions per store otherwise).
            unlikely();
            write_slot(slot, Some(Value::Int(integer)));
        }
        None => return ScalarStep::Fallback,
    }
    ScalarStep::Complete
}

/// Marks the path that calls it as rarely taken, for the compiler's code
/// layout. It does nothing.
#[cold]
#[inline(always)]
fn unlikely() {}

/// Stores an integer result whatever the register held.
#[inline(always)]
fn overwrite_integer<S: crate::calls::registers::Slots + ?Sized>(
    slots: &mut S,
    register: Reg,
    integer: i64,
) -> ScalarStep {
    match slots.slot_mut(register) {
        Some(Some(Value::Int(target))) => *target = integer,
        Some(slot) => write_slot(slot, Some(Value::Int(integer))),
        None => return ScalarStep::Fallback,
    }
    ScalarStep::Complete
}

/// Stores any result, dropping what the register held before.
#[inline(always)]
pub(crate) fn store<const GUARDED: bool, S: crate::calls::registers::Slots + ?Sized>(
    slots: &mut S,
    register: Reg,
    value: Value,
) -> ScalarStep {
    match slots.slot_mut(register) {
        Some(slot) if GUARDED && owns_heap_values(slot) => replace(slot, value),
        Some(slot) => {
            write_slot(slot, Some(value));
            ScalarStep::Complete
        }
        None => ScalarStep::Fallback,
    }
}

/// Overwrites a register that holds a value, unless dropping that value
/// could free an object. Out of line, so that the common writes (into an
/// empty register, or an integer over an integer) stay as short as they
/// can be.
#[cold]
#[inline(never)]
pub(crate) fn replace(slot: &mut Option<Value>, value: Value) -> ScalarStep {
    write_releasing(slot, Some(value))
}

/// Empties a register, unless dropping what it holds could free an object.
#[cold]
#[inline(never)]
pub(crate) fn clear(slot: &mut Option<Value>) -> ScalarStep {
    write_releasing(slot, None)
}

/// Writes a register that holds a value, in the guarded loop. When that
/// was the last handle on what it held, the answer is `Released`: freeing
/// it may have queued a destructor, which the loop runs before the next
/// instruction.
#[inline(always)]
fn write_releasing(slot: &mut Option<Value>, value: Option<Value>) -> ScalarStep {
    let last = frees_on_drop(slot);
    *slot = value;
    if last {
        ScalarStep::Released
    } else {
        ScalarStep::Complete
    }
}

/// Whether a register is empty or holds a value that owns no memory (null,
/// a boolean, a number or an interned string), so that overwriting it
/// releases nothing.
#[inline(always)]
pub(crate) fn holds_plain(slot: &Option<Value>) -> bool {
    matches!(
        slot,
        None | Some(
            Value::Null | Value::Bool(_) | Value::Int(_) | Value::Float(_) | Value::InternedStr(_)
        )
    )
}

/// Writes `value` into a register. A register that is empty or holds a value
/// with nothing on the heap is overwritten without a call; otherwise the old
/// value is released as usual. A plain `*slot = Some(value)` calls the drop
/// glue of `Option<Value>` on every write, even over an integer.
#[inline(always)]
pub(crate) fn write_slot(slot: &mut Option<Value>, value: Option<Value>) {
    if holds_plain(slot) {
        // Nothing to release: the old value owns no memory.
        std::mem::forget(std::mem::replace(slot, value));
    } else {
        *slot = value;
    }
}

/// Whether a register holds an array, object, resource or PHP reference,
/// whose release can queue a callback. The four kinds are adjacent in `Value`,
/// which makes this test a single comparison.
#[inline(always)]
pub(crate) fn owns_heap_values(slot: &Option<Value>) -> bool {
    matches!(
        slot,
        Some(Value::Array(_) | Value::Object(_) | Value::Resource(_) | Value::Reference(_))
    )
}

/// Whether dropping what a register holds could free an object: it holds
/// the last handle on an array, object or PHP reference. Dropping a shared
/// one only lowers its count.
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

/// Builtins with no coercion can read the local directly.
#[inline(never)]
pub(crate) fn builtin_step<const GUARDED: bool, S: crate::calls::registers::Slots + ?Sized>(
    operation: phera_bytecode::BuiltinUnary,
    destination: Reg,
    source: Reg,
    slots: &mut S,
) -> ScalarStep {
    let Some(Some(value)) = slots.slot(source) else {
        return ScalarStep::Fallback;
    };
    match crate::builtin_calls::builtin_value(operation, value) {
        Some(Value::Int(value)) => store_integer::<GUARDED, _>(slots, destination, value),
        Some(value) => store::<GUARDED, _>(slots, destination, value),
        None => ScalarStep::Fallback,
    }
}

/// `+`, `-`, `*` and `%` on two integers, when the result is an integer,
/// and the bitwise operators and shifts through [`integer_bits`].
///
/// `None` sends the instruction to the general handler: an overflow becomes a
/// float there, and `% 0` throws there. `%` by -1 is 0 in PHP (and would
/// overflow in Rust for the smallest integer).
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

/// `&`, `|`, `^`, `<<` and `>>` on two integers. Out of line: this is
/// inlined into every loop that runs simple instructions (the generator
/// runner too), and those stay the size they were.
///
/// A negative shift is `None`: the general handler throws `ArithmeticError`.
/// A shift by 64 or more leaves no bits: 0, or for `>>` of a negative
/// number -1.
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
#[inline(always)]
fn integer_binary<const GUARDED: bool, S: crate::calls::registers::Slots + ?Sized>(
    slots: &mut S,
    operator: BinaryOp,
    destination: Reg,
    left: i64,
    right: i64,
) -> ScalarStep {
    if let Some(result) = integer_arithmetic(operator, left, right) {
        return store_integer::<GUARDED, _>(slots, destination, result);
    }
    match integer_condition(operator, left, right) {
        Some(condition) => store::<GUARDED, _>(slots, destination, Value::Bool(condition)),
        None => ScalarStep::Fallback,
    }
}

/// Runs one simple instruction directly on the register window.
///
/// "Simple" means it needs nothing but the registers: no warning can be
/// raised, no PHP code can run, nothing outside the frame is touched.
/// Integers get the shortest path, because loop counters, sums and array
/// indexes are integers. Whatever does not fit (a float, a string, a PHP
/// reference, an unset variable, an overflow) returns `Fallback`, and the
/// general handler for that instruction does it with full PHP semantics.
#[inline(always)]
pub(crate) fn scalar_step<const GUARDED: bool, S: crate::calls::registers::Slots + ?Sized>(
    instruction: &Instruction,
    slots: &mut S,
    ip: &mut usize,
) -> ScalarStep {
    match *instruction {
        Instruction::Nop => ScalarStep::Complete,
        Instruction::LoadInt { dst, value } => {
            store_integer::<GUARDED, _>(slots, dst, i64::from(value))
        }
        Instruction::LoadNull { dst } => store::<GUARDED, _>(slots, dst, Value::Null),
        Instruction::LoadBool { dst, value } => store::<GUARDED, _>(slots, dst, Value::Bool(value)),
        Instruction::BuiltinUnary { op, dst, src }
        | Instruction::NamespacedBuiltin { op, dst, src } => {
            builtin_step::<GUARDED, _>(op, dst, src, slots)
        }
        Instruction::Unary {
            op: phera_bytecode::UnaryOp::Negate,
            dst,
            src,
        } => {
            let Some(negative) = integer_at(slots, src).and_then(i64::checked_neg) else {
                return ScalarStep::Fallback;
            };
            store_integer::<GUARDED, _>(slots, dst, negative)
        }
        Instruction::Cast { to, dst, src } => {
            // Identity casts need no conversion and cannot warn.
            use phera_bytecode::CastKind;
            match (to, slots.slot(src)) {
                (CastKind::Bool, Some(Some(Value::Bool(value)))) => {
                    let value = *value;
                    store::<GUARDED, _>(slots, dst, Value::Bool(value))
                }
                (CastKind::Int, Some(Some(Value::Int(value)))) => {
                    let value = *value;
                    store_integer::<GUARDED, _>(slots, dst, value)
                }
                (CastKind::Float, Some(Some(Value::Float(value)))) => {
                    let value = *value;
                    store::<GUARDED, _>(slots, dst, Value::Float(value))
                }
                (CastKind::String, Some(Some(Value::InternedStr(value)))) => {
                    store::<GUARDED, _>(slots, dst, Value::InternedStr(value))
                }
                (CastKind::String, Some(Some(Value::String(value)))) => {
                    let value = Value::String(value.clone());
                    store::<GUARDED, _>(slots, dst, value)
                }
                (CastKind::Array, Some(Some(Value::Array(value)))) => {
                    let value = Value::Array(value.clone());
                    store::<GUARDED, _>(slots, dst, value)
                }
                _ => ScalarStep::Fallback,
            }
        }
        Instruction::Move { dst, src } => {
            if let Some(integer) = integer_at(slots, src) {
                return store_integer::<GUARDED, _>(slots, dst, integer);
            }
            let Some(Some(value)) = slots.slot(src) else {
                return ScalarStep::Fallback;
            };
            let value = duplicate(&value.deref());
            store::<GUARDED, _>(slots, dst, value)
        }
        Instruction::Assign { local, src } => {
            // Assigning to a PHP reference writes through it: general handler.
            if matches!(slots.slot(local), Some(Some(Value::Reference(_)))) {
                return ScalarStep::Fallback;
            }
            if let Some(integer) = integer_at(slots, src) {
                return store_integer::<GUARDED, _>(slots, local, integer);
            }
            let Some(Some(value)) = slots.slot(src) else {
                return ScalarStep::Fallback;
            };
            let value = duplicate(&value.deref());
            store::<GUARDED, _>(slots, local, value)
        }
        // A temporary read once moves into the local: no copy now, and no
        // release by a `Clear` later. A reference in either takes the
        // general path, as `Assign` does.
        Instruction::AssignTake { local, src } => {
            match (slots.slot(local), slots.slot(src)) {
                (Some(Some(Value::Reference(_))), _)
                | (_, Some(Some(Value::Reference(_)) | None))
                | (None, _) => return ScalarStep::Fallback,
                _ => {}
            }
            let Some(value) = slots.slot_mut(src).and_then(Option::take) else {
                return ScalarStep::Fallback;
            };
            store::<GUARDED, _>(slots, local, value)
        }
        Instruction::AppendLocal { local, src } => {
            let Some(Some(value)) = slots.slot(src) else {
                return ScalarStep::Fallback;
            };
            let value = duplicate(&value.deref());
            let Some(Some(Value::Array(array))) = slots.slot_mut(local) else {
                return ScalarStep::Fallback;
            };
            match std::rc::Rc::make_mut(array).push(value) {
                Ok(_) => ScalarStep::Complete,
                Err(_) => ScalarStep::Fallback,
            }
        }
        Instruction::BinaryIntBranch {
            op,
            lhs,
            rhs,
            target,
        } => binary_int_branch_step::<GUARDED, false, _>(slots, op, lhs, rhs, target, ip),
        Instruction::BinaryIntBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => binary_int_branch_step::<GUARDED, true, _>(slots, op, lhs, rhs, target, ip),
        Instruction::BinaryInt { op, dst, lhs, rhs } => {
            let right = i64::from(rhs);
            if let Some(left) = integer_at(slots, lhs) {
                return integer_binary::<GUARDED, _>(slots, op, dst, left, right);
            }
            let Some(Some(left)) = slots.slot(lhs) else {
                return ScalarStep::Fallback;
            };
            match fast_binary(op, left, &Value::Int(right)) {
                Some(value) => store::<GUARDED, _>(slots, dst, value),
                None => ScalarStep::Fallback,
            }
        }
        Instruction::Binary { op, dst, lhs, rhs } => {
            if let Some(left) = integer_at(slots, lhs)
                && let Some(right) = integer_at(slots, rhs)
            {
                return integer_binary::<GUARDED, _>(slots, op, dst, left, right);
            }
            let (Some(Some(left)), Some(Some(right))) = (slots.slot(lhs), slots.slot(rhs)) else {
                return ScalarStep::Fallback;
            };
            match fast_binary(op, left, right) {
                Some(value) => store::<GUARDED, _>(slots, dst, value),
                None => ScalarStep::Fallback,
            }
        }
        Instruction::BinaryBranch {
            op,
            lhs,
            rhs,
            target,
        } => binary_branch_step::<GUARDED, false, _>(slots, op, lhs, rhs, target, ip),
        Instruction::BinaryBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => binary_branch_step::<GUARDED, true, _>(slots, op, lhs, rhs, target, ip),
        Instruction::AssignOp { op, local, src } | Instruction::AssignOpTake { op, local, src } => {
            // Read the right operand before borrowing the local; `$x += $x`
            // uses the old value on both sides.
            if let Some(right) = integer_at(slots, src)
                && let Some(Some(Value::Int(left))) = slots.slot_mut(local)
            {
                let Some(result) = integer_arithmetic(op, *left, right) else {
                    return ScalarStep::Fallback;
                };
                *left = result;
                // For `AssignOpTake`, `src` is a dead temporary holding a plain
                // `Value::Int` (no heap ownership or refcount); leaving it in
                // place avoids a redundant clear and lets the next iteration
                // overwrite `Int` in place without drop glue.
                return ScalarStep::Complete;
            }
            let is_take = matches!(instruction, Instruction::AssignOpTake { .. });
            if is_take && GUARDED && slots.slot(src).is_some_and(owns_heap_values) {
                return ScalarStep::Fallback;
            }
            let (Some(Some(left)), Some(Some(right))) = (slots.slot(local), slots.slot(src)) else {
                return ScalarStep::Fallback;
            };
            match fast_binary(op, left, right) {
                Some(value) => {
                    let step = store::<GUARDED, _>(slots, local, value);
                    if is_take
                        && step != ScalarStep::Fallback
                        && let Some(slot) = slots.slot_mut(src)
                    {
                        *slot = None;
                    }
                    step
                }
                None => ScalarStep::Fallback,
            }
        }
        Instruction::IncLocalJump {
            local,
            delta,
            target,
        } => {
            let Some(Some(Value::Int(local))) = slots.slot_mut(local) else {
                return ScalarStep::Fallback;
            };
            let Some(next) = local.checked_add(i64::from(delta)) else {
                return ScalarStep::Fallback;
            };
            *local = next;
            *ip = target.index();
            ScalarStep::Complete
        }
        Instruction::IncDecLocal { mode, dst, local } => {
            let Some(Some(Value::Int(local))) = slots.slot_mut(local) else {
                return ScalarStep::Fallback;
            };
            let old = *local;
            let step = match mode {
                IncDec::PreIncrement | IncDec::PostIncrement => 1,
                IncDec::PreDecrement | IncDec::PostDecrement => -1,
            };
            let Some(new) = old.checked_add(step) else {
                return ScalarStep::Fallback;
            };
            // `$i++` gives the value before the change, `++$i` the one after.
            let result = match mode {
                IncDec::PostIncrement | IncDec::PostDecrement => old,
                IncDec::PreIncrement | IncDec::PreDecrement => new,
            };
            *local = new;
            // The variable has changed, so this store must not fall back.
            // The result goes to a temporary that never holds an object;
            // were it to, its destructor would run at the next check.
            overwrite_integer(slots, dst, result)
        }
        Instruction::Jump { target } => {
            *ip = target.index();
            ScalarStep::Complete
        }
        Instruction::JumpIf { condition, target }
        | Instruction::JumpIfNot { condition, target } => {
            let Some(Some(value)) = slots.slot(condition) else {
                return ScalarStep::Fallback;
            };
            let truthy = match value {
                Value::Bool(boolean) => *boolean,
                other => to_bool(other),
            };
            if truthy == matches!(instruction, Instruction::JumpIf { .. }) {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        Instruction::JumpIfNull { value, target }
        | Instruction::JumpIfNotNull { value, target } => {
            let Some(Some(slot)) = slots.slot(value) else {
                return ScalarStep::Fallback;
            };
            let is_null = slot.deref().is_null();
            if is_null == matches!(instruction, Instruction::JumpIfNull { .. }) {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        // Unsetting a variable that holds an array, object or reference
        // goes to the general handler: it forgets a global bound to it, and
        // a generator released there closes at once.
        Instruction::UnsetLocal { local } => match slots.slot_mut(local) {
            Some(slot)
                if slot.as_ref().is_none_or(|value| {
                    !matches!(
                        value,
                        Value::Object(_) | Value::Array(_) | Value::Reference(_)
                    )
                }) =>
            {
                *slot = None;
                ScalarStep::Complete
            }
            _ => ScalarStep::Fallback,
        },
        Instruction::Clear { reg: register } => match slots.slot_mut(register) {
            Some(slot) if GUARDED && owns_heap_values(slot) => clear(slot),
            Some(slot) => {
                write_slot(slot, None);
                ScalarStep::Complete
            }
            None => ScalarStep::Fallback,
        },
        Instruction::ClearSet { registers } if S::RUNS_CLEAR_SETS => {
            clear_set::<GUARDED, _>(registers, slots, ip)
        }
        _ => ScalarStep::Fallback,
    }
}

/// `ClearSet`, as its `Clear`s one after another.
///
/// In the guarded loop, a release that may have queued a destructor must be
/// followed by that destructor before the next array, object, resource or
/// reference is released, as between two `Clear`s. So the step stops at the
/// next such register, with `ip` back on this instruction: the loop runs the
/// destructor if one is due, and the instruction then runs again and finds
/// the registers it has cleared empty. A register that holds a string or a
/// number is released at once: no destructor can tell when that happened.
///
/// [`scalar_step`] runs it only on the interpreter loop's window (see
/// `Slots::RUNS_CLEAR_SETS`): as an arm in every copy of `scalar_step`, it
/// changed how the generator loop compiled (`generators::in_place`) and
/// slowed generators by 5%, even where no `ClearSet` runs. The other loops
/// call it where `scalar_step` falls back.
#[inline(always)]
pub(crate) fn clear_set<const GUARDED: bool, S: crate::calls::registers::Slots + ?Sized>(
    registers: RegisterSet,
    slots: &mut S,
    ip: &mut usize,
) -> ScalarStep {
    let mut step = ScalarStep::Complete;
    let mut register = registers.first;
    let mut others = registers.others;
    loop {
        let Some(slot) = slots.slot_mut(register) else {
            return ScalarStep::Fallback;
        };
        if GUARDED && owns_heap_values(slot) {
            if step == ScalarStep::Released {
                *ip -= 1;
                return step;
            }
            step = clear(slot);
        } else {
            write_slot(slot, None);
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

/// Only integer comparisons have a direct boolean result; other operations use
/// fast_binary so overflow, float results and PHP coercion keep their old paths.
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

/// Compare a register to an integer literal and branch. `WHEN` selects the
/// `BinaryIntBranch`/`BinaryIntBranchIf` pair, so each arm compiles like the
/// plain false case.
#[inline(always)]
fn binary_int_branch_step<
    const GUARDED: bool,
    const WHEN: bool,
    S: crate::calls::registers::Slots + ?Sized,
>(
    slots: &S,
    op: BinaryOp,
    lhs: Reg,
    rhs: i32,
    target: Target,
    ip: &mut usize,
) -> ScalarStep {
    let right = i64::from(rhs);
    if let Some(left) = integer_at(slots, lhs)
        && let Some(condition) = integer_condition(op, left, right)
    {
        if condition == WHEN {
            *ip = target.index();
        }
        return ScalarStep::Complete;
    }
    let Some(Some(left)) = slots.slot(lhs) else {
        return ScalarStep::Fallback;
    };
    let Some(value) = fast_binary(op, left, &Value::Int(right)) else {
        return ScalarStep::Fallback;
    };
    if to_bool(&value) == WHEN {
        *ip = target.index();
    }
    ScalarStep::Complete
}

/// Compare two registers and branch on the result.
#[inline(always)]
fn binary_branch_step<
    const GUARDED: bool,
    const WHEN: bool,
    S: crate::calls::registers::Slots + ?Sized,
>(
    slots: &S,
    op: BinaryOp,
    lhs: Reg,
    rhs: Reg,
    target: Target,
    ip: &mut usize,
) -> ScalarStep {
    // Two integers: the comparison needs no coercion at all.
    if let (Some(left), Some(right)) = (integer_at(slots, lhs), integer_at(slots, rhs))
        && let Some(condition) = integer_condition(op, left, right)
    {
        if condition == WHEN {
            *ip = target.index();
        }
        return ScalarStep::Complete;
    }
    let (Some(Some(left)), Some(Some(right))) = (slots.slot(lhs), slots.slot(rhs)) else {
        return ScalarStep::Fallback;
    };
    let left = left.deref();
    let right = right.deref();
    if let Some(value) = fast_binary(op, &left, &right) {
        let truthy = match value {
            Value::Bool(boolean) => boolean,
            other => to_bool(&other),
        };
        if truthy == WHEN {
            *ip = target.index();
        }
        return ScalarStep::Complete;
    }
    // An identity test where at least one side owns no heap value
    // runs no PHP code, so the answer is decided here. An unset
    // register fell back above: the general handler warns for it.
    if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
        && let Some(same) = identity_condition(&left, &right)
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

/// `===` between two values where at least one owns no heap value (a number,
/// a boolean or null): no PHP code can run, so identity is decided here. Two
/// such values are identical when they are the same kind and equal — float
/// equality says `NAN === NAN` is false and `-0.0 === 0.0` is true, as in PHP —
/// and a value that owns nothing is never identical to a string, array,
/// object, resource or reference.
#[inline(always)]
pub(crate) fn identity_condition(left: &Value, right: &Value) -> Option<bool> {
    let owns_nothing = |value: &Value| {
        matches!(
            value,
            Value::Null | Value::Bool(_) | Value::Int(_) | Value::Float(_)
        )
    };
    if !owns_nothing(left) && !owns_nothing(right) {
        return None;
    }
    Some(match (left, right) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Int(a), Value::Int(b)) => a == b,
        (Value::Float(a), Value::Float(b)) => a == b,
        _ => false,
    })
}

/// Existing integer keys need no conversion or diagnostic work.
/// `AssignConst`: a copy of the file's literal into `local`. A reference
/// in the local takes the general path, as `Assign` does.
#[inline(always)]
pub(crate) fn assign_literal<const GUARDED: bool, S: crate::calls::registers::Slots + ?Sized>(
    slots: &mut S,
    local: Reg,
    literal: &Value,
) -> ScalarStep {
    match slots.slot(local) {
        Some(Some(Value::Reference(_))) | None => ScalarStep::Fallback,
        _ => store::<GUARDED, _>(slots, local, literal.clone()),
    }
}

/// Keep this out of scalar_step's arithmetic dispatch; every failed guard uses
/// the normal PHP offset/reference/diagnostic handler.
#[inline]
pub(crate) fn array_index_step<const GUARDED: bool, S: crate::calls::registers::Slots + ?Sized>(
    destination: Reg,
    base: Reg,
    index: Reg,
    mode: phera_bytecode::FetchMode,
    slots: &mut S,
) -> ScalarStep {
    let Some(Some(Value::Array(array))) = slots.slot(base) else {
        return ScalarStep::Fallback;
    };
    let Some(Some(Value::Int(index))) = slots.slot(index) else {
        return ScalarStep::Fallback;
    };
    let Some(value) = crate::array_slots::read_integer(array, *index) else {
        return if matches!(
            mode,
            phera_bytecode::FetchMode::Quiet
                | phera_bytecode::FetchMode::Isset
                | phera_bytecode::FetchMode::Empty
        ) {
            store::<GUARDED, _>(slots, destination, Value::Null)
        } else {
            ScalarStep::Fallback
        };
    };
    if let Value::Int(integer) = value {
        return store_integer::<GUARDED, _>(slots, destination, *integer);
    }
    let value = duplicate(&value.deref());
    let Some(target) = slots.slot_mut(destination) else {
        return ScalarStep::Fallback;
    };
    let released = GUARDED && frees_on_drop(target);
    *target = Some(value);
    if released {
        ScalarStep::Released
    } else {
        ScalarStep::Complete
    }
}

/// Runs a simple store that fell back only because the register it writes
/// holds an array or an object: the old value is taken out and returned,
/// for the caller to drop and then look for a due destructor. `None` (and
/// nothing changed) for any other instruction or case; the general handler
/// then runs it. It does its few writes itself rather than through
/// [`scalar_step`], whose code is best left with a single caller.
pub(crate) fn releasing_step<S: crate::calls::registers::Slots + ?Sized>(
    instruction: Instruction,
    slots: &mut S,
) -> Option<Value> {
    let (register, value) = match instruction {
        Instruction::LoadInt { dst, value } => (dst, Some(Value::Int(i64::from(value)))),
        Instruction::LoadNull { dst } => (dst, Some(Value::Null)),
        Instruction::LoadBool { dst, value } => (dst, Some(Value::Bool(value))),
        Instruction::Clear { reg } => (reg, None),
        Instruction::UnsetLocal { local } => (local, None),
        Instruction::Move { dst, src } | Instruction::Assign { local: dst, src } => {
            // A PHP reference or a missing value needs the general handler.
            let value = match slots.slot(src) {
                Some(Some(Value::Reference(_))) | Some(None) | None => return None,
                Some(Some(value)) => value.clone(),
            };
            (dst, Some(value))
        }
        _ => return None,
    };
    let slot = slots.slot_mut(register)?;
    if !matches!(
        slot,
        Some(Value::Array(_) | Value::Object(_) | Value::Resource(_))
    ) || !frees_on_drop(slot)
    {
        return None;
    }
    std::mem::replace(slot, value)
}
