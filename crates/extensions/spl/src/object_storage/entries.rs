use phera_extension_api::value::Shared;
use std::hash::Hash;

use indexmap::{IndexMap, map};
use phera_extension_api::{ArrayKey, Object, PhpString, Value};

use super::{Entry, Key, handles::Handles};

type Custom = IndexMap<PhpString, Entry>;

/// Default storage uses compact integer keys. An object with an overridden
/// getHash uses string keys for its entire lifetime.
#[derive(Clone)]
pub(super) enum Entries {
    Handles(Handles),
    Custom(Custom),
}

impl Default for Entries {
    fn default() -> Self {
        Self::Handles(Handles::default())
    }
}

impl Entries {
    #[inline]
    pub(super) fn attach_handle(&mut self, object: &Shared<Object>, info: Value) {
        if let Self::Handles(entries) = self {
            entries.attach(object, info);
        }
    }

    pub(super) fn attach(&mut self, key: Key, object: Shared<Object>, info: Value) {
        match key {
            Key::Handle(_) => self.attach_handle(&object, info),
            Key::Custom(key) => {
                if matches!(self, Self::Handles(_)) {
                    debug_assert_eq!(self.len(), 0);
                    *self = Self::Custom(Custom::new());
                }
                if let Self::Custom(entries) = self {
                    attach(entries.entry(key), object, info);
                }
            }
        }
    }

    #[inline]
    pub(super) fn get_handle(&self, id: u32) -> Option<&Entry> {
        let Self::Handles(entries) = self else {
            return None;
        };
        entries.get(id)
    }

    pub(super) fn get(&self, key: &Key) -> Option<&Entry> {
        match (self, key) {
            (Self::Handles(entries), Key::Handle(id)) => entries.get(*id),
            (Self::Custom(entries), Key::Custom(hash)) => entries.get(hash),
            _ => None,
        }
    }

    pub(super) fn detach(&mut self, key: &Key) -> Option<(usize, Entry)> {
        match (self, key) {
            (Self::Handles(entries), Key::Handle(id)) => entries.detach(*id),
            (Self::Custom(entries), Key::Custom(hash)) => entries
                .shift_remove_full(hash)
                .map(|(slot, _, entry)| (slot, entry)),
            _ => None,
        }
    }

    #[inline]
    pub(super) fn at(&self, slot: usize) -> Option<&Entry> {
        match self {
            Self::Handles(handles) => handles.entries.get(slot),
            Self::Custom(entries) => entries.get_index(slot).map(|(_, entry)| entry),
        }
    }

    pub(super) fn at_mut(&mut self, slot: usize) -> Option<&mut Entry> {
        match self {
            Self::Handles(handles) => handles.entries.get_mut(slot),
            Self::Custom(entries) => entries.get_index_mut(slot).map(|(_, entry)| entry),
        }
    }

    pub(super) fn len(&self) -> usize {
        match self {
            Self::Handles(handles) => handles.entries.len(),
            Self::Custom(entries) => entries.len(),
        }
    }

    pub(super) fn values(&self) -> impl Iterator<Item = &Entry> {
        let (handles, custom) = match self {
            Self::Handles(handles) => (Some(handles.entries.iter()), None),
            Self::Custom(entries) => (None, Some(entries.values())),
        };
        handles
            .into_iter()
            .flatten()
            .chain(custom.into_iter().flatten())
    }

    pub(super) fn for_each_mut(&mut self, f: impl FnMut(&mut Entry)) {
        match self {
            Self::Handles(handles) => handles.entries.iter_mut().for_each(f),
            Self::Custom(entries) => entries.values_mut().for_each(f),
        }
    }

    pub(super) fn comparison_entries(&self) -> impl Iterator<Item = (ArrayKey, Value)> + '_ {
        let (handles, custom) = match self {
            Self::Handles(handles) => (Some(handles.entries.iter()), None),
            Self::Custom(entries) => (None, Some(entries.iter())),
        };
        handles
            .into_iter()
            .flatten()
            .map(|entry| {
                (
                    ArrayKey::Int(i64::from(entry.object.id)),
                    entry.info.clone(),
                )
            })
            .chain(
                custom
                    .into_iter()
                    .flatten()
                    .map(|(key, entry)| (ArrayKey::String(key.clone()), entry.info.clone())),
            )
    }
}

fn attach<K: Eq + Hash>(entry: map::Entry<'_, K, Entry>, object: Shared<Object>, info: Value) {
    match entry {
        map::Entry::Occupied(mut entry) => entry.get_mut().info = info,
        map::Entry::Vacant(entry) => {
            entry.insert(Entry { object, info });
        }
    }
}
