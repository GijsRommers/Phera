//! Foreach opens a cursor, then advances it only after the loop body ran.
//!
//! ```php
//! foreach ($iterator as $value) { break; } // never calls next() or key()
//! ```

use phera_bytecode::{IterId, Reg, Target};
use phera_extension_api::{
    NativeError,
    traversal::{self, IteratorStep},
};
use phera_value::{Value, to_bool};

use crate::{
    Vm,
    calls::frame::{IteratorState, TraversalMode, Walked},
};

impl Vm {
    /// A resumed generator either yields its next element here or enters the
    /// ordinary cursor path at the first instruction that needs the VM.
    pub(crate) fn next_generator_element(
        &mut self,
        iterator: IterId,
        key: Option<Reg>,
        destination: Reg,
    ) -> Result<bool, NativeError> {
        let generator = self
            .call_stack
            .current_iterators_mut()
            .get_mut(iterator.0)
            .filter(|state| state.has_started())
            .and_then(|state| match &state.walked {
                Walked::Traversal {
                    cursor,
                    mode: TraversalMode::Generator,
                } => cursor.generator().cloned(),
                _ => None,
            });
        let Some(generator) = generator else {
            return Ok(false);
        };
        let Some(next) = self.resume_generator_element(&generator, key.is_some()) else {
            return Ok(false);
        };
        let (element, index) = next?;
        self.set_iteration_target(destination, element)?;
        if let Some((key, index)) = key.zip(index) {
            self.set_iteration_target(key, index.deref().clone())?;
        }
        Ok(true)
    }

    pub(crate) async fn start_traversable(
        &mut self,
        iterator: IterId,
        subject: Value,
        by_reference: bool,
    ) -> Result<(), NativeError> {
        let Value::Object(object) = subject else {
            return Err(internal_error!("traversal subject"));
        };
        if !by_reference && self.start_iterated(iterator, &object) {
            return Ok(());
        }
        let cursor = self.make_traversal(object, by_reference).await?;
        self.begin_traversal(iterator, cursor, by_reference).await
    }

    /// Rewinds `cursor`, which a loop is to walk.
    pub(crate) async fn begin_traversal(
        &mut self,
        iterator: IterId,
        mut cursor: Box<dyn traversal::Traversal>,
        by_reference: bool,
    ) -> Result<(), NativeError> {
        traversal::step(cursor.as_mut(), self, IteratorStep::Rewind).await?;
        let valid = to_bool(&traversal::step(cursor.as_mut(), self, IteratorStep::Valid).await?);
        let mode = if by_reference {
            TraversalMode::Reference
        } else if cursor.generator().is_some() {
            TraversalMode::Generator
        } else {
            TraversalMode::Value
        };
        let walked = match valid {
            true => Walked::Traversal { cursor, mode },
            false => Walked::Nothing,
        };
        self.call_stack
            .current_iterators_mut()
            .insert(iterator.0, IteratorState::over(walked));
        Ok(())
    }

    pub(crate) async fn next_traversable(
        &mut self,
        iterator: IterId,
        key: Option<Reg>,
        destination: Reg,
        end: Target,
    ) -> Result<(), NativeError> {
        if self
            .next_hooked_property(iterator, key, destination, end)
            .await?
        {
            return Ok(());
        }
        if self
            .next_iterated(iterator, key, destination, end)
            .await?
        {
            return Ok(());
        }
        let mut state = self
            .call_stack
            .current_iterators_mut()
            .remove(&iterator.0)
            .ok_or_else(|| internal_error!("missing Traversable iterator"))?;
        let started = state.has_started();
        let Walked::Traversal { cursor, mode } = &mut state.walked else {
            return Err(internal_error!("missing Traversable cursor"));
        };
        let cursor = cursor.as_mut();
        if started {
            traversal::step(cursor, self, IteratorStep::Advance).await?;
            if !to_bool(&traversal::step(cursor, self, IteratorStep::Valid).await?) {
                return self.jump(end);
            }
        }
        let (value, index) = traversal::current(cursor, self, key.is_some()).await?;
        let by_reference = *mode == TraversalMode::Reference;
        state.next = 1;
        self.call_stack
            .current_iterators_mut()
            .insert(iterator.0, state);
        if !by_reference {
            self.set_iteration_target(destination, value.deref().clone())?;
        } else if value.is_reference() {
            self.set(destination, value);
        } else {
            return Err(crate::traversal::reference_error());
        }
        if let Some((key, index)) = key.zip(index) {
            self.set_iteration_target(key, index.deref().clone())?;
        }
        Ok(())
    }
}
