//! The PHP object of each node that has one.
//!
//! ```php
//! assert($root->firstChild === $root->firstChild);   // while something holds it
//! ```

use phera_extension_api::Object;
use phera_extension_api::value::{Shared, WeakValue};

use crate::tree::NodeId;

/// Node ids are dense, so the objects are found by index. An entry without
/// an object, or whose object is gone, is an empty one.
#[derive(Default)]
pub(super) struct Wrappers(Vec<WeakValue<Object>>);

impl Wrappers {
    pub(super) fn get(&self, id: NodeId) -> Option<Shared<Object>> {
        self.0.get(id.index())?.upgrade()
    }

    pub(super) fn is_live(&self, id: NodeId) -> bool {
        self.0
            .get(id.index())
            .is_some_and(|object| object.strong_count() != 0)
    }

    pub(super) fn insert(&mut self, id: NodeId, object: &Shared<Object>) {
        if self.0.len() <= id.index() {
            self.0.resize_with(id.index() + 1, WeakValue::default);
        }
        self.0[id.index()] = Shared::downgrade(object);
    }

    pub(super) fn remove(&mut self, id: NodeId) -> Option<Shared<Object>> {
        std::mem::take(self.0.get_mut(id.index())?).upgrade()
    }

    /// The same table with `copy` of each object.
    pub(super) fn map(&self, mut copy: impl FnMut(&Shared<Object>) -> Shared<Object>) -> Self {
        Self(
            self.0
                .iter()
                .map(|object| {
                    object.upgrade().map_or_else(WeakValue::default, |object| {
                        Shared::downgrade(&copy(&object))
                    })
                })
                .collect(),
        )
    }
}
