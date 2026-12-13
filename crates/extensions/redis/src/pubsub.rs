//! Subscription sockets are dedicated and never returned to a pool.
//! `$r->subscribe(["news"], function ($r, $channel, $message) { $r->unsubscribe(["news"]); });`
use crate::connection::{Session, exception, string};
use crate::pool::PubSubSocket;
use phera_extension_api::{Context, NativeResult, Object, PhpArray, Value};
use redis::{PushKind, Value as Reply};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

pub struct Subscription {
    socket: PubSubSocket,
    channels: HashSet<Vec<u8>>,
}

pub async fn subscribe(
    name: &str,
    c: &mut dyn Context,
    object: &Rc<Object>,
    s: &Session,
    a: &[Value],
) -> NativeResult {
    let endpoint = s
        .endpoint
        .borrow()
        .clone()
        .ok_or_else(|| exception("Redis server went away"))?;
    let mut settings =
        redis::RedisConnectionInfo::default().set_protocol(redis::ProtocolVersion::RESP3);
    let auth = s.auth.borrow().clone();
    match auth {
        Value::InternedStr(password) => {
            settings = settings.set_password(password.to_string_lossy())
        }
        Value::InlineStr(password) => settings = settings.set_password(password.to_string_lossy()),
        Value::String(password) => settings = settings.set_password(password.to_string_lossy()),
        Value::Array(values) => {
            let mut values = values.iter().map(|(_, v)| string(v));
            if let Some(username) = values.next() {
                settings = settings.set_username(username);
            }
            if let Some(password) = values.next() {
                settings = settings.set_password(password);
            }
        }
        _ => (),
    }
    let prefix = s.options.borrow().prefix.clone();
    let channels: Vec<Vec<u8>> = crate::commands::array(a.first())
        .map(|values| {
            values
                .iter()
                .map(|(_, v)| match v {
                    Value::InternedStr(s) => s.as_bytes().to_vec(),
                    Value::InlineStr(s) => s.as_bytes().to_vec(),
                    Value::String(s) => s.as_bytes().to_vec(),
                    _ => string(v).into_bytes(),
                })
                .map(|channel| [prefix.as_ref(), channel.as_slice()].concat())
                .collect()
        })
        .unwrap_or_default();
    if channels.is_empty() {
        return Ok(Value::Bool(false));
    }
    let (sender, mut messages) = tokio::sync::mpsc::unbounded_channel();
    let handle = crate::pool::runtime()
        .await
        .map_err(|e| exception(e.to_string()))?;
    let mut socket = handle
        .spawn(async move {
            endpoint
                .open_pubsub(
                    settings,
                    redis::AsyncConnectionConfig::new().set_push_sender(sender),
                    Some(Duration::from_secs(1)),
                )
                .await
        })
        .await
        .map_err(|e| exception(e.to_string()))?
        .map_err(|e| exception(e.to_string()))?;
    let registered = channels.clone();
    let method = name.to_uppercase();
    socket = handle
        .spawn(async move {
            redis::cmd(&method)
                .arg(channels)
                .query_async::<Reply>(&mut socket.connection)
                .await?;
            Ok::<_, redis::RedisError>(socket)
        })
        .await
        .map_err(|e| exception(e.to_string()))?
        .map_err(|e| exception(e.to_string()))?;
    *s.subscriptions.borrow_mut() = Some(Subscription {
        socket,
        channels: registered.into_iter().collect(),
    });
    let result = async {
        while s
            .subscriptions
            .borrow()
            .as_ref()
            .is_some_and(|sub| !sub.channels.is_empty())
        {
            let Some(message) = messages.recv().await else {
                break;
            };
            if !matches!(
                message.kind,
                PushKind::Message | PushKind::PMessage | PushKind::SMessage
            ) {
                continue;
            }
            let mut arguments = vec![Value::Object(object.clone())];
            for item in message.data {
                arguments.push(Value::from(push_bytes(item)));
            }
            c.call(&a[1], arguments).await?;
        }
        Ok(Value::Bool(true))
    }
    .await;
    s.subscriptions.borrow_mut().take();
    result
}

pub async fn unsubscribe(name: &str, s: &Session, a: &[Value]) -> NativeResult {
    let (mut socket, channels) = {
        let mut state = s.subscriptions.borrow_mut();
        let Some(sub) = state.as_mut() else {
            return Ok(Value::Bool(false));
        };
        let supplied: Vec<Vec<u8>> = crate::commands::array(a.first())
            .map(|values| {
                values
                    .iter()
                    .map(|(_, v)| {
                        let mut channel = s.options.borrow().prefix.to_vec();
                        if let Some(s) = v.as_str_bytes() {
                            channel.extend_from_slice(s);
                        } else {
                            channel.extend_from_slice(string(v).as_bytes());
                        }
                        channel
                    })
                    .collect()
            })
            .unwrap_or_default();
        if supplied.is_empty() {
            return Ok(Value::Bool(false));
        }
        let channels = supplied;
        for channel in &channels {
            sub.channels.remove(channel);
        }
        (sub.socket.clone(), channels)
    };
    let method = name.to_uppercase();
    let sent = channels.clone();
    crate::pool::runtime()
        .await
        .map_err(|e| exception(e.to_string()))?
        .spawn(async move {
            redis::cmd(&method)
                .arg(sent)
                .query_async::<Reply>(&mut socket.connection)
                .await
        })
        .await
        .map_err(|e| exception(e.to_string()))?
        .map_err(|e| exception(e.to_string()))?;
    let mut result = PhpArray::new();
    for channel in channels {
        result.insert(
            phera_extension_api::ArrayKey::from_value(&Value::from(channel))?,
            Value::Bool(true),
        );
    }
    Ok(Value::from(result))
}

fn push_bytes(reply: Reply) -> Vec<u8> {
    match reply {
        Reply::BulkString(b) | Reply::BigNumber(b) => b,
        Reply::SimpleString(s) => s.into_bytes(),
        Reply::Int(i) => i.to_string().into_bytes(),
        Reply::Double(f) => f.to_string().into_bytes(),
        _ => Vec::new(),
    }
}
