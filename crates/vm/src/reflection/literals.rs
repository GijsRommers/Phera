//! Reflection calls whose inputs the caller already has. Check the entire
//! sequence before allocating or changing a register. On a miss, the written
//! call still owns every send, diagnostic and potential callback.

use std::rc::Rc;

use phera_bytecode::Instruction as I;
use phera_extension_api::MethodEntry;
use phera_extension_api::reflection::{ClassInfo, ReflectorKind};
use phera_value::{Object, Value};

use super::ReflectionCache;
use super::construction::{Inputs, construct_plain};
use crate::calls::{execution_loop::Position, registers::Registers};
use crate::classes::{ClassTable, MethodContext};
use crate::code_table::CodeTable;
use crate::fast::holds_plain;

/// For the built-in constructor, initialize the name in the new object's
/// layout directly instead of cloning an empty template and overwriting it.
#[inline(never)]
pub(crate) fn new_reflection_class(
    position: Position,
    code: &CodeTable,
    classes: &mut ClassTable,
    registers: &mut Registers,
    reflection: Option<&ReflectionCache>,
) -> Option<usize> {
    let caller = position.frame.function;
    let base = position.frame.base();
    let [send, I::Call { dst, .. }, ..] = code.instructions(caller).get(position.ip..)? else {
        return None;
    };
    let target = match *send {
        I::SendConst { constant } => code.cache(caller).constants.get(constant.index())?,
        I::SendLocal { local } | I::SendValue { src: local, .. } => {
            registers.stored_at(base + local.index())?.as_ref()?
        }
        _ => return None,
    };
    let name = match target {
        Value::Object(object) => object.class.name().as_bytes(),
        _ => target.as_str_bytes()?,
    };
    let info = reflection?.info(classes.named(name)?.index)?;
    let object =
        classes.allocate_reflector(ReflectorKind::Class, std::slice::from_ref(&info.name_value))?;
    *object.native.borrow_mut() = Some(Box::new(info));
    registers.put(base + dst.index(), Value::Object(object));
    Some(position.ip + 2)
}

/// Only reached after native method resolution (including the visibility,
/// override and lazy-receiver checks) in the lean interpreter.
#[inline(never)]
pub(crate) fn call_with_literal(
    position: Position,
    code: &CodeTable,
    classes: &mut ClassTable,
    registers: &mut Registers,
    context: &MethodContext,
    entry: MethodEntry,
) -> Option<usize> {
    let receiver = context.receiver.as_ref()?;
    match entry.name {
        "newInstanceArgs" if entry.quiet.is_some() => {
            new_instance_args(position, code, classes, registers, receiver)
        }
        "setValue" | "setRawValue" | "setRawValueWithoutLazyInitialization" => {
            write_computed(position, code, registers, receiver, entry)
        }
        _ => None,
    }
}

/// A single positional or named argument to a plain constructor needs
/// neither a PHP array nor a prepared native call. Only accept independent
/// loads into scratch registers whose previous values can be dropped freely.
/// The binder verifies the parameter name and type before creating anything.
fn new_instance_args(
    position: Position,
    code: &CodeTable,
    classes: &mut ClassTable,
    registers: &mut Registers,
    receiver: &Object,
) -> Option<usize> {
    let caller = position.frame.function;
    let base = position.frame.base();
    let [I::NewArray { dst: array, .. }, rest @ ..] =
        code.instructions(caller).get(position.ip..)?
    else {
        return None;
    };
    let (key, rest) = match rest {
        [I::LoadConst { dst, constant }, rest @ ..] => {
            let key = code.cache(caller).constants.get(constant.index())?;
            if dst == array || !holds_plain(registers.stored_at(base + dst.index())?) {
                return None;
            }
            (Some((*dst, key)), rest)
        }
        _ => (None, rest),
    };
    let [
        I::Move {
            dst: tmp,
            src: local,
        },
        insert,
        I::SendTake { src, .. },
        I::Call { dst, .. },
        ..,
    ] = rest
    else {
        return None;
    };
    if src != array
        || dst != array
        || tmp == array
        || local == array
        || tmp == local
        || !holds_plain(registers.stored_at(base + array.index())?)
        || !holds_plain(registers.stored_at(base + tmp.index())?)
    {
        return None;
    }
    let name = match (key, insert) {
        (None, I::ArrayPush { array: target, src }) if target == array && src == tmp => None,
        (
            Some((loaded, value)),
            I::ArraySet {
                array: target,
                key,
                src,
            },
        ) if target == array && src == tmp && *key == loaded && key != tmp && key != local => {
            Some(value.as_str_bytes()?)
        }
        _ => return None,
    };
    let state = receiver.native.try_borrow().ok()?;
    let info = state.as_ref()?.downcast_ref::<Rc<ClassInfo>>()?;
    let value = registers.stored_at(base + local.index())?.as_ref()?;
    let result = construct_plain(code, classes, info.id, Inputs::Single(name, value), true)?;

    // Preserve the literal's temporary lifetimes, including an extra
    // reference to an object argument until the caller clears its copy.
    registers.put(base + tmp.index(), value.duplicate());
    if let Some((loaded, key)) = key {
        registers.put(base + loaded.index(), key.clone());
    }
    registers.put(base + dst.index(), result);
    Some(position.ip + 5 + usize::from(key.is_some()))
}

/// A computed value has no method site. When an integer operation can run
/// without PHP and its temporary is overwritten by the call, pass the
/// result straight to the regular direct handler. On decline there is no
/// write and the VM will evaluate the expression in its normal context.
fn write_computed(
    position: Position,
    code: &CodeTable,
    registers: &mut Registers,
    receiver: &Object,
    entry: MethodEntry,
) -> Option<usize> {
    use crate::calls::native_signature::{direct_site, run_direct};
    let instructions = code
        .instructions(position.frame.function)
        .get(position.ip..)?;
    let [
        I::SendLocal { local },
        I::BinaryInt {
            op,
            dst: tmp,
            lhs,
            rhs,
        },
        I::SendValue { src, .. },
        I::Call { dst, .. },
        ..,
    ] = *instructions
    else {
        return None;
    };
    let base = position.frame.base();
    if tmp != src || dst != tmp || !holds_plain(registers.stored_at(base + tmp.index())?) {
        return None;
    }
    let object = registers.stored_at(base + local.index())?.as_ref()?;
    let left = registers.stored_at(base + lhs.index())?.as_ref()?;
    let right = Value::Int(i64::from(rhs));
    let value = crate::operators::fast_numeric_binary(op, left, &right)?;
    let (handler, masks) = direct_site(entry, 2)?;
    let result = run_direct(
        (handler, &masks),
        receiver,
        &[Some(object.clone()), Some(value)],
    )?;
    registers.put(base + dst.index(), result);
    Some(position.ip + 4)
}
