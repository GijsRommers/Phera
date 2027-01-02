//! An object's properties: the declared ones in slots, in the class's
//! order, and the others in a table of their own.
//!
//! ```php
//! class P { public $a = 1; public $b = 2; public $c = 3; }
//! $o = new P;              // slots [1, 2, 3], no other properties
//! unset($o->a);            // slots [-, 2, 3]
//! $o->x = 9;               // slots [-, 2, 3], others {x: 9}
//! $o->a = 1;               // slots [1, 2, 3], others {x: 9}
//! var_dump(array_keys(get_object_vars($o)));  // a b c x, as in PHP
//! ```
//!
//! The class's [`PropertyLayout`] holds the declared properties' keys once,
//! in declaration order, parents first: the plain name of a public
//! property, `\0*\0name` for a protected one and `\0Class\0name` for a
//! private one, as PHP stores them. An object holds one slot per key, and
//! `None` where the property is unset or not initialized yet. A declared
//! property keeps its place when it is unset and set again, which is PHP's
//! order. Properties the class does not declare (and every property of a
//! class without a layout, such as `stdClass`) are kept in insertion order
//! in a [`PhpArray`] after the slots.
//!
//! Code that knows a property's slot (a property site, a
//! `ReflectionProperty`) reads and writes it by number. Everything else
//! uses the key, with the methods `PhpArray` has, so that code which
//! looked up a property in the old table reads the same here.

use crate::Shared;
use std::rc::Rc;

use crate::array::{ArrayKey, PhpArray, is_inert, push_owners};
use crate::key_hashes::KeyHashes;
use crate::value::Value;

/// A class's declared instance properties, in the order PHP lists them,
/// with the hash of each key beside them (see [`KeyHashes`]).
#[derive(Debug, PartialEq)]
pub struct PropertyLayout {
    keys: Box<[ArrayKey]>,
    hashes: KeyHashes,
}

impl PropertyLayout {
    pub fn new(keys: impl IntoIterator<Item = ArrayKey>) -> Self {
        let keys: Box<[ArrayKey]> = keys.into_iter().collect();
        let hashes = KeyHashes::new(keys.iter());
        Self { keys, hashes }
    }

    /// The slot of the property stored under `key`, if the class declares
    /// it. Out of line: the interpreter loop inlines [`Properties::slot_for`],
    /// whose remembered slot is right nearly always, and the search would
    /// only make the loop's code bigger.
    #[inline(never)]
    pub fn slot(&self, key: &ArrayKey) -> Option<usize> {
        self.hashes
            .candidates(key)
            .find(|&slot| self.keys[slot] == *key)
    }

    pub fn keys(&self) -> &[ArrayKey] {
        &self.keys
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}

/// One or two values fit next to the class and counts. Keep the four-value
/// constructor interface so the VM can still transfer promoted arguments
/// without copying their default values first.
const INLINE_SLOTS: usize = 2;

/// A declared property whose representation is built on its first PHP-visible read.
pub trait DeferredProperty {
    fn value(&self) -> &Option<Value>;

    /// For its owner, which can do without the value (see
    /// [`Properties::deferred`]).
    fn as_any(&self) -> &dyn std::any::Any;

    /// Adds owned PHP values to the iterative drop stack in reverse destruction order.
    fn release(self: Box<Self>, work: &mut Vec<Value>);
}

/// The first value's unused discriminants distinguish a pair from the
/// smaller variants. One and Pair encode the exact length even without
/// a layout. Only objects with both declared and dynamic properties need
/// space for a second table alongside their slots.
#[derive(Clone, Default)]
enum PropertySlots {
    #[default]
    Empty,
    One([Option<Value>; 1]),
    Pair([Option<Value>; INLINE_SLOTS]),
    Heap(HeapSlots),
    Others(Shared<PhpArray>),
    Both(Box<(PropertySlots, Shared<PhpArray>)>),
}

enum HeapSlots {
    Owned(Box<[Option<Value>]>),
    Shared {
        slots: Rc<[Option<Value>]>,
        leaf: bool,
    },
    Deferred(Box<DeferredSlots>),
}

struct DeferredSlots {
    slots: Box<[Option<Value>]>,
    deferred: Option<DeferredSlot>,
}

struct DeferredSlot {
    index: usize,
    property: Box<dyn DeferredProperty>,
}

impl Clone for HeapSlots {
    fn clone(&self) -> Self {
        match self {
            Self::Owned(slots) => Self::Owned(slots.clone()),
            Self::Shared { slots, leaf } => Self::Shared {
                slots: slots.clone(),
                leaf: *leaf,
            },
            Self::Deferred(state) => {
                let DeferredSlots { slots, deferred } = &**state;
                let mut slots = slots.clone();
                if let Some(deferred) = deferred {
                    slots[deferred.index] = deferred.property.value().clone();
                }
                Self::Owned(slots)
            }
        }
    }
}

impl HeapSlots {
    #[inline]
    fn as_slice(&self) -> &[Option<Value>] {
        match self {
            Self::Owned(slots) => slots,
            Self::Deferred(state) => &state.slots,
            Self::Shared { slots, .. } => slots,
        }
    }

    #[inline]
    fn as_mut_slice(&mut self, slot: Option<usize>) -> &mut [Option<Value>] {
        match self {
            Self::Owned(slots) => slots,
            shared @ Self::Shared { .. } => shared.detach(),
            Self::Deferred(state) => {
                let DeferredSlots { slots, deferred } = &mut **state;
                if deferred
                    .as_ref()
                    .is_some_and(|entry| slot.is_none_or(|slot| slot == entry.index))
                {
                    materialize_slot_entry(slots, deferred);
                }
                slots
            }
        }
    }

    /// Mutable access to `slot` of slots that are shared, which then get
    /// storage of their own, or of which one has no value yet. `None` for
    /// that one.
    #[cold]
    #[inline(never)]
    fn entry_mut_unless_deferred(&mut self, slot: usize) -> Option<&mut Option<Value>> {
        if let Self::Deferred(state) = self
            && state
                .deferred
                .as_ref()
                .is_some_and(|entry| entry.index == slot)
        {
            return None;
        }
        self.as_mut_slice(Some(slot)).get_mut(slot)
    }

    #[cold]
    #[inline(never)]
    fn detach(&mut self) -> &mut [Option<Value>] {
        if let Self::Shared { slots, .. } = self {
            *self = Self::Owned(Box::from(slots.as_ref()));
        }
        match self {
            Self::Owned(slots) => slots,
            Self::Shared { .. } | Self::Deferred(_) => {
                unreachable!("shared property slots detach to owned storage")
            }
        }
    }
}

const _: () = assert!(size_of::<PropertySlots>() == 32);

impl PropertySlots {
    #[inline]
    fn from_len(len: usize) -> Self {
        match len {
            0 => Self::Empty,
            1 => Self::One([None]),
            2 => Self::Pair([None, None]),
            _ => Self::Heap(HeapSlots::Owned(vec![None; len].into_boxed_slice())),
        }
    }

    fn from_boxed(slots: Box<[Option<Value>]>) -> Self {
        match slots.len() {
            0 => Self::Empty,
            1 => Self::One(*Box::<[_; 1]>::try_from(slots).unwrap()),
            2 => Self::Pair(*Box::<[_; 2]>::try_from(slots).unwrap()),
            _ => Self::Heap(HeapSlots::Shared {
                slots: Rc::from(slots),
                leaf: false,
            }),
        }
    }

    #[inline]
    fn promoted(len: u8, values: [Option<Value>; 4]) -> Self {
        match len {
            0 => Self::Empty,
            1 => {
                let [a, ..] = values;
                Self::One([a])
            }
            2 => {
                let [a, b, ..] = values;
                Self::Pair([a, b])
            }
            _ => Self::Heap(HeapSlots::Owned(
                values.into_iter().take(usize::from(len)).collect(),
            )),
        }
    }

    /// Those of the declared properties alone.
    #[inline(always)]
    fn declared(&self) -> &Self {
        match self {
            Self::Both(both) => &both.0,
            slots => slots,
        }
    }

    #[inline(always)]
    fn declared_mut(&mut self) -> &mut Self {
        match self {
            Self::Both(both) => &mut both.0,
            slots => slots,
        }
    }

    #[inline(always)]
    fn others(&self) -> Option<&Shared<PhpArray>> {
        match self {
            Self::Others(others) => Some(others),
            Self::Both(both) => Some(&both.1),
            Self::Empty | Self::One(_) | Self::Pair(_) | Self::Heap(_) => None,
        }
    }

    #[inline(always)]
    fn others_mut(&mut self) -> Option<&mut Shared<PhpArray>> {
        match self {
            Self::Others(others) => Some(others),
            Self::Both(both) => Some(&mut both.1),
            Self::Empty | Self::One(_) | Self::Pair(_) | Self::Heap(_) => None,
        }
    }

    /// Replaces the properties that the class does not declare.
    fn set_others(&mut self, others: Option<Shared<PhpArray>>) {
        drop(self.take_others());
        if let Some(others) = others {
            *self = match std::mem::take(self) {
                Self::Empty => Self::Others(others),
                declared => Self::Both(Box::new((declared, others))),
            };
        }
    }

    #[inline(always)]
    fn take_others(&mut self) -> Option<Shared<PhpArray>> {
        if !matches!(self, Self::Others(_) | Self::Both(_)) {
            return None;
        }
        self.detach_others()
    }

    #[inline(never)]
    fn detach_others(&mut self) -> Option<Shared<PhpArray>> {
        match std::mem::take(self) {
            Self::Others(others) => Some(others),
            Self::Both(both) => {
                let (declared, others) = *both;
                *self = declared;
                Some(others)
            }
            declared => {
                *self = declared;
                None
            }
        }
    }

    #[inline]
    fn stored(&self) -> &[Option<Value>] {
        match self.declared() {
            Self::One(values) => values,
            Self::Pair(values) => values,
            Self::Heap(slots) => slots.as_slice(),
            _ => &[],
        }
    }

    fn deferred(&self) -> Option<&DeferredSlot> {
        match self.declared() {
            Self::Heap(HeapSlots::Deferred(state)) => state.deferred.as_ref(),
            _ => None,
        }
    }

    fn entries(&self) -> impl Iterator<Item = &Option<Value>> {
        let slots = self.stored();
        let (first, deferred, rest) = match self.deferred() {
            Some(DeferredSlot { index, property }) => (
                &slots[..*index],
                Some(property.value()),
                &slots[*index + 1..],
            ),
            None => (slots, None, &[][..]),
        };
        first.iter().chain(deferred).chain(rest)
    }

    #[inline(always)]
    fn as_mut_slice(&mut self, slot: Option<usize>) -> &mut [Option<Value>] {
        match self.declared_mut() {
            Self::One(values) => values,
            Self::Pair(values) => values,
            Self::Heap(slots) => slots.as_mut_slice(slot),
            _ => &mut [],
        }
    }

    #[inline]
    fn heap_bytes(&self) -> usize {
        match self {
            Self::Both(both) => std::mem::size_of_val(&**both) + both.0.heap_bytes(),
            Self::Heap(HeapSlots::Owned(slots)) => std::mem::size_of_val(slots.as_ref()),
            Self::Heap(HeapSlots::Deferred(state)) => {
                size_of::<DeferredSlots>() + std::mem::size_of_val(state.slots.as_ref())
            }
            Self::Heap(HeapSlots::Shared { slots, .. }) if Rc::strong_count(slots) == 1 => {
                std::mem::size_of_val(slots.as_ref())
            }
            _ => 0,
        }
    }
}

#[cold]
#[inline(never)]
fn materialize_slot_entry(slots: &mut [Option<Value>], deferred: &mut Option<DeferredSlot>) {
    if let Some(deferred) = deferred.take() {
        slots[deferred.index] = deferred.property.value().clone();
    }
}

/// Keep the deferred property's owners at its place in the declared slot order.
fn take_deferred_slots(
    slots: &mut [Option<Value>],
    DeferredSlot { index, property }: DeferredSlot,
    work: &mut Vec<Value>,
) {
    let (before, tail) = slots.split_at_mut(index);
    // Leave scalars and strings in place for slice drop. Only owners need
    // to move onto the work stack around the deferred property's owners.
    let owner = |slot: &mut Option<Value>| slot.take_if(|value| !is_inert(value));
    work.extend(tail[1..].iter_mut().rev().filter_map(owner));
    property.release(work);
    work.extend(before.iter_mut().rev().filter_map(owner));
}

/// What a declared slot held that a fast numeric setter can change.
#[derive(Clone, Copy)]
pub(crate) struct Number {
    slot: u32,
    value: NumberValue,
}

#[derive(Clone, Copy)]
enum NumberValue {
    Missing,
    Int(i64),
    /// The bits, since `0.0 == -0.0`.
    Double(u64),
}

impl NumberValue {
    fn of(value: &Option<Value>) -> Option<Self> {
        match value {
            None => Some(Self::Missing),
            Some(Value::Int(number)) => Some(Self::Int(*number)),
            Some(Value::Double(number)) => Some(Self::Double(number.get().to_bits())),
            Some(_) => None,
        }
    }

    #[inline]
    fn is(self, value: &Option<Value>) -> bool {
        match (self, value) {
            (Self::Int(number), Some(Value::Int(now))) => number == *now,
            (Self::Double(bits), Some(Value::Double(now))) => bits == now.get().to_bits(),
            (Self::Missing, None) => true,
            _ => false,
        }
    }
}

/// The properties of one object. Keep the first slot beside the borrow flag.
#[derive(Clone, Default)]
#[repr(C)]
pub struct Properties {
    slots: PropertySlots,
    layout: Option<Rc<PropertyLayout>>,
}

impl Properties {
    /// Properties of a class with this layout, the slots given in layout
    /// order (`None` for a property without a value yet).
    pub fn with_layout(layout: Rc<PropertyLayout>, slots: Box<[Option<Value>]>) -> Self {
        debug_assert_eq!(layout.len(), slots.len());
        Self {
            slots: PropertySlots::from_boxed(slots),
            layout: Some(layout),
        }
    }

    /// A constructor supplied every slot. Move its arguments once.
    #[inline(always)]
    pub fn from_inline_slots(
        layout: Option<Rc<PropertyLayout>>,
        len: u8,
        values: [Option<Value>; 4],
    ) -> Self {
        Self {
            slots: PropertySlots::promoted(len, values),
            layout,
        }
    }

    /// Keep writable storage when the VM recycles a small object.
    #[inline]
    pub fn clear_values_keep_layout(&mut self) -> bool {
        drop(self.slots.take_others());
        match &mut self.slots {
            PropertySlots::Empty => {}
            PropertySlots::One(values) => clear_slots(values),
            PropertySlots::Pair(values) => clear_slots(values),
            PropertySlots::Heap(HeapSlots::Owned(values)) if values.len() <= 4 => {
                clear_slots(values)
            }
            _ => return false,
        }
        true
    }

    /// Copy the class template into a cleared shell of the same class.
    #[inline]
    pub fn copy_template_values(&mut self, template: &Properties) -> bool {
        drop(self.slots.take_others());
        let target: &mut [_] = match &mut self.slots {
            PropertySlots::Empty => return matches!(template.slots, PropertySlots::Empty),
            PropertySlots::One(values) => values,
            PropertySlots::Pair(values) => values,
            PropertySlots::Heap(HeapSlots::Owned(values)) if values.len() <= 4 => values,
            _ => return false,
        };
        let source = template.slots.stored();
        if target.len() != source.len() || !template.has_plain_slots() {
            return false;
        }
        target.clone_from_slice(source);
        true
    }

    /// Transfer all promoted arguments into a recycled object.
    #[inline(always)]
    pub fn set_inline_values(&mut self, len: u8, values: [Option<Value>; 4]) -> bool {
        // The class and shape are normally unchanged. Replace the values
        // directly, without dropping and reconstructing the storage enum.
        match (&mut self.slots, len) {
            (PropertySlots::Pair(target), 2) => {
                let [a, b, ..] = values;
                *target = [a, b];
            }
            (PropertySlots::One(target), 1) => {
                let [a, ..] = values;
                *target = [a];
            }
            _ => self.replace_promoted(len, values),
        }
        true
    }

    #[inline(never)]
    fn replace_promoted(&mut self, len: u8, values: [Option<Value>; 4]) {
        drop(self.slots.take_others());
        if let PropertySlots::Heap(HeapSlots::Owned(target)) = &mut self.slots
            && target.len() == usize::from(len)
            && target.len() <= values.len()
        {
            for (dst, src) in target.iter_mut().zip(values) {
                *dst = src;
            }
        } else {
            self.slots = PropertySlots::promoted(len, values);
        }
    }

    /// No properties yet, for an object of `class`: an empty slot for each
    /// declared property when the class keeps them in slots.
    pub fn for_class(class: &dyn crate::object::ClassHandle) -> Self {
        match class.property_layout() {
            Some(layout) => {
                let slots = PropertySlots::from_len(layout.len());
                Self {
                    slots,
                    layout: Some(layout),
                }
            }
            None => Self::default(),
        }
    }

    /// Properties of a class without a layout: all of them by key.
    pub fn from_array(others: PhpArray) -> Self {
        Self {
            slots: PropertySlots::Others(Shared::new(others)),
            layout: None,
        }
    }

    pub fn layout(&self) -> Option<&Rc<PropertyLayout>> {
        self.layout.as_ref()
    }

    #[inline]
    fn slot_of(&self, key: &ArrayKey) -> Option<usize> {
        self.layout.as_ref()?.slot(key)
    }

    fn others_or_new(&mut self) -> &mut PhpArray {
        if self.slots.others().is_none() {
            self.slots.set_others(Some(Shared::default()));
        }
        let others = self.slots.others_mut();
        Shared::make_mut(others.expect("the others were just made"))
    }

    // ----- By slot number -------------------------------------------------

    /// The value in slot `slot`, if it has one.
    #[inline(always)]
    pub fn slot(&self, slot: usize) -> Option<&Value> {
        if let Some(entry) = self.slots.deferred()
            && entry.index == slot
        {
            return entry.property.value().as_ref();
        }
        self.slots.stored().get(slot)?.as_ref()
    }

    /// What slot `slot` is built from, if still deferred.
    pub fn deferred(&self, slot: usize) -> Option<&dyn std::any::Any> {
        self.slots
            .deferred()
            .filter(|entry| entry.index == slot)
            .map(|entry| entry.property.as_any())
    }

    /// A declared slot that can be read directly, without materialization.
    #[inline(always)]
    pub fn slot_entry_fast(&self, slot: usize) -> Option<&Option<Value>> {
        match &self.slots {
            PropertySlots::Pair(values) => values.get(slot),
            PropertySlots::One(values) => values.get(slot),
            PropertySlots::Heap(HeapSlots::Owned(values)) => values.get(slot),
            PropertySlots::Heap(HeapSlots::Shared { slots, .. }) => slots.get(slot),
            PropertySlots::Empty | PropertySlots::Others(_) => None,
            _ => self.slot_entry_slow(slot),
        }
    }

    #[inline(never)]
    fn slot_entry_slow(&self, slot: usize) -> Option<&Option<Value>> {
        if self
            .slots
            .deferred()
            .is_some_and(|entry| entry.index == slot)
        {
            return None;
        }
        self.slots.stored().get(slot)
    }

    /// Mutable access to a declared slot that needs no materialization.
    #[inline(always)]
    pub fn slot_entry_mut_fast(&mut self, slot: usize) -> Option<&mut Option<Value>> {
        match self.slots.declared_mut() {
            PropertySlots::Pair(values) => values.get_mut(slot),
            PropertySlots::One(values) => values.get_mut(slot),
            PropertySlots::Heap(HeapSlots::Owned(values)) => values.get_mut(slot),
            PropertySlots::Heap(slots) => slots.entry_mut_unless_deferred(slot),
            _ => None,
        }
    }

    /// [`crate::Object::set_slots`].
    pub fn set_slots(&mut self, values: impl IntoIterator<Item = (u16, Option<Value>)>) {
        for (slot, value) in values {
            if let Some(entry) = self.slot_entry_mut_fast(slot.into()) {
                *entry = value;
            }
        }
    }

    #[inline(always)]
    pub fn slot_mut(&mut self, slot: usize) -> Option<&mut Value> {
        self.slots.as_mut_slice(Some(slot)).get_mut(slot)?.as_mut()
    }

    /// Puts `value` in slot `slot` and gives what it held; `None` (with
    /// nothing written) when there is no such slot.
    #[inline]
    pub fn set_slot(&mut self, slot: usize, value: Value) -> Option<Option<Value>> {
        let held = self.slots.as_mut_slice(Some(slot)).get_mut(slot)?;
        Some(held.replace(value))
    }

    /// Empties slot `slot` and gives what it held.
    #[inline]
    pub fn clear_slot(&mut self, slot: usize) -> Option<Value> {
        self.slots.as_mut_slice(Some(slot)).get_mut(slot)?.take()
    }

    /// Initialize an instance from a class template in one writable copy.
    /// The caller can set several slots and defer one without detaching the
    /// template or checking for a deferred property on every write.
    /// Returns `None` for layouts other than a plain, shared template or
    /// if the property to be deferred is missing.
    #[inline]
    pub fn clone_with_updates(
        &self,
        deferred: Option<(usize, Box<dyn DeferredProperty>)>,
        initialize: impl FnOnce(&mut [Option<Value>]),
    ) -> Option<Self> {
        let PropertySlots::Heap(HeapSlots::Shared { slots, .. }) = &self.slots else {
            return None;
        };
        let mut slots: Box<[_]> = Box::from(slots.as_ref());
        initialize(&mut slots);
        let storage = match deferred {
            Some((index, property)) => {
                slots.get(index)?.as_ref()?;
                HeapSlots::Deferred(Box::new(DeferredSlots {
                    slots,
                    deferred: Some(DeferredSlot { index, property }),
                }))
            }
            None => HeapSlots::Owned(slots),
        };
        Some(Self {
            slots: PropertySlots::Heap(storage),
            layout: self.layout.clone(),
        })
    }

    /// Defer a single initialized heap slot. The original slot stays present
    /// for property counts and declaration order until the trace is read.
    pub fn defer_slot(&mut self, slot: usize, property: Box<dyn DeferredProperty>) -> bool {
        let PropertySlots::Heap(slots) = self.slots.declared_mut() else {
            return false;
        };
        if matches!(slots, HeapSlots::Deferred(state) if state.deferred.is_some())
            || slots.as_slice().get(slot).is_none_or(Option::is_none)
        {
            return false;
        }
        let storage = match std::mem::replace(slots, HeapSlots::Owned(Box::default())) {
            HeapSlots::Owned(slots) => slots,
            HeapSlots::Deferred(state) => state.slots,
            HeapSlots::Shared { slots, .. } => Box::from(slots.as_ref()),
        };
        *slots = HeapSlots::Deferred(Box::new(DeferredSlots {
            slots: storage,
            deferred: Some(DeferredSlot {
                index: slot,
                property,
            }),
        }));
        true
    }

    /// The slot of `key`, using `hint` (a slot a site or a
    /// `ReflectionProperty` remembered) when the layout has `key` there.
    #[inline]
    pub fn slot_for(&self, key: &ArrayKey, hint: Option<usize>) -> Option<usize> {
        let layout = self.layout.as_ref()?;
        match hint {
            Some(slot) if layout.keys.get(slot) == Some(key) => Some(slot),
            _ => layout.slot(key),
        }
    }

    /// [`Properties::get`], with a remembered slot.
    #[inline]
    pub fn get_at(&self, key: &ArrayKey, hint: Option<usize>) -> Option<&Value> {
        match self.slot_for(key, hint) {
            Some(slot) => self.slot(slot),
            None => self.others()?.get(key),
        }
    }

    /// [`Properties::get_mut`], with a remembered slot.
    #[inline]
    pub fn get_mut_at(&mut self, key: &ArrayKey, hint: Option<usize>) -> Option<&mut Value> {
        match self.slot_for(key, hint) {
            Some(slot) => self.slot_mut(slot),
            None => self.others_mut()?.get_mut(key),
        }
    }

    /// [`Properties::insert`], with a remembered slot.
    #[inline]
    pub fn insert_at(&mut self, key: ArrayKey, hint: Option<usize>, value: Value) -> Option<Value> {
        match self.slot_for(&key, hint) {
            Some(slot) => self.set_slot(slot, value).flatten(),
            None => self.others_or_new().insert(key, value),
        }
    }

    // ----- By key, as `PhpArray` ------------------------------------------

    pub fn get(&self, key: &ArrayKey) -> Option<&Value> {
        self.get_at(key, None)
    }

    pub fn get_mut(&mut self, key: &ArrayKey) -> Option<&mut Value> {
        self.get_mut_at(key, None)
    }

    pub fn contains_key(&self, key: &ArrayKey) -> bool {
        self.get(key).is_some()
    }

    /// Sets a property, creating it if needed, and returns what it held.
    pub fn insert(&mut self, key: ArrayKey, value: Value) -> Option<Value> {
        self.insert_at(key, None, value)
    }

    /// Removes a property and returns what it held. A declared property's
    /// slot stays, empty, so that setting it again keeps its place.
    pub fn remove(&mut self, key: &ArrayKey) -> Option<Value> {
        match self.slot_of(key) {
            Some(slot) => self.clear_slot(slot),
            None => self.others_mut()?.remove(key),
        }
    }

    pub fn len(&self) -> usize {
        self.slots.stored().iter().flatten().count() + self.others().map_or(0, PhpArray::len)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The properties in PHP's order: the declared ones that have a value,
    /// then the others.
    pub fn iter(&self) -> impl Iterator<Item = (ArrayKey, &Value)> {
        let keys = self.layout.as_ref().map_or(&[][..], |layout| layout.keys());
        keys.iter()
            .zip(self.slots.entries())
            .filter_map(|(key, value)| Some((key.clone(), value.as_ref()?)))
            .chain(self.others().into_iter().flat_map(PhpArray::iter))
    }

    /// Whether a property holds a PHP reference.
    pub fn holds_reference(&self) -> bool {
        let others = self.others();
        self.slots.entries().flatten().any(Value::is_reference)
            || others.is_some_and(|others| others.values().any(Value::is_reference))
    }

    /// The values in PHP's order.
    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.slots
            .entries()
            .flatten()
            .chain(self.others().into_iter().flat_map(PhpArray::values))
    }

    /// The memory the properties hold beyond the object itself.
    pub fn heap_bytes(&self) -> usize {
        self.slots.heap_bytes()
            + self.others_rc().map_or(0, |others| {
                if Shared::strong_count(others) == 1 {
                    std::mem::size_of::<PhpArray>() + others.heap_bytes()
                } else {
                    0
                }
            })
    }

    /// Every value, writable, in PHP's order.
    pub fn for_each_mut(&mut self, mut visit: impl FnMut(&ArrayKey, &mut Value)) {
        if let Some(layout) = &self.layout {
            for (key, value) in layout
                .keys()
                .iter()
                .zip(self.slots.as_mut_slice(None).iter_mut())
            {
                if let Some(value) = value {
                    visit(key, value);
                }
            }
        }
        if let Some(others) = self.others_mut() {
            for (key, value) in others.iter_mut() {
                visit(&key, value);
            }
        }
    }

    /// The properties as one array in PHP's order: `get_object_vars`,
    /// `var_dump`.
    pub fn to_array(&self) -> PhpArray {
        self.array_of(false)
    }

    /// The properties as `(array) $object` makes them: in PHP's order, with
    /// the name of an undeclared property that reads as an integer (`5`,
    /// from `(object) [5 => 'five']` or `$object->{'5'}`) as an integer key.
    pub fn to_cast_array(&self) -> PhpArray {
        self.array_of(true)
    }

    fn array_of(&self, integer_names: bool) -> PhpArray {
        if self.layout.is_none() {
            let others = self.others().cloned().unwrap_or_default();
            return if integer_names {
                Self::with_integer_names(others)
            } else {
                others
            };
        }
        // A declared key and an undeclared one never coincide, so the keys
        // are distinct and the array is built in one go, at its size.
        let capacity = self.slots.stored().len() + self.others().map_or(0, PhpArray::len);
        let array = PhpArray::build_distinct(capacity, |entries| {
            if let Some(layout) = &self.layout {
                for (key, slot) in layout.keys().iter().zip(self.slots.entries()) {
                    if let Some(value) = slot {
                        entries.push(key.clone(), copy_element(value));
                    }
                }
            }
            if let Some(others) = self.others() {
                for (key, value) in others.iter() {
                    entries.push(key, copy_element(value));
                }
            }
        });
        match self.others() {
            Some(_) if integer_names => Self::with_integer_names(array),
            _ => array,
        }
    }

    /// `array` with each string key that reads as an integer made one. Two
    /// keys cannot meet: `"5"` and `5` are not both properties, and `"05"`
    /// stays a string.
    fn with_integer_names(array: PhpArray) -> PhpArray {
        let numeric = array.keys().any(|key| match &key {
            crate::array::ArrayKey::String(name) => !matches!(
                crate::array::ArrayKey::from_string(name.clone()),
                crate::array::ArrayKey::String(_)
            ),
            crate::array::ArrayKey::Interned(name) => name.numeric_key().is_some(),
            crate::array::ArrayKey::Int(_) => false,
        });
        if !numeric {
            return array;
        }
        let entries = array.iter().map(|(key, value)| {
            let key = match key {
                crate::array::ArrayKey::String(name) => crate::array::ArrayKey::from_string(name),
                crate::array::ArrayKey::Interned(name) => match name.numeric_key() {
                    Some(integer) => crate::array::ArrayKey::Int(integer),
                    None => crate::array::ArrayKey::Interned(name),
                },
                key => key,
            };
            Ok::<_, std::convert::Infallible>((key, value.clone()))
        });
        match PhpArray::try_from_distinct_with_capacity(entries, array.len()) {
            Ok(array) => array,
            Err(never) => match never {},
        }
    }

    /// The properties that are not declared, in insertion order, if any.
    pub fn others(&self) -> Option<&PhpArray> {
        self.slots.others().map(|others| &**others)
    }

    /// The same, writable.
    pub fn others_mut(&mut self) -> Option<&mut PhpArray> {
        self.slots.others_mut().map(Shared::make_mut)
    }

    /// The undeclared property `key`, a string, and its position among the
    /// undeclared ones. `near`, where it was in another object, is looked at
    /// first.
    #[inline(always)]
    pub fn other_near(&self, key: &ArrayKey, near: usize) -> Option<(usize, &Value)> {
        self.others()?.get_near(key, near)
    }

    /// [`Properties::other_near`], to write the value.
    #[inline(always)]
    pub fn other_near_mut(&mut self, key: &ArrayKey, near: usize) -> Option<(usize, &mut Value)> {
        Shared::make_mut(self.slots.others_mut()?).get_near_mut(key, near)
    }

    /// The table of the properties that are not declared.
    pub(crate) fn others_rc(&self) -> Option<&Shared<PhpArray>> {
        self.slots.others()
    }

    /// The declared properties that have a value, with their slots.
    pub(crate) fn slot_values(&self) -> impl Iterator<Item = (usize, &Value)> {
        self.slots
            .stored()
            .iter()
            .enumerate()
            .filter_map(|(slot, value)| Some((slot, value.as_ref()?)))
    }

    /// Whether every value is there to be read, with none deferred.
    pub(crate) fn has_plain_slots(&self) -> bool {
        !matches!(
            self.slots.declared(),
            PropertySlots::Heap(HeapSlots::Deferred(_))
        )
    }

    /// The declared slots that a fast numeric setter can change.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = Number> {
        let slots = self.slots.stored().iter().enumerate();
        slots.filter_map(|(slot, value)| {
            Some(Number {
                slot: slot as u32,
                value: NumberValue::of(value)?,
            })
        })
    }

    /// Everything the object holds, which is left without any property.
    pub(crate) fn take_all(&mut self) -> Self {
        std::mem::take(self)
    }

    /// Whether the slots of [`Properties::numbers`] still hold what they
    /// held. The fast numeric setters can only initialize a missing slot or
    /// replace a number of the same kind. A write to a shared slab detaches
    /// it, and a fork never has a slab of another kind. Structural changes
    /// and general writes invalidate `Object::intact`.
    #[inline]
    pub(crate) fn has_numbers(&self, numbers: &[Number]) -> bool {
        match self.slots.declared() {
            PropertySlots::Heap(copy) => matches!(copy, HeapSlots::Shared { .. }),
            slots => numbers.iter().all(|number| {
                slots
                    .stored()
                    .get(number.slot as usize)
                    .is_some_and(|value| number.value.is(value))
            }),
        }
    }

    /// One-pass fork copy, sharing leaf slabs until the first write.
    pub(crate) fn fork_with(&self, fork: &mut crate::Fork<'_>) -> Self {
        let mut slots = match self.slots.declared() {
            PropertySlots::One(values) => fork_inline(values, fork, PropertySlots::One),
            PropertySlots::Pair(values) => fork_inline(values, fork, PropertySlots::Pair),
            PropertySlots::Heap(HeapSlots::Shared { slots, leaf: true }) => {
                PropertySlots::Heap(HeapSlots::Shared {
                    slots: slots.clone(),
                    leaf: true,
                })
            }
            PropertySlots::Heap(_) => {
                let mut is_leaf = true;
                let mut out = Vec::with_capacity(self.slots.stored().len());
                for slot in self.slots.entries() {
                    let mapped = match slot {
                        None => None,
                        Some(Value::Array(array)) => {
                            let copied = fork.array(array);
                            if !Shared::ptr_eq(&copied, array) {
                                is_leaf = false;
                            }
                            Some(Value::Array(copied))
                        }
                        Some(
                            value @ (Value::Object(_) | Value::Reference(_) | Value::Resource(_)),
                        ) => {
                            is_leaf = false;
                            Some(fork.value(value))
                        }
                        Some(scalar_or_str) => Some(scalar_or_str.clone()),
                    };
                    out.push(mapped);
                }
                PropertySlots::Heap(HeapSlots::Shared {
                    slots: Rc::from(out),
                    leaf: is_leaf,
                })
            }
            _ => PropertySlots::Empty,
        };
        if let Some(others) = self.others_rc() {
            slots.set_others(Some(fork.array(others)));
        }
        Self {
            slots,
            layout: self.layout.clone(),
        }
    }

    /// Replaces every property with those of `array`, by key: declared
    /// keys go to their slots, the rest to the other properties.
    ///
    /// A table whose order the slots cannot keep (`ArrayObject::ksort` on
    /// an object reorders its properties, declared ones included) leaves
    /// the layout: every property is then kept by key, in the given order,
    /// and slot access finds nothing, so sites and `ReflectionProperty`
    /// take the general path for this object.
    pub fn replace_all(&mut self, array: PhpArray) {
        let Some(layout) = self.layout.clone() else {
            let others = (!array.is_empty()).then(|| Shared::new(array));
            self.slots.set_others(others);
            return;
        };
        if !in_layout_order(&layout, &array) {
            self.layout = None;
            self.slots = match array.is_empty() {
                true => PropertySlots::Empty,
                false => PropertySlots::Others(Shared::new(array)),
            };
            return;
        }
        self.slots
            .as_mut_slice(None)
            .iter_mut()
            .for_each(|slot| *slot = None);
        drop(self.slots.take_others());
        for (key, value) in array.iter() {
            match layout
                .slot(&key)
                .and_then(|slot| self.slots.as_mut_slice(None).get_mut(slot))
            {
                Some(slot) => *slot = Some(value.clone()),
                None => {
                    self.others_or_new().insert(key, value.clone());
                }
            }
        }
    }

    /// Whether dropping these properties frees no array, object or reference
    /// that could hold more of them.
    #[inline]
    pub(crate) fn holds_no_owners(&self) -> bool {
        self.others_rc().is_none()
            && self
                .made_slots()
                .is_some_and(|slots| !slots.iter().any(may_recurse_on_drop))
    }

    /// Whether every value is a scalar or a string. It does not look through
    /// many properties that the class does not declare.
    #[inline]
    pub(crate) fn holds_only_scalars(&self) -> bool {
        const MANY: usize = 32;
        self.made_slots()
            .is_some_and(|slots| slots.iter().flatten().all(is_inert))
            && self
                .others()
                .is_none_or(|others| others.len() <= MANY && others.values().all(is_inert))
    }

    /// The declared slots, unless one still has to be made.
    #[inline]
    fn made_slots(&self) -> Option<&[Option<Value>]> {
        match self.slots.declared() {
            PropertySlots::Heap(HeapSlots::Deferred(_)) => None,
            declared => Some(declared.stored()),
        }
    }

    /// Moves every value out, for a release that must not recurse. They go
    /// in last first, so that `pop` frees them in PHP's order: the
    /// properties the class does not declare first, then the declared
    /// ones first to last (PHP frees an object's property table before its
    /// declared slots). As in `PhpArray::take_values`, only the values that
    /// can own others or run code go to `work`; scalars and strings are
    /// freed here.
    pub(crate) fn take_values(mut self, work: &mut Vec<Value>) {
        let others = self.slots.take_others();
        match std::mem::take(&mut self.slots) {
            PropertySlots::Empty | PropertySlots::Both(_) | PropertySlots::Others(_) => {}
            PropertySlots::One(slots) => push_owners(work, slots.into_iter().flatten()),
            PropertySlots::Pair(slots) => push_owners(work, slots.into_iter().rev().flatten()),
            PropertySlots::Heap(HeapSlots::Owned(slots)) => {
                push_owners(work, slots.into_vec().into_iter().rev().flatten());
            }
            PropertySlots::Heap(HeapSlots::Deferred(state)) => {
                let DeferredSlots {
                    mut slots,
                    deferred,
                } = *state;
                if let Some(deferred) = deferred {
                    take_deferred_slots(&mut slots, deferred, work);
                } else {
                    push_owners(work, slots.into_iter().rev().flatten());
                }
            }
            PropertySlots::Heap(HeapSlots::Shared { mut slots, .. }) => {
                if let Some(slice) = Rc::get_mut(&mut slots) {
                    push_owners(work, slice.iter_mut().rev().filter_map(Option::take));
                }
            }
        }
        if let Some(others) = others
            && let Ok(mut others) = Shared::try_unwrap(others)
        {
            others.take_values(work);
        }
    }
}

fn may_recurse_on_drop(slot: &Option<Value>) -> bool {
    matches!(
        slot,
        Some(Value::Array(_) | Value::Object(_) | Value::Reference(_))
    )
}

/// Whether `array` lists the declared keys of `layout` in layout order and
/// every other key after them: the only order the slots can keep.
fn in_layout_order(layout: &PropertyLayout, array: &PhpArray) -> bool {
    let mut last = None;
    let mut others = false;
    for (key, _) in array.iter() {
        match layout.slot(&key) {
            Some(slot) if !others && last.is_none_or(|last| slot > last) => last = Some(slot),
            Some(_) => return false,
            None => others = true,
        }
    }
    true
}

/// A property's value as a copy of the properties holds it: a PHP
/// reference that only the property holds is copied as its value, as an
/// array's copy does (`PhpArray`'s `Clone`).
fn copy_element(value: &Value) -> Value {
    if let Value::Reference(reference) = value
        && Shared::strong_count(reference) == 1
        && let Ok(inner) = reference.try_borrow()
    {
        return inner.clone();
    }
    value.clone()
}

fn fork_inline<const N: usize>(
    values: &[Option<Value>; N],
    fork: &mut crate::Fork<'_>,
    inline: impl FnOnce([Option<Value>; N]) -> PropertySlots,
) -> PropertySlots {
    let mut counted = false;
    let mut leaf = true;
    let out = values.each_ref().map(|slot| {
        slot.as_ref().map(|value| {
            counted |= matches!(value, Value::Array(_) | Value::String(_));
            let mapped = fork.value(value);
            leaf &= fork.is_trivially_shared(value);
            mapped
        })
    });
    if leaf && counted {
        PropertySlots::Heap(HeapSlots::Shared {
            slots: Rc::from_iter(out),
            leaf: true,
        })
    } else {
        inline(out)
    }
}

/// Empties slots that have storage of their own.
#[inline(always)]
fn clear_slots(slots: &mut [Option<Value>]) {
    if slots.iter().any(may_recurse_on_drop) {
        drop_recursive(slots);
    } else {
        slots.fill_with(|| None);
    }
}

#[cold]
#[inline(never)]
fn drop_recursive(slice: &mut [Option<Value>]) {
    PhpArray::release_entries(slice.iter_mut().map(Option::take));
}

#[cold]
#[inline(never)]
fn drop_deferred_slots(slots: &mut [Option<Value>], deferred: DeferredSlot) {
    let mut work = Vec::new();
    take_deferred_slots(slots, deferred, &mut work);
    PhpArray::drop_values(work);
}

impl Drop for Properties {
    /// Releases the slots as an array releases its values: a nested array,
    /// object or reference goes through a work list instead of recursion,
    /// so that a list of 300,000 linked objects is freed without
    /// overflowing the stack. The other properties are a `PhpArray`, which
    /// does the same itself; they go first, as PHP frees an object's
    /// property table before its declared slots.
    #[inline]
    fn drop(&mut self) {
        drop(self.slots.take_others());
        match &mut self.slots {
            PropertySlots::Empty | PropertySlots::Both(_) | PropertySlots::Others(_) => {}
            PropertySlots::One(slots) => {
                if slots.iter().any(may_recurse_on_drop) {
                    drop_recursive(slots);
                }
            }
            PropertySlots::Pair(slots) => {
                if slots.iter().any(may_recurse_on_drop) {
                    drop_recursive(slots);
                }
            }
            PropertySlots::Heap(HeapSlots::Owned(slots)) => {
                if slots.iter().any(may_recurse_on_drop) {
                    drop_recursive(slots);
                }
            }
            PropertySlots::Heap(HeapSlots::Deferred(state)) => {
                let DeferredSlots { slots, deferred } = &mut **state;
                if let Some(deferred) = deferred.take() {
                    drop_deferred_slots(slots, deferred);
                } else if slots.iter().any(may_recurse_on_drop) {
                    drop_recursive(slots);
                }
            }
            PropertySlots::Heap(HeapSlots::Shared { slots, .. }) => {
                if let Some(slice) = Rc::get_mut(slots)
                    && slice.iter().any(may_recurse_on_drop)
                {
                    drop_recursive(slice);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deferred_slots_survive_dynamic_properties_and_materialize_on_write() {
        struct Deferred(Option<Value>);
        impl DeferredProperty for Deferred {
            fn value(&self) -> &Option<Value> {
                &self.0
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn release(self: Box<Self>, work: &mut Vec<Value>) {
                work.extend(self.0);
            }
        }

        for count in [3, 7, 20] {
            let layout = Rc::new(PropertyLayout::new(
                (0..count).map(|i| ArrayKey::str(format!("p{i}"))),
            ));
            let template = Properties::with_layout(
                layout,
                vec![Some(Value::Int(1)); count].into_boxed_slice(),
            );
            let last = count - 1;
            let make = || Box::new(Deferred(Some(Value::Int(2)))) as Box<dyn DeferredProperty>;
            let updated = template
                .clone_with_updates(Some((last, make())), |slots| {
                    slots[0] = Some(Value::Int(3));
                })
                .unwrap();
            assert_eq!(updated.slot(0), Some(&Value::Int(3)));
            assert_eq!(template.slot(0), Some(&Value::Int(1)));
            assert_eq!(updated.slot(last), Some(&Value::Int(2)));
            assert!(updated.slot_entry_fast(last).is_none());
            assert!(
                template
                    .clone_with_updates(Some((count, make())), |_| {})
                    .is_none()
            );
            let mut props = template.clone();
            assert!(props.defer_slot(last, Box::new(Deferred(Some(Value::Int(2))))));
            props.insert(ArrayKey::str("extra"), Value::Int(3));
            assert!(props.slot_entry_fast(last).is_none());
            assert!(props.slot_entry_mut_fast(last).is_none());
            assert_eq!(props.slot(last), Some(&Value::Int(2)));
            assert_eq!(
                props.clone().slot_entry_fast(last),
                Some(&Some(Value::Int(2)))
            );
            assert_eq!(
                props.set_slot(last, Value::Int(4)),
                Some(Some(Value::Int(2)))
            );
            assert_eq!(props.slot_entry_fast(last), Some(&Some(Value::Int(4))));
            assert_eq!(template.slot(last), Some(&Value::Int(1)));
        }
    }

    #[test]
    fn promoted_slots_keep_their_length_and_storage_through_recycling() {
        for len in 0..=4 {
            let make = |base: i64| {
                std::array::from_fn(|i| (i < len).then_some(Value::Int(base + i as i64)))
            };
            let template = Properties::from_inline_slots(None, len as u8, make(10));
            let mut props = template.clone();
            assert!(props.slot_entry_fast(len).is_none());
            assert!(props.slot_entry_mut_fast(len).is_none());
            let key = ArrayKey::str("extra");
            props.insert(key.clone(), Value::Int(100));
            let mut copy = props.clone();
            copy.insert(key.clone(), Value::Int(200));
            assert_eq!(props.get(&key), Some(&Value::Int(100)));
            assert_eq!(copy.get(&key), Some(&Value::Int(200)));
            for i in 0..len {
                assert_eq!(
                    props.slot_entry_fast(i),
                    Some(&Some(Value::Int(10 + i as i64)))
                );
                *props.slot_entry_mut_fast(i).unwrap() = None;
                assert_eq!(copy.slot(i), Some(&Value::Int(10 + i as i64)));
            }

            assert!(props.clear_values_keep_layout());
            assert!(props.others().is_none());
            let storage = props.slots.stored().as_ptr();
            assert!(props.copy_template_values(&template));
            assert_eq!(props.slots.stored(), template.slots.stored());
            assert!(props.clear_values_keep_layout());
            assert!(props.set_inline_values(len as u8, make(20)));
            assert_eq!(props.slots.stored().as_ptr(), storage);
            assert_eq!(props.slots.stored(), &make(20)[..len]);
        }
    }

    #[test]
    fn mixed_properties_detach_only_on_the_first_write_to_each_table() {
        for count in 1..=5 {
            let keys = (0..count).map(|i| ArrayKey::str(format!("p{i}")));
            let layout = Rc::new(PropertyLayout::new(keys));
            let mut props = Properties::with_layout(
                layout,
                vec![Some(Value::Int(7)); count].into_boxed_slice(),
            );
            let extra = ArrayKey::str("extra");
            props.insert(extra.clone(), Value::Int(8));
            let mut copy = props.clone();
            let last = count - 1;
            *copy.slot_entry_mut_fast(last).unwrap() = Some(Value::Int(9));
            assert_eq!(props.slot(last), Some(&Value::Int(7)));
            assert_eq!(copy.slot(last), Some(&Value::Int(9)));
            assert!(std::ptr::eq(
                props.others().unwrap(),
                copy.others().unwrap()
            ));
            copy.remove(&extra);
            assert_eq!(props.get(&extra), Some(&Value::Int(8)));
            assert_eq!(copy.get(&extra), None);
        }
    }

    /// A table of properties the class does not declare: `(array) $object`
    /// reads the names of integers as integers, `get_object_vars` and
    /// `var_dump` as they are.
    #[test]
    fn a_cast_makes_integer_keys_of_names_that_read_as_integers() {
        let mut others = PhpArray::new();
        others.insert(ArrayKey::str("a"), Value::Int(1));
        others.insert(ArrayKey::str("5"), Value::Int(2));
        others.insert(ArrayKey::str("05"), Value::Int(3));
        let properties = Properties::from_array(others);
        assert_eq!(
            properties.to_array().keys().collect::<Vec<_>>(),
            vec![ArrayKey::str("a"), ArrayKey::str("5"), ArrayKey::str("05")]
        );
        assert_eq!(
            properties.to_cast_array().keys().collect::<Vec<_>>(),
            vec![ArrayKey::str("a"), ArrayKey::Int(5), ArrayKey::str("05")]
        );
    }

    /// Declared properties come first, in layout order, those without a
    /// value left out, then the undeclared ones; a lone reference is copied.
    #[test]
    fn a_cast_lists_declared_properties_then_the_others() {
        let layout = Rc::new(PropertyLayout::new([
            ArrayKey::str("\0*\0hidden"),
            ArrayKey::str("unset"),
            ArrayKey::str("shown"),
        ]));
        let mut properties = Properties::with_layout(
            layout,
            vec![
                Some(Value::Int(1)),
                None,
                Some(Value::Reference(Shared::new(std::cell::RefCell::new(
                    Value::Int(2),
                )))),
            ]
            .into_boxed_slice(),
        );
        properties.insert(ArrayKey::str("dynamic"), Value::Int(3));
        let array = properties.to_cast_array();
        assert_eq!(
            array.keys().collect::<Vec<_>>(),
            vec![
                ArrayKey::str("\0*\0hidden"),
                ArrayKey::str("shown"),
                ArrayKey::str("dynamic")
            ]
        );
        assert!(matches!(
            array.get(&ArrayKey::str("shown")),
            Some(Value::Int(2))
        ));
    }

    #[test]
    fn leaf_heap_properties_share_storage_across_forks_and_detach_on_write() {
        let layout = Rc::new(PropertyLayout::new([
            ArrayKey::str("a"),
            ArrayKey::str("b"),
            ArrayKey::str("c"),
            ArrayKey::str("d"),
            ArrayKey::str("e"),
        ]));
        let mut original = Properties::with_layout(
            layout,
            vec![
                Some(Value::Int(1)),
                Some(Value::Int(2)),
                Some(Value::Int(3)),
                Some(Value::Int(4)),
                Some(Value::Int(5)),
            ]
            .into_boxed_slice(),
        );
        original.insert(ArrayKey::str("dyn"), Value::Int(9));

        struct EmptyNatives;
        impl crate::NativeFork for EmptyNatives {
            fn fork_native(
                &self,
                _object: &crate::Object,
                _state: &dyn std::any::Any,
                _fork: &mut crate::Fork<'_>,
            ) -> Result<Box<dyn std::any::Any>, String> {
                Err("unexpected".into())
            }
            fn fork_resource(
                &self,
                _resource: &crate::Resource,
                _fork: &mut crate::Fork<'_>,
            ) -> Result<crate::Resource, String> {
                Err("unexpected".into())
            }
        }

        let ids = Rc::new(crate::ObjectIds::default());
        let mut snap_fork = crate::Fork::new(&ids, &EmptyNatives);
        let snapshot = original.fork_with(&mut snap_fork);

        // Request forks share the snapshot's leaf heap slot slice and leaf others map in O(1).
        let mut req1_fork = crate::Fork::new(&ids, &EmptyNatives);
        let mut req1 = snapshot.fork_with(&mut req1_fork);
        let mut req2_fork = crate::Fork::new(&ids, &EmptyNatives);
        let req2 = snapshot.fork_with(&mut req2_fork);

        assert!(std::ptr::eq(
            snapshot.slots.stored().as_ptr(),
            req1.slots.stored().as_ptr()
        ));
        assert!(std::ptr::eq(
            snapshot.slots.stored().as_ptr(),
            req2.slots.stored().as_ptr()
        ));
        assert!(std::ptr::eq(
            snapshot.others().unwrap(),
            req1.others().unwrap()
        ));

        // Mutating req1 detaches COW without affecting snapshot or req2.
        req1.set_slot(4, Value::Int(99));
        req1.insert(ArrayKey::str("dyn"), Value::Int(77));
        assert_eq!(req1.slot(4), Some(&Value::Int(99)));
        assert_eq!(snapshot.slot(4), Some(&Value::Int(5)));
        assert_eq!(req2.slot(4), Some(&Value::Int(5)));
        assert_eq!(req1.get(&ArrayKey::str("dyn")), Some(&Value::Int(77)));
        assert_eq!(req2.get(&ArrayKey::str("dyn")), Some(&Value::Int(9)));
    }
}
