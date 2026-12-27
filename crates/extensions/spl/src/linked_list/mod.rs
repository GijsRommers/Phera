//! A linked list supports both FIFO and LIFO traversal of a deque.
//!
//! ```php
//! $stack = new SplStack;
//! $stack->push(1);
//! $stack->push(2);
//! echo $stack->pop(); // 2
//! ```

mod cursor;
mod dimensions;
mod methods;
mod registration;

pub(crate) use methods::{legacy_clear, legacy_push, legacy_set_mode};
pub(crate) use registration::register;

use std::collections::VecDeque;

use phera_extension_api::{NativeError, Object, Value};

const CLASS: &str = "SplDoublyLinkedList";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Order {
    Fifo,
    Lifo,
}

impl Order {
    fn reversed(self) -> Self {
        match self {
            Self::Fifo => Self::Lifo,
            Self::Lifo => Self::Fifo,
        }
    }
}

#[derive(Clone, Copy)]
enum Consumption {
    Keep,
    Delete,
}

#[derive(Clone, Copy)]
struct Mode {
    order: Order,
    consumption: Consumption,
    extra_flags: i64,
}

impl Mode {
    fn for_class(object: &Object) -> Self {
        let flags = if object.class.is_instance_of("SplStack") {
            6
        } else if object.class.is_instance_of("SplQueue") {
            4
        } else {
            0
        };
        Self::parse(flags)
    }

    fn parse(flags: i64) -> Self {
        Self {
            order: if flags & 2 == 0 {
                Order::Fifo
            } else {
                Order::Lifo
            },
            consumption: if flags & 1 == 0 {
                Consumption::Keep
            } else {
                Consumption::Delete
            },
            extra_flags: flags & !3,
        }
    }

    fn raw(self) -> i64 {
        let order = if self.order == Order::Lifo { 2 } else { 0 };
        let consumption = match self.consumption {
            Consumption::Keep => 0,
            Consumption::Delete => 1,
        };
        self.extra_flags | order | consumption
    }
}

/// A cursor follows an element through insertions and removals. Until
/// the first rewind no identity is observable. After that, consecutive
/// identities (including a queue after shifts) need only a base and a
/// next ID. Materialize the column only when an edit breaks that run.
#[derive(Clone, Default)]
struct Identities {
    first: u64,
    next: u64,
    explicit: Option<VecDeque<u64>>,
}

impl Identities {
    fn new(len: usize) -> Self {
        Self {
            next: len as u64,
            ..Self::default()
        }
    }

    fn at(&self, slot: usize) -> u64 {
        match &self.explicit {
            Some(ids) => ids[slot],
            None => self.first.wrapping_add(slot as u64),
        }
    }

    fn materialize(&mut self, len: usize) -> &mut VecDeque<u64> {
        self.explicit.get_or_insert_with(|| {
            (0..len)
                .map(|i| self.first.wrapping_add(i as u64))
                .collect()
        })
    }

    fn insert(&mut self, slot: usize, len: usize) {
        let id = self.next;
        self.next = id.wrapping_add(1);
        if len == 0 {
            self.first = id;
            self.explicit = None;
        } else if self.explicit.is_some()
            || slot != len
            || self.first.wrapping_add(slot as u64) != id
        {
            self.materialize(len).insert(slot, id);
        }
    }

    fn remove(&mut self, slot: usize, len: usize) {
        if let Some(ids) = &mut self.explicit {
            ids.remove(slot);
        } else if slot == 0 {
            self.first = self.first.wrapping_add(1);
        } else if slot + 1 != len {
            self.materialize(len).remove(slot);
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Position {
    entry: Option<(usize, u64)>,
    key: i64,
}

#[derive(Clone, Default)]
struct List {
    entries: VecDeque<Value>,
    ids: Option<Box<Identities>>,
    mode: Option<Mode>,
    cursor: Position,
}

impl Drop for List {
    /// PHP takes the elements off the end, in a queue as well.
    fn drop(&mut self) {
        while self.entries.pop_back().is_some() {}
    }
}

impl List {
    #[inline]
    fn push(&mut self, value: Value) {
        if let Some(ids) = &mut self.ids {
            ids.insert(self.entries.len(), self.entries.len());
        }
        self.entries.push_back(value);
    }

    fn insert(&mut self, slot: usize, value: Value) {
        if let Some(ids) = &mut self.ids {
            ids.insert(slot, self.entries.len());
        }
        self.entries.insert(slot, value);
    }

    #[inline]
    fn remove(&mut self, slot: usize) -> Option<Value> {
        if let Some(ids) = &mut self.ids
            && slot < self.entries.len()
        {
            ids.remove(slot, self.entries.len());
        }
        self.entries.remove(slot)
    }

    fn slot(&self, index: usize, order: Order) -> Option<usize> {
        match order {
            Order::Fifo => (index < self.entries.len()).then_some(index),
            Order::Lifo => self.entries.len().checked_sub(index.checked_add(1)?),
        }
    }

    fn mode(&self, object: &Object) -> Mode {
        self.mode.unwrap_or_else(|| Mode::for_class(object))
    }
}

fn read<T>(object: &Object, f: impl FnOnce(&List) -> T) -> Result<T, NativeError> {
    crate::read_state(object, f)
}

fn update<T>(object: &Object, f: impl FnOnce(&mut List) -> T) -> Result<T, NativeError> {
    crate::update_state(object, f)
}

fn range(method: &str) -> NativeError {
    NativeError::throw(
        "OutOfRangeException",
        format!("{CLASS}::{method}(): Argument #1 ($index) is out of range"),
    )
}

impl crate::native_state::ForkValues for List {
    fn fork_values(
        &mut self,
        fork: &mut phera_extension_api::value::Fork<'_>,
    ) -> Result<(), String> {
        for entry in &mut self.entries {
            crate::native_state::fork_value(entry, fork);
        }
        Ok(())
    }

    fn trace_kept(&self, visit: crate::native_state::Visit<'_>) -> bool {
        self.entries
            .iter()
            .all(|entry| visit(crate::native_state::Held::Value(entry)))
    }
}

pub(crate) const FORK: crate::native_state::StoredFork = crate::native_state::stored::<List>();

#[cfg(test)]
mod tests {
    use super::Identities;

    #[test]
    fn cursor_ids_follow_the_same_values_as_individual_serial_numbers() {
        let mut ids = Identities::new(4);
        let mut expected = vec![0, 1, 2, 3];
        let mut next = 4;
        for _ in 0..128 {
            ids.remove(0, expected.len());
            expected.remove(0);
            ids.insert(expected.len(), expected.len());
            expected.push(next);
            next += 1;
        }
        assert!(ids.explicit.is_none());
        for slot in [3, 0, 1, 2, 0] {
            ids.remove(slot, expected.len());
            expected.remove(slot);
            let dest = 3 - slot;
            ids.insert(dest, expected.len());
            expected.insert(dest, next);
            next += 1;
            for (i, &id) in expected.iter().enumerate() {
                assert_eq!(ids.at(i), id);
            }
        }
        while !expected.is_empty() {
            ids.remove(0, expected.len());
            expected.remove(0);
        }
        ids.insert(0, 0);
        assert!(ids.explicit.is_none());
        assert_eq!(ids.at(0), next);
    }
}
