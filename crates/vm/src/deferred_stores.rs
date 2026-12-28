//! What an instruction stores after it raised a diagnostic. PHP runs the
//! script's error handler inside the operation, before the result is
//! written: a handler that throws leaves the target as it was, and what a
//! handler assigns itself is overwritten. A synchronous instruction only
//! queues its diagnostics, so it queues its stores along with them, and
//! [`Vm::drain_error_handlers`] makes them once every handler returned.

use phera_value::Shared;

use phera_bytecode::{Reg, Target};
use phera_extension_api::NativeError;
use phera_value::{Flag, PhpArray, Value};

use crate::access_mode::Missing;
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
}

/// One queued store of the current frame.
pub(crate) enum DeferredStore {
    /// The result of an expression.
    Register(Reg, Value),
    /// A variable, through its reference when it has one, and the value of
    /// the expression that changes it when that is used.
    Local(Reg, Value, Option<(Reg, Value)>),
    Indexed(Box<IndexedStore>),
    /// A branch whose condition raised the diagnostic, and whether to jump.
    Branch(Target, bool),
    /// Publish an initializer only after its diagnostic handlers return.
    ClassConstant(crate::classes::class_state::ConstantSlot, Value),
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
        result: Option<(Reg, Value)>,
    ) -> Result<(), NativeError> {
        let store = DeferredStore::Local(local, value, result);
        if self.error_handlers.pending.is_empty() {
            return self.finish_store(store);
        }
        self.error_handlers.stores.push(store);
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

    pub(crate) fn finish_store(&mut self, store: DeferredStore) -> Result<(), NativeError> {
        match store {
            DeferredStore::ClassConstant(slot, value) => {
                self.class_states
                    .set_constant(slot, crate::classes::ConstantState::Ready(value));
            }
            DeferredStore::Register(destination, value) => self.set(destination, value),
            DeferredStore::Local(local, value, result) => {
                self.assign_local(local, value)?;
                if let Some((destination, value)) = result {
                    self.set(destination, value);
                }
            }
            DeferredStore::Indexed(store) => self.finish_indexed_store(*store)?,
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
        self.finish_indexed_update(&store.place, store.register, store.keys, store.value)?;
        self.set(store.destination, store.result);
        Ok(())
    }
}
