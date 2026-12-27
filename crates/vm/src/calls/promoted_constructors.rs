//! `new` of a class whose constructor only stores its parameters.
//!
//! ```php
//! final class Line
//! {
//!     public function __construct(
//!         private readonly Product $product,
//!         private readonly int $count = 1,
//!     ) {}
//! }
//! $lines[] = new Line($product, count: 2);
//! ```
//!
//! What such a constructor does is known when its class is
//! ([`PromotedCtor`]): which parameter goes into which property. When the
//! arguments are at hand, the loop makes the object with its properties in
//! place, where the constructor would need a window and a frame, and find
//! every property again. Nothing can see the difference: no code runs in
//! that frame. An argument that has to be computed, converted or refused is
//! for the general sequence, which starts at the `New` with nothing changed.

use std::rc::Rc;

use phera_bytecode::{Instruction, Reg, TypeMask};
use phera_value::{Properties, Value};
use smallvec::SmallVec;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::classes::class::{PromotedCtor, PromotedDefault, PromotedField};
use crate::classes::{Class, ClassTable};
use crate::fast::{duplicate, holds_plain, store};

impl PromotedField {
    /// `value` as the property of this field takes it, when its parameter
    /// and the property take it without a conversion that PHP code can see.
    #[inline]
    fn accept(self, value: Value, class: &Class, classes: &ClassTable) -> Option<Value> {
        let takes = |untyped: u8, mask: TypeMask, value: &Value| {
            self.flags & untyped != 0 || mask.intersects(crate::types::own_type(value))
        };
        if takes(Self::PARAM_UNTYPED, self.param_mask, &value)
            && takes(Self::PROP_UNTYPED, self.prop_mask, &value)
        {
            return Some(value);
        }
        match value {
            Value::Object(ref object) if self.flags & Self::CLASS_TYPED != 0 => {
                let given = object.class.as_any().downcast_ref::<Class>()?;
                class
                    .property_table()
                    .allows_object_class(usize::from(self.slot), given, classes)
                    .then_some(value)
            }
            // An integer for a `float` parameter or property.
            Value::Int(integer) => {
                let float = Value::Float(integer as f64);
                let widens = |untyped: u8, mask: TypeMask| {
                    self.flags & untyped != 0 || mask.intersects(TypeMask::FLOAT)
                };
                (widens(Self::PARAM_UNTYPED, self.param_mask)
                    && widens(Self::PROP_UNTYPED, self.prop_mask))
                .then_some(float)
            }
            _ => None,
        }
    }
}

impl Machine<'_> {
    /// Finishes the `new` of `class` whose `New` is before `position`, and
    /// goes on after its `Call`. `None`, with nothing that PHP code can see
    /// changed, for the general sequence.
    #[inline(never)]
    pub(super) fn construct_promoted<const GUARDED: bool>(
        &mut self,
        position: Position,
        class: &Rc<Class>,
        promoted: &PromotedCtor,
    ) -> Option<Step> {
        use Instruction as I;
        if !self.runs_lean() || self.code.records_hot() {
            return None;
        }
        let table = self.code;
        let caller = position.frame.function;
        let base = position.frame.base();
        let code = table.instructions(caller);
        let parameters = usize::from(promoted.param_count);
        let mut arguments = SmallVec::<[Option<Value>; 4]>::new();
        arguments.resize_with(parameters, || None);
        // The registers that sends empty.
        let mut taken = SmallVec::<[Reg; 4]>::new();
        // A load whose register the next send reads.
        let mut loaded: Option<(Reg, Value)> = None;
        let mut positional = 0;
        let mut name = None;
        let mut ip = position.ip;
        let destination = loop {
            let instruction = code.get(ip)?;
            ip += 1;
            // Anything but a plain send of its own register may read it.
            if !matches!(
                instruction,
                I::NameArgument { .. } | I::SendValue { .. } | I::SendTake { .. }
            ) && let Some((register, value)) = loaded.take()
            {
                let slot = base + register.index();
                if !self.registers.stored_at(slot).is_some_and(holds_plain) {
                    return None;
                }
                self.registers.put(slot, value);
            }
            let value = match *instruction {
                I::SendLocal { local: src }
                | I::SendValue { src, .. }
                | I::SendTake { src, .. } => match loaded.take() {
                    Some((register, value)) if register == src => value,
                    Some(_) => return None,
                    None => {
                        let Some(Some(stored)) = self.registers.stored_at(base + src.index())
                        else {
                            return None;
                        };
                        if matches!(instruction, I::SendTake { .. }) {
                            taken.push(src);
                        }
                        duplicate(&*stored.try_deref().ok()?)
                    }
                },
                I::SendConst { constant } => {
                    let constants = &table.cache(caller).constants;
                    constants.get(constant.index())?.clone()
                }
                I::SendPath { path } => self.path_value(Position { ip, ..position }, path)?,
                I::NameArgument { name: next } => {
                    name = Some(next);
                    continue;
                }
                // `new $class(...$dependencies)`: a list, without a name before
                // it, and no longer than the parameters that are left.
                I::SendSpread { src } => {
                    let operand = self.registers.slot_at(base + src.index());
                    let list = operand.as_deref()?.as_ref()?.try_deref().ok()?;
                    let Value::Array(list) = &*list else {
                        return None;
                    };
                    let (_, elements) = list.list_slots()?;
                    let places = arguments.get_mut(positional..positional + elements.len())?;
                    for (place, element) in places.iter_mut().zip(elements) {
                        *place = match element {
                            None | Some(Value::Reference(_)) => return None,
                            Some(value) => Some(duplicate(value)),
                        };
                    }
                    positional += elements.len();
                    continue;
                }
                I::Call { dst, .. } => break dst,
                ref load => {
                    loaded = Some(match *load {
                        I::LoadInt { dst, value } => (dst, Value::Int(i64::from(value))),
                        _ => self.operand(Position { ip, ..position }, load)?,
                    });
                    continue;
                }
            };
            let index = match name.take() {
                Some(name) => {
                    positional = parameters;
                    let name = table.cache(caller).names.get(name.index())?;
                    let names = &table.unit(promoted.function).names;
                    let declared = &table.function(promoted.function).parameters;
                    declared.iter().position(|parameter| {
                        names[parameter.name.index()].as_bytes() == name.text.as_bytes()
                    })?
                }
                None => {
                    positional += 1;
                    positional - 1
                }
            };
            let argument = arguments.get_mut(index)?;
            if argument.replace(value).is_some() {
                return None;
            }
        };
        for (argument, default) in arguments.iter_mut().zip(&promoted.defaults) {
            if argument.is_none() {
                *argument = Some(match *default {
                    PromotedDefault::None => return None,
                    PromotedDefault::Null => Value::Null,
                    PromotedDefault::Bool(value) => Value::Bool(value),
                    PromotedDefault::Int(value) => Value::Int(i64::from(value)),
                    PromotedDefault::Literal(constant) => {
                        let constants = &table.cache(promoted.function).constants;
                        constants.get(constant.index())?.clone()
                    }
                });
            }
        }
        // Releasing what the destination held may run a destructor.
        let destination_slot = self.registers.stored_at(base + destination.index())?;
        if GUARDED && !holds_plain(destination_slot) {
            return None;
        }
        let mut value_of = |field: &PromotedField| {
            let value = arguments[usize::from(field.param)].take()?;
            field.accept(value, class, self.classes)
        };
        let properties = if promoted.covers_inline > 0 {
            let mut slots = [const { None }; 4];
            for field in &promoted.fields {
                slots[usize::from(field.slot)] = Some(value_of(field)?);
            }
            Properties::from_inline_slots(class.layout.clone(), promoted.covers_inline, slots)
        } else {
            let mut properties = self.classes.template(class)?.clone();
            for field in &promoted.fields {
                properties.set_slot(usize::from(field.slot), value_of(field)?)?;
            }
            properties
        };
        // Nor may a parameter that no property got.
        if GUARDED && arguments.iter().any(|left| !holds_plain(left)) {
            return None;
        }
        let object = self
            .classes
            .allocate_with_properties(class.clone(), properties);
        for register in taken {
            drop(self.registers.take_defined(base + register.index()));
        }
        let slots = &mut self.registers.tail_mut(base);
        let _ = store::<GUARDED, _>(slots, destination, Value::Object(object));
        if self.spend_work() {
            self.publish(ip);
            return Some(Step::Yield);
        }
        Some(Step::Done(ip))
    }
}
