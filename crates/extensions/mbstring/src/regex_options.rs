//! Request-local mbregex flags and syntax. PHP prints flags in a fixed order
//! and combines multiline and singleline into "p".
use phera_extension_api::{NativeEnv, NativeError, NativeResult, Value, args};

use crate::state::Settings;

const IGNORE_CASE: u8 = 1;
const EXTENDED: u8 = 2;
const MULTILINE: u8 = 4;
const SINGLELINE: u8 = 8;
const BOTH: u8 = MULTILINE | SINGLELINE;
const LONGEST: u8 = 16;
const NOT_EMPTY: u8 = 32;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Options {
    flags: u8,
    syntax: u8,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            flags: BOTH,
            syntax: b'r',
        }
    }
}

impl Options {
    fn parse(bytes: &[u8]) -> Result<Self, NativeError> {
        let mut flags = 0;
        let mut syntax = b'r';
        for &byte in bytes {
            flags |= match byte {
                b'i' => IGNORE_CASE,
                b'x' => EXTENDED,
                b'm' => MULTILINE,
                b's' => SINGLELINE,
                b'p' => BOTH,
                b'l' => LONGEST,
                b'n' => NOT_EMPTY,
                b'j' | b'u' | b'g' | b'c' | b'r' | b'z' | b'b' | b'd' => {
                    syntax = byte;
                    continue;
                }
                _ => {
                    return Err(NativeError::value_error(format!(
                        "Option \"{}\" is not supported",
                        char::from(byte)
                    )));
                }
            };
        }
        Ok(Self { flags, syntax })
    }

    fn name(self) -> String {
        let mut name = String::with_capacity(6);
        if self.flags & IGNORE_CASE != 0 {
            name.push('i');
        }
        if self.flags & EXTENDED != 0 {
            name.push('x');
        }
        name.push_str(match self.flags & BOTH {
            BOTH => "p",
            MULTILINE => "m",
            SINGLELINE => "s",
            _ => "",
        });
        if self.flags & LONGEST != 0 {
            name.push('l');
        }
        if self.nonempty() {
            name.push('n');
        }
        name.push(char::from(self.syntax));
        name
    }

    pub fn ruby(self) -> bool {
        self.syntax == b'r'
    }

    pub fn nonempty(self) -> bool {
        self.flags & NOT_EMPTY != 0
    }

    pub fn configure(self, builder: &mut pcre2::bytes::RegexBuilder) {
        // Oniguruma's multiline controls dot and singleline controls anchors.
        builder
            .caseless(self.flags & IGNORE_CASE != 0)
            .extended(self.flags & EXTENDED != 0)
            .dotall(self.flags & MULTILINE != 0 || matches!(self.syntax, b'b' | b'd'))
            .multi_line(
                self.flags & SINGLELINE == 0 && !matches!(self.syntax, b'b' | b'd' | b'z' | b'j'),
            );
    }
}

pub fn mb_regex_set_options(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let settings = ctx.state().slot_or_default::<Settings>();
    let previous = settings.regex_options;
    if let Some(value) = args::string(a, 0) {
        settings.regex_options = Options::parse(value.as_bytes())?;
    }
    Ok(Value::from(previous.name()))
}
