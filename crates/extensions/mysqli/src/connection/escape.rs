//! `mysqli_real_escape_string($db, $text)` follows the active SQL escaping mode.

use phera_db_drivers::drivers::mysql::{Encoding, Quoting};
use phera_extension_api::{NativeResult, Value};

use super::{Connection, Handle};

impl Connection {
    pub fn quoting(&self) -> Quoting {
        Quoting {
            encoding: Encoding::of(self.charset.as_deref().unwrap_or("utf8mb4")),
            backslashes: self.backslashes,
        }
    }
}

pub fn escape(handle: Handle, bytes: &[u8]) -> NativeResult {
    let state = handle.borrow();
    state.ensure_open()?;
    let mut output = Vec::with_capacity(bytes.len());
    state.quoting().push(&mut output, bytes);
    Ok(Value::from(output))
}
