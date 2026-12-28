//! `$stmt->execute([$uuid])` runs the object's `__toString()`, which can use
//! the statement itself, so nothing here holds a borrow of it while waiting.

use phera_extension_api::value::Shared;
use std::cell::RefCell;

use phera_extension_api::{Context, NativeError, PhpArray, Value};

use crate::errors::ErrorState;
use crate::parameters::{Binding, Bindings, ParameterType, execute_key};
use crate::statement::Statement;

/// Registers the array of `execute()` one by one, as PHP does, when it holds
/// objects or variables, which PHP converts in place. Returns false for an
/// array of plain values: the driver reads those directly.
pub async fn register_all(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    params: &Value,
) -> Result<bool, NativeError> {
    let array = match &*params.deref() {
        Value::Array(array)
            if array
                .iter()
                .any(|(_, value)| matches!(value, Value::Object(_) | Value::Reference(_))) =>
        {
            array.clone()
        }
        _ => return Ok(false),
    };
    // Boxed, as every execution keeps room for the state of this call.
    Box::pin(register_each(context, state, array)).await?;
    Ok(true)
}

async fn register_each(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    array: Shared<PhpArray>,
) -> Result<(), NativeError> {
    {
        let mut statement = state.borrow_mut();
        statement.close_cursor();
        statement.error = ErrorState::Success;
        statement.bindings = Bindings::default();
    }
    for (param, value) in array.iter() {
        let key = execute_key(&param)?;
        let mut binding = Binding {
            value: value.clone(),
            kind: ParameterType::String,
        };
        binding.register(context).await?;
        state.borrow_mut().bindings.insert(key, binding);
    }
    Ok(())
}

/// SQLite and native PostgreSQL statements keep the text of an object they
/// send: a bound variable holds a string afterwards.
pub async fn keep_converted(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    converts: fn(&Binding) -> bool,
) -> Result<(), NativeError> {
    match next_converted(state, 0, converts) {
        Some(first) => Box::pin(convert_from(context, state, first, converts)).await,
        None => Ok(()),
    }
}

/// The first binding from `index` that has to be converted.
fn next_converted(
    state: &RefCell<Statement>,
    index: usize,
    converts: fn(&Binding) -> bool,
) -> Option<(usize, Binding)> {
    let statement = state.borrow();
    let Bindings::Keyed(bindings) = &statement.bindings else {
        return None;
    };
    (index..bindings.len())
        .find(|index| converts(&bindings[*index]))
        .map(|index| (index, bindings[index].clone()))
}

async fn convert_from(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    first: (usize, Binding),
    converts: fn(&Binding) -> bool,
) -> Result<(), NativeError> {
    let mut next = Some(first);
    while let Some((index, mut binding)) = next {
        let text = binding.stringify(context).await?;
        binding.store(Value::String(text));
        if binding.kind != ParameterType::Blob {
            binding.kind = ParameterType::String;
        }
        if let Bindings::Keyed(bindings) = &mut state.borrow_mut().bindings
            && let Some((_, kept)) = bindings.get_index_mut(index)
        {
            *kept = binding;
        }
        next = next_converted(state, index + 1, converts);
    }
    Ok(())
}
