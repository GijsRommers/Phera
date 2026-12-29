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
use phera_extension_api::{ArrayKey, PhpArray, RowShape, Value};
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
    /// An array lends its layout to the object currently being read.
    rows: Option<Box<Rows>>,
}

/// In a list of like-shaped objects only the values change. Use the first
/// object's keys and one shared array index, scoped to this list.
struct Rows {
    keys: Vec<ArrayKey>,
    shape: RowShape,
    values: Vec<Value>,
}

impl Rows {
    fn new(first: &PhpArray) -> Option<Box<Self>> {
        // Bound temporary storage per open list, even if a very wide
        // object is followed by a single unrelated one.
        if first.len() > 128 {
            return None;
        }
        let keys: Vec<_> = first.keys().collect();
        // Numeric array keys have already lost their original text.
        if keys.iter().any(|key| matches!(key, ArrayKey::Int(_))) {
            return None;
        }
        let shape = RowShape::new(keys.iter().cloned())?;
        Some(Box::new(Self {
            keys,
            shape,
            values: Vec::with_capacity(first.len()),
        }))
    }

    fn next_name(&self) -> Option<&[u8]> {
        self.keys
            .get(self.values.len())
            .and_then(ArrayKey::as_str_bytes)
    }

    /// A shorter row or a different key. Insert the prefix once, then
    /// let ordinary insertion handle the rest, including duplicates.
    fn flush(self, entries: &mut PhpArray) {
        for (key, value) in self.keys.into_iter().zip(self.values) {
            entries.insert(key, value);
        }
    }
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
                    if container == Container::Object
                        && let Some(parent) = array_parent(&mut frames)
                        && let Some(members) = &mut frame.values
                    {
                        members.rows = parent.rows.take();
                    }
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
            let mut closed = frames.pop().ok_or(Error::Syntax)?;
            if closed.container == Container::Object
                && let Some(members) = &mut closed.values
                && let Some(parent) = array_parent(&mut frames)
            {
                if let Some(mut rows) = members.rows.take() {
                    if rows.values.len() == rows.keys.len() {
                        members.entries = rows.shape.row(rows.values.drain(..));
                        parent.rows = Some(rows);
                    } else {
                        rows.flush(&mut members.entries);
                    }
                } else if parent.entries.is_empty() && scanner.another_object() {
                    parent.rows = Rows::new(&members.entries);
                }
            }
            value = closed.finish(&mut factory, flags);
        }
    }
}

fn array_parent(frames: &mut [Frame]) -> Option<&mut Members> {
    let parent = frames.last_mut()?;
    if parent.container == Container::Array {
        parent.values.as_mut()
    } else {
        None
    }
}

impl Frame {
    fn begin_entry(&mut self, scanner: &mut Scanner<'_>, flags: DecodeFlags) -> Result<(), Error> {
        if self.container == Container::Object
            && let (Some(members), Some(name)) = (&mut self.values, scanner.member_name()?)
        {
            if let Some(rows) = &members.rows
                && rows.next_name() == Some(name.as_ref())
            {
                return Ok(());
            }
            if let Some(rows) = members.rows.take() {
                rows.flush(&mut members.entries);
            }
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
            if self.container == Container::Object
                && let Some(rows) = &mut members.rows
            {
                rows.values.push(value);
            } else if let Some(key) = members.key.take() {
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
