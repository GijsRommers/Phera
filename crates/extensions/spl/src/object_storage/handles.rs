use phera_extension_api::value::Shared;
use std::collections::hash_map::Entry as IndexEntry;

use foldhash::HashMap;
use phera_extension_api::value::memory::CapacityCharge;
use phera_extension_api::{Object, Value};

use super::Entry;

/// Consecutive handles can be addressed directly in insertion order. Use a
/// separate index for arbitrary handle order; iteration always reads the vector.
#[derive(Default)]
pub(super) struct Handles {
    pub(super) entries: Vec<Entry>,
    first: u32,
    sparse: Option<HashMap<u32, usize>>,
    charge: CapacityCharge,
}

impl Clone for Handles {
    fn clone(&self) -> Self {
        let mut copy = Self {
            entries: self.entries.clone(),
            first: self.first,
            sparse: self.sparse.clone(),
            charge: CapacityCharge::default(),
        };
        copy.account_capacity();
        copy
    }
}

impl Handles {
    fn account_capacity(&mut self) {
        let slots = self.entries.capacity() * size_of::<Entry>();
        let index = self
            .sparse
            .as_ref()
            .map_or(0, |map| map.capacity() * (size_of::<(u32, usize)>() + 1));
        self.charge.resize(slots + index);
    }

    #[inline]
    pub(super) fn get(&self, id: u32) -> Option<&Entry> {
        self.entries.get(self.position(id)?)
    }

    #[inline]
    fn position(&self, id: u32) -> Option<usize> {
        match &self.sparse {
            Some(index) => index.get(&id).copied(),
            None => {
                let slot = id.wrapping_sub(self.first) as usize;
                (slot < self.entries.len()).then_some(slot)
            }
        }
    }

    #[inline]
    pub(super) fn attach(&mut self, object: &Shared<Object>, info: Value) {
        let id = object.id;
        let slot = self.entries.len();
        if let Some(index) = &mut self.sparse {
            let old = index.capacity();
            match index.entry(id) {
                IndexEntry::Occupied(existing) => {
                    self.entries[*existing.get()].info = info;
                    return;
                }
                IndexEntry::Vacant(entry) => entry.insert(slot),
            };
            if index.capacity() != old {
                self.account_capacity();
            }
        } else if slot == 0 {
            self.first = id;
        } else if let Some(existing) = self.entries.get_mut(id.wrapping_sub(self.first) as usize) {
            existing.info = info;
            return;
        } else if id.wrapping_sub(self.first) as usize != slot {
            self.sparse_index().insert(id, slot);
            self.account_capacity();
        }
        let growing = slot == self.entries.capacity();
        self.entries.push(Entry {
            object: object.clone(),
            info,
        });
        if growing {
            self.account_capacity();
        }
    }

    /// Compact once in insertion order. Removing entries individually shifts
    /// the tail (and updates every shifted hash position) for each deletion.
    pub(super) fn retain_keys(&mut self, other: &Self, keep_matches: bool) {
        let before = self.entries.len();
        self.entries
            .retain(|entry| other.position(entry.object.id).is_some() == keep_matches);
        if self.entries.len() == before {
            return;
        }
        self.first = self.entries.first().map_or(0, |entry| entry.object.id);
        if self
            .entries
            .iter()
            .enumerate()
            .all(|(slot, entry)| entry.object.id.wrapping_sub(self.first) as usize == slot)
        {
            self.sparse = None;
        } else if let Some(index) = &mut self.sparse {
            index.clear();
            index.extend(
                self.entries
                    .iter()
                    .enumerate()
                    .map(|(slot, entry)| (entry.object.id, slot)),
            );
        } else {
            self.sparse_index();
        }
        self.account_capacity();
    }

    pub(super) fn detach(&mut self, id: u32) -> Option<(usize, Entry)> {
        let slot = self.position(id)?;
        let last = self.entries.len() - 1;
        if slot != 0 && slot < last && self.sparse.is_none() {
            self.sparse_index();
            self.account_capacity();
        }
        let removed = self.entries.remove(slot);
        if let Some(index) = &mut self.sparse {
            index.remove(&id);
            for (slot, entry) in self.entries.iter().enumerate().skip(slot) {
                *index
                    .get_mut(&entry.object.id)
                    .expect("entry must have a slot") = slot;
            }
            if self.entries.is_empty() {
                self.sparse = None;
                self.account_capacity();
            }
        } else if slot == 0 {
            self.first = self.first.wrapping_add(1);
        }
        Some((slot, removed))
    }

    #[cold]
    fn sparse_index(&mut self) -> &mut HashMap<u32, usize> {
        self.sparse.get_or_insert_with(|| {
            self.entries
                .iter()
                .enumerate()
                .map(|(slot, entry)| (entry.object.id, slot))
                .collect()
        })
    }
}
