//! Native functions consume Traversable objects without collecting them first.
//!
//! ```php
//! iterator_count($items);         // advances without calling current() or key()
//! iterator_to_array($items, false); // calls current(), skips key()
//! ```

use crate::{Context, LocalFuture, NativeError, NativeResult, Value};
use phera_value::Object;
use phera_value::Shared;
use std::{future::Future, pin::Pin, task::Poll};

#[derive(Clone, Copy)]
pub enum IteratorStep {
    Rewind,
    Advance,
    Valid,
    Current,
    Key,
}

/// Advance an adapter whose current row has already been read. The depth
/// bounds synchronous calls through nested adapters. Returning None must
/// leave every cursor and cached row unchanged.
pub type AdvanceEntry = fn(&Object, u8) -> Option<(Value, Value)>;

/// A request-local iterator. Values and keys are fetched separately so each language
/// operation calls only the methods PHP calls, in the same order.
pub trait Traversal {
    /// Combined foreach entry from a cursor which can run without the VM.
    fn next_entry(&mut self, _with_key: bool) -> Option<(Value, Option<Value>)> {
        None
    }

    /// After current() has been read, a wrapper can request the following
    /// entry from its inner traversal without losing the inner key.
    fn advance_entry(&mut self, with_key: bool, _depth: u8) -> Option<(Value, Option<Value>)> {
        self.next_entry(with_key)
    }

    /// Native cursors can complete a step without allocating a future.
    fn step_native(
        &mut self,
        _context: &mut dyn Context,
        _operation: IteratorStep,
    ) -> Option<NativeResult> {
        None
    }

    /// The VM can advance this cursor directly if its generator is suspended.
    fn generator(&self) -> Option<&Shared<Object>> {
        None
    }

    fn step<'a>(
        &'a mut self,
        context: &'a mut dyn Context,
        operation: IteratorStep,
    ) -> StepFuture<'a>;
}

/// PHP method calls may wait. A native cursor or a suspended generator can
/// complete a step without allocating a future.
pub enum StepFuture<'a> {
    Ready(std::future::Ready<NativeResult>),
    Pending(LocalFuture<'a, NativeResult>),
}

impl<'a> StepFuture<'a> {
    pub fn ready(result: NativeResult) -> Self {
        Self::Ready(std::future::ready(result))
    }

    /// Native PHP methods use the extension API's asynchronous method ABI.
    pub fn into_local_future(self) -> LocalFuture<'a, NativeResult> {
        match self {
            Self::Ready(ready) => Box::pin(ready),
            Self::Pending(future) => future,
        }
    }
}

impl Future for StepFuture<'_> {
    type Output = NativeResult;

    fn poll(self: Pin<&mut Self>, context: &mut std::task::Context<'_>) -> Poll<NativeResult> {
        match self.get_mut() {
            Self::Ready(ready) => Pin::new(ready).poll(context),
            Self::Pending(future) => future.as_mut().poll(context),
        }
    }
}

pub type TraversalResult = Result<Box<dyn Traversal>, NativeError>;

/// Poll only iterators whose operations can call PHP.
pub async fn step(
    iterator: &mut dyn Traversal,
    context: &mut dyn Context,
    operation: IteratorStep,
) -> NativeResult {
    match iterator.step_native(context, operation) {
        Some(result) => result,
        None => iterator.step(context, operation).await,
    }
}

/// Read the current element without observing an unused key.
pub async fn current(
    iterator: &mut dyn Traversal,
    context: &mut dyn Context,
    with_key: bool,
) -> Result<(Value, Option<Value>), NativeError> {
    let value = step(iterator, context, IteratorStep::Current).await?;
    let key = if with_key {
        Some(step(iterator, context, IteratorStep::Key).await?)
    } else {
        None
    };
    Ok((value, key))
}
