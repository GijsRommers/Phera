//! Every `Redis` object borrows a socket from a process-wide pool:
//!
//! ```php
//! $redis = new Redis();
//! $redis->connect('127.0.0.1', 6379); // borrows a pooled socket
//! $redis->select(3);
//! unset($redis);                      // RESET in the background, then idle
//! ```
//!
//! `connect` and `pconnect` both borrow; a persistent id is part of the pool
//! key, so it keeps its own sockets. How the pool works, and how a command
//! travels to the I/O threads and back, is described in the `phera-io-pool`
//! crate. The limits are environment settings, read once:
//! `PHERA_REDIS_POOL_SIZE` (512), `PHERA_REDIS_POOL_IDLE_SECONDS` (60),
//! `PHERA_REDIS_POOL_LIFETIME_SECONDS` (1800), `PHERA_REDIS_POOL_WAIT_SECONDS`
//! (30) and `PHERA_REDIS_IO_THREADS` (2).

mod socket;

pub use socket::{Endpoint, PubSubSocket, Socket};

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use phera_extension_api::{PhpArray, Value};
use phera_io_pool::{AcquireError, IoRuntime, Options, Pool};
use tokio::runtime::Handle;
use tokio::time::timeout;

use crate::options::ReplyOptions;
use crate::reply::Shape;
use crate::resp::{
    ClientError, ClientResult, DirectReply, RespValue, WireCmd, write_all_and_flush,
};
use crate::transaction::ReplyMeta;

static RUNTIME: IoRuntime = IoRuntime::new("phera-redis-io");

// The session, pool key and pending connection share the same immutable
// host and persistent id, including when a pooled socket satisfies checkout.
static POOL: Pool<Arc<Endpoint>, Socket> = Pool::new(
    &RUNTIME,
    "PHERA_REDIS",
    Options {
        size: 512,
        idle: Duration::from_secs(60),
        lifetime: Duration::from_secs(1800),
        wait: Duration::from_secs(30),
        io_threads: 2,
    },
);

const EXEC_WIRE: &[u8] = b"*1\r\n$4\r\nEXEC\r\n";

/// The I/O runtime, for the subscription sockets that never enter the pool.
pub async fn runtime() -> ClientResult<Handle> {
    POOL.runtime().await.map_err(error)
}

/// A failure that is not the server's, in the form the rest of the crate
/// reports: `RedisException` with this message.
pub fn error(message: impl ToString) -> ClientError {
    ClientError::Io(std::io::Error::other(message.to_string()))
}

/// Decoded batch outcome for direct `PIPELINE` / `MULTI` `EXEC`.
pub struct DirectBatchOutcome {
    pub values: PhpArray,
    pub last_error: Option<String>,
    pub last_database: Option<i64>,
}

/// A borrowed socket. The `Redis` object, and a transaction or pipeline in
/// progress on it, share one lease.
#[derive(Clone)]
pub struct Lease(phera_io_pool::Lease<Socket>);

impl Lease {
    /// Sends one pre-encoded command and decodes its `RespValue`.
    pub async fn query(&self, command: &WireCmd, read_timeout: f64) -> ClientResult<RespValue> {
        self.0
            .run_cancellable(async |socket, runtime| {
                socket.write_buf.clear();
                command.write_into(&mut socket.write_buf);
                socket.send_and_read_resp(runtime, read_timeout).await
            })
            .await
            .map_err(error)?
    }

    /// Sends raw pre-encoded RESP bytes (e.g. static `MULTI`, `DISCARD`, `RESET`)
    /// and decodes one `RespValue`.
    pub async fn query_raw_wire(&self, wire: &[u8], read_timeout: f64) -> ClientResult<RespValue> {
        self.0
            .run_cancellable(async |socket, runtime| {
                socket
                    .exchange(
                        runtime,
                        read_timeout,
                        async |stream, read_buf, _, needs_flush| {
                            write_all_and_flush(stream, wire, needs_flush).await?;
                            read_buf.read_resp_value(stream).await
                        },
                    )
                    .await
            })
            .await
            .map_err(error)?
    }

    /// Encodes a command directly into the socket's reusable write buffer (zero
    /// intermediate command allocation) and decodes the reply directly into a
    /// PHP `Value` from the receive buffer.
    pub async fn query_direct_encode(
        &self,
        encode: impl FnOnce(&mut Vec<u8>),
        shape: Shape,
        options: &ReplyOptions,
        read_timeout: f64,
    ) -> ClientResult<DirectReply> {
        self.0
            .run_cancellable(async |socket, runtime| {
                socket.write_buf.clear();
                encode(&mut socket.write_buf);
                socket
                    .send_and_read_direct(runtime, read_timeout, shape, options)
                    .await
            })
            .await
            .map_err(error)?
    }

    /// Sends a pre-encoded `WireCmd` and decodes the reply directly into a PHP `Value`.
    pub async fn query_direct_cmd(
        &self,
        command: &WireCmd,
        shape: Shape,
        options: &ReplyOptions,
        read_timeout: f64,
    ) -> ClientResult<DirectReply> {
        self.0
            .run_cancellable(async |socket, runtime| {
                socket.write_buf.clear();
                command.write_into(&mut socket.write_buf);
                socket
                    .send_and_read_direct(runtime, read_timeout, shape, options)
                    .await
            })
            .await
            .map_err(error)?
    }

    /// Flushes a packed pipeline buffer in one write and decodes all `N` replies
    /// directly into a pre-sized `PhpArray`.
    pub async fn pipeline_direct(
        &self,
        wire: &[u8],
        replies: &[ReplyMeta],
        databases: &[(usize, i64)],
        read_timeout: f64,
    ) -> ClientResult<DirectBatchOutcome> {
        if replies.is_empty() {
            return Ok(DirectBatchOutcome {
                values: PhpArray::new(),
                last_error: None,
                last_database: None,
            });
        }
        self.0
            .run_cancellable(async |socket, runtime| {
                socket
                    .exchange(
                        runtime,
                        read_timeout,
                        async |stream, read_buf, _, needs_flush| {
                            write_all_and_flush(stream, wire, needs_flush).await?;
                            decode_direct_batch(stream, read_buf, replies, databases).await
                        },
                    )
                    .await
            })
            .await
            .map_err(error)?
    }

    /// Flushes a packed pipeline buffer and decodes all `count` replies as `RespValue`s
    /// (used when at least one queued command requires async PHP deserialization or
    /// complex stream conversion).
    pub async fn pipeline_resp(
        &self,
        wire: &[u8],
        count: usize,
        read_timeout: f64,
    ) -> ClientResult<Vec<RespValue>> {
        if count == 0 {
            return Ok(Vec::new());
        }
        self.0
            .run_cancellable(async |socket, runtime| {
                socket
                    .send_pipeline_resp(runtime, read_timeout, wire, count)
                    .await
            })
            .await
            .map_err(error)?
    }

    /// Sends `EXEC` for a `MULTI` transaction and decodes all queued replies
    /// directly into a pre-sized `PhpArray`, or returns `Ok(None)` when `EXEC`
    /// aborted / returned nil.
    pub async fn exec_multi_direct(
        &self,
        replies: &[ReplyMeta],
        databases: &[(usize, i64)],
        read_timeout: f64,
    ) -> ClientResult<Option<DirectBatchOutcome>> {
        self.0
            .run_cancellable(async |socket, runtime| {
                socket
                    .exchange(
                        runtime,
                        read_timeout,
                        async |stream, read_buf, _, needs_flush| {
                            write_all_and_flush(stream, EXEC_WIRE, needs_flush).await?;
                            let Some(count) = read_buf.read_exec_header(stream).await? else {
                                return Ok(None);
                            };
                            let take = count.min(replies.len());
                            let outcome =
                                decode_direct_batch(stream, read_buf, &replies[..take], databases)
                                    .await?;
                            for _ in take..count {
                                let _ = read_buf.read_resp_value(stream).await?;
                            }
                            Ok(Some(outcome))
                        },
                    )
                    .await
            })
            .await
            .map_err(error)?
    }

    /// Keeps the socket out of the pool once it is returned: after
    /// `rawCommand('SUBSCRIBE', ...)` or `MONITOR` it is no longer a plain
    /// request socket.
    pub async fn retire(&self) -> ClientResult<()> {
        self.0
            .run_cancellable(async |socket, _| socket.reusable = false)
            .await
            .map_err(error)
    }
}

async fn decode_direct_batch(
    stream: &mut socket::ActiveStream<'_>,
    read_buf: &mut crate::resp::ReadBuf,
    replies: &[ReplyMeta],
    databases: &[(usize, i64)],
) -> ClientResult<DirectBatchOutcome> {
    let mut values = PhpArray::with_capacity(replies.len());
    let mut last_error = None;
    let mut last_database = None;
    let mut db_idx = 0usize;

    for (index, meta) in replies.iter().enumerate() {
        let reply = read_buf
            .read_direct(stream, meta.shape, &meta.options)
            .await?;
        let value = match reply {
            DirectReply::Value(v) => v,
            DirectReply::Okay(v) => {
                while db_idx < databases.len() && databases[db_idx].0 == index {
                    last_database = Some(databases[db_idx].1);
                    db_idx += 1;
                }
                v
            }
            DirectReply::ServerError(msg) => {
                last_error = Some(msg);
                Value::Bool(false)
            }
        };
        while db_idx < databases.len() && databases[db_idx].0 <= index {
            db_idx += 1;
        }
        values
            .push(value)
            .map_err(|e| ClientError::Message(e.to_string()))?;
    }

    Ok(DirectBatchOutcome {
        values,
        last_error,
        last_database,
    })
}

/// phpredis's read timeout: at most `seconds` for a reply; 0 waits for ever.
pub(super) async fn within<T>(
    seconds: f64,
    runtime: &Handle,
    reply: impl Future<Output = ClientResult<T>>,
) -> ClientResult<T> {
    if seconds > 0.0 {
        let duration = Duration::try_from_secs_f64(seconds).map_err(error)?;
        let reply = {
            let _entered = runtime.enter();
            timeout(duration, reply)
        };
        reply.await.map_err(error)?
    } else {
        reply.await
    }
}

pub async fn acquire(endpoint: Arc<Endpoint>) -> ClientResult<Lease> {
    acquire_from(&POOL, endpoint).await
}

async fn acquire_from(
    pool: &Pool<Arc<Endpoint>, Socket>,
    endpoint: Arc<Endpoint>,
) -> ClientResult<Lease> {
    let connect = Socket::connect(endpoint.clone());
    pool.acquire(endpoint, connect)
        .await
        .map(Lease)
        .map_err(|failure| match failure {
            AcquireError::Settings(message) | AcquireError::Runtime(message) => error(message),
            AcquireError::Exhausted { limit } => {
                error(format!("Redis pool exhausted (limit {limit})"))
            }
            AcquireError::Connect(failure) => failure,
        })
}

#[cfg(test)]
mod tests;
