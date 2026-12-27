//! Direct buffered async TCP / Unix / TLS Redis socket (100% safe Rust).
//!
//! Standard command sockets talk RESP2/RESP3 directly over a buffered stream
//! without any background MPSC driver task. Plain TCP and Unix streams migrate
//! lazily to the calling Tokio runtime so steady-state commands stay on the VM
//! thread's own reactor with zero cross-thread wakeups.

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use futures_util::future::select_ok;
use rustls::pki_types::ServerName;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf as TokioReadBuf};
use tokio::net::{TcpStream, lookup_host};
use tokio::runtime::{Handle, Id as RuntimeId};
use tokio::task::AbortHandle;
use tokio_rustls::TlsConnector;

use crate::options::ReplyOptions;
use crate::reply::Shape;
use crate::resp::{
    ClientError, ClientResult, DirectReply, ReadBuf, RespValue, WRITE_BUF_CAPACITY,
    write_all_and_flush,
};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
    pub timeout_micros: u64,
    pub persistent_id: Option<String>,
}

impl Endpoint {
    /// Opens a direct buffered command socket (TCP, Unix domain socket, or TLS).
    pub async fn open_direct(&self, timeout: Option<Duration>) -> ClientResult<Socket> {
        let open = self.connect_transport();
        let transport = match timeout {
            Some(duration) => tokio::time::timeout(duration, open)
                .await
                .map_err(|_| std::io::Error::from(std::io::ErrorKind::TimedOut))??,
            None => open.await?,
        };
        Ok(Socket::new(transport))
    }

    async fn connect_transport(&self) -> ClientResult<Transport> {
        if let Some(host) = self.host.strip_prefix("tls://") {
            let stream = open_tls_stream(host, self.port).await?;
            return Ok(Transport::Tls(Box::new(stream)));
        }
        #[cfg(unix)]
        if self.host.starts_with('/')
            || self.host.starts_with("unix://")
            || self.host.starts_with("file://")
        {
            let path = self
                .host
                .trim_start_matches("unix://")
                .trim_start_matches("file://");
            let stream = tokio::net::UnixStream::connect(path).await?;
            let std_stream = stream.into_std()?;
            return Ok(Transport::Unix(UnixSlot::Detached(std_stream)));
        }
        let host = self.host.trim_start_matches("tcp://");
        let stream = TcpStream::connect((host, self.port)).await?;
        stream.set_nodelay(true)?;
        let std_stream = stream.into_std()?;
        Ok(Transport::Tcp(TcpSlot::Detached(std_stream)))
    }

    /// Opens a dedicated RESP3 `redis-rs` connection for `pubsub.rs` callbacks.
    pub async fn open_pubsub(
        &self,
        settings: redis::RedisConnectionInfo,
        config: redis::AsyncConnectionConfig,
        timeout: Option<Duration>,
    ) -> redis::RedisResult<PubSubSocket> {
        use redis::io::tcp::TcpSettings;
        use redis::{Client, ConnectionAddr, IntoConnectionInfo};

        if let Some(host) = self.host.strip_prefix("tls://") {
            let open = open_tls_pubsub(host, self.port, &settings, config);
            return match timeout {
                Some(duration) => tokio::time::timeout(duration, open)
                    .await
                    .map_err(|_| std::io::Error::from(std::io::ErrorKind::TimedOut))?,
                None => open.await,
            };
        }
        let addr = if self.host.starts_with('/')
            || self.host.starts_with("unix://")
            || self.host.starts_with("file://")
        {
            ConnectionAddr::Unix(
                self.host
                    .trim_start_matches("unix://")
                    .trim_start_matches("file://")
                    .into(),
            )
        } else {
            ConnectionAddr::Tcp(self.host.trim_start_matches("tcp://").to_owned(), self.port)
        };
        let info = ("127.0.0.1", 6379).into_connection_info()?;
        let client = Client::open(
            info.set_addr(addr)
                .set_redis_settings(settings)
                .set_tcp_settings(TcpSettings::default().set_nodelay(true)),
        )?;
        let connection = client
            .get_multiplexed_async_connection_with_config(&config.set_connection_timeout(timeout))
            .await?;
        Ok(PubSubSocket {
            connection,
            _driver: None,
        })
    }
}

async fn open_tls_stream(
    host: &str,
    port: u16,
) -> ClientResult<tokio_rustls::client::TlsStream<TcpStream>> {
    let mut addresses = lookup_host((host, port)).await?.peekable();
    if addresses.peek().is_none() {
        return Err(ClientError::message("No address found for host"));
    }
    let tls =
        phera_io_pool::tls::webpki_client().map_err(|e| ClientError::message(e.to_string()))?;
    let name =
        ServerName::try_from(host.to_owned()).map_err(|e| ClientError::message(e.to_string()))?;
    let connector = TlsConnector::from(tls);
    // Try every resolved address and keep the first completed TLS handshake.
    let (stream, _) = select_ok(addresses.map(|address| {
        let connector = connector.clone();
        let name = name.clone();
        Box::pin(async move {
            let stream = TcpStream::connect(address).await?;
            stream.set_nodelay(true)?;
            connector.connect(name, stream).await
        })
    }))
    .await?;
    Ok(stream)
}

async fn open_tls_pubsub(
    host: &str,
    port: u16,
    settings: &redis::RedisConnectionInfo,
    config: redis::AsyncConnectionConfig,
) -> redis::RedisResult<PubSubSocket> {
    let stream = open_tls_stream(host, port)
        .await
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    let (connection, driver) =
        redis::aio::MultiplexedConnection::new_with_config(settings, stream, config).await?;
    Ok(PubSubSocket {
        connection,
        _driver: Some(Arc::new(Driver(tokio::spawn(driver).abort_handle()))),
    })
}

struct Driver(AbortHandle);

impl Drop for Driver {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Dedicated RESP3 pubsub socket kept separate from the pooled command path.
#[derive(Clone)]
pub struct PubSubSocket {
    pub connection: redis::aio::MultiplexedConnection,
    _driver: Option<Arc<Driver>>,
}

enum TcpSlot {
    Detached(std::net::TcpStream),
    Attached {
        stream: TcpStream,
        runtime_id: RuntimeId,
    },
    Closed,
}

impl TcpSlot {
    #[inline]
    fn ensure_attached(&mut self, fallback: &Handle) -> std::io::Result<&mut TcpStream> {
        let current = Handle::try_current();
        let target_id = current.as_ref().map_or_else(|_| fallback.id(), Handle::id);
        if let Self::Attached { runtime_id, .. } = self
            && *runtime_id == target_id
        {
            let Self::Attached { stream, .. } = self else {
                unreachable!()
            };
            return Ok(stream);
        }
        self.reattach(current.as_ref().unwrap_or(fallback), target_id)
    }

    #[cold]
    fn reattach(
        &mut self,
        handle: &Handle,
        target_id: RuntimeId,
    ) -> std::io::Result<&mut TcpStream> {
        let std_stream = match std::mem::replace(self, Self::Closed) {
            Self::Detached(s) => s,
            Self::Attached { stream, .. } => stream.into_std()?,
            Self::Closed => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::BrokenPipe,
                    "Redis socket is closed",
                ));
            }
        };
        std_stream.set_nonblocking(true)?;
        let _entered = handle.enter();
        let stream = TcpStream::from_std(std_stream)?;
        *self = Self::Attached {
            stream,
            runtime_id: target_id,
        };
        let Self::Attached { stream, .. } = self else {
            unreachable!()
        };
        Ok(stream)
    }

    fn detach(&mut self) {
        if let Self::Attached { stream, .. } = std::mem::replace(self, Self::Closed)
            && let Ok(std_stream) = stream.into_std()
        {
            *self = Self::Detached(std_stream);
        }
    }
}

#[cfg(unix)]
enum UnixSlot {
    Detached(std::os::unix::net::UnixStream),
    Attached {
        stream: tokio::net::UnixStream,
        runtime_id: RuntimeId,
    },
    Closed,
}

#[cfg(unix)]
impl UnixSlot {
    #[inline]
    fn ensure_attached(
        &mut self,
        fallback: &Handle,
    ) -> std::io::Result<&mut tokio::net::UnixStream> {
        let current = Handle::try_current();
        let target_id = current.as_ref().map_or_else(|_| fallback.id(), Handle::id);
        if let Self::Attached { runtime_id, .. } = self
            && *runtime_id == target_id
        {
            let Self::Attached { stream, .. } = self else {
                unreachable!()
            };
            return Ok(stream);
        }
        self.reattach(current.as_ref().unwrap_or(fallback), target_id)
    }

    #[cold]
    fn reattach(
        &mut self,
        handle: &Handle,
        target_id: RuntimeId,
    ) -> std::io::Result<&mut tokio::net::UnixStream> {
        let std_stream = match std::mem::replace(self, Self::Closed) {
            Self::Detached(s) => s,
            Self::Attached { stream, .. } => stream.into_std()?,
            Self::Closed => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::BrokenPipe,
                    "Redis socket is closed",
                ));
            }
        };
        std_stream.set_nonblocking(true)?;
        let _entered = handle.enter();
        let stream = tokio::net::UnixStream::from_std(std_stream)?;
        *self = Self::Attached {
            stream,
            runtime_id: target_id,
        };
        let Self::Attached { stream, .. } = self else {
            unreachable!()
        };
        Ok(stream)
    }

    fn detach(&mut self) {
        if let Self::Attached { stream, .. } = std::mem::replace(self, Self::Closed)
            && let Ok(std_stream) = stream.into_std()
        {
            *self = Self::Detached(std_stream);
        }
    }
}

enum Transport {
    Tcp(TcpSlot),
    #[cfg(unix)]
    Unix(UnixSlot),
    Tls(Box<tokio_rustls::client::TlsStream<TcpStream>>),
    Closed,
}

impl Transport {
    #[inline]
    fn active(&mut self, fallback: &Handle) -> ClientResult<(ActiveStream<'_>, bool)> {
        match self {
            Self::Tcp(slot) => Ok((ActiveStream::Tcp(slot.ensure_attached(fallback)?), false)),
            #[cfg(unix)]
            Self::Unix(slot) => Ok((ActiveStream::Unix(slot.ensure_attached(fallback)?), false)),
            Self::Tls(stream) => Ok((ActiveStream::Tls(stream.as_mut()), true)),
            Self::Closed => Err(ClientError::Io(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "Redis server went away",
            ))),
        }
    }

    fn detach(&mut self) {
        match self {
            Self::Tcp(slot) => slot.detach(),
            #[cfg(unix)]
            Self::Unix(slot) => slot.detach(),
            Self::Tls(_) | Self::Closed => (),
        }
    }
}

/// Borrowed concrete async stream — avoids trait objects and heap boxes.
pub enum ActiveStream<'a> {
    Tcp(&'a mut TcpStream),
    #[cfg(unix)]
    Unix(&'a mut tokio::net::UnixStream),
    Tls(&'a mut tokio_rustls::client::TlsStream<TcpStream>),
}

impl AsyncRead for ActiveStream<'_> {
    #[inline]
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut TokioReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Tcp(s) => Pin::new(&mut **s).poll_read(cx, buf),
            #[cfg(unix)]
            Self::Unix(s) => Pin::new(&mut **s).poll_read(cx, buf),
            Self::Tls(s) => Pin::new(&mut **s).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for ActiveStream<'_> {
    #[inline]
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        match self.get_mut() {
            Self::Tcp(s) => Pin::new(&mut **s).poll_write(cx, buf),
            #[cfg(unix)]
            Self::Unix(s) => Pin::new(&mut **s).poll_write(cx, buf),
            Self::Tls(s) => Pin::new(&mut **s).poll_write(cx, buf),
        }
    }

    #[inline]
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Tcp(s) => Pin::new(&mut **s).poll_flush(cx),
            #[cfg(unix)]
            Self::Unix(s) => Pin::new(&mut **s).poll_flush(cx),
            Self::Tls(s) => Pin::new(&mut **s).poll_flush(cx),
        }
    }

    #[inline]
    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Tcp(s) => Pin::new(&mut **s).poll_shutdown(cx),
            #[cfg(unix)]
            Self::Unix(s) => Pin::new(&mut **s).poll_shutdown(cx),
            Self::Tls(s) => Pin::new(&mut **s).poll_shutdown(cx),
        }
    }
}

pub struct Socket {
    transport: Transport,
    pub write_buf: Vec<u8>,
    pub read_buf: ReadBuf,
    /// Cleared after an I/O error, cancellation, or `Lease::retire`; the pool
    /// then closes the socket instead of lending it again.
    pub reusable: bool,
    /// Set while a wire exchange is in progress so a dropped/cancelled future
    /// taints the stream permanently.
    in_flight: bool,
}

/// A failed handshake is tried this many more times, after a short pause.
const HANDSHAKE_RETRIES: u32 = 2;
const HANDSHAKE_PAUSE: Duration = Duration::from_millis(2);
const MAX_WRITE_BUF_RETAIN: usize = 64 * 1024;
const PING_WIRE: &[u8] = b"*1\r\n$4\r\nPING\r\n";
const RESET_WIRE: &[u8] = b"*1\r\n$5\r\nRESET\r\n";

impl Socket {
    fn new(transport: Transport) -> Self {
        Self {
            transport,
            write_buf: Vec::with_capacity(WRITE_BUF_CAPACITY),
            read_buf: ReadBuf::new(),
            reusable: true,
            in_flight: false,
        }
    }

    pub async fn connect(endpoint: Arc<Endpoint>) -> ClientResult<Self> {
        let timeout =
            (endpoint.timeout_micros > 0).then(|| Duration::from_micros(endpoint.timeout_micros));
        let mut retries = 0;
        loop {
            match endpoint.open_direct(timeout).await {
                Ok(socket) => return Ok(socket),
                // Only the handshake is retried: no PHP command was sent yet.
                Err(error) if error.is_io_error() && retries < HANDSHAKE_RETRIES => {
                    retries += 1;
                    tokio::time::sleep(HANDSHAKE_PAUSE).await;
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// Runs a cancellation-safe wire exchange on the socket. If the returned
    /// future is dropped mid-flight, or encounters any transport/protocol/timeout
    /// error, `reusable` stays `false` and the transport is closed so a
    /// desynchronized stream is never reused.
    pub async fn exchange<T>(
        &mut self,
        runtime: &Handle,
        read_timeout: f64,
        op: impl AsyncFnOnce(&mut ActiveStream<'_>, &mut ReadBuf, &[u8], bool) -> ClientResult<T>,
    ) -> ClientResult<T> {
        if self.in_flight {
            self.taint();
            return Err(ClientError::Io(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "Redis server went away",
            )));
        }
        let reusable = std::mem::replace(&mut self.reusable, false);
        self.in_flight = true;

        let result = async {
            let (mut stream, needs_flush) = self.transport.active(runtime)?;
            super::within(
                read_timeout,
                runtime,
                op(
                    &mut stream,
                    &mut self.read_buf,
                    &self.write_buf,
                    needs_flush,
                ),
            )
            .await
        }
        .await;

        self.in_flight = false;
        match result {
            Ok(value) => {
                self.reusable = reusable;
                Ok(value)
            }
            Err(error) => {
                self.taint();
                Err(error)
            }
        }
    }

    /// Sends the bytes currently in `self.write_buf` and decodes one `RespValue`.
    pub async fn send_and_read_resp(
        &mut self,
        runtime: &Handle,
        read_timeout: f64,
    ) -> ClientResult<RespValue> {
        self.exchange(
            runtime,
            read_timeout,
            async |stream, read_buf, write_buf, needs_flush| {
                write_all_and_flush(stream, write_buf, needs_flush).await?;
                read_buf.read_resp_value(stream).await
            },
        )
        .await
    }

    /// Sends the bytes currently in `self.write_buf` and decodes one reply
    /// directly into a PHP `Value` / `DirectReply`.
    pub async fn send_and_read_direct(
        &mut self,
        runtime: &Handle,
        read_timeout: f64,
        shape: Shape,
        options: &ReplyOptions,
    ) -> ClientResult<DirectReply> {
        self.exchange(
            runtime,
            read_timeout,
            async |stream, read_buf, write_buf, needs_flush| {
                write_all_and_flush(stream, write_buf, needs_flush).await?;
                read_buf.read_direct(stream, shape, options).await
            },
        )
        .await
    }

    /// Sends `wire` in one write and decodes `count` `RespValue`s.
    pub async fn send_pipeline_resp(
        &mut self,
        runtime: &Handle,
        read_timeout: f64,
        wire: &[u8],
        count: usize,
    ) -> ClientResult<Vec<RespValue>> {
        self.exchange(
            runtime,
            read_timeout,
            async |stream, read_buf, _write_buf, needs_flush| {
                write_all_and_flush(stream, wire, needs_flush).await?;
                let mut replies = Vec::with_capacity(count);
                for _ in 0..count {
                    replies.push(read_buf.read_resp_value(stream).await?);
                }
                Ok(replies)
            },
        )
        .await
    }

    fn taint(&mut self) {
        self.reusable = false;
        self.transport = Transport::Closed;
        self.read_buf.clear();
    }
}

impl phera_io_pool::Connection for Socket {
    type Error = ClientError;

    /// A PING before an idle socket is lent again, however briefly it idled.
    async fn check(&mut self, _idle: Duration) -> bool {
        if self.in_flight {
            return false;
        }
        let runtime = Handle::current();
        let ok = self
            .exchange(&runtime, 0.0, async |stream, read_buf, _, needs_flush| {
                write_all_and_flush(stream, PING_WIRE, needs_flush).await?;
                read_buf.read_ping_ok(stream).await
            })
            .await
            .unwrap_or(false);
        if ok {
            // Detach from the I/O reactor so the borrowing VM thread can
            // register the socket directly on its own current-thread reactor.
            self.transport.detach();
        }
        ok
    }

    fn reusable(&self) -> bool {
        self.reusable && !self.in_flight
    }

    /// RESET leaves MULTI, ends WATCH and subscriptions, logs out, selects
    /// database 0 and clears the client name.
    async fn reset(&mut self) -> ClientResult<()> {
        let runtime = Handle::current();
        self.exchange(&runtime, 0.0, async |stream, read_buf, _, needs_flush| {
            write_all_and_flush(stream, RESET_WIRE, needs_flush).await?;
            read_buf.read_reset_ok(stream).await
        })
        .await?;
        self.read_buf.clear();
        self.write_buf.clear();
        if self.write_buf.capacity() > MAX_WRITE_BUF_RETAIN {
            self.write_buf.shrink_to(WRITE_BUF_CAPACITY);
        }
        Ok(())
    }

    async fn close(self) {}
}
