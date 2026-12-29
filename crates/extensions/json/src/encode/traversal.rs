//! The open containers of `json_encode([[1], [2]])` stay on an explicit stack.

use phera_extension_api::value::Shared;
use std::{cell::RefCell, collections::HashSet};

use phera_extension_api::value::{PropertyScope, split_property_key};
use phera_extension_api::{ArrayKey, Object, PhpArray, Value};

use crate::recursion::Serializing;

pub(super) enum Owner {
    Array(Shared<PhpArray>),
    Object(Shared<Object>, Shared<PhpArray>),
}

impl Owner {
    pub(super) fn identity(&self) -> usize {
        match self {
            Self::Array(array) => Shared::as_ptr(array) as usize,
            Self::Object(object, _) => Shared::as_ptr(object) as usize,
        }
    }

    fn entries(&self) -> &PhpArray {
        match self {
            Self::Array(array) | Self::Object(_, array) => array,
        }
    }
}

pub(super) enum Key<'a> {
    Number(i64),
    Name(&'a [u8]),
}

/// Borrow map keys for the duration of a single entry. Packed arrays
/// synthesize integer keys, including offsets and holes under FORCE_OBJECT.
#[inline]
pub(super) fn next_entry<'a>(
    entries: &'a PhpArray,
    next: &mut usize,
) -> Option<(Key<'a>, &'a Value)> {
    let (position, value) = entries.live_value(*next)?;
    *next = position + 1;
    let key = if let Some((start, _)) = entries.list_slots() {
        Key::Number(start + position as i64)
    } else {
        match entries.map_slot(position)?.0 {
            ArrayKey::Int(number) => Key::Number(*number),
            ArrayKey::Interned(name) => Key::Name(name.as_bytes()),
            ArrayKey::String(name) => Key::Name(name.as_bytes()),
        }
    };
    Some((key, value))
}

pub(super) struct Container {
    owner: Owner,
    next: usize,
    pub(super) object: bool,
    pub(super) level: usize,
    pub(super) wrote_entry: bool,
}

impl Container {
    pub(super) fn new(owner: Owner, object: bool, level: usize) -> Self {
        Self {
            next: 0,
            owner,
            object,
            level,
            wrote_entry: false,
        }
    }

    pub(super) fn identity(&self) -> usize {
        self.owner.identity()
    }

    pub(super) fn next_entry(&mut self) -> Option<(bool, Key<'_>, &Value)> {
        let entries = self.owner.entries();
        while let Some((key, value)) = next_entry(entries, &mut self.next) {
            if matches!(self.owner, Owner::Object(..))
                && let Key::Name(name) = key
                && split_property_key(name).1 != PropertyScope::Public
            {
                continue;
            }
            let comma = self.wrote_entry;
            self.wrote_entry = true;
            return Some((comma, key, value));
        }
        None
    }
}

pub(super) enum Work {
    Value(Value, usize),
    Container(Container),
    ReleaseReference(Shared<RefCell<Value>>),
    ReleaseSerializer(Serializing),
}

impl Work {
    pub(super) fn value(value: Value, level: usize) -> Self {
        Self::Value(value, level)
    }

    fn identity(&self) -> Option<usize> {
        match self {
            Self::Container(container) => Some(container.identity()),
            Self::ReleaseReference(reference) => Some(Shared::as_ptr(reference) as usize),
            _ => None,
        }
    }
}

/// Flat data needs only its one open container. Nested inputs spill onto the heap.
#[derive(Default)]
pub(super) struct Stack {
    top: Option<Work>,
    parents: Vec<Work>,
    ancestors: Option<HashSet<usize>>,
    /// How many [`Work::ReleaseSerializer`] there are.
    serializers: usize,
}

/// Search short paths directly. Deep traversals index the active identities
/// once and update them only when a container or reference opens or closes.
const INDEX_DEPTH: usize = 32;

impl Stack {
    pub(super) fn push(&mut self, work: Work) {
        if let Some(parent) = self.top.replace(work) {
            self.parents.push(parent);
        }
    }

    /// The value of an object whose `jsonSerialize()` made it. The object
    /// stays open until `guard` is reached.
    pub(super) fn push_serialized(&mut self, guard: Serializing, value: Value, level: usize) {
        self.serializers += 1;
        self.push(Work::ReleaseSerializer(guard));
        self.push(Work::value(value, level));
    }

    /// How many `jsonSerialize()` results are being written.
    pub(super) fn serializers(&self) -> usize {
        self.serializers
    }

    pub(super) fn push_active(&mut self, identity: usize, work: Work) {
        if let Some(ancestors) = &mut self.ancestors {
            ancestors.insert(identity);
        } else if self.parents.len() >= INDEX_DEPTH {
            let mut ancestors = HashSet::with_capacity(self.parents.len() + 2);
            ancestors.extend(self.open_identities());
            ancestors.insert(identity);
            self.ancestors = Some(ancestors);
        }
        self.push(work);
    }

    pub(super) fn pop(&mut self) -> Option<Work> {
        let top = self.top.take()?;
        self.top = self.parents.pop();
        if matches!(top, Work::ReleaseSerializer(_)) {
            self.serializers -= 1;
        }
        Some(top)
    }

    pub(super) fn leave(&mut self, identity: usize) {
        if let Some(ancestors) = &mut self.ancestors {
            ancestors.remove(&identity);
        }
    }

    pub(super) fn contains(&self, identity: usize) -> bool {
        match &self.ancestors {
            Some(ancestors) => ancestors.contains(&identity),
            None => self.open_identities().any(|ancestor| ancestor == identity),
        }
    }

    fn open_identities(&self) -> impl Iterator<Item = usize> + '_ {
        self.top
            .iter()
            .chain(self.parents.iter().rev())
            .filter_map(Work::identity)
    }
}
