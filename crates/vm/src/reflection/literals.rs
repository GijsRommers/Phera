//! Reflection calls whose inputs the caller already has. Check the entire
//! sequence before allocating or changing a register. On a miss, the written
//! call still owns every send, diagnostic and potential callback.

use std::rc::Rc;

use phera_bytecode::Instruction as I;
use phera_extension_api::MethodEntry;
use phera_extension_api::reflection::{ClassInfo, FunctionInfo, ReflectorKind};
use phera_value::{Object, PhpArray, Value};

use super::ReflectionCache;
use super::construction::{Inputs, construct_plain};
use crate::calls::{execution_loop::Position, registers::Registers};
use crate::classes::{ClassIndex, ClassTable, MethodContext};
use crate::code_table::CodeTable;
use crate::fast::holds_plain;

/// Install the existing declaration handle and its names in the final
/// object. Only built-in reflectors with a verified layout can get here.
pub(super) fn bound_reflector<T: 'static>(
    classes: &mut ClassTable,
    kind: ReflectorKind,
    names: &[Value],
    state: Rc<T>,
) -> Option<Value> {
    let object = classes.allocate_reflector(kind, names)?;
    *object.native.borrow_mut() = Some(Box::new(state));
    Some(Value::Object(object))
}

/// `getMethods()` of a class whose methods were all reflected before: the
/// list is made from the class's column of them.
pub(crate) fn method_list(
    cache: &ReflectionCache,
    classes: &mut ClassTable,
    class: ClassIndex,
    filter: Option<i64>,
) -> Option<Value> {
    let (members, functions) = cache.method_functions(class)?;
    let mut make = |function: &Rc<FunctionInfo>| {
        bound_reflector(
            classes,
            ReflectorKind::Method,
            function.names(),
            function.clone(),
        )
    };
    // Linked indices increase in declaration order. With no filter and no
    // inherited private gaps, only the function column needs to be read.
    if filter.is_none()
        && let Some(last) = members.last()
        && last.method?.index as usize == members.len() - 1
    {
        let functions = functions.get(..members.len())?;
        if functions.iter().any(Option::is_none) {
            return None;
        }
        let mut list = Vec::with_capacity(functions.len());
        for function in functions.iter().flatten() {
            list.push(Some(make(function)?));
        }
        return Some(PhpArray::from_list_slots(list).into());
    }
    let wanted = |modifiers: i64| filter.is_none_or(|filter| modifiers & filter != 0);
    // Whether every one is there comes first: a list that is given up
    // halfway would have used object ids.
    let mut count = 0;
    for member in members.iter() {
        if wanted(member.modifiers) {
            functions.get(member.method?.index as usize)?.as_ref()?;
            count += 1;
        }
    }
    if count == 0 {
        return Some(Value::empty_array());
    }
    let mut list = Vec::with_capacity(count);
    for member in members.iter() {
        if wanted(member.modifiers)
            && let Some(function) = &functions[member.method?.index as usize]
        {
            list.push(Some(make(function)?));
        }
    }
    Some(PhpArray::from_list_slots(list).into())
}

/// Read simple positional operands without preparing a native constructor.
/// Dynamic properties, closure targets and missing metadata stay on the
/// ordinary path. In particular a miss must not consume an object id.
#[inline(never)]
pub(crate) fn new_reflector(
    reflector: &str,
    position: Position,
    code: &CodeTable,
    classes: &mut ClassTable,
    registers: &mut Registers,
    reflection: Option<&ReflectionCache>,
) -> Option<usize> {
    let cache = reflection?;
    let caller = position.frame.function;
    let base = position.frame.base();
    let instructions = code.instructions(caller).get(position.ip..)?;
    let (first, member, dst) = match (reflector, instructions) {
        ("ReflectionClass", [first, I::Call { dst, .. }, ..]) => (first, None, dst),
        ("ReflectionProperty" | "ReflectionMethod", [first, second, I::Call { dst, .. }, ..]) => {
            (first, Some(second), dst)
        }
        _ => return None,
    };
    let operand = |send: &I| match *send {
        I::SendConst { constant } => code.cache(caller).constants.get(constant.index()),
        I::SendLocal { local } | I::SendValue { src: local, .. } => {
            registers.stored_at(base + local.index())?.as_ref()
        }
        _ => None,
    };
    let class = match operand(first)? {
        Value::Object(object) => object
            .class
            .as_any()
            .downcast_ref::<crate::classes::Class>()?,
        name => classes.named(name.as_str_bytes()?)?.as_ref(),
    };
    let index = class.index;
    let value = if let Some(send) = member {
        let name = operand(send)?.as_str_bytes()?;
        if reflector == "ReflectionMethod" {
            if class.name == "Closure" {
                return None;
            }
            let method = cache.method_by_bytes(index, name)?;
            bound_reflector(
                classes,
                ReflectorKind::Method,
                method.names(),
                method.clone(),
            )?
        } else {
            let properties = cache.properties_ref(index)?;
            let property = properties.iter().find(|p| p.name.as_bytes() == name)?;
            bound_reflector(
                classes,
                ReflectorKind::Property,
                property.property_names.as_ref()?,
                property.clone(),
            )?
        }
    } else {
        let info = cache.info_ref(index)?;
        let name = std::slice::from_ref(&info.name_value);
        bound_reflector(classes, ReflectorKind::Class, name, info.clone())?
    };
    registers.put(base + dst.index(), value);
    Some(position.ip + 2 + usize::from(member.is_some()))
}

/// A single positional or named argument to a plain constructor needs
/// neither a PHP array nor a prepared native call. Only accept independent
/// loads into scratch registers whose previous values can be dropped freely.
/// The binder verifies the parameter name and type before creating anything.
#[inline(never)]
pub(crate) fn new_instance_args(
    position: Position,
    code: &CodeTable,
    classes: &mut ClassTable,
    registers: &mut Registers,
    context: &MethodContext,
) -> Option<usize> {
    let receiver = context.receiver.as_ref()?;
    let caller = position.frame.function;
    let base = position.frame.base();
    let written = code.instructions(caller).get(position.ip..)?;
    if matches!(written, [I::LoadConst { .. }, ..]) {
        return new_instance_filled(position, code, classes, registers, receiver);
    }
    let [I::NewArray { dst: array, .. }, rest @ ..] = written else {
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

/// [`new_instance_args`] with one named argument: its name is in a constant
/// array, and `ArrayFill` puts the variable in that.
#[inline(never)]
fn new_instance_filled(
    position: Position,
    code: &CodeTable,
    classes: &mut ClassTable,
    registers: &mut Registers,
    receiver: &Object,
) -> Option<usize> {
    let caller = position.frame.function;
    let base = position.frame.base();
    let &[
        I::LoadConst {
            dst: array,
            constant,
        },
        I::ArrayFill {
            array: filled,
            src: local,
            position: 0,
        },
        I::SendTake { src: sent, .. },
        I::Call { dst, .. },
        ..,
    ] = code.instructions(caller).get(position.ip..)?
    else {
        return None;
    };
    if [filled, sent, dst] != [array; 3]
        || local == array
        || !holds_plain(registers.stored_at(base + array.index())?)
    {
        return None;
    }
    let Value::Array(shape) = code.cache(caller).constants.get(constant.index())? else {
        return None;
    };
    if shape.len() != 1 {
        return None;
    }
    let (key, _) = shape.first()?;
    let name = key.as_str_bytes()?;
    let value = registers.stored_at(base + local.index())?.as_ref()?;
    if value.is_reference() {
        return None;
    }
    let state = receiver.native.try_borrow().ok()?;
    let info = state.as_ref()?.downcast_ref::<Rc<ClassInfo>>()?;
    let inputs = Inputs::Single(Some(name), value);
    let result = construct_plain(code, classes, info.id, inputs, true)?;
    registers.put(base + dst.index(), result);
    Some(position.ip + 4)
}

/// A computed value has no method site. When an integer operation can run
/// without PHP and its temporary is overwritten by the call, pass the
/// result straight to the regular direct handler. On decline there is no
/// write and the VM will evaluate the expression in its normal context.
#[inline(never)]
pub(crate) fn write_computed(
    position: Position,
    code: &CodeTable,
    registers: &Registers,
    receiver: &Object,
    entry: &MethodEntry,
) -> Option<(usize, phera_bytecode::Reg, Value)> {
    if !matches!(
        entry.name,
        "setValue" | "setRawValue" | "setRawValueWithoutLazyInitialization"
    ) {
        return None;
    }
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
    // All three writers take an object and a mixed value in this form.
    // The direct handler checks lazy objects, hooks, references and types.
    let Value::Object(object) = registers.stored_at(base + local.index())?.as_ref()? else {
        return None;
    };
    let left = registers.stored_at(base + lhs.index())?.as_ref()?;
    let right = Value::Int(i64::from(rhs));
    let value = crate::operators::fast_numeric_binary(op, left, &right)?;
    let result = entry.direct?(
        receiver,
        &[Some(Value::Object(object.clone())), Some(value)],
    )?;
    Some((position.ip + 4, dst, result))
}
