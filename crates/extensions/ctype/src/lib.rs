//! The `ctype_*` functions: does every byte of a string belong to a class?
//!
//! ```php
//! ctype_digit('123');   // true
//! ctype_digit('');      // false: the empty string is in no class
//! ctype_digit(53);      // true, deprecated: an int from -128 to 255 is a byte ('5')
//! ctype_digit(256);     // true, deprecated: a larger int stands for its digits
//! ```
//!
//! The classes are ASCII, as in PHP's default "C" locale.

pub mod frameless;

use phera_extension_api::{
    Extension, FunctionEntry, NativeEnv, NativeResult, Param, ParamType, Registry, Value,
};

pub struct Ctype;

const CTYPE_PARAMS: &[Param] = &[Param::new("text", ParamType::Mixed)];

impl Extension for Ctype {
    fn name(&self) -> &'static str {
        "ctype"
    }

    fn register(&self, registry: &mut Registry) {
        for &(name, function) in frameless::FUNCTIONS {
            registry.function(FunctionEntry::lean(name, CTYPE_PARAMS, function));
        }
    }
}

/// Whether the argument, a string, is non-empty and all of its bytes are in
/// the class. Anything else is deprecated: an int from -128 to 255 is
/// checked as one byte (a negative one plus 256), a larger int as its
/// decimal digits (with a `-` when negative), and other types are false.
fn check(
    context: &mut dyn NativeEnv,
    arguments: &[Value],
    name: &str,
    in_class: fn(&[u8]) -> bool,
) -> NativeResult {
    let value = arguments.first().unwrap_or(&Value::Null).deref();
    if let Some(string) = value.as_str_bytes() {
        return Ok(Value::Bool(in_class(string)));
    }
    context.deprecated(format!(
        "{name}(): Argument of type {} will be interpreted as string in the future",
        value.type_name()
    ));
    let result = match &*value {
        Value::Int(integer) => frameless::check_int(*integer, in_class),
        _ => false,
    };
    Ok(Value::Bool(result))
}
