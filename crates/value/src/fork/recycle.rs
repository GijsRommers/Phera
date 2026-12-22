//! Reuse a private copy between requests, never between live VMs.
//!
//! The VM's weak registry is the only index while PHP runs. At recycle,
//! promote those weak handles before the roots disappear. After shutdown
//! every remaining owner must be accounted for by the prepared
//! graph. In particular a host retaining even a Weak handle forces a fresh
//! fork. No spare strong owners affect PHP reference counts or destructors.

use std::rc::{Rc, Weak};

use foldhash::HashMap;

use super::Fork;
use crate::{Destruction, Object, ObjectIds, PhpArray, Value};

/// Computed once when the snapshot is frozen. Slot numbers are object ids
/// minus one. An absent slot has no owners.
pub struct RecyclePlan {
    owners: Box<[usize]>,
    refill: Vec<usize>,
    native: Vec<usize>,
    attached: Vec<usize>,
    live: usize,
    arrays: Vec<Weak<PhpArray>>,
}

/// Detached from the old VM. Native state and reference cells never enter
/// the pool. Attachment lists are parked while the old maps are dropped.
pub struct PreparedGraph {
    ids: Rc<ObjectIds>,
    plan: Rc<RecyclePlan>,
    exclusive: bool,
    arrays: Vec<Rc<PhpArray>>,
    objects: Vec<Option<Rc<Object>>>,
    // Keep each list in its existing allocation across map teardown.
    #[allow(clippy::vec_box)]
    attachments: Vec<Box<crate::attachments::List>>,
}

impl RecyclePlan {
    pub(super) fn new(
        indexed: &[Option<Weak<Object>>],
        slots: &HashMap<usize, usize>,
        pure: &HashMap<usize, Weak<PhpArray>>,
        overflow: usize,
        arrays: &HashMap<usize, Rc<PhpArray>>,
    ) -> Option<Rc<Self>> {
        if overflow != 0 || slots.is_empty() {
            return None;
        }
        let mut plan = Self {
            owners: vec![0; indexed.len()].into_boxed_slice(),
            refill: Vec::new(),
            native: Vec::new(),
            attached: Vec::new(),
            live: slots.len(),
            arrays: Vec::new(),
        };
        let shared = |value: &Value| match value {
            Value::Array(a) => pure.contains_key(&(Rc::as_ptr(a) as usize)),
            Value::Object(_) | Value::Resource(_) | Value::Reference(_) => false,
            _ => true,
        };
        for (index, source) in indexed.iter().enumerate() {
            let Some(source) = source else { continue };
            let source = source.upgrade()?;
            if source.destruction() != Destruction::Never {
                return None;
            }
            plan.owners[index] += 1;
            if source.native.try_borrow().ok()?.is_some() {
                plan.native.push(index);
            }
            if source.has_attachments() {
                if !source.with_attachments(|list| {
                    list.iter()
                        .all(|entry| slots.contains_key(&entry.owner) && shared(&entry.value))
                }) {
                    return None;
                }
                plan.attached.push(index);
            }
            let props = source.properties.try_borrow().ok()?;
            // Retain direct edges in allocation order. Back edges, including
            // cycles, are cut at recycle and remapped through Fork as usual.
            if props.values().all(|v| shared(v) || matches!(v, Value::Object(child)
                if props.snapshot_inline() && slots.get(&child.address()).is_some_and(|&i| i > index)))
            {
                for value in props.values() {
                    if let Value::Object(child) = value {
                        plan.owners[slots[&child.address()]] += 1;
                    }
                }
            } else {
                plan.refill.push(index);
            }
        }
        // A Weak handle on a copied array follows the original allocation
        // only until its first write (Rc::make_mut dissociates it). Restrict
        // this to flat collections whose entire outgoing graph is accounted
        // for by dense object slots or immutable values.
        for (&address, array) in arrays {
            if Rc::as_ptr(array) as usize != address
                && Rc::strong_count(array) > 1
                && array.values().all(|v| {
                    shared(v)
                        || matches!(v, Value::Object(child)
                    if slots.contains_key(&child.address()))
                })
            {
                for value in array.values() {
                    if let Value::Object(child) = value {
                        plan.owners[slots[&child.address()]] += 1;
                    }
                }
                plan.arrays.push(Rc::downgrade(array));
            }
        }
        // Avoid a second traversal when most of the graph needs rebuilding.
        (plan.refill.len() + plan.native.len() < plan.live).then(|| Rc::new(plan))
    }

    /// Called only on terminal VM recycle, before ClassTable clears cycles.
    pub fn collect(
        self: &Rc<Self>,
        registry: &mut [Weak<Object>],
        ids: Rc<ObjectIds>,
        arrays: Vec<Weak<PhpArray>>,
    ) -> Option<PreparedGraph> {
        let registry = registry.get_mut(..self.owners.len())?;
        if arrays.len() != self.arrays.len() {
            return None;
        }
        let arrays = arrays
            .iter()
            .map(Weak::upgrade)
            .collect::<Option<Vec<_>>>()?;
        let mut objects = Vec::with_capacity(registry.len());
        for (slot, &owners) in registry.iter().zip(&self.owners) {
            if owners == 0 {
                objects.push(None);
                continue;
            }
            let obj = slot.upgrade()?;
            if !obj.intact.get()
                || obj.destruction() != Destruction::Never
                || !obj
                    .pool
                    .as_ref()
                    .is_some_and(|hold| Rc::ptr_eq(&hold.pool, &ids))
            {
                return None;
            }
            objects.push(Some(obj));
        }
        let mut attachments = Vec::with_capacity(self.attached.len());
        for &i in &self.attached {
            attachments.push(objects[i].as_ref()?.attachments.take()?);
        }
        for &i in &self.refill {
            *objects[i].as_ref()?.properties.try_borrow_mut().ok()? = Default::default();
        }
        for obj in objects.iter().flatten() {
            drop(obj.native.try_borrow_mut().ok()?.take());
        }
        for (slot, obj) in registry.iter_mut().zip(&objects) {
            if obj.is_some() {
                *slot = Weak::new();
            }
        }
        Some(PreparedGraph {
            ids,
            plan: self.clone(),
            exclusive: false,
            objects,
            attachments,
            arrays,
        })
    }
}

impl PreparedGraph {
    /// Check once, after dropping request roots and extension state. An
    /// outstanding weak observer must see its object die with the VM.
    pub fn seal(mut self) -> Option<Self> {
        self.exclusive = self.is_exclusive();
        self.exclusive.then_some(self)
    }

    fn is_exclusive(&self) -> bool {
        Rc::strong_count(&self.ids) == self.plan.live + 1
            && Rc::weak_count(&self.ids) == 0
            && self
                .arrays
                .iter()
                .all(|a| Rc::strong_count(a) == 1 && Rc::weak_count(a) == 0)
            && self
                .objects
                .iter()
                .zip(&self.plan.owners)
                .all(|(slot, &owners)| {
                    slot.as_ref().is_none_or(|obj| {
                        Rc::strong_count(obj) == owners
                            && Rc::weak_count(obj) == 0
                            && obj.intact.get()
                            && obj.native.try_borrow().is_ok_and(|n| n.is_none())
                    })
                })
    }
}

impl Fork<'_> {
    /// Record the identity, without retaining an extra owner during PHP.
    pub fn recycle_arrays(&self) -> Vec<Weak<PhpArray>> {
        let Some(plan) = self.layout.and_then(|l| l.recycle.as_ref()) else {
            return Vec::new();
        };
        plan.arrays
            .iter()
            .filter_map(|src| self.arrays.get(&(src.as_ptr() as usize)).map(Rc::downgrade))
            .collect()
    }

    /// Seed the existing identity table. A failed exclusivity check leaves
    /// the ordinary copier untouched and happens before any hook runs.
    pub fn reuse(&mut self, prepared: PreparedGraph) {
        let Some(layout) = self.layout else { return };
        let Some(plan) = &layout.recycle else { return };
        if !prepared.exclusive
            || !Rc::ptr_eq(&prepared.plan, plan)
            || !layout
                .indexed_objects
                .iter()
                .zip(&prepared.objects)
                .all(|(source, slot)| {
                    let Some(copy) = slot else { return true };
                    let Some(original) = source.as_ref().and_then(Weak::upgrade) else {
                        return false;
                    };
                    original.intact.get()
                        && original
                            .properties
                            .try_borrow()
                            .is_ok_and(|props| copy.properties.borrow().numeric_slots_match(&props))
                })
        {
            return;
        }
        prepared.ids.restart(&self.ids);
        self.ids = prepared.ids;
        self.object_copies = prepared.objects;
        for (src, array) in plan.arrays.iter().zip(prepared.arrays) {
            self.arrays.insert(src.as_ptr() as usize, array);
        }
        for (&i, list) in plan.attached.iter().zip(prepared.attachments) {
            self.object_copies[i]
                .as_ref()
                .unwrap()
                .attachments
                .set(Some(list));
        }
        for &i in &plan.refill {
            let source = layout.indexed_objects[i]
                .as_ref()
                .unwrap()
                .upgrade()
                .unwrap();
            let props = source.properties.borrow().fork_with(self);
            *self.object_copies[i]
                .as_ref()
                .unwrap()
                .properties
                .borrow_mut() = props;
        }
        for &i in &plan.native {
            let source = layout.indexed_objects[i]
                .as_ref()
                .unwrap()
                .upgrade()
                .unwrap();
            let copy = self.object_copies[i].as_ref().unwrap().clone();
            self.fill_native(&source, &copy);
        }
    }
}
