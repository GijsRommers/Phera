//! Redis nil becomes PHP false; associative and serialized replies are method-specific.
pub(crate) mod raw;
mod streams;
use crate::options::{ReplyOptions, deserialize};
use crate::resp::RespValue as Reply;
use phera_extension_api::{ArrayKey, Context, NativeResult, PhpArray, PhpString, Value};

#[derive(Clone, Copy)]
pub enum Shape {
    Raw,
    Literal,
    Value,
    Metadata,
    Values,
    Bool,
    Float,
    Floats,
    Type,
    Pairs,
    RawPairs,
    Zipped,
    Scores,
    Info,
    StreamInfo,
    Fields,
    Pop { sorted: bool },
    MultiPop { sorted: bool },
    Entries,
    Streams,
    AutoClaim { just_id: bool },
    Coordinates,
}

pub async fn convert(
    context: &mut dyn Context,
    options: &ReplyOptions,
    shape: Shape,
    fields: &[Vec<u8>],
    reply: Reply,
) -> NativeResult {
    if matches!(reply, Reply::Nil) && matches!(shape, Shape::Values) {
        return Ok(Value::from(PhpArray::new()));
    }
    // Before the nil and error checks: `getWithMeta()` reports a missing
    // key as [false, ['length' => -1]].
    if matches!(shape, Shape::Metadata) {
        return with_metadata(context, options, reply).await;
    }
    if matches!(reply, Reply::Nil) && matches!(shape, Shape::Pop { .. } | Shape::Streams) {
        return Ok(if options.null_multibulk {
            Value::Null
        } else {
            Value::from(PhpArray::new())
        });
    }
    if matches!(
        reply,
        Reply::Nil | Reply::Boolean(false) | Reply::ServerError(_)
    ) {
        return raw::convert(reply, options);
    }
    match shape {
        Shape::Literal => raw::convert(reply, options),
        Shape::Zipped => raw::zipped(reply, options),
        Shape::Raw => raw::convert(
            reply,
            &ReplyOptions {
                reply_literal: false,
                ..*options
            },
        ),
        Shape::Bool => Ok(Value::Bool(
            matches!(reply, Reply::Int(i) if i != 0)
                || matches!(reply, Reply::Okay | Reply::Boolean(true)),
        )),
        Shape::Value => value(context, options, reply).await,
        Shape::Metadata => with_metadata(context, options, reply).await,
        Shape::Float => float(reply),
        Shape::Type => Ok(Value::Int(match bytes(reply).as_slice() {
            b"string" => 1,
            b"set" => 2,
            b"list" => 3,
            b"zset" => 4,
            b"hash" => 5,
            b"stream" => 6,
            b"vectorset" => 7,
            _ => 0,
        })),
        Shape::Values | Shape::Floats => {
            let items = items(reply);
            let mut result = PhpArray::with_capacity(items.len());
            for item in items {
                result.push(if matches!(shape, Shape::Floats) {
                    float(item)?
                } else {
                    value(context, options, item).await?
                })?;
            }
            Ok(Value::from(result))
        }
        Shape::Pairs | Shape::Scores | Shape::RawPairs => {
            pairs(
                context,
                options,
                reply,
                matches!(shape, Shape::Scores),
                matches!(shape, Shape::Pairs),
            )
            .await
        }
        Shape::Fields => {
            let mut result = PhpArray::with_map_capacity(fields.len());
            for (field, item) in fields.iter().zip(items(reply)) {
                result.insert(
                    ArrayKey::from_string(PhpString::from(field.as_slice())),
                    value(context, options, item).await?,
                );
            }
            Ok(Value::from(result))
        }
        Shape::Pop { sorted } => {
            let mut result = PhpArray::new();
            for (index, item) in items(reply).into_iter().enumerate() {
                result.push(match index {
                    1 => value(context, options, item).await?,
                    2 if sorted => raw::convert(item, options)?,
                    _ => raw::convert(item, options)?,
                })?;
            }
            Ok(Value::from(result))
        }
        Shape::MultiPop { sorted } => {
            let mut parts = items(reply).into_iter();
            let mut result = PhpArray::new();
            if let Some(key) = parts.next() {
                result.push(raw::convert(key, options)?)?;
            }
            if let Some(values) = parts.next() {
                let mut entries = PhpArray::new();
                for item in items(values) {
                    if sorted {
                        let mut pair = items(item).into_iter();
                        let member = pair.next().unwrap_or(Reply::Nil);
                        let score = pair.next().unwrap_or(Reply::Nil);
                        entries.insert(key(bytes(member)), float(score)?);
                    } else {
                        entries.push(value(context, options, item).await?)?;
                    }
                }
                result.push(Value::from(entries))?;
            }
            Ok(Value::from(result))
        }
        Shape::Info => info(bytes(reply)),
        Shape::StreamInfo => Box::pin(streams::info(context, options, reply)).await,
        Shape::Entries => Box::pin(streams::entries(context, options, reply)).await,
        Shape::Streams => Box::pin(streams::streams(context, options, reply)).await,
        Shape::AutoClaim { just_id } => {
            Box::pin(streams::claim(context, options, reply, just_id)).await
        }
        Shape::Coordinates => {
            let mut result = PhpArray::new();
            for coordinates in items(reply) {
                if matches!(coordinates, Reply::Nil) {
                    result.push(Value::from(PhpArray::new()))?;
                } else {
                    let mut pair = PhpArray::new();
                    for coordinate in items(coordinates) {
                        pair.push(raw::convert(coordinate, options)?)?;
                    }
                    result.push(Value::from(pair))?;
                }
            }
            Ok(Value::from(result))
        }
    }
}

/// `getWithMeta()` and `hGetWithMeta()`: the value and its length.
async fn with_metadata(
    context: &mut dyn Context,
    options: &ReplyOptions,
    reply: Reply,
) -> NativeResult {
    let length = match &reply {
        Reply::BulkString(bytes) => bytes.len() as i64,
        Reply::Nil => -1,
        _ => 0,
    };
    let mut metadata = PhpArray::new();
    metadata.insert(ArrayKey::str("length"), Value::Int(length));
    let mut result = PhpArray::new();
    result.push(value(context, options, reply).await?)?;
    result.push(Value::from(metadata))?;
    Ok(Value::from(result))
}

async fn value(context: &mut dyn Context, options: &ReplyOptions, reply: Reply) -> NativeResult {
    match reply {
        Reply::BulkString(bytes) => deserialize(context, options.serializer, bytes).await,
        other => raw::convert(other, options),
    }
}

pub fn items(reply: Reply) -> Vec<Reply> {
    match reply {
        Reply::Array(items) => items,
        Reply::Map(items) => items.into_iter().flat_map(|(k, v)| [k, v]).collect(),
        _ => Vec::new(),
    }
}

pub fn bytes(reply: Reply) -> Vec<u8> {
    match reply {
        Reply::BulkString(b) | Reply::BigNumber(b) | Reply::VerbatimString(b) => b,
        Reply::SimpleString(s) => s.into_bytes(),
        Reply::Okay => b"OK".to_vec(),
        Reply::Int(i) => i.to_string().into_bytes(),
        Reply::Double(f) => f.to_string().into_bytes(),
        _ => Vec::new(),
    }
}

pub fn float_value(reply: Reply) -> Value {
    match reply {
        Reply::Nil => Value::Bool(false),
        Reply::Double(f) => Value::Float(f),
        Reply::Int(i) => Value::Float(i as f64),
        other => Value::Float(
            String::from_utf8_lossy(&bytes(other))
                .parse()
                .unwrap_or(0.0),
        ),
    }
}

fn float(reply: Reply) -> NativeResult {
    Ok(float_value(reply))
}

pub fn bulk_string(bytes: Vec<u8>) -> Value {
    if bytes.len() <= 1 {
        Value::from(bytes)
    } else {
        Value::from(PhpString::from_compact_vec(bytes))
    }
}

pub fn key_from_bytes(bytes: Vec<u8>) -> ArrayKey {
    key(bytes)
}

fn key(bytes: Vec<u8>) -> ArrayKey {
    if bytes.len() <= 1 {
        ArrayKey::interned(&bytes)
    } else {
        ArrayKey::from_string(PhpString::from_compact_vec(bytes))
    }
}

async fn pairs(
    c: &mut dyn Context,
    o: &ReplyOptions,
    reply: Reply,
    scores: bool,
    unpack: bool,
) -> NativeResult {
    let (pairs, values, capacity) = match reply {
        Reply::Map(pairs) => {
            let capacity = pairs.len();
            (pairs, Vec::new(), capacity)
        }
        other => {
            let values = items(other);
            let capacity = if matches!(values.first(), Some(Reply::Array(_))) {
                values.len()
            } else {
                values.len().div_ceil(2)
            };
            (Vec::new(), values, capacity)
        }
    };
    let mut values = pairs.into_iter().flat_map(|(k, v)| [k, v]).chain(values);
    let mut result = PhpArray::with_map_capacity(capacity);
    while let Some(k) = values.next() {
        // RESP3 score pairs are nested; RESP2 pairs are flat.
        let (k, v) = if let Reply::Array(pair) = k {
            let mut pair = pair.into_iter();
            (
                pair.next().unwrap_or(Reply::Nil),
                pair.next().unwrap_or(Reply::Nil),
            )
        } else {
            (k, values.next().unwrap_or(Reply::Nil))
        };
        let v = if scores {
            float(v)?
        } else if unpack {
            value(c, o, v).await?
        } else {
            raw::convert(v, o)?
        };
        let key = if scores {
            ArrayKey::from_value(&value(c, o, k).await?)?
        } else {
            key(bytes(k))
        };
        result.insert(key, v);
    }
    Ok(Value::from(result))
}

fn info(bytes: Vec<u8>) -> NativeResult {
    let mut result = PhpArray::new();
    for line in String::from_utf8_lossy(&bytes).lines() {
        if line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            let value = value
                .parse::<i64>()
                .map(Value::Int)
                .or_else(|_| value.parse::<f64>().map(Value::Float))
                .unwrap_or_else(|_| Value::from(value));
            result.insert(ArrayKey::str(key), value);
        }
    }
    Ok(Value::from(result))
}
