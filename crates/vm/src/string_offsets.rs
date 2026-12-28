//! PHP string offset reads use byte positions, including negative offsets.

use phera_extension_api::{NativeError, NativeResult};
use phera_value::{ArrayKey, Value};

use crate::{Vm, access_mode::Missing};

impl Vm {
    /// One byte of a string, as `$s[2]` or `$s[-1]`.
    ///
    /// What a position outside the string gives depends on who asks:
    ///
    /// ```php
    /// $s = "abc";
    /// echo $s[3];          // "" and "Warning: Uninitialized string offset 3"
    /// isset($s[3]);        // false
    /// $s[3] ?? 'default';  // 'default'
    /// isset($s["x"]);      // false: not a position at all
    /// echo $s["x"];        // TypeError
    /// ```
    ///
    /// So for `isset`, `empty` and `??` the answer is null, which is how
    /// they see "not there".
    pub(crate) fn read_string_offset(
        &mut self,
        string: &[u8],
        key: ArrayKey,
        missing: Missing,
    ) -> NativeResult {
        let asking_whether_it_exists = missing != Missing::Warn;
        let index = match key {
            ArrayKey::Int(index) => index,
            ArrayKey::Interned(_) | ArrayKey::String(_) => {
                let bytes = key.as_str_bytes().expect("checked string key");
                let parsed = phera_value::parse_numeric(bytes);
                match parsed.value {
                    Some(phera_value::NumVal::Int(index)) if parsed.exact => index,
                    Some(phera_value::NumVal::Int(index)) => {
                        // A leading integer with trailing data (`"1x"`): PHP
                        // warns and uses the leading integer on a read and for
                        // `??`; isset/empty see no offset at all.
                        if missing == Missing::Isset {
                            return Ok(Value::Null);
                        }
                        self.warn(format!(
                            "Illegal string offset \"{}\"",
                            String::from_utf8_lossy(bytes)
                        ));
                        index
                    }
                    _ => {
                        // A non-numeric string or a float format (`"x"`,
                        // `"1.5"`): a TypeError on a read, absent otherwise.
                        if missing == Missing::Warn {
                            return Err(NativeError::type_error(
                                "Cannot access offset of type string on string",
                            ));
                        }
                        return Ok(Value::Null);
                    }
                }
            }
        };
        let from_start = if index < 0 {
            string.len() as i64 + index
        } else {
            index
        };
        let byte = usize::try_from(from_start)
            .ok()
            .and_then(|position| string.get(position));
        Ok(match byte {
            Some(byte) => Value::InternedStr(phera_value::InternedStr::byte(*byte)),
            None if asking_whether_it_exists => Value::Null,
            None => {
                self.warn(format!("Uninitialized string offset {index}"));
                Value::from("")
            }
        })
    }
}
