//! `$result->fetch_object()` hydrates one row and calls the chosen constructor.

use phera_extension_api::value::Shared;

use phera_extension_api::{
    ArrayKey, Context, MethodEnv, NativeError, NativeResult, Object, PhpArray, Value, args,
};

use super::{Fetched, ResultSet, closed, handle, malformed, with_open};

/// The next row as an object of `stdClass`.
pub fn fetch_plain_object(context: &mut dyn Context, object: &Object, call: &str) -> NativeResult {
    let row = handle(object)?
        .borrow_mut()
        .as_mut()
        .ok_or_else(closed)?
        .next_property_array();
    match row {
        Fetched::Row(row) => context.create_object("stdClass", row),
        Fetched::End => Ok(Value::Null),
        Fetched::Malformed => Ok(malformed(context, call)),
    }
}

/// The same without the VM, for a row that is there and well formed.
pub fn fetch_plain_object_quietly(env: &mut dyn MethodEnv, object: &Object) -> Option<Value> {
    with_open(object, |results| {
        // First, as nothing may have happened when this is not possible.
        let created = env.allocate("stdClass")?;
        if !results.has_arrived() {
            return None;
        }
        let Some(row) = results.fetch_quietly(ResultSet::property_row)? else {
            return Some(Value::Null);
        };
        created.update(|properties| properties.replace_all(row));
        Some(Value::Object(created))
    })
}

pub async fn fetch_object(
    context: &mut dyn Context,
    object: &Shared<Object>,
    arguments: &[Value],
    call: &str,
) -> NativeResult {
    let name =
        args::string(arguments, 0).map_or_else(|| "stdClass".into(), |s| s.to_string_lossy());
    let params = args::array(arguments, 1);
    let argument = if call.starts_with("mysqli_result::") {
        1
    } else {
        2
    };
    let Some(class) = context.lookup_class(&name).await? else {
        return Err(NativeError::type_error(format!(
            "{call}(): Argument #{argument} ($class) must be a valid class name, {name} given"
        )));
    };
    // Creating these two says itself why it is not possible.
    if !class.is_instance_of("Closure")
        && !class.is_instance_of("Generator")
        && context.ensure_instantiable(&name).is_err()
    {
        return Err(NativeError::error(format!(
            "Class {} cannot be instantiated",
            class.display_name()
        )));
    }
    let failed = super::stream::load(context, object, false, call).await?;
    if failed.is_some() {
        return Ok(Value::Bool(false));
    }
    let handle = handle(object)?;
    let made = {
        let mut state = handle.borrow_mut();
        let set = state.as_mut().ok_or_else(closed)?;
        set.fetch_whole(|set, cells| {
            let mut row = set.properties().entries(cells);
            let result = context.create_row_object(&name, &mut row, true)?;
            // `__set()` may fetch from this result, so it is free by then.
            Ok::<_, NativeError>((result, row.collect::<Vec<_>>()))
        })
    };
    let (result, rest) = match made {
        Fetched::Row(made) => made?,
        Fetched::End => return Ok(Value::Null),
        Fetched::Malformed => return Ok(malformed(context, call)),
    };
    if let Value::Object(created) = &result {
        // A backtrace shows the method. That of a function shows it already.
        let method = argument == 1;
        if method {
            let arguments = arguments.to_vec();
            context.push_callback_frame(
                "mysqli_result->fetch_object",
                Some(object.clone()),
                arguments,
            );
        }
        let filled = fill(context, created, rest, params).await;
        if method {
            context.pop_callback_frame();
        }
        if !filled? && params.is_some_and(|values| !values.is_empty()) {
            return Err(NativeError::value_error(format!(
                "{call}(): Argument #{} ($constructor_args) must be empty when the specified class \
                 ({}) does not have a constructor",
                argument + 1,
                class.name()
            )));
        }
    }
    Ok(result)
}

/// Sets the columns that are left and calls the constructor, if there is one.
async fn fill(
    context: &mut dyn Context,
    object: &Shared<Object>,
    columns: Vec<(ArrayKey, Value)>,
    params: Option<&Shared<PhpArray>>,
) -> Result<bool, NativeError> {
    for (name, value) in columns {
        context.set_row_column(object, name, value).await?;
    }
    if !context.has_method(object, "__construct") {
        return Ok(false);
    }
    let arguments = params.map_or_else(Vec::new, |p| p.iter().map(|(_, v)| v.clone()).collect());
    context
        .call_method(object.clone(), "__construct", arguments)
        .await?;
    Ok(true)
}
