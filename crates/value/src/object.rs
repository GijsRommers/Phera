//! Objects and resources: handle semantics (clones share the instance).

use crate::Double;
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::array::{ArrayKey, PhpArray};
use crate::destruction::{Destruction, DoomedObjects};
use crate::properties::Properties;
use crate::value::Value;

/// Scalar casts supported by PHP's native classes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectCast {
    Bool,
    Int,
    Float,
    /// An int when the value fits one, a float otherwise: what `array_sum()` asks for.
    Number,
    String,
}

/// The VM's per-class data. Implemented by other crates; tests use a dummy.
pub trait ClassHandle: Any {
    /// Visit native strong handles, or return false without visiting anything
    /// when the collector must keep an opaque payload alive.
    fn trace_native_values(&self, _: &dyn Any, _: &mut dyn FnMut(&Value)) -> bool {
        false
    }

    fn name(&self) -> &str;
    fn is_instance_of(&self, name: &str) -> bool {
        self.name().eq_ignore_ascii_case(name)
    }

    fn is_traversable(&self) -> bool {
        self.is_instance_of("Traversable")
    }

    fn is_countable(&self) -> bool {
        self.is_instance_of("Countable")
    }

    /// Whether the class declares a property, including uninitialized properties.
    fn has_property(&self, _name: &str) -> bool {
        false
    }

    /// Whether the object's property table is supplied by native code.
    fn has_native_properties(&self) -> bool {
        false
    }

    /// A native object may supply its own scalar conversion.
    fn cast(&self, _object: &Object, _target: ObjectCast) -> Option<Value> {
        None
    }

    /// The name in messages: `class@anonymous`, without the file and line
    /// that make the name of an anonymous class unique.
    fn display_name(&self) -> &str {
        class_display_name(self.name())
    }
    fn as_any(&self) -> &dyn Any;

    /// Compact numeric class index in the VM's class table (`u32::MAX` when
    /// none), allowing hot type checks and `new static` without `Any` downcasts.
    #[inline]
    fn class_index(&self) -> u32 {
        u32::MAX
    }

    /// A lazy backing table still exposes declared properties in class order.
    fn order_lazy_properties(&self, properties: PhpArray) -> PhpArray {
        properties
    }
    fn is_enum(&self) -> bool {
        false
    }

    /// Whether the class has `__get`, `__set`, `__isset` or `__unset`, which
    /// an access of an unset property calls.
    fn has_property_magic(&self) -> bool {
        false
    }

    /// Whether a method inherited by this class may use the declared
    /// properties of `$this` as it uses them in its own class: each has the
    /// slot it has there, and nothing runs PHP or native code when it is
    /// read or written.
    fn inherits_plain_properties(&self) -> bool {
        false
    }

    /// The declared instance properties' keys, in PHP's order, for classes
    /// that keep them in slots (see `crate::properties`).
    fn property_layout(&self) -> Option<Rc<crate::properties::PropertyLayout>> {
        None
    }
}

/// Anonymous classes expose their full identity through get_class, while diagnostics use the prefix.
pub fn class_display_name(name: &str) -> &str {
    name.split_once('\0').map_or(name, |(prefix, _)| prefix)
}

/// A PHP object. Cloning the surrounding `Shared<Object>` shares the instance;
/// every variable holding the object sees the same properties.
///
/// The first cache line has what a property read starts with: the counts,
/// the class and the first declared property. The fields are dropped
/// in this order.
#[repr(C)]
pub struct Object {
    pub class: Rc<dyn ClassHandle>,
    /// Reached only through the methods below, so the representation can
    /// change (to slots indexed by declaration order, for example) without
    /// touching the code that uses objects.
    ///
    /// Keys are the ones PHP itself uses: the plain name for a public
    /// property, `\0*\0name` for a protected one and `\0Class\0name` for
    /// a private one. So a parent's and a child's private property of the
    /// same name do not collide, and `(array)`, `var_dump` and `serialize`
    /// can tell the visibility from the key alone.
    pub(crate) properties: RefCell<Properties>,
    /// Native state for built-in classes (closures, PDO handles, ...).
    pub native: RefCell<Option<Box<dyn Any>>>,
    /// Values `WeakMap`s keep for this object; see `crate::attachments`.
    pub(crate) attachments: crate::attachments::Attachments,
    /// Fields that every object has and code reads as the object's own.
    /// Declared last: the id goes back when it is dropped.
    pub(crate) identity: Identity,
}

const _: () = assert!(crate::Shared::<Object>::allocation_size() == 128);

impl std::ops::Deref for Object {
    type Target = Identity;

    #[inline(always)]
    fn deref(&self) -> &Identity {
        &self.identity
    }
}

/// Fast-path result of reading a single declared property slot directly.
pub enum SlotRead {
    /// Slot holds an integer (copied without touching refcounts).
    Int(i64),
    /// Slot holds a float (copied without touching refcounts).
    Float(f64),
    /// Slot holds another non-reference value (cloned inside the borrow).
    Value(Value),
    /// Declared slot exists in the object's layout, but is unset/uninitialized.
    Missing,
    /// Borrow conflict, missing layout, or PHP reference — use the general path.
    Slow,
}

impl Object {
    /// An object with an id chosen by the caller, which is never reused.
    pub fn new(id: u32, class: Rc<dyn ClassHandle>) -> Self {
        let properties = Properties::for_class(&*class);
        Object {
            class,
            properties: RefCell::new(properties),
            native: RefCell::new(None),
            attachments: Cell::new(None),
            identity: Identity::new(None, id),
        }
    }

    /// An object with the next id from `ids`. The id returns to the pool
    /// when the object is freed, so the pool never has to look for dead
    /// objects.
    pub fn allocate(ids: &Rc<ObjectIds>, class: Rc<dyn ClassHandle>) -> Self {
        let properties = Properties::for_class(&*class);
        Self::allocate_with(ids, class, properties)
    }

    /// Install a property table (all properties by key) before publishing
    /// the object.
    #[inline]
    pub fn allocate_with_properties(
        ids: &Rc<ObjectIds>,
        class: Rc<dyn ClassHandle>,
        properties: PhpArray,
    ) -> Self {
        let mut table = Properties::for_class(&*class);
        table.replace_all(properties);
        Self::allocate_with(ids, class, table)
    }

    /// Install the properties, slots and all, before publishing the object.
    /// They must have been made for `class` ([`Properties::for_class`]).
    #[inline(always)]
    pub fn allocate_with(
        ids: &Rc<ObjectIds>,
        class: Rc<dyn ClassHandle>,
        properties: Properties,
    ) -> Self {
        Self::with_taken_id((ids, ids.take()), class, properties)
    }

    /// The same with an id that is taken already ([`ObjectIds::take_many`]).
    #[inline(always)]
    pub fn with_taken_id(
        (ids, id): (&Rc<ObjectIds>, u32),
        class: Rc<dyn ClassHandle>,
        properties: Properties,
    ) -> Self {
        Object {
            class,
            properties: RefCell::new(properties),
            native: RefCell::new(None),
            attachments: Cell::new(None),
            identity: Identity::new(Some(ids.clone()), id),
        }
    }

    /// PHP's stable string representation of an object handle.
    pub fn handle_hash(&self) -> String {
        format!("{:016x}{:016x}", self.id, 0)
    }

    /// The value of a property, if the object has it.
    pub fn get(&self, name: &ArrayKey) -> Option<Value> {
        self.properties.try_borrow().ok()?.get(name).cloned()
    }

    pub fn has(&self, name: &ArrayKey) -> bool {
        self.properties
            .try_borrow()
            .is_ok_and(|properties| properties.contains_key(name))
    }

    /// Sets a property, creating it if needed, and returns what it held.
    pub fn set(&self, name: ArrayKey, value: Value) -> Option<Value> {
        self.update(|properties| properties.insert(name, value))
            .flatten()
    }

    /// Removes a property and returns what it held.
    pub fn remove(&self, name: &ArrayKey) -> Option<Value> {
        self.update(|properties| properties.remove(name)).flatten()
    }

    pub fn property_count(&self) -> usize {
        self.properties
            .try_borrow()
            .map_or(0, |properties| properties.len())
    }

    /// A copy of the properties in declaration order, as `(array) $object`,
    /// `foreach` and `var_dump` see them.
    pub fn to_array(&self) -> PhpArray {
        self.properties
            .try_borrow()
            .map_or_else(|_| PhpArray::new(), |properties| properties.to_array())
    }

    /// The properties as `(array) $object` makes them (see
    /// [`Properties::to_cast_array`]).
    pub fn to_cast_array(&self) -> PhpArray {
        self.properties
            .try_borrow()
            .map_or_else(|_| PhpArray::new(), |properties| properties.to_cast_array())
    }

    /// Reads the stored table without cloning it or entering a PHP callback.
    #[inline]
    pub fn with_properties<R>(&self, read: impl FnOnce(&Properties) -> R) -> Option<R> {
        let properties = self.properties.try_borrow().ok()?;
        Some(read(&properties))
    }

    /// Changes the properties in place, for writes into a property such as
    /// `$this->items[] = $x`, which must not copy the array inside.
    ///
    /// Returns `None` without running `change` if the properties are already
    /// being changed further up the call stack. That cannot happen in
    /// ordinary execution; refusing is safer than the panic a `RefCell`
    /// would raise.
    #[inline]
    pub fn update<R>(&self, change: impl FnOnce(&mut Properties) -> R) -> Option<R> {
        self.intact.set(false);
        let mut properties = self.properties.try_borrow_mut().ok()?;
        Some(change(&mut properties))
    }

    /// Must be called for every write to native state whose class says what
    /// it holds (`ClassHooks::keep`): a request's copy of an object that was
    /// not written to serves the next request as it is.
    #[inline]
    pub fn note_native_write(&self) {
        self.intact.set(false);
    }

    /// Ultra-tight single-variant integer read of declared slot `slot`.
    #[inline(always)]
    pub fn read_slot_int_fast(&self, slot: usize) -> Option<i64> {
        let properties = self.properties.try_borrow().ok()?;
        match properties.slot_entry_fast(slot) {
            Some(Some(Value::Int(integer))) => Some(*integer),
            _ => None,
        }
    }

    /// Attempt to clear a dead non-destructible, non-native, non-WeakMap
    /// object shell so it can be recycled by a subsequent `new` of the same
    /// class without heap allocation.
    #[inline]
    pub fn try_reset_for_recycle(&self) -> bool {
        if self.destruction.get() != Destruction::Never
            || self.pool.is_none()
            || self.has_attachments()
        {
            return false;
        }
        let Ok(native) = self.native.try_borrow() else {
            return false;
        };
        if native.is_some() {
            return false;
        }
        drop(native);
        self.intact.set(false);
        let Ok(mut properties) = self.properties.try_borrow_mut() else {
            return false;
        };
        properties.clear_values_keep_layout()
    }

    /// Whether nothing belongs to this object but its declared properties: no
    /// other ones, no destructor, no native state and nothing in a `WeakMap`.
    pub fn is_only_properties(&self) -> bool {
        self.destruction.get() == Destruction::Never
            && self.pool.is_some()
            && !self.incarnated
            && !self.has_attachments()
            && self
                .native
                .try_borrow()
                .is_ok_and(|native| native.is_none())
            && self
                .with_properties(|properties| properties.others().is_none())
                .unwrap_or(false)
    }

    /// Re-initialize a recycled object shell from its class's property template.
    #[inline]
    pub fn init_recycled_from_template(&self, template: &Properties) -> bool {
        self.intact.set(false);
        let Ok(mut properties) = self.properties.try_borrow_mut() else {
            return false;
        };
        properties.copy_template_values(template)
    }

    /// Re-initialize a recycled object shell with explicit inline slot values.
    #[inline(always)]
    pub fn init_recycled_inline(&self, len: u8, values: [Option<Value>; 4]) -> bool {
        self.intact.set(false);
        let Ok(mut properties) = self.properties.try_borrow_mut() else {
            return false;
        };
        properties.set_inline_values(len, values)
    }

    /// Zero-drop `Copy` scalar read of declared slot `slot`, returning
    /// `(tag, bits)` matching Tier-2 register tags (`1=Null, 2=Bool, 3=Int,
    /// 4=Float`) or `(0, 0)` when the slot holds a heap value, reference,
    /// missing slot, or borrow conflict.
    #[inline(always)]
    pub fn read_slot_copy_fast(&self, slot: usize) -> (u8, u64) {
        let Ok(properties) = self.properties.try_borrow() else {
            return (0, 0);
        };
        match properties.slot_entry_fast(slot) {
            Some(Some(Value::Int(integer))) => (3, *integer as u64),
            Some(Some(Value::Double(float))) => (4, float.get().to_bits()),
            Some(Some(Value::Boolean(b))) => (2, u64::from(b.get())),
            Some(Some(Value::Null)) => (1, 0),
            _ => (0, 0),
        }
    }

    /// Read declared slot `slot` in a single borrow without closure overhead.
    #[inline(always)]
    pub fn read_slot_fast(&self, slot: usize) -> SlotRead {
        let Ok(properties) = self.properties.try_borrow() else {
            return SlotRead::Slow;
        };
        match properties.slot_entry_fast(slot) {
            Some(Some(Value::Int(integer))) => SlotRead::Int(*integer),
            Some(Some(Value::Double(float))) => SlotRead::Float(float.get()),
            Some(Some(Value::Reference(_))) => SlotRead::Slow,
            Some(Some(value)) => SlotRead::Value(value.duplicate()),
            Some(None) => SlotRead::Missing,
            None => SlotRead::Slow,
        }
    }

    /// Overwrite declared slot `slot` with an `i64` when it already holds an `i64`
    /// or is uninitialized and `fill_missing` allows direct initialization
    /// (zero drop glue, single borrow).
    #[inline(always)]
    pub fn write_slot_int_fast(&self, slot: usize, value: i64, fill_missing: bool) -> bool {
        let Ok(mut properties) = self.properties.try_borrow_mut() else {
            return false;
        };
        match properties.slot_entry_mut_fast(slot) {
            Some(Some(Value::Int(target))) => {
                *target = value;
                true
            }
            Some(entry @ None) if fill_missing => {
                *entry = Some(Value::Int(value));
                true
            }
            _ => false,
        }
    }

    /// Overwrite declared slot `slot` with an `f64` when it already holds an `f64`
    /// or is uninitialized and `fill_missing` allows direct initialization
    /// (zero drop glue, single borrow).
    #[inline(always)]
    pub fn write_slot_float_fast(&self, slot: usize, value: f64, fill_missing: bool) -> bool {
        let Ok(mut properties) = self.properties.try_borrow_mut() else {
            return false;
        };
        match properties.slot_entry_mut_fast(slot) {
            Some(Some(Value::Double(target))) => {
                *target = Double::new(value);
                true
            }
            Some(entry @ None) if fill_missing => {
                *entry = Some(Value::Float(value));
                true
            }
            _ => false,
        }
    }

    /// Write `value` into declared slot `slot`, releasing the `RefCell` borrow
    /// BEFORE returning the replaced old value so any destructor runs outside
    /// the borrow. Returns `Err(value)` untouched on reference/missing/conflict.
    #[inline(always)]
    pub fn write_slot_plain_fast(
        &self,
        slot: usize,
        value: Value,
        fill_missing: bool,
    ) -> Result<Option<Value>, Value> {
        self.intact.set(false);
        let Ok(mut properties) = self.properties.try_borrow_mut() else {
            return Err(value);
        };
        match properties.slot_entry_mut_fast(slot) {
            Some(Some(Value::Reference(_))) | None => Err(value),
            Some(entry @ Some(_)) => Ok(entry.replace(value)),
            Some(entry @ None) if fill_missing => {
                *entry = Some(value);
                Ok(None)
            }
            Some(None) => Err(value),
        }
    }

    /// Gives several declared slots their values. What they held runs no code
    /// when it goes.
    pub fn set_slots(&self, values: impl IntoIterator<Item = (u16, Option<Value>)>) {
        self.intact.set(false);
        if let Ok(mut properties) = self.properties.try_borrow_mut() {
            properties.set_slots(values);
        }
    }

    /// Whether declared slot `slot` holds nothing: never initialized, or unset.
    #[inline]
    pub fn is_slot_missing(&self, slot: usize) -> bool {
        self.properties
            .try_borrow()
            .is_ok_and(|properties| matches!(properties.slot_entry_fast(slot), Some(None)))
    }

    /// Whether overwriting declared slot `slot` would run PHP code, because the
    /// value it holds goes.
    pub fn slot_release_runs_code(&self, slot: usize) -> bool {
        let Ok(properties) = self.properties.try_borrow() else {
            return true;
        };
        properties.slot(slot).is_some_and(Value::release_runs_code)
    }

    /// Increment or decrement an integer declared property slot in place.
    #[inline(always)]
    pub fn inc_dec_slot_int_fast(&self, slot: usize, delta: i64, post: bool) -> Option<i64> {
        let Ok(mut properties) = self.properties.try_borrow_mut() else {
            return None;
        };
        let Some(Some(Value::Int(target))) = properties.slot_entry_mut_fast(slot) else {
            return None;
        };
        let old = *target;
        let next = old.checked_add(delta)?;
        *target = next;
        Some(if post { old } else { next })
    }

    /// The key under which PHP stores the private property `name` declared
    /// by `class`.
    pub fn private_key(class: &str, name: &str) -> ArrayKey {
        let mut bytes = Vec::with_capacity(class.len() + name.len() + 2);
        bytes.push(0);
        bytes.extend_from_slice(class.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(name.as_bytes());
        ArrayKey::interned_str(&bytes)
    }

    /// The key under which PHP stores the protected property `name`.
    pub fn protected_key(name: &str) -> ArrayKey {
        let mut bytes = Vec::with_capacity(name.len() + 3);
        bytes.extend_from_slice(b"\0*\0");
        bytes.extend_from_slice(name.as_bytes());
        ArrayKey::interned_str(&bytes)
    }
}

/// The ids of a request's objects (the `#3` in `var_dump`).
///
/// PHP numbers objects from 1 and reuses the id of a freed object, most
/// recently freed first. Scripts see this through `spl_object_id` and
/// `var_dump`, so the order matters.
#[derive(Debug, Default)]
pub struct ObjectIds {
    state: RefCell<IdState>,
    /// Monotonic counter bumped on every `give_back` (`u64::MAX` once
    /// `stop_reuse` is called), letting the VM's object-shell recycler verify
    /// LIFO ID ordering with one integer load and zero `RefCell` borrows.
    free_epoch: Cell<u64>,
    /// Mirror of `state.free.len()` readable without borrowing `state`.
    free_len: Cell<u32>,
    /// Objects whose destructor is due; see `crate::destruction`.
    pub(crate) doomed: DoomedObjects,
    /// The object that now carries each id whose object was handed over
    /// for its destructor, with the identity (address) of the object it
    /// took over from; see `crate::weak_object`.
    pub(crate) incarnations: RefCell<Vec<Option<crate::weak_object::Incarnation>>>,
}

#[derive(Debug, Default)]
struct IdState {
    /// The highest id handed out so far.
    highest: u32,
    /// Ids of freed objects; the last one pushed is reused first.
    free: Vec<u32>,
    /// PHP stops reusing ids while it destroys the objects left at the end
    /// of a request.
    no_reuse: bool,
}

impl ObjectIds {
    pub fn new() -> Rc<Self> {
        Rc::new(ObjectIds::default())
    }

    /// Monotonic free-event epoch (`u64::MAX` when id reuse is disabled).
    #[inline(always)]
    pub fn free_epoch(&self) -> u64 {
        self.free_epoch.get()
    }

    /// Current length of the freed-id stack without borrowing `RefCell`.
    #[inline(always)]
    pub fn free_len(&self) -> u32 {
        self.free_len.get()
    }

    /// Re-insert the most recently pushed freed id at `pos` when flushing a
    /// stale recycled object shell so LIFO order matches real PHP 8.5 exactly.
    #[cold]
    #[inline(never)]
    pub fn move_last_free_to(&self, pos: usize) {
        if let Ok(mut state) = self.state.try_borrow_mut() {
            let len = state.free.len();
            if len > 1
                && pos < len - 1
                && let Some(id) = state.free.pop()
            {
                state.free.insert(pos, id);
            }
        }
    }

    /// A free id.
    pub(crate) fn take(&self) -> u32 {
        let mut state = self.state.borrow_mut();
        if !state.no_reuse
            && let Some(id) = state.free.pop()
        {
            self.free_len.set(state.free.len() as u32);
            return id;
        }
        state.highest = state.highest.saturating_add(1);
        state.highest
    }

    /// The ids that the next new objects get, the last one first. False when
    /// that cannot be told: ids are not reused any more, or one that is free
    /// waits for a destructor.
    pub fn upcoming(&self, ids: &mut [u64]) -> bool {
        let state = self.state.borrow();
        if state.no_reuse || self.doomed.holds_released() {
            return false;
        }
        let mut highest = state.highest;
        let mut free = state.free.iter().rev();
        for id in ids.iter_mut().rev() {
            *id = u64::from(free.next().copied().unwrap_or_else(|| {
                highest = highest.saturating_add(1);
                highest
            }));
        }
        true
    }

    /// Takes the ids that [`Self::upcoming`] told, for objects that have been
    /// made and freed since.
    pub fn take_many(&self, count: usize) {
        for _ in 0..count {
            self.take();
        }
    }

    /// The end of [`Self::take_many`]: `free` has the ids that are free again,
    /// the last one first. `gone` of them came back in the meantime, because
    /// the objects that had them were freed.
    pub fn settle(&self, gone: usize, free: &[u32]) {
        let mut state = self.state.borrow_mut();
        let kept = state.free.len().saturating_sub(gone);
        state.free.truncate(kept);
        let mut free = free;
        // An id above all others that was never used is no free one.
        while state.free.is_empty()
            && let [first, rest @ ..] = free
            && *first == state.highest
        {
            state.highest -= 1;
            free = rest;
        }
        state.free.extend_from_slice(free);
        self.free_len.set(state.free.len() as u32);
        let epoch = self.free_epoch.get();
        if epoch != u64::MAX {
            let next = epoch.wrapping_add(1);
            self.free_epoch.set(if next == u64::MAX { 0 } else { next });
        }
    }

    /// An object is gone, with what it held: its id is free for reuse. An
    /// object that took over another's contents for its destructor is
    /// unregistered too.
    #[inline]
    pub(crate) fn give_back(&self, id: u32, incarnated: bool) {
        // Nothing borrows the state across a call that could free an
        // object, so this cannot fail; if it ever did, the id would simply
        // not be reused.
        if let Ok(mut state) = self.state.try_borrow_mut() {
            state.free.push(id);
            self.free_len.set(state.free.len() as u32);
        }
        let epoch = self.free_epoch.get();
        if epoch != u64::MAX {
            let next = epoch.wrapping_add(1);
            self.free_epoch.set(if next == u64::MAX { 0 } else { next });
        }
        if incarnated
            && let Ok(mut incarnations) = self.incarnations.try_borrow_mut()
            && let Some(slot) = incarnations.get_mut(id as usize)
        {
            *slot = None;
        }
    }

    /// A new pool in the state of this one, for the copies of a fork (see
    /// `crate::fork`): the same ids are taken and the same ones are free,
    /// in the same order. Nothing is waiting for its destructor in it yet.
    pub(crate) fn fork(&self) -> Rc<Self> {
        let state = self.state.borrow();
        let free_len = state.free.len() as u32;
        Rc::new(ObjectIds {
            state: RefCell::new(IdState {
                highest: state.highest,
                free: state.free.clone(),
                no_reuse: false,
            }),
            free_epoch: Cell::new(0),
            free_len: Cell::new(free_len),
            doomed: DoomedObjects::fork(&self.doomed),
            incarnations: RefCell::default(),
        })
    }

    /// Restore the snapshot's allocation order after the last request
    /// using this pool and all its non-snapshot objects have gone away.
    pub(crate) fn restart(&self, source: &Self) {
        let doomed = &source.doomed;
        let source = source.state.borrow();
        let mut state = self.state.borrow_mut();
        state.highest = source.highest;
        state.free.clone_from(&source.free);
        state.no_reuse = false;
        self.free_len.set(state.free.len() as u32);
        self.free_epoch.set(0);
        self.incarnations.borrow_mut().clear();
        self.doomed.restart(doomed);
    }

    /// From now on every object gets a new id.
    pub fn stop_reuse(&self) {
        self.state.borrow_mut().no_reuse = true;
        self.free_epoch.set(u64::MAX);
    }

    /// How many objects are alive.
    pub fn live(&self) -> usize {
        let state = self.state.borrow();
        state.highest as usize - state.free.len()
    }
}

/// An object's id and its hold on its request's id pool, with the few flags
/// that fit beside them; the last field of [`Object`].
///
/// PHP frees what an object holds before it gives back the object's id, so
/// the outer object's id is the next to be reused:
///
/// ```php
/// $outer = new Box(new Item);   // #1 holds #2
/// $outer = null;                // frees #2, then #1
/// var_dump(new Item);           // #1
/// ```
///
/// Rust drops an object's fields in order: the values first (whatever they
/// free gives back its own id in between), and this one last, which gives
/// the object's id back.
#[derive(Debug)]
pub struct Identity {
    /// The pool the id goes back to when the object is freed. Moved, not
    /// copied, into the object that waits for its destructor, so the id
    /// stays taken until that object is really gone. `None` for an object
    /// made without a pool.
    pub(crate) pool: Option<Rc<ObjectIds>>,
    pub id: u32,
    /// The object took over another's contents for its destructor (see
    /// `crate::weak_object`).
    pub(crate) incarnated: bool,
    /// The copy of an object of a snapshot, made for one of its forks (see
    /// `crate::fork`): not an object the request made.
    pub(crate) of_snapshot: bool,
    /// The graph has had no structural writes since the snapshot copy.
    /// Numeric slot updates are checked at checkout, off the write path.
    pub(crate) intact: Cell<bool>,
    /// Whether `__destruct` still has to run; see `crate::destruction`.
    pub(crate) destruction: Cell<Destruction>,
}

impl Identity {
    #[inline(always)]
    pub(crate) fn new(pool: Option<Rc<ObjectIds>>, id: u32) -> Self {
        Self {
            pool,
            id,
            incarnated: false,
            of_snapshot: false,
            intact: Cell::new(false),
            destruction: Cell::new(Destruction::Never),
        }
    }
}

impl Drop for Identity {
    #[inline]
    fn drop(&mut self) {
        let Some(pool) = &self.pool else { return };
        // What the object held that has a destructor is still queued: the
        // id comes free after it (see `crate::destruction::DeferredId`).
        if pool.doomed.holds_released() {
            pool.doomed.defer_id(pool, self.id, self.incarnated);
            return;
        }
        pool.give_back(self.id, self.incarnated);
    }
}

/// Who may see a property, as recorded in its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyScope<'a> {
    Public,
    Protected,
    /// Private to the class with this name.
    Private(&'a [u8]),
}

/// Splits a property key into the property's name and its visibility. The
/// reverse of [`Object::private_key`] and [`Object::protected_key`].
pub fn split_property_key(key: &[u8]) -> (&[u8], PropertyScope<'_>) {
    let [0, rest @ ..] = key else {
        return (key, PropertyScope::Public);
    };
    let Some(end) = rest.iter().rposition(|&byte| byte == 0) else {
        return (key, PropertyScope::Public);
    };
    let (scope, name) = (&rest[..end], &rest[end + 1..]);
    if scope == b"*" {
        (name, PropertyScope::Protected)
    } else {
        (name, PropertyScope::Private(scope))
    }
}

impl std::fmt::Debug for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Object({}, {})", self.id, self.class.name())
    }
}

/// A PHP resource. `data == None` means the resource is closed
/// (`gettype` then reports `"resource (closed)"`).
pub struct Resource {
    pub id: i64,
    pub kind: &'static str,
    pub data: RefCell<Option<Box<dyn Any>>>,
}

impl Resource {
    pub fn new(id: i64, kind: &'static str, data: Option<Box<dyn Any>>) -> Self {
        Resource {
            id,
            kind,
            data: RefCell::new(data),
        }
    }

    pub fn is_closed(&self) -> bool {
        self.data.borrow().is_none()
    }
}

impl std::fmt::Debug for Resource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Resource({}, {})", self.id, self.kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArrayKey, Value};

    struct Node;

    impl ClassHandle for Node {
        fn name(&self) -> &str {
            "Node"
        }

        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    /// A linked list of a million objects, each holding the next in a
    /// property, alternately directly and through a PHP reference. Freeing
    /// it one stack frame per node would overflow the stack.
    #[test]
    fn dropping_a_long_chain_of_objects_does_not_recurse() {
        let class: Rc<dyn ClassHandle> = Rc::new(Node);
        let mut head = Value::Null;
        for id in 0..1_000_000 {
            let node = Object::new(id, class.clone());
            let next = if id % 2 == 0 {
                head
            } else {
                Value::Reference(crate::Shared::new(RefCell::new(head)))
            };
            node.properties
                .borrow_mut()
                .insert(ArrayKey::str("next"), next);
            head = Value::Object(crate::Shared::new(node));
        }
        drop(head);
    }

    /// PHP gives a new object the id of the most recently freed one.
    #[test]
    fn freed_ids_are_reused_last_freed_first() {
        let class: Rc<dyn ClassHandle> = Rc::new(Node);
        let ids = ObjectIds::new();
        let first = Object::allocate(&ids, class.clone());
        let second = Object::allocate(&ids, class.clone());
        let third = Object::allocate(&ids, class.clone());
        assert_eq!((first.id, second.id, third.id), (1, 2, 3));

        drop(first);
        drop(second);
        let reused: Vec<u32> = (0..3)
            .map(|_| {
                let object = Object::allocate(&ids, class.clone());
                let id = object.id;
                // Keep it alive so the next one cannot take the same id.
                std::mem::forget(object);
                id
            })
            .collect();
        assert_eq!(reused, vec![2, 1, 4]);
        assert_eq!(ids.live(), 4);
    }

    /// Ids come back through the non-recursive drop of a long chain too.
    #[test]
    fn a_dropped_chain_returns_every_id() {
        let class: Rc<dyn ClassHandle> = Rc::new(Node);
        let ids = ObjectIds::new();
        let mut head = Value::Null;
        for _ in 0..100_000 {
            let node = Object::allocate(&ids, class.clone());
            node.set(ArrayKey::str("next"), head);
            head = Value::Object(crate::Shared::new(node));
        }
        assert_eq!(ids.live(), 100_000);
        drop(head);
        assert_eq!(ids.live(), 0);
    }
}
