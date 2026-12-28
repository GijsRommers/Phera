//! `preg_grep`: the entries whose value matches, with their keys.
//!
//! ```php
//! preg_grep('/a/', ['x' => 'cat', 'dog']);                    // ['x' => 'cat']
//! preg_grep('/a/', ['x' => 'cat', 'dog'], PREG_GREP_INVERT);  // [0 => 'dog']
//! ```

use crate::errors::Error;
use crate::scan::Scanner;
use crate::{cache, errors, flags};
use phera_extension_api::{Context, LocalFuture, NativeResult, PhpArray, Value, args};

pub(crate) fn grep(
    context: &mut dyn Context,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        matching_entries(context, &arguments)
            .await
            .map_err(|error| context.native_call_error("preg_grep", &arguments, error))
    })
}

async fn matching_entries(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let Some(compiled) = cache::get_value(context, "preg_grep", args::value(arguments, 0)) else {
        return Ok(Value::Bool(false));
    };
    errors::set(context, Error::None);
    let invert = args::int(arguments, 2).unwrap_or(0) & flags::GREP_INVERT != 0;
    let mut result = PhpArray::new();
    if let Some(array) = args::array(arguments, 1) {
        for (key, value) in array.iter() {
            let subject = context.stringify(value).await?;
            match Scanner::new(&compiled, subject.as_bytes(), 0).next_with(|_, _, _, _| ()) {
                Some(Err(error)) => {
                    errors::set(context, error);
                    break;
                }
                found => {
                    if found.is_some() != invert {
                        result.insert(key, PhpArray::raw_element(value));
                    }
                }
            }
        }
    }
    Ok(Value::from(result))
}
