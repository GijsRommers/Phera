//! The JSON grammar over the tokens, with a stack of open containers
//! instead of recursion, so that `json_decode(str_repeat('[', 100000) ...)`
//! cannot overflow the Rust stack.
//!
//! ```php
//! json_decode('[1,]');                // null, JSON_ERROR_SYNTAX
//! json_decode('[}');                  // null, JSON_ERROR_STATE_MISMATCH
//! json_decode('{"a":1,"a":2}', true); // ['a' => 2]: a repeated key replaces
//! json_decode('[[1]]', true, 2);      // null, JSON_ERROR_DEPTH
//! ```

use super::scanner::{Container, Scanner, Token};
use crate::{error::Error, flags::DecodeFlags};
use phera_extension_api::{ArrayKey, PhpArray, Value};
use std::borrow::Cow;

/// Turns the members of a JSON object into a PHP object. The parser does
/// not know how objects are made: the caller passes this in.
pub(super) type ObjectFactory<'a> = &'a mut dyn FnMut(PhpArray) -> Value;

/// An open container.
struct Frame {
    container: Container,
    values: Option<Members>,
}

#[derive(Default)]
struct Members {
    key: Option<ArrayKey>,
    entries: PhpArray,
}

/// Parses a whole document. `factory` makes the objects, unless
/// `flags.associative` asks for arrays.
pub(super) fn parse(
    bytes: &[u8],
    depth: usize,
    flags: DecodeFlags,
    mut factory: Option<ObjectFactory<'_>>,
) -> Result<Value, Error> {
    let mut scanner = Scanner::new(bytes, flags, factory.is_some());
    let mut frames: Vec<Frame> = Vec::new();
    // Only a nested value needs a continuation. Read each key and its
    // colon together, then finish as many containers as the value closes.
    loop {
        let mut value = match scanner.next()? {
            Token::Open(container) => {
                if frames.len().saturating_add(1) >= depth {
                    return Err(Error::Depth);
                }
                let mut frame = Frame {
                    container,
                    values: factory.is_some().then(Members::default),
                };
                if scanner.closed(container)? {
                    frame.finish(&mut factory, flags)
                } else {
                    frame.begin_entry(&mut scanner, flags)?;
                    frames.push(frame);
                    continue;
                }
            }
            Token::Value(value) => value,
        };
        loop {
            let Some(frame) = frames.last_mut() else {
                scanner.end()?;
                return Ok(value);
            };
            frame.accept(value, flags)?;
            if scanner.consume(b',') {
                frame.begin_entry(&mut scanner, flags)?;
                break;
            }
            if !scanner.closed(frame.container)? {
                return Err(scanner.unexpected());
            }
            value = frames
                .pop()
                .ok_or(Error::Syntax)?
                .finish(&mut factory, flags);
        }
    }
}

impl Frame {
    fn begin_entry(&mut self, scanner: &mut Scanner<'_>, flags: DecodeFlags) -> Result<(), Error> {
        if self.container == Container::Object
            && let (Some(members), Some(name)) = (&mut self.values, scanner.member_name()?)
        {
            let name = match name {
                Cow::Borrowed(bytes) => bytes.into(),
                Cow::Owned(bytes) => bytes.into(),
            };
            members.key = Some(if flags.associative {
                ArrayKey::from_string(name)
            } else {
                ArrayKey::String(name)
            });
        }
        Ok(())
    }

    fn accept(&mut self, value: Value, flags: DecodeFlags) -> Result<(), Error> {
        if let Some(members) = &mut self.values {
            if let Some(key) = members.key.take() {
                // Check after the value so its errors take precedence.
                if !flags.associative
                    && key
                        .as_str_bytes()
                        .is_some_and(|name| name.first() == Some(&0))
                {
                    return Err(Error::Property);
                }
                members.entries.insert(key, value);
            } else {
                members.entries.push(value).map_err(|_| Error::Syntax)?;
            }
        }
        Ok(())
    }

    fn finish(self, factory: &mut Option<ObjectFactory<'_>>, flags: DecodeFlags) -> Value {
        match (self.values, factory) {
            (Some(members), Some(factory))
                if self.container == Container::Object && !flags.associative =>
            {
                factory(members.entries)
            }
            (Some(members), _) => Value::from(members.entries),
            (None, _) => Value::Null,
        }
    }
}
