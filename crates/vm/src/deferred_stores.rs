//! What an instruction stores after it raised a diagnostic. PHP runs the
//! script's error handler inside the operation, before the result is
//! written: a handler that throws leaves the target as it was, and what a
//! handler assigns itself is overwritten. A synchronous instruction only
//! queues its diagnostics, so it queues its stores along with them, and
//! [`Vm::drain_error_handlers`] makes them once every handler returned.

use std::cell::RefCell;
use std::rc::Rc;
use phera_value::Shared;

use phera_bytecode::{Reg, Target};
use phera_extension_api::NativeError;
use phera_value::{Flag, PhpArray, Value};

use crate::access_mode::{Binding, Missing};
use crate::held_places::HeldPlace;
use crate::{AccessPath, Vm, inline_stack::InlineStack, path_update::PathKey};

/// The place of an indexed update, resolved before the operation.
pub(crate) struct IndexedStore {
    pub(crate) place: AccessPath,
    pub(crate) register: Option<Reg>,
    pub(crate) keys: InlineStack<PathKey>,
    /// The array the place is in, when finding the place raised something.
    /// Holding it makes a handler that writes to the variable copy it.
    pub(crate) found_in: Option<Shared<PhpArray>>,
    pub(crate) value: Value,
    pub(crate) destination: Reg,
    pub(crate) result: Value,
    /// Whether the result is what is stored, so also after a conversion.
    pub(crate) gives_stored: bool,
}

/// A write to a static property, whose value a declared type has converted
/// with a diagnostic. The property is found by its name again: it is the same
/// one whatever a handler does.
pub(crate) struct StaticStore {
    pub(crate) place: AccessPath,
    pub(crate) register: Reg,
    pub(crate) keys: InlineStack<PathKey>,
    pub(crate) value: Value,
}

/// The variable of a [`DeferredStore::Local`].
pub(crate) enum Local {
    Variable(Reg),
    /// The one that it was a name of before the handlers ran.
    Reference(Rc<RefCell<Value>>),
}

/// One queued store of the current frame.
pub(crate) enum DeferredStore {
    /// The result of an expression.
    Register(Reg, Value),
    /// A variable, through its reference when it has one, and where the
    /// expression that changes it has its result: a value of its own, or
    /// `None` for the value that the variable has then.
    Local(Local, Value, Option<(Reg, Option<Value>)>),
    Indexed(Box<IndexedStore>),
    /// A value that a declared type has converted with a diagnostic, for the
    /// place that was found before.
    Converted(Box<(HeldPlace, Value)>),
    Static(Box<StaticStore>),
    /// A branch whose condition raised the diagnostic, and whether to jump.
    Branch(Target, bool),
}

impl Vm {
    /// Stores the result of an instruction, or queues it behind the handlers
    /// of the diagnostics it raised.
    #[inline]
    pub(crate) fn store_result(&mut self, destination: Reg, value: Value) {
        if self.error_handlers.pending.is_empty() {
            self.set(destination, value);
        } else {
            self.error_handlers
                .stores
                .push(DeferredStore::Register(destination, value));
        }
    }

    /// Assigns the outcome of `$local += ...` or `$local++`, now or behind
    /// the handlers.
    #[inline]
    pub(crate) fn store_local(
        &mut self,
        local: Reg,
        value: Value,
        result: Option<(Reg, Option<Value>)>,
    ) -> Result<(), NativeError> {
        if self.error_handlers.pending.is_empty() {
            return self.finish_local(Local::Variable(local), value, result);
        }
        let local = match self.raw_local(local) {
            Value::Reference(reference) => Local::Reference(reference),
            _ => Local::Variable(local),
        };
        self.error_handlers
            .stores
            .push(DeferredStore::Local(local, value, result));
        Ok(())
    }

    /// Writes the outcome of a compound assignment to an element, now or
    /// behind the handlers.
    pub(crate) fn store_indexed(&mut self, store: IndexedStore) -> Result<(), NativeError> {
        if self.error_handlers.pending.is_empty() {
            return self.finish_indexed_store(store);
        }
        self.error_handlers
            .stores
            .push(DeferredStore::Indexed(Box::new(store)));
        Ok(())
    }

    /// Whether a type that `converted` an assigned value has queued something
    /// for the error handler, on top of `raised` diagnostics: the handler runs
    /// before the write then.
    #[inline]
    pub(crate) fn reports_first(&self, raised: usize, converted: &Option<Value>) -> bool {
        converted.is_some() && self.error_handlers.pending.len() > raised
    }

    /// Queues the write of a value that a declared type has converted behind
    /// the handlers of what it raised: they still see the old value, and one
    /// that throws leaves it.
    #[cold]
    pub(crate) fn write_after_handlers(&mut self, place: HeldPlace, value: Value) {
        self.error_handlers
            .stores
            .push(DeferredStore::Converted(Box::new((place, value))));
    }

    /// Tells the writes that wait on top of `queued` ones that they are an
    /// update's.
    pub(crate) fn waits_for_update(&mut self, queued: usize) {
        for store in self.error_handlers.stores.iter_mut().skip(queued) {
            if let DeferredStore::Converted(store) = store {
                store.0.updates = true;
            }
        }
    }

    fn finish_local(
        &mut self,
        local: Local,
        value: Value,
        result: Option<(Reg, Option<Value>)>,
    ) -> Result<(), NativeError> {
        let stored = match result {
            Some((_, None)) => value.clone(),
            _ => Value::Null,
        };
        let converted = match local {
            Local::Variable(local) => self.assign_and_convert(local, value)?,
            Local::Reference(reference) => {
                self.write_held(HeldPlace::reference(reference), value)?
            }
        };
        if let Some((destination, value)) = result {
            let value = value.or(converted).unwrap_or(stored);
            self.store_result(destination, value);
        }
        Ok(())
    }

    pub(crate) fn finish_store(&mut self, store: DeferredStore) -> Result<(), NativeError> {
        match store {
            DeferredStore::Register(destination, value) => self.set(destination, value),
            DeferredStore::Local(local, value, result) => {
                self.finish_local(local, value, result)?;
            }
            DeferredStore::Indexed(store) => self.finish_indexed_store(*store)?,
            DeferredStore::Converted(store) => {
                let (place, value) = *store;
                self.write_held(place, value)?;
            }
            DeferredStore::Static(store) => {
                let StaticStore {
                    place,
                    register,
                    keys,
                    value,
                } = *store;
                self.write_resolved_place(&place, register, keys, value, Binding::ByValue)?;
            }
            DeferredStore::Branch(target, jumps) => {
                if jumps {
                    self.jump(target)?;
                }
            }
        }
        Ok(())
    }

    /// The array of an update whose place raised a diagnostic (a missing
    /// key). PHP turns null into the array before it reports the key.
    pub(crate) fn update_found_in(&mut self, register: Option<Reg>) -> Option<Shared<PhpArray>> {
        if self.error_handlers.pending.is_empty() {
            return None;
        }
        let register = register?;
        let mut root = self.read_root(register, Missing::Silent);
        if matches!(root, Value::Null | Value::Boolean(Flag::False)) {
            root = Value::from(PhpArray::new());
            self.assign_local(register, root.clone()).ok()?;
        }
        match root {
            Value::Array(array) => Some(array),
            _ => None,
        }
    }

    fn finish_indexed_store(&mut self, mut store: IndexedStore) -> Result<(), NativeError> {
        // The handler of a missing key changed the array: nothing is left
        // to update.
        if let Some((found_in, register)) = store.found_in.take().zip(store.register)
            && !matches!(self.read_root(register, Missing::Silent),
                Value::Array(array) if Shared::ptr_eq(&array, &found_in))
        {
            // In `$rows['a']['b']++` it is the row that is updated and lost.
            let result = if store.keys.iter().nth(1).is_some() {
                store.result
            } else {
                Value::Null
            };
            self.set(store.destination, result);
            return Ok(());
        }
        let converted =
            self.finish_indexed_update(&store.place, store.register, store.keys, store.value)?;
        let result = converted
            .filter(|_| store.gives_stored)
            .unwrap_or(store.result);
        self.store_result(store.destination, result);
        Ok(())
    }
}
