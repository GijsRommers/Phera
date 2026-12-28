//! Array functions, and the helpers several of them share: building a list,
//! copying entries with or without their integer keys, and changing the
//! array behind a by-reference parameter.

use phera_extension_api::value::Shared;

use phera_extension_api::{ArrayKey, NativeError, PhpArray, Registry, Value, args};

pub(crate) mod build;
mod callback;
mod callback_sets;
mod callback_sort;
pub(crate) mod combine;
mod combine_recursive;
mod filter;
mod find;
pub(crate) mod keys;
mod multisort;
mod ordering;
mod pointer;
mod range;
mod range_endpoint;
mod range_values;
pub(crate) mod search;
mod sets;
pub(crate) mod slice;
mod sort;

/// Registered implementations shared with the SPL array containers.
pub fn associative_sort(name: &str) -> Option<phera_extension_api::FunctionEntry> {
    sort::FUNCTIONS
        .iter()
        .chain(callback_sort::FUNCTIONS)
        .find(|entry| entry.name == name)
        .copied()
}

pub(crate) mod stack;
mod tables;
mod walk;
pub(crate) use phera_extension_api::zend_sort;

pub(crate) fn register(registry: &mut Registry) {
    multisort::register(registry);
    filter::register_sync_selectors(registry);
    build::register_lean_selectors(registry);
    keys::register_sync_selectors(registry);
    search::register_sync_selectors(registry);
    sets::register_sync_selectors(registry);
    sort::register_quiet(registry);
    tables::register_sync_selectors(registry);
    tables::register_quiet(registry);
    let modules = [
        build::FUNCTIONS,
        callback_sort::FUNCTIONS,
        combine::FUNCTIONS,
        filter::FUNCTIONS,
        find::FUNCTIONS,
        keys::FUNCTIONS,
        pointer::FUNCTIONS,
        range::FUNCTIONS,
        sets::FUNCTIONS,
        slice::FUNCTIONS,
        sort::FUNCTIONS,
        stack::FUNCTIONS,
        tables::FUNCTIONS,
        walk::FUNCTIONS,
    ];
    for entry in modules.into_iter().flatten() {
        registry.function(*entry);
    }
    for functions in [
        build::IN_PLACE,
        combine::IN_PLACE,
        keys::IN_PLACE,
        range::IN_PLACE,
        sets::IN_PLACE,
        slice::IN_PLACE,
        stack::IN_PLACE,
        tables::IN_PLACE,
    ] {
        registry.read_in_place(functions);
    }
    // Their callbacks are not declared as such, so this says that the
    // functions are in their traces.
    for entry in callback_sets::FUNCTIONS {
        registry.function_with_native_frame(*entry);
    }
}

/// What happens to integer keys when entries are copied into a new array;
/// string keys are always kept.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum IntegerKeys {
    /// Numbered again from 0, as `array_slice` does by default.
    Renumber,
    Preserve,
}

impl IntegerKeys {
    /// From a `$preserve_keys` argument.
    fn preserve_if(preserve: bool) -> Self {
        if preserve {
            Self::Preserve
        } else {
            Self::Renumber
        }
    }
}

/// Copy a source entry with PHP's one-owner reference separation.
fn append_copy(
    source: &PhpArray,
    result: &mut PhpArray,
    key: ArrayKey,
    value: &Value,
    keys: IntegerKeys,
) -> Result<(), NativeError> {
    append_value(result, key, source.copy_element(value), keys)
}

fn append_value(
    result: &mut PhpArray,
    key: ArrayKey,
    value: Value,
    keys: IntegerKeys,
) -> Result<(), NativeError> {
    if keys == IntegerKeys::Preserve || !matches!(key, ArrayKey::Int(_)) {
        result.insert(key, value);
    } else {
        result.push(value)?;
    }
    Ok(())
}

/// Appends one entry to `result`, keeping or renumbering its key.
pub(super) fn append_entry(
    result: &mut PhpArray,
    key: ArrayKey,
    value: &Value,
    keys: IntegerKeys,
) -> Result<(), NativeError> {
    append_value(result, key, value.clone(), keys)
}

/// Runs `change` on the array behind the by-reference parameter 0, as
/// `sort($array)` and `array_push($array, …)` need.
///
/// The VM passes a by-reference parameter as a reference and has checked
/// that it holds an array. Should a caller ever break that, or should the
/// variable already be borrowed, the script gets an `Error`. Clone entries
/// that may refer back to the array and resolve them after this call returns.
pub(super) fn change_array_argument<T>(
    arguments: &[impl args::Slot],
    change: impl FnOnce(&mut PhpArray) -> Result<T, NativeError>,
) -> Result<T, NativeError> {
    let variable = args::reference(arguments, 0).ok_or_else(not_a_variable)?;
    let mut value = variable.try_borrow_mut().map_err(|_| variable_in_use())?;
    match &mut *value {
        Value::Array(array) => change(Shared::make_mut(array)),
        _ => Err(not_a_variable()),
    }
}

/// The by-reference array parameter did not arrive as a variable holding an
/// array, which the VM rules out before a native function runs.
pub(super) fn not_a_variable() -> NativeError {
    NativeError::error("Internal error: a by-reference array argument is not an array variable")
}

/// The variable is being read or written further up the same call.
pub(super) fn variable_in_use() -> NativeError {
    NativeError::error("Internal error: the array variable is already in use")
}

/// A PHP list, `[0 => $a, 1 => $b, …]`, of these values.
pub(crate) fn list(values: impl IntoIterator<Item = Value>) -> PhpArray {
    let values = values.into_iter();
    let capacity = values.size_hint().0;
    PhpArray::from_values(values, capacity)
}
