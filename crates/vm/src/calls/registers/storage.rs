//! Direct PHP values are already addressable and form native argument slices.
use super::{Read, Value};
use phera_value::Shared;
pub(crate) use phera_value::ValueRef as OperandRef;
pub(crate) struct Operand<'a>(pub(super) &'a Slot);
impl Operand<'_> {
    #[inline]
    pub(crate) fn into_owned(self) -> Option<Value> {
        self.0.clone()
    }
}
impl<'a> Operand<'a> {
    /// A borrow that outlives the operand, without following PHP references.
    #[inline]
    pub(crate) fn stored(self) -> Option<&'a Value> {
        self.0.as_ref()
    }

    pub(crate) fn deref_or_null(operand: Option<Self>) -> OperandRef<'a> {
        operand
            .and_then(Self::stored)
            .unwrap_or(&Value::Null)
            .deref()
    }
}
impl AsRef<Option<Value>> for Operand<'_> {
    #[inline(always)]
    fn as_ref(&self) -> &Option<Value> {
        self.0
    }
}

pub(super) type Slot = Option<Value>;

pub(crate) struct Arguments<'a>(&'a [Slot]);
impl Arguments<'_> {
    pub(crate) fn as_slice(&self) -> &[Slot] {
        self.0
    }
}
impl std::ops::Deref for Arguments<'_> {
    type Target = [Slot];
    fn deref(&self) -> &[Slot] {
        self.0
    }
}
impl<'a> Read<'a> {
    pub(crate) fn values(&self) -> Arguments<'a> {
        Arguments(self.slots)
    }
}

#[inline(always)]
pub(super) fn array_mut(slot: &mut Slot) -> Option<&mut Shared<phera_value::PhpArray>> {
    let Some(Value::Array(array)) = slot else {
        return None;
    };
    Some(array)
}

#[inline]
pub(super) fn target_source<'a>(
    [target, source]: [&'a mut Slot; 2],
) -> Option<(&'a mut Value, Operand<'a>)> {
    Some((target.as_mut()?, Operand(source)))
}

#[inline(always)]
pub(super) fn string(slot: &Slot) -> Option<phera_value::StrRef<'_>> {
    slot.as_ref()?.str_ref()
}

#[inline(always)]
pub(super) fn integer(slot: &Slot) -> Option<i64> {
    match slot {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    }
}

// Keep drop glue for occupied slots out of the call and return paths.
#[inline(always)]
pub(super) fn write_new(slot: &mut Slot, value: Value) {
    match slot {
        slot @ None => *slot = Some(value),
        slot => replace(slot, value),
    }
}

#[inline(always)]
pub(super) fn write_return(slot: &mut Slot, value: Value) {
    match (slot, value) {
        (Some(Value::Int(target)), Value::Int(integer)) => *target = integer,
        (slot, value) => write_new(slot, value),
    }
}

#[cold]
#[inline(never)]
fn replace(slot: &mut Slot, value: Value) {
    *slot = Some(value);
}

#[inline(always)]
pub(super) fn copy_slot(src: &Slot, dst: &mut Slot) {
    if let Some(value) = src {
        crate::fast::write_slot(dst, Some(crate::fast::duplicate(value)));
    }
}
