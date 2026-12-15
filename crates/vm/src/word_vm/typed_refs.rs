//! References to typed properties.
//!
//! ```php
//! class Order { public int $total = 0; }
//! $total = &$order->total;
//! $total = 'many';   // TypeError: the property would hold a string
//! ```
//!
//! A reference remembers the type of the property it was made for. That
//! answers nearly every write by itself. Only when a value does not fit are
//! the objects searched for properties that still hold the reference: the
//! property can be unset, bound elsewhere or gone, and then anything may be
//! written.

use phera_bytecode::{TypeId, TypeMask};

use super::heap::RefType;
use super::properties::Found;
use super::val::WordVal;
use super::{Res, Unwind, WordVm};

/// A typed property that holds a reference.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Holder {
    ty: TypeId,
    declaring: u32,
    name: WordVal,
}

impl WordVm<'_> {
    /// Remembers that a property of type `ty` holds the reference now.
    pub(super) fn note_reference_type(&mut self, cell: WordVal, ty: TypeId) {
        let known = self.heap.reference_type(cell);
        let noted = match known {
            RefType::Any => RefType::One(ty.0),
            RefType::One(other) if other == ty.0 => return,
            RefType::One(_) | RefType::Several => RefType::Several,
        };
        self.heap.set_reference_type(cell, noted);
    }

    /// The value as it may be written to a reference: converted for the
    /// typed properties that hold it. The value changes owner.
    #[inline]
    pub(super) fn value_for_reference(&mut self, cell: WordVal, value: WordVal) -> Res<WordVal> {
        match self.heap.reference_type(cell) {
            RefType::Any => Ok(value),
            RefType::One(ty)
                if self.program.unit.types[ty as usize]
                    .mask
                    .intersects(value.type_bit()) =>
            {
                Ok(value)
            }
            _ => self.convert_for_holders(cell, value),
        }
    }

    #[cold]
    #[inline(never)]
    fn convert_for_holders(&mut self, cell: WordVal, value: WordVal) -> Res<WordVal> {
        let holders = self.reference_holders(cell);
        let Some(&first) = holders.first() else {
            self.heap.set_reference_type(cell, RefType::Any);
            return Ok(value);
        };
        let strict = self.function().source.strict_types;
        // `__toString` can let go of the reference.
        self.heap.own(cell);
        let original = self.heap.own(value);
        let converted = self.coerce_in(value, first.ty, strict, first.declaring);
        let result = match converted {
            Ok(Ok(converted)) => self.agree(&holders, original, converted, strict),
            Ok(Err(refused)) => {
                self.drop_quietly(refused);
                self.refuse_for_holder(original, first)
            }
            Err(Unwind::Throw) => {
                // What `__toString` threw becomes the previous exception.
                let cause = std::mem::replace(&mut self.thrown, WordVal::UNDEF);
                let refused = self.refuse_for_holder(original, first);
                self.chain_previous(self.thrown, cause);
                refused
            }
            Err(error) => Err(error),
        };
        self.drop_quietly(original);
        self.drop_quietly(cell);
        if let Ok(converted) = result {
            self.keep_converted(converted);
        }
        result
    }

    fn refuse_for_holder<T>(&mut self, value: WordVal, holder: Holder) -> Res<T> {
        let message = format!(
            "Cannot assign {} to reference held by property {} of type {}",
            self.given(value),
            self.holder_name(holder),
            self.type_display(holder.ty, holder.declaring),
        );
        self.throw_error("TypeError", message)
    }

    /// Every other property must make the same of the value.
    fn agree(
        &mut self,
        holders: &[Holder],
        original: WordVal,
        converted: WordVal,
        strict: bool,
    ) -> Res<WordVal> {
        for &other in &holders[1..] {
            if other.ty == holders[0].ty {
                continue;
            }
            let copy = self.heap.own(original);
            let also = self.coerce_in(copy, other.ty, strict, other.declaring);
            let also = self.or_drop(also, converted)?;
            let (value, fits) = match also {
                Ok(value) => (value, true),
                Err(value) => (value, false),
            };
            let same = fits && self.identical(value, converted);
            self.drop_quietly(value);
            if same {
                continue;
            }
            self.drop_quietly(converted);
            if !fits {
                return self.refuse_for_holder(original, other);
            }
            let message = format!(
                "Cannot assign {} to reference held by property {} of type {} and property \
                 {} of type {}, as this would result in an inconsistent type conversion",
                self.given(original),
                self.holder_name(holders[0]),
                self.type_display(holders[0].ty, holders[0].declaring),
                self.holder_name(other),
                self.type_display(other.ty, other.declaring),
            );
            return self.throw_error("TypeError", message);
        }
        Ok(converted)
    }

    /// `$order->total = &$variable`: the value the reference has must fit
    /// the property, and the reference is the property's from here on.
    pub(super) fn bind_typed(
        &mut self,
        cell: WordVal,
        ty: TypeId,
        declaring: u32,
        name: WordVal,
    ) -> Res {
        let before = self.heap.referent(cell);
        let copy = self.heap.own(before);
        let converted = self.coerce_member(copy, ty, declaring, name)?;
        if converted != before && self.heap.reference_type(cell) != RefType::Any {
            let holders = self.reference_holders(cell);
            if let Some(&first) = holders.first()
                && !self.identical(converted, before)
            {
                self.drop_quietly(converted);
                let message = format!(
                    "Reference with value of type {} held by property {} of type {} is not \
                     compatible with property {}::${} of type {}",
                    self.given(before),
                    self.holder_name(first),
                    self.type_display(first.ty, first.declaring),
                    self.classes[declaring as usize].display,
                    self.text(name),
                    self.type_display(ty, declaring),
                );
                return self.throw_error("TypeError", message);
            }
        }
        let old = std::mem::replace(self.heap.referent_mut(cell), converted);
        self.note_reference_type(cell, ty);
        self.release(old)
    }

    /// Whether writing an element may turn null in a reference into an array.
    pub(super) fn check_array_in_reference(&mut self, cell: WordVal) -> Res {
        if self.heap.reference_type(cell) == RefType::Any {
            return Ok(());
        }
        let holders = self.reference_holders(cell);
        let refusing = holders
            .iter()
            .find(|holder| !self.takes_array(holder.ty))
            .copied();
        let Some(holder) = refusing else {
            return Ok(());
        };
        let message = format!(
            "Cannot auto-initialize an array inside a reference held by property {} of type {}",
            self.holder_name(holder),
            self.type_display(holder.ty, holder.declaring),
        );
        self.throw_error("TypeError", message)
    }

    pub(super) fn takes_array(&self, ty: TypeId) -> bool {
        let allowed = TypeMask::ARRAY.union(TypeMask::ITERABLE);
        self.program.unit.types[ty.index()].mask.intersects(allowed)
    }

    /// The error of `$object->count++` where no integer is left.
    pub(super) fn check_property_step(&mut self, object: WordVal, name: WordVal, up: bool) -> Res {
        let class = self.heap.object(object).class;
        let Found::Slot(slot) = self.find_property(class, name, self.scope()) else {
            return Ok(());
        };
        let held = self.heap.object(object).slots[slot as usize];
        if held.is_ref() {
            return self.check_reference_step(held, up);
        }
        let property = &self.classes[class as usize].properties[slot as usize];
        self.check_typed_step(property.ty, property.declaring, name, up)
    }

    /// The same for a property that is already found.
    pub(super) fn check_typed_step(
        &mut self,
        ty: Option<TypeId>,
        declaring: u32,
        name: WordVal,
        up: bool,
    ) -> Res {
        let Some(ty) = ty.filter(|&ty| !self.takes_float(ty)) else {
            return Ok(());
        };
        let (action, end) = step_words(up);
        let message = format!(
            "Cannot {action} property {}::${} of type {} past its {end} value",
            self.classes[declaring as usize].display,
            self.text(name),
            self.type_display(ty, declaring),
        );
        self.throw_error("TypeError", message)
    }

    fn takes_float(&self, ty: TypeId) -> bool {
        let mask = self.program.unit.types[ty.index()].mask;
        mask.intersects(TypeMask::FLOAT) || mask == TypeMask::MIXED
    }

    /// The error of `$reference++` where no integer is left, if a property
    /// without `float` in its type holds the reference.
    pub(super) fn check_reference_step(&mut self, cell: WordVal, up: bool) -> Res {
        if self.heap.reference_type(cell) == RefType::Any {
            return Ok(());
        }
        let holders = self.reference_holders(cell);
        let Some(&holder) = holders.iter().find(|holder| !self.takes_float(holder.ty)) else {
            return Ok(());
        };
        let (action, end) = step_words(up);
        let message = format!(
            "Cannot {action} a reference held by property {} of type {} past its {end} value",
            self.holder_name(holder),
            self.type_display(holder.ty, holder.declaring),
        );
        self.throw_error("TypeError", message)
    }

    /// The typed properties that hold a reference now.
    fn reference_holders(&self, cell: WordVal) -> Vec<Holder> {
        let mut holders = Vec::new();
        for property in &self.static_properties {
            if property.cell == cell
                && let Some(ty) = property.ty
            {
                holders.push(Holder {
                    ty,
                    declaring: property.declaring,
                    name: property.name,
                });
            }
        }
        let live = self.heap.objects.rc.iter().zip(&self.heap.objects.data);
        for (_, object) in live.filter(|&(&count, _)| count != 0) {
            let class = &self.classes[object.class as usize];
            for (property, &value) in class.properties.iter().zip(&object.slots) {
                if value == cell
                    && let Some(ty) = property.ty
                {
                    holders.push(Holder {
                        ty,
                        declaring: property.declaring,
                        name: property.name,
                    });
                }
            }
        }
        holders
    }

    fn holder_name(&self, holder: Holder) -> String {
        let class = &self.classes[holder.declaring as usize].display;
        format!("{class}::${}", self.text(holder.name))
    }
}

/// How messages about `++` and `--` name the step and where it ends.
pub(super) fn step_words(up: bool) -> (&'static str, &'static str) {
    if up {
        ("increment", "maximal")
    } else {
        ("decrement", "minimal")
    }
}
