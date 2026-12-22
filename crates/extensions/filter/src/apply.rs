//! Filtering a value first checks its shape, then converts scalar leaves to strings.
//!
//! ```php
//! filter_var(['1', ['2']], FILTER_VALIDATE_INT, FILTER_REQUIRE_ARRAY); // [1, [2]]
//! filter_var('no', FILTER_VALIDATE_BOOLEAN, ['options' => ['default' => 42]]); // 42
//! ```

use phera_extension_api::Flag;
use phera_extension_api::{Context, NativeError, NativeResult, PhpArray, PhpString, Value};

use crate::catalog::FILTERS;
use crate::constants::*;
use crate::options::{Failure, Options};
use crate::{domain, email, exceptions, html, ip, numbers, regexp, sanitize, stringify, tree, url};

pub async fn value(context: &mut dyn Context, value: Value, options: &Options) -> NativeResult {
    if let Value::Array(array) = value {
        if options.require_scalar {
            return if options.failure == Failure::Throw {
                Err(exceptions::failed("not a scalar value (got an array)"))
            } else {
                Ok(options.failure.value())
            };
        }
        return tree::apply(context, array, options).await;
    }
    if options.require_array {
        return if options.failure == Failure::Throw {
            Err(exceptions::got_scalar(&value))
        } else {
            Ok(options.failure.value())
        };
    }

    let filtered = match leaf(context, value, options, false).await? {
        Leaf::Value(value) => value,
        Leaf::Threw { error, .. } => return Err(error),
    };
    if options.force_array {
        let mut array = PhpArray::new();
        array.push(filtered)?;
        Ok(Value::from(array))
    } else {
        Ok(filtered)
    }
}

pub enum Leaf {
    Value(Value),
    Threw {
        replacement: Value,
        error: NativeError,
    },
}

pub async fn leaf(
    context: &mut dyn Context,
    value: Value,
    options: &Options,
    pending: bool,
) -> Result<Leaf, NativeError> {
    if pending && options.id == CALLBACK {
        // PHP skips callback invocations during exception unwinding.
        return Ok(Leaf::Value(Value::Null));
    }
    let object_name = match (&value, options.failure) {
        (Value::Object(object), Failure::Throw) => Some(object.class.name().to_owned()),
        _ => None,
    };
    let Some(string) = stringify::value(context, value).await? else {
        if let Some(name) = object_name {
            let error =
                exceptions::failed(&format!("object of type {name} has no __toString() method"));
            return Ok(Leaf::Threw {
                replacement: Value::Null,
                error,
            });
        }
        return Ok(Leaf::Value(or_default(options.failure.value(), options)));
    };
    let result = match dispatch(context, &string, options).await {
        Ok(result) => result,
        Err(error) => {
            let replacement = if options.id == CALLBACK {
                Value::Null
            } else {
                Value::String(string)
            };
            return Ok(Leaf::Threw { replacement, error });
        }
    };
    if result.is_none() {
        if pending {
            // PHP leaves rejected values as strings while an exception is pending.
            return Ok(Leaf::Value(Value::String(string)));
        }
        if options.failure == Failure::Throw {
            let name = FILTERS
                .iter()
                .find_map(|&(name, id)| (id == options.id).then_some(name))
                .unwrap_or("unsafe_raw");
            let error = exceptions::rejected(name, string.as_bytes());
            return Ok(Leaf::Threw {
                replacement: Value::Null,
                error,
            });
        }
    }
    Ok(Leaf::Value(or_default(
        result.unwrap_or_else(|| options.failure.value()),
        options,
    )))
}

async fn dispatch(
    context: &mut dyn Context,
    string: &PhpString,
    options: &Options,
) -> Result<Option<Value>, NativeError> {
    let bytes = string.as_bytes();
    let flags = options.flags;
    Ok(match options.id {
        VALIDATE_INT => numbers::integer(context, bytes, options)?.map(Value::Int),
        VALIDATE_BOOL => numbers::boolean(bytes).map(Value::Bool),
        VALIDATE_FLOAT => numbers::float(context, bytes, options)?.map(Value::Float),
        VALIDATE_DOMAIN => {
            domain::valid(bytes, flags.has(HOSTNAME)).then(|| Value::String(string.clone()))
        }
        VALIDATE_EMAIL => email::valid(bytes, flags).then(|| Value::String(string.clone())),
        VALIDATE_IP => ip::valid(bytes, flags).then(|| Value::String(string.clone())),
        VALIDATE_MAC => domain::mac(bytes, options)?.then(|| Value::String(string.clone())),
        VALIDATE_URL => url::valid(bytes, options)?.then(|| Value::String(string.clone())),
        VALIDATE_REGEXP => {
            regexp::valid(context, string, options)?.then(|| Value::String(string.clone()))
        }
        SANITIZE_ENCODED => Some(Value::from(sanitize::encoded(bytes, flags))),
        SANITIZE_SPECIAL_CHARS => Some(Value::from(sanitize::special(bytes, flags))),
        SANITIZE_FULL_SPECIAL_CHARS => Some(Value::from(html::full(bytes, flags))),
        SANITIZE_EMAIL => Some(Value::from(sanitize::email(bytes))),
        SANITIZE_URL => Some(Value::from(sanitize::url(bytes))),
        SANITIZE_NUMBER_INT => Some(Value::from(sanitize::number_int(bytes))),
        SANITIZE_NUMBER_FLOAT => Some(Value::from(sanitize::number_float(bytes, flags))),
        SANITIZE_ADD_SLASHES => Some(Value::from(sanitize::slashes(bytes))),
        CALLBACK => Some(callback(context, Value::String(string.clone()), options).await?),
        // filter_list() and filter_id() retain PHP's catalog entries for this legacy ID.
        513 => {
            return Err(NativeError::error(
                "FILTER_SANITIZE_STRING is not supported by Phera: deprecated since PHP 8.1",
            ));
        }
        _ => Some(sanitize::raw(string, flags)),
    })
}

fn or_default(value: Value, options: &Options) -> Value {
    if matches!(
        (&value, options.failure),
        (Value::Boolean(Flag::False), Failure::False | Failure::Throw)
            | (Value::Null, Failure::Null)
    ) && let Some(default) = options.get("default")
    {
        return default.deref().clone();
    }
    value
}

async fn callback(context: &mut dyn Context, input: Value, options: &Options) -> NativeResult {
    if let Some(callback) = &options.data
        && matches!(
            context
                .call(&Value::from("is_callable"), vec![callback.clone()])
                .await?,
            Value::Boolean(Flag::True)
        )
    {
        return context.call(callback, vec![input]).await;
    }
    Err(NativeError::type_error(format!(
        "{}(): Option must be a valid callback",
        options.call.name()
    )))
}
