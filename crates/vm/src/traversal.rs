//! Shared cursor acquisition for foreach, iterator functions and unpacking.
//!
//! ```php
//! foreach ($aggregate as $key => $value) { /* getIterator() first */ }
//! ```

mod declared;

use std::rc::Rc;

use phera_extension_api::{
    Context, NativeError, NativeIterator, NativeResult,
    traversal::{AdvanceEntry, IteratorStep, StepFuture, Traversal, TraversalResult},
};
use phera_value::{Object, Value};

use crate::{Vm, classes::operations::ClassOperations};

enum Cursor {
    Php(Rc<Object>, Option<AdvanceEntry>),
    Native(Box<dyn NativeIterator>),
}

impl Traversal for Cursor {
    fn next_entry(&mut self, with_key: bool) -> Option<(Value, Option<Value>)> {
        match self {
            Self::Native(iterator) => iterator.next_entry(with_key),
            Self::Php(..) => None,
        }
    }

    fn advance_entry(&mut self, with_key: bool, depth: u8) -> Option<(Value, Option<Value>)> {
        match self {
            Self::Native(iterator) => iterator.next_entry(with_key),
            // Leave deeply nested stacks to the ordinary VM call path.
            Self::Php(object, Some(advance)) if depth < 8 => {
                let (value, key) = advance(object, depth + 1)?;
                Some((value, with_key.then_some(key)))
            }
            Self::Php(..) => None,
        }
    }

    fn step_native(
        &mut self,
        context: &mut dyn Context,
        operation: IteratorStep,
    ) -> Option<NativeResult> {
        match self {
            Self::Native(iterator) if !iterator.needs_input(operation) => {
                Some(native_step(iterator.as_mut(), context, operation))
            }
            _ => None,
        }
    }

    fn step<'a>(
        &'a mut self,
        context: &'a mut dyn Context,
        operation: IteratorStep,
    ) -> StepFuture<'a> {
        match self {
            Self::Php(object, _) => php_step(context, object, operation),
            Self::Native(iterator) => step_native_cursor(iterator.as_mut(), context, operation),
        }
    }
}

fn php_step<'a>(
    context: &'a mut dyn Context,
    object: &Rc<Object>,
    operation: IteratorStep,
) -> StepFuture<'a> {
    StepFuture::Pending(context.call_protocol_method(
        object.clone(),
        match operation {
            IteratorStep::Rewind => "rewind",
            IteratorStep::Advance => "next",
            IteratorStep::Valid => "valid",
            IteratorStep::Current => "current",
            IteratorStep::Key => "key",
        },
        Vec::new(),
    ))
}

pub(crate) fn step_native_cursor<'a>(
    iterator: &'a mut dyn NativeIterator,
    context: &'a mut dyn Context,
    operation: IteratorStep,
) -> StepFuture<'a> {
    if iterator.needs_input(operation) {
        StepFuture::Pending(Box::pin(async move {
            iterator.read_input(context, operation).await?;
            native_step(iterator, context, operation)
        }))
    } else {
        StepFuture::ready(native_step(iterator, context, operation))
    }
}

fn native_step(
    iterator: &mut dyn NativeIterator,
    context: &mut dyn Context,
    operation: IteratorStep,
) -> NativeResult {
    match operation {
        IteratorStep::Rewind => iterator.rewind(context).map(|()| Value::Null),
        IteratorStep::Advance => iterator.advance(context).map(|()| Value::Null),
        IteratorStep::Valid => iterator.valid(context).map(Value::Bool),
        IteratorStep::Current => iterator.current(context),
        IteratorStep::Key => iterator.key(context),
    }
}

pub(crate) fn reference_error() -> NativeError {
    NativeError::error("An iterator cannot be used with foreach by reference")
}

impl Vm {
    /// Aggregate chains resolve without growing a Rust stack.
    pub(crate) async fn make_traversal(
        &mut self,
        mut object: Rc<Object>,
        by_reference: bool,
    ) -> TraversalResult {
        for level in 0.. {
            let class = self
                .classes
                .for_object(&object)
                .ok_or_else(|| internal_error!("traversal class"))?;
            if crate::generators::generator_object(&object) {
                return Ok(Box::new(crate::generators::class::Cursor::open(
                    object,
                    by_reference,
                )?));
            }
            let factory = class.hooks.as_ref().and_then(|hooks| {
                if by_reference {
                    hooks.iterator_by_reference
                } else {
                    hooks.iterator
                }
            });
            if let Some(factory) = factory {
                let cursor = factory(self, object)?;
                return Ok(Box::new(Cursor::Native(cursor)));
            }
            if class.operations.has(ClassOperations::ITERATOR) {
                if by_reference {
                    return Err(reference_error());
                }
                if let Some(cursor) = declared::Declared::link(self, &class, &object) {
                    return Ok(Box::new(cursor));
                }
                let advance = class
                    .hooks
                    .as_ref()
                    .and_then(|hooks| hooks.iterator_advance);
                return Ok(Box::new(Cursor::Php(object, advance)));
            }
            let invalid = || {
                NativeError::throw(
                    "Exception",
                    format!(
                        "Objects returned by {}::getIterator() must be traversable or implement interface Iterator",
                        class.display_name()
                    ),
                )
            };
            if !class.operations.has(ClassOperations::AGGREGATE) {
                return Err(invalid());
            }
            self.nested_call(level, 0)?;
            let value = self
                .call_protocol_method(object.clone(), "getIterator", Vec::new())
                .await?;
            let Value::Object(iterator) = value.deref().clone() else {
                return Err(invalid());
            };
            if !iterator.class.is_traversable() || Rc::ptr_eq(&iterator, &object) {
                return Err(invalid());
            }
            object = iterator;
        }
        Err(internal_error!("end of an iterator chain"))
    }
}
