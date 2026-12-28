//! SQL parameters such as the values passed to mysqli_stmt::execute().

use std::io::Write as _;

use crate::drivers::mysql::Quoting;

#[derive(Clone, Debug)]
pub enum BoundValue {
    Null,
    Int(i64),
    /// Only MySQL's prepared statements take a number like this.
    Double(f64),
    String(Vec<u8>),
    Blob(Vec<u8>),
    Bool(bool),
}

/// A value as SQL text, for MySQL with the way its session reads strings.
pub fn literal(value: &BoundValue, mysql: Option<Quoting>) -> Vec<u8> {
    let mut output = Vec::new();
    push_literal(&mut output, value, mysql);
    output
}

pub fn push_literal(output: &mut Vec<u8>, value: &BoundValue, mysql: Option<Quoting>) {
    match (value, mysql) {
        (BoundValue::Null, _) => output.extend_from_slice(b"NULL"),
        (BoundValue::Int(value), _) => {
            let _ = write!(output, "{value}");
        }
        (BoundValue::Double(value), _) => {
            let _ = write!(output, "{value}");
        }
        (BoundValue::Bool(value), Some(_)) => output.push(if *value { b'1' } else { b'0' }),
        (BoundValue::Bool(value), None) => {
            output.extend_from_slice(if *value { b"'t'" } else { b"'f'" });
        }
        (BoundValue::String(bytes), Some(quoting)) => quoting.push_quoted(output, bytes),
        (BoundValue::Blob(bytes), Some(quoting)) => {
            output.extend_from_slice(b"_binary");
            quoting.push_quoted(output, bytes);
        }
        (BoundValue::String(bytes), None) => push_quoted(output, bytes),
        // PostgreSQL's text form of bytea: `'\x76'`.
        (BoundValue::Blob(bytes), None) => {
            output.extend_from_slice(b"'\\x");
            for byte in bytes {
                let _ = write!(output, "{byte:02x}");
            }
            output.push(b'\'');
        }
    }
}

/// `'O''Reilly'` for PostgreSQL.
pub fn push_quoted(output: &mut Vec<u8>, text: &[u8]) {
    output.push(b'\'');
    for (index, part) in text.split(|&byte| byte == b'\'').enumerate() {
        if index > 0 {
            output.extend_from_slice(b"''");
        }
        output.extend_from_slice(part);
    }
    output.push(b'\'');
}
