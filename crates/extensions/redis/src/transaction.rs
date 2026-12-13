//! MULTI sends commands immediately; pipelines defer sending until EXEC.
use crate::commands::Plan;
use crate::connection::{Session, exception, existing_session, number, session};
use crate::options::ReplyOptions;
use crate::reply::Shape;
use crate::resp::{RespValue, WireCmd, can_decode_direct};
use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, Value,
};
use std::rc::Rc;

const MULTI_WIRE: &[u8] = b"*1\r\n$5\r\nMULTI\r\n";
const DISCARD_WIRE: &[u8] = b"*1\r\n$7\r\nDISCARD\r\n";
const EXEC_WIRE: &[u8] = b"*1\r\n$4\r\nEXEC\r\n";

#[derive(Clone, Copy)]
pub struct ReplyMeta {
    pub shape: Shape,
    pub options: ReplyOptions,
}

enum Mode {
    Multi,
    /// Packed RESP2 wire bytes accumulated directly at queue time.
    Pipeline(Vec<u8>),
}

pub struct Batch {
    mode: Mode,
    replies: Vec<ReplyMeta>,
    fields: Vec<(usize, Vec<Vec<u8>>)>,
    databases: Vec<(usize, i64)>,
    /// True while every queued command can be decoded directly from `ReadBuf`
    /// without invoking async PHP callbacks or complex stream builders.
    direct_ok: bool,
}

impl Batch {
    fn new(mode: Mode, mut replies: Vec<ReplyMeta>) -> Self {
        replies.clear();
        Self {
            mode,
            replies,
            fields: Vec::new(),
            databases: Vec::new(),
            direct_ok: true,
        }
    }

    #[inline]
    pub fn is_transaction(&self) -> bool {
        matches!(self.mode, Mode::Multi)
    }

    #[inline]
    fn record(
        &mut self,
        shape: Shape,
        fields: Vec<Vec<u8>>,
        options: ReplyOptions,
        db: Option<i64>,
    ) {
        let index = self.replies.len();
        if !can_decode_direct(shape, &options) || !fields.is_empty() {
            self.direct_ok = false;
        }
        self.replies.push(ReplyMeta { shape, options });
        if !fields.is_empty() {
            self.fields.push((index, fields));
        }
        if let Some(db) = db {
            self.databases.push((index, db));
        }
    }

    /// Appends a pre-built `Plan` directly to the packed pipeline wire buffer.
    pub fn push_pipeline(&mut self, plan: Plan, options: ReplyOptions, db: Option<i64>) {
        let Mode::Pipeline(wire) = &mut self.mode else {
            unreachable!("only a pipeline stores unsent commands");
        };
        plan.command.write_into(wire);
        self.record(plan.shape, plan.fields, options, db);
    }

    /// Encodes a hot command directly into the packed pipeline wire buffer
    /// without creating a `Plan` or `WireCmd`.
    #[inline]
    pub fn push_pipeline_direct(
        &mut self,
        shape: Shape,
        options: ReplyOptions,
        encode: impl FnOnce(&mut Vec<u8>),
    ) {
        let Mode::Pipeline(wire) = &mut self.mode else {
            unreachable!("only a pipeline stores unsent commands");
        };
        encode(wire);
        if !can_decode_direct(shape, &options) {
            self.direct_ok = false;
        }
        self.replies.push(ReplyMeta { shape, options });
    }

    /// Returns the reusable wire and reply buffers back to `Session` so
    /// subsequent batches avoid reallocating.
    fn recycle_into(mut self, session: &Session) {
        self.replies.clear();
        if self.replies.capacity() <= 4096 {
            *session.scratch_replies.borrow_mut() = self.replies;
        }
        if let Mode::Pipeline(mut wire) = self.mode {
            wire.clear();
            if wire.capacity() <= 64 * 1024 {
                *session.scratch_wire.borrow_mut() = wire;
            }
        }
    }
}

/// Synchronous ready entry for `$redis->multi(Redis::PIPELINE)` and
/// `$redis->pipeline()` when the session already has an open lease.
pub fn ready_pipeline(
    name: &'static str,
    _context: &mut dyn Context,
    receiver: &Rc<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let session = existing_session(receiver)?;
    if session.batch.borrow().is_some() {
        return Some(Ok(Value::Bool(false)));
    }
    let mode = if name == "pipeline" {
        2
    } else {
        number(arguments.first(), 1.0) as i64
    };
    if mode != 2 {
        return None;
    }
    if session.lease.borrow().is_none() {
        return None;
    }
    let mut wire = std::mem::take(&mut *session.scratch_wire.borrow_mut());
    wire.clear();
    let replies = std::mem::take(&mut *session.scratch_replies.borrow_mut());
    *session.batch.borrow_mut() = Some(Batch::new(Mode::Pipeline(wire), replies));
    Some(Ok(Value::Object(receiver.clone())))
}

pub fn dispatch<'a>(
    name: &'static str,
    context: &'a mut dyn Context,
    this: Option<Rc<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let object = this.ok_or_else(|| exception("Redis object is missing"))?;
        let session = session(&object);
        control(name, context, &object, &session, &arguments).await
    })
}

async fn control(
    name: &str,
    c: &mut dyn Context,
    object: &Rc<Object>,
    s: &Session,
    arguments: &[Value],
) -> NativeResult {
    match name {
        "multi" | "pipeline" => {
            if s.batch.borrow().is_some() {
                return Ok(Value::Bool(false));
            }
            let mode = if name == "pipeline" {
                2
            } else {
                number(arguments.first(), 1.0) as i64
            };
            if !matches!(mode, 1 | 2) {
                return Err(exception("Unknown mode sent to Redis::multi"));
            }
            s.ensure().await?;
            if mode == 1 {
                s.query_raw_wire(MULTI_WIRE).await?;
            }
            let replies = std::mem::take(&mut *s.scratch_replies.borrow_mut());
            let batch_mode = if mode == 1 {
                Mode::Multi
            } else {
                let mut wire = std::mem::take(&mut *s.scratch_wire.borrow_mut());
                wire.clear();
                Mode::Pipeline(wire)
            };
            *s.batch.borrow_mut() = Some(Batch::new(batch_mode, replies));
            Ok(Value::Object(object.clone()))
        }
        "discard" => {
            let batch = s.batch.borrow_mut().take();
            if let Some(batch) = batch {
                let is_tx = batch.is_transaction();
                batch.recycle_into(s);
                if is_tx {
                    s.query_raw_wire(DISCARD_WIRE).await?;
                }
                Ok(Value::Bool(true))
            } else {
                Ok(Value::Bool(false))
            }
        }
        "exec" => {
            let batch = s.batch.borrow_mut().take();
            let Some(batch) = batch else {
                return Ok(Value::Bool(false));
            };
            let timeout = s.options.borrow().read_timeout;
            let lease = s.connected()?;

            if batch.direct_ok {
                let outcome = match &batch.mode {
                    Mode::Pipeline(wire) => Some(
                        lease
                            .pipeline_direct(wire, &batch.replies, &batch.databases, timeout)
                            .await
                            .map_err(|e| exception(e.to_string()))?,
                    ),
                    Mode::Multi => lease
                        .exec_multi_direct(&batch.replies, &batch.databases, timeout)
                        .await
                        .map_err(|e| exception(e.to_string()))?,
                };
                batch.recycle_into(s);
                let Some(outcome) = outcome else {
                    return Ok(Value::Bool(false));
                };
                if let Some(err) = outcome.last_error {
                    *s.error.borrow_mut() = Some(err);
                }
                if let Some(db) = outcome.last_database {
                    s.database.set(db);
                }
                return Ok(Value::from(outcome.values));
            }

            let replies = match &batch.mode {
                Mode::Multi => {
                    let reply = lease
                        .query_raw_wire(EXEC_WIRE, timeout)
                        .await
                        .map_err(|e| exception(e.to_string()))?;
                    // phpredis keeps the original queue error when EXEC aborts.
                    if matches!(reply, RespValue::Nil | RespValue::ServerError(_)) {
                        batch.recycle_into(s);
                        return Ok(Value::Bool(false));
                    }
                    crate::reply::items(reply)
                }
                Mode::Pipeline(wire) => lease
                    .pipeline_resp(wire, batch.replies.len(), timeout)
                    .await
                    .map_err(|e| exception(e.to_string()))?,
            };
            let mut result = PhpArray::with_capacity(batch.replies.len().min(replies.len()));
            let mut effects = batch.databases.iter().copied().peekable();
            let mut fields = batch.fields.iter().peekable();
            for (index, (meta, reply)) in batch.replies.iter().zip(replies).enumerate() {
                if let RespValue::ServerError(message) = &reply {
                    *s.error.borrow_mut() = Some(message.clone());
                }
                while let Some((_, db)) = effects.next_if(|(queued, _)| *queued == index) {
                    if matches!(reply, RespValue::Okay) {
                        s.database.set(db);
                    }
                }
                let field_slice = fields
                    .next_if(|(queued, _)| *queued == index)
                    .map_or(&[][..], |(_, f)| f.as_slice());
                result.push(
                    crate::reply::convert(c, &meta.options, meta.shape, field_slice, reply).await?,
                )?;
            }
            batch.recycle_into(s);
            Ok(Value::from(result))
        }
        _ => Err(exception(format!(
            "Redis::{name} is not a transaction method"
        ))),
    }
}

pub async fn queue_multi(
    s: &Session,
    plan: Plan,
    options: ReplyOptions,
    db: Option<i64>,
) -> Result<bool, NativeError> {
    let Plan {
        command,
        shape,
        fields,
    } = plan;
    if matches!(s.query(&command).await?, RespValue::ServerError(_)) {
        return Ok(false);
    }
    if let Some(batch) = s.batch.borrow_mut().as_mut() {
        batch.record(shape, fields, options, db);
    }
    Ok(true)
}

/// Zero-alloc `MULTI` queueing for hot commands: encodes directly into the
/// socket's `write_buf`, reads `+QUEUED` or `-ERR`, and records `ReplyMeta`.
pub async fn queue_multi_direct(
    s: &Session,
    encode: impl FnOnce(&mut Vec<u8>),
    shape: Shape,
    options: ReplyOptions,
) -> Result<bool, NativeError> {
    let lease = s.ensure().await?;
    let timeout = s.options.borrow().read_timeout;
    let reply = lease
        .query_direct_encode(encode, Shape::Raw, &ReplyOptions::default(), timeout)
        .await
        .map_err(|error| {
            let message = crate::connection::system_message(&error);
            *s.error.borrow_mut() = Some(message.clone());
            exception(message)
        })?;
    if let crate::resp::DirectReply::ServerError(message) = reply {
        *s.error.borrow_mut() = Some(message.clone());
        if crate::connection::throws(&message) {
            return Err(exception(message));
        }
        return Ok(false);
    }
    if let Some(batch) = s.batch.borrow_mut().as_mut() {
        batch.record(shape, Vec::new(), options, None);
    }
    Ok(true)
}

pub async fn queue_state(name: &str, s: &Session, value: &Value) -> Result<bool, NativeError> {
    let mut command = WireCmd::new(if name == "select" { "SELECT" } else { "AUTH" });
    let effect = if name == "select" {
        let db = number(Some(value), 0.0) as i64;
        command.arg(db);
        Some(db)
    } else {
        match value {
            Value::EmptyArray => {}
            Value::Array(a) => {
                for (_, v) in a.iter() {
                    command.arg(crate::connection::string(v));
                }
            }
            _ => {
                command.arg(crate::connection::string(value));
            }
        }
        None
    };
    let options = s.options.borrow().reply;
    let plan = Plan {
        command,
        shape: Shape::Raw,
        fields: Vec::new(),
    };
    if let Some(batch) = s.batch.borrow_mut().as_mut()
        && !batch.is_transaction()
    {
        batch.push_pipeline(plan, options, effect);
        return Ok(true);
    }
    queue_multi(s, plan, options, effect).await
}
