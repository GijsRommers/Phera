use std::{collections::hash_map::Entry as IndexEntry, rc::Rc};

use foldhash::HashMap;
use phera_extension_api::{Object, Value};

use super::Entry;

/// Consecutive handles can be addressed directly in insertion order. Use a
/// separate index for arbitrary handle order; iteration always reads the vector.
#[derive(Clone, Default)]
pub(super) struct Handles {
    pub(super) entries: Vec<Entry>,
    first: u32,
    sparse: Option<HashMap<u32, usize>>,
}

impl Handles {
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

    pub(super) fn attach(&mut self, object: &Rc<Object>, info: Value) {
        let id = object.id;
        let slot = self.entries.len();
        if let Some(index) = &mut self.sparse {
            match index.entry(id) {
                IndexEntry::Occupied(existing) => {
                    self.entries[*existing.get()].info = info;
                    return;
                }
                IndexEntry::Vacant(entry) => entry.insert(slot),
            };
        } else if slot == 0 {
            self.first = id;
        } else if let Some(existing) = self.entries.get_mut(id.wrapping_sub(self.first) as usize) {
            existing.info = info;
            return;
        } else if id.wrapping_sub(self.first) as usize != slot {
            self.sparse_index().insert(id, slot);
        }
        self.entries.push(Entry {
            object: object.clone(),
            info,
        });
    }

    pub(super) fn detach(&mut self, id: u32) -> Option<(usize, Entry)> {
        let slot = self.position(id)?;
        let last = self.entries.len() - 1;
        if slot != 0 && slot < last {
            self.sparse_index();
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
