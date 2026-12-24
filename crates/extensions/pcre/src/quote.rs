//! `preg_quote`: escapes the characters that mean something in a pattern.
//!
//! ```php
//! preg_quote('a.b#c', '/');   // "a\.b\#c"
//! preg_quote("a\0b");         // "a\000b": NUL as an octal escape
//! ```

use phera_extension_api::{NativeEnv, NativeResult, Value, args};

/// How many bytes each byte adds when it is quoted: 1 for the characters
/// that mean something in a pattern, 3 for NUL.
const ADDED: [u8; 256] = {
    let special = b".\\+*?[^]$(){}=!<>|:-#";
    let mut added = [0; 256];
    let mut index = 0;
    while index < special.len() {
        added[special[index] as usize] = 1;
        index += 1;
    }
    added[0] = 3;
    added
};

pub(crate) fn quote(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    let delimiter = args::bytes(arguments, 1).first().copied();
    let text = args::bytes(arguments, 0);
    let added = |byte: u8| match ADDED[usize::from(byte)] {
        0 if Some(byte) == delimiter => 1,
        added => added,
    };
    let more: usize = text.iter().map(|&byte| usize::from(added(byte))).sum();
    if more == 0 {
        return Ok(args::value(arguments, 0).clone());
    }
    let mut quoted = Vec::with_capacity(text.len() + more);
    for &byte in text {
        match added(byte) {
            0 => quoted.push(byte),
            1 => quoted.extend_from_slice(&[b'\\', byte]),
            _ => quoted.extend_from_slice(b"\\000"),
        }
    }
    Ok(Value::from(quoted))
}
