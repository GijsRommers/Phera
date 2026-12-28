//! SPL sorts preserve keys and use the same comparisons as PHP's array sort methods.
//!
//! ```php
//! $a = new ArrayObject(['b' => 2, 'a' => 1]);
//! $a->asort();
//! ```

use phera_extension_api::value::Shared;
use std::cell::RefCell;

use phera_extension_api::{Context, LocalFuture, NativeError, NativeFn, NativeResult, Value};

use super::state::{self, Target};
use crate::receiver;

fn replace(
    object: &phera_extension_api::Object,
    array: &RefCell<Value>,
) -> Result<(), phera_extension_api::NativeError> {
    if let Value::Array(array) = &*array.try_borrow().map_err(|_| crate::busy())? {
        Target::of(object)?.update(|target| {
            *target = array.as_ref().clone();
            Ok(())
        })?;
    }
    Ok(())
}

fn sort<'a>(
    context: &'a mut dyn Context,
    object: Option<Shared<phera_extension_api::Object>>,
    mut args: Vec<Value>,
    name: &'static str,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let this = object;
        let object = receiver(this.as_ref())?;
        if matches!(name, "uasort" | "uksort") {
            let callable = super::dimensions::arg(&args, 0);
            context.load_callback(&callable).await?;
            context.validate_callback(name, 2, "callback", &callable)?;
        }
        state::check_mutable(object)?;
        let array = Shared::new(RefCell::new(Value::Array(Target::of(object)?.copy()?)));
        let handler = phera_ext_standard::associative_sort(name)
            .and_then(|entry| match entry.handler {
                NativeFn::Async(handler) => Some(handler),
                _ => None,
            })
            .ok_or_else(|| NativeError::error("Missing SPL sort function"))?;
        args.insert(0, Value::Reference(array.clone()));
        state::update(object, |state| {
            state.sorting = true;
            Ok(())
        })?;
        let method = match (state::base(object), name) {
            (super::ITERATOR, "uasort") => Some("ArrayIterator->uasort"),
            (super::ITERATOR, "uksort") => Some("ArrayIterator->uksort"),
            (_, "uasort") => Some("ArrayObject->uasort"),
            (_, "uksort") => Some("ArrayObject->uksort"),
            _ => None,
        };
        if let Some(method) = method {
            context.push_callback_frame(method, this.clone(), args[1..].to_vec());
            context.push_callback_frame(name, None, args.clone());
        }
        let result = handler(context, args).await;
        if method.is_some() {
            context.pop_callback_frame();
            context.pop_callback_frame();
        }
        state::update(object, |state| {
            state.sorting = false;
            Ok(())
        })?;
        replace(object, &array)?;
        result
    })
}

pub(super) fn asort(
    context: &mut dyn Context,
    this: Option<Shared<phera_extension_api::Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    sort(context, this, args, "asort")
}

pub(super) fn ksort(
    context: &mut dyn Context,
    this: Option<Shared<phera_extension_api::Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    sort(context, this, args, "ksort")
}

pub(super) fn natsort(
    context: &mut dyn Context,
    this: Option<Shared<phera_extension_api::Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    sort(context, this, args, "natsort")
}

pub(super) fn natcasesort(
    context: &mut dyn Context,
    this: Option<Shared<phera_extension_api::Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    sort(context, this, args, "natcasesort")
}

pub(super) fn uasort(
    context: &mut dyn Context,
    this: Option<Shared<phera_extension_api::Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    sort(context, this, args, "uasort")
}

pub(super) fn uksort(
    context: &mut dyn Context,
    this: Option<Shared<phera_extension_api::Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    sort(context, this, args, "uksort")
}
