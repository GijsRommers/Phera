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

/// Up to four declared properties live inline inside `Properties` so small
/// objects (DTOs, counters, enums, iterators, proxies) need no second heap
/// allocation for their slot slice.
const INLINE_SLOTS: usize = 4;

/// A declared property whose representation is built on its first PHP-visible read.
pub trait DeferredProperty {
    fn value(&self) -> &Option<Value>;

    /// For its owner, which can do without the value (see
    /// [`Properties::deferred`]).
    fn as_any(&self) -> &dyn std::any::Any;

    /// Adds owned PHP values to the iterative drop stack in reverse destruction order.
    fn release(self: Box<Self>, work: &mut Vec<Value>);
}

#[derive(Default)]
enum PropertySlots {
    #[default]
    Empty,
    Inline {
        len: u8,
        values: [Option<Value>; INLINE_SLOTS],
    },
    Heap(HeapSlots),
}

enum HeapSlots {
    /// A writable slab, allocated directly on the first write to a template.
    Owned(Box<[Option<Value>]>),
    /// Default slabs and snapshot forks share slots until a write needs its own.
    Shared {
        slots: Rc<[Option<Value>]>,
        /// All values can be shared across snapshot forks.
        leaf: bool,
    },
    Deferred {
        slots: Box<[Option<Value>]>,
        deferred: Option<DeferredSlot>,
    },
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
            Self::Deferred { slots, deferred } => {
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
            Self::Owned(slots) | Self::Deferred { slots, .. } => slots,
            Self::Shared { slots, .. } => slots,
        }
    }

    #[inline]
    fn as_mut_slice(&mut self, slot: Option<usize>) -> &mut [Option<Value>] {
        match self {
            Self::Owned(slots) => slots,
            shared @ Self::Shared { .. } => shared.detach(),
            Self::Deferred { slots, deferred } => {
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
        if let Self::Deferred {
            deferred: Some(entry),
            ..
        } = self
            && entry.index == slot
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
            Self::Shared { .. } | Self::Deferred { .. } => {
                unreachable!("shared property slots detach to owned storage")
            }
        }
    }
}

impl Clone for PropertySlots {
    #[inline]
    fn clone(&self) -> Self {
        match self {
            Self::Empty => Self::Empty,
            Self::Inline { len, values } => {
                let mut out = [const { None }; INLINE_SLOTS];
                let count = usize::from(*len).min(INLINE_SLOTS);
                for i in 0..count {
                    out[i] = match &values[i] {
                        None => None,
                        Some(Value::Int(n)) => Some(Value::Int(*n)),
                        Some(Value::Double(f)) => Some(Value::Float(f.get())),
                        Some(Value::Boolean(b)) => Some(Value::Bool(b.get())),
                        Some(Value::Null) => Some(Value::Null),
                        Some(other) => Some(other.clone()),
                    };
                }
                Self::Inline {
                    len: *len,
                    values: out,
                }
            }
            Self::Heap(slots) => Self::Heap(slots.clone()),
        }
    }
}

const _: () = assert!(std::mem::size_of::<PropertySlots>() <= 72);

impl PropertySlots {
    #[inline]
    fn from_len(len: usize) -> Self {
        if len == 0 {
            Self::Empty
        } else if len <= INLINE_SLOTS {
            Self::Inline {
                len: len as u8,
                values: [const { None }; INLINE_SLOTS],
            }
        } else {
            Self::Heap(HeapSlots::Owned(vec![None; len].into_boxed_slice()))
        }
    }

    fn from_boxed(slots: Box<[Option<Value>]>) -> Self {
        if slots.is_empty() {
            Self::Empty
        } else if slots.len() <= INLINE_SLOTS {
            let len = slots.len() as u8;
            let mut values = [const { None }; INLINE_SLOTS];
            for (dst, src) in values.iter_mut().zip(slots.into_vec()) {
                *dst = src;
            }
            Self::Inline { len, values }
        } else {
            Self::Heap(HeapSlots::Shared {
                slots: Rc::from(slots),
                leaf: false,
            })
        }
    }

    #[inline]
    fn stored(&self) -> &[Option<Value>] {
        match self {
            Self::Empty => &[],
            Self::Inline { len, values } => &values[..usize::from(*len)],
            Self::Heap(slots) => slots.as_slice(),
        }
    }

    fn entries(&self) -> impl Iterator<Item = &Option<Value>> {
        let (first, deferred, rest) = match self {
            Self::Heap(HeapSlots::Deferred {
                slots,
                deferred: Some(DeferredSlot { index, property }),
            }) => (
                &slots[..*index],
                Some(property.value()),
                &slots[*index + 1..],
            ),
            _ => (self.stored(), None, &[][..]),
        };
        first.iter().chain(deferred).chain(rest)
    }

    #[inline(always)]
    fn as_mut_slice(&mut self, slot: Option<usize>) -> &mut [Option<Value>] {
        match self {
            Self::Empty => &mut [],
            Self::Inline { len, values } => &mut values[..usize::from(*len)],
            Self::Heap(slots) => slots.as_mut_slice(slot),
        }
    }

    #[inline]
    fn heap_bytes(&self) -> usize {
        match self {
            Self::Empty | Self::Inline { .. } => 0,
            Self::Heap(HeapSlots::Owned(slots) | HeapSlots::Deferred { slots, .. }) => {
                std::mem::size_of_val(slots.as_ref())
            }
            Self::Heap(HeapSlots::Shared { slots, .. }) if Rc::strong_count(slots) == 1 => {
                std::mem::size_of_val(slots.as_ref())
            }
            Self::Heap(HeapSlots::Shared { .. }) => 0,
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
    push_owners(work, tail[1..].iter_mut().rev().filter_map(Option::take));
    property.release(work);
    push_owners(work, before.iter_mut().rev().filter_map(Option::take));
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

/// The properties of one object.
#[derive(Clone, Default)]
pub struct Properties {
    /// The class's layout; `None` for a class without declared properties.
    layout: Option<Rc<PropertyLayout>>,
    /// One per key of the layout (inline for up to four declared properties).
    slots: PropertySlots,
    /// Properties the class does not declare, in insertion order; shared
    /// copy-on-write across clones and leaf snapshot forks.
    others: Option<Shared<PhpArray>>,
}

impl Properties {
    /// Properties of a class with this layout, the slots given in layout
    /// order (`None` for a property without a value yet).
    pub fn with_layout(layout: Rc<PropertyLayout>, slots: Box<[Option<Value>]>) -> Self {
        debug_assert_eq!(layout.len(), slots.len());
        Self {
            layout: Some(layout),
            slots: PropertySlots::from_boxed(slots),
            others: None,
        }
    }

    /// Construct inline declared properties directly (zero template clone) for
    /// small classes whose constructor initializes every slot.
    #[inline(always)]
    pub fn from_inline_slots(
        layout: Option<Rc<PropertyLayout>>,
        len: u8,
        values: [Option<Value>; 4],
    ) -> Self {
        Self {
            layout,
            slots: PropertySlots::Inline { len, values },
            others: None,
        }
    }

    /// Clear all stored property values (dropping any held values immediately
    /// and iteratively if recursive) while keeping the class `layout` and
    /// inline slot shape intact for same-class shell reuse.
    #[inline]
    pub fn clear_values_keep_layout(&mut self) -> bool {
        self.others = None;
        match &mut self.slots {
            PropertySlots::Empty => true,
            PropertySlots::Inline { len, values } => {
                let count = usize::from(*len).min(INLINE_SLOTS);
                if values[..count].iter().any(may_recurse_on_drop) {
                    drop_inline_recursive(values, count);
                } else {
                    for slot in &mut values[..count] {
                        *slot = None;
                    }
                }
                true
            }
            PropertySlots::Heap(_) => false,
        }
    }

    /// Populate an already-cleared same-class `Properties` from its class
    /// template without cloning `layout`.
    #[inline]
    pub fn copy_template_values(&mut self, template: &Properties) -> bool {
        self.others = None;
        match (&mut self.slots, &template.slots) {
            (PropertySlots::Empty, PropertySlots::Empty) => true,
            (
                PropertySlots::Inline {
                    len: dst_len,
                    values: dst,
                },
                PropertySlots::Inline {
                    len: src_len,
                    values: src,
                },
            ) if *dst_len == *src_len => {
                let count = usize::from(*src_len).min(INLINE_SLOTS);
                for i in 0..count {
                    dst[i] = match &src[i] {
                        None => None,
                        Some(Value::Int(n)) => Some(Value::Int(*n)),
                        Some(Value::Double(f)) => Some(Value::Float(f.get())),
                        Some(Value::Boolean(b)) => Some(Value::Bool(b.get())),
                        Some(Value::Null) => Some(Value::Null),
                        Some(other) => Some(other.clone()),
                    };
                }
                true
            }
            _ => false,
        }
    }

    /// Overwrite every inline slot of a cleared same-class `Properties`.
    #[inline(always)]
    pub fn set_inline_values(&mut self, len: u8, values: [Option<Value>; 4]) -> bool {
        self.others = None;
        self.slots = PropertySlots::Inline { len, values };
        true
    }

    /// No properties yet, for an object of `class`: an empty slot for each
    /// declared property when the class keeps them in slots.
    pub fn for_class(class: &dyn crate::object::ClassHandle) -> Self {
        match class.property_layout() {
            Some(layout) => {
                let slots = PropertySlots::from_len(layout.len());
                Self {
                    layout: Some(layout),
                    slots,
                    others: None,
                }
            }
            None => Self::default(),
        }
    }

    /// Properties of a class without a layout: all of them by key.
    pub fn from_array(others: PhpArray) -> Self {
        Self {
            layout: None,
            slots: PropertySlots::Empty,
            others: Some(Shared::new(others)),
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
        Shared::make_mut(self.others.get_or_insert_with(Shared::default))
    }

    // ----- By slot number -------------------------------------------------

    /// The value in slot `slot`, if it has one.
    #[inline(always)]
    pub fn slot(&self, slot: usize) -> Option<&Value> {
        if let PropertySlots::Heap(HeapSlots::Deferred {
            deferred: Some(entry),
            ..
        }) = &self.slots
            && entry.index == slot
        {
            return entry.property.value().as_ref();
        }
        self.slots.stored().get(slot)?.as_ref()
    }

    /// What slot `slot` is built from, if it was deferred
    /// ([`Properties::defer_slot`]) and not written since.
    pub fn deferred(&self, slot: usize) -> Option<&dyn std::any::Any> {
        match &self.slots {
            PropertySlots::Heap(HeapSlots::Deferred {
                deferred: Some(entry),
                ..
            }) if entry.index == slot => Some(entry.property.as_any()),
            _ => None,
        }
    }

    /// A declared slot that can be read directly. A deferred slot must be
    /// read through `slot`, outside interpreter fast paths.
    #[inline(always)]
    pub fn slot_entry_fast(&self, slot: usize) -> Option<&Option<Value>> {
        match &self.slots {
            PropertySlots::Inline { len, values } => {
                if slot < usize::from(*len) {
                    values.get(slot)
                } else {
                    None
                }
            }
            PropertySlots::Heap(HeapSlots::Owned(slots)) => slots.get(slot),
            PropertySlots::Heap(HeapSlots::Shared { slots, .. }) => slots.get(slot),
            PropertySlots::Heap(HeapSlots::Deferred { slots, deferred }) => {
                if deferred.as_ref().is_some_and(|entry| entry.index == slot) {
                    None
                } else {
                    slots.get(slot)
                }
            }
            PropertySlots::Empty => None,
        }
    }

    /// Mutable access to a declared slot that needs no materialization.
    #[inline(always)]
    pub fn slot_entry_mut_fast(&mut self, slot: usize) -> Option<&mut Option<Value>> {
        match &mut self.slots {
            PropertySlots::Inline { len, values } => {
                if slot < usize::from(*len) {
                    values.get_mut(slot)
                } else {
                    None
                }
            }
            PropertySlots::Heap(HeapSlots::Owned(slots)) => slots.get_mut(slot),
            PropertySlots::Heap(slots) => slots.entry_mut_unless_deferred(slot),
            PropertySlots::Empty => None,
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

    /// Defer a single initialized heap slot. The original slot stays present
    /// for property counts and declaration order until the trace is read.
    pub fn defer_slot(&mut self, slot: usize, property: Box<dyn DeferredProperty>) -> bool {
        let PropertySlots::Heap(slots) = &mut self.slots else {
            return false;
        };
        if matches!(
            slots,
            HeapSlots::Deferred {
                deferred: Some(_),
                ..
            }
        ) || slots.as_slice().get(slot).is_none_or(Option::is_none)
        {
            return false;
        }
        let storage = match std::mem::replace(slots, HeapSlots::Owned(Box::default())) {
            HeapSlots::Owned(slots) | HeapSlots::Deferred { slots, .. } => slots,
            HeapSlots::Shared { slots, .. } => Box::from(slots.as_ref()),
        };
        *slots = HeapSlots::Deferred {
            slots: storage,
            deferred: Some(DeferredSlot {
                index: slot,
                property,
            }),
        };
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
            None => self.others.as_deref()?.get(key),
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
        self.slots.stored().iter().flatten().count()
            + self.others.as_deref().map_or(0, PhpArray::len)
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
            .chain(self.others.as_deref().into_iter().flat_map(PhpArray::iter))
    }

    /// Whether a property holds a PHP reference.
    pub fn holds_reference(&self) -> bool {
        let others = self.others.as_deref();
        self.slots.entries().flatten().any(Value::is_reference)
            || others.is_some_and(|others| others.values().any(Value::is_reference))
    }

    /// The values in PHP's order.
    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.slots.entries().flatten().chain(
            self.others
                .as_deref()
                .into_iter()
                .flat_map(PhpArray::values),
        )
    }

    /// The memory the properties hold beyond the object itself.
    pub fn heap_bytes(&self) -> usize {
        self.slots.heap_bytes()
            + self.others.as_ref().map_or(0, |others| {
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
            let others = self.others.as_deref().cloned().unwrap_or_default();
            return if integer_names {
                Self::with_integer_names(others)
            } else {
                others
            };
        }
        // A declared key and an undeclared one never coincide, so the keys
        // are distinct and the array is built in one go, at its size.
        let capacity = self.slots.stored().len() + self.others.as_deref().map_or(0, PhpArray::len);
        let array = PhpArray::build_distinct(capacity, |entries| {
            if let Some(layout) = &self.layout {
                for (key, slot) in layout.keys().iter().zip(self.slots.entries()) {
                    if let Some(value) = slot {
                        entries.push(key.clone(), copy_element(value));
                    }
                }
            }
            if let Some(others) = self.others.as_deref() {
                for (key, value) in others.iter() {
                    entries.push(key, copy_element(value));
                }
            }
        });
        match self.others {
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
        self.others.as_deref()
    }

    /// The same, writable.
    pub fn others_mut(&mut self) -> Option<&mut PhpArray> {
        self.others.as_mut().map(Shared::make_mut)
    }

    /// The undeclared property `key`, a string, and its position among the
    /// undeclared ones. `near`, where it was in another object, is looked at
    /// first.
    #[inline(always)]
    pub fn other_near(&self, key: &ArrayKey, near: usize) -> Option<(usize, &Value)> {
        self.others.as_deref()?.get_near(key, near)
    }

    /// [`Properties::other_near`], to write the value.
    #[inline(always)]
    pub fn other_near_mut(&mut self, key: &ArrayKey, near: usize) -> Option<(usize, &mut Value)> {
        Shared::make_mut(self.others.as_mut()?).get_near_mut(key, near)
    }

    /// The table of the properties that are not declared.
    pub(crate) fn others_rc(&self) -> Option<&Shared<PhpArray>> {
        self.others.as_ref()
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
        !matches!(self.slots, PropertySlots::Heap(HeapSlots::Deferred { .. }))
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
        match &self.slots {
            PropertySlots::Inline { len, values } => {
                let values = &values[..usize::from(*len)];
                numbers.iter().all(|number| {
                    values
                        .get(number.slot as usize)
                        .is_some_and(|value| number.value.is(value))
                })
            }
            PropertySlots::Heap(copy) => matches!(copy, HeapSlots::Shared { .. }),
            PropertySlots::Empty => numbers.is_empty(),
        }
    }

    /// One-pass fork copy of an object's properties: shares leaf heap
    /// slabs and leaf dynamic `others` arrays in O(1) via `Shared::clone`, and
    /// maps non-leaf slots directly without cloning-then-overwriting.
    pub(crate) fn fork_with(&self, fork: &mut crate::Fork<'_>) -> Self {
        let slots = match &self.slots {
            PropertySlots::Empty => PropertySlots::Empty,
            PropertySlots::Inline { len, values } => {
                let count = usize::from(*len);
                let mut out = [const { None }; INLINE_SLOTS];
                let mut leaf = true;
                let mut counted = false;
                for (dst, src) in out[..count].iter_mut().zip(&values[..count]) {
                    if let Some(value) = src {
                        *dst = Some(fork.value(value));
                        leaf &= fork.is_trivially_shared(value);
                        counted |= matches!(value, Value::Array(_) | Value::String(_));
                    }
                }
                // Freeze pure payloads once. Subsequent requests share this
                // slab until a write. Plain numeric slots stay inline.
                if leaf && counted {
                    PropertySlots::Heap(HeapSlots::Shared {
                        slots: Rc::from_iter(out.into_iter().take(count)),
                        leaf: true,
                    })
                } else {
                    PropertySlots::Inline {
                        len: *len,
                        values: out,
                    }
                }
            }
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
        };
        let others = self.others.as_ref().map(|others| fork.array(others));
        Self {
            layout: self.layout.clone(),
            slots,
            others,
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
            self.others = (!array.is_empty()).then(|| Shared::new(array));
            return;
        };
        if !in_layout_order(&layout, &array) {
            self.layout = None;
            self.slots = PropertySlots::Empty;
            self.others = (!array.is_empty()).then(|| Shared::new(array));
            return;
        }
        self.slots
            .as_mut_slice(None)
            .iter_mut()
            .for_each(|slot| *slot = None);
        self.others = None;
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
        self.others.is_none()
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
                .others
                .as_ref()
                .is_none_or(|others| others.len() <= MANY && others.values().all(is_inert))
    }

    /// The declared slots, unless one still has to be made.
    #[inline]
    fn made_slots(&self) -> Option<&[Option<Value>]> {
        Some(match &self.slots {
            PropertySlots::Empty => &[],
            PropertySlots::Inline { len, values } => &values[..usize::from(*len).min(INLINE_SLOTS)],
            PropertySlots::Heap(HeapSlots::Owned(slots)) => slots,
            PropertySlots::Heap(HeapSlots::Deferred { .. }) => return None,
            PropertySlots::Heap(HeapSlots::Shared { slots, .. }) => slots,
        })
    }

    /// Moves every value out, for a release that must not recurse. They go
    /// in last first, so that `pop` frees them in PHP's order: the
    /// properties the class does not declare first, then the declared
    /// ones first to last (PHP frees an object's property table before its
    /// declared slots). As in `PhpArray::take_values`, only the values that
    /// can own others or run code go to `work`; scalars and strings are
    /// freed here.
    pub(crate) fn take_values(mut self, work: &mut Vec<Value>) {
        match std::mem::take(&mut self.slots) {
            PropertySlots::Empty => {}
            PropertySlots::Inline { len, values } => {
                push_owners(
                    work,
                    values.into_iter().take(usize::from(len)).rev().flatten(),
                );
            }
            PropertySlots::Heap(HeapSlots::Owned(slots)) => {
                push_owners(work, slots.into_vec().into_iter().rev().flatten());
            }
            PropertySlots::Heap(HeapSlots::Deferred {
                mut slots,
                deferred,
            }) => {
                if let Some(deferred) = deferred {
                    take_deferred_slots(&mut slots, deferred, work);
                } else {
                    push_owners(work, slots.into_vec().into_iter().rev().flatten());
                }
            }
            PropertySlots::Heap(HeapSlots::Shared { mut slots, .. }) => {
                if let Some(slice) = Rc::get_mut(&mut slots) {
                    push_owners(work, slice.iter_mut().rev().filter_map(Option::take));
                }
            }
        }
        if let Some(others) = self.others.take()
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

#[cold]
#[inline(never)]
fn drop_inline_recursive(values: &mut [Option<Value>; INLINE_SLOTS], len: usize) {
    let mut taken = [const { None }; INLINE_SLOTS];
    for i in 0..len {
        taken[i] = values[i].take();
    }
    PhpArray::release_entries(taken.into_iter().take(len).flatten());
}

#[cold]
#[inline(never)]
fn drop_heap_recursive(slice: &mut [Option<Value>]) {
    PhpArray::release_entries(slice.iter_mut().filter_map(Option::take));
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
        drop(self.others.take());
        match &mut self.slots {
            PropertySlots::Empty => {}
            PropertySlots::Inline { len, values } => {
                let len = usize::from(*len).min(INLINE_SLOTS);
                if values[..len].iter().any(may_recurse_on_drop) {
                    drop_inline_recursive(values, len);
                }
            }
            PropertySlots::Heap(HeapSlots::Owned(slots)) => {
                if slots.iter().any(may_recurse_on_drop) {
                    drop_heap_recursive(slots);
                }
            }
            PropertySlots::Heap(HeapSlots::Deferred { slots, deferred }) => {
                if let Some(deferred) = deferred.take() {
                    drop_deferred_slots(slots, deferred);
                } else if slots.iter().any(may_recurse_on_drop) {
                    drop_heap_recursive(slots);
                }
            }
            PropertySlots::Heap(HeapSlots::Shared { slots, .. }) => {
                if let Some(slice) = Rc::get_mut(slots)
                    && slice.iter().any(may_recurse_on_drop)
                {
                    drop_heap_recursive(slice);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
