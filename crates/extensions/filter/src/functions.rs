//! Native entry points for a single value, a uniform array, or a keyed definition.
//!
//! ```php
//! filter_var_array(['id' => '3'], ['id' => FILTER_VALIDATE_INT, 'name' => FILTER_DEFAULT]);
//! // ['id' => 3, 'name' => null]
//! ```

use phera_extension_api::value::Shared;

use phera_extension_api::value::to_int;
use phera_extension_api::{
    Context, DependsOn, FunctionEntry, LocalFuture, NativeError, NativeResult, Param, ParamType,
    PhpArray, Registry, Value, args, finish_now, prepare_call,
};

use crate::apply;
use crate::constants::{
    CALLBACK, DEFAULT, FORCE_ARRAY, HOSTNAME, NULL_ON_FAILURE, REQUIRE_ARRAY, REQUIRE_SCALAR,
    SANITIZE_ADD_SLASHES, THROW_ON_FAILURE, VALIDATE_BOOL, VALIDATE_DOMAIN, VALIDATE_EMAIL,
    VALIDATE_FLOAT, VALIDATE_INT, VALIDATE_IP, VALIDATE_URL,
};
use crate::options::{Call, Failure, Flags, Options};
use crate::{domain, email, ip, numbers, url};

const VAR: &[Param] = &[
    Param::new("value", ParamType::Mixed),
    Param::new("filter", ParamType::Int).optional(),
    Param::new("options", ParamType::Mixed).optional(),
];
const ARRAY: &[Param] = &[
    Param::new("array", ParamType::Array),
    Param::new("options", ParamType::Mixed).optional(),
    Param::new("add_empty", ParamType::Mixed).optional(),
];

pub fn register(registry: &mut Registry) {
    registry.function(
        FunctionEntry::asynchronous("filter_var", VAR, var).depends_on(DependsOn::Worker),
    );
    registry.register_sync_selector("filter_var", |slots| {
        is_plain(slots).then_some(|context, arguments| {
            finish_now(filter(context, arguments[0].clone(), &arguments[1..]))
        })
    });
    registry.register_quiet("filter_var", |_, slots| quiet_var(slots));
    registry.function(FunctionEntry::asynchronous(
        "filter_var_array",
        ARRAY,
        array,
    ));
}

/// Neither an object to convert nor a callback to call.
fn is_plain(slots: &[Option<Value>]) -> bool {
    let value = match slots.first() {
        Some(Some(value)) => value,
        _ => return false,
    };
    let filter = match slots.get(1) {
        Some(Some(Value::Int(id))) => *id,
        Some(_) => return false,
        None => DEFAULT,
    };
    !matches!(value, Value::Object(_) | Value::Array(_)) && filter != CALLBACK
}

/// `filter_var()` that validates a string or an integer by a filter without
/// options. Declines everything that can warn, convert or throw.
fn quiet_var(slots: &[Option<Value>]) -> Option<Value> {
    let (value, id, flags) = match slots {
        [Some(value), Some(Value::Int(id))] => (value, *id, 0),
        [Some(value), Some(Value::Int(id)), Some(Value::Int(flags))] => (value, *id, *flags),
        _ => return None,
    };
    if flags & (REQUIRE_ARRAY | FORCE_ARRAY | THROW_ON_FAILURE) != 0 {
        return None;
    }
    let digits;
    let bytes = match value {
        Value::Int(number) => {
            digits = number.to_string();
            digits.as_bytes()
        }
        value => value.as_str_bytes()?,
    };
    let text = || match value {
        Value::Int(_) => Value::from(bytes),
        value => value.clone(),
    };
    let set = Flags::new(flags);
    let result = match id {
        VALIDATE_INT => numbers::plain_integer(bytes, set).map(Value::Int),
        VALIDATE_BOOL => numbers::boolean(bytes).map(Value::Bool),
        VALIDATE_FLOAT => numbers::plain_float(bytes, set).map(Value::Float),
        VALIDATE_DOMAIN => domain::valid(bytes, set.has(HOSTNAME)).then(text),
        VALIDATE_EMAIL => email::valid(bytes, set).then(text),
        VALIDATE_IP => ip::valid(bytes, set).then(text),
        VALIDATE_URL => url::plain(bytes, set).then(text),
        _ => return None,
    };
    let failure = if set.has(NULL_ON_FAILURE) {
        Failure::Null
    } else {
        Failure::False
    };
    Some(result.unwrap_or_else(|| failure.value()))
}

fn var(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let mut arguments = arguments.into_iter();
        let value = arguments.next().unwrap_or_default();
        filter(context, value, arguments.as_slice()).await
    })
}

/// `filter_var($value, ...$rest)`.
async fn filter(context: &mut dyn Context, value: Value, rest: &[Value]) -> NativeResult {
    let id = args::int(rest, 0).unwrap_or(DEFAULT);
    let definition = if let Some(value) = rest.get(1) {
        Call::Var.union(context, value)?
    } else {
        Value::Int(0)
    };

    if !known(id) {
        warn(context, Call::Var, id);
        return Ok(Value::Bool(false));
    }
    let options = Options::new(context, Call::Var, id, REQUIRE_SCALAR, &definition)?;
    apply::value(context, value, &options).await
}

fn array(context: &mut dyn Context, mut arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let definition = if let Some(value) = arguments.get(1) {
            Call::Array.union(context, value)?
        } else {
            Value::Int(DEFAULT)
        };
        // PHP checks the union before coercing add_empty.
        const PARSED: &[Param] = &[
            Param::new("array", ParamType::Array),
            Param::new("options", ParamType::Mixed).optional(),
            Param::new("add_empty", ParamType::Bool).optional(),
        ];
        prepare_call(Call::Array.name(), PARSED, &mut arguments, context)?;
        let add_empty = args::bool(&arguments, 2).unwrap_or(true);
        let Value::Array(input) = arguments.remove(0) else {
            unreachable!("signature requires an array")
        };
        apply_array(context, input, definition, add_empty, Call::Array).await
    })
}

pub(super) async fn apply_array(
    context: &mut dyn Context,
    input: Shared<PhpArray>,
    definition: Value,
    add_empty: bool,
    call: Call,
) -> NativeResult {
    match definition {
        Value::Array(definition) => by_key(context, &input, &definition, add_empty, call).await,
        Value::Int(id) if !known(id) => {
            warn(context, call, id);
            Ok(Value::Bool(false))
        }
        _ => {
            let options = Options::new(context, call, -1, REQUIRE_ARRAY, &definition)?;
            apply::value(context, Value::Array(input), &options).await
        }
    }
}

async fn by_key(
    context: &mut dyn Context,
    input: &PhpArray,
    definition: &PhpArray,
    add_empty: bool,
    call: Call,
) -> NativeResult {
    let mut result = PhpArray::new();
    for (key, filter) in definition.iter() {
        let Some(name) = key.as_str_bytes() else {
            return Err(NativeError::type_error(format!(
                "{}(): Argument #2 ($options) must contain only string keys",
                call.name()
            )));
        };
        if name.is_empty() {
            return Err(call.option_error("cannot contain empty keys"));
        }
        if let Some(source) = input.get(&key) {
            let filter = if filter.is_array() && !filter.is_reference() {
                filter.clone()
            } else {
                let id = to_int(filter, context.diagnostics())?;
                if !known(id) {
                    warn(context, call, id);
                }
                // PHP converts a non-array entry a second time when applying it.
                Value::Int(to_int(filter, context.diagnostics())?)
            };
            let options = Options::new(context, call, -1, REQUIRE_SCALAR, &filter)?;
            let source = source.deref().clone();
            let filtered = apply::value(context, source, &options).await?;
            result.insert(key, filtered);
        } else if add_empty {
            result.insert(key, Value::Null);
        }
    }
    Ok(Value::from(result))
}

/// PHP accepts gaps in the numeric filter ID ranges and treats them as raw.
pub(super) fn known(id: i64) -> bool {
    matches!(id, 256..=277 | 512..=SANITIZE_ADD_SLASHES | CALLBACK)
}

pub(super) fn warn(context: &mut dyn Context, call: Call, id: i64) {
    context.warning(format!("{}(): Unknown filter with ID {id}", call.name()));
}
