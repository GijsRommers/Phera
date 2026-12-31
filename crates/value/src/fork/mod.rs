//! Copying a request's values for a fork of a snapshot.
//!
//! ```php
//! $config = new Config(['debug' => false]);
//! $a = $config;                 // two variables, one object
//! $list = [&$counter, $config]; // a reference cell and the same object again
//! Phera\snapshot();             // every request forked from here gets its own
//!                               // Config, still shared by $a, $config and $list[1],
//!                               // and its own $counter cell
//! ```
//!
//! A fork must see exactly the graph the snapshot holds, and nothing it does
//! may reach the snapshot or another fork. So every object and every
//! reference cell reachable from the snapshot is copied once: a second
//! path to the same object leads to the same copy, which keeps sharing and
//! cycles as they were. A copy keeps its object's id (`spl_object_id`,
//! `var_dump`'s `#3`) and its class, which is immutable and shared.
//!
//! Strings are shared. An array is shared too (it is copy-on-write) unless
//! it holds an object or a reference somewhere inside, see [`arrays`].
//!
//! Copying never recurses over the data: an object or a cell is made empty
//! first and queued, and filled later, so a chain of a million objects is a
//! loop of a million steps, not a million stack frames. State that native
//! code keeps on an object (an `ArrayObject`'s storage, a closure's bound
//! variables) is copied by the class's own fork hook ([`NativeFork`]),
//! which may refuse: an open file cannot be in two requests.

mod arrays;
mod objects;
mod recycle;
use crate::{Shared, WeakValue};
pub use recycle::{PreparedGraph, RecyclePlan};

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::rc::Rc;

use foldhash::HashMap;
use smallvec::SmallVec;

use crate::PhpArray;
use crate::object::{Object, ObjectIds, Resource};
use crate::value::Value;

/// Copies the native state of objects of built-in classes; implemented by
/// the VM, which knows each class's fork hook.
pub trait NativeFork {
    /// A copy of `state`, the native state of `object`, with every value
    /// inside replaced through `fork`; or why this object cannot be copied.
    fn fork_native(
        &self,
        object: &Object,
        state: &dyn Any,
        fork: &mut Fork<'_>,
    ) -> Result<Box<dyn Any>, String>;

    /// Native bookkeeping may be rebuilt after the value graph has been
    /// copied. In that case the copied object starts with no native payload.
    fn fork_native_payload(
        &self,
        object: &Object,
        state: &dyn Any,
        fork: &mut Fork<'_>,
    ) -> Result<Option<Box<dyn Any>>, String> {
        self.fork_native(object, state, fork).map(Some)
    }

    /// Whether a request's copy of `state` can serve the next request when
    /// `object` is still intact: `state` never changes once it is made, or
    /// every write to it calls [`Object::note_native_write`]. Passes all it
    /// holds to `visit`, until something is refused.
    fn trace_kept(
        &self,
        _object: &Object,
        _state: &dyn Any,
        _visit: &mut dyn FnMut(Held<'_>) -> bool,
    ) -> bool {
        false
    }

    /// A copy of an open resource (a stream), or why it cannot be copied.
    fn fork_resource(&self, resource: &Resource, fork: &mut Fork<'_>) -> Result<Resource, String>;
}

/// Something that an object's native state holds.
pub enum Held<'a> {
    Value(&'a Value),
    /// Exactly one [`crate::WeakObject`].
    Weak(&'a crate::WeakObject),
}

/// Why a value could not be copied, and which one it was.
#[derive(Debug, Clone)]
pub struct Refusal {
    /// The class of the object (or the kind of the resource) refused.
    pub class: String,
    /// What makes it impossible, for the exception message.
    pub reason: String,
    /// The address of the refused object or resource in the original
    /// graph, so that the caller can find the path to it from a root.
    pub address: usize,
}

/// A PHP reference cell.
type Cell = Shared<RefCell<Value>>;

struct NativeCopy {
    _source: Rc<dyn Any>,
    copy: Rc<dyn Any>,
}

/// The graph layout observed while freezing a snapshot. It refers to the
/// frozen values, which must stay alive and unchanged while it is used.
pub struct SnapshotLayout {
    pub recycle: Option<Rc<RecyclePlan>>,
    // A weak handle prevents address reuse if a native hook visited an
    // array that was ultimately absent from the frozen graph.
    pure_arrays: HashMap<usize, WeakValue<PhpArray>>,
    /// Addresses indexed by PHP object id minus one. Untracked objects,
    /// including any with a conflicting id, use the usual address map.
    indexed_objects: Box<[Option<WeakValue<Object>>]>,
    object_slots: HashMap<usize, usize>,
    other_objects: usize,
    arrays: usize,
    references: usize,
    resources: usize,
    native_copies: usize,
}

fn reserved_map<K, V>(capacity: usize) -> HashMap<K, V> {
    sized_map(capacity, &Default::default())
}

/// The maps of one copier are keyed by addresses and share one hasher.
fn sized_map<K, V>(capacity: usize, hasher: &foldhash::fast::RandomState) -> HashMap<K, V> {
    HashMap::with_capacity_and_hasher(capacity, hasher.clone())
}

/// One copy in progress. Make it with [`Fork::new`], map each root with
/// [`Fork::value`], then call [`Fork::finish`].
pub struct Fork<'n> {
    pub(crate) ids: Rc<ObjectIds>,
    natives: &'n dyn NativeFork,
    layout: Option<&'n SnapshotLayout>,
    object_copies: Vec<Option<Shared<Object>>>,
    /// Copies of objects without a dense slot, by original address.
    pub(crate) objects: HashMap<usize, Shared<Object>>,
    /// The identity (see `Object::identity`) of each copy, by the identity
    /// of its original: `WeakMap` entries are tagged with identities.
    pub(crate) identities: HashMap<usize, usize>,
    references: HashMap<usize, Shared<RefCell<Value>>>,
    /// How many there were, once [`Fork::release_references`] let them go.
    references_made: usize,
    resources: HashMap<usize, Shared<Resource>>,
    pub(crate) arrays: HashMap<usize, Shared<crate::PhpArray>>,
    /// The marks of arrays that loops by reference walk, with their copies'.
    marks: SmallVec<[(u32, u32); 1]>,
    native_copies: Option<HashMap<(TypeId, usize), NativeCopy>>,
    /// Copies made but not filled yet.
    pub(crate) unfilled_objects: Vec<(Shared<Object>, Shared<Object>)>,
    unfilled_references: Vec<(Cell, Cell)>,
    /// Copies whose originals carry `WeakMap` values; filled once every
    /// map has its copy.
    pub(crate) unfilled_attachments: Vec<(Shared<Object>, Shared<Object>)>,
    /// Optional snapshot-wide set of `Shared<PhpArray>` addresses already proven
    /// transitively free of objects, references, and resources.
    pub(crate) pure_arrays: Option<&'n HashMap<usize, WeakValue<PhpArray>>>,
    refusal: Option<Refusal>,
    /// The VM's weak handles by id, from the graph that is used again.
    registry: Vec<WeakValue<Object>>,
}

impl<'n> Fork<'n> {
    /// A copy into a new id pool that starts where `ids` is: the same ids
    /// are taken, and the same ones are free for reuse.
    pub fn new(ids: &ObjectIds, natives: &'n dyn NativeFork) -> Self {
        Self::with_object_hint(ids, natives, 0)
    }

    /// Like [`Fork::new`], pre-sizing the temporary copier tables from the
    /// snapshot's tracked object count to avoid repeated rehashes during fork.
    pub fn with_object_hint(
        ids: &ObjectIds,
        natives: &'n dyn NativeFork,
        object_hint: usize,
    ) -> Self {
        Self::with_layout(ids, natives, object_hint, None)
    }

    /// Use the frozen graph's dense object slots and measured map sizes.
    pub fn with_layout(
        ids: &ObjectIds,
        natives: &'n dyn NativeFork,
        object_hint: usize,
        layout: Option<&'n SnapshotLayout>,
    ) -> Self {
        let objects = layout.map_or(0, |layout| layout.indexed_objects.len());
        Self::over(
            ids.fork(),
            vec![None; objects],
            natives,
            object_hint,
            layout,
        )
    }

    /// Like [`Fork::with_layout`], starting from the graph that an earlier
    /// request left, if there is one.
    pub fn reusing(
        ids: &ObjectIds,
        natives: &'n dyn NativeFork,
        object_hint: usize,
        layout: Option<&'n SnapshotLayout>,
        prepared: Option<PreparedGraph>,
    ) -> Self {
        match (layout, prepared) {
            (Some(kept), Some(mut prepared)) if prepared.serves(kept) => {
                let (ids, objects) = prepared.start(ids);
                let mut fork = Self::over(ids, objects, natives, object_hint, layout);
                fork.reuse(prepared, kept);
                fork
            }
            _ => Self::with_layout(ids, natives, object_hint, layout),
        }
    }

    fn over(
        ids: Rc<ObjectIds>,
        object_copies: Vec<Option<Shared<Object>>>,
        natives: &'n dyn NativeFork,
        object_hint: usize,
        layout: Option<&'n SnapshotLayout>,
    ) -> Self {
        let hasher = foldhash::fast::RandomState::default();
        Fork {
            ids,
            natives,
            layout,
            object_copies,
            objects: sized_map(
                layout.map_or(object_hint, |layout| layout.other_objects),
                &hasher,
            ),
            identities: sized_map(0, &hasher),
            references: sized_map(
                layout.map_or(object_hint / 4, |layout| layout.references),
                &hasher,
            ),
            references_made: 0,
            resources: sized_map(layout.map_or(0, |layout| layout.resources), &hasher),
            arrays: sized_map(
                layout.map_or(object_hint / 2, |layout| layout.arrays),
                &hasher,
            ),
            marks: SmallVec::new(),
            native_copies: None,
            unfilled_objects: Vec::with_capacity(object_hint),
            unfilled_references: Vec::new(),
            unfilled_attachments: Vec::new(),
            pure_arrays: layout.map(|layout| &layout.pure_arrays),
            refusal: None,
            registry: Vec::new(),
        }
    }

    /// Save the layout for future forks before releasing the strong handles
    /// held by the copier. Memo table sizes come from the graph just copied.
    pub fn snapshot_layout(&self, tracked_slots: usize) -> SnapshotLayout {
        let pure_arrays = self.pure_arrays_seen();
        // Keep the dense table bounded even if a boot left holes in a large
        // range of ids. The remaining objects still use pointer identity.
        let slots = tracked_slots.min(self.objects.len().saturating_mul(2));
        let mut indexed_objects: Box<[_]> = std::iter::repeat_with(|| None).take(slots).collect();
        let mut object_slots = reserved_map(self.objects.len().min(slots));
        let mut other_objects = 0;
        for copy in self
            .objects
            .values()
            .filter(|copy| Shared::strong_count(copy) > 1)
        {
            let index = copy.id.saturating_sub(1) as usize;
            if let Some(slot @ None) = indexed_objects.get_mut(index) {
                *slot = Some(Shared::downgrade(copy));
                object_slots.insert(copy.address(), index);
            } else {
                other_objects += 1;
            }
        }
        let recycle = RecyclePlan::new(
            &indexed_objects,
            &object_slots,
            &pure_arrays,
            other_objects,
            &self.arrays,
            self.natives,
        );
        SnapshotLayout {
            recycle,
            indexed_objects,
            object_slots,
            other_objects,
            references: self.references.len().max(self.references_made),
            resources: self.resources.len(),
            arrays: self.arrays.len().saturating_sub(pure_arrays.len()),
            native_copies: self.native_copies.as_ref().map_or(0, HashMap::len),
            pure_arrays,
        }
    }

    /// Whether `value` is guaranteed to share its storage unchanged in this
    /// fork (scalars, strings, or an array already proven transitively pure).
    #[inline]
    pub fn is_trivially_shared(&self, value: &Value) -> bool {
        match value {
            Value::Object(_) | Value::Reference(_) | Value::Resource(_) => false,
            Value::Array(array) => {
                let addr = Shared::as_ptr(array) as usize;
                self.pure_arrays
                    .is_some_and(|pure| pure.contains_key(&addr))
                    || self
                        .arrays
                        .get(&addr)
                        .is_some_and(|copy| Shared::ptr_eq(copy, array))
            }
            _ => true,
        }
    }

    /// The arrays of the copy that hold no object, reference or resource,
    /// also in nested arrays, by address: a fork of the copy shares them.
    ///
    /// Most are the original's own arrays. An array whose reference had no
    /// other owner is a new one, which holds the plain value:
    ///
    /// ```php
    /// foreach ($options as &$option) { $option = trim($option); }
    /// unset($option);      // each $options[...] is a reference of one owner
    /// ```
    fn pure_arrays_seen(&self) -> HashMap<usize, WeakValue<PhpArray>> {
        let mut known = HashMap::default();
        self.arrays
            .iter()
            .filter(|&(&address, copy)| {
                Shared::as_ptr(copy) as usize == address || arrays::is_pure(copy, &mut known, 0)
            })
            .map(|(_, copy)| (Shared::as_ptr(copy) as usize, Shared::downgrade(copy)))
            .collect()
    }

    /// What this copy allocated, by structure, in bytes (by capacity), for
    /// `phera serve` debug builds and tests: the copied objects with their
    /// property tables, the rebuilt arrays, the reference cells, and the
    /// copier's own maps from an original's address to its copy. The native
    /// state of built-in objects and what strings point to are not counted
    /// (strings are shared, not copied).
    pub fn footprint(&self) -> Vec<(&'static str, usize)> {
        use std::mem::size_of;
        let map = |entries: usize, entry: usize| entries * (entry + 1);
        let objects = self.copies().count() * Shared::<Object>::allocation_size()
            + self
                .copies()
                .map(|copy| {
                    copy.with_properties(crate::Properties::heap_bytes)
                        .unwrap_or(0)
                })
                .sum::<usize>();
        let arrays = self.arrays.len() * Shared::<crate::PhpArray>::allocation_size()
            + self
                .arrays
                .values()
                .map(|copy| copy.heap_bytes())
                .sum::<usize>();
        let references = self.references.len() * Shared::<RefCell<Value>>::allocation_size();
        let maps = self.object_copies.capacity() * size_of::<Option<Shared<Object>>>()
            + map(
                self.objects.capacity(),
                size_of::<(usize, Shared<Object>)>(),
            )
            + map(self.identities.capacity(), size_of::<(usize, usize)>())
            + map(self.references.capacity(), size_of::<(usize, Cell)>())
            + map(
                self.resources.capacity(),
                size_of::<(usize, Shared<Resource>)>(),
            )
            + map(
                self.arrays.capacity(),
                size_of::<(usize, Shared<crate::PhpArray>)>(),
            );
        vec![
            ("objects copied (with property tables)", objects),
            ("arrays rebuilt", arrays),
            ("reference cells", references),
            ("copier's address maps", maps),
        ]
    }

    /// The id pool of the copies.
    pub fn ids(&self) -> &Rc<ObjectIds> {
        &self.ids
    }

    /// Copy native backing shared by several PHP objects once for this fork.
    /// For example, two views of one XML document, and every node object of
    /// a DOM document, must keep sharing the fork's one copied tree. `copy`
    /// gets the fork, to copy the objects the backing refers to.
    pub fn shared_native<T: 'static>(
        &mut self,
        source: &Rc<T>,
        copy: impl FnOnce(&T, &mut Self) -> T,
    ) -> Rc<T> {
        let key = (TypeId::of::<T>(), Rc::as_ptr(source) as usize);
        if let Some(copied) = self
            .native_copies
            .as_ref()
            .and_then(|copies| copies.get(&key))
            && let Ok(value) = copied.copy.clone().downcast::<T>()
        {
            return value;
        }
        let value = Rc::new(copy(source, self));
        let capacity = self.layout.map_or(0, |layout| layout.native_copies);
        let copies = self
            .native_copies
            .get_or_insert_with(|| reserved_map(capacity));
        copies.insert(
            key,
            NativeCopy {
                _source: source.clone(),
                copy: value.clone(),
            },
        );
        value
    }

    /// The copy of a value. Scalars and strings are themselves.
    pub fn value(&mut self, value: &Value) -> Value {
        match value {
            Value::Array(array) => Value::Array(self.array(array)),
            Value::Object(object) => Value::Object(self.object(object)),
            Value::Reference(cell) => Value::Reference(self.reference(cell)),
            Value::Resource(resource) => Value::Resource(self.resource(resource)),
            other => other.clone(),
        }
    }

    /// The copy of a resource: a closed one is shared (it can no longer
    /// change), an open one is copied by its extension, once.
    pub fn resource(&mut self, resource: &Shared<Resource>) -> Shared<Resource> {
        if resource.is_closed() {
            return resource.clone();
        }
        let address = Shared::as_ptr(resource) as usize;
        if let Some(copy) = self.resources.get(&address) {
            return copy.clone();
        }
        let natives = self.natives;
        let copy = match natives.fork_resource(resource, self) {
            Ok(copy) => Shared::new(copy),
            Err(reason) => {
                self.refuse_address(address, resource.kind, reason);
                resource.clone()
            }
        };
        self.resources.insert(address, copy.clone());
        copy
    }

    /// The copy of a reference cell, made empty and filled later.
    pub fn reference(&mut self, cell: &Shared<RefCell<Value>>) -> Shared<RefCell<Value>> {
        let address = Shared::as_ptr(cell) as usize;
        if let Some(copy) = self.references.get(&address) {
            return copy.clone();
        }
        let copy = Shared::new(RefCell::new(Value::Null));
        crate::array::copy_ahead(cell, &copy);
        self.references.insert(address, copy.clone());
        self.unfilled_references.push((cell.clone(), copy.clone()));
        copy
    }

    /// Lets go of the copied reference cells once everything has its copy:
    /// each then has the owners that the graph gives it, and no other.
    pub fn release_references(&mut self) {
        debug_assert!(self.unfilled_references.is_empty());
        self.references_made = std::mem::take(&mut self.references).len();
    }

    /// Records that a value cannot be copied. The first refusal is the one
    /// reported; copying goes on so that the caller can drop the copy.
    pub fn refuse(&mut self, object: &Object, reason: impl Into<String>) {
        self.refuse_address(
            std::ptr::from_ref(object) as usize,
            object.class.name(),
            reason,
        );
    }

    /// Records that a part of the request's state that is not a value
    /// (an iterator in the middle of a loop, for example) cannot be copied.
    pub fn refuse_state(&mut self, what: &str, reason: impl Into<String>) {
        self.refuse_address(0, what, reason);
    }

    fn refuse_address(&mut self, address: usize, class: &str, reason: impl Into<String>) {
        self.refusal.get_or_insert_with(|| Refusal {
            class: class.to_owned(),
            reason: reason.into(),
            address,
        });
    }

    /// Fills every copy made so far, and every copy that filling makes.
    /// Returns the copies of all objects, or the first refusal.
    pub fn finish(mut self) -> Result<Vec<Shared<Object>>, Refusal> {
        self.drain();
        if let Some(refusal) = self.refusal.take() {
            self.discard();
            return Err(refusal);
        }
        Ok(self.into_copies())
    }

    /// Like [`Fork::finish`], returning weak handles directly in one pass so
    /// the caller avoids allocating intermediate `Vec<Shared<Object>>` buffers.
    pub fn finish_weak(mut self, tracked_slots: usize) -> Result<Vec<WeakValue<Object>>, Refusal> {
        self.drain();
        if let Some(refusal) = self.refusal.take() {
            self.discard();
            return Err(refusal);
        }
        Ok(self.into_weak_copies(tracked_slots))
    }

    /// Fills every copy made so far, and every copy that filling makes, so
    /// that [`Fork::identity`] knows every object reachable from the values
    /// mapped so far.
    pub fn drain(&mut self) {
        loop {
            if let Some((original, copy)) = self.unfilled_objects.pop() {
                self.fill_object(&original, &copy);
            } else if let Some((original, copy)) = self.unfilled_references.pop() {
                let inner = original.try_borrow().map(|value| value.clone());
                let inner = inner.unwrap_or_default();
                let inner = self.value(&inner);
                *copy.borrow_mut() = inner;
            } else if let Some((original, copy)) = self.unfilled_attachments.pop() {
                self.fill_attachments(&original, &copy);
            } else {
                break;
            }
        }
    }

    /// The native state of `object` copied through its class's hook.
    pub(crate) fn native(&mut self, object: &Object, state: &dyn Any) -> Option<Box<dyn Any>> {
        // A copy of the shared reference, so that the fork can be lent out.
        let natives = self.natives;
        match natives.fork_native_payload(object, state, self) {
            Ok(copy) => copy,
            Err(reason) => {
                self.refuse(object, reason);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests;
