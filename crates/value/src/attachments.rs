//! Values that a `WeakMap` keeps for an object, stored on the object itself.
//!
//! ```php
//! class D { function __destruct() { echo "value freed\n"; } }
//! $map = new WeakMap;
//! $key = new stdClass;
//! $map[$key] = new D;
//! unset($key);          // "value freed": the entry goes with its key
//! echo count($map);     // 0
//! ```
//!
//! PHP removes a `WeakMap` entry, and releases its value, at the moment
//! the key object is freed (after the key's destructor, and not at all if
//! the destructor stored `$this`). Rust frees an object in `Drop`, which
//! cannot call into the map. So the map keeps only weak handles on its keys
//! and stores each value on the key object, tagged with the map's identity
//! (see `Object::identity`): freeing the key frees its values in the same moment.
//!
//! The attachment is also what says that an object is a key of a map: a
//! lookup `$map[$key]` reads the key's own short list and never touches the
//! map. Each attachment remembers its entry's position in the map's
//! insertion order (`slot`), so that removing it needs no search either.
//!
//! The collector counts the attached owner but only follows the value
//! when both the map and key are reachable independently of that entry.

use std::cell::Cell;

use smallvec::SmallVec;

use crate::object::Object;
use crate::value::Value;

/// One `WeakMap` entry, as its key object keeps it.
pub struct Attachment {
    /// The identity of the map (`Object::identity`).
    pub owner: usize,
    /// The entry's position in the map's insertion order.
    pub slot: u32,
    pub value: Value,
}

/// The entries of the maps an object is a key of. Most objects are the key
/// of no map and most others of one, which then fits in the single
/// allocation.
pub(crate) type List = SmallVec<[Attachment; 1]>;

/// The attached values of one object; `None` when it has none.
pub(crate) type Attachments = Cell<Option<Box<List>>>;

impl Object {
    /// The value attached for `owner`, if any.
    pub fn attachment(&self, owner: usize) -> Option<Value> {
        self.read_attachment(owner, |attached| attached.value.clone())
    }

    /// Reading an entry (including a liveness check) leaves the snapshot
    /// copy eligible for reuse.
    pub fn read_attachment<R>(
        &self,
        owner: usize,
        read: impl FnOnce(&Attachment) -> R,
    ) -> Option<R> {
        self.with_attachments(|list| list.iter().find(|entry| entry.owner == owner).map(read))
    }

    /// Runs `use_it` on the entry of `owner`; `None` if there is none.
    pub fn with_attachment<R>(
        &self,
        owner: usize,
        use_it: impl FnOnce(&mut Attachment) -> R,
    ) -> Option<R> {
        let mut list = self.attachments.take()?;
        self.pristine.set(false);
        let result = list
            .iter_mut()
            .find(|attached| attached.owner == owner)
            .map(use_it);
        self.attachments.set(Some(list));
        result
    }

    /// Attaches `value` for `owner`. A new entry takes `slot`; an existing
    /// one keeps its own and gives back the value it held, for the caller
    /// to drop. So `None` says that the entry is new.
    pub fn attach(&self, owner: usize, slot: u32, value: Value) -> Option<Value> {
        self.pristine.set(false);
        let mut list = self.attachments.take().unwrap_or_default();
        let replaced = match list.iter_mut().find(|attached| attached.owner == owner) {
            Some(attached) => Some(std::mem::replace(&mut attached.value, value)),
            None => {
                list.push(Attachment { owner, slot, value });
                None
            }
        };
        self.attachments.set(Some(list));
        replaced
    }

    /// Removes the value attached for `owner`; returns it, for the caller
    /// to drop.
    pub fn detach(&self, owner: usize) -> Option<Value> {
        let mut list = self.attachments.take()?;
        self.pristine.set(false);
        let removed = list
            .iter()
            .position(|attached| attached.owner == owner)
            .map(|index| list.swap_remove(index).value);
        if !list.is_empty() {
            self.attachments.set(Some(list));
        }
        removed
    }

    /// Whether any value is attached, for the cycle collector.
    pub(crate) fn has_attachments(&self) -> bool {
        let attached = self.attachments.take();
        let any = attached.is_some();
        self.attachments.set(attached);
        any
    }

    /// Calls `visit` with each map identity and its value, for the cycle collector.
    pub(crate) fn visit_attachments(&self, mut visit: impl FnMut(usize, &Value)) {
        if let Some(list) = self.attachments.take() {
            for attached in list.iter() {
                visit(attached.owner, &attached.value);
            }
            self.attachments.set(Some(list));
        }
    }

    /// Empties the attachments, for breaking a garbage cycle apart and for
    /// the end of a request; returns them, for the caller to drop.
    pub fn take_attachments(&self) -> Vec<Value> {
        self.pristine.set(false);
        self.attachments
            .take()
            .map(|list| list.into_iter().map(|attached| attached.value).collect())
            .unwrap_or_default()
    }

    /// Runs `use_them` on the attachments, for a fork that copies them.
    /// They are taken out of the cell for the call and put back after, so
    /// no borrow is held; nothing in `use_them` reaches this object's
    /// attachments again.
    pub(crate) fn with_attachments<R>(&self, use_them: impl FnOnce(&[Attachment]) -> R) -> R {
        let list = self.attachments.take();
        let result = use_them(list.as_deref().map_or(&[], |list| list.as_slice()));
        self.attachments.set(list);
        result
    }
}
