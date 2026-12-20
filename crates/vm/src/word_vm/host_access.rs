//! What the host may do with the VM: the pieces its built-ins are made of.
//!
//! Strings and arrays are reached through [`WordVm::heap`]. What is here
//! needs more than the heap: objects of the host's classes, variables passed
//! by reference, and the built-ins this VM has itself.

use std::any::Any;
use std::rc::Rc;

use super::array::WordArray;
use super::classes::is;
use super::heap::{Payload, RefType};
use super::operators::Nesting;
use super::val::WordVal;
use super::{Res, WordVm};

impl WordVm<'_> {
    /// Whether the running code has `declare(strict_types=1)`.
    pub fn strict_types(&self) -> bool {
        // A built-in that another one calls is never strict.
        if let [before @ .., call] = self.native_calls.as_slice()
            && (call.is_weak || before.last().is_some_and(|outer| outer.depth == call.depth))
        {
            return false;
        }
        let frame = self.frames.last();
        frame.is_some_and(|f| {
            self.program.functions[f.func_id as usize]
                .source
                .strict_types
        })
    }

    /// Ends the run, because going on would give another answer than PHP.
    pub fn refuse<T>(&mut self, feature: &str) -> Res<T> {
        self.unsupported(feature)
    }

    /// Stops the run when PHP has a built-in class of this name and the host
    /// does not.
    pub fn refuse_lacking(&mut self, class: &str) -> Res {
        self.refuse_lacking_class_named(
            class
                .trim_start_matches('\\')
                .to_ascii_lowercase()
                .as_bytes(),
        )
    }

    /// The array in a variable passed by reference, as one nothing else
    /// holds, so that a built-in can change it. `None` when the argument is
    /// not a reference to an array.
    pub fn array_in(&mut self, reference: WordVal) -> Option<WordVal> {
        if !reference.is_ref() {
            return None;
        }
        let array = self.heap.referent(reference);
        if !array.is_array() {
            return None;
        }
        let own = self.heap.separate(array);
        *self.heap.referent_mut(reference) = own;
        Some(own)
    }

    /// Whether a value is a reference that no typed property holds, so that
    /// any value may be written to it.
    pub fn takes_anything(&self, reference: WordVal) -> bool {
        reference.is_ref() && self.heap.reference_type(reference) == RefType::Any
    }

    /// Assigns to a variable passed by reference. `value` becomes the
    /// variable's.
    pub fn assign_reference(&mut self, reference: WordVal, value: WordVal) -> Res {
        let value = self.value_for_reference(reference, value)?;
        let old = std::mem::replace(self.heap.referent_mut(reference), value);
        self.release(old)
    }

    /// `$left === $right`.
    pub fn same(&self, left: WordVal, right: WordVal) -> bool {
        self.identical(left, right)
    }

    /// Where `$array` holds `$needle`, as `in_array` and `array_search`
    /// compare. `None` when finding out could run code or raise a warning.
    pub fn search(
        &mut self,
        needle: WordVal,
        array: WordVal,
        strict: bool,
    ) -> Option<Option<usize>> {
        let plain = |value: WordVal| {
            value.is_unset()
                || value.is_bool()
                || value.is_int()
                || value.is_float()
                || value.is_string()
        };
        if !strict && !plain(needle) {
            return None;
        }
        let end = self.heap.array_ref(array).map_or(0, WordArray::end);
        self.nests.set(Nesting::Fine);
        for at in 0..end {
            let element = self.heap.array_ref(array)?.at(at);
            if element.is_undef() {
                continue;
            }
            let element = self.heap.deref(element);
            let found = if strict {
                let same = self.identical(needle, element);
                if self.nests.get() != Nesting::Fine {
                    return None;
                }
                same
            } else if plain(element) {
                self.compare(phera_bytecode::BinaryOp::Equal, needle, element)
                    .ok()?
            } else {
                return None;
            };
            if found {
                return Some(Some(at));
            }
        }
        Some(None)
    }

    /// Calls a built-in of the VM itself, such as `class_parents`.
    pub fn call_own(&mut self, name: &str, arguments: &[WordVal]) -> Option<Res<WordVal>> {
        let builtin = super::builtins::find(name)?;
        Some(super::builtins::BUILTINS[builtin as usize].call(self, arguments))
    }

    /// The class of the host's with this name.
    pub fn host_class(&self, name: &str) -> Option<u32> {
        let class = self.class_number(name)?;
        self.classes[class as usize].is(is::HOST).then_some(class)
    }

    /// The class with this name, if it is declared now.
    pub fn class_number(&self, name: &str) -> Option<u32> {
        let lower = name.trim_start_matches('\\').to_ascii_lowercase();
        let word = self.heap.strings.find_interned(lower.as_bytes())?;
        self.class_names.get(&word).copied()
    }

    /// A class's name as it was declared.
    pub fn class_name(&self, class: u32) -> &str {
        self.classes
            .get(class as usize)
            .map_or("", |class| &class.display)
    }

    pub fn class_of(&self, object: WordVal) -> u32 {
        self.heap.object(object).class
    }

    /// An object of one of the host's classes around the host's own state.
    pub fn host_object(&mut self, class: u32, state: Rc<dyn Any>) -> Res<WordVal> {
        let object = self.instantiate(class)?;
        self.heap.object_mut(object).payload = Payload::Host(state);
        Ok(object)
    }

    /// The host's state in an object, if it is of this type.
    pub fn host_state_of<T: Any>(&self, object: WordVal) -> Option<Rc<T>> {
        if !object.is_object() {
            return None;
        }
        match &self.heap.object(object).payload {
            Payload::Host(state) => state.clone().downcast().ok(),
            _ => None,
        }
    }

    /// Gives an object that the program made with `new` its state.
    pub fn set_host_state(&mut self, object: WordVal, state: Rc<dyn Any>) {
        self.heap.object_mut(object).payload = Payload::Host(state);
    }

    /// Sets a property the host declared. `value` becomes the object's.
    pub fn set_host_property(&mut self, object: WordVal, at: usize, value: WordVal) {
        let old = std::mem::replace(&mut self.heap.object_mut(object).slots[at], value);
        self.drop_quietly(old);
    }

    /// Throws an exception of a class the program may have declared under
    /// another meaning: `None` when the class does not exist here.
    pub fn throw_named<T>(&mut self, class: &str, message: &[u8], code: WordVal) -> Option<Res<T>> {
        let class = self.class_number(class)?;
        if !self.classes[class as usize].is(is::THROWABLE) {
            return None;
        }
        let exception = match self.instantiate(class) {
            Ok(exception) => exception,
            Err(error) => return Some(Err(error)),
        };
        let message = self.heap.strings.create(message);
        let slots = &mut self.heap.object_mut(exception).slots;
        slots[super::classes::exception_slot::MESSAGE] = message;
        slots[super::classes::exception_slot::CODE] = code;
        Some(self.throw(exception))
    }

    /// Refuses what this VM cannot see of the host's objects.
    pub(super) fn refuse_host_object(&mut self, object: WordVal, what: &str) -> Res {
        let class = self.heap.object(object).class;
        if self.classes[class as usize].is(is::HOST) {
            return self.unsupported(what);
        }
        Ok(())
    }
}
