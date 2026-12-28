//! A getter returning a short list of properties and literals can fill the
//! result directly. Nothing is published until every read succeeds.

use super::{
    Class, CodeTable, Expr, FetchMode, FunctionIndex, I, Object, SlotRead, Value, plain_signature,
    property_slot,
};
use crate::classes::ClassTable;
use phera_bytecode::TypeMask;
use phera_value::PhpArray;
use phera_value::Shared;

// Three 15-bit indices and their kinds fit in the existing method-site
// record. All ones ends a short list, so literal 32767 needs a frame.
const LITERAL: u16 = 1 << 15;
const END: u16 = u16::MAX;

pub(super) fn resolve(
    table: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    class: &Class,
) -> Option<Expr> {
    let facts = table.facts(function);
    let [
        I::NewArray { dst, capacity },
        body @ ..,
        I::Return { src },
        I::ReturnNull,
    ] = facts.instructions.as_ref()
    else {
        return None;
    };
    if dst != src
        || !(1..=3).contains(capacity)
        || !plain_signature(table, function)
        || facts
            .return_mask
            .is_some_and(|mask| !mask.intersects(TypeMask::ARRAY))
    {
        return None;
    }
    let mut body = body;
    let mut sources = [END; 3];
    for source in &mut sources[..*capacity as usize] {
        let [load, I::ArrayPush { array, src }, rest @ ..] = body else {
            return None;
        };
        if array != dst || src == dst {
            return None;
        }
        *source = match load {
            I::FetchProp {
                dst: to,
                mode: FetchMode::Read,
                is_this: true,
                path,
                ..
            } if to == src => {
                let slot = property_slot(table, classes, function, class, *path)?;
                if slot >= LITERAL {
                    return None;
                }
                slot
            }
            I::LoadConst { dst: to, constant }
                if to == src && constant.index() < usize::from(LITERAL - 1) =>
            {
                LITERAL | constant.index() as u16
            }
            _ => return None,
        };
        body = match rest {
            [I::Clear { reg }, more @ ..] if reg == src => more,
            _ => rest,
        };
    }
    body.is_empty().then_some(Expr::List(sources))
}

pub(super) fn read(object: &Object, constants: &[Value], sources: [u16; 3]) -> Option<Value> {
    let mut slots = Vec::with_capacity(sources.len());
    for source in sources {
        if source == END {
            break;
        }
        let value = if source & LITERAL != 0 {
            constants.get(usize::from(source & !LITERAL))?.clone()
        } else {
            match object.read_slot_fast(usize::from(source)) {
                SlotRead::Int(n) => Value::Int(n),
                SlotRead::Float(f) => Value::Float(f),
                SlotRead::Value(v) => v,
                _ => return None,
            }
        };
        slots.push(Some(value));
    }
    Some(Value::Array(Shared::new(PhpArray::from_list_slots(slots))))
}
