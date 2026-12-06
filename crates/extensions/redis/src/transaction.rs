//! MULTI sends commands immediately; pipelines defer sending until EXEC.
use crate::commands::Plan;
use crate::connection::{Session, exception, number, session};
use crate::options::ReplyOptions;
use crate::reply::Shape;
use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, Value,
};
use std::rc::Rc;

struct ReplyMeta {
    shape: Shape,
    options: ReplyOptions,
}

enum Mode {
    Multi,
    Pipeline(redis::Pipeline),
}

pub struct Batch {
    mode: Mode,
    replies: Vec<ReplyMeta>,
    fields: Vec<(usize, Vec<Vec<u8>>)>,
    databases: Vec<(usize, i64)>,
}

impl Batch {
    pub fn is_transaction(&self) -> bool {
        matches!(self.mode, Mode::Multi)
    }

    fn record(
        &mut self,
        shape: Shape,
        fields: Vec<Vec<u8>>,
        options: ReplyOptions,
        db: Option<i64>,
    ) {
        let index = self.replies.len();
        self.replies.push(ReplyMeta { shape, options });
        if !fields.is_empty() {
            self.fields.push((index, fields));
        }
        if let Some(db) = db {
            self.databases.push((index, db));
        }
    }

    /// The caller has already checked the mode before handing over the plan.
    pub fn push_pipeline(&mut self, plan: Plan, options: ReplyOptions, db: Option<i64>) {
        let Mode::Pipeline(pipeline) = &mut self.mode else {
            unreachable!("only a pipeline stores unsent commands");
        };
        // redis-rs packs this pipeline into one frame when the driver takes it.
        pipeline.add_command(plan.command);
        self.record(plan.shape, plan.fields, options, db);
    }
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
                s.query(redis::cmd("MULTI")).await?;
            }
            *s.batch.borrow_mut() = Some(Batch {
                mode: if mode == 1 {
                    Mode::Multi
                } else {
                    Mode::Pipeline(redis::pipe())
                },
                replies: Vec::new(),
                fields: Vec::new(),
                databases: Vec::new(),
            });
            Ok(Value::Object(object.clone()))
        }
        "discard" => {
            let batch = s.batch.borrow_mut().take();
            if let Some(batch) = batch {
                if batch.is_transaction() {
                    s.query(redis::cmd("DISCARD")).await?;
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
            let replies = match batch.mode {
                Mode::Multi => {
                    let reply = s
                        .connected()?
                        .query(redis::cmd("EXEC"), timeout)
                        .await
                        .map_err(|e| exception(e.to_string()))?;
                    // phpredis keeps the original queue error when EXEC aborts.
                    if matches!(reply, redis::Value::Nil | redis::Value::ServerError(_)) {
                        return Ok(Value::Bool(false));
                    }
                    crate::reply::items(reply)
                }
                Mode::Pipeline(pipeline) => s
                    .connected()?
                    .pipeline(&pipeline, timeout)
                    .await
                    .map_err(|e| exception(e.to_string()))?,
            };
            let mut result = PhpArray::with_capacity(batch.replies.len().min(replies.len()));
            let mut effects = batch.databases.into_iter().peekable();
            let mut fields = batch.fields.into_iter().peekable();
            for (index, (meta, reply)) in batch.replies.into_iter().zip(replies).enumerate() {
                if let redis::Value::ServerError(error) = &reply {
                    *s.error.borrow_mut() = Some(format!(
                        "{} {}",
                        error.code(),
                        error.details().unwrap_or_default()
                    ));
                }
                while let Some((_, db)) = effects.next_if(|(queued, _)| *queued == index) {
                    if matches!(reply, redis::Value::Okay) {
                        s.database.set(db);
                    }
                }
                let fields = fields.next_if(|(queued, _)| *queued == index);
                let fields = fields
                    .as_ref()
                    .map_or(&[][..], |(_, fields)| fields.as_slice());
                result.push(
                    crate::reply::convert(c, &meta.options, meta.shape, fields, reply).await?,
                )?;
            }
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
    if matches!(s.query(command).await?, redis::Value::ServerError(_)) {
        return Ok(false);
    }
    if let Some(batch) = s.batch.borrow_mut().as_mut() {
        batch.record(shape, fields, options, db);
    }
    Ok(true)
}

pub async fn queue_state(name: &str, s: &Session, value: &Value) -> Result<bool, NativeError> {
    let mut command = redis::cmd(if name == "select" { "SELECT" } else { "AUTH" });
    let effect = if name == "select" {
        let db = number(Some(value), 0.0) as i64;
        command.arg(db);
        Some(db)
    } else {
        match value {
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
