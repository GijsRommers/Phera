//! All network methods are async native calls; local object state and
//! pipeline queueing stay synchronous on the worker thread.
use crate::commands::{Command, Plan};
use crate::connection::{Session, exception, existing_session, number, session};
use crate::options::ReplyOptions;
use crate::resp::{RespValue, WireCmd, can_decode_direct};
use phera_extension_api::value::Shared;
use phera_extension_api::{Context, LocalFuture, NativeResult, Object, Value};
use std::rc::Rc;

const DISCARD_WIRE: &[u8] = b"*1\r\n$7\r\nDISCARD\r\n";
const RESET_WIRE: &[u8] = b"*1\r\n$5\r\nRESET\r\n";

/// Synchronous ready entry for hot commands (`GET`, `SET`, `INCR`, `DECR`,
/// `MGET`, `HGETALL`) when the session is in `PIPELINE` mode: appends RESP2
/// wire bytes straight into the pipeline buffer without allocating a `Vec<Value>`
/// or boxing a future. Returns `None` outside pipeline mode to run the async path.
#[inline]
pub fn ready_pipeline_command(
    command: Command,
    _context: &mut dyn Context,
    receiver: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let session = existing_session(receiver)?;
    let mut batch = session.batch.borrow_mut();
    let active = batch.as_mut()?;
    if active.is_transaction() {
        return None;
    }
    let options = session.options.borrow();
    let shape = command.can_encode_direct(arguments, &options)?;
    let reply_options = options.reply;
    let prefix = &options.prefix;
    active.push_pipeline_direct(shape, reply_options, |wire| {
        command.encode_direct_into(arguments, prefix, wire);
    });
    Some(Ok(Value::Object(receiver.clone())))
}

pub fn dispatch_control<'a>(
    name: &'static str,
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let object = this.ok_or_else(|| exception("Redis object is missing"))?;
        let session = session(&object);
        let a = &arguments;
        match name {
            "connect" | "open" | "pconnect" | "popen" => {
                return crate::connection::connect(name, &session, a).await;
            }
            "__destruct" => {
                let transaction = session
                    .batch
                    .borrow()
                    .as_ref()
                    .is_some_and(|b| b.is_transaction());
                if transaction {
                    // phpredis discards MULTI but keeps its local mode until exec/discard.
                    session.query_raw_wire(DISCARD_WIRE).await?;
                }
                return Ok(Value::Null);
            }
            "gethost" | "getport" | "getpersistentid" | "gettimeout" => {
                session.ensure().await?;
                let endpoint = session.endpoint.borrow();
                return Ok(match (name, endpoint.as_ref()) {
                    ("gethost", Some(e)) => Value::from(e.host.clone()),
                    ("getport", Some(e)) => Value::Int(i64::from(e.port)),
                    ("gettimeout", Some(e)) => Value::Float(e.timeout_micros as f64 / 1_000_000.0),
                    ("getpersistentid", Some(e)) => e
                        .persistent_id
                        .as_ref()
                        .map_or(Value::Null, |id| Value::from(id.clone())),
                    _ => Value::Bool(false),
                });
            }
            "servername" | "serverversion" => {
                let mut command = WireCmd::new("INFO");
                command.arg("server");
                let data = crate::reply::bytes(session.query(&command).await?);
                let text = String::from_utf8_lossy(&data);
                return Ok(if name == "servername" {
                    Value::from("redis")
                } else {
                    text.lines()
                        .find_map(|line| line.strip_prefix("redis_version:"))
                        .map_or(Value::Bool(false), Value::from)
                });
            }
            "getdbnum" => {
                session.ensure().await?;
                return Ok(Value::Int(session.database.get()));
            }
            "_serialize" | "_pack" => {
                let serializer = session.options.borrow().reply.serializer;
                return Ok(Value::from(
                    crate::options::serialize(context, serializer, &a[0]).await?,
                ));
            }
            "_unserialize" => {
                let serializer = session.options.borrow().reply.serializer;
                if let Some(value) = a[0].as_str_bytes() {
                    return crate::options::unserialize_strict(context, serializer, value.to_vec())
                        .await;
                }
            }
            "_unpack" => {
                let serializer = session.options.borrow().reply.serializer;
                if let Some(value) = a[0].as_str_bytes() {
                    return crate::options::deserialize(context, serializer, value.to_vec()).await;
                }
            }
            "auth" | "select" => {
                let value = if name == "auth" {
                    let Some(value) = crate::auth::credentials(context, &a[0], "auth")? else {
                        return Ok(Value::Bool(false));
                    };
                    value
                } else {
                    a[0].clone()
                };
                if session.batch.borrow().is_some() {
                    if !crate::transaction::queue_state(name, &session, &value).await? {
                        return Ok(Value::Bool(false));
                    }
                    if name == "auth" {
                        *session.auth.borrow_mut() = value;
                    }
                    return Ok(Value::Object(object));
                }
                return if name == "auth" {
                    crate::connection::auth(&session, &value).await
                } else {
                    crate::connection::select(&session, &value).await
                };
            }
            "reset" => {
                // RESET goes out at once, also during MULTI, which it ends,
                // and leaves the connection in database 0. phpredis raises
                // a fatal error for it in pipeline mode; there it is queued.
                let pipelining = session
                    .batch
                    .borrow()
                    .as_ref()
                    .is_some_and(|batch| !batch.is_transaction());
                if !pipelining {
                    let reply = session.query_raw_wire(RESET_WIRE).await?;
                    session.batch.borrow_mut().take();
                    session.database.set(0);
                    return Ok(Value::Bool(!matches!(reply, RespValue::ServerError(_))));
                }
                let options = session.options.borrow().reply;
                let plan = Plan {
                    command: WireCmd::new("RESET"),
                    shape: crate::reply::Shape::Raw,
                    fields: Vec::new(),
                };
                return finish_plan(context, object, session, plan, options, false).await;
            }
            "scan" | "hscan" | "sscan" | "zscan" => {
                return crate::scan::scan(name, context, &session, a).await;
            }
            "subscribe" | "psubscribe" | "ssubscribe" => {
                return crate::pubsub::subscribe(name, context, &object, &session, a).await;
            }
            "unsubscribe" | "punsubscribe" | "sunsubscribe" => {
                return crate::pubsub::unsubscribe(name, &session, a).await;
            }
            _ => (),
        }
        Err(exception(format!("Redis::{name} is not implemented yet")))
    })
}

pub fn dispatch_command<'a>(
    command: Command,
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    let Some(object) = this else {
        return Box::pin(std::future::ready(Err(exception(
            "Redis object is missing",
        ))));
    };
    let session = session(&object);
    let options = {
        let options = session.options.borrow();
        // Zero-alloc fast path for GET, SET, INCR/DECR, HGETALL, MGET.
        if let Some(shape) = command.can_encode_direct(&arguments, &options) {
            let reply_options = options.reply;
            let mut batch = session.batch.borrow_mut();
            if let Some(active) = batch.as_mut()
                && !active.is_transaction()
            {
                let prefix = &options.prefix;
                active.push_pipeline_direct(shape, reply_options, |wire| {
                    command.encode_direct_into(&arguments, prefix, wire);
                });
                return Box::pin(std::future::ready(Ok(Value::Object(object))));
            }
            let in_multi = batch.is_some();
            drop(batch);
            if in_multi {
                let prefix = options.prefix.clone();
                drop(options);
                return Box::pin(async move {
                    let queued = crate::transaction::queue_multi_direct(
                        &session,
                        |wire| command.encode_direct_into(&arguments, &prefix, wire),
                        shape,
                        reply_options,
                    )
                    .await?;
                    Ok(if queued {
                        Value::Object(object)
                    } else {
                        Value::Bool(false)
                    })
                });
            }
            if can_decode_direct(shape, &reply_options) {
                let prefix = options.prefix.clone();
                drop(options);
                return Box::pin(async move {
                    session
                        .query_direct_encode(
                            |wire| command.encode_direct_into(&arguments, &prefix, wire),
                            shape,
                            &reply_options,
                        )
                        .await
                });
            }
        }
        if let Some(plan) = command.build_ready(&arguments, &options) {
            let reply_options = options.reply;
            drop(options);
            return finish_plan(context, object, session, plan, reply_options, false);
        }
        options.clone()
    };
    Box::pin(async move {
        if command.name == "sintercard"
            && arguments.get(1).is_some_and(|v| number(Some(v), 0.0) < 0.0)
        {
            context.warning("Redis::sintercard(): LIMIT cannot be negative".into());
            return Ok(Value::Bool(false));
        }
        if command.name == "rawcommand"
            && arguments
                .first()
                .and_then(Value::as_str_bytes)
                .is_some_and(|verb| {
                    [
                        b"SUBSCRIBE".as_slice(),
                        b"PSUBSCRIBE",
                        b"SSUBSCRIBE",
                        b"MONITOR",
                    ]
                    .iter()
                    .any(|special| verb.eq_ignore_ascii_case(special))
                })
        {
            session
                .connected()?
                .retire()
                .await
                .map_err(|e| exception(e.to_string()))?;
        }
        let plan = Box::pin(command.build(context, &arguments, &options)).await?;
        finish_plan(
            context,
            object,
            session,
            plan,
            options.reply,
            command.name == "lpos",
        )
        .await
    })
}

fn finish_plan<'a>(
    context: &'a mut dyn Context,
    object: Shared<Object>,
    session: Rc<Session>,
    plan: Plan,
    options: ReplyOptions,
    preserve_last_error: bool,
) -> LocalFuture<'a, NativeResult> {
    let mut batch = session.batch.borrow_mut();
    if let Some(active) = batch.as_mut()
        && !active.is_transaction()
    {
        active.push_pipeline(plan, options, None);
        return Box::pin(std::future::ready(Ok(Value::Object(object))));
    }
    let in_multi = batch.is_some();
    drop(batch);
    send_plan(
        context,
        object,
        session,
        plan,
        options,
        in_multi,
        preserve_last_error,
    )
}

// Keep the socket and reply futures off the stack when just queuing a command.
#[inline(never)]
fn send_plan<'a>(
    context: &'a mut dyn Context,
    object: Shared<Object>,
    session: Rc<Session>,
    plan: Plan,
    options: ReplyOptions,
    in_multi: bool,
    preserve_last_error: bool,
) -> LocalFuture<'a, NativeResult> {
    if in_multi {
        return Box::pin(async move {
            Ok(
                if crate::transaction::queue_multi(&session, plan, options, None).await? {
                    Value::Object(object)
                } else {
                    Value::Bool(false)
                },
            )
        });
    }
    if !preserve_last_error && plan.fields.is_empty() && can_decode_direct(plan.shape, &options) {
        return Box::pin(async move {
            session
                .query_direct_cmd(&plan.command, plan.shape, &options)
                .await
        });
    }
    Box::pin(async move {
        let previous_error = preserve_last_error.then(|| session.error.borrow().clone());
        let reply = session.query(&plan.command).await?;
        if let Some(previous_error) = previous_error {
            *session.error.borrow_mut() = previous_error;
        }
        crate::reply::convert(context, &options, plan.shape, &plan.fields, reply).await
    })
}

pub fn dispatch_local(
    name: &'static str,
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    a: &[Value],
) -> NativeResult {
    let object = this.ok_or_else(|| exception("Redis object is missing"))?;
    let session = session(object);
    match name {
        "__construct" => crate::constructor::construct(context, &session, a),
        "close" => {
            let connected = session.lease.borrow().is_some();
            session.lease.borrow_mut().take();
            session.batch.borrow_mut().take();
            Ok(Value::Bool(connected))
        }
        "isconnected" => Ok(Value::Bool(session.lease.borrow().is_some())),
        "getauth" => Ok(session.auth.borrow().clone()),
        "getreadtimeout" => Ok(Value::Float(session.options.borrow().read_timeout)),
        "getlasterror" => Ok(session
            .error
            .borrow()
            .as_ref()
            .map_or(Value::Null, |error| Value::from(error.clone()))),
        "clearlasterror" => {
            session.error.borrow_mut().take();
            Ok(Value::Bool(true))
        }
        "setoption" => crate::options::set(context, &session, number(a.first(), 0.0) as i64, &a[1]),
        "getoption" => crate::options::get(&session, number(a.first(), 0.0) as i64),
        "getmode" => {
            Ok(Value::Int(session.batch.borrow().as_ref().map_or(
                0,
                |batch| if batch.is_transaction() { 1 } else { 2 },
            )))
        }
        "_prefix" => {
            let mut bytes = session.options.borrow().prefix.to_vec();
            if let Some(value) = a[0].as_str_bytes() {
                bytes.extend_from_slice(value);
            }
            Ok(Value::from(bytes))
        }
        "_compress" | "_uncompress" => Ok(a[0].clone()),
        _ => unreachable!("registered Redis local method"),
    }
}
