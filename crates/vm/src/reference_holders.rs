//! Slot-owned leases keep the reference index exact without retaining PHP values or objects.

use phera_value::{Shared, WeakValue};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc, rc::Weak};

use foldhash::{HashMap, HashMapExt};

use phera_extension_api::NativeError;
use phera_value::{ArrayKey, Object, Value};

use crate::classes::class::PropertyDefault;

/// The weak cell also keeps its allocation identity reserved until the last slot leaves.
struct ReferenceEntry {
    reference: WeakValue<RefCell<Value>>,
    holders: HashMap<u64, ReferenceHolder>,
}

struct ReferenceHolder {
    object: Option<WeakValue<Object>>,
    key: ArrayKey,
}

/// Untyped holders support alias separation; only typed holders enter the write-check map.
#[derive(Default)]
pub(crate) struct ReferenceHolders {
    entries: HashMap<usize, ReferenceEntry>,
    // Identity order preserves which property is checked first.
    pub(crate) constraints: HashMap<usize, BTreeMap<u64, Rc<PropertyDefault>>>,
    next_identity: u64,
}

/// Dropping a slot, static storage, or the owning object's native payload releases its lease.
pub(crate) struct PropertyBinding {
    table: Weak<RefCell<ReferenceHolders>>,
    reference: usize,
    identity: u64,
}

/// Created lazily on the first property alias; ordinary objects allocate no bookkeeping.
#[derive(Default)]
struct ObjectReferences {
    slots: HashMap<ArrayKey, PropertyBinding>,
}

/// Inherited static declarations share this mutable slot, including reference rebinding.
pub(crate) struct StaticProperty {
    pub(crate) reference: RefCell<Shared<RefCell<Value>>>,
    binding: RefCell<Option<PropertyBinding>>,
    /// Whether the default's initializer expression has run in this request.
    pub(crate) initialized: std::cell::Cell<bool>,
    /// Whether the property holds a value: a typed static without a
    /// default has none until the first write.
    pub(crate) value_initialized: std::cell::Cell<bool>,
}

impl StaticProperty {
    pub(crate) fn new(value: Value, initialized: bool, value_initialized: bool) -> Rc<Self> {
        Rc::new(Self {
            reference: RefCell::new(Shared::new(RefCell::new(value))),
            binding: RefCell::new(None),
            initialized: std::cell::Cell::new(initialized),
            value_initialized: std::cell::Cell::new(value_initialized),
        })
    }

    /// The fork's storage of a static property: its own cell, the same
    /// flags. A typed static's reference bookkeeping is made again when the
    /// fork first binds a reference to it.
    pub(crate) fn forked(reference: Shared<RefCell<Value>>, original: &StaticProperty) -> Rc<Self> {
        Rc::new(Self {
            reference: RefCell::new(reference),
            binding: RefCell::new(None),
            initialized: original.initialized.clone(),
            value_initialized: original.value_initialized.clone(),
        })
    }

    /// Whether the declaration is registered for references to the cell.
    pub(crate) fn is_tracked(&self) -> bool {
        self.binding.borrow().is_some()
    }

    pub(crate) fn track(&self, table: &Rc<RefCell<ReferenceHolders>>, property: &PropertyDefault) {
        if self.binding.borrow().is_none() {
            let binding = ReferenceHolders::bind(
                table,
                &self.reference.borrow(),
                None,
                &property.key,
                Some(property),
            );
            *self.binding.borrow_mut() = Some(binding);
        }
    }

    pub(crate) fn rebind(
        &self,
        reference: Shared<RefCell<Value>>,
        table: &Rc<RefCell<ReferenceHolders>>,
        property: &PropertyDefault,
    ) {
        if Shared::ptr_eq(&self.reference.borrow(), &reference) {
            self.track(table, property);
            return;
        }
        self.binding.borrow_mut().take();
        *self.reference.borrow_mut() = reference;
        self.track(table, property);
    }
}

/// The properties bound to references, when an object's native state is
/// that bookkeeping; a fork binds the same properties again in its own
/// table (see `crate::snapshot`).
pub(crate) fn bound_properties(state: &dyn std::any::Any) -> Option<Vec<ArrayKey>> {
    let references = state.downcast_ref::<ObjectReferences>()?;
    Some(references.slots.keys().cloned().collect())
}

/// Whether an object's native state is that bookkeeping.
pub(crate) fn is_bookkeeping(state: &dyn std::any::Any) -> bool {
    state.is::<ObjectReferences>()
}

/// Empty bookkeeping, for a fork's copy before it is bound again.
pub(crate) fn empty_bookkeeping() -> Box<dyn std::any::Any> {
    Box::new(ObjectReferences::default())
}

/// The property-reference bookkeeping also occupies the opaque object slot.
pub(crate) fn has_extension_state(
    object: &Object,
) -> Result<bool, phera_extension_api::NativeError> {
    let state = object
        .native_payload()
        .map_err(|_| internal_error!("borrowed native clone state"))?;
    Ok(state
        .as_ref()
        .is_some_and(|state| !state.is::<ObjectReferences>()))
}

impl ReferenceHolders {
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty() && self.constraints.is_empty()
    }

    fn bind(
        table: &Rc<RefCell<Self>>,
        reference: &Shared<RefCell<Value>>,
        object: Option<&Shared<Object>>,
        key: &ArrayKey,
        property: Option<&PropertyDefault>,
    ) -> PropertyBinding {
        let address = Shared::as_ptr(reference) as usize;
        let mut index = table.borrow_mut();
        let identity = index.next_identity;
        index.next_identity += 1;
        let holder = ReferenceHolder {
            object: object.map(Shared::downgrade),
            key: key.clone(),
        };
        index
            .entries
            .entry(address)
            .or_insert_with(|| ReferenceEntry {
                reference: Shared::downgrade(reference),
                holders: HashMap::new(),
            })
            .holders
            .insert(identity, holder);
        if let Some(property) = property.filter(|property| property.ty.is_some()) {
            let mut declaration = property.clone();
            // Metadata must never own the indexed cell, static slot, or default object graph.
            declaration.value = Value::Null;
            declaration.static_storage = None;
            declaration.initializer = None;
            index
                .constraints
                .entry(address)
                .or_default()
                .insert(identity, Rc::new(declaration));
        }
        PropertyBinding {
            table: Rc::downgrade(table),
            reference: address,
            identity,
        }
    }

    /// Native-backed instances have no spare payload slot for an object-lifetime lease.
    /// Reject typed bindings explicitly rather than silently losing their constraints.
    pub(crate) fn check_object_storage(
        object: &Object,
        key: &ArrayKey,
    ) -> Result<bool, NativeError> {
        let Some(class) = object
            .class
            .as_any()
            .downcast_ref::<crate::classes::Class>()
        else {
            return Ok(false);
        };
        let native = object
            .native_payload()
            .map_err(|_| internal_error!("property reference state"))?;
        let occupied = native
            .as_ref()
            .is_some_and(|payload| !payload.is::<ObjectReferences>());
        let native_backed = class.is_a("PDO")
            || class.is_a("PDOStatement")
            || class.origin == crate::classes::class::ClassOrigin::Closure;
        if !occupied && !native_backed {
            return Ok(true);
        }
        if let Some(property) = class.default_keyed(key, |property| property.ty.is_some()) {
            return Err(NativeError::error(format!(
                "Typed property references on native-backed objects are unsupported: {}::${}",
                property.declaring, property.name
            )));
        }
        Ok(false)
    }

    /// Called only where a property slot acquires a reference, never for ordinary value writes.
    pub(crate) fn track_object(
        table: &Rc<RefCell<Self>>,
        object: &Shared<Object>,
        key: &ArrayKey,
        reference: &Shared<RefCell<Value>>,
    ) -> Result<(), NativeError> {
        if !Self::check_object_storage(object, key)? {
            return Ok(());
        }
        let Some(class) = object
            .class
            .as_any()
            .downcast_ref::<crate::classes::Class>()
        else {
            return Ok(());
        };
        let property = class.default_keyed(key, |_| true);
        Self::bind_object_property(table, object, key, reference, property)
    }

    /// [`Self::track_object`] for a caller that has looked up the declaration.
    pub(crate) fn track_declared(
        table: &Rc<RefCell<Self>>,
        object: &Shared<Object>,
        key: &ArrayKey,
        reference: &Shared<RefCell<Value>>,
        property: Option<&PropertyDefault>,
    ) -> Result<(), NativeError> {
        if !Self::check_object_storage(object, key)? {
            return Ok(());
        }
        Self::bind_object_property(table, object, key, reference, property)
    }

    fn bind_object_property(
        table: &Rc<RefCell<Self>>,
        object: &Shared<Object>,
        key: &ArrayKey,
        reference: &Shared<RefCell<Value>>,
        property: Option<&PropertyDefault>,
    ) -> Result<(), NativeError> {
        let mut native = object
            .native_payload_mut()
            .map_err(|_| internal_error!("property reference state"))?;
        if native.is_none() {
            *native = Some(Box::<ObjectReferences>::default());
        }
        let slots = native
            .as_mut()
            .and_then(|native| native.downcast_mut::<ObjectReferences>())
            .ok_or_else(|| internal_error!("property reference conflicts with native payload"))?;
        if let Some(binding) = slots.slots.get(key)
            && binding.reference == Shared::as_ptr(reference) as usize
        {
            return Ok(());
        }
        slots.slots.remove(key);
        let binding = Self::bind(table, reference, Some(object), key, property);
        slots.slots.insert(key.clone(), binding);
        Ok(())
    }

    pub(crate) fn untrack_object(object: &Object, key: &ArrayKey) {
        if let Ok(mut payload) = object.native_payload_mut()
            && let Some(slots) = payload
                .as_mut()
                .and_then(|native| native.downcast_mut::<ObjectReferences>())
        {
            slots.slots.remove(key);
        }
    }

    /// Ends the bindings of `object` to one reference, whatever property it
    /// is in.
    pub(crate) fn untrack_reference(object: &Object, reference: &Shared<RefCell<Value>>) {
        let address = Shared::as_ptr(reference) as usize;
        if let Ok(mut payload) = object.native_payload_mut()
            && let Some(references) = payload
                .as_mut()
                .and_then(|native| native.downcast_mut::<ObjectReferences>())
        {
            references
                .slots
                .retain(|_, binding| binding.reference != address);
        }
    }

    pub(crate) fn sole_object_holder(
        &self,
        reference: &Shared<RefCell<Value>>,
    ) -> Option<(Shared<Object>, ArrayKey)> {
        let entry = self.entries.get(&(Shared::as_ptr(reference) as usize))?;
        if entry.holders.len() != 1 || !entry.reference.ptr_eq(&Shared::downgrade(reference)) {
            return None;
        }
        let holder = entry.holders.values().next()?;
        Some((holder.object.as_ref()?.upgrade()?, holder.key.clone()))
    }
}

impl Drop for PropertyBinding {
    fn drop(&mut self) {
        let Some(table) = self.table.upgrade() else {
            return;
        };
        let mut index = table.borrow_mut();
        if let Some(constraints) = index.constraints.get_mut(&self.reference) {
            constraints.remove(&self.identity);
            if constraints.is_empty() {
                index.constraints.remove(&self.reference);
            }
        }
        if let Some(entry) = index.entries.get_mut(&self.reference) {
            entry.holders.remove(&self.identity);
            if entry.holders.is_empty() {
                index.entries.remove(&self.reference);
            }
        }
    }
}
