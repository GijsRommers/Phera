//! `$stmt->bind_param('is', $id, $name)` reads references on each execute.

use mysql_async::Value as Parameter;
use phera_extension_api::{
    Context, NativeError, NativeResult, PhpArray, Value, args,
    value::{to_float, to_int, to_php_string},
};

use super::{Reference, State};

#[derive(Clone, Copy)]
pub enum Kind {
    Integer,
    Double,
    String,
    Blob,
}

pub fn bind(state: &mut State, arguments: &[Value], call: &str, arg: usize) -> NativeResult {
    let types = args::bytes(arguments, 0);
    let refs = references(arguments.get(1..).unwrap_or_default());
    if types.is_empty() {
        return Err(NativeError::value_error(format!(
            "{call}(): Argument #{arg} ($types) must not be empty"
        )));
    }
    if types.len() != refs.len() {
        return Err(NativeError::argument_count_error(
            "The number of elements in the type definition string must match the number of bind variables",
        ));
    }
    if types.len() != usize::from(state.statement()?.num_params()) {
        return Err(NativeError::argument_count_error(
            "The number of variables must match the number of parameters in the prepared statement",
        ));
    }
    let kinds: Result<Vec<Kind>, NativeError> = types.iter().map(|kind| match kind {
        b'i' => Ok(Kind::Integer),
        b'd' => Ok(Kind::Double),
        b's' => Ok(Kind::String),
        b'b' => Ok(Kind::Blob),
        _ => Err(NativeError::value_error(format!(
            "{call}(): Argument #{arg} ($types) must only contain the \"b\", \"d\", \"i\", \"s\"              type specifiers"
        ))),
    }).collect();
    state.parameters = kinds?.into_iter().zip(refs).collect();
    Ok(Value::Bool(true))
}

pub fn bind_result(state: &mut State, arguments: &[Value]) -> NativeResult {
    let refs = references(arguments);
    if refs.len() != state.statement()?.columns().len() {
        return Err(NativeError::argument_count_error(
            "Number of bind variables doesn't match number of fields in prepared statement",
        ));
    }
    state.output = refs;
    Ok(Value::Bool(true))
}

fn references(arguments: &[Value]) -> Vec<Reference> {
    arguments
        .iter()
        .enumerate()
        .filter_map(|(i, _)| args::reference(arguments, i).cloned())
        .collect()
}

/// What a placeholder gets, before PHP converts it.
pub enum Source {
    /// The bytes of `send_long_data()`.
    Long(Vec<u8>),
    Value(Kind, Value),
}

pub fn sources(
    state: &mut State,
    list: Option<&PhpArray>,
    call: &str,
) -> Result<Vec<Source>, NativeError> {
    let count = usize::from(state.statement()?.num_params());
    if let Some(list) = list {
        let arg = if call.ends_with("execute_query") {
            if call.contains("::") { 2 } else { 3 }
        } else if call.contains("::") {
            1
        } else {
            2
        };
        if !list.is_list() {
            return Err(NativeError::value_error(format!(
                "{call}(): Argument #{arg} ($params) must be a list array"
            )));
        }
        if list.len() != count {
            return Err(NativeError::value_error(format!(
                "{call}(): Argument #{arg} ($params) must consist of exactly {count} elements, \
                 {} present",
                list.len(),
            )));
        }
        return Ok(list
            .iter()
            .map(|(_, value)| Source::Value(Kind::String, value.deref().clone()))
            .collect());
    }
    let mut long = std::mem::take(&mut state.long_data);
    Ok(state
        .parameters
        .iter()
        .enumerate()
        .map(|(i, (kind, reference))| match long.remove(&i) {
            Some(bytes) => Source::Long(bytes),
            None => Source::Value(*kind, reference.borrow().deref().clone()),
        })
        .collect())
}

/// Converts the integers first and then the rest, as mysqlnd does. An object
/// runs its `__toString()`, so the caller holds no borrow of the statement.
pub async fn convert(
    context: &mut dyn Context,
    sources: Vec<Source>,
) -> Result<Vec<Parameter>, NativeError> {
    let mut parameters = Vec::with_capacity(sources.len());
    for source in &sources {
        parameters.push(match source {
            Source::Value(_, Value::Null) => Parameter::NULL,
            Source::Value(Kind::Integer, value) => integer(context, value)?,
            _ => Parameter::NULL,
        });
    }
    for (parameter, source) in parameters.iter_mut().zip(sources) {
        *parameter = match source {
            Source::Long(bytes) => Parameter::Bytes(bytes),
            Source::Value(_, Value::Null) | Source::Value(Kind::Integer, _) => continue,
            Source::Value(Kind::Double, value) => {
                Parameter::Double(to_float(&value, context.diagnostics())?)
            }
            Source::Value(Kind::Blob, _) => Parameter::Bytes(Vec::new()),
            Source::Value(Kind::String, value) => {
                let text = if value.is_object() {
                    context.stringify(&value).await?
                } else {
                    to_php_string(&value, context.diagnostics())?
                };
                Parameter::Bytes(text.into_bytes())
            }
        };
    }
    Ok(parameters)
}

/// A number that does not fit an integer is sent as text: `'99999999999999999999'`.
fn integer(context: &mut dyn Context, value: &Value) -> Result<Parameter, NativeError> {
    if let Value::Int(number) = value {
        return Ok(Parameter::Int(*number));
    }
    let number = to_float(value, context.diagnostics())?;
    // The float nearest to the largest integer is one above it, so the text of
    // that integer goes to the server as text too, as in PHP.
    if number >= i64::MAX as f64 || number < i64::MIN as f64 {
        let text = to_php_string(value, context.diagnostics())?;
        return Ok(Parameter::Bytes(text.into_bytes()));
    }
    Ok(Parameter::Int(to_int(value, context.diagnostics())?))
}
