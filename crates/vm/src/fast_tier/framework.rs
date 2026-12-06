//! Operations on PHP values outside the scalar and list kernels.

use std::rc::Rc;

use phera_bytecode::{FetchMode, PathBase, Step};
use phera_value::{ArrayKey, PhpArray, PhpString, SlotRead, Value};

use crate::calls::frame::{IteratorState, TraversalMode};
use crate::unit_caches::{PropSite, SiteRecord};

use super::oop::{PropScope, Window, fill_prop_site_fast};
use super::{
    CMP_IDENT, CMP_NOT_IDENT, FastOp, Op, TAG_BOOL, TAG_CONST, TAG_FLOAT, TAG_HEAP, TAG_INT,
    TAG_NULL,
};

/// Cold dispatch for opcodes that work with PHP values or frame metadata.
#[inline(never)]
pub(super) fn execute(
    at: PropScope<'_, '_>,
    window: &mut Window<'_>,
    iterators: &mut Vec<FastIterator>,
    base: usize,
    this_slot: u32,
    op: FastOp,
    ip: usize,
) -> Option<usize> {
    let constants = at.oop.consts;
    let done = match op.op {
        Op::Concat | Op::CastString | Op::CountArray => value_op(window, op, constants),
        Op::FetchPath => fetch_path(at, window, this_slot, op),
        Op::AssignPropPath => {
            let src = op.a as usize;
            let value = super::exec::read_owned_value(
                window.t[src],
                window.v[src],
                window.heap,
                constants,
            )?;
            assign_prop_path(at, window, this_slot, op, value)
        }
        Op::ClassName => class_name(at, window, this_slot, op),
        Op::IterStart | Op::IterNext | Op::IterEnd => {
            if iterate(iterators, window, base, op, constants)? {
                return Some((op.imm & 0xffff) as usize);
            }
            true
        }
        Op::ReceiveDefault if window.t[op.a as usize] != super::TAG_UNINIT => {
            return Some(op.imm as usize);
        }
        Op::ReceiveDefault => true,
        Op::CheckParam => {
            let local = op.a as usize;
            let declared = &at.code.unit(at.function).types[op.imm as usize];
            let value = super::exec::read_owned_value(
                window.t[local],
                window.v[local],
                window.heap,
                constants,
            )?;
            crate::types::accepts_as_is(&value, declared)
        }
        _ => unreachable!(),
    };
    done.then_some(ip + 1)
}

#[cold]
#[inline(never)]
pub(super) fn rebase_constant(
    stack: &mut super::FastStack,
    source: &[Value],
    target: &[Value],
    bits: u64,
) -> (u8, u64) {
    if std::ptr::eq(source, target) {
        (TAG_CONST, bits)
    } else {
        (
            TAG_HEAP,
            u64::from(stack.alloc_heap(source[bits as usize].clone())),
        )
    }
}

#[inline]
pub(super) fn boxed<'a>(
    tag: u8,
    bit: u64,
    heap: &'a [Option<Value>],
    constants: &'a [Value],
) -> Option<&'a Value> {
    match tag {
        TAG_CONST => constants.get(bit as usize),
        TAG_HEAP => heap.get(bit as usize)?.as_ref(),
        _ => None,
    }
}

impl Window<'_> {
    pub(super) fn write_value(&mut self, dst: usize, value: Value) -> bool {
        match value {
            Value::Null => self.write_scalar(dst, TAG_NULL, 0),
            Value::Bool(value) => self.write_scalar(dst, TAG_BOOL, u64::from(value)),
            Value::Int(value) => self.write_scalar(dst, TAG_INT, value as u64),
            Value::Float(value) => self.write_scalar(dst, TAG_FLOAT, value.to_bits()),
            value => self.write_heap(dst, value),
        }
    }
}

#[inline(never)]
pub(super) fn compare(
    cmp: u8,
    left: (u8, u64),
    right: (u8, u64),
    heap: &[Option<Value>],
    constants: &[Value],
) -> Option<bool> {
    if !matches!(cmp, CMP_IDENT | CMP_NOT_IDENT) {
        return None;
    }
    let string = |(tag, bits)| {
        if tag < TAG_CONST {
            return (tag >= TAG_NULL).then_some(None);
        }
        let value = boxed(tag, bits, heap, constants)?;
        (!value.is_reference()).then(|| value.as_str_bytes())
    };
    let equal = match (string(left)?, string(right)?) {
        (Some(left), Some(right)) => left == right,
        (Some(_), None) | (None, Some(_)) => false,
        (None, None) => return None,
    };
    Some(equal == (cmp == CMP_IDENT))
}

#[inline(never)]
pub(super) fn truthy(
    tag: u8,
    bit: u64,
    heap: &[Option<Value>],
    constants: &[Value],
) -> Option<bool> {
    match boxed(tag, bit, heap, constants)? {
        Value::Array(array) => Some(!array.is_empty()),
        value => {
            let string = value.str_ref()?.as_bytes();
            Some(!string.is_empty() && string != b"0")
        }
    }
}

fn cast_string(tag: u8, bits: u64, boxed: Option<&Value>) -> Option<Value> {
    let value = match tag {
        TAG_NULL => return Some(Value::InternedStr(phera_value::InternedStr::empty())),
        TAG_BOOL => Value::Bool(bits != 0),
        TAG_INT => Value::Int(bits as i64),
        TAG_CONST | TAG_HEAP => {
            let value = boxed?;
            return value.str_ref().map(|_| value.clone());
        }
        _ => return None,
    };
    phera_value::to_string_value(&value, &mut phera_value::NoDiagnostics).ok()
}

fn value_op(window: &mut Window<'_>, op: FastOp, constants: &[Value]) -> bool {
    let dst = op.a as usize;
    let lhs = op.b as usize;
    let left = boxed(window.t[lhs], window.v[lhs], window.heap, constants);
    match op.op {
        Op::Concat => {
            let rhs = op.c as usize;
            let right = boxed(window.t[rhs], window.v[rhs], window.heap, constants);
            let value =
                match (
                    left.and_then(Value::as_str_bytes),
                    right.and_then(Value::as_str_bytes),
                ) {
                    (Some(left), Some(right)) => PhpString::concat(left, right),
                    _ => {
                        let strs = cast_string(window.t[lhs], window.v[lhs], left)
                            .zip(cast_string(window.t[rhs], window.v[rhs], right));
                        let Some((left, right)) = strs else {
                            return false;
                        };
                        PhpString::concat(
                            left.as_str_bytes().expect("string cast"),
                            right.as_str_bytes().expect("string cast"),
                        )
                    }
                };
            window.write_heap(dst, Value::String(value))
        }
        Op::CastString => {
            let Some(value) = cast_string(window.t[lhs], window.v[lhs], left) else {
                return false;
            };
            window.write_heap(dst, value)
        }
        Op::CountArray => {
            let Some(Value::Array(array)) = left else {
                return false;
            };
            window.write_scalar(dst, TAG_INT, array.len() as u64)
        }
        _ => unreachable!(),
    }
}

pub(super) fn array_key(
    tag: u8,
    bit: u64,
    heap: &[Option<Value>],
    constants: &[Value],
) -> Option<ArrayKey> {
    match tag {
        TAG_INT => Some(ArrayKey::Int(bit as i64)),
        TAG_BOOL => Some(ArrayKey::Int(i64::from(bit != 0))),
        _ => Some(boxed(tag, bit, heap, constants)?.str_ref()?.to_array_key()),
    }
}

pub(super) fn array_element<'a>(
    value: Option<&'a Value>,
    key: &ArrayKey,
    quiet: bool,
) -> Option<Option<&'a Value>> {
    match value {
        Some(Value::Array(array)) => {
            let element = array.get(key);
            if element.is_none() && !quiet {
                return None;
            }
            Some(element)
        }
        None | Some(Value::Null) if quiet => Some(None),
        _ => None,
    }
}

fn fetch_path(at: PropScope<'_, '_>, window: &mut Window<'_>, this_slot: u32, op: FastOp) -> bool {
    let path_index = op.imm as usize;
    let path = &at.code.function(at.function).paths[path_index];
    let quiet = op.b != 0;
    let (steps, mut current) = match (path.base, path.steps.as_slice()) {
        (PathBase::Register(reg), []) if quiet => {
            let reg = reg.index();
            if let Some(value) = boxed(window.t[reg], window.v[reg], window.heap, at.oop.consts) {
                if value.is_reference() {
                    return false;
                }
                let value = value.clone();
                return window.write_value(op.a as usize, value);
            }
            let tag = window.t[reg].max(TAG_NULL);
            return window.write_scalar(op.a as usize, tag, window.v[reg]);
        }
        (base, [Step::Property(_), rest @ ..]) => {
            let slot = match base {
                PathBase::This { .. } => this_slot as usize,
                PathBase::Register(reg) if window.t[reg.index()] == TAG_HEAP => {
                    window.v[reg.index()] as usize
                }
                _ => return false,
            };
            let Some(Some(Value::Object(object))) = window.heap.get(slot) else {
                return false;
            };
            if at.classes.has_lazy_objects && object.lazy().is_some() {
                return false;
            }
            let site = &at.oop.prop_sites[path_index];
            let cached = site.get();
            let expected = at.oop.scope_bits | PropSite::PROP_READABLE;
            let cached = if cached.class == SiteRecord::address(&object.class)
                && cached.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE) == expected
            {
                cached
            } else {
                let Some(cached) = fill_prop_site_fast(at, path_index, object, site, true) else {
                    return false;
                };
                if cached.scope_flags & PropSite::PROP_READABLE == 0 {
                    return false;
                }
                cached
            };
            let value = match object.read_slot_fast(cached.slot as usize) {
                SlotRead::Value(value) => Some(value),
                SlotRead::Missing
                    if quiet && cached.scope_flags & PropSite::PROP_QUIET_NULL != 0 =>
                {
                    None
                }
                _ => return false,
            };
            (rest, value)
        }
        _ => return false,
    };
    for step in steps {
        let Step::Index(reg) = step else {
            return false;
        };
        let reg = reg.index();
        let Some(key) = array_key(window.t[reg], window.v[reg], window.heap, at.oop.consts) else {
            return false;
        };
        let Some(element) = array_element(current.as_ref(), &key, quiet) else {
            return false;
        };
        current = match element {
            Some(element) if element.is_reference() => return false,
            element => element.cloned(),
        };
    }
    window.write_value(op.a as usize, current.unwrap_or(Value::Null))
}

pub(super) fn supports_prop_write(path: &phera_bytecode::Path) -> bool {
    matches!(path.base, PathBase::Register(_) | PathBase::This { .. })
        && matches!(
            path.steps.as_slice(),
            [Step::Property(_)] | [Step::Property(_), Step::Index(_)]
        )
}

fn assign_prop_path(
    at: PropScope<'_, '_>,
    window: &mut Window<'_>,
    this_slot: u32,
    op: FastOp,
    value: Value,
) -> bool {
    let path_index = op.imm as usize;
    let path = &at.code.function(at.function).paths[path_index];
    let index = match path.steps.as_slice() {
        [Step::Property(_)] => None,
        [Step::Property(_), Step::Index(index)] => Some(index.index()),
        _ => return false,
    };
    let slot = match path.base {
        PathBase::This { .. } => this_slot as usize,
        PathBase::Register(reg) if window.t[reg.index()] == TAG_HEAP => {
            window.v[reg.index()] as usize
        }
        _ => return false,
    };
    let dst = op.b as usize;
    if dst != 255 && window.holds_reference(dst) {
        return false;
    }
    let Some(Some(Value::Object(object))) = window.heap.get(slot) else {
        return false;
    };
    if at.classes.has_lazy_objects && object.lazy().is_some() {
        return false;
    }
    let site = &at.oop.prop_sites[path_index];
    let cached = site.get();
    // Offset assignment needs both the declaration's plain read and its
    // write permission (including asymmetric visibility).
    let flags = if index.is_some() {
        PropSite::PROP_READABLE | PropSite::PROP_WRITABLE | PropSite::PROP_DIRECT_ASSIGN
    } else {
        PropSite::PROP_DIRECT_ASSIGN
    };
    let cached = if cached.class == SiteRecord::address(&object.class)
        && cached.scope_flags & (PropSite::SCOPE_MASK | flags) == at.oop.scope_bits | flags
    {
        cached
    } else {
        let Some(cached) = fill_prop_site_fast(at, path_index, object, site, true) else {
            return false;
        };
        if cached.scope_flags & flags != flags {
            return false;
        }
        cached
    };
    let written = if let Some(index) = index {
        let Some(key) = array_key(window.t[index], window.v[index], window.heap, at.oop.consts)
        else {
            return false;
        };
        object.update(|properties| {
            let Some(Value::Array(array)) = properties.slot_mut(cached.slot as usize) else {
                return false;
            };
            if array.get(&key).is_some_and(Value::is_reference) {
                return false;
            }
            Rc::make_mut(array)
                .insert_if_not_ref(key, value.clone())
                .is_ok()
        }) == Some(true)
    } else {
        // This form also publishes the stored value in its result register.
        // Leave type coercions that change that value to the interpreter.
        if cached.scope_flags & PropSite::PROP_UNTYPED == 0
            && !cached.type_mask.intersects(crate::types::own_type(&value))
        {
            return false;
        }
        super::oop::assign_plain_property(at.classes, object, cached, value.clone())
    };
    written && (dst == 255 || window.write_value(dst, value))
}

fn class_name(at: PropScope<'_, '_>, window: &mut Window<'_>, this_slot: u32, op: FastOp) -> bool {
    let symbol = op.imm as usize;
    let written = &at.code.unit(at.function).symbols[symbol].written;
    let scope = || {
        at.oop
            .scope_index
            .map(|index| at.classes.class(index).as_ref())
    };
    let class = match written.as_str() {
        phera_bytecode::TRAIT_CLASS_NAME | "self" => scope(),
        "parent" => scope().and_then(|class| class.parent.as_deref()),
        "static" if this_slot != u32::MAX => match window.heap.get(this_slot as usize) {
            Some(Some(Value::Object(object))) => object
                .class
                .as_any()
                .downcast_ref::<crate::classes::Class>(),
            _ => None,
        },
        "static" => scope(),
        _ => {
            return at
                .oop
                .cache
                .class_names
                .get(symbol)
                .cloned()
                .is_some_and(|value| window.write_value(op.a as usize, value));
        }
    };
    class
        .map(|class| class.name_value.clone())
        .is_some_and(|value| window.write_value(op.a as usize, value))
}

pub(super) fn supports_path(path: &phera_bytecode::Path, mode: FetchMode) -> bool {
    mode != FetchMode::Destructure
        && match (path.base, path.steps.as_slice()) {
            (PathBase::Register(_), []) => mode == FetchMode::Quiet,
            (PathBase::Register(_) | PathBase::This { .. }, [Step::Property(_), rest @ ..]) => {
                !rest.is_empty() && rest.iter().all(|step| matches!(step, Step::Index(_)))
            }
            _ => false,
        }
}

/// The owning frame and compiler iterator ID are stable across FastVm calls.
pub(super) struct FastIterator {
    pub(super) base: usize,
    pub(super) id: u16,
    pub(super) state: IteratorState,
}

fn iterate(
    active: &mut Vec<FastIterator>,
    window: &mut Window<'_>,
    base: usize,
    op: FastOp,
    constants: &[Value],
) -> Option<bool> {
    let id = (op.imm >> 16) as u16;
    let position = active
        .iter()
        .rposition(|entry| entry.base == base && entry.id == id);
    match op.op {
        Op::IterStart => {
            let src = op.a as usize;
            let Some(Value::Array(array)) =
                boxed(window.t[src], window.v[src], window.heap, constants)
            else {
                return None;
            };
            if position.is_some() {
                return None;
            }
            active.push(FastIterator {
                base,
                id,
                state: snapshot(Rc::clone(array)),
            });
            Some(false)
        }
        Op::IterNext => {
            let value = op.a as usize;
            let key = op.b as usize;
            let state = &mut active[position?].state;
            let array = state.snapshot.as_ref()?;
            let next = if state.started {
                state.position.and_then(|pos| array.next_position(pos))
            } else {
                array.first_position()
            };
            if let Some((element_key, element)) = next.and_then(|pos| array.entry_at(pos)) {
                if window.holds_reference(value) || (key != 255 && window.holds_reference(key)) {
                    return None;
                }
                window.write_value(value, crate::fast::duplicate(&element.deref()));
                if key != 255 {
                    window.write_value(key, Value::from(element_key));
                }
            }
            state.started = true;
            state.position = next;
            Some(next.is_none())
        }
        Op::IterEnd => {
            active.remove(position?);
            Some(false)
        }
        _ => unreachable!(),
    }
}

fn snapshot(array: Rc<PhpArray>) -> IteratorState {
    IteratorState {
        snapshot: Some(array),
        traversal: None,
        traversal_mode: TraversalMode::Value,
        property_hooks: None,
        source: None,
        position: None,
        started: false,
        bulk_resume: false,
    }
}
