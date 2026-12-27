//! Strings and array elements by key, in Tier 2.
//!
//! ```php
//! if ($route['method'] === $method) { ... }   // ArrGetInt, BranchCmp
//! $name = $this->bindings[$id] ?? $id;        // FetchPath
//! $this->instances[$id] = $name . '@' . $x;   // Value, AssignPath
//! ```
//!
//! The loop of Tier 2 knows numbers. An op that it cannot answer from the tags
//! of its registers ends the loop, and [`go_on`] runs that op and those after
//! it that are also for here. None of it is written in the loop, so that these
//! cases take nothing from the ops that need no help. The operators, casts and
//! one-argument built-ins are those of the interpreter
//! ([`fast_values`](crate::fast_values)), on values lent from the registers.
//!
//! `None` or `false` has changed nothing: PHP would convert a value with a
//! message, or run code of the program. Tier 2 then leaves, and the
//! interpreter runs the instruction.

use std::cell::Ref;
use std::ops::Deref;
use std::rc::Rc;

use phera_bytecode::{BinaryOp, Instruction, PathBase, Reg, Step, SymbolId};
use phera_value::{KeyRef, Object, PhpArray, Value};

use crate::builtin_guards::Resolution;
use crate::calls::fast_natives::{eval_pure_native, literal_contains};
use crate::calls::path_reads::{Keys, walk};
use crate::classes::ClassTable;
use crate::code_table::CodeTable;
use crate::fast_tier::exec::compare_nums;
use crate::fast_tier::oop::{OopTables, PropScope, Window, prop_site};
use crate::fast_tier::stack::{Bits, FastStack, Running, Tags, WINDOW};
use crate::fast_tier::{
    CMP_EQ, CMP_GE, CMP_GT, CMP_IDENT, CMP_LE, CMP_LT, CMP_NE, FastFunction, FastOp, Op, TAG_BOOL,
    TAG_CONST, TAG_FLOAT, TAG_HEAP, TAG_INT, TAG_NULL, TAG_UNINIT,
};
use crate::fast_values::{append_operand, cast_operand, key_exists, plain_binary, quiet_unary};
use crate::unit_caches::PropSite;

/// In the `imm` of an op with a path: the read is quiet, as for `??`.
pub(crate) const QUIET: i32 = 1 << 24;
/// The number of the path in the same `imm`.
pub(crate) const PATH: i32 = QUIET - 1;

/// The most arguments of a built-in function that is answered here.
pub(crate) const ARGUMENTS: usize = 3;

/// The registers of a frame, to read values from.
#[derive(Clone, Copy)]
struct Operands<'a> {
    t: &'a Tags,
    v: &'a Bits,
    heap: &'a [Option<Value>],
    consts: &'a [Value],
}

/// The value of a register: lent from the heap or from the literals, lent
/// from a PHP reference, or made of the number that the register is.
enum Held<'a> {
    Stored(&'a Value),
    Shared(Ref<'a, Value>),
    Made(Value),
}

impl Deref for Held<'_> {
    type Target = Value;

    #[inline(always)]
    fn deref(&self) -> &Value {
        match self {
            Held::Stored(value) => value,
            Held::Shared(value) => value,
            Held::Made(value) => value,
        }
    }
}

impl<'a> Operands<'a> {
    /// The value of `register` that is not a number, a boolean or null.
    #[inline(always)]
    fn stored(&self, register: usize) -> Option<&'a Value> {
        match self.t[register] {
            TAG_HEAP => self.heap.get(self.v[register] as usize)?.as_ref(),
            TAG_CONST => self.consts.get(self.v[register] as usize),
            _ => None,
        }
    }

    /// The value of `register`, if it has one.
    #[inline(always)]
    fn held(&self, register: usize) -> Option<Held<'a>> {
        let bits = self.v[register];
        Some(Held::Made(match self.t[register] {
            TAG_INT => Value::Int(bits as i64),
            TAG_FLOAT => Value::Float(f64::from_bits(bits)),
            TAG_BOOL => Value::Bool(bits != 0),
            TAG_NULL => Value::Null,
            TAG_UNINIT => return None,
            _ => {
                return Some(match self.stored(register)? {
                    Value::Reference(cell) => Held::Shared(cell.try_borrow().ok()?),
                    value => Held::Stored(value),
                });
            }
        }))
    }

    /// The array key that `register` is, without a message.
    #[inline(always)]
    fn key(&self, register: usize) -> Option<KeyRef<'a>> {
        match self.t[register] {
            TAG_INT | TAG_BOOL => Some(KeyRef::Int(self.v[register] as i64)),
            _ => KeyRef::of(self.stored(register)?),
        }
    }
}

impl Keys for Operands<'_> {
    #[inline(always)]
    fn key_of(&self, step: &Step) -> Option<KeyRef<'_>> {
        match step {
            Step::Index(register) => self.key(register.index()),
            _ => None,
        }
    }
}

/// A value on its way to a register.
enum Copied {
    Scalar(u8, u64),
    Heap(Value),
}

impl Copied {
    /// A copy of `value`; `None` for a PHP reference.
    #[inline(always)]
    fn of(value: &Value) -> Option<Self> {
        Some(match value {
            Value::Null => Self::Scalar(TAG_NULL, 0),
            Value::Boolean(truth) => Self::Scalar(TAG_BOOL, u64::from(truth.get())),
            Value::Int(number) => Self::Scalar(TAG_INT, *number as u64),
            Value::Double(number) => Self::Scalar(TAG_FLOAT, number.get().to_bits()),
            Value::Reference(_) => return None,
            value => Self::Heap(crate::fast::duplicate(value)),
        })
    }

    /// What a read found: null for nothing, which only a quiet read answers.
    #[inline(always)]
    fn found(value: Option<&Value>) -> Option<Self> {
        value.map_or(Some(Self::Scalar(TAG_NULL, 0)), Self::of)
    }

    #[inline(always)]
    fn made(value: Value) -> Self {
        match value {
            Value::Null => Self::Scalar(TAG_NULL, 0),
            Value::Boolean(truth) => Self::Scalar(TAG_BOOL, u64::from(truth.get())),
            Value::Int(number) => Self::Scalar(TAG_INT, number as u64),
            Value::Double(number) => Self::Scalar(TAG_FLOAT, number.get().to_bits()),
            value => Self::Heap(value),
        }
    }

    #[inline(always)]
    fn put<const DUE: bool>(self, window: &mut Window<'_, DUE>, dst: usize) -> bool {
        match self {
            Self::Scalar(tag, bits) => window.write_scalar(dst, tag, bits),
            Self::Heap(value) => window.write_heap(dst, value),
        }
    }
}

/// Runs the op at `ip` of the function that is `running`, and the ones after
/// it, for as long as they are ops for here. Returns where the loop of Tier 2
/// goes on, and whether it does: if not, nothing was done, and the op is one
/// for the interpreter. A jump back ends it, for the caller to count.
///
/// The ops after the first can have any values, also the numbers that the loop
/// would not have asked about.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn go_on<'a, const DUE: bool>(
    code: &'a CodeTable,
    classes: &ClassTable,
    stack: &mut FastStack<DUE>,
    tables: &mut OopTables<'a>,
    fast: &FastFunction,
    running: Running,
    has_heap: &mut bool,
    start: usize,
) -> (usize, bool) {
    let registers = running.base..running.base + WINDOW;
    let (Ok(t), Ok(v)) = (
        (&mut stack.tags[registers.clone()]).try_into(),
        (&mut stack.bits[registers]).try_into(),
    ) else {
        return (start, false);
    };
    let mut window = Window {
        t,
        v,
        heap: &mut stack.heap,
        free_heap: &mut stack.free_heap,
        local_count: fast.local_count,
        has_heap,
    };
    let mut place = OopTables::UNKNOWN;
    let at = PropScope {
        code,
        classes,
        function: running.function,
        oop: tables.of(code, fast, &mut place),
    };
    let mut ip = start;
    while let Some(&op) = fast.ops.get(ip) {
        let next = match step(at, &mut window, op, running.this_slot) {
            Done::Next => ip + 1,
            Done::Jump => op.imm as usize,
            Done::Not => return (ip, ip != start),
        };
        if next <= ip {
            return (next, true);
        }
        ip = next;
    }
    (ip, false)
}

/// Whether [`go_on`] runs ops like `op`.
pub(crate) fn takes(op: Op) -> bool {
    matches!(
        op,
        Op::BranchCmp
            | Op::JumpIf
            | Op::JumpIfNot
            | Op::Value
            | Op::AssignPath
            | Op::ArrSetInt
            | Op::Arr2DSetInt
            | Op::ArrAddAssignInt
            | Op::ArrUnsetInt
            | Op::FetchPath
            | Op::ArrPropGet
            | Op::ArrGetInt
            | Op::Arr2DGetInt
            | Op::CmpNum
            | Op::CastBool
            | Op::NotBool
    )
}

/// What came of one op.
enum Done {
    Next,
    Jump,
    /// It is not one for here, or not with these values. Nothing has changed.
    Not,
}

impl Done {
    #[inline(always)]
    fn when(done: bool) -> Self {
        if done { Self::Next } else { Self::Not }
    }

    /// A jump op whose condition came out as `truth`, and that jumps on `on`.
    #[inline(always)]
    fn branch(truth: Option<bool>, on: bool) -> Self {
        match truth {
            Some(truth) if truth == on => Self::Jump,
            Some(_) => Self::Next,
            None => Self::Not,
        }
    }
}

#[inline(always)]
fn step<const DUE: bool>(
    at: PropScope<'_, '_>,
    window: &mut Window<'_, DUE>,
    op: FastOp,
    this_slot: u32,
) -> Done {
    let (a, b, c) = (op.a as usize, op.b as usize, op.c as usize);
    let operands = Operands {
        t: window.t,
        v: window.v,
        heap: window.heap,
        consts: at.oop.consts,
    };
    let truth = |value: Option<bool>| value.map(|truth| Copied::Scalar(TAG_BOOL, u64::from(truth)));
    let read = match op.op {
        Op::BranchCmp => {
            return Done::branch(compare(operands, op.a & 0x0f, b, c), op.a & 0x10 != 0);
        }
        Op::JumpIf | Op::JumpIfNot => {
            return Done::branch(truthy(operands, a), op.op == Op::JumpIf);
        }
        Op::Value => return Done::when(run(at, window, op)),
        Op::AssignPath => return Done::when(assign_path(at, window, op, this_slot)),
        Op::ArrSetInt => return Done::when(set_element(window, at.oop.consts, a, &[b], c)),
        Op::Arr2DSetInt => {
            let source = op.imm as usize;
            return Done::when(set_element(window, at.oop.consts, a, &[b, c], source));
        }
        Op::ArrAddAssignInt => return Done::when(add_to_element(window, at.oop.consts, a, b, c)),
        Op::ArrUnsetInt => return Done::when(unset_element(window, at.oop.consts, a, b)),
        Op::FetchPath | Op::ArrPropGet => fetch_path(at, operands, op, this_slot),
        Op::ArrGetInt => element(operands, b, c, op.imm != 0),
        Op::Arr2DGetInt => {
            element_below(operands, b, [c, (op.imm & 0xff) as usize], op.imm >> 8 != 0)
        }
        Op::CmpNum => truth(compare(operands, op.imm as u8, b, c)),
        Op::CastBool => truth(truthy(operands, b)),
        Op::NotBool => truth(truthy(operands, b).map(|truth| !truth)),
        _ => return Done::Not,
    };
    Done::when(read.is_some_and(|copied| copied.put(window, a)))
}

/// `left <cmp> right`, by the codes of `BranchCmp` and `CmpNum`.
#[inline(never)]
fn compare(operands: Operands<'_>, cmp: u8, left: usize, right: usize) -> Option<bool> {
    let (t, v) = (operands.t, operands.v);
    if let Some(result) = compare_nums(cmp, t[left], v[left], t[right], v[right]) {
        return Some(result);
    }
    let (left, right) = (operands.held(left)?, operands.held(right)?);
    let operator = match cmp {
        CMP_IDENT => BinaryOp::Identical,
        CMP_EQ => BinaryOp::Equal,
        CMP_NE => BinaryOp::NotEqual,
        CMP_LT => BinaryOp::Less,
        CMP_LE => BinaryOp::LessEqual,
        CMP_GT => BinaryOp::Greater,
        CMP_GE => BinaryOp::GreaterEqual,
        _ => BinaryOp::NotIdentical,
    };
    match plain_binary(operator, &left, &right)? {
        Value::Boolean(truth) => Some(truth.get()),
        _ => None,
    }
}

/// Whether a value is true. An object may convert itself.
#[inline(never)]
fn truthy(operands: Operands<'_>, register: usize) -> Option<bool> {
    let value = operands.held(register)?;
    match &*value {
        Value::Double(number) if number.get().is_nan() => None,
        Value::Object(_) | Value::Resource(_) => None,
        value => Some(phera_value::to_bool(value)),
    }
}

/// `$base[$key]` for a key that is no integer.
#[inline(never)]
fn element(operands: Operands<'_>, base: usize, index: usize, quiet: bool) -> Option<Copied> {
    let key = operands.key(index)?;
    let look = |value: &Value| -> Option<Copied> {
        match value {
            Value::Array(array) => match key.get(array) {
                Some(Value::Reference(cell)) => Copied::of(&*cell.try_borrow().ok()?),
                None if !quiet => None,
                found => Copied::found(found),
            },
            Value::Null if quiet => Copied::found(None),
            _ => None,
        }
    };
    match operands.held(base) {
        Some(value) => look(&value),
        None if quiet && operands.t[base] == TAG_UNINIT => Copied::found(None),
        None => None,
    }
}

/// `$base[$key][$below]` for a base that is no array of its own, or keys of
/// which one is no integer.
#[inline(never)]
fn element_below(
    operands: Operands<'_>,
    base: usize,
    [key, below]: [usize; 2],
    quiet: bool,
) -> Option<Copied> {
    let steps = [key, below].map(|register| Step::Index(Reg(register as u16)));
    let null = Value::Null;
    walk(
        &operands,
        &steps,
        root(operands, base, &null)?,
        quiet,
        Copied::found,
    )?
}

/// What a path starts from: `Some(None)` for a variable without a value, and
/// `None` for a number or a boolean.
#[inline(always)]
fn root<'a>(operands: Operands<'a>, register: usize, null: &'a Value) -> Option<Option<&'a Value>> {
    match operands.t[register] {
        TAG_UNINIT => Some(None),
        TAG_NULL => Some(Some(null)),
        _ => operands.stored(register).map(Some),
    }
}

/// `$array[$key] = $value` and `$array[$key][$below] = $value` for keys of
/// which one is no integer. A variable without a value, or null, becomes an
/// array.
#[inline(never)]
fn set_element<const DUE: bool>(
    window: &mut Window<'_, DUE>,
    consts: &[Value],
    target: usize,
    keys: &[usize],
    source: usize,
) -> bool {
    let Window {
        t,
        v,
        heap,
        free_heap,
        ..
    } = window;
    let Some(value) = (Operands { t, v, heap, consts })
        .held(source)
        .map(|value| crate::fast::duplicate(&value))
    else {
        return false;
    };
    let slot = v[target] as usize;
    let (mut held, stored) = match t[target] {
        TAG_UNINIT | TAG_NULL => (Value::Array(PhpArray::empty_rc()), false),
        TAG_CONST => match consts.get(slot) {
            Some(value @ Value::Array(_)) => (crate::fast::duplicate(value), false),
            _ => return false,
        },
        TAG_HEAP => match heap.get_mut(slot).and_then(Option::take) {
            Some(value) => (value, true),
            None => return false,
        },
        _ => return false,
    };
    let done = {
        let operands = Operands { t, v, heap, consts };
        let steps: Option<smallvec::SmallVec<[KeyRef<'_>; 2]>> = keys
            .iter()
            .map(|&register| operands.key(register))
            .collect();
        match (&mut held, steps) {
            (Value::Array(array), Some(steps)) => set_in::<DUE>(array, &steps, value),
            (Value::Reference(cell), Some(steps)) => match cell.try_borrow_mut().as_deref_mut() {
                Ok(Value::Array(array)) => set_in::<DUE>(array, &steps, value),
                _ => false,
            },
            _ => false,
        }
    };
    if stored {
        heap[slot] = Some(held);
    } else if done {
        let slot = match free_heap.pop() {
            Some(slot) => {
                heap[slot as usize] = Some(held);
                slot
            }
            None => {
                heap.push(Some(held));
                heap.len() as u32 - 1
            }
        };
        (t[target], v[target]) = (TAG_HEAP, u64::from(slot));
        *window.has_heap = true;
    }
    done
}

/// Lets `change` change the array that register `target` holds, itself or
/// through a PHP reference, with the other registers to read from.
#[inline(always)]
fn change<const DUE: bool>(
    window: &mut Window<'_, DUE>,
    consts: &[Value],
    target: usize,
    change: impl FnOnce(Operands<'_>, &mut Rc<PhpArray>) -> bool,
) -> bool {
    if window.t[target] != TAG_HEAP {
        return false;
    }
    let slot = window.v[target] as usize;
    let Some(mut held) = window.heap.get_mut(slot).and_then(Option::take) else {
        return false;
    };
    let operands = Operands {
        t: window.t,
        v: window.v,
        heap: window.heap,
        consts,
    };
    let done = match &mut held {
        Value::Array(array) => change(operands, array),
        Value::Reference(cell) => match cell.try_borrow_mut().as_deref_mut() {
            Ok(Value::Array(array)) => change(operands, array),
            _ => false,
        },
        _ => false,
    };
    window.heap[slot] = Some(held);
    done
}

/// `$array[$key] += $number`, for an element that is a number.
#[inline(never)]
fn add_to_element<const DUE: bool>(
    window: &mut Window<'_, DUE>,
    consts: &[Value],
    array: usize,
    key: usize,
    number: usize,
) -> bool {
    change(window, consts, array, |operands, array| {
        let (Some(key), Some(number)) = (operands.key(key), operands.held(number)) else {
            return false;
        };
        if !matches!(&*number, Value::Int(_) | Value::Double(_)) {
            return false;
        }
        let sum = match key.get(array) {
            Some(old @ (Value::Int(_) | Value::Double(_))) => {
                plain_binary(BinaryOp::Add, old, &number)
            }
            _ => None,
        };
        match (sum, key.get_mut(Rc::make_mut(array))) {
            (Some(sum), Some(element)) => {
                *element = sum;
                true
            }
            _ => false,
        }
    })
}

/// `unset($array[$key])`.
#[inline(never)]
fn unset_element<const DUE: bool>(
    window: &mut Window<'_, DUE>,
    consts: &[Value],
    array: usize,
    key: usize,
) -> bool {
    change(window, consts, array, |operands, array| {
        let Some(key) = operands.key(key) else {
            return false;
        };
        match key.get(array) {
            None => return true,
            Some(old) if DUE && old.release_runs_code() => return false,
            Some(_) => {}
        }
        Rc::make_mut(array).remove(&key.to_key());
        true
    })
}

/// Stores `value` at `keys` below `array`, making the arrays that are missing
/// on the way. Not through a PHP reference, not into anything but an array,
/// and not over a value whose release runs PHP code.
fn set_in<const DUE: bool>(array: &mut Rc<PhpArray>, keys: &[KeyRef<'_>], value: Value) -> bool {
    let [key, below @ ..] = keys else {
        return false;
    };
    if below.is_empty() {
        if DUE && key.get(array).is_some_and(Value::release_runs_code) {
            return false;
        }
        return Rc::make_mut(array)
            .insert_if_not_ref(key.to_key(), value)
            .is_ok();
    }
    match key.get(array) {
        Some(Value::Array(_)) => match key.get_mut(Rc::make_mut(array)) {
            Some(Value::Array(inner)) => set_in::<DUE>(inner, below, value),
            _ => false,
        },
        None | Some(Value::Null) => {
            let mut inner = PhpArray::empty_rc();
            set_in::<DUE>(&mut inner, below, value)
                && Rc::make_mut(array)
                    .insert_if_not_ref(key.to_key(), Value::Array(inner))
                    .is_ok()
        }
        _ => false,
    }
}

/// The object that `base` is: `$this`, in heap slot `this_slot`, or a register.
#[inline(always)]
fn object<'a>(operands: Operands<'a>, base: PathBase, this_slot: u32) -> Option<&'a Rc<Object>> {
    let value = match base {
        PathBase::This { .. } => operands.heap.get(this_slot as usize)?.as_ref(),
        PathBase::Register(register) => operands.stored(register.index()),
        _ => None,
    };
    match value? {
        Value::Object(object) => Some(object),
        _ => None,
    }
}

/// `FetchPath`: an element below a register, a property or an element of the
/// object in one, with the arrays on the way only looked into.
#[inline(never)]
fn fetch_path(
    at: PropScope<'_, '_>,
    operands: Operands<'_>,
    op: FastOp,
    this_slot: u32,
) -> Option<Copied> {
    let (path, quiet) = ((op.imm & PATH) as usize, op.imm & QUIET != 0);
    let body = at.code.function(at.function).paths.get(path)?;
    let steps = body.steps.as_slice();
    let property = steps
        .iter()
        .position(|step| matches!(step, Step::Property(_)));
    let read = |object: &Rc<Object>, below: &[Step]| {
        let site = prop_site(at, path, object, PropSite::PROP_READABLE)?;
        let unset_is_null = quiet && site.scope_flags & PropSite::PROP_QUIET_NULL != 0;
        object.with_properties(|properties| {
            match properties.slot_entry_fast(site.slot as usize)? {
                None if !unset_is_null => None,
                root => walk(&operands, below, root.as_ref(), quiet, Copied::found)?,
            }
        })?
    };
    match property {
        Some(0) => {
            object(operands, body.base, this_slot).and_then(|object| read(object, &steps[1..]))
        }
        _ => {
            let PathBase::Register(register) = body.base else {
                return None;
            };
            let null = Value::Null;
            let root = root(operands, register.index(), &null)?;
            match property {
                None => walk(&operands, steps, root, quiet, Copied::found).flatten(),
                Some(at) => walk(&operands, &steps[..at], root, quiet, |found| match found {
                    Some(Value::Object(object)) => read(object, &steps[at + 1..]),
                    None if steps.len() == at + 1 => Copied::found(None),
                    _ => None,
                })
                .flatten(),
            }
        }
    }
}

/// `AssignPath`: `$this->items[$key] = $value` into a declared property that
/// holds an array.
#[inline(never)]
fn assign_path<const DUE: bool>(
    at: PropScope<'_, '_>,
    window: &mut Window<'_, DUE>,
    op: FastOp,
    this_slot: u32,
) -> bool {
    let path = (op.imm & PATH) as usize;
    let Some(body) = at.code.function(at.function).paths.get(path) else {
        return false;
    };
    let [Step::Property(_), below @ ..] = body.steps.as_slice() else {
        return false;
    };
    let operands = Operands {
        t: window.t,
        v: window.v,
        heap: window.heap,
        consts: at.oop.consts,
    };
    let keys: Option<smallvec::SmallVec<[KeyRef<'_>; 2]>> =
        below.iter().map(|step| operands.key_of(step)).collect();
    let (Some(keys), Some(value), Some(object)) = (
        keys,
        operands.held(op.b as usize),
        object(operands, body.base, this_slot),
    ) else {
        return false;
    };
    let Some(site) = prop_site(at, path, object, PropSite::PROP_WRITABLE) else {
        return false;
    };
    let value = crate::fast::duplicate(&value);
    object
        .update(|properties| {
            properties.layout()?;
            match properties.slot_mut(site.slot as usize) {
                Some(Value::Array(array)) => Some(set_in::<DUE>(array, &keys, value)),
                _ => None,
            }
        })
        .flatten()
        == Some(true)
}

/// `Value`: runs the instruction at `imm` of the bytecode.
#[inline(never)]
fn run<const DUE: bool>(at: PropScope<'_, '_>, window: &mut Window<'_, DUE>, op: FastOp) -> bool {
    let instructions = &at.code.function(at.function).instructions;
    let Some(&instruction) = instructions.get(op.imm as usize) else {
        return false;
    };
    match instruction {
        Instruction::Binary {
            op: BinaryOp::Concat,
            dst,
            lhs,
            rhs,
        } if dst == lhs && append(window, at.oop.consts, lhs, rhs) => return true,
        Instruction::ArraySet { array, key, src } => {
            return window.t[array.index()] == TAG_HEAP
                && set_element(
                    window,
                    at.oop.consts,
                    array.index(),
                    &[key.index()],
                    src.index(),
                );
        }
        Instruction::GuardBuiltin { .. } => {
            let bound = at.code.builtin_resolution(at.function, op.imm as usize + 1);
            return matches!(bound, Some(Resolution::Builtin));
        }
        Instruction::ArrayPush { array, src } => {
            return push(window, at.oop.consts, array, src);
        }
        Instruction::CallNativeDirect {
            function,
            args,
            count,
            ..
        } => {
            let call = (function, args.index(), usize::from(count));
            return call_native(at, window, call, op.a as usize);
        }
        _ => {}
    }
    let operands = Operands {
        t: window.t,
        v: window.v,
        heap: window.heap,
        consts: at.oop.consts,
    };
    let held = |register: Reg| operands.held(register.index());
    let result = match instruction {
        Instruction::Binary { op, lhs, rhs, .. } => match (held(lhs), held(rhs)) {
            (Some(left), Some(right)) => plain_binary(op, &left, &right),
            _ => None,
        },
        Instruction::BinaryInt { op, lhs, rhs, .. } => {
            held(lhs).and_then(|left| plain_binary(op, &left, &Value::Int(i64::from(rhs))))
        }
        Instruction::Unary { op, src, .. } => held(src).and_then(|value| quiet_unary(op, &value)),
        Instruction::Cast { to, src, .. } => {
            held(src).and_then(|value| cast_operand(to, Some(&value)))
        }
        Instruction::BuiltinUnary { op, src, .. }
        | Instruction::NamespacedBuiltin { op, src, .. } => {
            held(src).and_then(|value| crate::builtin_calls::builtin_value(op, &value))
        }
        Instruction::ArrayKeyExists { key, array, .. } => match (held(key), held(array)) {
            (Some(key), Some(array)) => key_exists(&key, &array).map(Value::Bool),
            _ => None,
        },
        Instruction::InLiteralArray {
            needle,
            haystack,
            strict,
            ..
        } => match (held(needle), at.oop.consts.get(haystack.index())) {
            (Some(needle), Some(Value::Array(values))) => {
                literal_contains(values, &needle, strict).map(Value::Bool)
            }
            _ => None,
        },
        _ => None,
    };
    result.is_some_and(|value| Copied::made(value).put(window, op.a as usize))
}

/// Calls a built-in function that only looks at its arguments, on arguments of
/// the types it declares. The call owns its argument registers and empties
/// them; releasing one must not run PHP code.
#[inline(always)]
fn call_native<const DUE: bool>(
    at: PropScope<'_, '_>,
    window: &mut Window<'_, DUE>,
    (function, first, count): (SymbolId, usize, usize),
    dst: usize,
) -> bool {
    let link = at.oop.cache.direct_native(function.index());
    let Some((link, pure)) = link.and_then(|link| Some((link, link.pure?))) else {
        return false;
    };
    if count > ARGUMENTS || !link.takes(count) || window.is_kept(dst) {
        return false;
    }
    let operands = Operands {
        t: window.t,
        v: window.v,
        heap: window.heap,
        consts: at.oop.consts,
    };
    let mut values = [const { None }; ARGUMENTS];
    for (offset, value) in values[..count].iter_mut().enumerate() {
        let Some(held) = operands.held(first + offset) else {
            return false;
        };
        if DUE && held.release_runs_code() {
            return false;
        }
        *value = Some(crate::fast::duplicate(&held));
    }
    let Some(result) = eval_pure_native(pure, &values[..count]) else {
        return false;
    };
    for register in first..first + count {
        if window.t[register] == TAG_HEAP {
            let slot = window.v[register];
            window.heap[slot as usize] = None;
            window.free_heap.push(slot as u32);
        }
        window.t[register] = TAG_UNINIT;
    }
    Copied::made(result).put(window, dst)
}

/// `$text . $more` whose result replaces `$text`: the bytes are appended where
/// it is.
#[inline(always)]
fn append<const DUE: bool>(
    window: &mut Window<'_, DUE>,
    consts: &[Value],
    text: Reg,
    more: Reg,
) -> bool {
    if text == more || window.t[text.index()] != TAG_HEAP {
        return false;
    }
    let slot = window.v[text.index()] as usize;
    let Some(mut held) = window.heap.get_mut(slot).and_then(Option::take) else {
        return false;
    };
    let done = !held.is_reference()
        && (Operands {
            t: window.t,
            v: window.v,
            heap: window.heap,
            consts,
        })
        .held(more.index())
        .is_some_and(|more| append_operand(&mut held, &more));
    window.heap[slot] = Some(held);
    done
}

/// `$array[] = $value` in an array literal.
#[inline(always)]
fn push<const DUE: bool>(
    window: &mut Window<'_, DUE>,
    consts: &[Value],
    array: Reg,
    source: Reg,
) -> bool {
    let operands = Operands {
        t: window.t,
        v: window.v,
        heap: window.heap,
        consts,
    };
    let Some(value) = operands
        .held(source.index())
        .map(|value| crate::fast::duplicate(&value))
    else {
        return false;
    };
    if window.t[array.index()] != TAG_HEAP {
        return false;
    }
    match window.heap.get_mut(window.v[array.index()] as usize) {
        Some(Some(Value::Array(array))) => Rc::make_mut(array).push(value).is_ok(),
        _ => false,
    }
}
