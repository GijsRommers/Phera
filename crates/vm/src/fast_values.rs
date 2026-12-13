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
//! integers, floats or strings, because then nothing but the value layer's
//! own operator is involved: no `__toString`, no comparison of objects, no
//! PHP code. `===` and `!==` take any operands: identity compares objects
//! by identity and arrays element by element, and runs no PHP code. The operator runs with a sink that only notes whether it
//! raised a warning, a notice or a deprecation, or asked for the request's
//! `precision` setting (a float turned into a string). If it did, or it
//! failed (`"abc" * 2` throws), the result is dropped before anything is
//! written and the general handler runs the instruction again with every
//! PHP rule. Doing the operator twice is safe because on these operands it
//! changes nothing.

use std::cell::Cell;

use phera_bytecode::{BinaryOp, CastKind, FetchMode, Instruction, Reg, Target, UnaryOp};
use phera_value::{
    ArrayKey, Diagnostics, InlineStr, InternedStr, PhpArray, StrRef, Value, to_bool,
};

use crate::fast::{ScalarStep, store};

/// `(string) $value` for an integer, a string, a boolean or null: the
/// digits as PHP writes them, the string itself, `"1"` or `""`. Any other
/// operand (a float follows the precision setting, an array warns, an
/// object may run `__toString`) converts in the general handler.
fn cast_to_string(operand: Option<&Option<Value>>) -> Option<Value> {
    match operand? {
        Some(value @ (Value::Int(_) | Value::Bool(_) | Value::Null)) => {
            phera_value::to_string_value(value, &mut phera_value::NoDiagnostics).ok()
        }
        Some(Value::String(text)) => Some(Value::String(text.clone())),
        Some(Value::InlineStr(text)) => Some(Value::InlineStr(*text)),
        Some(Value::InternedStr(text)) => Some(Value::InternedStr(text)),
        _ => None,
    }
}

/// `(bool) $value` for anything but an object (which may convert itself),
/// a resource and a NaN (which warns).
fn cast_to_bool(operand: Option<&Option<Value>>) -> Option<Value> {
    match operand? {
        Some(Value::Float(float)) if float.is_nan() => None,
        Some(
            value @ (Value::Null
            | Value::Bool(_)
            | Value::Int(_)
            | Value::Float(_)
            | Value::InternedStr(_)
            | Value::EmptyArray
            | Value::InlineStr(_)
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
            | Value::Bool(_)
            | Value::InternedStr(_)
            | Value::EmptyArray
            | Value::InlineStr(_)
            | Value::String(_)
            | Value::Array(_)),
        ) => phera_value::to_int(value, &mut phera_value::NoDiagnostics)
            .ok()
            .map(Value::Int),
        _ => None,
    }
}

/// Runs `instruction` if it is one of the cases above; `Fallback`, with
/// nothing changed, for anything else. Inlined into its one caller,
/// `Machine::value_step`, which is out of line.
///
/// Each case is its own function, so that native AOT code
/// (`crate::native_aot`), which knows its instruction already, calls the
/// case without building an `Instruction` or passing this `match`.
#[inline(always)]
pub(crate) fn value_step<const GUARDED: bool>(
    instruction: &Instruction,
    slots: &mut [Option<Value>],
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
            let (Some(Some(left)), Some(Some(right))) =
                (slots.get(lhs.index()), slots.get(rhs.index()))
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
            let Some(Some(left)) = slots.get(lhs.index()) else {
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
        Instruction::JumpIfNull { value, target } => jump_on_null(slots, value, target, true, ip),
        Instruction::JumpIfNotNull { value, target } => {
            jump_on_null(slots, value, target, false, ip)
        }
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
    slots: &mut [Option<Value>],
    op: BinaryOp,
    dst: Reg,
    (lhs, rhs): (Reg, Reg),
) -> ScalarStep {
    if op == BinaryOp::Concat && dst == lhs && concat_in_place(slots, lhs, rhs) {
        return ScalarStep::Complete;
    }
    let (Some(Some(left)), Some(Some(right))) = (slots.get(lhs.index()), slots.get(rhs.index()))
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

/// `BinaryInt`: a binary operator with an integer literal on the right.
#[inline(always)]
pub(crate) fn binary_int_value<const GUARDED: bool>(
    slots: &mut [Option<Value>],
    op: BinaryOp,
    dst: Reg,
    (lhs, rhs): (Reg, i32),
) -> ScalarStep {
    let Some(Some(left)) = slots.get(lhs.index()) else {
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
    slots: &mut [Option<Value>],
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
            .is_some_and(crate::fast::owns_heap_values)
    {
        return ScalarStep::Fallback;
    }
    let step = if op == BinaryOp::Concat {
        assign_concat_plain(slots, local, src)
    } else {
        let (Some(Some(left)), Some(Some(right))) =
            (slots.get(local.index()), slots.get(src.index()))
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
    if taking
        && step != ScalarStep::Fallback
        && let Some(slot) = slots.get_mut(src.index())
    {
        *slot = None;
    }
    step
}

/// `Unary`: `!$x`, `-$x`, `~$x`, `+$x` on a plain value.
#[inline(always)]
pub(crate) fn unary_value<const GUARDED: bool>(
    slots: &mut [Option<Value>],
    op: UnaryOp,
    dst: Reg,
    src: Reg,
) -> ScalarStep {
    let Some(Some(value)) = slots.get(src.index()) else {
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
    slots: &mut [Option<Value>],
    to: CastKind,
    dst: Reg,
    src: Reg,
) -> ScalarStep {
    let value = match to {
        CastKind::String => cast_to_string(slots.get(src.index())),
        CastKind::Int => match slots.get(src.index()) {
            Some(Some(Value::Int(value))) => Some(Value::Int(*value)),
            Some(Some(Value::Float(value)))
                if value.is_finite()
                    && *value >= -9223372036854775808.0
                    && *value < 9223372036854775808.0 =>
            {
                Some(Value::Int(*value as i64))
            }
            other => cast_to_int(other),
        },
        CastKind::Bool => cast_to_bool(slots.get(src.index())),
        CastKind::Float => match slots.get(src.index()) {
            Some(Some(Value::Float(value))) => Some(Value::Float(*value)),
            Some(Some(Value::Int(value))) => Some(Value::Float(*value as f64)),
            _ => None,
        },
        CastKind::Array => match slots.get(src.index()) {
            Some(Some(Value::EmptyArray)) => Some(Value::EmptyArray),
            Some(Some(Value::Array(value))) => Some(Value::Array(value.clone())),
            _ => None,
        },
        _ => None,
    };
    match value {
        Some(value) => store::<GUARDED, _>(slots, dst, value),
        None => ScalarStep::Fallback,
    }
}

/// `FetchIndex` of an array element or string offset by an integer or
/// string key.
#[inline(always)]
pub(crate) fn fetch_index_value<const GUARDED: bool>(
    slots: &mut [Option<Value>],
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
pub(crate) fn assign_concat_plain(slots: &mut [Option<Value>], local: Reg, src: Reg) -> ScalarStep {
    let Ok([Some(target), Some(source)]) = slots.get_disjoint_mut([local.index(), src.index()])
    else {
        return ScalarStep::Fallback;
    };
    if assign_concat_strings(target, source) {
        ScalarStep::Complete
    } else {
        ScalarStep::Fallback
    }
}

/// Appends a string, keeping the existing storage for an empty right side
/// and sharing the right side for an empty left side.
pub(crate) fn assign_concat_strings(target: &mut Value, source: &Value) -> bool {
    let Some(right) = source.as_str_bytes() else {
        return false;
    };
    let Some(left_len) = target.as_str_bytes().map(<[u8]>::len) else {
        return false;
    };
    if left_len == 0 {
        *target = source.clone();
    } else if !right.is_empty() {
        match target {
            Value::String(text) => text.push_bytes(right),
            Value::InlineStr(text) => {
                if !text.try_push_bytes(right) {
                    let left = *text;
                    *target = Value::concat_bytes(left.as_bytes(), right);
                }
            }
            Value::InternedStr(text) => *target = Value::concat_bytes(text.as_bytes(), right),
            _ => unreachable!("checked string"),
        }
    }
    true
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
pub(crate) fn concat_in_place(slots: &mut [Option<Value>], target: Reg, operand: Reg) -> bool {
    let Ok([Some(target), Some(operand)]) =
        slots.get_disjoint_mut([target.index(), operand.index()])
    else {
        return false;
    };
    let Some(left) = target.as_str_bytes() else {
        return false;
    };
    let (more, number): (&[u8], Option<i64>) = match operand {
        Value::String(more) => (more.as_bytes(), None),
        Value::InlineStr(more) => (more.as_bytes(), None),
        Value::InternedStr(more) => (more.as_bytes(), None),
        Value::Int(number) => (&[], Some(*number)),
        _ => return false,
    };
    if left.is_empty() {
        *target = if number.is_some() {
            phera_value::to_string_value(operand, &mut phera_value::NoDiagnostics)
                .expect("integer converts to string")
        } else {
            operand.clone()
        };
        return true;
    }
    if number.is_none() && more.is_empty() {
        return true;
    }
    // Keep short concatenations (<= 14 bytes) inline with zero heap allocation.
    let mut int_buf = [0u8; 20];
    let append_bytes: &[u8] = if let Some(number) = number {
        let (digits, at) = integer_digits_buf(number, &mut int_buf);
        &digits[at..]
    } else {
        more
    };
    match target {
        Value::InlineStr(text) => {
            if text.try_push_bytes(append_bytes) {
                return true;
            }
            let text_bytes = text.as_bytes();
            let mut buffer = Vec::with_capacity(
                text_bytes
                    .len()
                    .saturating_add(append_bytes.len())
                    .saturating_mul(2),
            );
            buffer.extend_from_slice(text_bytes);
            buffer.extend_from_slice(append_bytes);
            *target = Value::String(buffer.into());
        }
        Value::InternedStr(text) => {
            let text_bytes = text.as_bytes();
            if let Some(inline) = InlineStr::try_concat(text_bytes, append_bytes) {
                *target = Value::InlineStr(inline);
                return true;
            }
            let mut buffer = Vec::with_capacity(
                text_bytes
                    .len()
                    .saturating_add(append_bytes.len())
                    .saturating_mul(2),
            );
            buffer.extend_from_slice(text_bytes);
            buffer.extend_from_slice(append_bytes);
            *target = Value::String(buffer.into());
        }
        Value::String(text) => {
            let extra = append_bytes.len();
            text.append_growing(extra, |buffer| buffer.extend_from_slice(append_bytes));
        }
        _ => return false,
    }
    true
}

#[inline(always)]
fn integer_digits_buf(number: i64, buf: &mut [u8; 20]) -> (&[u8; 20], usize) {
    let mut index = buf.len();
    let mut value = number.unsigned_abs();
    loop {
        index -= 1;
        buf[index] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    if number < 0 {
        index -= 1;
        buf[index] = b'-';
    }
    (buf, index)
}

/// `ArraySet`: `$array[$key] = $src` during array literal construction when
/// `array` is an array, `key` is an integer or string, and `src` is defined.
#[inline(always)]
pub(crate) fn array_set(slots: &mut [Option<Value>], array: Reg, key: Reg, src: Reg) -> ScalarStep {
    let array_key = match slots.get(key.index()) {
        Some(Some(Value::Int(integer))) => ArrayKey::Int(*integer),
        Some(Some(Value::InternedStr(string))) => match string.numeric_key() {
            Some(integer) => ArrayKey::Int(integer),
            None => ArrayKey::Interned(string),
        },
        Some(Some(Value::InlineStr(string))) => ArrayKey::from_bytes(string.as_bytes()),
        Some(Some(Value::String(string))) => ArrayKey::from_string(string.clone()),
        _ => return ScalarStep::Fallback,
    };
    let Some(Some(source)) = slots.get(src.index()) else {
        return ScalarStep::Fallback;
    };
    let value = source.deref().clone();
    let Some(Some(target)) = slots.get_mut(array.index()) else {
        return ScalarStep::Fallback;
    };
    let Some(target) = target.array_make_mut() else {
        return ScalarStep::Fallback;
    };
    target.insert(array_key, value);
    ScalarStep::Complete
}

/// `ArrayPush`: `$array[] = $src` during array literal construction when
/// `array` is an array and `src` is defined.
#[inline(always)]
pub(crate) fn array_push(slots: &mut [Option<Value>], array: Reg, src: Reg) -> ScalarStep {
    let Some(Some(source)) = slots.get(src.index()) else {
        return ScalarStep::Fallback;
    };
    let value = source.deref().clone();
    let Some(Some(target)) = slots.get_mut(array.index()) else {
        return ScalarStep::Fallback;
    };
    let Some(target) = target.array_make_mut() else {
        return ScalarStep::Fallback;
    };
    match target.push(value) {
        Ok(_) => ScalarStep::Complete,
        Err(_) => ScalarStep::Fallback,
    }
}

/// `array_key_exists($key, $array)` of an array and an integer, boolean or
/// string key; `None` for anything else, which the call answers.
#[inline]
pub(crate) fn key_exists(key: &Value, array: &Value) -> Option<bool> {
    let array = match array {
        Value::EmptyArray => {
            return match key {
                Value::Int(_)
                | Value::Bool(_)
                | Value::InternedStr(_)
                | Value::InlineStr(_)
                | Value::String(_) => Some(false),
                _ => None,
            };
        }
        Value::Array(array) => array,
        _ => return None,
    };
    Some(match key {
        Value::Int(integer) => array.get_int(*integer).is_some(),
        Value::Bool(boolean) => array.get_int(i64::from(*boolean)).is_some(),
        Value::InternedStr(string) => array.contains_interned(string),
        Value::InlineStr(string) => array.get_str_bytes(string.as_bytes()).is_some(),
        Value::String(string) => array.get_str(string).is_some(),
        _ => return None,
    })
}

/// `ArrayKeyExists`: `array_key_exists($key, $array)` for an array and plain key.
#[inline(always)]
pub(crate) fn array_key_exists<const GUARDED: bool>(
    slots: &mut [Option<Value>],
    dst: Reg,
    key: Reg,
    array: Reg,
) -> ScalarStep {
    let found = {
        let (Some(Some(key_val)), Some(Some(array_val))) =
            (slots.get(key.index()), slots.get(array.index()))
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

/// `JumpIfNull` (`when_null`) or `JumpIfNotNull`. An unset register falls
/// back: the general handler reads it as null, warning when it is a named
/// local, as in PHP for `$undef === null` (a `??` always tests a register a
/// quiet read filled).
#[inline(always)]
fn jump_on_null(
    slots: &[Option<Value>],
    register: Reg,
    target: Target,
    when_null: bool,
    ip: &mut usize,
) -> ScalarStep {
    let Some(Some(value)) = slots.get(register.index()) else {
        return ScalarStep::Fallback;
    };
    let is_null = value.deref().is_null();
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
    slots: &[Option<Value>],
    base: Reg,
    index: Reg,
    mode: FetchMode,
) -> Option<Value> {
    let quiet = match mode {
        FetchMode::Read | FetchMode::Destructure => false,
        FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty => true,
    };
    let key = slots.get(index.index())?.as_ref()?;
    if !matches!(
        key,
        Value::Int(_) | Value::InternedStr(_) | Value::InlineStr(_) | Value::String(_)
    ) {
        return None;
    }
    match slots.get(base.index())? {
        Some(Value::EmptyArray) => quiet.then_some(Value::Null),
        Some(Value::Array(array)) => array_lookup_key(array, key, quiet),
        Some(Value::Reference(cell)) => {
            let borrowed = cell.try_borrow().ok()?;
            match &*borrowed {
                Value::EmptyArray => quiet.then_some(Value::Null),
                Value::Array(array) => array_lookup_key(array, key, quiet),
                _ => None,
            }
        }
        Some(Value::InternedStr(string)) if mode != FetchMode::Destructure => {
            string_offset_element(string.as_bytes(), key, quiet)
        }
        Some(Value::InlineStr(string)) if mode != FetchMode::Destructure => {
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
        Value::InlineStr(string) => array.get_str_bytes(string.as_bytes()),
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
fn string_offset_element(bytes: &[u8], key: &Value, quiet: bool) -> Option<Value> {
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
        Some(&byte) => Some(Value::InternedStr(InternedStr::byte(byte))),
        None if quiet => Some(Value::Null),
        None => None,
    }
}

/// Whether a value is one the value layer's operators handle alone.
#[inline(always)]
fn is_plain(value: &Value) -> bool {
    matches!(
        value,
        Value::Null
            | Value::Bool(_)
            | Value::Int(_)
            | Value::Float(_)
            | Value::InternedStr(_)
            | Value::InlineStr(_)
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
            if let Some(equal) = string_comparison(op, left, right) {
                return Some(Value::Bool(equal));
            }
        }
        // Strings and integers convert without a diagnostic or the
        // `precision` setting; anything else goes through `quiet_binary`.
        BinaryOp::Concat
            if matches!(
                left,
                Value::String(_) | Value::InlineStr(_) | Value::InternedStr(_) | Value::Int(_)
            ) && matches!(
                right,
                Value::String(_) | Value::InlineStr(_) | Value::InternedStr(_) | Value::Int(_)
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
    if operator == UnaryOp::Not && matches!(value, Value::EmptyArray | Value::Array(_)) {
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

/// `===`, `!==`, `==` and `!=` between two strings, when the answer is
/// whether their bytes are equal: always for `===` and `!==`, and for `==`
/// and `!=` when either string cannot be numeric (PHP compares two strings
/// as numbers only when both are numeric, as in `"1e1" == "10"`). Two
/// interned strings that are the same pointer are equal without a look at
/// the bytes. `None` for any other operator, operand or numeric pair.
#[inline(always)]
fn string_comparison(op: BinaryOp, left: &Value, right: &Value) -> Option<bool> {
    let (equal, loose) = match op {
        BinaryOp::Identical => (true, false),
        BinaryOp::NotIdentical => (false, false),
        BinaryOp::Equal => (true, true),
        BinaryOp::NotEqual => (false, true),
        _ => return None,
    };
    let (left, right) = (left.str_ref()?, right.str_ref()?);
    if matches!((left, right), (StrRef::Interned(a), StrRef::Interned(b)) if std::ptr::eq(a, b)) {
        return Some(equal);
    }
    if loose && may_be_numeric(left.as_bytes()) && may_be_numeric(right.as_bytes()) {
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
    if let Some(holds) = string_comparison(op, left, right) {
        return Some(holds);
    }
    numeric_or_quiet_binary(op, left, right).map(|value| to_bool(&value))
}
