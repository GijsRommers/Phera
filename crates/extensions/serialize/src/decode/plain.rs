//! A serialized array of scalars can be assembled directly into PHP arrays.

use std::rc::Rc;

use phera_extension_api::serialization::{ActiveUnserializePolicy, UnserializePolicy};
use phera_extension_api::{ArrayKey, Context, MethodEnv, NativeResult, PhpArray, Value};

use super::{emit_diagnostic, php_string};
use crate::wire::{ParseError, Reader, Token};

/// Without object or reference syntax, no later value can change an earlier
/// array entry or require a PHP call. A tag inside a string can only opt out.
pub(super) fn applies(bytes: &[u8]) -> bool {
    match bytes.first() {
        Some(b'a') => !super::has_wire_tags(bytes, &[b"O:", b"C:", b"E:", b"R:", b"r:"]),
        Some(b'O' | b'C' | b'E' | b'R' | b'r') => false,
        _ => true,
    }
}

/// What happens when the input has something to report.
enum Report<'a> {
    /// `unserialize()` reports it to PHP.
    To(&'a mut dyn Context),
    /// It is left out, as for session data.
    Never,
    /// The value is not built; the general decoder starts over and reports.
    Refuse,
}

/// `unserialize($text)` of text that holds no object and no reference and
/// has nothing to report. Nothing is changed before that is known.
pub(crate) fn quiet(env: &mut dyn MethodEnv, arguments: &[Option<Value>]) -> Option<Value> {
    let [Some(text)] = arguments else {
        return None;
    };
    let bytes = text.as_str_bytes()?;
    let policy = ActiveUnserializePolicy::outermost(env.native())?;
    let mut reader = Reader::new(bytes);
    let value = build(&mut Report::Refuse, &mut reader, &policy).ok()?;
    (reader.offset() == bytes.len()).then_some(value)
}

/// How many entries an array has room for before any is read: the count in
/// the text is not to be trusted further.
const TRUSTED_COUNT: usize = 64;

struct Frame {
    array: PhpArray,
    remaining: usize,
    key: Option<ArrayKey>,
}

pub(super) fn read(
    context: &mut dyn Context,
    bytes: &[u8],
    policy: &UnserializePolicy,
) -> NativeResult {
    let mut reader = Reader::new(bytes);
    match build(&mut Report::To(context), &mut reader, policy) {
        Ok(value) => {
            super::report_extra(context, reader.offset(), bytes.len());
            Ok(value)
        }
        Err(_) => {
            super::report_offset(context, reader.offset(), bytes.len());
            Ok(Value::Bool(false))
        }
    }
}

pub(super) fn try_read(bytes: &[u8], policy: &UnserializePolicy) -> Option<Value> {
    let mut reader = Reader::new(bytes);
    build(&mut Report::Never, &mut reader, policy).ok()
}

fn build(
    report: &mut Report<'_>,
    reader: &mut Reader<'_>,
    policy: &UnserializePolicy,
) -> Result<Value, ParseError> {
    let mut frames: Vec<Frame> = Vec::new();
    loop {
        if let Some(frame) = frames.last_mut() {
            let key = read_token(report, reader, true)?;
            frame.key = Some(match key {
                Token::Int(key) => ArrayKey::Int(key),
                Token::String(key) => {
                    ArrayKey::from_value(&Value::String(php_string(key))).map_err(|_| ParseError)?
                }
                _ => return Err(ParseError),
            });
        }
        let mut value = match read_token(report, reader, false)? {
            Token::Null => Value::Null,
            Token::Bool(value) => Value::Bool(value),
            Token::Int(value) => Value::Int(value),
            Token::Float(value) => Value::Float(value),
            Token::String(value) => Value::String(php_string(value)),
            Token::Array(0) => {
                reader.close()?;
                Value::Array(Rc::default())
            }
            Token::Array(remaining) => {
                if policy.depth_exceeded(frames.len()) {
                    if let Report::To(context) = report {
                        context.warning(policy.depth_warning("unserialize"));
                    }
                    return Err(ParseError);
                }
                let room = remaining.min(TRUSTED_COUNT);
                frames.push(Frame {
                    array: if reader.at_string() {
                        PhpArray::with_map_capacity(room)
                    } else {
                        PhpArray::with_capacity(room)
                    },
                    remaining,
                    key: None,
                });
                continue;
            }
            _ => return Err(ParseError),
        };
        loop {
            let Some(frame) = frames.last_mut() else {
                return Ok(value);
            };
            let key = frame.key.take().ok_or(ParseError)?;
            frame.array.insert(key, value);
            frame.remaining -= 1;
            if frame.remaining != 0 {
                break;
            }
            reader.close()?;
            let frame = frames.pop().ok_or(ParseError)?;
            value = Value::Array(Rc::new(frame.array));
        }
    }
}

fn read_token<'a>(
    report: &mut Report<'_>,
    reader: &mut Reader<'a>,
    key: bool,
) -> Result<Token<'a>, ParseError> {
    let token = reader.token(key);
    match report {
        Report::To(context) => emit_diagnostic(&mut **context, reader),
        Report::Never => {
            let _ = reader.take_diagnostic();
        }
        Report::Refuse if reader.take_diagnostic().is_some() => return Err(ParseError),
        Report::Refuse => {}
    }
    token
}
