//! A heap with integer weights orders small nodes, and leaves the values
//! where they are. A sift moves an element at every level and in a large heap
//! each level is further away; both children of a node are now 32 bytes.
//!
//! ```php
//! $queue->insert($node, -$distance); // only the distances are sifted
//! ```

use std::borrow::Cow;

use phera_extension_api::Value;

use super::{Entry, Item};

#[derive(Clone)]
pub(super) enum Items {
    Integers(Integers),
    /// A heap that got another kind of weight, or is ordered by PHP code,
    /// keeps whole entries until it is empty again.
    Mixed {
        entries: Vec<Entry>,
        /// Weights that are neither integers nor strings.
        others: usize,
    },
}

/// Every node names its own slot of `values`. The slots that no node names
/// hold null and are listed in `free`.
#[derive(Clone, Default)]
pub(super) struct Integers {
    nodes: Vec<Node>,
    values: Vec<Value>,
    free: Vec<u32>,
}

#[derive(Clone, Copy)]
struct Node {
    weight: i64,
    /// A slot is more than 32 bytes in all, so 32 bits number more of them
    /// than fit in 128 GiB.
    slot: u32,
}

/// The values end in the order of the heap, as in PHP, whose destructors
/// can tell.
impl Drop for Integers {
    fn drop(&mut self) {
        for node in &self.nodes {
            drop(std::mem::take(&mut self.values[node.slot as usize]));
        }
    }
}

impl Default for Items {
    fn default() -> Self {
        Self::Integers(Integers::default())
    }
}

fn is_other(weight: &Value) -> bool {
    !matches!(
        weight,
        Value::Int(_) | Value::String(_) | Value::InternedStr(_)
    )
}

impl Items {
    #[inline]
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Integers(items) => items.nodes.len(),
            Self::Mixed { entries, .. } => entries.len(),
        }
    }

    #[inline]
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(super) fn get(&self, slot: usize) -> Option<Item<'_>> {
        match self {
            Self::Integers(items) => {
                let node = items.nodes.get(slot)?;
                Some(Item {
                    data: &items.values[node.slot as usize],
                    weight: Cow::Owned(Value::Int(node.weight)),
                })
            }
            Self::Mixed { entries, .. } => entries.get(slot).map(Entry::item),
        }
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = Item<'_>> {
        (0..self.len()).filter_map(|slot| self.get(slot))
    }

    /// The integer form, which an empty heap can always return to.
    #[inline]
    pub(super) fn integers(&mut self) -> Option<&mut Integers> {
        if let Self::Mixed { entries, .. } = self
            && entries.is_empty()
        {
            *self = Self::default();
        }
        match self {
            Self::Integers(items) => Some(items),
            Self::Mixed { .. } => None,
        }
    }

    /// Whole entries, for weights of any kind.
    pub(super) fn entries(&mut self) -> &mut Vec<Entry> {
        if let Self::Integers(items) = self {
            let nodes = std::mem::take(&mut items.nodes);
            let entries = nodes.iter().map(|node| items.take(*node)).collect();
            *self = Self::Mixed { entries, others: 0 };
        }
        match self {
            Self::Mixed { entries, .. } => entries,
            Self::Integers(_) => unreachable!("converted above"),
        }
    }

    pub(super) fn has_others(&self) -> bool {
        matches!(self, Self::Mixed { others, .. } if *others != 0)
    }

    /// Adds a whole entry below all others and returns its slot.
    pub(super) fn push(&mut self, entry: Entry) -> usize {
        let other = usize::from(is_other(entry.weight()));
        let entries = self.entries();
        let slot = entries.len();
        entries.push(entry);
        if let Self::Mixed { others, .. } = self {
            *others += other;
        }
        slot
    }

    /// Takes the top; the last entry comes in its place.
    pub(super) fn take_top(&mut self) -> Option<Entry> {
        let entries = self.entries();
        if entries.is_empty() {
            return None;
        }
        let top = entries.swap_remove(0);
        if let Self::Mixed { others, .. } = self {
            *others -= usize::from(is_other(top.weight()));
        }
        Some(top)
    }

    pub(super) fn all_values(&self, mut visit: impl FnMut(&Value) -> bool) -> bool {
        match self {
            Self::Integers(items) => items.values.iter().all(visit),
            Self::Mixed { entries, .. } => entries
                .iter()
                .all(|entry| visit(&entry.data) && entry.priority.as_ref().is_none_or(&mut visit)),
        }
    }

    pub(super) fn for_each_value_mut(&mut self, mut change: impl FnMut(&mut Value)) {
        match self {
            Self::Integers(items) => items.values.iter_mut().for_each(change),
            Self::Mixed { entries, .. } => {
                for entry in entries {
                    change(&mut entry.data);
                    entry.priority.as_mut().map(&mut change);
                }
            }
        }
    }
}

/// `REVERSE` puts the smallest weight on top. The complement of a weight
/// orders it the other way, also for PHP_INT_MIN.
#[inline(always)]
fn rank<const REVERSE: bool>(weight: i64) -> i64 {
    if REVERSE { !weight } else { weight }
}

/// Equal weights: an insertion stays below them, and an extraction moves the
/// left one up, as in PHP. No PHP code can run in these.
impl Integers {
    #[inline]
    pub(super) fn insert(&mut self, weight: i64, data: Value, reverse: bool) {
        if reverse {
            self.sift_up::<true>(weight, data);
        } else {
            self.sift_up::<false>(weight, data);
        }
    }

    #[inline]
    pub(super) fn extract(&mut self, reverse: bool) -> Option<Entry> {
        if reverse {
            self.sift_down::<true>()
        } else {
            self.sift_down::<false>()
        }
    }

    /// The value of a node that is no longer in the heap.
    #[inline]
    fn take(&mut self, node: Node) -> Entry {
        Entry {
            data: std::mem::take(&mut self.values[node.slot as usize]),
            priority: Some(Value::Int(node.weight)),
        }
    }

    #[inline]
    fn store(&mut self, data: Value) -> u32 {
        if let Some(slot) = self.free.pop() {
            self.values[slot as usize] = data;
            return slot;
        }
        let slot = u32::try_from(self.values.len()).expect("more values than memory");
        self.values.push(data);
        slot
    }

    fn sift_up<const REVERSE: bool>(&mut self, weight: i64, data: Value) {
        let node = Node {
            weight,
            slot: self.store(data),
        };
        let mut place = self.nodes.len();
        self.nodes.push(node);
        let nodes = self.nodes.as_mut_slice();
        while place > 0 {
            let parent = (place - 1) / 2;
            let above = nodes[parent];
            if rank::<REVERSE>(above.weight) >= rank::<REVERSE>(weight) {
                break;
            }
            nodes[place] = above;
            place = parent;
        }
        nodes[place] = node;
    }

    fn sift_down<const REVERSE: bool>(&mut self) -> Option<Entry> {
        let bottom = self.nodes.pop()?;
        let nodes = self.nodes.as_mut_slice();
        let Some(&top) = nodes.first() else {
            let last = self.take(bottom);
            self.values.clear();
            self.free.clear();
            return Some(last);
        };
        let mut place = 0;
        while place < nodes.len() / 2 {
            let left = place * 2 + 1;
            let mut child = left;
            let mut node = nodes[left];
            if let Some(&right) = nodes.get(left + 1)
                && rank::<REVERSE>(right.weight) > rank::<REVERSE>(node.weight)
            {
                child = left + 1;
                node = right;
            }
            if rank::<REVERSE>(bottom.weight) >= rank::<REVERSE>(node.weight) {
                break;
            }
            nodes[place] = node;
            place = child;
        }
        nodes[place] = bottom;
        self.free.push(top.slot);
        Some(self.take(top))
    }
}
