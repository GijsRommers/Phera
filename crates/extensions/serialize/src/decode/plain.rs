//! A serialized array of scalars can be assembled directly into PHP arrays.

use phera_extension_api::value::Shared;

use phera_extension_api::serialization::{ActiveUnserializePolicy, UnserializePolicy};
use phera_extension_api::{ArrayKey, Context, MethodEnv, NativeResult, PhpArray, Value};

use super::{php_string, report_wire_diagnostic};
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
    let (text, options) = match arguments {
        [Some(text)] => (text, None),
        [Some(text), Some(Value::Array(options))] => (text, Some(options)),
        _ => return None,
    };
    let bytes = text.as_str_bytes()?;
    let mut policy = ActiveUnserializePolicy::outermost(env.native())?;
    if let Some(options) = options {
        // No class can be instantiated by build. Both boolean policies
        // therefore agree here. Leave class lists, references and invalid
        // options to the full decoder, which may call PHP or raise an error.
        if !matches!(
            options.get_str_bytes(b"allowed_classes"),
            None | Some(Value::Boolean(_))
        ) {
            return None;
        }
        if let Some(depth) = options.get_str_bytes(b"max_depth") {
            let Value::Int(depth) = depth else {
                return None;
            };
            policy.max_depth = usize::try_from(*depth).ok()?;
        }
    }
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
        let mut value = match read_token(report, reader, false)? {
            Token::Null => Value::Null,
            Token::Bool(value) => Value::Bool(value),
            Token::Int(value) => Value::Int(value),
            Token::Float(value) => Value::Float(value),
            Token::String(value) => Value::String(php_string(value)),
            Token::Array(0) => {
                reader.close()?;
                Value::Array(Shared::default())
            }
            Token::Array(remaining) => {
                if policy.depth_exceeded(frames.len()) {
                    if let Report::To(context) = report {
                        context.warning(policy.depth_warning("unserialize"));
                    }
                    return Err(ParseError);
                }
                // A wire string such as "0" can start a packed array.
                let key = read_key(report, reader)?;
                let room = remaining.min(TRUSTED_COUNT);
                frames.push(Frame {
                    array: PhpArray::with_capacity_for(room, !matches!(key, ArrayKey::Int(_))),
                    remaining,
                    key: Some(key),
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
                frame.key = Some(read_key(report, reader)?);
                break;
            }
            reader.close()?;
            let frame = frames.pop().ok_or(ParseError)?;
            value = Value::Array(Shared::new(frame.array));
        }
    }
}

#[inline]
fn read_key(report: &mut Report<'_>, reader: &mut Reader<'_>) -> Result<ArrayKey, ParseError> {
    match read_token(report, reader, true)? {
        Token::Int(key) => Ok(ArrayKey::Int(key)),
        Token::String(key) => Ok(ArrayKey::from_string(php_string(key))),
        _ => Err(ParseError),
    }
}

#[inline]
fn read_token<'a>(
    report: &mut Report<'_>,
    reader: &mut Reader<'a>,
    key: bool,
) -> Result<Token<'a>, ParseError> {
    let token = reader.token(key);
    if let Some(diagnostic) = reader.take_diagnostic() {
        match report {
            Report::To(context) => report_wire_diagnostic(*context, diagnostic, "unserialize"),
            Report::Never => {}
            Report::Refuse => return Err(ParseError),
        }
    }
    token
}
