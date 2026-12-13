//! `$r->setOption(Redis::OPT_PREFIX, "app:")` affects keys, never payload bytes.
use crate::connection::{Session, exception, number};
use phera_extension_api::{Context, NativeResult, Value};
use std::rc::Rc;

#[derive(Clone, Copy, Default)]
pub enum Serializer {
    #[default]
    None,
    Php,
    Json,
}

#[derive(Clone, Default)]
pub struct Options {
    pub prefix: Rc<[u8]>,
    pub reply: ReplyOptions,
    pub read_timeout: f64,
    pub scan: i64,
}

#[derive(Clone, Copy, Default)]
pub struct ReplyOptions {
    pub serializer: Serializer,
    pub null_multibulk: bool,
    pub reply_literal: bool,
}

pub fn set(_: &mut dyn Context, session: &Session, option: i64, value: &Value) -> NativeResult {
    let mut options = session.options.borrow_mut();
    match option {
        1 => {
            options.reply.serializer = match number(Some(value), -1.0) as i64 {
                0 => Serializer::None,
                1 => Serializer::Php,
                4 => Serializer::Json,
                _ => return Err(exception("Invalid serializer")),
            }
        }
        2 => {
            options.prefix = match value {
                Value::InternedStr(s) => s.as_bytes().into(),
                Value::InlineStr(s) => s.as_bytes().into(),
                Value::String(s) => s.as_bytes().into(),
                _ => crate::connection::string(value).into_bytes().into(),
            }
        }
        3 => {
            let timeout = number(Some(value), 0.0);
            if !timeout.is_finite() || timeout < 0.0 {
                return Ok(Value::Bool(false));
            }
            options.read_timeout = timeout;
        }
        4 => match number(Some(value), 0.0) as i64 {
            0 => options.scan &= !1,
            1 => options.scan |= 1,
            2 => options.scan |= 2,
            3 => options.scan &= !2,
            _ => return Ok(Value::Bool(false)),
        },
        7 if number(Some(value), 0.0) == 0.0 => (),
        10 => options.reply.null_multibulk = phera_extension_api::value::to_bool(value),
        8 => options.reply.reply_literal = phera_extension_api::value::to_bool(value),
        _ => return Ok(Value::Bool(false)),
    }
    Ok(Value::Bool(true))
}

pub fn get(session: &Session, option: i64) -> NativeResult {
    let options = session.options.borrow();
    Ok(match option {
        1 => Value::Int(match options.reply.serializer {
            Serializer::None => 0,
            Serializer::Php => 1,
            Serializer::Json => 4,
        }),
        2 if options.prefix.is_empty() => Value::Null,
        2 => Value::from(options.prefix.as_ref()),
        3 => Value::Float(options.read_timeout),
        4 => Value::Int(options.scan),
        7 => Value::Int(0),
        8 => Value::Int(i64::from(options.reply.reply_literal)),
        10 => Value::Int(i64::from(options.reply.null_multibulk)),
        _ => Value::Bool(false),
    })
}

pub async fn serialize(
    context: &mut dyn Context,
    serializer: Serializer,
    value: &Value,
) -> Result<Vec<u8>, phera_extension_api::NativeError> {
    match serializer {
        Serializer::None if matches!(value, Value::EmptyArray | Value::Array(_)) => {
            Ok(b"Array".to_vec())
        }
        Serializer::None => Ok(phera_extension_api::value::to_php_string(
            value,
            context.diagnostics(),
        )?
        .as_bytes()
        .to_vec()),
        Serializer::Php => phera_ext_serialize::encode_value(context, value).await,
        Serializer::Json => {
            let value = context
                .call(&Value::from("json_encode"), vec![value.clone()])
                .await?;
            Ok(match value {
                Value::InternedStr(s) => s.as_bytes().to_vec(),
                Value::InlineStr(s) => s.as_bytes().to_vec(),
                Value::String(s) => s.as_bytes().to_vec(),
                _ => Vec::new(),
            })
        }
    }
}

pub async fn deserialize(
    context: &mut dyn Context,
    serializer: Serializer,
    bytes: Vec<u8>,
) -> NativeResult {
    match serializer {
        Serializer::None => Ok(crate::reply::bulk_string(bytes)),
        Serializer::Php => match phera_ext_serialize::try_unserialize(context, &bytes).await? {
            Some(value) => Ok(value),
            None => Ok(crate::reply::bulk_string(bytes)),
        },
        Serializer::Json => {
            context
                .call(
                    &Value::from("json_decode"),
                    vec![Value::from(bytes), Value::Bool(true)],
                )
                .await
        }
    }
}

pub async fn unserialize_strict(
    context: &mut dyn Context,
    serializer: Serializer,
    bytes: Vec<u8>,
) -> NativeResult {
    match serializer {
        Serializer::None => Ok(crate::reply::bulk_string(bytes)),
        Serializer::Php => match phera_ext_serialize::try_unserialize(context, &bytes).await? {
            Some(value) => Ok(value),
            None => Err(exception(
                "Invalid serialized data, or unserialization error",
            )),
        },
        Serializer::Json => deserialize(context, serializer, bytes).await,
    }
}
