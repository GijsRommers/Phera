//! PHP iterator instructions instruction handlers, separate from dispatch.

use phera_bytecode::{IterId, PathId, Reg};
use phera_extension_api::NativeError;
use phera_value::Value;

use crate::Vm;

impl Vm {
    /// Implements PHP IterStartReference semantics outside the dispatch loop.
    pub(crate) fn start_reference_iterator(
        &mut self,
        iterator: IterId,
        path: PathId,
        subject: Reg,
    ) -> Result<bool, NativeError> {
        let place = self.path(path)?;
        // A missing element becomes null, as in any other reference to it.
        // A missing variable stays missing.
        let base = place.base()?;
        let variable = place.steps()?.next().is_none()
            && !matches!(base, phera_bytecode::PathBase::GlobalNamed { .. });
        let missing = if variable {
            crate::access_mode::Missing::Warn
        } else {
            crate::access_mode::Missing::Silent
        };
        let value = self.read_place(&place, missing)?;
        if variable
            && let phera_bytecode::PathBase::Register(register) = base
            && self
                .current()
                .and_then(|frame| frame.slots(&self.registers).get(register.index()))
                .is_some_and(|slot| slot.is_none())
        {
            self.set(subject, Value::Null);
            self.iter_start_reference(iterator, crate::AccessPath::local(subject))?;
            return Ok(true);
        }
        if let phera_value::Value::Object(ref object) = value {
            if object.class.is_traversable() || object.lazy().is_some() {
                self.set(subject, value);
                return Ok(false);
            }
            if let Some(class) = self.hooked_property_class(object) {
                self.start_hooked_property_iteration(
                    iterator,
                    object.clone(),
                    class,
                    crate::access_mode::Binding::ByReference,
                );
                return Ok(true);
            }
        }
        drop(value);
        let reference = self.reference(&place)?;
        self.set(subject, reference);
        self.iter_start_reference(iterator, crate::AccessPath::local(subject))?;
        Ok(true)
    }

    /// A property getter may suspend before foreach receives its subject.
    pub(crate) async fn finish_reference_foreach(
        &mut self,
        iterator: IterId,
        subject: Reg,
        value: Value,
    ) -> Result<(), NativeError> {
        let receiver = match &*value.deref() {
            Value::Object(object) => Some(object.clone()),
            _ => None,
        };
        if let Some(object) = receiver {
            if object.lazy().is_some() {
                return self.lazy_iterator(iterator, Some(subject), object).await;
            }
            if object.class.is_traversable() {
                self.set(subject, Value::Null);
                return self
                    .start_traversable(iterator, Value::Object(object), true)
                    .await;
            }
            if let Some(class) = self.hooked_property_class(&object) {
                self.start_hooked_property_iteration(
                    iterator,
                    object,
                    class,
                    crate::access_mode::Binding::ByReference,
                );
                return Ok(());
            }
        }
        self.set(subject, value);
        self.iter_start_reference(iterator, crate::AccessPath::local(subject))
    }

    /// Implements PHP IterEnd semantics outside the dispatch loop.
    pub(crate) fn end_iterator(&mut self, iterator: IterId) -> Result<(), NativeError> {
        let state = self.call_stack.current_iterators_mut().remove(&iterator.0);
        self.call_stack.settle_iterators();
        if let Some(mut state) = state {
            self.release_iterator_subject(&mut state)?;
        }
        Ok(())
    }
}
