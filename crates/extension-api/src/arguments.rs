//! Checks and converts the arguments of a native call before the function
//! body runs, the way PHP's own parameter parsing does.
//!
//! The VM calls [`prepare_arguments`] once per native call. After it returns
//! `Ok`, a function body may rely on these guarantees and needs no checks of
//! its own:
//!
//! - The number of arguments is within what the signature allows.
//! - An argument for a `Bool`, `Int`, `Float`, `String` or `Array` parameter
//!   holds exactly that kind of [`Value`]; `Number` holds an int or a float,
//!   `IntOrString` an int or a string, `ArrayOrString` an array or a string.
//! - An argument for a nullable parameter may also be `Value::Null`.
//! - `Mixed` arguments are passed through untouched.
//! - An argument for a by-reference parameter is a `Value::Reference`.
//! - No other argument is a `Value::Reference`.
//!
//! Optional parameters that the caller left out are simply missing from the
//! end of the slice. The [`args`] helpers read arguments under these
//! guarantees.

use phera_value::{
    NumVal, ObjectCast, PhpArray, Value, cast_to_bool, float_repr, parse_numeric, to_php_string,
};

use crate::{Context, FunctionEntry, NativeError, Param, ParamType};

/// Validates `arguments` against the signature of `entry` and converts scalar
/// arguments in place. On failure the error is the exception PHP would throw
/// (`ArgumentCountError` or `TypeError`), with PHP's message.
pub fn prepare_arguments(
    entry: &FunctionEntry,
    arguments: &mut [Value],
    context: &mut dyn Context,
) -> Result<(), NativeError> {
    prepare_call(entry.name, entry.params, arguments, context)
}

/// [`prepare_arguments`] for anything with a parameter list. For a native
/// method, `name` is `Class::method`, which is how PHP names it in errors.
pub fn prepare_call(
    name: &str,
    params: &[Param],
    arguments: &mut [Value],
    context: &mut dyn Context,
) -> Result<(), NativeError> {
    if let Err(error) = check_count(name, params, arguments.len())
        && params.first().is_none_or(Param::uses_parameter_arity)
    {
        return Err(error);
    }
    // Asked once, and only when an argument may need converting: most
    // calls pass exactly the types the parameters take.
    let mut strict = None;
    for index in 0..arguments.len() {
        let argument = &mut arguments[index];
        // Arguments past the declared list belong to the variadic parameter.
        // `check_count` has already rejected them when there is none.
        let Some(param) = params.get(index).or(params.last()) else {
            break;
        };
        if argument_is_ready(param, argument) {
            continue;
        }
        let strict = *strict.get_or_insert_with(|| context.strict_types());
        if let Err(error) = prepare_argument(name, index, param, argument, strict, context) {
            separate_arrays(params, &arguments[..index]);
            return Err(error);
        }
    }
    Ok(())
}

/// The arguments before the refused one, as PHP leaves them (see
/// [`Param::separated`]).
#[cold]
#[inline(never)]
pub fn separate_arrays(params: &[Param], arguments: &[Value]) {
    for (param, argument) in params.iter().zip(arguments) {
        if param.separates
            && let Value::Reference(variable) = argument
            && let Ok(mut value) = variable.try_borrow_mut()
            && let Value::Array(array) = &mut *value
        {
            PhpArray::separate(array);
        }
    }
}

/// Whether `argument` already is what `param` takes, so that preparing it
/// would neither change it nor raise anything: `strlen('abc')`,
/// `count($array)`, `is_string($value)`. Anything else (a reference, a
/// by-reference parameter, a value to convert, a class to check, a string
/// that may hold a NUL byte the parameter rejects) takes the full
/// preparation.
#[inline]
pub fn argument_is_ready(param: &Param, argument: &Value) -> bool {
    use ParamType as P;
    if param.by_ref || param.rejects_nul {
        return false;
    }
    match argument {
        Value::Reference(_) => false,
        Value::Null if param.accepts_null() => true,
        _ if matches!(
            param.ty,
            P::Untyped | P::Mixed | P::Callable | P::ReflectedObject
        ) =>
        {
            true
        }
        Value::Boolean(_) => matches!(param.ty, P::Bool | P::ArrayOrBool),
        Value::Int(_) => matches!(
            param.ty,
            P::Int
                | P::Number
                | P::IntOrString
                | P::StringOrNumber
                | P::ArrayOrNumber
                | P::ArrayOrInt
                | P::RoundingModeOrInt
        ),
        Value::Double(_) => matches!(
            param.ty,
            P::Float | P::Number | P::StringOrNumber | P::ArrayOrNumber | P::ArrayOrFloat
        ),
        Value::String(_) | Value::InternedStr(_) => matches!(
            param.ty,
            P::String | P::IntOrString | P::StringOrNumber | P::ArrayOrString | P::ObjectOrString
        ),
        Value::Array(_) => matches!(
            param.ty,
            P::Array
                | P::ObjectOrArray
                | P::ArrayOrObject
                | P::ArrayOrInt
                | P::ArrayOrString
                | P::ArrayOrNumber
                | P::ArrayOrFloat
                | P::ArrayOrBool
        ),
        Value::Object(_) => matches!(
            param.ty,
            P::Object | P::ObjectOrArray | P::ArrayOrObject | P::ObjectOrString
        ),
        _ => false,
    }
}

/// Prepare one supplied argument when the VM parses a list that may call PHP.
pub fn prepare_single_argument(
    name: &str,
    index: usize,
    param: &Param,
    argument: &mut Value,
    context: &mut dyn Context,
) -> Result<(), NativeError> {
    prepare_argument(
        name,
        index,
        param,
        argument,
        context.strict_types(),
        context,
    )
}

/// [`prepare_single_argument`] under `strict` (`declare(strict_types=1)`
/// of the calling file), for a VM that parses a list one argument at a
/// time and asks the calling file once for all of them.
pub fn prepare_single_argument_with(
    name: &str,
    index: usize,
    param: &Param,
    argument: &mut Value,
    strict: bool,
    context: &mut dyn Context,
) -> Result<(), NativeError> {
    prepare_argument(name, index, param, argument, strict, context)
}

#[inline]
fn prepare_argument(
    name: &str,
    index: usize,
    param: &Param,
    argument: &mut Value,
    strict: bool,
    context: &mut dyn Context,
) -> Result<(), NativeError> {
    let site = Site {
        function: name,
        number: index + 1,
        param,
    };
    if param.by_ref {
        if param.raw_reference {
            return Ok(());
        }
        // The function sees the caller's variable, so the conversion has
        // to happen inside the reference.
        if let Value::Reference(cell) = argument {
            let mut target = cell.try_borrow_mut().map_err(|_| {
                NativeError::error(format!(
                    "{}(): Argument #{} is already being modified",
                    site.function, site.number
                ))
            })?;
            convert(&mut target, &site, strict, context)?;
            return Ok(());
        }
        if param.requires_ref() {
            return Ok(());
        }
    }
    if argument.is_reference() {
        let plain = argument.deref().clone();
        *argument = plain;
    }
    convert(argument, &site, strict, context)?;
    Ok(())
}

/// Where an argument sits, for error messages.
struct Site<'a> {
    function: &'a str,
    /// Counted from 1, as PHP prints it.
    number: usize,
    param: &'a Param,
}

impl Site<'_> {
    /// ` ($name)`, which PHP leaves out for the arguments of a variadic
    /// parameter.
    fn name(&self) -> String {
        if self.param.variadic {
            String::new()
        } else {
            format!(" (${})", self.param.name)
        }
    }

    fn type_error(&self, given: &Value) -> NativeError {
        NativeError::type_error(format!(
            "{}(): Argument #{}{} must be {}, {} given",
            self.function,
            self.number,
            self.name(),
            expected(self.param),
            given.value_name()
        ))
    }

    /// Passing null where a scalar is expected still works in PHP 8, with a
    /// deprecation, but only for native functions and only without
    /// `strict_types`.
    fn null_deprecated(&self, context: &mut dyn Context) {
        // PHP names the declared type here, also where the class's own type
        // error words it differently ("int, string, or BcMath\Number").
        let expected = match self.param.ty {
            ParamType::NativeNumeric(numeric) => format!("of type {}", numeric.declaration),
            _ => expected(self.param),
        };
        context.deprecated(format!(
            "{}(): Passing null to parameter #{}{} {expected} is deprecated",
            self.function,
            self.number,
            self.name(),
        ));
    }
}

/// The type as PHP writes it in messages.
pub(crate) fn type_text(ty: ParamType) -> &'static str {
    match ty {
        ParamType::Untyped | ParamType::Mixed => "mixed",
        ParamType::Bool => "bool",
        ParamType::Int => "int",
        ParamType::Float => "float",
        ParamType::String => "string",
        ParamType::Array => "array",
        ParamType::Object | ParamType::ReflectedObject => "object",
        // PHP reports array for invalid values passed to Z_PARAM_ARRAY_OR_OBJECT.
        ParamType::ObjectOrArray => "array",
        ParamType::ArrayOrInt => "array|int",
        ParamType::Class(name) => name,
        ParamType::RoundingModeOrInt => "RoundingMode|int",
        ParamType::Callable => "callable",
        ParamType::Iterable => "Traversable|array",
        ParamType::Number => "int|float",
        ParamType::IntOrString => "string|int",
        ParamType::NativeNumeric(numeric) => numeric.declaration,
        ParamType::ArrayOrString => "array|string",
        ParamType::ObjectOrString => "object|string",
        ParamType::CertificateOrString => "OpenSSLCertificate|string",
        ParamType::ClosureOrString => "Closure|string",
        ParamType::StringOrNumber => "string|int|float",
        ParamType::ArrayOrNumber => "array|int|float",
        ParamType::ArrayOrFloat => "array|float",
        ParamType::ArrayOrBool => "array|bool",
        ParamType::ArrayOrObject => "array|object",
        ParamType::ClassUnion(declaration) => declaration,
    }
}

fn expected(param: &Param) -> String {
    if let ParamType::NativeNumeric(numeric) = param.ty {
        return format!("of type {}", numeric.type_error);
    }
    // Zend's array-or-object parser reports "array" for other argument types.
    let text = if param.ty == ParamType::ArrayOrObject {
        "array"
    } else {
        type_text(param.ty)
    };
    match (param.nullable, text.contains('|')) {
        (false, _) => format!("of type {text}"),
        (true, false) => format!("of type ?{text}"),
        (true, true) => format!("of type {text}|null"),
    }
}

fn convert(
    value: &mut Value,
    site: &Site<'_>,
    strict: bool,
    context: &mut dyn Context,
) -> Result<(), NativeError> {
    if value.is_null() && site.param.accepts_null() {
        return Ok(());
    }
    let converted = match site.param.ty {
        // Whether a value is callable depends on which functions and classes
        // exist, which only the VM knows; `Context::call` reports it.
        ParamType::Untyped
        | ParamType::Mixed
        | ParamType::Callable
        | ParamType::ReflectedObject => {
            return Ok(());
        }
        ParamType::Array => matches!(value, Value::Array(_)).then_some(None),
        ParamType::Class(name) => {
            matches!(value, Value::Object(obj) if obj.class.is_instance_of(name)).then_some(None)
        }
        ParamType::Object => matches!(value, Value::Object(_)).then_some(None),
        ParamType::ObjectOrArray => {
            matches!(value, Value::Array(_) | Value::Object(_)).then_some(None)
        }
        ParamType::RoundingModeOrInt => match value {
            Value::Object(object) if object.class.is_instance_of("RoundingMode") => Some(None),
            Value::Int(_) => Some(None),
            _ if strict => None,
            _ => to_int(value, site, context).map(Some),
        },
        ParamType::ArrayOrInt => match value {
            Value::Array(_) | Value::Int(_) => Some(None),
            _ if strict => None,
            _ => to_int(value, site, context).map(Some),
        },
        ParamType::Iterable => value.is_iterable().then_some(None),
        ParamType::Bool => match value {
            Value::Boolean(_) => Some(None),
            _ if strict => None,
            _ => to_bool(value, site, context).map(Some),
        },
        ParamType::Int => match value {
            Value::Int(_) => Some(None),
            _ if strict => None,
            _ => to_int(value, site, context).map(Some),
        },
        ParamType::Float => match value {
            Value::Double(_) => Some(None),
            // An int is accepted for a float even under strict_types.
            Value::Int(int) => Some(Some(Value::Float(*int as f64))),
            _ if strict => None,
            _ => to_float(value, site, context).map(Some),
        },
        ParamType::String => match value {
            Value::InternedStr(_) | Value::String(_) => Some(None),
            _ if strict => None,
            _ => to_string(value, site, context).map(Some),
        },
        ParamType::Number => match value {
            Value::Int(_) | Value::Double(_) => Some(None),
            _ if strict => None,
            _ => to_number(value, site, context).map(Some),
        },
        ParamType::NativeNumeric(numeric) => match value {
            Value::Object(object) if object.class.is_instance_of(numeric.class) => Some(None),
            Value::InternedStr(_) | Value::String(_) => {
                let bytes = value.as_str_bytes().expect("checked string");
                if let Some(message) = numeric.string_error.and_then(|check| check(bytes)) {
                    return Err(NativeError::value_error(format!(
                        "{}(): Argument #{}{} {message}",
                        site.function,
                        site.number,
                        site.name(),
                    )));
                }
                Some(None)
            }
            Value::Int(_) => Some(None),
            _ if strict => None,
            _ => to_int(value, site, context).map(Some),
        },
        ParamType::IntOrString => match value {
            Value::Int(_) | Value::InternedStr(_) | Value::String(_) => Some(None),
            _ if strict => None,
            // A float that cannot be an int is kept as its string form.
            Value::Double(float) if float.get().is_nan() || !fits_int(float.get()) => {
                to_string(value, site, context).map(Some)
            }
            _ => to_int(value, site, context).map(Some),
        },
        ParamType::StringOrNumber => match value {
            Value::InternedStr(_) | Value::String(_) | Value::Int(_) | Value::Double(_) => {
                Some(None)
            }
            _ if strict => None,
            Value::Object(object) => object.class.cast(object, ObjectCast::String).map(Some),
            _ => to_number(value, site, context).map(Some),
        },
        ParamType::ArrayOrNumber => match value {
            Value::Array(_) | Value::Int(_) | Value::Double(_) => Some(None),
            _ if strict => None,
            _ => to_number(value, site, context).map(Some),
        },
        ParamType::ArrayOrFloat => match value {
            Value::Array(_) | Value::Double(_) => Some(None),
            Value::Int(i) => Some(Some(Value::Float(*i as f64))),
            _ if strict => None,
            _ => to_float(value, site, context).map(Some),
        },
        ty @ ParamType::ClassUnion(_) => match value {
            Value::Object(object) if ty.union_accepts_class(object.class.as_ref()) => Some(None),
            Value::InternedStr(_) | Value::String(_) if ty.union_accepts_string() => Some(None),
            _ if !strict && ty.union_accepts_string() => to_string(value, site, context).map(Some),
            _ => None,
        },
        ParamType::ArrayOrObject => {
            matches!(value, Value::Array(_) | Value::Object(_)).then_some(None)
        }
        ParamType::ArrayOrBool => match value {
            Value::Array(_) | Value::Boolean(_) => Some(None),
            _ if strict => None,
            _ => to_bool(value, site, context).map(Some),
        },
        ParamType::ObjectOrString => match value {
            Value::Object(_) | Value::InternedStr(_) | Value::String(_) => Some(None),
            _ if strict => None,
            _ => to_string(value, site, context).map(Some),
        },
        ParamType::CertificateOrString => match value {
            Value::Object(object) if object.class.is_instance_of("OpenSSLCertificate") => {
                Some(None)
            }
            Value::InternedStr(_) | Value::String(_) => Some(None),
            _ if strict => None,
            _ => to_string(value, site, context).map(Some),
        },
        ParamType::ClosureOrString => match value {
            Value::Object(object) if object.class.is_instance_of("Closure") => Some(None),
            Value::InternedStr(_) | Value::String(_) => Some(None),
            _ if strict => None,
            _ => to_string(value, site, context).map(Some),
        },
        ParamType::ArrayOrString => match value {
            Value::Array(_) | Value::InternedStr(_) | Value::String(_) => Some(None),
            _ if strict => None,
            _ => to_string(value, site, context).map(Some),
        },
    };
    match converted {
        Some(Some(new)) => *value = new,
        Some(None) => {}
        None => return Err(site.type_error(value)),
    }
    if site.param.rejects_nul && value.as_str_bytes().is_some_and(|bytes| bytes.contains(&0)) {
        return Err(NativeError::value_error(format!(
            "{}(): Argument #{}{} must not contain any null bytes",
            site.function,
            site.number,
            site.name(),
        )));
    }
    Ok(())
}

fn to_bool(value: &Value, site: &Site<'_>, context: &mut dyn Context) -> Option<Value> {
    match value {
        Value::Null => {
            site.null_deprecated(context);
            Some(Value::Bool(false))
        }
        Value::Int(_) | Value::Double(_) | Value::InternedStr(_) | Value::String(_) => {
            Some(Value::Bool(cast_to_bool(value, context.diagnostics())))
        }
        _ => None,
    }
}

/// `i64::MIN <= float < 2^63`, the range in which a float has an int value.
fn fits_int(float: f64) -> bool {
    const LIMIT: f64 = 9_223_372_036_854_775_808.0;
    (-LIMIT..LIMIT).contains(&float)
}

/// A float is accepted for an int when it is in range; a fractional part is
/// dropped with a deprecation.
fn float_to_int(
    float: f64,
    lossy: impl FnOnce() -> String,
    context: &mut dyn Context,
) -> Option<i64> {
    if float.is_nan() || !fits_int(float) {
        return None;
    }
    let int = float as i64;
    if int as f64 != float {
        context.deprecated(lossy());
    }
    Some(int)
}

fn to_int(value: &Value, site: &Site<'_>, context: &mut dyn Context) -> Option<Value> {
    let int = match value {
        Value::Null => {
            site.null_deprecated(context);
            0
        }
        Value::Boolean(flag) => i64::from(flag.get()),
        Value::Double(float) => float_to_int(
            float.get(),
            || {
                format!(
                    "Implicit conversion from float {} to int loses precision",
                    float_repr(float.get())
                )
            },
            context,
        )?,
        Value::InternedStr(_) | Value::String(_) => {
            let bytes = value.as_str_bytes().expect("checked string");
            match numeric(bytes)? {
                NumVal::Int(int) => int,
                NumVal::Float(float) => float_to_int(
                    float,
                    || {
                        format!(
                            "Implicit conversion from float-string \"{}\" to int loses precision",
                            String::from_utf8_lossy(bytes)
                        )
                    },
                    context,
                )?,
            }
        }
        _ => return None,
    };
    Some(Value::Int(int))
}

fn to_float(value: &Value, site: &Site<'_>, context: &mut dyn Context) -> Option<Value> {
    let float = match value {
        Value::Null => {
            site.null_deprecated(context);
            0.0
        }
        Value::Boolean(flag) => f64::from(u8::from(flag.get())),
        Value::InternedStr(_) | Value::String(_) => {
            match numeric(value.as_str_bytes().expect("checked string"))? {
                NumVal::Int(int) => int as f64,
                NumVal::Float(float) => float,
            }
        }
        _ => return None,
    };
    Some(Value::Float(float))
}

fn to_number(value: &Value, site: &Site<'_>, context: &mut dyn Context) -> Option<Value> {
    Some(match value {
        Value::Null => {
            site.null_deprecated(context);
            Value::Int(0)
        }
        Value::Boolean(flag) => Value::Int(i64::from(flag.get())),
        Value::InternedStr(_) | Value::String(_) => {
            match numeric(value.as_str_bytes().expect("checked string"))? {
                NumVal::Int(int) => Value::Int(int),
                NumVal::Float(float) => Value::Float(float),
            }
        }
        _ => return None,
    })
}

/// Stringable objects are converted by the VM before entering the native parser.
fn to_string(value: &Value, site: &Site<'_>, context: &mut dyn Context) -> Option<Value> {
    match value {
        Value::Null => {
            site.null_deprecated(context);
            Some(Value::InternedStr(phera_value::InternedStr::empty()))
        }
        Value::Boolean(_) | Value::Int(_) | Value::Double(_) => {
            to_php_string(value, context.diagnostics())
                .ok()
                .map(Value::String)
        }
        _ => None,
    }
}

/// The number a string stands for, if the whole string is numeric. Unlike in
/// arithmetic, `"12abc"` is not accepted for a parameter.
fn numeric(bytes: &[u8]) -> Option<NumVal> {
    let parsed = parse_numeric(bytes);
    if parsed.exact { parsed.value } else { None }
}

fn check_count(name: &str, params: &[Param], given: usize) -> Result<(), NativeError> {
    let min = params.iter().filter(|param| !param.optional).count();
    let max = match params.last() {
        Some(last) if last.variadic => None,
        _ => Some(params.len()),
    };
    let (bound, expected) = match max {
        Some(max) if given > max && min == max => ("exactly", max),
        Some(max) if given > max => ("at most", max),
        Some(max) if given < min && min == max => ("exactly", min),
        _ if given < min => ("at least", min),
        _ => return Ok(()),
    };
    let plural = if expected == 1 { "" } else { "s" };
    Err(NativeError::argument_count_error(format!(
        "{name}() expects {bound} {expected} argument{plural}, {given} given"
    )))
}

/// Typed access to prepared arguments.
///
/// Every helper returns `None` when the argument was left out or is null, so
/// a required parameter reads as `args::int(arguments, 0).unwrap_or_default()`
/// and an optional one as `args::int(arguments, 1).unwrap_or(10)`.
pub mod args {
    use phera_value::Shared;
    use std::cell::RefCell;

    use phera_value::{Object, PhpArray, StrRef, Value};

    /// An argument after parameter binding, either owned by a native call or
    /// borrowed directly from a checked VM register window.
    pub trait Slot {
        fn argument(&self) -> &Value;
    }

    impl Slot for Value {
        #[inline]
        fn argument(&self) -> &Value {
            self
        }
    }

    impl Slot for Option<Value> {
        #[inline]
        fn argument(&self) -> &Value {
            self.as_ref().unwrap_or(&Value::Null)
        }
    }

    pub fn bool(arguments: &[impl Slot], index: usize) -> Option<bool> {
        match arguments.get(index)?.argument() {
            Value::Boolean(value) => Some(value.get()),
            _ => None,
        }
    }

    pub fn int(arguments: &[impl Slot], index: usize) -> Option<i64> {
        match arguments.get(index)?.argument() {
            Value::Int(value) => Some(*value),
            _ => None,
        }
    }

    /// Reads a `Float` parameter, or the float value of a `Number` one.
    pub fn float(arguments: &[impl Slot], index: usize) -> Option<f64> {
        match arguments.get(index)?.argument() {
            Value::Double(value) => Some(value.get()),
            Value::Int(value) => Some(*value as f64),
            _ => None,
        }
    }

    pub fn string(arguments: &[impl Slot], index: usize) -> Option<StrRef<'_>> {
        arguments.get(index)?.argument().str_ref()
    }

    /// The bytes of a string argument; empty when it was left out or is null.
    pub fn bytes(arguments: &[impl Slot], index: usize) -> &[u8] {
        arguments
            .get(index)
            .and_then(|slot| slot.argument().as_str_bytes())
            .unwrap_or(&[])
    }

    pub fn array(arguments: &[impl Slot], index: usize) -> Option<&Shared<PhpArray>> {
        match arguments.get(index)?.argument() {
            Value::Array(value) => Some(value),
            _ => None,
        }
    }

    pub fn object(arguments: &[impl Slot], index: usize) -> Option<&Shared<Object>> {
        match arguments.get(index)?.argument() {
            Value::Object(value) => Some(value),
            _ => None,
        }
    }

    /// The caller's variable behind a by-reference parameter.
    pub fn reference(arguments: &[impl Slot], index: usize) -> Option<&Shared<RefCell<Value>>> {
        match arguments.get(index)?.argument() {
            Value::Reference(value) => Some(value),
            _ => None,
        }
    }

    /// The argument as it is; null when it was left out.
    pub fn value(arguments: &[impl Slot], index: usize) -> &Value {
        arguments.get(index).map_or(&Value::Null, Slot::argument)
    }

    /// Whether the caller passed this argument at all (null counts as passed).
    pub fn given(arguments: &[impl Slot], index: usize) -> bool {
        index < arguments.len()
    }

    /// The argument at `index` as passed, if the caller passed one.
    pub fn get(arguments: &[impl Slot], index: usize) -> Option<&Value> {
        arguments.get(index).map(Slot::argument)
    }

    /// Copies of all arguments, for the trace of an error.
    pub fn to_values(arguments: &[impl Slot]) -> Vec<Value> {
        arguments
            .iter()
            .map(|slot| slot.argument().clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TestContext;
    use crate::{NativeResult, Param, ParamType};

    fn nothing(_context: &mut dyn Context, _arguments: &[Value]) -> NativeResult {
        Ok(Value::Null)
    }

    fn count_error(params: &'static [Param], given: usize) -> Option<String> {
        let entry = FunctionEntry::sync("f", params, nothing);
        let mut arguments = vec![Value::Null; given];
        match prepare_arguments(&entry, &mut arguments, &mut TestContext::default()) {
            Ok(()) => None,
            Err(NativeError::Throw { class, message, .. }) => Some(format!("{class}: {message}")),
            Err(NativeError::Unwind(_)) => Some("unwind".to_string()),
        }
    }

    #[test]
    fn argument_count_messages_match_php() {
        const ONE: &[Param] = &[Param::new("a", ParamType::Mixed)];
        const RANGE: &[Param] = &[
            Param::new("a", ParamType::Mixed),
            Param::new("b", ParamType::Mixed),
            Param::new("c", ParamType::Mixed),
            Param::new("d", ParamType::Mixed).optional(),
        ];
        const REST: &[Param] = &[
            Param::new("a", ParamType::Mixed),
            Param::new("rest", ParamType::Mixed).variadic(),
        ];

        assert_eq!(count_error(ONE, 1), None);
        assert_eq!(
            count_error(ONE, 0).as_deref(),
            Some("ArgumentCountError: f() expects exactly 1 argument, 0 given")
        );
        assert_eq!(
            count_error(ONE, 2).as_deref(),
            Some("ArgumentCountError: f() expects exactly 1 argument, 2 given")
        );
        assert_eq!(
            count_error(RANGE, 2).as_deref(),
            Some("ArgumentCountError: f() expects at least 3 arguments, 2 given")
        );
        assert_eq!(
            count_error(RANGE, 5).as_deref(),
            Some("ArgumentCountError: f() expects at most 4 arguments, 5 given")
        );
        assert_eq!(count_error(RANGE, 4), None);
        assert_eq!(
            count_error(REST, 0).as_deref(),
            Some("ArgumentCountError: f() expects at least 1 argument, 0 given")
        );
        assert_eq!(count_error(REST, 9), None);
    }

    fn prepare(params: &'static [Param], arguments: &mut [Value]) -> Result<(), String> {
        let entry = FunctionEntry::sync("f", params, nothing);
        match prepare_arguments(&entry, arguments, &mut TestContext::default()) {
            Ok(()) => Ok(()),
            Err(NativeError::Throw { message, .. }) => Err(message),
            Err(NativeError::Unwind(_)) => Err("unwind".to_string()),
        }
    }

    #[test]
    fn nullable_parameters_keep_null_and_name_it_in_errors() {
        const PARAMS: &[Param] = &[
            Param::new("length", ParamType::Int).nullable(),
            Param::new("key", ParamType::IntOrString).nullable(),
        ];
        let mut arguments = [Value::Null, Value::Null];
        assert_eq!(prepare(PARAMS, &mut arguments), Ok(()));
        assert!(arguments.iter().all(Value::is_null));

        let mut arguments = [Value::from("x"), Value::Null];
        assert_eq!(
            prepare(PARAMS, &mut arguments).unwrap_err(),
            "f(): Argument #1 ($length) must be of type ?int, string given"
        );
        let empty = Value::from(phera_value::PhpArray::new());
        let mut arguments = [Value::Int(1), empty];
        assert_eq!(
            prepare(PARAMS, &mut arguments).unwrap_err(),
            "f(): Argument #2 ($key) must be of type string|int|null, array given"
        );
    }

    #[test]
    fn by_reference_parameters_are_checked_inside_the_reference() {
        use std::cell::RefCell;

        const PARAMS: &[Param] = &[
            Param::new("array", ParamType::Array).by_ref(),
            Param::new("count", ParamType::Mixed).by_ref().optional(),
        ];
        let variable = phera_value::Shared::new(RefCell::new(Value::Null));
        let mut arguments = [Value::Reference(variable.clone())];
        assert_eq!(
            prepare(PARAMS, &mut arguments).unwrap_err(),
            "f(): Argument #1 ($array) must be of type array, null given"
        );

        *variable.borrow_mut() = Value::from(phera_value::PhpArray::new());
        let untouched = phera_value::Shared::new(RefCell::new(Value::from("anything")));
        let mut arguments = [
            Value::Reference(variable),
            Value::Reference(untouched.clone()),
        ];
        assert_eq!(prepare(PARAMS, &mut arguments), Ok(()));
        assert!(arguments.iter().all(Value::is_reference));
        assert_eq!(*untouched.borrow(), Value::from("anything"));
    }

    #[test]
    fn a_reference_passed_by_value_is_replaced_by_its_value() {
        use std::cell::RefCell;

        const PARAMS: &[Param] = &[Param::new("value", ParamType::Mixed)];
        let mut arguments = [Value::Reference(phera_value::Shared::new(RefCell::new(
            Value::Int(7),
        )))];
        assert_eq!(prepare(PARAMS, &mut arguments), Ok(()));
        assert_eq!(arguments[0], Value::Int(7));
    }
}
