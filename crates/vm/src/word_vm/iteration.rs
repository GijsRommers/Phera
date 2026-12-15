//! `foreach`.
//!
//! The register the compiler reserves for a loop holds a [`WordIter`]: what
//! is gone over and how far. It needs no list of its own, and leaving the
//! function, by `return` or by an exception, releases it with the other
//! registers.

use phera_bytecode::{IterId, PathId, Reg, Target};

use super::array::WordKey;
use super::calls::Flow;
use super::classes::is;
use super::heap::{IterKind, WordIter};
use super::places::Place;
use super::properties::Found;
use super::val::WordVal;
use super::{Res, WordVm};

impl WordVm<'_> {
    /// `foreach ($source as ...)`. What cannot be iterated gives a loop of
    /// no elements, after PHP's warning.
    pub(super) fn start_loop(&mut self, iterator: IterId, source: Reg) -> Res {
        let value = self.operand(source)?;
        let state = if value.is_array() {
            WordIter {
                subject: self.heap.own(value),
                position: 0,
                walk: 0,
                kind: IterKind::Array,
            }
        } else if value.is_object() {
            self.object_loop(value)?
        } else {
            let message = format!(
                "foreach() argument must be of type array|object, {} given",
                self.value_kind(value)
            );
            self.warn(&message)?;
            WordIter {
                subject: WordVal::EMPTY_ARR,
                position: 0,
                walk: 0,
                kind: IterKind::Array,
            }
        };
        let state = self.heap.iterator(state);
        self.put(iterator.0, state)
    }

    fn object_loop(&mut self, value: WordVal) -> Res<WordIter> {
        let object = self.iterator_of(value)?;
        let class = self.heap.object(object).class;
        if !self.classes[class as usize].is(is::ITERATOR) {
            self.refuse_host_object(object, "foreach over an object of an extension")?;
            return Ok(WordIter {
                subject: object,
                position: 0,
                walk: 0,
                kind: IterKind::Properties,
            });
        }
        if let Err(error) = self
            .call_iterator(object, "rewind")
            .and_then(|r| self.release(r))
        {
            self.drop_quietly(object);
            return Err(error);
        }
        Ok(WordIter {
            subject: object,
            position: 0,
            walk: 0,
            kind: IterKind::Iterator { started: false },
        })
    }

    /// The object to iterate in place of `value`, following
    /// `getIterator()`. The caller owns it.
    pub(super) fn iterator_of(&mut self, value: WordVal) -> Res<WordVal> {
        let mut object = self.heap.own(value);
        loop {
            let class = &self.classes[self.heap.object(object).class as usize];
            if !class.is(is::AGGREGATE) {
                return Ok(object);
            }
            let display = class.display.clone();
            let inner = self.call_iterator(object, "getiterator");
            let aggregate = std::mem::replace(&mut object, WordVal::UNDEF);
            self.drop_quietly(aggregate);
            object = inner?;
            // An aggregate that answers itself would never get anywhere.
            let traversable = object.is_object() && object != aggregate && {
                let class = &self.classes[self.heap.object(object).class as usize];
                class.is(is::ITERATOR) || class.is(is::AGGREGATE)
            };
            if !traversable {
                self.drop_quietly(object);
                let message = format!(
                    "Objects returned by {display}::getIterator() must be traversable or \
                     implement interface Iterator"
                );
                return self.throw_error("Exception", message);
            }
        }
    }

    /// Calls a method of `Iterator` or `IteratorAggregate`.
    pub(super) fn call_iterator(&mut self, object: WordVal, method: &str) -> Res<WordVal> {
        let class = self.heap.object(object).class;
        let name = self.heap.strings.intern(method.as_bytes());
        match self.classes[class as usize].methods.get(&name).copied() {
            Some(method) => self.call_magic(method, object, &[]),
            None => self.unsupported("iterating over this class"),
        }
    }

    /// `foreach ($array as &$value)`.
    pub(super) fn start_reference_loop(
        &mut self,
        subject: Reg,
        iterator: IterId,
        path: PathId,
    ) -> Res {
        let path = &self.function().source.paths[path.index()];
        let cell = self.reference_path(path)?;
        let value = self.heap.referent(cell);
        let state = if value.is_array() {
            self.loops = (self.loops + 1) % u64::BITS;
            let walk = self.loops;
            self.mark_walk(cell, walk);
            self.heap.own(cell);
            self.put(subject.0, cell)?;
            self.heap.own(cell);
            WordIter {
                subject: cell,
                position: 0,
                walk,
                kind: IterKind::ByReference,
            }
        } else if value.is_object() {
            self.drop_quietly(cell);
            return self.unsupported("foreach by reference over an object");
        } else {
            let message = format!(
                "foreach() argument must be of type array|object, {} given",
                self.value_kind(value)
            );
            self.warn(&message)?;
            WordIter {
                subject: WordVal::EMPTY_ARR,
                position: 0,
                walk: 0,
                kind: IterKind::Array,
            }
        };
        self.drop_quietly(cell);
        let state = self.heap.iterator(state);
        self.put(iterator.0, state)
    }

    /// The next element into the loop's variables, or a jump to its end.
    pub(super) fn next_element(
        &mut self,
        iterator: IterId,
        key: Option<Reg>,
        value: Reg,
        end: Target,
    ) -> Res<Flow> {
        let word = self.raw(iterator.0);
        let Some(&mut state) = self.heap.iter_mut(word) else {
            return Ok(Flow::Jump(end.0));
        };
        let found = match state.kind {
            IterKind::Array => self.next_of_array(word, state),
            IterKind::ByReference => self.next_by_reference(word, state),
            IterKind::Properties => self.next_property(word, state),
            IterKind::Iterator { started } => self.next_of_iterator(word, state, started, key)?,
        };
        let Some((found_key, found)) = found else {
            return Ok(Flow::Jump(end.0));
        };
        let assigned = if found.is_ref() {
            self.put(value.0, found)
        } else {
            self.assign_register(value, found)
        };
        self.or_drop(assigned, found_key)?;
        match key {
            Some(key) => self.assign_register(key, found_key)?,
            None => self.drop_quietly(found_key),
        }
        Ok(Flow::Next)
    }

    /// `$local = value`, through a reference. The value changes owner.
    pub(super) fn assign_register(&mut self, register: Reg, value: WordVal) -> Res {
        let held = self.raw(register.0);
        if held.is_ref() {
            return self.store(Place::Cell(held), value);
        }
        self.put(register.0, value)
    }

    fn advance(&mut self, iterator: WordVal, position: usize) {
        if let Some(state) = self.heap.iter_mut(iterator) {
            state.position = position as u32;
        }
    }

    /// A key as a value the caller owns.
    pub(super) fn key_value(&mut self, key: WordKey) -> WordVal {
        match key.as_string() {
            Some(name) => self.heap.own(name),
            None => self.heap.int(key.as_int().unwrap_or_default()),
        }
    }

    fn next_of_array(&mut self, word: WordVal, state: WordIter) -> Option<(WordVal, WordVal)> {
        let array = self.heap.array_ref(state.subject)?;
        let at = (state.position as usize..array.end()).find(|&at| !array.at(at).is_undef())?;
        let (key, value) = (array.key_at(at), array.at(at));
        self.advance(word, at + 1);
        let value = self.heap.deref(value);
        Some((self.key_value(key), self.heap.own(value)))
    }

    /// Marks the array in a reference as one that loop `walk` goes over.
    fn mark_walk(&mut self, cell: WordVal, walk: u32) {
        let own = self.heap.separate(self.heap.referent(cell));
        *self.heap.referent_mut(cell) = own;
        let array = &mut self.heap.arrays.data[own.handle() as usize];
        array.walks |= 1 << walk;
        array.lowest_end = u32::MAX;
    }

    /// Makes the next element a reference and answers it.
    fn next_by_reference(&mut self, word: WordVal, state: WordIter) -> Option<(WordVal, WordVal)> {
        let held = self.heap.referent(state.subject);
        let array = self.heap.array_ref(held)?;
        let mut state = state;
        if array.walks >> state.walk & 1 == 0 {
            // The variable got another array: the loop goes on from where
            // that one's own pointer is.
            state.position = array.cursor;
            self.mark_walk(state.subject, state.walk);
            *self.heap.iter_mut(word)? = state;
        }
        let held = self.heap.referent(state.subject);
        let array = self.heap.array_ref(held)?;
        // An element added after the last ones were removed is still to come.
        state.position = state.position.min(array.lowest_end);
        let at = (state.position as usize..array.end()).find(|&at| !array.at(at).is_undef())?;
        let own = self.heap.separate(held);
        *self.heap.referent_mut(state.subject) = own;
        let array = &mut self.heap.arrays.data[own.handle() as usize];
        array.lowest_end = u32::MAX;
        let key = array.key_at(at);
        // An element has no type that could forbid a reference.
        let cell = self
            .bind_cell(Place::Element(own.handle(), at as u32))
            .ok()?;
        self.advance(word, at + 1);
        Some((self.key_value(key), self.heap.own(cell)))
    }

    /// The next property the running class may see, as it is now.
    fn next_property(&mut self, word: WordVal, state: WordIter) -> Option<(WordVal, WordVal)> {
        let object = self.heap.object(state.subject);
        let class = &self.classes[object.class as usize];
        let scope = self.scope();
        let declared = object.slots.len();
        // Of two properties with one name, such as a parent's private one
        // and the child's, the loop gives the one `$object->name` means.
        let visible = (state.position as usize..declared).find(|&slot| {
            let name = class.properties[slot].name;
            !object.slots[slot].is_undef()
                && self.find_property(object.class, name, scope) == Found::Slot(slot as u32)
        });
        let (at, key, value) = match visible {
            Some(slot) => {
                let key = self.heap.strings.key(class.properties[slot].name);
                (slot, key, object.slots[slot])
            }
            None => {
                let dynamic = object.dynamic.as_deref()?;
                let first = (state.position as usize).saturating_sub(declared);
                let at = (first..dynamic.end()).find(|&at| {
                    let hidden = dynamic.key_at(at).as_string().is_some_and(|name| {
                        self.find_property(object.class, name, scope) != Found::Undeclared
                    });
                    !dynamic.at(at).is_undef() && !hidden
                })?;
                (declared + at, dynamic.key_at(at), dynamic.at(at))
            }
        };
        self.advance(word, at + 1);
        let value = self.heap.deref(value);
        Some((self.key_value(key), self.heap.own(value)))
    }

    fn next_of_iterator(
        &mut self,
        word: WordVal,
        state: WordIter,
        started: bool,
        key: Option<Reg>,
    ) -> Res<Option<(WordVal, WordVal)>> {
        // The loop can end while one of these calls runs.
        let object = self.heap.own(state.subject);
        let result = self.step_iterator(word, object, started, key.is_some());
        self.drop_quietly(object);
        result
    }

    fn step_iterator(
        &mut self,
        word: WordVal,
        object: WordVal,
        started: bool,
        keyed: bool,
    ) -> Res<Option<(WordVal, WordVal)>> {
        if started {
            let result = self.call_iterator(object, "next")?;
            self.release(result)?;
        } else if let Some(state) = self.heap.iter_mut(word) {
            state.kind = IterKind::Iterator { started: true };
        }
        let valid = self.call_iterator(object, "valid")?;
        let more = self.truthy(valid)?;
        self.release(valid)?;
        if !more {
            return Ok(None);
        }
        let value = self.call_iterator(object, "current")?;
        let key = if keyed {
            match self.call_iterator(object, "key") {
                Ok(key) => key,
                Err(error) => {
                    self.drop_quietly(value);
                    return Err(error);
                }
            }
        } else {
            WordVal::NULL
        };
        Ok(Some((key, value)))
    }
}
