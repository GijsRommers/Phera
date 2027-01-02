//! Simple instructions on values other than integers, inside the
//! interpreter loop.
//!
//! ```php
//! if ($name === 'id') { ... }        // Binary Identical on two strings
//! $label = $prefix . $name;           // Binary Concat
//! $timeout = $options['timeout'] ?? 30;  // FetchIndex with a string key, JumpIfNull
//! if (!$done) { ... }                 // Unary Not
//! $items = [];                        // NewArray
//! $key = (string) $id;                // Cast to string, of an integer or a string
//! ```
//!
//! `crate::fast` does integer instructions inline in the loop. These are
//! the next most common simple instructions in framework code. Leaving the
//! loop for one of them costs several hundred machine instructions (the
//! loop's state is stored, the general handler finds the frame again, and
//! the loop starts over), so they are done here, in one function kept out
//! of line so that the loop's own code stays as it is.
//!
//! An operator is taken here only when both operands are null, booleans,
//! integers, floats or strings, or when adding two arrays. Only the value layer's
//! own operator is involved: no `__toString`, no comparison of objects, no
//! PHP code. `===` and `!==` take any operands: identity compares objects
//! by identity and arrays element by element, and runs no PHP code. The operator runs with a sink that only notes whether it
//! raised a warning, a notice or a deprecation, or asked for the request's
//! `precision` setting (a float turned into a string). If it did, or it
//! failed (`"abc" * 2` throws), the result is dropped before anything is
//! written and the general handler runs the instruction again with every
//! PHP rule. Doing the operator twice is safe because on these operands it
//! changes nothing.

use phera_value::Shared;
use std::cell::Cell;

use phera_bytecode::{BinaryOp, CastKind, FetchMode, Instruction, Reg, Target, UnaryOp};
use phera_value::{
    ArrayKey, Diagnostics, PhpArray, StrRef, Value, smart_strcmp, threeway, to_bool,
};

use crate::fast::{ScalarStep, store};

/// `(string) $value` for an integer, a string, a boolean or null: the
/// digits as PHP writes them, the string itself, `"1"` or `""`. Any other
/// operand (a float follows the precision setting, an array warns, an
/// object may run `__toString`) converts in the general handler.
fn cast_to_string(operand: Option<&Option<Value>>) -> Option<Value> {
    match operand? {
        Some(value @ (Value::Int(_) | Value::Boolean(_) | Value::Null)) => {
            phera_value::to_string_value(value, &mut phera_value::NoDiagnostics).ok()
        }
        Some(Value::String(text)) => Some(Value::String(text.clone())),
        Some(Value::InternedStr(text)) => Some(Value::InternedStr(text)),
        _ => None,
    }
}

/// `(bool) $value` for anything but an object (which may convert itself),
/// a resource and a NaN (which warns).
fn cast_to_bool(operand: Option<&Option<Value>>) -> Option<Value> {
    match operand? {
        Some(Value::Double(float)) if float.get().is_nan() => None,
        Some(
            value @ (Value::Null
            | Value::Boolean(_)
            | Value::Int(_)
            | Value::Double(_)
            | Value::InternedStr(_)
            | Value::String(_)
            | Value::Array(_)),
        ) => Some(Value::Bool(to_bool(value))),
        _ => None,
    }
}

/// `(int) $value` for null, a boolean, a string or an array, which convert
/// without a diagnostic (a string clamps silently). A float, an object or a
/// resource converts elsewhere.
fn cast_to_int(operand: Option<&Option<Value>>) -> Option<Value> {
    match operand? {
        Some(
            value @ (Value::Null
            | Value::Boolean(_)
            | Value::InternedStr(_)
            | Value::String(_)
            | Value::Array(_)),
        ) => phera_value::to_int(value, &mut phera_value::NoDiagnostics)
            .ok()
            .map(Value::Int),
        _ => None,
    }
}

/// Keep the large operator dispatch outside the scalar loop. Pass the IP
/// by value so the caller can keep its copy in a register across the call.
///
/// `.`, `.=` and `+` have functions of their own: the one for all operators
/// saves every register and makes a large frame before it looks at any. Each
/// gives the whole answer, `ip` included, so that this one only jumps to it.
#[inline(never)]
pub(crate) fn value_step_on_window<const GUARDED: bool>(
    instruction: &Instruction,
    slots: &mut crate::calls::registers::Tail<'_>,
    ip: usize,
) -> (ScalarStep, usize) {
    match *instruction {
        Instruction::Binary {
            op: BinaryOp::Concat,
            dst,
            lhs,
            rhs,
        } => concat_step::<GUARDED>(slots, dst, (lhs, rhs), ip),
        Instruction::AssignOp {
            op: BinaryOp::Concat,
            local,
            src,
        } if local != src => assign_concat_step(slots, local, src, ip),
        Instruction::Binary {
            op: BinaryOp::Add,
            dst,
            lhs,
            rhs,
        } => add_step::<GUARDED>(slots, dst, (lhs, rhs), ip),
        _ => any_value_step::<GUARDED>(instruction, slots, ip),
    }
}

/// `$left + $right`, as [`binary_value`] does it, but with two arrays going
/// straight to their union.
#[inline(never)]
fn add_step<const GUARDED: bool>(
    slots: &mut crate::calls::registers::Tail<'_>,
    dst: Reg,
    (lhs, rhs): (Reg, Reg),
    ip: usize,
) -> (ScalarStep, usize) {
    let sum = match (
        slots.get(lhs.index()).as_deref(),
        slots.get(rhs.index()).as_deref(),
    ) {
        (Some(Some(left @ Value::Array(_))), Some(Some(right @ Value::Array(_)))) => {
            phera_value::add(left, right, &mut phera_value::NoDiagnostics).ok()
        }
        _ => {
            let step = binary_value::<GUARDED>(slots, BinaryOp::Add, dst, (lhs, rhs));
            return (step, ip);
        }
    };
    let step = match sum {
        Some(sum) => store::<GUARDED, _>(slots, dst, sum),
        None => ScalarStep::Fallback,
    };
    (step, ip)
}

/// `$left . $right`, as [`binary_value`] does it.
#[inline(never)]
fn concat_step<const GUARDED: bool>(
    slots: &mut crate::calls::registers::Tail<'_>,
    dst: Reg,
    operands: (Reg, Reg),
    ip: usize,
) -> (ScalarStep, usize) {
    let step = binary_value::<GUARDED>(slots, BinaryOp::Concat, dst, operands);
    (step, ip)
}

/// `$local .= $src`, as [`assign_concat_plain`] does it.
#[inline(never)]
fn assign_concat_step(
    slots: &mut crate::calls::registers::Tail<'_>,
    local: Reg,
    src: Reg,
    ip: usize,
) -> (ScalarStep, usize) {
    (assign_concat_plain(slots, local, src), ip)
}

#[inline(never)]
fn any_value_step<const GUARDED: bool>(
    instruction: &Instruction,
    slots: &mut crate::calls::registers::Tail<'_>,
    mut ip: usize,
) -> (ScalarStep, usize) {
    let result = value_step::<GUARDED>(instruction, slots, &mut ip);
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
    slots: &mut crate::calls::registers::Tail<'_>,
    ip: &mut usize,
) -> ScalarStep {
    match *instruction {
        Instruction::Binary { op, dst, lhs, rhs } => {
            binary_value::<GUARDED>(slots, op, dst, (lhs, rhs))
        }
        Instruction::BinaryInt { op, dst, lhs, rhs } => {
            binary_int_value::<GUARDED>(slots, op, dst, (lhs, rhs))
        }
        Instruction::AssignOp { op, local, src } => {
            assign_op_value::<GUARDED>(slots, op, local, src, false)
        }
        Instruction::AssignOpTake { op, local, src } => {
            assign_op_value::<GUARDED>(slots, op, local, src, true)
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
            let other_operand = slots.get(lhs.index());
            let operand = slots.get(rhs.index());
            let (Some(Some(left)), Some(Some(right))) =
                (other_operand.as_deref(), operand.as_deref())
            else {
                return ScalarStep::Fallback;
            };
            let when = matches!(instruction, Instruction::BinaryBranchIf { .. });
            branch_on_binary(op, &left.deref(), &right.deref(), target, when, ip)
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
            let operand = slots.get(lhs.index());
            let Some(Some(left)) = operand.as_deref() else {
                return ScalarStep::Fallback;
            };
            let when = matches!(instruction, Instruction::BinaryIntBranchIf { .. });
            branch_on_binary(
                op,
                &left.deref(),
                &Value::Int(i64::from(rhs)),
                target,
                when,
                ip,
            )
        }
        Instruction::Unary { op, dst, src } => unary_value::<GUARDED>(slots, op, dst, src),
        Instruction::Cast { to, dst, src } => cast_value::<GUARDED>(slots, to, dst, src),
        Instruction::JumpIfNull {
            value,
            target,
            quiet,
        } => jump_on_null(slots, (value, quiet), target, true, ip),
        Instruction::JumpIfNotNull {
            value,
            target,
            quiet,
        } => jump_on_null(slots, (value, quiet), target, false, ip),
        Instruction::NewArray { dst, capacity } => {
            store::<GUARDED, _>(slots, dst, crate::arrays::new_array(capacity))
        }
        Instruction::ArraySet { array, key, src } => array_set(slots, array, key, src),
        Instruction::ArrayPush { array, src } => array_push(slots, array, src),
        Instruction::ArrayKeyExists { dst, key, array } => {
            array_key_exists::<GUARDED>(slots, dst, key, array)
        }
        Instruction::FetchIndex {
            dst,
            base,
            index,
            mode,
            ..
        } => fetch_index_value::<GUARDED>(slots, dst, (base, index), mode),
        _ => ScalarStep::Fallback,
    }
}

/// `Binary`: `$left . $right`, `$a === $b`, `$x + $y` on plain values.
#[inline(always)]
pub(crate) fn binary_value<const GUARDED: bool>(
    slots: &mut crate::calls::registers::Tail<'_>,
    op: BinaryOp,
    dst: Reg,
    (lhs, rhs): (Reg, Reg),
) -> ScalarStep {
    if op == BinaryOp::Concat && dst == lhs && concat_in_place(slots, lhs, rhs) {
        return ScalarStep::Complete;
    }
    let other_operand = slots.get(lhs.index());
    let operand = slots.get(rhs.index());
    let (Some(Some(left)), Some(Some(right))) = (other_operand.as_deref(), operand.as_deref())
    else {
        return ScalarStep::Fallback;
    };
    let left = left.deref();
    let right = right.deref();
    let result = plain_binary(op, &left, &right);
    drop(left);
    drop(right);
    match result {
        Some(value) => store::<GUARDED, _>(slots, dst, value),
        None => ScalarStep::Fallback,
    }
}

/// `$a <=> $b` on two numbers or two strings: -1, 0 or 1.
#[inline(always)]
fn plain_order(left: &Value, right: &Value) -> Option<i64> {
    Some(match (left, right) {
        (Value::Int(left), Value::Int(right)) => left.cmp(right) as i64,
        (Value::Double(left), Value::Double(right)) => threeway(left.get(), right.get()).into(),
        (Value::String(_) | Value::InternedStr(_), Value::String(_) | Value::InternedStr(_)) => {
            smart_strcmp(left.as_str_bytes()?, right.as_str_bytes()?).into()
        }
        _ => return None,
    })
}

/// `<=>` on a register window, for [`plain_order`]'s operands.
#[inline]
pub(crate) fn order_step<const GUARDED: bool, const FIXED: bool>(
    slots: &mut crate::calls::registers::Tail<'_, FIXED>,
    dst: Reg,
    (lhs, rhs): (Reg, Reg),
) -> ScalarStep {
    let order = {
        let (left, right) = (slots.slot(lhs), slots.slot(rhs));
        match (left.as_deref(), right.as_deref()) {
            (Some(Some(left)), Some(Some(right))) => plain_order(left, right),
            _ => None,
        }
    };
    match order {
        Some(order) => store::<GUARDED, _>(slots, dst, Value::Int(order)),
        None => ScalarStep::Fallback,
    }
}

/// `BinaryInt`: a binary operator with an integer literal on the right.
#[inline(always)]
pub(crate) fn binary_int_value<const GUARDED: bool>(
    slots: &mut crate::calls::registers::Tail<'_>,
    op: BinaryOp,
    dst: Reg,
    (lhs, rhs): (Reg, i32),
) -> ScalarStep {
    let operand = slots.get(lhs.index());
    let Some(Some(left)) = operand.as_deref() else {
        return ScalarStep::Fallback;
    };
    let left = left.deref();
    let right = Value::Int(i64::from(rhs));
    let result = plain_binary(op, &left, &right);
    drop(left);
    match result {
        Some(value) => store::<GUARDED, _>(slots, dst, value),
        None => ScalarStep::Fallback,
    }
}

/// `AssignOp` (`taking == false`) or `AssignOpTake`: `$local <op>= $src`,
/// the latter also emptying the dead temporary `src`.
#[inline(always)]
pub(crate) fn assign_op_value<const GUARDED: bool>(
    slots: &mut crate::calls::registers::Tail<'_>,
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
            .is_some_and(|x| crate::fast::owns_heap_values(&x))
    {
        return ScalarStep::Fallback;
    }
    let step = if op == BinaryOp::Add
        && matches!(
            slots.get(local.index()).as_deref(),
            Some(Some(Value::Array(_)))
        )
        && crate::operators::assign_array_union(slots, local, src)
    {
        ScalarStep::Complete
    } else if op == BinaryOp::Concat {
        assign_concat_plain(slots, local, src)
    } else {
        let other_operand = slots.get(local.index());
        let operand = slots.get(src.index());
        let (Some(Some(left)), Some(Some(right))) = (other_operand.as_deref(), operand.as_deref())
        else {
            return ScalarStep::Fallback;
        };
        if left.is_reference() {
            return ScalarStep::Fallback;
        }
        let right = right.deref();
        let result = plain_binary(op, left, &right);
        drop(right);
        match result {
            Some(value) => store::<GUARDED, _>(slots, local, value),
            None => return ScalarStep::Fallback,
        }
    };
    if taking && step != ScalarStep::Fallback {
        slots.clear::<false>(src);
    }
    step
}

/// `Unary`: `!$x`, `-$x`, `~$x`, `+$x` on a plain value.
#[inline(always)]
pub(crate) fn unary_value<const GUARDED: bool>(
    slots: &mut crate::calls::registers::Tail<'_>,
    op: UnaryOp,
    dst: Reg,
    src: Reg,
) -> ScalarStep {
    let operand = slots.get(src.index());
    let Some(Some(value)) = operand.as_deref() else {
        return ScalarStep::Fallback;
    };
    let result = quiet_unary(op, &value.deref());
    match result {
        Some(value) => store::<GUARDED, _>(slots, dst, value),
        None => ScalarStep::Fallback,
    }
}

/// `Cast` to a string, an integer, a boolean or a float, where the
/// conversion raises nothing.
#[inline(always)]
pub(crate) fn cast_value<const GUARDED: bool>(
    slots: &mut crate::calls::registers::Tail<'_>,
    to: CastKind,
    dst: Reg,
    src: Reg,
) -> ScalarStep {
    if dst == src
        && matches!(
            (to, slots.get(src.index()).as_deref()),
            (
                CastKind::String,
                Some(Some(Value::InternedStr(_) | Value::String(_)))
            ) | (CastKind::Array, Some(Some(Value::Array(_))))
                | (CastKind::Bool, Some(Some(Value::Boolean(_))))
                | (CastKind::Int, Some(Some(Value::Int(_))))
                | (CastKind::Float, Some(Some(Value::Double(_))))
        )
    {
        return ScalarStep::Complete;
    }
    let value = cast_operand(to, slots.get(src.index()).as_deref());
    match value {
        Some(value) => store::<GUARDED, _>(slots, dst, value),
        None => ScalarStep::Fallback,
    }
}

pub(crate) fn cast_operand(to: CastKind, operand: Option<&Option<Value>>) -> Option<Value> {
    match to {
        CastKind::String => cast_to_string(operand),
        CastKind::Int => match operand {
            Some(Some(Value::Int(value))) => Some(Value::Int(*value)),
            Some(Some(Value::Double(value)))
                if value.get().is_finite()
                    && value.get() >= -9223372036854775808.0
                    && value.get() < 9223372036854775808.0 =>
            {
                Some(Value::Int(value.get() as i64))
            }
            other => cast_to_int(other),
        },
        CastKind::Bool => cast_to_bool(operand),
        CastKind::Float => match operand {
            Some(Some(Value::Double(value))) => Some(Value::Float(value.get())),
            Some(Some(Value::Int(value))) => Some(Value::Float(*value as f64)),
            _ => None,
        },
        CastKind::Array => match operand {
            Some(Some(Value::Array(value))) => Some(Value::Array(value.clone())),
            Some(Some(Value::Null)) => Some(crate::arrays::new_array(0)),
            Some(Some(
                value @ (Value::Int(_)
                | Value::Double(_)
                | Value::Boolean(_)
                | Value::InternedStr(_)
                | Value::String(_)),
            )) => Some(Value::from(phera_value::PhpArray::from_values(
                [value.clone()],
                1,
            ))),
            _ => None,
        },
        _ => None,
    }
}

/// `FetchIndex` of an array element or string offset by an integer or
/// string key.
#[inline(always)]
pub(crate) fn fetch_index_value<const GUARDED: bool>(
    slots: &mut crate::calls::registers::Tail<'_>,
    dst: Reg,
    (base, index): (Reg, Reg),
    mode: FetchMode,
) -> ScalarStep {
    let element = array_element(slots, base, index, mode);
    match element {
        Some(value) => store::<GUARDED, _>(slots, dst, value),
        None => ScalarStep::Fallback,
    }
}

/// `$local .= $src` in-place for plain non-reference strings without leaving
/// `Machine::run` or allocating a temporary string copy of `$src`.
#[inline(always)]
pub(crate) fn assign_concat_plain(
    slots: &mut crate::calls::registers::Tail<'_>,
    local: Reg,
    src: Reg,
) -> ScalarStep {
    if concat_in_place(slots, local, src) {
        ScalarStep::Complete
    } else {
        ScalarStep::Fallback
    }
}

/// `Binary Concat` whose result replaces its left operand, as string
/// interpolation and a literal `sprintf()` build their text:
///
/// ```php
/// $key = "{$class}:{$method}:{$id}";        // r = 'x' . $class; r = r . ':'; ...
/// $key = sprintf('%s:%s:%d', $a, $b, $n);   // the same chain
/// ```
///
/// A string on the left gets the right operand's bytes (a string's, or an
/// integer's digits) appended where it is, instead of a new string for
/// every piece. `false`, with nothing changed, for any other operands.
pub(crate) fn concat_in_place<const FIXED: bool>(
    slots: &mut crate::calls::registers::Tail<'_, FIXED>,
    target: Reg,
    operand: Reg,
) -> bool {
    let Some((target, source)) = slots.target_source(target, operand) else {
        return false;
    };
    let Some(operand) = source.as_ref() else {
        return false;
    };
    append_operand(target, operand)
}

/// A plain string or an integer can be appended without PHP coercion or
/// a temporary string. Other operands must run the full diagnostic path.
pub(crate) fn append_operand(target: &mut Value, operand: &Value) -> bool {
    let Some(left) = target.as_str_bytes() else {
        return false;
    };
    let digits;
    let more: &[u8] = match operand {
        Value::String(more) => more.as_bytes(),
        Value::InternedStr(more) => more.as_bytes(),
        Value::Int(number) => {
            digits = phera_value::integer_digits(*number);
            &digits.0[digits.1..]
        }
        _ => return false,
    };
    if left.is_empty() {
        *target = if matches!(operand, Value::Int(_)) {
            Value::from(more)
        } else {
            operand.clone()
        };
        return true;
    }
    if more.is_empty() {
        return true;
    }
    match target {
        Value::String(text) => {
            if !text.try_append_growing(more) {
                return false;
            }
        }
        Value::InternedStr(text) => {
            let grown = phera_value::PhpString::concat_growing(text.as_bytes(), more);
            if grown.is_empty() {
                return false;
            }
            *target = Value::String(grown);
        }
        _ => return false,
    }
    true
}

/// `ArraySet`: `$array[$key] = $src` during array literal construction when
/// `array` is an array, `key` is an integer or string, and `src` is defined.
#[inline(always)]
pub(crate) fn array_set(
    slots: &mut crate::calls::registers::Tail<'_>,
    array: Reg,
    key: Reg,
    src: Reg,
) -> ScalarStep {
    let array_key = match slots.get(key.index()).as_deref() {
        Some(Some(Value::Int(integer))) => ArrayKey::Int(*integer),
        Some(Some(Value::InternedStr(string))) => match string.numeric_key() {
            Some(integer) => ArrayKey::Int(integer),
            None => ArrayKey::Interned(string),
        },
        Some(Some(Value::String(string))) => ArrayKey::from_string(string.clone()),
        _ => return ScalarStep::Fallback,
    };
    let operand = slots.get(src.index());
    let Some(Some(source)) = operand.as_deref() else {
        return ScalarStep::Fallback;
    };
    let value = source.deref().clone();
    let Some(target) = slots.array_mut(array) else {
        return ScalarStep::Fallback;
    };
    Shared::make_mut(target).insert(array_key, value);
    ScalarStep::Complete
}

/// `ArrayPush`: `$array[] = $src` during array literal construction when
/// `array` is an array and `src` is defined.
#[inline(always)]
pub(crate) fn array_push(
    slots: &mut crate::calls::registers::Tail<'_>,
    array: Reg,
    src: Reg,
) -> ScalarStep {
    let operand = slots.get(src.index());
    let Some(Some(source)) = operand.as_deref() else {
        return ScalarStep::Fallback;
    };
    let value = source.deref().clone();
    let Some(target) = slots.array_mut(array) else {
        return ScalarStep::Fallback;
    };
    match Shared::make_mut(target).push(value) {
        Ok(_) => ScalarStep::Complete,
        Err(_) => ScalarStep::Fallback,
    }
}

/// `array_key_exists($key, $array)` of an array and an integer, boolean or
/// string key; `None` for anything else, which the call answers.
#[inline]
pub(crate) fn key_exists(key: &Value, array: &Value) -> Option<bool> {
    let Value::Array(array) = array else {
        return None;
    };
    Some(match key {
        Value::Int(integer) => array.get_int(*integer).is_some(),
        Value::Boolean(boolean) => array.get_int(i64::from(boolean.get())).is_some(),
        Value::InternedStr(string) => array.contains_interned(string),
        Value::String(string) => array.get_str(string).is_some(),
        _ => return None,
    })
}

/// `ArrayKeyExists`: `array_key_exists($key, $array)` for an array and plain key.
#[inline(always)]
pub(crate) fn array_key_exists<const GUARDED: bool>(
    slots: &mut crate::calls::registers::Tail<'_>,
    dst: Reg,
    key: Reg,
    array: Reg,
) -> ScalarStep {
    let found = {
        let other_operand = slots.get(key.index());
        let operand = slots.get(array.index());
        let (Some(Some(key_val)), Some(Some(array_val))) =
            (other_operand.as_deref(), operand.as_deref())
        else {
            return ScalarStep::Fallback;
        };
        match key_exists(&key_val.deref(), &array_val.deref()) {
            Some(found) => found,
            None => return ScalarStep::Fallback,
        }
    };
    store::<GUARDED, _>(slots, dst, Value::Bool(found))
}

/// `JumpIfNull` (`when_null`) or `JumpIfNotNull`. An unset register is null
/// for a `quiet` test (`$undef ?? 1`). Any other test of one falls back: the
/// general handler warns when it is a named local, as in PHP for
/// `$undef === null`.
#[inline(always)]
fn jump_on_null(
    slots: &crate::calls::registers::Tail<'_>,
    (register, quiet): (Reg, bool),
    target: Target,
    when_null: bool,
    ip: &mut usize,
) -> ScalarStep {
    let is_null = match slots.get(register.index()).as_deref() {
        Some(Some(value)) => value.is_null(),
        Some(None) if quiet => true,
        _ => return ScalarStep::Fallback,
    };
    if is_null == when_null {
        *ip = target.index();
    }
    ScalarStep::Complete
}

/// `$array[$key]` with an integer or string key. A read gives an element
/// that is present (a missing one warns). A quiet read (`??`, `isset`,
/// `empty`) gives null for a missing element, or for an unset or null
/// variable, without a diagnostic, as the general handler does; what is
/// then tested of the value is the next instruction's business. A string
/// offset, an object with `ArrayAccess`, any other key type: `None`.
#[inline(always)]
pub(crate) fn array_element(
    slots: &crate::calls::registers::Tail<'_>,
    base: Reg,
    index: Reg,
    mode: FetchMode,
) -> Option<Value> {
    let quiet = match mode {
        FetchMode::Read | FetchMode::Destructure => false,
        FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty => true,
    };
    let operand = slots.get(index.index());
    let key = operand.as_deref()?.as_ref()?;
    if !matches!(
        key,
        Value::Int(_) | Value::InternedStr(_) | Value::String(_)
    ) {
        return None;
    }
    match slots.get(base.index()).as_deref()? {
        Some(Value::Array(array)) => array_lookup_key(array, key, quiet),
        Some(Value::Reference(cell)) => {
            let borrowed = cell.try_borrow().ok()?;
            match &*borrowed {
                Value::Array(array) => array_lookup_key(array, key, quiet),
                _ => None,
            }
        }
        Some(Value::InternedStr(string)) if mode != FetchMode::Destructure => {
            string_offset_element(string.as_bytes(), key, quiet)
        }
        Some(Value::String(string)) if mode != FetchMode::Destructure => {
            string_offset_element(string.as_bytes(), key, quiet)
        }
        None | Some(Value::Null) if quiet => Some(Value::Null),
        _ => None,
    }
}

#[inline(always)]
fn array_lookup_key(array: &PhpArray, key: &Value, quiet: bool) -> Option<Value> {
    let found = match key {
        Value::Int(integer) => array.get_int(*integer),
        Value::InternedStr(string) => array.get_interned(string),
        Value::String(string) => array.get_str(string),
        _ => unreachable!("checked above"),
    };
    match found {
        Some(value) => Some(crate::fast::duplicate(&value.deref())),
        None if quiet => Some(Value::Null),
        None => None,
    }
}

/// `$string[$int_index]` when the index is an integer: returns the single-byte
/// string, or `null` in quiet mode when out of bounds. Out-of-bounds reads fall
/// back for PHP's warning.
#[inline(always)]
pub(crate) fn string_offset_element(bytes: &[u8], key: &Value, quiet: bool) -> Option<Value> {
    let Value::Int(index) = *key else {
        return None;
    };
    let from_start = if index < 0 {
        (bytes.len() as i64).checked_add(index)?
    } else {
        index
    };
    match usize::try_from(from_start)
        .ok()
        .and_then(|pos| bytes.get(pos))
    {
        Some(byte) => Some(Value::from_bytes(std::slice::from_ref(byte))),
        None if quiet => Some(Value::Null),
        None => None,
    }
}

/// `===`, which raises nothing.
pub(crate) fn identical(left: &Value, right: &Value) -> bool {
    phera_value::try_identical_leaf(left, right).unwrap_or_else(|| {
        let mut silent = Silent {
            raised: Cell::new(false),
        };
        phera_value::strict_equals(left, right, &mut silent).is_ok_and(|same| to_bool(&same))
    })
}

/// Whether a value is one the value layer's operators handle alone.
#[inline(always)]
fn is_plain(value: &Value) -> bool {
    matches!(
        value,
        Value::Null
            | Value::Boolean(_)
            | Value::Int(_)
            | Value::Double(_)
            | Value::InternedStr(_)
            | Value::String(_)
    )
}

/// A binary operator, if it needs nothing but the value layer and raises
/// nothing: a string comparison by bytes, an integer or float operator, a
/// concatenation of strings and integers, or else the general operator
/// with a silent sink. One dispatch on the operator, then on the operands.
#[inline(always)]
pub(crate) fn plain_binary(op: BinaryOp, left: &Value, right: &Value) -> Option<Value> {
    match op {
        BinaryOp::Identical | BinaryOp::NotIdentical | BinaryOp::Equal | BinaryOp::NotEqual => {
            if let Some(equal) = simple_comparison(op, left, right) {
                return Some(Value::Bool(equal));
            }
        }
        BinaryOp::Spaceship => {
            if let Some(order) = plain_order(left, right) {
                return Some(Value::Int(order));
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
    // Array union compares keys only. Even values with user-defined methods
    // or references are copied by the ordinary PHP array implementation.
    if operator == BinaryOp::Add && matches!((left, right), (Value::Array(_), Value::Array(_))) {
        return phera_value::add(left, right, &mut phera_value::NoDiagnostics).ok();
    }
    // Identity runs no PHP code on any operands: objects are compared by
    // identity, arrays element by element with `===`.
    let identity = matches!(operator, BinaryOp::Identical | BinaryOp::NotIdentical);
    if !identity && (!is_plain(left) || !is_plain(right)) {
        let (Value::Object(left), Value::Object(right)) = (left, right) else {
            return None;
        };
        let mut sink = Silent::default();
        let value = crate::object_comparison::quiet_order(operator, left, right, &mut sink)?;
        return sink.quiet().then_some(value);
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
        (Value::Boolean(a), Value::Boolean(b)) => return Some((a.get() == b.get()) == equal),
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
fn branch_on_binary(
    op: BinaryOp,
    left: &Value,
    right: &Value,
    target: Target,
    when: bool,
    ip: &mut usize,
) -> ScalarStep {
    match binary_condition(op, left, right) {
        Some(holds) => {
            if holds == when {
                *ip = target.index();
            }
            ScalarStep::Complete
        }
        None => ScalarStep::Fallback,
    }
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
