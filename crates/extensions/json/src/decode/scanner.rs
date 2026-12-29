//! Splitting a JSON document into tokens.
//!
//! ```php
//! json_decode('"\ud83d\ude00"');   // "😀": a surrogate pair is one character
//! json_decode('"\ud83d"');          // null, JSON_ERROR_UTF16: half a pair
//! json_decode("\"a\x01\"");        // null, JSON_ERROR_CTRL_CHAR
//! json_decode('[1e999]');           // [INF]
//! ```
use crate::error::Error;
use crate::flags::{DecodeFlags, InvalidUtf8};
use phera_extension_api::Value;
use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Container {
    Array,
    Object,
}

#[derive(Debug)]
pub(super) enum Token {
    Value(Value),
    Open(Container),
}

pub(super) struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
    flags: DecodeFlags,
    build_values: bool,
}

impl<'a> Scanner<'a> {
    pub fn new(bytes: &'a [u8], flags: DecodeFlags, build_values: bool) -> Self {
        Self {
            bytes,
            pos: 0,
            flags,
            build_values,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn take(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.pos += 1;
        Some(byte)
    }

    /// Outside strings PHP accepts only the four JSON whitespace characters.
    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1;
        }
    }

    /// Look ahead only to decide whether to prepare a shared row layout.
    pub fn another_object(&self) -> bool {
        let mut next = Self { ..*self };
        next.consume(b',') && next.consume(b'{')
    }

    pub fn consume(&mut self, expected: u8) -> bool {
        self.whitespace();
        if self.peek() != Some(expected) {
            return false;
        }
        self.pos += 1;
        true
    }

    /// A mismatched closer is a state error only where a closer is legal.
    /// After a comma or colon it is an ordinary syntax error.
    pub fn closed(&mut self, container: Container) -> Result<bool, Error> {
        self.whitespace();
        let closing = match self.peek() {
            Some(b']') => Container::Array,
            Some(b'}') => Container::Object,
            _ => return Ok(false),
        };
        if container != closing {
            return Err(Error::State);
        }
        self.pos += 1;
        Ok(true)
    }

    /// PHP scans even an unexpected token. A lexical error such as a
    /// malformed UTF-8 sequence takes precedence over the missing separator.
    #[cold]
    pub fn unexpected(&mut self) -> Error {
        self.next().err().unwrap_or(Error::Syntax)
    }

    pub fn end(&mut self) -> Result<(), Error> {
        self.whitespace();
        if self.pos == self.bytes.len() {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    pub fn member_name(&mut self) -> Result<Option<Cow<'a, [u8]>>, Error> {
        if !self.consume(b'"') {
            return Err(self.unexpected());
        }
        let name = self.string()?;
        if !self.consume(b':') {
            return Err(self.unexpected());
        }
        Ok(name)
    }

    pub fn next(&mut self) -> Result<Token, Error> {
        self.whitespace();
        Ok(match self.take() {
            Some(b'[') => Token::Open(Container::Array),
            Some(b'{') => Token::Open(Container::Object),
            Some(b'"') => Token::Value(match self.string()? {
                Some(Cow::Borrowed(bytes)) => Value::from(bytes),
                Some(Cow::Owned(bytes)) => Value::from(bytes),
                None => Value::Null,
            }),
            Some(b'-' | b'0'..=b'9') => {
                self.pos -= 1;
                Token::Value(self.number()?)
            }
            Some(b'n') => {
                self.literal(b"ull")?;
                Token::Value(Value::Null)
            }
            Some(b't') => {
                self.literal(b"rue")?;
                Token::Value(Value::Bool(true))
            }
            Some(b'f') => {
                self.literal(b"alse")?;
                Token::Value(Value::Bool(false))
            }
            Some(byte) if byte < 32 => return Err(Error::Control),
            // Outside a string: invalid UTF-8 is a UTF-8 error, a valid
            // character a syntax error.
            Some(byte) if byte >= 128 => {
                self.pos -= 1;
                self.utf8()?;
                return Err(Error::Syntax);
            }
            _ => return Err(Error::Syntax),
        })
    }

    fn literal(&mut self, suffix: &[u8]) -> Result<(), Error> {
        for &expected in suffix {
            if self.take() != Some(expected) {
                return Err(Error::Syntax);
            }
        }
        Ok(())
    }

    /// Reads one UTF-8 character, or, when the bytes are not one, skips one
    /// byte and fails, as PHP's scanner does.
    fn utf8(&mut self) -> Result<&'a [u8], Error> {
        let first = self.peek().ok_or(Error::Syntax)?;
        let length = match first {
            0..=127 => 1,
            194..=223 => 2,
            224..=239 => 3,
            240..=244 => 4,
            _ => 0,
        };
        let candidate = self.bytes.get(self.pos..self.pos.saturating_add(length));
        if length != 0
            && let Some(bytes) = candidate
            && std::str::from_utf8(bytes).is_ok()
        {
            self.pos += length;
            return Ok(bytes);
        }
        self.pos += 1;
        Err(Error::Utf8)
    }

    /// Keep a run in the input until an escape or invalid sequence
    /// actually changes the bytes. Validation never needs a buffer.
    fn string(&mut self) -> Result<Option<Cow<'a, [u8]>>, Error> {
        let mut start = self.pos;
        let mut output: Option<Vec<u8>> = None;
        loop {
            let at = self.pos;
            match self.take() {
                Some(b'"') => {
                    let tail = &self.bytes[start..at];
                    return Ok(self.build_values.then(|| match output {
                        None => Cow::Borrowed(tail),
                        Some(mut bytes) => {
                            bytes.extend_from_slice(tail);
                            Cow::Owned(bytes)
                        }
                    }));
                }
                Some(b'\\') => {
                    let dest = self.build_values.then(|| {
                        let bytes = output.get_or_insert_with(Vec::new);
                        if start != at {
                            bytes.extend_from_slice(&self.bytes[start..at]);
                        }
                        bytes
                    });
                    self.escape(dest)?;
                    start = self.pos;
                }
                None | Some(0..=31) => return Err(Error::Control),
                Some(32..=127) => {
                    self.pos += crate::string::plain_run::<false, false>(&self.bytes[self.pos..]);
                }
                Some(_) => {
                    let bytes = &self.bytes[at..];
                    // Stop before syntax that needs its own error or escape handling.
                    let end = crate::string::plain_run::<false, true>(bytes);
                    self.pos = at + end;
                    let mut pos = at;
                    for chunk in bytes[..end].utf8_chunks() {
                        pos += chunk.valid().len();
                        if chunk.invalid().is_empty() {
                            break;
                        }
                        if matches!(self.flags.invalid_utf8, InvalidUtf8::Fail) {
                            return Err(Error::Utf8);
                        }
                        if self.build_values {
                            let bytes = output.get_or_insert_with(Vec::new);
                            bytes.extend_from_slice(&self.bytes[start..pos]);
                            if matches!(self.flags.invalid_utf8, InvalidUtf8::Substitute) {
                                // PHP substitutes each invalid byte during decoding.
                                for _ in chunk.invalid() {
                                    bytes.extend_from_slice("\u{fffd}".as_bytes());
                                }
                            }
                        }
                        pos += chunk.invalid().len();
                        start = pos;
                    }
                }
            }
        }
    }

    fn escape(&mut self, output: Option<&mut Vec<u8>>) -> Result<(), Error> {
        let byte = match self.take() {
            Some(b'"') => b'"',
            Some(b'\\') => b'\\',
            Some(b'/') => b'/',
            Some(b'b') => 8,
            Some(b'f') => 12,
            Some(b'n') => 10,
            Some(b'r') => 13,
            Some(b't') => 9,
            Some(b'u') => {
                let scalar = self.unicode()?;
                if let Some(output) = output {
                    let mut bytes = [0; 4];
                    output.extend_from_slice(scalar.encode_utf8(&mut bytes).as_bytes());
                }
                return Ok(());
            }
            _ => return Err(Error::Syntax),
        };
        if let Some(output) = output {
            output.push(byte);
        }
        Ok(())
    }

    fn hex(&mut self) -> Result<u32, Error> {
        let mut number = 0;
        for _ in 0..4 {
            let digit = char::from(self.take().ok_or(Error::Syntax)?)
                .to_digit(16)
                .ok_or(Error::Syntax)?;
            number = number * 16 + digit;
        }
        Ok(number)
    }

    /// The character of a `\u` escape, reading the second half of a
    /// surrogate pair too. A malformed escape is a syntax error, half a
    /// pair a UTF-16 error.
    fn unicode(&mut self) -> Result<char, Error> {
        let first = self.hex()?;
        let scalar = if (0xd800..=0xdbff).contains(&first) {
            if self.take() != Some(b'\\') || self.take() != Some(b'u') {
                return Err(Error::Utf16);
            }
            let second = self.hex().map_err(|_| Error::Utf16)?;
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err(Error::Utf16);
            }
            0x10000 + ((first - 0xd800) << 10) + second - 0xdc00
        } else {
            first
        };
        char::from_u32(scalar).ok_or(Error::Utf16)
    }

    /// An integer too large for an int is a float, or with
    /// `JSON_BIGINT_AS_STRING` a string of its digits.
    fn number(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        let negative = self.peek() == Some(b'-');
        if negative {
            self.pos += 1;
        }
        let digits = self.pos;
        let magnitude = match self.take() {
            Some(b'0') => 0,
            Some(first @ b'1'..=b'9') => {
                let mut number = i64::from(first - b'0');
                while let Some(digit @ b'0'..=b'9') = self.peek() {
                    // Only use the accumulator for up to 18 digits. Longer
                    // tokens use the original bytes, even if this wraps.
                    number = number
                        .wrapping_mul(10)
                        .wrapping_add(i64::from(digit - b'0'));
                    self.pos += 1;
                }
                number
            }
            _ => return Err(Error::Syntax),
        };
        let mut integer = true;
        if self.peek() == Some(b'.') {
            integer = false;
            self.pos += 1;
            if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                return Err(Error::Syntax);
            }
            self.digits();
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            integer = false;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                return Err(Error::Syntax);
            }
            self.digits();
        }
        if !self.build_values {
            return Ok(Value::Null);
        }
        if integer && self.pos - digits <= 18 {
            return Ok(Value::Int(if negative { -magnitude } else { magnitude }));
        }
        let text = std::str::from_utf8(self.bytes.get(start..self.pos).ok_or(Error::Syntax)?)
            .map_err(|_| Error::Syntax)?;
        if integer {
            if let Ok(number) = text.parse::<i64>() {
                return Ok(Value::Int(number));
            }
            if self.flags.bigint_as_string {
                return Ok(Value::from(text));
            }
        }
        text.parse::<f64>()
            .map(Value::Float)
            .map_err(|_| Error::Syntax)
    }

    fn digits(&mut self) {
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.pos += 1;
        }
    }
}
