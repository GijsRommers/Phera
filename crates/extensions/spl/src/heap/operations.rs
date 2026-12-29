//! Heap foreach removes each element when advancing.
//!
//! ```php
//! foreach ($heap as $remaining => $top) { echo $top; }
//! var_dump($heap->isEmpty()); // true
//! ```

use phera_extension_api::value::Shared;

use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeIterator, NativeResult, Object, Value, args,
    traversal::IteratorStep,
};

use super::{
    Entry, Extract, PRIORITY_QUEUE, Status,
    callbacks::Method,
    read, runtime,
    sift::{self, Change},
    update,
};
use crate::{This, receiver};

pub(super) fn insert(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let object = receiver(this.as_ref())?;
        let mut arguments = arguments.into_iter();
        let data = arguments.next().unwrap_or(Value::Null);
        let priority = arguments.next();
        Method::Insert(Entry { data, priority })
            .apply(context, object)
            .await?;
        Ok(Value::Bool(true))
    })
}

pub(super) fn extract(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let object = receiver(this.as_ref())?;
        let flags = read(object, |heap| heap.projection(object))?;
        let entry = Method::Extract
            .apply(context, object)
            .await?
            .ok_or_else(|| runtime("Can't extract from an empty heap"))?;
        Ok(flags.project(entry.item()))
    })
}

/// A subclass may provide its own comparator, even for scalar weights.
fn native_order(object: &Object) -> Option<bool> {
    match object.class.name() {
        "SplMinHeap" => Some(true),
        "SplMaxHeap" | PRIORITY_QUEUE => Some(false),
        _ => None,
    }
}

pub(super) fn insert_direct(object: &Object, args: &[Option<Value>]) -> Option<Value> {
    let reverse = native_order(object)?;
    let entry = match args {
        [Some(value)] if sift::direct_weight(value) => Entry {
            data: value.duplicate(),
            priority: None,
        },
        [Some(data), Some(priority)] if sift::direct_weight(priority) => Entry {
            data: crate::native_state::copy_value(data),
            priority: Some(priority.duplicate()),
        },
        _ => return None,
    };
    crate::native_state::update_or_start(object, |heap| {
        sift::apply_direct(heap, Change::Insert(entry), reverse)?;
        Some(Value::Bool(true))
    })
}

pub(super) fn extract_direct(object: &Object, _: &[Option<Value>]) -> Option<Value> {
    let reverse = native_order(object)?;
    crate::native_state::update_present(object, |heap: &mut super::Heap| {
        let entry = sift::apply_direct(heap, Change::Remove, reverse)??;
        Some(match heap.extract {
            Extract::Heap | Extract::Data if !entry.data.is_reference() => entry.data,
            flags => flags.project(entry.item()),
        })
    })
}

pub(super) enum Peek {
    Top,
    Current,
}

pub(super) fn peek(object: &Object, mode: Peek) -> NativeResult {
    read(object, |heap| {
        heap.validate(false)?;
        let Some(entry) = heap.items.get(0) else {
            return match mode {
                Peek::Top => Err(runtime("Can't peek at an empty heap")),
                Peek::Current => Ok(Value::Null),
            };
        };
        Ok(heap.projection(object).project(entry))
    })?
}

pub(super) fn top(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    peek(receiver(this)?, Peek::Top)
}

pub(super) fn current(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    peek(receiver(this)?, Peek::Current)
}

pub(super) fn rewind(_: &mut dyn Context, _: This<'_>, _: &[Value]) -> NativeResult {
    Ok(Value::Null)
}

pub(super) fn next(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        Method::Next
            .apply(context, receiver(this.as_ref())?)
            .await?;
        Ok(Value::Null)
    })
}

pub(super) fn native_count(_: &mut dyn Context, object: &Object) -> Result<i64, NativeError> {
    read(object, |heap| heap.items.len() as i64)
}

pub(super) fn count(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    stored_count(receiver(this)?)
}

pub(super) fn stored_count(object: &Object) -> NativeResult {
    read(object, |heap| Value::Int(heap.items.len() as i64))
}

pub(super) fn is_valid(object: &Object) -> NativeResult {
    read(object, |heap| Value::Bool(!heap.items.is_empty()))
}

pub(super) fn holds_nothing(object: &Object) -> NativeResult {
    read(object, |heap| Value::Bool(heap.items.is_empty()))
}

pub(super) fn valid(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    is_valid(receiver(this)?)
}

pub(super) fn is_empty(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    holds_nothing(receiver(this)?)
}

pub(super) fn current_key(object: &Object) -> NativeResult {
    read(object, |heap| Value::Int(heap.items.len() as i64 - 1))
}

pub(super) fn key(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    current_key(receiver(this)?)
}

pub(super) fn recover(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    update(receiver(this)?, |heap| {
        if matches!(heap.status, Status::Corrupted) {
            heap.status = Status::Ready;
        }
        Value::Bool(true)
    })
}

pub(super) fn corrupted(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    read(receiver(this)?, |heap| {
        Value::Bool(matches!(heap.status, Status::Corrupted))
    })
}

pub(super) fn set_flags(_: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let flags = args::int(arguments, 0).unwrap_or_default();
    let flags = Extract::from_flags(flags)
        .ok_or_else(|| runtime("Must specify at least one extract flag"))?;
    update(receiver(this)?, |heap| {
        heap.extract = flags;
        Value::Int(flags.flags())
    })
}

pub(super) fn get_flags(_: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    read(receiver(this)?, |heap| Value::Int(heap.extract.flags()))
}

pub(super) fn compare_max(context: &mut dyn Context, _: This<'_>, args: &[Value]) -> NativeResult {
    sift::compare_values(context, args::value(args, 0), args::value(args, 1), false)
}

pub(super) fn compare_min(context: &mut dyn Context, _: This<'_>, args: &[Value]) -> NativeResult {
    sift::compare_values(context, args::value(args, 0), args::value(args, 1), true)
}

pub(super) fn cursor(
    context: &mut dyn Context,
    object: Shared<Object>,
) -> Result<Box<dyn NativeIterator>, NativeError> {
    Ok(Box::new(Cursor {
        reverse: native_order(&object),
        user_compare: context.is_user_method(&object, "compare"),
        object,
        started: false,
    }))
}

struct Cursor {
    object: Shared<Object>,
    reverse: Option<bool>,
    user_compare: bool,
    started: bool,
}

impl NativeIterator for Cursor {
    fn needs_input(&self, operation: IteratorStep) -> bool {
        self.user_compare && matches!(operation, IteratorStep::Advance)
    }

    fn read_input<'a>(
        &'a mut self,
        context: &'a mut dyn Context,
        _: IteratorStep,
    ) -> LocalFuture<'a, Result<(), NativeError>> {
        Box::pin(async move {
            sift::apply_user(context, &self.object, Change::Remove)
                .await
                .map(drop)
        })
    }

    fn rewind(&mut self, _: &mut dyn Context) -> Result<(), NativeError> {
        self.started = false;
        Ok(())
    }
    fn advance(&mut self, context: &mut dyn Context) -> Result<(), NativeError> {
        if self.user_compare {
            // read_input already completed the removal, including callbacks.
            return Ok(());
        }
        sift::apply_native(context, &self.object, Change::Remove).map(drop)
    }
    fn valid(&mut self, _: &mut dyn Context) -> Result<bool, NativeError> {
        read(&self.object, |heap| !heap.items.is_empty())
    }
    fn current(&mut self, _: &mut dyn Context) -> NativeResult {
        self.started = true;
        peek(&self.object, Peek::Current)
    }
    fn key(&mut self, _: &mut dyn Context) -> NativeResult {
        current_key(&self.object)
    }

    fn next_entry(&mut self, with_key: bool) -> Option<(Value, Option<Value>)> {
        let reverse = self.reverse?;
        let row = update(&self.object, |heap| {
            // Declining must leave the top in place. In particular, let the
            // ordinary advance remove the final entry and report exhaustion.
            if heap.items.len() <= usize::from(self.started)
                || !matches!(heap.status, Status::Ready)
            {
                return None;
            }
            if self.started {
                // Dropping queue data may run a destructor before the next read.
                if matches!(
                    heap.items.get(0)?.data,
                    Value::Array(_) | Value::Object(_) | Value::Resource(_) | Value::Reference(_)
                ) {
                    return None;
                }
                sift::apply_direct(heap, Change::Remove, reverse)?;
            }
            let value = heap.extract.project(heap.items.get(0)?);
            let key = with_key.then_some(Value::Int(heap.items.len() as i64 - 1));
            Some((value, key))
        })
        .ok()??;
        self.started = true;
        Some(row)
    }
}

pub(super) fn base(object: &Object) -> &'static str {
    if object.class.is_instance_of(PRIORITY_QUEUE) {
        PRIORITY_QUEUE
    } else {
        super::HEAP
    }
}
