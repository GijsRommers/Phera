//! Reuse a request's private copy of the snapshot for the next request.
//!
//! ```php
//! $app = new App(new Router(ROUTES), new Config('prod'));   // 1000 objects
//! Phera\snapshot();
//! $app->requests++;      // one request changes one of them
//! ```
//!
//! While PHP runs, a copy is made of ordinary objects and nothing here
//! takes part. When the request is over, every object it did not change
//! still equals its original, so the next request needs only the changed
//! ones made anew. An object knows whether it was written to
//! (`Object::intact`), which is all the bookkeeping PHP code pays for.
//!
//! The snapshot's graph is planned once, as dense nodes: one for each
//! object, by its id, then one for each array that is copied and can be
//! verified on its own (see [`RecyclePlan::new`]). A node whose contents
//! can stay lists its edges to other nodes. At the end of a request:
//!
//! 1. [`RecyclePlan::collect`] takes the nodes out of the ending request.
//!    A changed object is emptied, but keeps its allocation: an unchanged
//!    object that refers to it goes on referring to the right one.
//! 2. The VM drops everything else the request had.
//! 3. [`PreparedGraph::seal`] compares the owners each node has with the
//!    edges that are left. One owner more, or one weak handle, means that
//!    something outlived the request, and then the graph is not used again.
//! 4. [`Fork::reuse`] gives the graph to the next request and fills the
//!    emptied objects from the originals.

use crate::{Shared, WeakValue};
use std::rc::Rc;

use foldhash::{HashMap, HashMapExt};

use super::{Fork, Held, NativeFork, SnapshotLayout};
use crate::properties::Number;
use crate::{Destruction, Object, ObjectIds, PhpArray, Value};

/// An object's contents may stay when it was not written to.
const KEEPS: u8 = 1;
/// It has declared slots that a fast numeric write can change without
/// clearing `Object::intact`.
const NUMERIC: u8 = 2;
/// It has the native state that the snapshot's object has.
const NATIVE: u8 = 4;
/// `WeakMap`s keep values on it.
const ATTACHED: u8 = 8;
/// The slot is an object of the snapshot.
const PRESENT: u8 = 16;

/// A registry that one large request made longer than this, and than four
/// times what the snapshot needs, gives the rest back.
const SPARE_HANDLES: usize = 1024;

/// Nested arrays deeper than this are copied for each request.
const MAX_DEPTH: usize = 64;

/// The part of one node in [`RecyclePlan::edges`].
#[derive(Clone, Copy, Default)]
struct Span {
    start: u32,
    end: u32,
}

/// An array that belongs to one container, which is where to find it when
/// its owners are checked.
#[derive(Clone, Copy)]
struct Inner {
    /// A node, or `NESTED` plus the position in `RecyclePlan::inner` of the
    /// array that holds this one.
    holder: u32,
    /// The position in an array, the slot of an object, or `OTHERS`.
    position: u32,
}

const NESTED: u32 = 1 << 31;
/// The position of an object's table of undeclared properties.
const OTHERS: u32 = u32::MAX;

/// Computed once when the snapshot is frozen. An object's node is its id
/// minus one; the arrays' nodes follow the objects'.
pub struct RecyclePlan {
    flags: Box<[u8]>,
    /// The numbers of the `NUMERIC` objects, by object in `number_spans`.
    numbers: Box<[Number]>,
    number_spans: Box<[Span]>,
    /// By node, for objects and then arrays.
    spans: Box<[Span]>,
    /// The nodes that each node refers to, once for each reference.
    edges: Box<[u32]>,
    /// How many edges lead to each node when every node keeps its contents.
    owners: Box<[u32]>,
    /// The arrays with a node, in the frozen graph.
    arrays: Box<[WeakValue<PhpArray>]>,
    /// Arrays without a node, each after its holder.
    inner: Box<[Inner]>,
    /// Objects whose class has a destructor, with where they stand.
    destructors: Box<[(u32, Destruction)]>,
    /// Objects whose identity is not their address.
    identities: Box<[u32]>,
    /// The objects that keep attached values, and the maps' objects.
    attached: Box<[(u32, u32)]>,
    /// The maps' objects of `attached`, once each.
    maps: Box<[u32]>,
    /// The kept native states with weak handles, by their object, and the
    /// objects those handles are on.
    watchers: Box<[Watcher]>,
    watched: Box<[u32]>,
    /// How many weak handles each object has between two requests: those of
    /// `watched` and the registry's.
    observers: Box<[u32]>,
}

struct Watcher {
    holder: u32,
    targets: Span,
}

/// Detached from the VM it was made for, and complete again once
/// [`Fork::reuse`] has filled `emptied`.
pub struct PreparedGraph {
    ids: Rc<ObjectIds>,
    plan: Rc<RecyclePlan>,
    exclusive: bool,
    objects: Vec<Option<Shared<Object>>>,
    arrays: Vec<Option<Shared<PhpArray>>>,
    /// The objects in `objects` without contents.
    emptied: Vec<u32>,
    /// The edges left to each node.
    owners: Vec<u32>,
    /// The weak handles left on each object, and on `ids` in all.
    observers: Vec<u32>,
    id_observers: usize,
    /// The VM's weak handles by id, for the next VM.
    registry: Vec<WeakValue<Object>>,
    /// Parked while the old maps are dropped, which detach their values.
    /// Keep each list in its existing allocation.
    #[allow(clippy::vec_box)]
    attachments: Vec<(u32, Box<crate::attachments::List>)>,
}

/// What a plan has found out about the arrays of the frozen graph.
struct Arrays<'a> {
    pure: &'a HashMap<usize, WeakValue<PhpArray>>,
    /// The frozen arrays that a fork copies, with one handle in the map.
    copied: HashMap<usize, Shared<PhpArray>>,
    /// Whether an array's contents can stay, by address.
    keeps: HashMap<usize, bool>,
    /// The nodes of arrays, by address.
    nodes: HashMap<usize, u32>,
}

impl Arrays<'_> {
    /// Whether every fork shares this array with the snapshot.
    fn is_shared(&self, array: &Shared<PhpArray>) -> bool {
        let address = Shared::as_ptr(array) as usize;
        self.pure.contains_key(&address) || !self.copied.contains_key(&address)
    }

    /// Whether `value` can stay in a container that no one wrote to.
    fn value_keeps(&mut self, value: &Value, slots: &HashMap<usize, usize>, depth: usize) -> bool {
        match value {
            Value::Object(object) => slots.contains_key(&object.address()),
            Value::Reference(_) | Value::Resource(_) => false,
            Value::Array(array) => self.array_keeps(array, slots, depth),
            _ => true,
        }
    }

    fn array_keeps(
        &mut self,
        array: &Shared<PhpArray>,
        slots: &HashMap<usize, usize>,
        depth: usize,
    ) -> bool {
        let address = Shared::as_ptr(array) as usize;
        if let Some(&known) = self.keeps.get(&address) {
            return known;
        }
        if depth > MAX_DEPTH {
            return false;
        }
        if self.pure.contains_key(&address) {
            return true;
        }
        // An array the copier never saw belongs to a slab that every fork
        // shares, unless something in it says otherwise.
        let copied = self.copied.contains_key(&address);
        let keeps = array.values().all(|value| {
            (copied || !matches!(value, Value::Object(_)))
                && self.value_keeps(value, slots, depth + 1)
        });
        self.keeps.insert(address, keeps);
        keeps
    }
}

/// Lists the edges and the nodeless arrays of the nodes.
struct Edges<'a> {
    arrays: Arrays<'a>,
    slots: &'a HashMap<usize, usize>,
    edges: Vec<u32>,
    inner: Vec<Inner>,
}

impl Edges<'_> {
    /// Records what a container at `holder` refers to at `position`. A
    /// container's own nodeless arrays come after all of its values.
    fn value(&mut self, value: &Value, holder: u32, position: u32) {
        match value {
            Value::Object(object) => self.edges.push(self.slots[&object.address()] as u32),
            Value::Array(array) => self.array(array, holder, position),
            _ => {}
        }
    }

    fn array(&mut self, array: &Shared<PhpArray>, holder: u32, position: u32) {
        if self.arrays.is_shared(array) {
            return;
        }
        let address = Shared::as_ptr(array) as usize;
        if let Some(&node) = self.arrays.nodes.get(&address) {
            self.edges.push(node);
            return;
        }
        let holder_of_nested = NESTED + self.inner.len() as u32;
        self.inner.push(Inner { holder, position });
        self.contents(array, holder_of_nested);
    }

    fn contents(&mut self, array: &Shared<PhpArray>, holder: u32) {
        let mut position = array.first_position();
        while let Some(at) = position {
            if let Some(value) = array.value_at(at) {
                self.value(value, holder, at as u32);
            }
            position = array.next_position(at);
        }
    }
}

impl RecyclePlan {
    /// Whether object `id` stays from one request to the next when no request
    /// writes to it. For tests: a script cannot tell.
    pub fn keeps(&self, id: u32) -> bool {
        self.flags
            .get(id.wrapping_sub(1) as usize)
            .is_some_and(|flags| flags & KEEPS != 0)
    }

    /// The plan of a graph that was just frozen; `None` when it has no
    /// object, or objects that cannot be found by their id.
    ///
    /// An array of the graph gets a node when it has several owners or its
    /// owner is not kept: it is then found by a weak handle, which follows
    /// it only until its first write (`Shared::make_mut` leaves the handle
    /// behind). An array with one owner that is kept needs neither: writing
    /// to it goes through its owner, which is then no longer intact.
    pub(super) fn new(
        indexed: &[Option<WeakValue<Object>>],
        slots: &HashMap<usize, usize>,
        pure: &HashMap<usize, WeakValue<PhpArray>>,
        overflow: usize,
        copies: &HashMap<usize, Shared<PhpArray>>,
        natives: &dyn NativeFork,
    ) -> Option<Rc<Self>> {
        let objects = indexed.len();
        if overflow != 0 || slots.is_empty() || objects + copies.len() >= NESTED as usize {
            return None;
        }
        let sources: Vec<Option<Shared<Object>>> = indexed
            .iter()
            .map(|slot| slot.as_ref().and_then(WeakValue::upgrade))
            .collect();
        let mut arrays = Arrays {
            pure,
            copied: copies
                .values()
                .map(|copy| (Shared::as_ptr(copy) as usize, copy.clone()))
                .filter(|(address, _)| !pure.contains_key(address))
                .collect(),
            keeps: HashMap::new(),
            nodes: HashMap::new(),
        };
        let mut flags = vec![0u8; objects].into_boxed_slice();
        let mut destructors = Vec::new();
        let mut identities = Vec::new();
        let mut attached = Vec::new();
        let mut numbers = Vec::new();
        let mut number_spans = vec![Span::default(); objects].into_boxed_slice();
        let mut native_arrays = foldhash::HashSet::default();
        for (index, source) in sources.iter().enumerate() {
            let Some(source) = source else { continue };
            flags[index] = PRESENT;
            if source.destruction() != Destruction::Never {
                destructors.push((index as u32, source.destruction()));
            }
            if source.identity() != source.address() {
                identities.push(index as u32);
            }
            let Ok(props) = source.properties.try_borrow() else {
                continue;
            };
            let mut keeps = props.has_plain_slots()
                && props
                    .values()
                    .all(|value| arrays.value_keeps(value, slots, 0));
            let native = source.native.try_borrow().ok()?;
            if let Some(state) = native.as_deref() {
                keeps = keeps
                    && natives.trace_kept(source, state, &mut |held| match held {
                        Held::Value(value) => {
                            if let Value::Array(array) = value {
                                native_arrays.insert(Shared::as_ptr(array) as usize);
                            }
                            arrays.value_keeps(value, slots, 0)
                        }
                        Held::Weak(handle) => match handle.upgrade() {
                            Some(object) => slots.contains_key(&object.address()),
                            None => handle.is_empty(),
                        },
                    });
                flags[index] |= NATIVE;
            }
            if source.has_attachments() {
                flags[index] |= ATTACHED;
                source.with_attachments(|list| {
                    for entry in list {
                        let owner = slots.get(&entry.owner);
                        keeps = keeps
                            && owner.is_some()
                            && match &entry.value {
                                Value::Array(array) => arrays.is_shared(array),
                                Value::Object(object) => slots.contains_key(&object.address()),
                                Value::Reference(_) | Value::Resource(_) => false,
                                _ => true,
                            };
                        if let Some(&owner) = owner {
                            attached.push((index as u32, owner as u32));
                        }
                    }
                });
            }
            if keeps {
                flags[index] |= KEEPS;
                let start = numbers.len() as u32;
                numbers.extend(props.numbers());
                let end = numbers.len() as u32;
                if start != end {
                    flags[index] |= NUMERIC;
                    number_spans[index] = Span { start, end };
                }
            }
        }
        // Which copied arrays belong to one container that is kept.
        let addresses: Vec<usize> = arrays.copied.keys().copied().collect();
        for address in &addresses {
            let array = arrays.copied[address].clone();
            arrays.array_keeps(&array, slots, 0);
        }
        let mut contained = foldhash::HashSet::default();
        let mut contain = |value: &Value| {
            if let Value::Array(array) = value {
                contained.insert(Shared::as_ptr(array) as usize);
            }
        };
        for (source, flags) in sources.iter().zip(&flags) {
            if let Some(source) = source
                && flags & KEEPS != 0
            {
                let props = source.properties.try_borrow().ok()?;
                props.slot_values().for_each(|(_, value)| contain(value));
                if let Some(others) = props.others_rc() {
                    contain(&Value::Array(others.clone()));
                }
            }
        }
        for (address, array) in &arrays.copied {
            if arrays.keeps.get(address) == Some(&true) {
                array.values().for_each(&mut contain);
            }
        }
        let mut noded = Vec::new();
        for address in addresses {
            // One handle is the copier's and one is `copied`'s.
            let owners = Shared::strong_count(&arrays.copied[&address]) - 2;
            if arrays.keeps[&address]
                && (owners > 1 || !contained.contains(&address) || native_arrays.contains(&address))
            {
                arrays.nodes.insert(address, (objects + noded.len()) as u32);
                noded.push(arrays.copied[&address].clone());
            }
        }
        // The edges, now that every array is known to have a node or not.
        let mut list = Edges {
            arrays,
            slots,
            edges: Vec::new(),
            inner: Vec::new(),
        };
        let mut spans = Vec::with_capacity(objects + noded.len());
        let mut watchers = Vec::new();
        let mut watched: Vec<u32> = Vec::new();
        for (index, source) in sources.iter().enumerate() {
            let start = list.edges.len() as u32;
            if let Some(source) = source
                && flags[index] & KEEPS != 0
            {
                let holder = index as u32;
                let props = source.properties.try_borrow().ok()?;
                for (slot, value) in props.slot_values() {
                    list.value(value, holder, slot as u32);
                }
                if let Some(others) = props.others_rc() {
                    list.array(others, holder, OTHERS);
                }
                if let Some(state) = source.native.try_borrow().ok()?.as_deref() {
                    // Its arrays have nodes, so the position is not used.
                    let from = watched.len() as u32;
                    natives.trace_kept(source, state, &mut |held| {
                        match held {
                            Held::Value(value) => list.value(value, holder, 0),
                            Held::Weak(handle) => watched.extend(
                                handle
                                    .upgrade()
                                    .map(|object| slots[&object.address()] as u32),
                            ),
                        }
                        true
                    });
                    let end = watched.len() as u32;
                    if from != end {
                        let targets = Span { start: from, end };
                        watchers.push(Watcher { holder, targets });
                    }
                }
                source.with_attachments(|attached| {
                    for entry in attached {
                        list.value(&entry.value, holder, 0);
                    }
                });
            }
            spans.push(Span {
                start,
                end: list.edges.len() as u32,
            });
        }
        for (index, array) in noded.iter().enumerate() {
            let start = list.edges.len() as u32;
            list.contents(array, (objects + index) as u32);
            spans.push(Span {
                start,
                end: list.edges.len() as u32,
            });
        }
        let mut owners = vec![0u32; spans.len()].into_boxed_slice();
        for &edge in &list.edges {
            owners[edge as usize] += 1;
        }
        let mut observers = vec![1u32; objects].into_boxed_slice();
        for &target in &watched {
            observers[target as usize] += 1;
        }
        let mut maps: Vec<u32> = attached.iter().map(|&(_, map)| map).collect();
        maps.sort_unstable();
        maps.dedup();
        Some(Rc::new(Self {
            flags,
            numbers: numbers.into(),
            number_spans,
            spans: spans.into(),
            edges: list.edges.into(),
            owners,
            arrays: noded.iter().map(Shared::downgrade).collect(),
            inner: list.inner.into(),
            destructors: destructors.into(),
            identities: identities.into(),
            attached: attached.into(),
            maps: maps.into(),
            watchers: watchers.into(),
            watched: watched.into(),
            observers,
        }))
    }

    /// Takes the graph out of a request that is over, before anything of
    /// the VM is dropped. What is taken goes from the registry, so that the
    /// VM's end does not empty it.
    pub fn collect(
        self: &Rc<Self>,
        registry: &mut Vec<WeakValue<Object>>,
        ids: Rc<ObjectIds>,
        arrays: Vec<WeakValue<PhpArray>>,
    ) -> Option<PreparedGraph> {
        if registry.len() < self.flags.len() || arrays.len() != self.arrays.len() {
            return None;
        }
        // The next VM gets the registry with its allocation, and this one
        // only the handles on objects that the request made.
        let own = registry.split_off(self.flags.len());
        let mut kept = std::mem::replace(registry, own);
        if kept.capacity() > 4 * (kept.len() + SPARE_HANDLES) {
            kept.shrink_to_fit();
        }
        let own = registry;
        let mut is_whole = true;
        let mut emptied = Vec::new();
        let mut owners = self.owners.to_vec();
        // One pass, since most objects need nothing but this look at them.
        let slots = kept.iter_mut().zip(&self.flags).enumerate();
        let objects: Vec<_> = slots
            .map(|(index, (slot, &flags))| {
                let object = slot.upgrade();
                let Some(object) = object.filter(|object| object.is_copy_in(&ids)) else {
                    self.forget_edges(index, &mut owners);
                    is_whole &= flags & PRESENT == 0;
                    let other = std::mem::take(slot);
                    if other.strong_count() != 0 {
                        own.push(other);
                    }
                    return None;
                };
                object.destruction.set(Destruction::Never);
                if !self.is_unchanged(&object, index, flags) {
                    self.forget_edges(index, &mut owners);
                    emptied.push(index as u32);
                }
                Some(object)
            })
            .collect();
        let mut observers = self.observers.to_vec();
        let mut id_observers = self.watched.len();
        for Watcher { holder, targets } in &self.watchers {
            let targets = &self.watched[targets.start as usize..targets.end as usize];
            if objects[*holder as usize].is_some()
                && let Err(place) = emptied.binary_search(holder)
            {
                // A handle on an object that is made anew must be, too.
                if is_whole || targets.iter().all(|&at| objects[at as usize].is_some()) {
                    continue;
                }
                self.forget_edges(*holder as usize, &mut owners);
                emptied.insert(place, *holder);
            }
            id_observers -= targets.len();
            for &target in targets {
                observers[target as usize] -= 1;
            }
        }
        let arrays: Vec<_> = arrays.iter().map(WeakValue::upgrade).collect();
        for (index, array) in arrays.iter().enumerate() {
            if array.is_none() {
                self.forget_edges(self.flags.len() + index, &mut owners);
            }
        }
        let mut graph = PreparedGraph {
            ids,
            plan: self.clone(),
            exclusive: false,
            objects,
            arrays,
            emptied,
            owners,
            observers,
            id_observers,
            registry: kept,
            attachments: Vec::new(),
        };
        graph.empty_changed()?;
        Some(graph)
    }

    /// Whether an object still has the contents its request started with.
    #[inline]
    fn is_unchanged(&self, object: &Object, index: usize, flags: u8) -> bool {
        flags & KEEPS != 0
            && object.intact.get()
            && object
                .native
                .try_borrow()
                .is_ok_and(|native| native.is_some() == (flags & NATIVE != 0))
            && (flags & NUMERIC == 0 || {
                let Span { start, end } = self.number_spans[index];
                let numbers = &self.numbers[start as usize..end as usize];
                object
                    .properties
                    .try_borrow()
                    .is_ok_and(|properties| properties.has_numbers(numbers))
            })
    }

    fn forget_edges(&self, node: usize, owners: &mut [u32]) {
        let Span { start, end } = self.spans[node];
        for &edge in &self.edges[start as usize..end as usize] {
            owners[edge as usize] -= 1;
        }
    }
}

impl Object {
    /// Whether this is the copy of a snapshot's object in the request of
    /// `ids`. An object of the request can have the id of one that is gone.
    #[inline]
    fn is_copy_in(&self, ids: &Rc<ObjectIds>) -> bool {
        self.of_snapshot
            && self
                .pool
                .as_ref()
                .is_some_and(|hold| Rc::ptr_eq(&hold.pool, ids))
    }
}

impl PreparedGraph {
    fn empty_changed(&mut self) -> Option<()> {
        // A map that is gone took its values with it.
        let is_gone = |map: u32| self.objects[map as usize].is_none();
        if self.plan.maps.iter().any(|&map| is_gone(map))
            && self.plan.attached.iter().any(|&(key, map)| {
                is_gone(map)
                    && self.objects[key as usize].is_some()
                    && self.emptied.binary_search(&key).is_err()
            })
        {
            return None;
        }
        // The state of a map takes its values from their keys when it goes.
        // Those of a key that stays are parked meanwhile.
        let is_emptied = |object: u32| self.emptied.binary_search(&object).is_ok();
        if self.plan.maps.iter().any(|&map| is_emptied(map)) {
            for &(key, map) in &self.plan.attached {
                if let Some(object) = &self.objects[key as usize]
                    && is_emptied(map)
                    && !is_emptied(key)
                    && let Some(list) = object.attachments.take()
                {
                    self.attachments.push((key, list));
                }
            }
        }
        for &index in &self.emptied {
            let object = self.objects[index as usize].as_ref()?;
            let properties = object.properties.try_borrow_mut().ok()?.take_all();
            let native = object.native.try_borrow_mut().ok()?.take();
            drop(object.attachments.take());
            drop((properties, native));
            object.intact.set(true);
        }
        Some(())
    }

    /// Whether this can be the start of a fork of that snapshot.
    pub(super) fn serves(&self, layout: &SnapshotLayout) -> bool {
        self.exclusive
            && layout
                .recycle
                .as_ref()
                .is_some_and(|plan| Rc::ptr_eq(&self.plan, plan))
    }

    /// The ids, which start again where the snapshot's are, and the objects.
    pub(super) fn start(
        &mut self,
        ids: &ObjectIds,
    ) -> (Rc<ObjectIds>, Vec<Option<Shared<Object>>>) {
        self.ids.restart(ids);
        (self.ids.clone(), std::mem::take(&mut self.objects))
    }

    /// Check once, after dropping request roots and extension state. An
    /// outstanding weak observer must see its object die with the VM.
    pub fn seal(mut self) -> Option<Self> {
        self.exclusive = self.is_exclusive();
        self.exclusive.then_some(self)
    }

    fn is_exclusive(&self) -> bool {
        let live = self.objects.iter().flatten().count();
        let (objects, arrays) = self.owners.split_at(self.objects.len());
        Rc::strong_count(&self.ids) == live + 1
            && Rc::weak_count(&self.ids) == self.id_observers
            && self.objects.iter().zip(objects).zip(&self.observers).all(
                |((slot, &owners), &observers)| {
                    slot.as_ref().is_none_or(|object| {
                        Shared::strong_count(object) == owners as usize + 1
                            && Shared::weak_count(object) == observers as usize
                            && object.intact.get()
                    })
                },
            )
            && self.arrays.iter().zip(arrays).all(|(slot, &owners)| {
                slot.as_ref().is_none_or(|array| {
                    Shared::strong_count(array) == owners as usize + 1
                        && Shared::weak_count(array) == 0
                })
            })
            && self.inner_arrays_are_exclusive()
    }

    /// Every array without a node has its container as its only owner.
    fn inner_arrays_are_exclusive(&self) -> bool {
        let mut found: Vec<Option<Shared<PhpArray>>> = Vec::with_capacity(self.plan.inner.len());
        for &Inner { holder, position } in &self.plan.inner {
            let array = if holder >= NESTED {
                match &found[(holder - NESTED) as usize] {
                    Some(array) => nested_array(array, position),
                    None => None,
                }
            } else if let Some(array) = (holder as usize).checked_sub(self.objects.len()) {
                match &self.arrays[array] {
                    Some(array) => nested_array(array, position),
                    None => None,
                }
            } else {
                let object = &self.objects[holder as usize];
                object.as_ref().and_then(|object| {
                    let props = object.properties.try_borrow().ok()?;
                    if position == OTHERS {
                        return props.others_rc().cloned();
                    }
                    match props.slot(position as usize)? {
                        Value::Array(array) => Some(array.clone()),
                        _ => None,
                    }
                })
            };
            // One handle is the container's and one is `array`. A changed
            // container is empty.
            if array.as_ref().is_some_and(|array| {
                Shared::strong_count(array) != 2 || Shared::weak_count(array) != 0
            }) {
                return false;
            }
            found.push(array);
        }
        true
    }
}

fn nested_array(array: &PhpArray, position: u32) -> Option<Shared<PhpArray>> {
    match array.value_at(position as usize)? {
        Value::Array(array) => Some(array.clone()),
        _ => None,
    }
}

impl Drop for PreparedGraph {
    /// The objects refer to each other, so one that is not used again is
    /// taken apart, as a VM does with its objects.
    fn drop(&mut self) {
        for object in self.objects.iter().flatten() {
            object.destruction.set(Destruction::Never);
            if let Ok(mut properties) = object.properties.try_borrow_mut() {
                let properties = properties.take_all();
                drop(properties);
            }
            drop(object.attachments.take());
            let native = object
                .native
                .try_borrow_mut()
                .map(|mut native| native.take());
            drop(native);
        }
    }
}

impl Fork<'_> {
    /// Weak handles on this copy's arrays that have a node, which add no
    /// owner while PHP runs.
    pub fn recycle_arrays(&self) -> Vec<WeakValue<PhpArray>> {
        let Some(plan) = self.layout.and_then(|l| l.recycle.as_ref()) else {
            return Vec::new();
        };
        plan.arrays
            .iter()
            .map(|source| {
                self.arrays
                    .get(&(source.as_ptr() as usize))
                    .map_or_else(WeakValue::new, Shared::downgrade)
            })
            .collect()
    }

    /// Goes on from a graph that an earlier request left, whose objects this
    /// copier has already.
    pub(super) fn reuse(&mut self, mut prepared: PreparedGraph, layout: &SnapshotLayout) {
        let plan = &prepared.plan;
        self.registry = std::mem::take(&mut prepared.registry);
        for (source, array) in plan.arrays.iter().zip(prepared.arrays.drain(..)) {
            if let Some(array) = array {
                self.arrays.insert(source.as_ptr() as usize, array);
            }
        }
        for (index, list) in prepared.attachments.drain(..) {
            if let Some(object) = &self.object_copies[index as usize] {
                object.attachments.set(Some(list));
            }
        }
        for &(index, destruction) in &plan.destructors {
            if let Some(object) = &self.object_copies[index as usize] {
                object.stand_as(destruction);
            }
        }
        let original = |index: u32| layout.indexed_objects[index as usize].as_ref()?.upgrade();
        for &index in &plan.identities {
            if let Some(original) = original(index)
                && let Some(copy) = &self.object_copies[index as usize]
            {
                self.identities.insert(original.identity(), copy.identity());
            }
        }
        for &index in &prepared.emptied {
            if let Some(original) = original(index)
                && let Some(copy) = &self.object_copies[index as usize]
            {
                self.unfilled_objects.push((original, copy.clone()));
            }
        }
    }
}
