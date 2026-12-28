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

use crate::calls::registers::Tail;
use phera_bytecode::{BinaryOp, FetchMode, IncDec, Instruction, Reg, RegisterSet, Target};
use phera_value::Value;

use crate::fast_values::string_offset_element;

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
fn integer_at<const FIXED: bool>(slots: &Tail<'_, FIXED>, register: Reg) -> Option<i64> {
    slots.integer(register)
}

/// A copy of a value read by a simple instruction ([`Value::duplicate`]).
#[inline(always)]
pub(crate) fn duplicate(value: &Value) -> Value {
    value.duplicate()
}

#[inline(always)]
pub(crate) fn store_integer<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    register: Reg,
    integer: i64,
) -> ScalarStep {
    if let Some(Some(Value::Int(target))) = slots.slot_mut(register) {
        *target = integer;
        return ScalarStep::Complete;
    }
    slots.store::<GUARDED>(register, Value::Int(integer))
}
#[inline(always)]
fn overwrite_integer<const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    register: Reg,
    integer: i64,
) -> ScalarStep {
    store_integer::<false, _>(slots, register, integer)
}
#[inline(always)]
pub(crate) fn store<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    register: Reg,
    value: Value,
) -> ScalarStep {
    slots.store::<GUARDED>(register, value)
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
            Value::Null
                | Value::Boolean(_)
                | Value::Int(_)
                | Value::Double(_)
                | Value::InternedStr(_)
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

/// Drops `value`, without a call when it owns no memory.
#[inline(always)]
pub(crate) fn release(value: Value) {
    let slot = Some(value);
    if holds_plain(&slot) {
        std::mem::forget(slot);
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
pub(crate) fn builtin_step<const GUARDED: bool, const FIXED: bool>(
    operation: phera_bytecode::BuiltinUnary,
    destination: Reg,
    source: Reg,
    slots: &mut Tail<'_, FIXED>,
) -> ScalarStep {
    let operand = slots.slot(source);
    let Some(Some(value)) = operand.as_deref() else {
        return ScalarStep::Fallback;
    };
    // What these ask is in the value itself.
    use phera_bytecode::BuiltinUnary as B;
    let length = match (operation, value) {
        (B::Count | B::Sizeof, Value::Array(array)) => array.len(),
        (B::Strlen, Value::String(string)) => string.len(),
        (B::Strlen, Value::InternedStr(string)) => string.len(),
        (B::TypeCheck(mask), value) if !value.is_reference() => {
            let answer = mask.intersects(crate::types::own_type(value));
            return store::<GUARDED, _>(slots, destination, Value::Bool(answer));
        }
        _ => return other_builtin_step::<GUARDED, _>(operation, destination, source, slots),
    };
    store_integer::<GUARDED, _>(slots, destination, length as i64)
}

/// The built-ins of [`builtin_step`] that take more than a look.
#[inline(never)]
fn other_builtin_step<const GUARDED: bool, const FIXED: bool>(
    operation: phera_bytecode::BuiltinUnary,
    destination: Reg,
    source: Reg,
    slots: &mut Tail<'_, FIXED>,
) -> ScalarStep {
    let operand = slots.slot(source);
    let Some(Some(value)) = operand.as_deref() else {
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
fn integer_binary<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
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
pub(crate) fn scalar_step<const GUARDED: bool, const FIXED: bool>(
    instruction: &Instruction,
    slots: &mut Tail<'_, FIXED>,
    ip: &mut usize,
) -> ScalarStep {
    scalar_step_with_reads::<GUARDED, _>(instruction, slots, ip, |_| None, |_| None)
}

/// A predicate cast in place needs neither conversion machinery nor
/// a release. Keep coercion and diagnostics in the ordinary cast path.
#[inline(never)]
fn cast_integer_in_place(slot: Option<&mut Option<Value>>) -> ScalarStep {
    let Some(Some(value)) = slot else {
        return ScalarStep::Fallback;
    };
    let integer = match value {
        Value::Boolean(flag) => i64::from(flag.get()),
        Value::Null => 0,
        Value::Int(_) => return ScalarStep::Complete,
        _ => return ScalarStep::Fallback,
    };
    *value = Value::Int(integer);
    ScalarStep::Complete
}

/// Read the receiver and literals in the scalar opcode match. Decoding them
/// in a second match on every fallback adds another indirect branch to calls.
#[inline(always)]
pub(crate) fn scalar_step_with_reads<const GUARDED: bool, const FIXED: bool>(
    instruction: &Instruction,
    slots: &mut Tail<'_, FIXED>,
    ip: &mut usize,
    receiver: impl FnOnce(&Tail<'_, FIXED>) -> Option<Value>,
    literal: impl FnOnce(phera_bytecode::ConstId) -> Option<Value>,
) -> ScalarStep {
    match *instruction {
        Instruction::FetchThis { dst } | Instruction::ThisOrNull { dst } => {
            let Some(value) = receiver(slots) else {
                return ScalarStep::Fallback;
            };
            store::<GUARDED, _>(slots, dst, value)
        }
        Instruction::LoadConst { dst, constant } => {
            let Some(value) = literal(constant) else {
                return ScalarStep::Fallback;
            };
            store::<GUARDED, _>(slots, dst, value)
        }
        Instruction::Nop => ScalarStep::Complete,
        Instruction::LoadInt { dst, value } => {
            store_integer::<GUARDED, _>(slots, dst, i64::from(value))
        }
        Instruction::LoadNull { dst } => store::<GUARDED, _>(slots, dst, Value::Null),
        Instruction::LoadBool { dst, value } => store::<GUARDED, _>(slots, dst, Value::Bool(value)),
        Instruction::Cast {
            to: phera_bytecode::CastKind::Int,
            dst,
            src,
        } if dst == src => cast_integer_in_place(slots.slot_mut(src)),
        Instruction::BuiltinUnary { op, dst, src }
        | Instruction::NamespacedBuiltin { op, dst, src } => {
            builtin_step::<GUARDED, _>(op, dst, src, &mut slots.lent())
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
        Instruction::Unary {
            op: phera_bytecode::UnaryOp::Not,
            dst,
            src,
        } => match slots.truthy(src) {
            Some(truthy) => store::<GUARDED, _>(slots, dst, Value::Bool(!truthy)),
            None => ScalarStep::Fallback,
        },
        Instruction::Move { dst, src } => {
            if let Some(integer) = integer_at(slots, src) {
                return store_integer::<GUARDED, _>(slots, dst, integer);
            }
            let operand = slots.slot(src);
            let Some(Some(value)) = operand.as_deref() else {
                return ScalarStep::Fallback;
            };
            let value = duplicate(&value.deref());
            store::<GUARDED, _>(slots, dst, value)
        }
        Instruction::Assign { local, src } => {
            // Assigning to a PHP reference writes through it: general handler.
            if slots.holds_reference(local) {
                return ScalarStep::Fallback;
            }
            if let Some(integer) = integer_at(slots, src) {
                return store_integer::<GUARDED, _>(slots, local, integer);
            }
            let operand = slots.slot(src);
            let Some(Some(value)) = operand.as_deref() else {
                return ScalarStep::Fallback;
            };
            let value = duplicate(&value.deref());
            store::<GUARDED, _>(slots, local, value)
        }
        // A temporary read once moves into the local: no copy now, and no
        // release by a `Clear` later. A reference in either takes the
        // general path, as `Assign` does.
        Instruction::AssignTake { local, src } => slots.assign_take::<GUARDED>(local, src),
        Instruction::AppendLocal { local, src } => {
            let operand = slots.slot(src);
            let Some(Some(value)) = operand.as_deref() else {
                return ScalarStep::Fallback;
            };
            let value = duplicate(&value.deref());
            let Some(array) = slots.array_mut(local) else {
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
            let Some(left) = integer_at(slots, lhs) else {
                return ScalarStep::Fallback;
            };
            integer_binary::<GUARDED, _>(slots, op, dst, left, i64::from(rhs))
        }
        Instruction::Binary { op, dst, lhs, rhs } => {
            if let Some(left) = integer_at(slots, lhs)
                && let Some(right) = integer_at(slots, rhs)
            {
                return integer_binary::<GUARDED, _>(slots, op, dst, left, right);
            }
            let other_operand = slots.slot(lhs);
            let operand = slots.slot(rhs);
            let (Some(Some(Value::Double(left))), Some(Some(Value::Double(right)))) =
                (other_operand.as_deref(), operand.as_deref())
            else {
                return ScalarStep::Fallback;
            };
            match float_binary(op, left.get(), right.get()) {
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
                && let Some(left) = integer_at(slots, local)
            {
                let Some(result) = integer_arithmetic(op, left, right) else {
                    return ScalarStep::Fallback;
                };
                return overwrite_integer(slots, local, result);
            }
            if let Some(Some(Value::Double(right))) = slots.slot(src).as_deref() {
                let right = right.get();
                if let Some(Some(Value::Double(left))) = slots.slot(local).as_deref() {
                    let result = match op {
                        BinaryOp::Add => left.get() + right,
                        BinaryOp::Subtract => left.get() - right,
                        BinaryOp::Multiply => left.get() * right,
                        _ => return ScalarStep::Fallback,
                    };
                    return slots.store::<false>(local, Value::Float(result));
                }
            }
            ScalarStep::Fallback
        }
        Instruction::IncLocalJump {
            local,
            delta,
            target,
        } => {
            let Some(old) = integer_at(slots, local) else {
                return ScalarStep::Fallback;
            };
            let Some(next) = old.checked_add(i64::from(delta)) else {
                return ScalarStep::Fallback;
            };
            overwrite_integer(slots, local, next);
            *ip = target.index();
            ScalarStep::Complete
        }
        Instruction::IncDecLocal { mode, dst, local } => {
            let Some(old) = integer_at(slots, local) else {
                return ScalarStep::Fallback;
            };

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
            overwrite_integer(slots, local, new);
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
            let Some(truthy) = slots.truthy(condition) else {
                return ScalarStep::Fallback;
            };
            if truthy == matches!(instruction, Instruction::JumpIf { .. }) {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        Instruction::JumpIfNull { value, target, .. }
        | Instruction::JumpIfNotNull { value, target, .. } => {
            let operand = slots.slot(value);
            let Some(Some(slot)) = operand.as_deref() else {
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
        Instruction::UnsetLocal { local } => match slots.slot(local).as_deref() {
            Some(Some(Value::Object(_) | Value::Array(_) | Value::Reference(_))) | None => {
                ScalarStep::Fallback
            }
            _ => slots.clear::<false>(local),
        },
        Instruction::Clear { reg: register } => slots.clear::<GUARDED>(register),
        Instruction::ClearSet { registers } if FIXED => {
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
/// [`scalar_step`] runs it only on the interpreter loop's fixed window.
/// As an arm in every copy of `scalar_step`, it
/// changed how the generator loop compiled (`generators::in_place`) and
/// slowed generators by 5%, even where no `ClearSet` runs. The other loops
/// call it where `scalar_step` falls back.
#[inline(always)]
pub(crate) fn clear_set<const GUARDED: bool, const FIXED: bool>(
    registers: RegisterSet,
    slots: &mut Tail<'_, FIXED>,
    ip: &mut usize,
) -> ScalarStep {
    let mut step = ScalarStep::Complete;
    let mut register = registers.first;
    let mut others = registers.others;
    loop {
        if GUARDED
            && step == ScalarStep::Released
            && slots
                .slot(register)
                .as_deref()
                .is_some_and(owns_heap_values)
        {
            *ip -= 1;
            return step;
        }
        match slots.clear::<GUARDED>(register) {
            ScalarStep::Fallback => return ScalarStep::Fallback,
            ScalarStep::Released => step = ScalarStep::Released,
            ScalarStep::Complete => {}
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

/// Float arithmetic and ordered comparisons without the duplicated integer
/// overflow/modulo machinery in `fast_binary`.
#[inline(always)]
fn float_binary(operator: BinaryOp, left: f64, right: f64) -> Option<Value> {
    Some(match operator {
        BinaryOp::Add => Value::Float(left + right),
        BinaryOp::Subtract => Value::Float(left - right),
        BinaryOp::Multiply => Value::Float(left * right),
        BinaryOp::Less => Value::Bool(left < right),
        BinaryOp::LessEqual => Value::Bool(left <= right),
        BinaryOp::Greater => Value::Bool(left > right),
        BinaryOp::GreaterEqual => Value::Bool(left >= right),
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
fn binary_int_branch_step<const GUARDED: bool, const WHEN: bool, const FIXED: bool>(
    slots: &Tail<'_, FIXED>,
    op: BinaryOp,
    lhs: Reg,
    rhs: i32,
    target: Target,
    ip: &mut usize,
) -> ScalarStep {
    // An i32 literal is exactly representable in f64. Ordered comparisons
    // use PHP's numeric comparison even for NaN. Identity remains type-sensitive.
    let operand = slots.slot(lhs);
    let condition = match operand.as_deref() {
        Some(Some(Value::Int(left))) => integer_condition(op, *left, i64::from(rhs)),
        Some(Some(Value::Double(left))) => float_condition(op, left.get(), f64::from(rhs)),
        _ => None,
    };
    let Some(condition) = condition else {
        return ScalarStep::Fallback;
    };
    if condition == WHEN {
        *ip = target.index();
    }
    ScalarStep::Complete
}

/// Compare two registers and branch on the result.
#[inline(always)]
fn binary_branch_step<const GUARDED: bool, const WHEN: bool, const FIXED: bool>(
    slots: &Tail<'_, FIXED>,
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
    let other_operand = slots.slot(lhs);
    let operand = slots.slot(rhs);
    let (Some(Some(left)), Some(Some(right))) = (other_operand.as_deref(), operand.as_deref())
    else {
        return ScalarStep::Fallback;
    };
    if let (Value::Double(left), Value::Double(right)) = (left, right)
        && let Some(condition) = float_condition(op, left.get(), right.get())
    {
        if condition == WHEN {
            *ip = target.index();
        }
        return ScalarStep::Complete;
    }
    // Identity needs no coercion. References and distinct arrays can
    // still require a borrow or a recursive comparison in the value tier.
    if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
        && let Some(same) = identity_condition(left, right)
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
pub(crate) fn identity_condition(left: &Value, right: &Value) -> Option<bool> {
    phera_value::try_identical_leaf(left, right)
}

/// `AssignConst`: a copy of the file's literal into `local`. A reference
/// in the local takes the general path, as `Assign` does.
#[inline(always)]
pub(crate) fn assign_literal<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    local: Reg,
    literal: &Value,
) -> ScalarStep {
    if slots.holds_reference(local) {
        ScalarStep::Fallback
    } else {
        store::<GUARDED, _>(slots, local, literal.clone())
    }
}

/// A `FetchIndex` outside the interpreter loop, which has a step for each of
/// the two kinds of read.
#[inline(always)]
pub(crate) fn any_index_step<const GUARDED: bool, const FIXED: bool>(
    destination: Reg,
    base: Reg,
    index: Reg,
    mode: FetchMode,
    slots: &mut Tail<'_, FIXED>,
) -> ScalarStep {
    match mode {
        FetchMode::Read => array_index_step::<GUARDED, _>(destination, base, index, slots.lent()),
        FetchMode::Destructure => {
            list_index_step::<GUARDED, _>(destination, base, index, slots.lent())
        }
        _ => {
            let operands = (destination, base, index);
            quiet_index_step::<GUARDED, _>(operands, &[], slots.lent(), 0).0
        }
    }
}

/// Keep this out of scalar_step's arithmetic dispatch; every failed guard uses
/// the normal PHP offset/reference/diagnostic handler, and so does a missing
/// element.
#[inline(never)]
pub(crate) fn array_index_step<const GUARDED: bool, const FIXED: bool>(
    destination: Reg,
    base: Reg,
    index: Reg,
    mut slots: Tail<'_, FIXED>,
) -> ScalarStep {
    let slots = &mut slots;
    let operand = slots.slot(base);
    let Some(Some(Value::Array(array))) = operand.as_deref() else {
        // Not rare, but an array must not pay for asking first.
        std::hint::cold_path();
        return match operand.as_deref() {
            Some(Some(Value::String(_) | Value::InternedStr(_))) => {
                character_step::<GUARDED, _>(destination, base, index, slots)
            }
            _ => ScalarStep::Fallback,
        };
    };
    let element = match slots.slot(index).as_deref() {
        Some(Some(Value::Int(index))) => crate::array_slots::read_integer(array, *index),
        Some(Some(Value::InternedStr(key))) => array.get_interned(key),
        Some(Some(Value::String(key))) => array.get_str(key),
        _ => return ScalarStep::Fallback,
    };
    let value = match element {
        None => return ScalarStep::Fallback,
        Some(Value::Int(integer)) => {
            return store_integer::<GUARDED, _>(slots, destination, *integer);
        }
        Some(Value::Reference(cell)) => duplicate(&cell.borrow()),
        Some(value) => duplicate(value),
    };
    store::<GUARDED, _>(slots, destination, value)
}

/// `[$first] = $list`: [`array_index_step`], but a string gives a warning and
/// null here instead of its character.
#[inline(never)]
pub(crate) fn list_index_step<const GUARDED: bool, const FIXED: bool>(
    destination: Reg,
    base: Reg,
    index: Reg,
    slots: Tail<'_, FIXED>,
) -> ScalarStep {
    match slots.stored(base) {
        Some(Value::Array(_)) => array_index_step::<GUARDED, _>(destination, base, index, slots),
        _ => ScalarStep::Fallback,
    }
}

/// `$text[$i]` of a character that is there. One byte is a string that every
/// request shares, so this makes none.
#[inline(never)]
fn character_step<const GUARDED: bool, const FIXED: bool>(
    destination: Reg,
    base: Reg,
    index: Reg,
    slots: &mut Tail<'_, FIXED>,
) -> ScalarStep {
    let character = match (slots.stored(base), slots.stored(index)) {
        (Some(Value::InternedStr(text)), Some(index)) => {
            string_offset_element(text.as_bytes(), index, false)
        }
        (Some(Value::String(text)), Some(index)) => {
            string_offset_element(text.as_bytes(), index, false)
        }
        _ => None,
    };
    match character {
        Some(character) => store::<GUARDED, _>(slots, destination, character),
        None => ScalarStep::Fallback,
    }
}

/// `isset($array[$key])`, `$array[$key] ?? $other` and `empty($array[$key])`
/// with the key in a register. The null test that mostly follows is made
/// here, where a value that nothing but the test reads is not copied. Also
/// says where the loop goes on; `ip` is the next instruction.
#[inline(never)]
pub(crate) fn quiet_index_step<const GUARDED: bool, const FIXED: bool>(
    (destination, base, index): (Reg, Reg, Reg),
    code: &[Instruction],
    mut slots: Tail<'_, FIXED>,
    ip: usize,
) -> (ScalarStep, usize) {
    let slots = &mut slots;
    let mut after = ip;
    let clears = matches!(code.get(ip), Some(Instruction::Clear { reg })
        if *reg == index && *reg != destination);
    if clears {
        after += 1;
    }
    let test = null_test(code, after, destination, slots);
    let read = {
        let operand = slots.slot(index);
        match operand.as_deref() {
            Some(Some(key)) => read_element(slots, (base, key), test, code, after),
            _ => None,
        }
    };
    let Some((value, next)) = read else {
        return (ScalarStep::Fallback, ip);
    };
    if clears {
        // An integer or a string: nothing can tell when it is released.
        slots.clear::<false>(index);
    }
    match value {
        Some(value) => (store::<GUARDED, _>(slots, destination, value), next),
        None => (ScalarStep::Complete, next),
    }
}

/// Where a null test of `register` at `at` goes with null and with anything
/// else. `None` when there is no such test, for a backward jump (which counts
/// as work), and when the register holds something that must go first.
#[inline(always)]
pub(crate) fn null_test<const FIXED: bool>(
    code: &[Instruction],
    at: usize,
    register: Reg,
    slots: &Tail<'_, FIXED>,
) -> Option<(usize, usize)> {
    let (null, other) = match *code.get(at)? {
        Instruction::JumpIfNull { value, target, .. } if value == register => {
            (target.index(), at + 1)
        }
        Instruction::JumpIfNotNull { value, target, .. } if value == register => {
            (at + 1, target.index())
        }
        _ => return None,
    };
    let empty = matches!(slots.slot(register).as_deref(), Some(None));
    (empty && null > at && other > at).then_some((null, other))
}

/// The element at `key` of the array in `base`, and the instruction to go on
/// with: `after`, or where `test` leads. No value when the next instruction
/// would only clear it. The read has null for a missing element and for
/// a variable without a value; any other base or key is not for this step.
#[inline(always)]
fn read_element<const FIXED: bool>(
    slots: &Tail<'_, FIXED>,
    (base, key): (Reg, &Value),
    test: Option<(usize, usize)>,
    code: &[Instruction],
    after: usize,
) -> Option<(Option<Value>, usize)> {
    let key = phera_value::KeyRef::of(key)?;
    let held;
    let base = match slots.slot(base)?.stored() {
        Some(Value::Reference(cell)) => {
            held = cell.try_borrow().ok()?;
            Some(&*held)
        }
        base => base,
    };
    let found = match base {
        Some(Value::Array(array)) => key.get(array),
        None | Some(Value::Null) => None,
        _ => return None,
    };
    match found {
        Some(Value::Reference(cell)) => {
            let value = cell.try_borrow().ok()?;
            Some(read_result(Some(&*value), test, code, after))
        }
        found => Some(read_result(found, test, code, after)),
    }
}

/// What [`read_element`] gives for the element it found, `None` for a
/// missing one.
#[inline(always)]
pub(crate) fn read_result(
    found: Option<&Value>,
    test: Option<(usize, usize)>,
    code: &[Instruction],
    after: usize,
) -> (Option<Value>, usize) {
    let next = match test {
        Some((null, other)) => {
            let next = match matches!(found, None | Some(Value::Null)) {
                true => null,
                false => other,
            };
            if let Some(Instruction::Clear { reg }) = code.get(next)
                && let Some(
                    Instruction::JumpIfNull { value, .. }
                    | Instruction::JumpIfNotNull { value, .. },
                ) = code.get(after)
                && reg == value
            {
                return (None, next + 1);
            }
            next
        }
        None => after,
    };
    let value = match found {
        Some(value) => duplicate(value),
        None => Value::Null,
    };
    (Some(value), next)
}

/// Runs a simple store that fell back only because the register it writes
/// holds an array or an object: the old value is taken out and returned,
/// for the caller to drop and then look for a due destructor. `None` (and
/// nothing changed) for any other instruction or case; the general handler
/// then runs it. It does its few writes itself rather than through
/// [`scalar_step`], whose code is best left with a single caller.
pub(crate) fn releasing_step<const FIXED: bool>(
    instruction: Instruction,
    slots: &mut Tail<'_, FIXED>,
) -> Option<Value> {
    let (register, value) = match instruction {
        Instruction::LoadInt { dst, value } => (dst, Some(Value::Int(i64::from(value)))),
        Instruction::LoadNull { dst } => (dst, Some(Value::Null)),
        Instruction::LoadBool { dst, value } => (dst, Some(Value::Bool(value))),
        Instruction::Clear { reg } => (reg, None),
        Instruction::UnsetLocal { local } => (local, None),
        Instruction::Move { dst, src } | Instruction::Assign { local: dst, src } => {
            // A PHP reference or a missing value needs the general handler.
            let value = match slots.slot(src).as_deref() {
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
