//! Objects in a fork: the same id and class, copied contents.
//!
//! ```php
//! class Node { public ?Node $next = null; function __destruct() {} }
//! $a = new Node; $a->next = new Node; $a->next->next = $a;   // a cycle
//! Phera\snapshot();
//! // in each fork: two new Node objects with ids #1 and #2, still a cycle,
//! // each destroyed at the end of that fork's request
//! ```
//!
//! A copy is made empty, registered under its original's address so that
//! every later path to the original finds it, and queued; filling it maps
//! its properties, its native state and the values `WeakMap`s keep on it.
//! A copy whose original waits for its destructor waits for it too: the
//! fork's request destroys its own copies. A weak handle follows its
//! object into the fork if the object is copied, and is dead otherwise.

use crate::{Shared, WeakValue};
use std::cell::{Cell, RefCell};

use super::Fork;
use crate::destruction::Destruction;
use crate::object::{Object, PoolHold};
use crate::weak_object::WeakObject;

impl Fork<'_> {
    /// The copy of an object, made empty and filled later.
    pub fn object(&mut self, original: &Shared<Object>) -> Shared<Object> {
        let address = Shared::as_ptr(original) as usize;
        let index = original.id.saturating_sub(1) as usize;
        let dense = self
            .layout
            .and_then(|layout| layout.indexed_objects.get(index))
            .and_then(Option::as_ref)
            .is_some_and(|source| source.as_ptr() == Shared::as_ptr(original));
        let existing = if dense {
            self.object_copies[index].as_ref()
        } else {
            self.objects.get(&address)
        };
        if let Some(copy) = existing {
            return copy.clone();
        }
        let copy = Shared::new(Object {
            id: original.id,
            class: original.class.clone(),
            properties: RefCell::new(crate::Properties::default()),
            native: RefCell::new(None),
            intact: Cell::new(false),
            of_snapshot: dense,
            destruction: Cell::new(Destruction::Never),
            attachments: Cell::new(None),
            pool: Some(PoolHold {
                pool: self.ids.clone(),
                id: original.id,
                incarnated: false,
            }),
        });
        copy.stand_as(original.destruction());
        if dense {
            self.object_copies[index] = Some(copy.clone());
        } else {
            self.objects.insert(address, copy.clone());
        }
        let original_identity = original.identity();
        if original_identity != address {
            self.identities.insert(original_identity, copy.identity());
        }
        self.unfilled_objects.push((original.clone(), copy.clone()));
        copy
    }

    /// The copy of the object at `address` in the original, if it was copied.
    pub fn copy_at(&self, address: usize) -> Option<Shared<Object>> {
        self.copy_by_address(address).cloned()
    }

    fn copy_by_address(&self, address: usize) -> Option<&Shared<Object>> {
        if let Some(index) = self
            .layout
            .and_then(|layout| layout.object_slots.get(&address))
        {
            return self.object_copies[*index].as_ref();
        }
        self.objects.get(&address)
    }

    pub(super) fn copies(&self) -> impl Iterator<Item = &Shared<Object>> {
        self.object_copies
            .iter()
            .flatten()
            .chain(self.objects.values())
    }

    /// A weak handle on the copy of the handle's object, or a dead handle
    /// when the object is gone.
    pub fn weak(&mut self, handle: &WeakObject) -> WeakObject {
        // A map may have thousands of keys already registered by strong
        // roots. Downgrade the dense copy without taking two strong handles.
        let (index, address) = handle.snapshot_slot();
        if let Some(Some(copy)) = self.object_copies.get(index)
            && self
                .layout
                .and_then(|l| l.indexed_objects[index].as_ref())
                .is_some_and(|source| source.as_ptr() == address)
        {
            return WeakObject::new(copy);
        }
        match handle.upgrade() {
            Some(object) => WeakObject::new(&self.object(&object)),
            None => WeakObject::default(),
        }
    }

    /// The identity of the copy of the object whose identity was
    /// `original`, if that object has been copied.
    pub fn identity(&self, original: usize) -> Option<usize> {
        self.copy_by_address(original)
            .map(|copy| copy.identity())
            .or_else(|| self.identities.get(&original).copied())
    }

    pub(super) fn fill_object(&mut self, original: &Shared<Object>, copy: &Shared<Object>) {
        let properties = original
            .properties
            .try_borrow()
            .map(|properties| properties.fork_with(self))
            .unwrap_or_default();
        *copy.properties.borrow_mut() = properties;
        self.fill_native(original, copy);
        if original.has_attachments() {
            self.unfilled_attachments
                .push((original.clone(), copy.clone()));
        }
    }

    pub(super) fn fill_native(&mut self, original: &Shared<Object>, copy: &Shared<Object>) {
        let native = match original.native.try_borrow() {
            Ok(native) => native.as_deref().map(|state| {
                crate::lazy_object::fork_storage(original, state, self)
                    .unwrap_or_else(|| self.native(original, state))
            }),
            Err(_) => {
                self.refuse(original, "its native state is in use");
                None
            }
        };
        if let Some(Some(native)) = native {
            *copy.native.borrow_mut() = Some(native);
        }
    }

    /// The values `WeakMap`s keep on `original`, under the copies of those
    /// maps. A value whose map was not copied belongs to a map no fork can
    /// reach, and is left out.
    pub(super) fn fill_attachments(&mut self, original: &Shared<Object>, copy: &Shared<Object>) {
        let attached: Vec<_> = original.with_attachments(|list| {
            list.iter()
                .map(|attached| (attached.owner, attached.slot, attached.value.clone()))
                .collect()
        });
        // The copy of a map keeps its entries in the same positions.
        for (owner, slot, value) in attached {
            if let Some(owner) = self.identity(owner) {
                let value = self.value(&value);
                copy.attach(owner, slot, value);
            }
        }
    }

    /// After a refusal: the copies are dropped without their destructors.
    pub(super) fn discard(&mut self) {
        for copy in self.copies() {
            copy.mark_destructed();
        }
        self.unfilled_objects.clear();
        self.unfilled_attachments.clear();
    }

    /// Every copy. A copy that only a weak handle reached is freed now (its
    /// original was not reachable from the snapshot's roots), without its
    /// destructor, which belongs to the request that made it.
    pub(super) fn into_copies(self) -> Vec<Shared<Object>> {
        let copies: Vec<Shared<Object>> = self
            .object_copies
            .into_iter()
            .flatten()
            .chain(self.objects.into_values())
            .collect();
        for copy in &copies {
            if Shared::strong_count(copy) == 1 {
                copy.mark_destructed();
            }
        }
        copies
            .into_iter()
            .filter(|copy| Shared::strong_count(copy) > 1)
            .collect()
    }

    /// Build the VM's weak registry indexed by id, so tracking a new
    /// object never replaces a live object at an unrelated slot.
    pub(super) fn into_weak_copies(self, tracked_slots: usize) -> Vec<WeakValue<Object>> {
        // A dense copy's place is its id, and one from an earlier request has
        // its handle there.
        let mut weak = self.registry;
        weak.resize_with(tracked_slots.max(self.object_copies.len()), WeakValue::new);
        for (slot, copy) in weak.iter_mut().zip(self.object_copies) {
            let Some(copy) = copy else { continue };
            if !is_owned(&copy) {
                *slot = WeakValue::new();
            } else if slot.as_ptr() != Shared::as_ptr(&copy) {
                *slot = Shared::downgrade(&copy);
            }
        }
        let mut overflow = Vec::new();
        for copy in self.objects.into_values() {
            if !is_owned(&copy) {
                continue;
            }
            let handle = Shared::downgrade(&copy);
            let index = copy.id.saturating_sub(1) as usize;
            if let Some(slot) = weak.get_mut(index)
                && slot.strong_count() == 0
            {
                *slot = handle;
            } else {
                overflow.push(handle);
            }
        }
        weak.extend(overflow);
        weak
    }
}

/// Whether a finished copy has another owner than the copier. One that only
/// a weak handle reached goes away without its destructor.
#[inline]
fn is_owned(copy: &Shared<Object>) -> bool {
    let owned = Shared::strong_count(copy) > 1;
    if owned {
        copy.intact.set(true);
    } else {
        copy.mark_destructed();
    }
    owned
}
