//! Iterator methods expressed entirely in terms of declared properties.
//!
//! Resolve the same public methods and property slots as a normal invocation,
//! once per traversal. Keep the receiver live and re-read its slots each time.
//! A loop body can change any of them, including binding one by reference.

use std::rc::Rc;

use phera_bytecode::{
    BinaryOp, FetchMode, IncDec, Instruction as I, PathBase, PathId, Step, TypeMask,
};
use phera_extension_api::{
    Context, NativeResult,
    traversal::{IteratorStep, StepFuture, Traversal},
};
use phera_value::{Object, Properties, Value};

use crate::{
    Vm,
    calls::fast_calls::return_fits,
    classes::{Class, offsets::plain_engine_method, property_table::PackedProp},
    code_table::FunctionIndex,
    function_facts::FunctionLeaf,
};

/// An ordinary property read, optionally combined with a second operand.
struct Reader {
    slot: u16,
    binary: Option<(BinaryOp, Operand)>,
    result: Option<TypeMask>,
}

enum Operand {
    Slot(u16),
    Int(i32),
}

struct Change {
    slot: u16,
    delta: i64,
}

/// A possible write by next(), visible to valid/current/key but not yet
/// committed. If any method needs PHP, the VM resumes before next().
struct Pending {
    slot: u16,
    value: i64,
}

pub(super) struct Declared {
    object: Rc<Object>,
    change: Change,
    valid: Reader,
    current: Reader,
    key: Option<Reader>,
}

impl Declared {
    pub(super) fn link(vm: &Vm, class: &Class, object: &Rc<Object>) -> Option<Self> {
        if vm.debugger.is_some() || vm.pending_callbacks {
            return None;
        }
        let resolve = |name| {
            let function = plain_engine_method(&vm.code, class.methods.get(name)?, 0)?;
            // Attribute diagnostics need a real method frame.
            let metadata = vm
                .code
                .unit(function)
                .function_metadata
                .get(vm.code.local(function)?)?;
            metadata
                .declaration
                .attributes
                .is_empty()
                .then_some(function)
        };
        let change = Change::link(vm, class, resolve("next")?)?;
        let read = |name| Reader::link(vm, class, resolve(name)?);
        Some(Self {
            change,
            valid: read("valid")?,
            current: read("current")?,
            key: read("key"),
            object: object.clone(),
        })
    }
}

/// A property visible in this method's lexical scope, including a private
/// property shadowed by a subclass.
fn property(vm: &Vm, class: &Class, function: FunctionIndex, path: PathId) -> Option<PackedProp> {
    let path = vm.code.function(function).paths.get(path.index())?;
    let (PathBase::This { .. }, [Step::Property(name)]) = (path.base, path.steps.as_slice()) else {
        return None;
    };
    let scope = vm.code.facts(function).class();
    let key = vm.code.unit_prop_key(function, *name);
    let slot = class.property_table().resolve(key, scope)?;
    (slot.visible_to(scope, &vm.classes) && slot.is_plain_readable()).then_some(slot)
}

impl Change {
    fn link(vm: &Vm, class: &Class, function: FunctionIndex) -> Option<Self> {
        let facts = vm.code.facts(function);
        if facts
            .return_mask
            .is_some_and(|mask| !mask.intersects(TypeMask::VOID))
        {
            return None;
        }
        let [
            I::IncDecProp {
                path,
                mode,
                is_this: true,
                ..
            },
            rest @ ..,
        ] = &facts.instructions[..]
        else {
            return None;
        };
        if !matches!(rest, [I::ReturnNull] | [I::Clear { .. }, I::ReturnNull]) {
            return None;
        }
        let slot = property(vm, class, function, *path)?;
        if !slot.is_plain_writable() || !slot.allows_int() {
            return None;
        }
        let delta = match mode {
            IncDec::PreIncrement | IncDec::PostIncrement => 1,
            IncDec::PreDecrement | IncDec::PostDecrement => -1,
        };
        Some(Self {
            slot: u16::try_from(slot.slot()).ok()?,
            delta,
        })
    }
}

impl Reader {
    fn link(vm: &Vm, class: &Class, function: FunctionIndex) -> Option<Self> {
        let facts = vm.code.facts(function);
        let slot = |path| u16::try_from(property(vm, class, function, path)?.slot()).ok();
        let (first, binary) = if let FunctionLeaf::ReturnThisProp(path) = facts.leaf {
            (slot(path)?, None)
        } else {
            let code = match &facts.instructions[..] {
                [body @ .., I::ReturnNull] => body,
                body => body,
            };
            let [
                I::FetchProp {
                    dst: left,
                    path,
                    mode: FetchMode::Read,
                    is_this: true,
                    ..
                },
                body @ ..,
                I::Return { src },
            ] = code
            else {
                return None;
            };
            let binary = match body {
                [
                    I::FetchProp {
                        dst: right,
                        path,
                        mode: FetchMode::Read,
                        is_this: true,
                        ..
                    },
                    I::Binary { op, dst, lhs, rhs },
                ] if left != right && lhs == left && rhs == right && dst == src => {
                    (*op, Operand::Slot(slot(*path)?))
                }
                [I::BinaryInt { op, dst, lhs, rhs }] if lhs == left && dst == src => {
                    (*op, Operand::Int(*rhs))
                }
                _ => return None,
            };
            (slot(*path)?, Some(binary))
        };
        Some(Self {
            slot: first,
            binary,
            result: facts.return_mask,
        })
    }

    #[inline]
    fn read(&self, properties: &Properties, pending: Option<&Pending>) -> Option<Value> {
        let load = |slot: u16| {
            if let Some(next) = pending
                && next.slot == slot
            {
                return Some(Value::Int(next.value));
            }
            let value = properties.slot(usize::from(slot))?;
            if value.is_reference() || value.is_object() || value.is_resource() {
                return None;
            }
            Some(crate::fast::duplicate(value))
        };
        let mut value = load(self.slot)?;
        if let Some((op, ref operand)) = self.binary {
            let right = match operand {
                Operand::Slot(slot) => load(*slot)?,
                Operand::Int(integer) => Value::Int(i64::from(*integer)),
            };
            value = crate::operators::fast_numeric_binary(op, &value, &right)?;
        }
        self.result
            .is_none_or(|mask| return_fits(mask, &value))
            .then_some(value)
    }
}

impl Traversal for Declared {
    fn advance_entry(&mut self, with_key: bool, _: u8) -> Option<(Value, Option<Value>)> {
        if self.object.lazy().is_some() {
            return None;
        }
        self.object.update(|properties| {
            properties.layout()?;
            let slot = usize::from(self.change.slot);
            let Value::Int(old) = properties.slot(slot)? else { return None };
            let next = Pending { slot: self.change.slot, value: old.checked_add(self.change.delta)? };
            // On exhaustion let the ordinary path advance to the final
            // position and perform the loop's end jump.
            if !matches!(self.valid.read(properties, Some(&next))?, Value::Boolean(flag) if flag.get()) {
                return None;
            }
            let value = self.current.read(properties, Some(&next))?;
            let key = if with_key {
                Some(self.key.as_ref()?.read(properties, Some(&next))?)
            } else {
                None
            };
            *properties.slot_mut(slot)? = Value::Int(next.value);
            Some((value, key))
        })?
    }

    fn step_native(
        &mut self,
        _: &mut dyn Context,
        operation: IteratorStep,
    ) -> Option<NativeResult> {
        let reader = match operation {
            IteratorStep::Valid => &self.valid,
            IteratorStep::Current => &self.current,
            IteratorStep::Key => self.key.as_ref()?,
            _ => return None,
        };
        if self.object.lazy().is_some() {
            return None;
        }
        self.object
            .with_properties(|properties| {
                properties.layout()?;
                reader.read(properties, None)
            })?
            .map(Ok)
    }

    fn step<'a>(
        &'a mut self,
        context: &'a mut dyn Context,
        operation: IteratorStep,
    ) -> StepFuture<'a> {
        super::php_step(context, &self.object, operation)
    }
}
