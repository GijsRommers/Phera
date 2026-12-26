//! A WeakMap's entries: weak handles on the keys, in insertion order; the
//! values are attached to the key objects themselves.
//!
//! ```php
//! $map = new WeakMap;
//! $key = new stdClass;
//! $map[$key] = new Value;   // attached to $key, tagged with this map
//! unset($key);              // the value is freed with the key, at once
//! ```
//!
//! PHP drops an entry, and its value, at the moment the key is freed
//! (after the key's destructor; never, if the destructor keeps `$this`).
//! Rust frees the key in `Drop`, which cannot reach the map, so the map
//! does not own its values: each key object does (see
//! `phera_value::Object::attach`), under this map's identity. When
//! the map itself goes first, its `Drop` takes its values back from the
//! keys that are still alive.
//!
//! The attachment is the entry: `$map[$key]` and `isset($map[$key])` only
//! read the key's attachments. The map itself keeps the insertion order,
//! for `foreach`, as a flat list of key handles. Each attachment names its
//! position in that list, so `unset($map[$key])` leaves a hole there
//! without searching, as PHP's ordered hash leaves one; the holes, and the
//! keys that are gone, are squeezed out when the list would grow.

use std::rc::Rc;

use phera_extension_api::value::WeakObject;
use phera_extension_api::{Object, Value};

/// The entries of one WeakMap.
#[derive(Clone, Default)]
pub(super) struct Entries {
    /// The keys in insertion order; `None` where an entry was removed.
    /// Position `i` holds a live entry only while its key is alive and
    /// that key's attachment for this map names `i`.
    keys: Vec<Option<WeakObject>>,
    /// The identity of the WeakMap (`Object::identity`): the tag of its values on the keys.
    owner: usize,
    /// How many `foreach` loops are walking the positions; the list is
    /// not squeezed while one is, so that no loop loses its place.
    cursors: u32,
}

impl Entries {
    /// The value stored for `key`.
    pub(super) fn get(&self, key: &Object) -> Option<Value> {
        key.attachment(self.owner)
    }

    /// Changes the value stored for `key` in place.
    pub(super) fn update<R>(
        &self,
        key: &Object,
        change: impl FnOnce(&mut Value) -> R,
    ) -> Option<R> {
        key.with_attachment(self.owner, |attached| change(&mut attached.value))
    }

    /// Stores `value` for `key` in the map whose identity is `owner`;
    /// returns the value it replaces, for the caller to drop.
    pub(super) fn set(&mut self, owner: usize, key: &Rc<Object>, value: Value) -> Option<Value> {
        self.owner = owner;
        // An entry that is there keeps its place: no squeeze, no growth.
        let mut value = Some(value);
        if let Some(replaced) = key.with_attachment(owner, |attached| {
            value
                .take()
                .map(|value| std::mem::replace(&mut attached.value, value))
        }) {
            return replaced;
        }
        let value = value?;
        if self.keys.len() == self.keys.capacity() {
            self.squeeze();
        }
        let slot = u32::try_from(self.keys.len()).unwrap_or(u32::MAX);
        let replaced = key.attach(owner, slot, value);
        if replaced.is_none() {
            self.keys.push(Some(WeakObject::new(key)));
        }
        replaced
    }

    /// Removes `key`; returns its value, for the caller to drop.
    pub(super) fn unset(&mut self, key: &Object) -> Option<Value> {
        let slot = key.with_attachment(self.owner, |attached| attached.slot)?;
        if let Some(position) = self.keys.get_mut(slot as usize) {
            *position = None;
        }
        key.detach(self.owner)
    }

    /// The live entries, in order.
    pub(super) fn live(&self) -> impl Iterator<Item = (Rc<Object>, Value)> + '_ {
        (0..self.keys.len()).filter_map(|index| self.at(index))
    }

    /// The entry at `index` of the insertion order, if it is live.
    pub(super) fn at(&self, index: usize) -> Option<(Rc<Object>, Value)> {
        let key = self.keys.get(index)?.as_ref()?.upgrade()?;
        let value = key.read_attachment(self.owner, |attached| {
            (attached.slot as usize == index).then(|| attached.value.clone())
        })??;
        Some((key, value))
    }

    /// How many positions the insertion order has, holes included.
    pub(super) fn positions(&self) -> usize {
        self.keys.len()
    }

    /// The number of live entries.
    pub(super) fn count(&self) -> usize {
        (0..self.keys.len())
            .filter(|&index| self.is_live(index))
            .count()
    }

    /// A `foreach` loop starts (`true`) or ends (`false`) walking the positions.
    pub(super) fn walk(&mut self, starts: bool) {
        self.cursors = if starts {
            self.cursors.saturating_add(1)
        } else {
            self.cursors.saturating_sub(1)
        };
    }

    /// The first live position from `index` on, or the end.
    pub(super) fn next_live(&self, index: usize) -> usize {
        (index..self.keys.len())
            .find(|&index| self.is_live(index))
            .unwrap_or(self.keys.len())
    }

    /// Whether position `index` holds a live entry.
    pub(super) fn is_live(&self, index: usize) -> bool {
        let Some(Some(weak)) = self.keys.get(index) else {
            return false;
        };
        weak.upgrade().is_some_and(|key| {
            key.read_attachment(self.owner, |attached| attached.slot as usize == index)
                .unwrap_or(false)
        })
    }

    /// Before the list grows: if at least half of it is holes and keys
    /// that are gone, moves the live entries together, in order, and tells
    /// each key its new position. Done only at growth, the cost is spread
    /// over the insertions, as PHP's rehash is.
    fn squeeze(&mut self) {
        if self.cursors != 0 || self.keys.len() < 8 {
            return;
        }
        let live = self.count();
        if live * 2 > self.keys.len() {
            return;
        }
        let mut kept = Vec::with_capacity(live.max(8) * 2);
        for index in 0..self.keys.len() {
            if !self.is_live(index) {
                continue;
            }
            let Some(weak) = self.keys[index].take() else {
                continue;
            };
            if let Some(key) = weak.upgrade() {
                let slot = u32::try_from(kept.len()).unwrap_or(u32::MAX);
                key.with_attachment(self.owner, |attached| attached.slot = slot);
            }
            kept.push(Some(weak));
        }
        self.keys = kept;
    }

    /// The same entries for the WeakMap whose identity is `owner`.
    pub(super) fn copy_for(&self, owner: usize) -> Entries {
        let mut copy = Entries {
            keys: Vec::new(),
            owner,
            cursors: 0,
        };
        for (key, value) in self.live() {
            drop(copy.set(owner, &key, value));
        }
        copy
    }
}

impl Drop for Entries {
    /// The map is gone: its values go too, from the keys still alive.
    fn drop(&mut self) {
        let mut released = Vec::new();
        for weak in self.keys.iter().flatten() {
            if let Some(key) = weak.upgrade() {
                released.extend(key.detach(self.owner));
            }
        }
        drop(released);
    }
}

/// A `WeakMap` in a fork holds the fork's copies of its keys; its values
/// are on those keys, tagged with the fork's copy of the map, under the
/// same positions.
impl crate::native_state::ForkValues for Entries {
    fn fork_values(
        &mut self,
        fork: &mut phera_extension_api::value::Fork<'_>,
    ) -> Result<(), String> {
        for key in self.keys.iter_mut().flatten() {
            *key = fork.weak(key);
        }
        self.owner = fork.identity(self.owner).unwrap_or(self.owner);
        // No loop of the fork walks this copy yet.
        self.cursors = 0;
        Ok(())
    }

    fn trace_kept(&self, visit: crate::native_state::Visit<'_>) -> bool {
        self.cursors == 0
            && self
                .keys
                .iter()
                .flatten()
                .all(|key| visit(crate::native_state::Held::Weak(key)))
    }
}
