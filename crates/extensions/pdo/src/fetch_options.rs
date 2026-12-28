//! Validate fetch-mode arguments before changing a statement's fetch configuration.

use phera_extension_api::{NativeError, Value, args};

use crate::constants::{
    FETCH_CLASS, FETCH_CLASS_FLAGS, FETCH_COLUMN, FETCH_GROUPING, FETCH_KEY_PAIR, FETCH_KNOWN_BITS,
    FETCH_MODE_BITS,
};
use crate::fetch::FetchMode;

#[derive(Clone, Copy)]
pub enum Method {
    Query,
    SetMode,
    All,
}

impl Method {
    fn name(self) -> &'static str {
        match self {
            Self::Query => "PDO::query",
            Self::SetMode => "PDOStatement::setFetchMode",
            Self::All => "PDOStatement::fetchAll",
        }
    }
}

pub struct Configuration {
    pub mode: FetchMode,
    pub column: usize,
    /// Whether `column` was asked for. Otherwise groups of a column have the
    /// first as their key and the second as their values.
    pub has_column: bool,
    pub flags: i64,
}

pub fn validate(
    method: Method,
    arguments: &[Value],
    default: FetchMode,
    default_column: usize,
    default_flags: i64,
) -> Result<Configuration, NativeError> {
    let offset = usize::from(matches!(method, Method::Query));
    let name = method.name();
    let number = args::int(arguments, offset).unwrap_or(0);
    let argument = if offset == 1 {
        "#2 ($fetchMode)"
    } else {
        "#1 ($mode)"
    };
    if number < 0 || number & !FETCH_KNOWN_BITS != 0 || number & FETCH_MODE_BITS > FETCH_KEY_PAIR {
        return Err(NativeError::value_error(format!(
            "{name}(): Argument {argument} must be a bitmask of PDO::FETCH_* constants"
        )));
    }
    if number & FETCH_CLASS_FLAGS != 0 && number & FETCH_MODE_BITS != FETCH_CLASS {
        return Err(NativeError::value_error(format!(
            "{name}(): Argument {argument} cannot use PDO::FETCH_CLASSTYPE, \
             PDO::FETCH_PROPS_LATE, or PDO::FETCH_SERIALIZE fetch flags with a fetch \
             mode other than PDO::FETCH_CLASS"
        )));
    }
    // The number of arguments goes by this one, whatever the default is.
    let asked = number & FETCH_MODE_BITS;
    let uses_default = asked == 0;
    let mode = FetchMode::parse(asked, default)?;
    let flags = match method {
        // PHP does not group pairs.
        _ if matches!(mode, FetchMode::KeyPair) => 0,
        Method::All if uses_default => number & FETCH_GROUPING | default_flags,
        // `setFetchMode(PDO::FETCH_GROUP)` is the default as it is.
        _ if uses_default => default_flags,
        _ => number & FETCH_GROUPING,
    };
    if asked == FETCH_CLASS {
        return Ok(Configuration {
            mode,
            column: 0,
            has_column: false,
            flags,
        });
    }
    let expected = offset + 1 + usize::from(asked == FETCH_COLUMN);
    let count = arguments.len();
    if matches!(method, Method::All) && count > 2 {
        let third = args::value(arguments, 2);
        if !matches!(third, Value::Array(_) | Value::Null) {
            return Err(NativeError::type_error(format!(
                "{name}(): Argument #3 must be of type ?array, {} given",
                type_name(third)
            )));
        }
    }
    let valid = match method {
        Method::All => count <= expected,
        Method::Query if count <= 1 => true,
        _ => count == expected,
    };
    if !valid {
        let qualifier = if matches!(method, Method::All) && expected == 2 {
            "at most"
        } else {
            "exactly"
        };
        let noun = if matches!(method, Method::All) {
            "argument"
        } else {
            "arguments"
        };
        return Err(NativeError::argument_count_error(format!(
            "{name}() expects {qualifier} {expected} {noun} for the fetch mode provided, \
             {count} given"
        )));
    }
    let has_argument = asked == FETCH_COLUMN && count > offset + 1;
    let column = if has_argument {
        let value = args::value(arguments, offset + 1);
        let column = match value {
            Value::Int(column) => *column,
            Value::InternedStr(text) => text.to_string_lossy().parse::<i64>().map_err(|_| {
                NativeError::type_error(format!(
                    "{name}(): Argument #{} must be of type int, string given",
                    offset + 2
                ))
            })?,
            Value::String(text) => text.to_string_lossy().parse::<i64>().map_err(|_| {
                NativeError::type_error(format!(
                    "{name}(): Argument #{} must be of type int, string given",
                    offset + 2
                ))
            })?,
            _ => {
                return Err(NativeError::type_error(format!(
                    "{name}(): Argument #{} must be of type int, {} given",
                    offset + 2,
                    type_name(value)
                )));
            }
        };
        usize::try_from(column).map_err(|_| {
            NativeError::value_error(format!(
                "{name}(): Argument #{} must be greater than or equal to 0",
                offset + 2
            ))
        })?
    } else if uses_default {
        default_column
    } else {
        0
    };
    Ok(Configuration {
        mode,
        column,
        has_column: has_argument || uses_default,
        flags,
    })
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Int(_) => "int",
        Value::InternedStr(_) | Value::String(_) => "string",
        Value::Double(_) => "float",
        Value::Boolean(_) => "bool",
        Value::Null => "null",
        Value::Array(_) => "array",
        _ => "object",
    }
}
