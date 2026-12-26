//! Hand-rolled safe-Rust RESP2/RESP3 wire encoder and zero-copy buffered decoder.

use std::fmt;
use std::pin::Pin;

use futures_util::future::poll_fn;
use phera_extension_api::{ArrayKey, PhpArray, PhpString, Value};
use smallvec::SmallVec;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf as TokioReadBuf};

use crate::options::{ReplyOptions, Serializer};
use crate::reply::Shape;

/// Default receive buffer size: fits typical pipelines (e.g. 50 × 64B = 3.5 KiB)
/// and 4 KiB bulk replies in a single `read()` syscall.
pub const READ_BUF_CAPACITY: usize = 16 * 1024;
/// Default write buffer size: reused across commands without reallocating.
pub const WRITE_BUF_CAPACITY: usize = 4 * 1024;
/// Bulk strings larger than this bypass `read_buf` growth and read directly into
/// an owned `Vec<u8>`, keeping idle connection memory bounded.
const LARGE_BULK_THRESHOLD: usize = 64 * 1024;
/// Maximum initial reservation when decoding untrusted array counts.
const MAX_PREALLOC: usize = 4096;

/// Transport or protocol error from the direct Redis client.
#[derive(Debug)]
pub enum ClientError {
    Io(std::io::Error),
    Message(String),
}

impl ClientError {
    pub fn message(message: impl Into<String>) -> Self {
        Self::Message(message.into())
    }

    pub fn is_io_error(&self) -> bool {
        matches!(self, Self::Io(_))
    }
}

impl From<std::io::Error> for ClientError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Message(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ClientError {}

pub type ClientResult<T> = Result<T, ClientError>;

/// Pre-encoded RESP2 command body without the leading `*<argc>\r\n` header,
/// allowing arguments to be appended directly in wire format without an
/// intermediate offset table.
#[derive(Clone, Debug)]
pub struct WireCmd {
    pub argc: u32,
    body: SmallVec<[u8; 96]>,
}

impl WireCmd {
    pub fn new(verb: &str) -> Self {
        Self::with_capacity(0, verb)
    }

    pub fn with_capacity(body_cap: usize, verb: &str) -> Self {
        let mut cmd = Self {
            argc: 0,
            body: SmallVec::with_capacity(body_cap + verb.len() + 16),
        };
        cmd.arg_bytes(verb.as_bytes());
        cmd
    }

    #[inline]
    pub fn arg_bytes(&mut self, bytes: &[u8]) -> &mut Self {
        self.arg_pair(&[], bytes)
    }

    #[inline]
    pub fn arg_pair(&mut self, first: &[u8], second: &[u8]) -> &mut Self {
        let body = &mut self.body;
        body.reserve(first.len() + second.len() + 8);
        encode_bulk(first, second, |part| body.extend_from_slice(part));
        self.argc += 1;
        self
    }

    #[inline]
    pub fn arg<A: WireArg>(&mut self, value: A) -> &mut Self {
        value.write_wire(self);
        self
    }

    #[inline]
    pub fn write_into(&self, out: &mut Vec<u8>) {
        write_array_header(out, self.argc);
        out.extend_from_slice(&self.body);
    }
}

/// Anything that can be encoded as one RESP2 bulk argument without heap traffic.
pub trait WireArg {
    fn write_wire(self, out: &mut WireCmd);
}

impl WireArg for &[u8] {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        out.arg_bytes(self);
    }
}

impl WireArg for &Vec<u8> {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        out.arg_bytes(self);
    }
}

impl WireArg for Vec<u8> {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        out.arg_bytes(&self);
    }
}

impl WireArg for &str {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        out.arg_bytes(self.as_bytes());
    }
}

impl WireArg for &String {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        out.arg_bytes(self.as_bytes());
    }
}

impl WireArg for String {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        out.arg_bytes(self.as_bytes());
    }
}

impl WireArg for i32 {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        let mut buf = itoa::Buffer::new();
        out.arg_bytes(buf.format(self).as_bytes());
    }
}

impl WireArg for i64 {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        let mut buf = itoa::Buffer::new();
        out.arg_bytes(buf.format(self).as_bytes());
    }
}

impl WireArg for u64 {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        let mut buf = itoa::Buffer::new();
        out.arg_bytes(buf.format(self).as_bytes());
    }
}

impl WireArg for usize {
    #[inline]
    fn write_wire(self, out: &mut WireCmd) {
        let mut buf = itoa::Buffer::new();
        out.arg_bytes(buf.format(self).as_bytes());
    }
}

#[inline]
pub fn write_array_header(out: &mut Vec<u8>, argc: u32) {
    out.push(b'*');
    let mut buf = itoa::Buffer::new();
    out.extend_from_slice(buf.format(argc).as_bytes());
    out.extend_from_slice(b"\r\n");
}

#[inline]
pub fn write_bulk(out: &mut Vec<u8>, bytes: &[u8]) {
    write_bulk_pair(out, &[], bytes);
}

#[inline]
pub fn write_bulk_pair(out: &mut Vec<u8>, first: &[u8], second: &[u8]) {
    out.reserve(first.len() + second.len() + 8);
    encode_bulk(first, second, |part| out.extend_from_slice(part));
}

#[inline]
fn encode_bulk(first: &[u8], second: &[u8], mut append: impl FnMut(&[u8])) {
    let len = first.len() + second.len();
    // Emit short bulk headers in one append, also for prefixed keys.
    if len < 10 {
        append(&[b'$', b'0' + len as u8, b'\r', b'\n']);
    } else if len < 100 {
        let n = len as u8;
        append(&[b'$', b'0' + n / 10, b'0' + n % 10, b'\r', b'\n']);
    } else {
        append(b"$");
        append(itoa::Buffer::new().format(len).as_bytes());
        append(b"\r\n");
    }
    append(first);
    append(second);
    append(b"\r\n");
}

/// Encodes a 2-argument command (`GET`, `HGETALL`, etc.) directly into `out`.
#[inline]
pub fn write_cmd_key(out: &mut Vec<u8>, verb: &[u8], prefix: &[u8], key: &[u8]) {
    out.extend_from_slice(b"*2\r\n");
    write_bulk(out, verb);
    if prefix.is_empty() {
        write_bulk(out, key);
    } else {
        write_bulk_pair(out, prefix, key);
    }
}

/// Encodes `SET <prefix><key> <val>` directly into `out`.
#[inline]
pub fn write_cmd_set(out: &mut Vec<u8>, prefix: &[u8], key: &[u8], val: &[u8]) {
    out.extend_from_slice(b"*3\r\n$3\r\nSET\r\n");
    if prefix.is_empty() {
        write_bulk(out, key);
    } else {
        write_bulk_pair(out, prefix, key);
    }
    write_bulk(out, val);
}

/// Encodes `INCRBY <prefix><key> <by>` or `DECRBY <prefix><key> <by>` directly into `out`.
#[inline]
pub fn write_cmd_incr(out: &mut Vec<u8>, verb: &[u8], prefix: &[u8], key: &[u8], by: i64) {
    out.extend_from_slice(b"*3\r\n");
    write_bulk(out, verb);
    if prefix.is_empty() {
        write_bulk(out, key);
    } else {
        write_bulk_pair(out, prefix, key);
    }
    write_bulk(out, itoa::Buffer::new().format(by).as_bytes());
}

/// General RESP2/RESP3 value used for async shapes (`Serializer::Json`, streams,
/// `SCAN`, `INFO`, `AUTH`, `SELECT`, etc.).
#[derive(Debug)]
pub enum RespValue {
    Nil,
    Okay,
    SimpleString(String),
    BulkString(Vec<u8>),
    Int(i64),
    Double(f64),
    Boolean(bool),
    BigNumber(Vec<u8>),
    VerbatimString(Vec<u8>),
    ServerError(String),
    Array(Vec<RespValue>),
    Map(Vec<(RespValue, RespValue)>),
}

/// Result of direct-to-PHP-Value decoding.
pub enum DirectReply {
    Value(Value),
    /// True when the raw RESP reply was `+OK` (needed for queued `SELECT` effects).
    Okay(Value),
    ServerError(String),
}

/// Result of attempting to decode one RESP reply synchronously from bytes
/// already sitting in `ReadBuf` (zero async state-machine overhead).
enum TryDecode {
    Ready(DirectReply),
    NeedMore,
    Fallback,
}

/// Reusable contiguous receive buffer for a direct Redis stream.
pub struct ReadBuf {
    buf: Vec<u8>,
    pos: usize,
    len: usize,
}

impl ReadBuf {
    pub fn new() -> Self {
        Self {
            buf: vec![0u8; READ_BUF_CAPACITY],
            pos: 0,
            len: 0,
        }
    }

    pub fn clear(&mut self) {
        self.pos = 0;
        self.len = 0;
        if self.buf.len() > LARGE_BULK_THRESHOLD {
            self.buf.resize(READ_BUF_CAPACITY, 0);
            self.buf.shrink_to(READ_BUF_CAPACITY);
        }
    }

    #[inline]
    fn consume(&mut self, n: usize) {
        self.pos += n;
        if self.pos == self.len {
            self.pos = 0;
            self.len = 0;
        }
    }

    /// Reads more bytes from `stream` into `self.buf`. Returns `Err(UnexpectedEof)`
    /// if the peer closed the connection.
    pub(crate) async fn fill<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
    ) -> ClientResult<usize> {
        if self.pos == self.len {
            self.pos = 0;
            self.len = 0;
        } else if self.len == self.buf.len() {
            if self.pos > 0 {
                self.buf.copy_within(self.pos..self.len, 0);
                self.len -= self.pos;
                self.pos = 0;
            } else {
                let new_len = self.buf.len().saturating_mul(2);
                self.buf.resize(new_len, 0);
            }
        }
        let n = read_once(stream, &mut self.buf[self.len..]).await?;
        if n == 0 {
            return Err(ClientError::Io(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Redis server closed the connection",
            )));
        }
        self.len += n;
        Ok(n)
    }

    /// Ensures at least 1 byte is buffered and returns the first byte without consuming it.
    #[inline]
    async fn peek_byte<S: AsyncRead + Unpin>(&mut self, stream: &mut S) -> ClientResult<u8> {
        if self.pos == self.len {
            self.fill(stream).await?;
        }
        Ok(self.buf[self.pos])
    }

    /// Reads a `\r\n`-terminated line (returning the start and end offsets in `self.buf`
    /// excluding `\r\n`, and advancing `self.pos` past `\r\n`).
    #[inline]
    async fn read_line_span<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
    ) -> ClientResult<(usize, usize)> {
        let mut scan_from = 0usize;
        loop {
            let avail = &self.buf[self.pos + scan_from..self.len];
            if let Some(rel) = memchr::memchr(b'\r', avail) {
                let cr = scan_from + rel;
                if self.pos + cr + 1 < self.len {
                    if self.buf[self.pos + cr + 1] == b'\n' {
                        let start = self.pos;
                        let end = self.pos + cr;
                        self.pos = end + 2;
                        return Ok((start, end));
                    }
                    // Bare '\r' not followed by '\n': keep scanning.
                    scan_from = cr + 1;
                    continue;
                }
                // '\r' is at the very last buffered byte; need 1 more byte.
                scan_from = cr;
            } else {
                scan_from = self.len - self.pos;
            }
            self.fill(stream).await?;
        }
    }

    /// Ensures `count` bytes are buffered starting at `self.pos`, growing or
    /// compacting `self.buf` as needed. Call only for `count <= LARGE_BULK_THRESHOLD + 2`.
    #[inline]
    async fn ensure_bytes<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        count: usize,
    ) -> ClientResult<()> {
        if self.len - self.pos >= count {
            return Ok(());
        }
        if self.buf.len() - self.pos < count {
            if self.pos > 0 {
                self.buf.copy_within(self.pos..self.len, 0);
                self.len -= self.pos;
                self.pos = 0;
            }
            if self.buf.len() < count {
                self.buf.resize(count.next_power_of_two(), 0);
            }
        }
        while self.len - self.pos < count {
            let n = read_once(stream, &mut self.buf[self.len..]).await?;
            if n == 0 {
                return Err(ClientError::Io(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "Redis server closed the connection",
                )));
            }
            self.len += n;
        }
        Ok(())
    }

    /// Reads an exact large bulk payload (`len > LARGE_BULK_THRESHOLD`) directly
    /// into a freshly allocated `Vec<u8>` plus its trailing `\r\n`.
    #[cold]
    async fn read_large_bulk<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        len: usize,
    ) -> ClientResult<Vec<u8>> {
        let mut out = vec![0u8; len];
        let buffered = (self.len - self.pos).min(len);
        if buffered > 0 {
            out[..buffered].copy_from_slice(&self.buf[self.pos..self.pos + buffered]);
            self.consume(buffered);
        }
        let mut filled = buffered;
        while filled < len {
            let n = read_once(stream, &mut out[filled..]).await?;
            if n == 0 {
                return Err(ClientError::Io(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "Redis server closed the connection",
                )));
            }
            filled += n;
        }
        self.ensure_bytes(stream, 2).await?;
        if &self.buf[self.pos..self.pos + 2] != b"\r\n" {
            return Err(protocol_error("Invalid RESP bulk string terminator"));
        }
        self.consume(2);
        Ok(out)
    }

    #[inline]
    fn reset_if_drained(&mut self) {
        if self.pos == self.len {
            self.pos = 0;
            self.len = 0;
        }
    }

    /// Reads a bulk string body of known non-negative `len` directly into a PHP `Value`.
    #[inline]
    async fn read_bulk_value<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        len: usize,
    ) -> ClientResult<Value> {
        if len > LARGE_BULK_THRESHOLD {
            let vec = self.read_large_bulk(stream, len).await?;
            return Ok(Value::from_vec(vec));
        }
        let need = len + 2;
        self.ensure_bytes(stream, need).await?;
        let start = self.pos;
        let end = start + len;
        if &self.buf[end..end + 2] != b"\r\n" {
            return Err(protocol_error("Invalid RESP bulk string terminator"));
        }
        let value = Value::from_bytes(&self.buf[start..end]);
        self.consume(need);
        Ok(value)
    }

    /// Reads a bulk string body of known non-negative `len` into an owned `Vec<u8>`.
    #[inline]
    async fn read_bulk_vec<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        len: usize,
    ) -> ClientResult<Vec<u8>> {
        if len > LARGE_BULK_THRESHOLD {
            return self.read_large_bulk(stream, len).await;
        }
        let need = len + 2;
        self.ensure_bytes(stream, need).await?;
        let start = self.pos;
        let end = start + len;
        if &self.buf[end..end + 2] != b"\r\n" {
            return Err(protocol_error("Invalid RESP bulk string terminator"));
        }
        let vec = self.buf[start..end].to_vec();
        self.consume(need);
        Ok(vec)
    }

    /// Reads a bulk string body of known non-negative `len` directly into a PHP `ArrayKey`.
    #[inline]
    async fn read_bulk_key<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        len: usize,
    ) -> ClientResult<ArrayKey> {
        if len > LARGE_BULK_THRESHOLD {
            let vec = self.read_large_bulk(stream, len).await?;
            return Ok(ArrayKey::from_string(PhpString::from(vec)));
        }
        let need = len + 2;
        self.ensure_bytes(stream, need).await?;
        let start = self.pos;
        let end = start + len;
        if &self.buf[end..end + 2] != b"\r\n" {
            return Err(protocol_error("Invalid RESP bulk string terminator"));
        }
        let key = key_from_slice(&self.buf[start..end]);
        self.consume(need);
        Ok(key)
    }

    /// Skips any leading RESP3 attribute frames (`|N\r\n...`) before the real value.
    async fn skip_attributes<S: AsyncRead + Unpin>(&mut self, stream: &mut S) -> ClientResult<u8> {
        loop {
            let tag = self.peek_byte(stream).await?;
            if tag != b'|' {
                return Ok(tag);
            }
            let (start, end) = self.read_line_span(stream).await?;
            let pairs = parse_i64(&self.buf[start + 1..end])?;
            self.reset_if_drained();
            if pairs < 0 {
                return Err(protocol_error("Invalid RESP3 attribute length"));
            }
            for _ in 0..(pairs as usize).saturating_mul(2) {
                let _ = self.read_resp_value(stream).await?;
            }
        }
    }

    /// Parses one complete RESP2/RESP3 value iteratively (no recursion on nesting depth).
    pub async fn read_resp_value<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
    ) -> ClientResult<RespValue> {
        enum Frame {
            Array {
                remaining: usize,
                items: Vec<RespValue>,
            },
            Map {
                remaining_pairs: usize,
                pending_key: Option<RespValue>,
                pairs: Vec<(RespValue, RespValue)>,
            },
            /// Skipping `remaining` elements of a RESP3 attribute frame before the real value.
            SkipAttr { remaining: usize },
        }

        let mut stack: SmallVec<[Frame; 4]> = SmallVec::new();
        loop {
            let tag = self.peek_byte(stream).await?;
            let (start, end) = self.read_line_span(stream).await?;
            let payload_start = start + 1;

            let produced = match tag {
                b'+' => {
                    let line = &self.buf[payload_start..end];
                    let v = if line == b"OK" {
                        RespValue::Okay
                    } else {
                        RespValue::SimpleString(String::from_utf8_lossy(line).into_owned())
                    };
                    self.reset_if_drained();
                    Some(v)
                }
                b'-' => {
                    let msg = String::from_utf8_lossy(&self.buf[payload_start..end]).into_owned();
                    self.reset_if_drained();
                    Some(RespValue::ServerError(msg))
                }
                b':' => {
                    let n = parse_i64(&self.buf[payload_start..end])?;
                    self.reset_if_drained();
                    Some(RespValue::Int(n))
                }
                b'$' => {
                    let len = parse_i64(&self.buf[payload_start..end])?;
                    self.reset_if_drained();
                    if len < 0 {
                        Some(RespValue::Nil)
                    } else {
                        let bytes = self.read_bulk_vec(stream, len as usize).await?;
                        Some(RespValue::BulkString(bytes))
                    }
                }
                b'*' | b'~' | b'>' => {
                    let count = parse_i64(&self.buf[payload_start..end])?;
                    self.reset_if_drained();
                    if count < 0 {
                        Some(RespValue::Nil)
                    } else if count == 0 {
                        Some(RespValue::Array(Vec::new()))
                    } else {
                        let count = count as usize;
                        stack.push(Frame::Array {
                            remaining: count,
                            items: Vec::with_capacity(count.min(MAX_PREALLOC)),
                        });
                        None
                    }
                }
                b'%' => {
                    let count = parse_i64(&self.buf[payload_start..end])?;
                    self.reset_if_drained();
                    if count < 0 {
                        Some(RespValue::Nil)
                    } else if count == 0 {
                        Some(RespValue::Map(Vec::new()))
                    } else {
                        let count = count as usize;
                        stack.push(Frame::Map {
                            remaining_pairs: count,
                            pending_key: None,
                            pairs: Vec::with_capacity(count.min(MAX_PREALLOC)),
                        });
                        None
                    }
                }
                b'|' => {
                    let count = parse_i64(&self.buf[payload_start..end])?;
                    self.reset_if_drained();
                    if count > 0 {
                        stack.push(Frame::SkipAttr {
                            remaining: (count as usize).saturating_mul(2),
                        });
                    }
                    None
                }
                b'_' => {
                    self.reset_if_drained();
                    Some(RespValue::Nil)
                }
                b'#' => {
                    let b = match self.buf.get(payload_start..end) {
                        Some(b"t") => true,
                        Some(b"f") => false,
                        _ => return Err(protocol_error("Invalid RESP3 boolean")),
                    };
                    self.reset_if_drained();
                    Some(RespValue::Boolean(b))
                }
                b',' => {
                    let f = parse_f64(&self.buf[payload_start..end])?;
                    self.reset_if_drained();
                    Some(RespValue::Double(f))
                }
                b'(' => {
                    let v = self.buf[payload_start..end].to_vec();
                    self.reset_if_drained();
                    Some(RespValue::BigNumber(v))
                }
                b'!' => {
                    let len = parse_i64(&self.buf[payload_start..end])?;
                    self.reset_if_drained();
                    if len < 0 {
                        Some(RespValue::ServerError(String::new()))
                    } else {
                        let bytes = self.read_bulk_vec(stream, len as usize).await?;
                        Some(RespValue::ServerError(
                            String::from_utf8_lossy(&bytes).into_owned(),
                        ))
                    }
                }
                b'=' => {
                    let len = parse_i64(&self.buf[payload_start..end])?;
                    self.reset_if_drained();
                    if len < 0 {
                        Some(RespValue::Nil)
                    } else {
                        let bytes = self.read_bulk_vec(stream, len as usize).await?;
                        let text = if bytes.len() >= 4 && bytes[3] == b':' {
                            bytes[4..].to_vec()
                        } else {
                            bytes
                        };
                        Some(RespValue::VerbatimString(text))
                    }
                }
                _ => {
                    return Err(protocol_error(format!(
                        "Unexpected RESP type prefix byte: 0x{tag:02x}"
                    )));
                }
            };

            let Some(mut value) = produced else {
                continue;
            };

            loop {
                match stack.last_mut() {
                    None => return Ok(value),
                    Some(Frame::SkipAttr { remaining }) => {
                        *remaining -= 1;
                        if *remaining == 0 {
                            stack.pop();
                        }
                        break;
                    }
                    Some(Frame::Array { remaining, items }) => {
                        items.push(value);
                        *remaining -= 1;
                        if *remaining == 0 {
                            let Some(Frame::Array { items, .. }) = stack.pop() else {
                                unreachable!()
                            };
                            value = RespValue::Array(items);
                        } else {
                            break;
                        }
                    }
                    Some(Frame::Map {
                        remaining_pairs,
                        pending_key,
                        pairs,
                    }) => {
                        if let Some(key) = pending_key.take() {
                            pairs.push((key, value));
                            *remaining_pairs -= 1;
                            if *remaining_pairs == 0 {
                                let Some(Frame::Map { pairs, .. }) = stack.pop() else {
                                    unreachable!()
                                };
                                value = RespValue::Map(pairs);
                            } else {
                                break;
                            }
                        } else {
                            *pending_key = Some(value);
                            break;
                        }
                    }
                }
            }
        }
    }

    /// Attempts to decode one RESP reply completely synchronously from bytes
    /// already present in `self.buf[self.pos..self.len]`.
    ///
    /// Leave the cursor untouched on incomplete or unsupported frames so the
    /// streaming parser can start at the same tag.
    #[inline]
    fn try_decode_direct_sync(&mut self, shape: Shape, options: &ReplyOptions) -> TryDecode {
        let len = self.len;
        let mut p = self.pos;
        if p >= len {
            return TryDecode::NeedMore;
        }
        let buf = &self.buf[..len];
        let outcome = match shape {
            Shape::Value => try_decode_value_sync(buf, &mut p, options.reply_literal),
            Shape::Raw => try_decode_raw_sync(buf, &mut p, false),
            Shape::Literal => try_decode_raw_sync(buf, &mut p, options.reply_literal),
            Shape::Bool => try_decode_bool_sync(buf, &mut p),
            Shape::Float => try_decode_float_sync(buf, &mut p),
            Shape::Type => try_decode_type_sync(buf, &mut p),
            Shape::Values => try_decode_values_sync(buf, &mut p, options.reply_literal),
            Shape::Floats => try_decode_floats_sync(buf, &mut p),
            Shape::Pairs | Shape::RawPairs => {
                try_decode_pairs_sync(buf, &mut p, options.reply_literal)
            }
            _ => TryDecode::Fallback,
        };
        if matches!(outcome, TryDecode::Ready(_)) {
            self.pos = p;
            self.reset_if_drained();
        }
        outcome
    }

    /// Reads one RESP reply directly into a PHP `Value` (or `ServerError`) for
    /// synchronous `Serializer::None` shapes — zero intermediate `RespValue` and
    /// zero per-bulk `Vec<u8>` for inline strings.
    pub async fn read_direct<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        shape: Shape,
        options: &ReplyOptions,
    ) -> ClientResult<DirectReply> {
        debug_assert!(matches!(options.serializer, Serializer::None));
        if self.pos == self.len {
            self.fill(stream).await?;
        }
        if let TryDecode::Ready(reply) = self.try_decode_direct_sync(shape, options) {
            return Ok(reply);
        }
        // Retrying a fragmented array from its first byte on each fill would
        // rebuild and drop the same PHP values repeatedly. Let the streaming
        // decoder retain progress, keeping its state out of the common future.
        Box::pin(self.read_direct_streaming(stream, shape, options)).await
    }

    #[cold]
    async fn read_direct_streaming<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        shape: Shape,
        options: &ReplyOptions,
    ) -> ClientResult<DirectReply> {
        let tag = self.skip_attributes(stream).await?;

        match shape {
            Shape::Value => {
                self.read_direct_value(stream, tag, options.reply_literal)
                    .await
            }
            Shape::Raw => self.read_direct_raw(stream, tag, false).await,
            Shape::Literal => {
                self.read_direct_raw(stream, tag, options.reply_literal)
                    .await
            }
            Shape::Bool => self.read_direct_bool(stream, tag).await,
            Shape::Float => self.read_direct_float(stream, tag).await,
            Shape::Type => self.read_direct_type(stream, tag).await,
            Shape::Values => {
                self.read_direct_values(stream, tag, options.reply_literal)
                    .await
            }
            Shape::Floats => self.read_direct_floats(stream, tag).await,
            Shape::Pairs | Shape::RawPairs => {
                self.read_direct_pairs(stream, tag, options.reply_literal)
                    .await
            }
            _ => unreachable!("shape does not support direct decoding"),
        }
    }

    /// Reads one scalar/value reply (`GET`, `HGET`, etc.) directly into a `Value`.
    #[inline]
    async fn read_direct_value<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        tag: u8,
        literal: bool,
    ) -> ClientResult<DirectReply> {
        if tag == b'$' {
            let (start, end) = self.read_line_span(stream).await?;
            let len = parse_i64(&self.buf[start + 1..end])?;
            self.reset_if_drained();
            if len < 0 {
                return Ok(DirectReply::Value(Value::Bool(false)));
            }
            let value = self.read_bulk_value(stream, len as usize).await?;
            return Ok(DirectReply::Value(value));
        }
        self.read_direct_raw(stream, tag, literal).await
    }

    /// Reads one raw reply (`SET`, `INCR`, `PING`, `DEL`, nested arrays, etc.).
    #[inline]
    async fn read_direct_raw<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        tag: u8,
        literal: bool,
    ) -> ClientResult<DirectReply> {
        match tag {
            b'+' => {
                let (start, end) = self.read_line_span(stream).await?;
                let line = &self.buf[start + 1..end];
                let is_ok = line == b"OK";
                let val = if literal {
                    if is_ok {
                        Value::from("OK")
                    } else {
                        Value::from_bytes(line)
                    }
                } else {
                    Value::Bool(true)
                };
                self.reset_if_drained();
                Ok(if is_ok {
                    DirectReply::Okay(val)
                } else {
                    DirectReply::Value(val)
                })
            }
            b':' => {
                let (start, end) = self.read_line_span(stream).await?;
                let n = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::Int(n)))
            }
            b'$' => {
                let (start, end) = self.read_line_span(stream).await?;
                let len = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if len < 0 {
                    Ok(DirectReply::Value(Value::Bool(false)))
                } else {
                    let value = self.read_bulk_value(stream, len as usize).await?;
                    Ok(DirectReply::Value(value))
                }
            }
            b'-' => {
                let (start, end) = self.read_line_span(stream).await?;
                let msg = String::from_utf8_lossy(&self.buf[start + 1..end]).into_owned();
                self.reset_if_drained();
                Ok(DirectReply::ServerError(msg))
            }
            b'_' => {
                let _ = self.read_line_span(stream).await?;
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::Bool(false)))
            }
            b'#' => {
                let (start, end) = self.read_line_span(stream).await?;
                let b = match self.buf.get(start + 1..end) {
                    Some(b"t") => true,
                    Some(b"f") => false,
                    _ => return Err(protocol_error("Invalid RESP3 boolean")),
                };
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::Bool(b)))
            }
            b',' => {
                let (start, end) = self.read_line_span(stream).await?;
                let f = parse_f64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::Float(f)))
            }
            b'!' => {
                let (start, end) = self.read_line_span(stream).await?;
                let len = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                let msg = if len < 0 {
                    String::new()
                } else {
                    let bytes = self.read_bulk_vec(stream, len as usize).await?;
                    String::from_utf8_lossy(&bytes).into_owned()
                };
                Ok(DirectReply::ServerError(msg))
            }
            _ => {
                // Nested array/map/set/verbatim/bignum: decode iteratively via RespValue.
                let resp = self.read_resp_value(stream).await?;
                if let RespValue::ServerError(msg) = resp {
                    return Ok(DirectReply::ServerError(msg));
                }
                let opts = ReplyOptions {
                    reply_literal: literal,
                    ..ReplyOptions::default()
                };
                let value = crate::reply::raw::convert(resp, &opts)
                    .map_err(|e| ClientError::Message(format!("{e:?}")))?;
                Ok(DirectReply::Value(value))
            }
        }
    }

    async fn read_direct_bool<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        tag: u8,
    ) -> ClientResult<DirectReply> {
        match tag {
            b':' => {
                let (start, end) = self.read_line_span(stream).await?;
                let n = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::Bool(n != 0)))
            }
            b'+' => {
                let (start, end) = self.read_line_span(stream).await?;
                let is_ok = &self.buf[start + 1..end] == b"OK";
                self.reset_if_drained();
                Ok(if is_ok {
                    DirectReply::Okay(Value::Bool(true))
                } else {
                    DirectReply::Value(Value::Bool(false))
                })
            }
            b'-' => {
                let (start, end) = self.read_line_span(stream).await?;
                let msg = String::from_utf8_lossy(&self.buf[start + 1..end]).into_owned();
                self.reset_if_drained();
                Ok(DirectReply::ServerError(msg))
            }
            _ => {
                let resp = self.read_resp_value(stream).await?;
                match resp {
                    RespValue::ServerError(msg) => Ok(DirectReply::ServerError(msg)),
                    RespValue::Int(i) => Ok(DirectReply::Value(Value::Bool(i != 0))),
                    RespValue::Okay => Ok(DirectReply::Okay(Value::Bool(true))),
                    RespValue::Boolean(b) => Ok(DirectReply::Value(Value::Bool(b))),
                    _ => Ok(DirectReply::Value(Value::Bool(false))),
                }
            }
        }
    }

    async fn read_direct_float<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        tag: u8,
    ) -> ClientResult<DirectReply> {
        match tag {
            b'$' => {
                let (start, end) = self.read_line_span(stream).await?;
                let len = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if len < 0 {
                    return Ok(DirectReply::Value(Value::Bool(false)));
                }
                let len = len as usize;
                let f = if len <= LARGE_BULK_THRESHOLD {
                    self.ensure_bytes(stream, len + 2).await?;
                    let s = self.pos;
                    let e = s + len;
                    if &self.buf[e..e + 2] != b"\r\n" {
                        return Err(protocol_error("Invalid RESP bulk string terminator"));
                    }
                    let f = parse_f64_lossy(&self.buf[s..e]);
                    self.consume(len + 2);
                    f
                } else {
                    let bytes = self.read_large_bulk(stream, len).await?;
                    parse_f64_lossy(&bytes)
                };
                Ok(DirectReply::Value(Value::Float(f)))
            }
            b',' => {
                let (start, end) = self.read_line_span(stream).await?;
                let f = parse_f64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::Float(f)))
            }
            b':' => {
                let (start, end) = self.read_line_span(stream).await?;
                let n = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::Float(n as f64)))
            }
            b'-' => {
                let (start, end) = self.read_line_span(stream).await?;
                let msg = String::from_utf8_lossy(&self.buf[start + 1..end]).into_owned();
                self.reset_if_drained();
                Ok(DirectReply::ServerError(msg))
            }
            _ => {
                let resp = self.read_resp_value(stream).await?;
                match resp {
                    RespValue::ServerError(msg) => Ok(DirectReply::ServerError(msg)),
                    RespValue::Nil | RespValue::Boolean(false) => {
                        Ok(DirectReply::Value(Value::Bool(false)))
                    }
                    other => Ok(DirectReply::Value(crate::reply::float_value(other))),
                }
            }
        }
    }

    async fn read_direct_type<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        tag: u8,
    ) -> ClientResult<DirectReply> {
        match tag {
            b'+' => {
                let (start, end) = self.read_line_span(stream).await?;
                let code = match &self.buf[start + 1..end] {
                    b"string" => 1,
                    b"set" => 2,
                    b"list" => 3,
                    b"zset" => 4,
                    b"hash" => 5,
                    b"stream" => 6,
                    b"vectorset" => 7,
                    _ => 0,
                };
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::Int(code)))
            }
            b'-' => {
                let (start, end) = self.read_line_span(stream).await?;
                let msg = String::from_utf8_lossy(&self.buf[start + 1..end]).into_owned();
                self.reset_if_drained();
                Ok(DirectReply::ServerError(msg))
            }
            _ => {
                let resp = self.read_resp_value(stream).await?;
                match resp {
                    RespValue::ServerError(msg) => Ok(DirectReply::ServerError(msg)),
                    RespValue::Nil | RespValue::Boolean(false) => {
                        Ok(DirectReply::Value(Value::Bool(false)))
                    }
                    other => Ok(DirectReply::Value(Value::Int(
                        match crate::reply::bytes(other).as_slice() {
                            b"string" => 1,
                            b"set" => 2,
                            b"list" => 3,
                            b"zset" => 4,
                            b"hash" => 5,
                            b"stream" => 6,
                            b"vectorset" => 7,
                            _ => 0,
                        },
                    ))),
                }
            }
        }
    }

    /// Reads a flat array of values (`MGET`, `LRANGE`, `SMEMBERS`, `HVALS`, etc.)
    /// directly into a pre-sized `PhpArray`.
    async fn read_direct_values<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        tag: u8,
        literal: bool,
    ) -> ClientResult<DirectReply> {
        match tag {
            b'*' | b'~' => {
                let (start, end) = self.read_line_span(stream).await?;
                let count = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if count <= 0 {
                    return Ok(DirectReply::Value(Value::from(PhpArray::new())));
                }
                let count = count as usize;
                let mut array = PhpArray::with_capacity(count.min(MAX_PREALLOC));
                for _ in 0..count {
                    let elem_tag = self.skip_attributes(stream).await?;
                    let elem = match self.read_direct_value(stream, elem_tag, literal).await? {
                        DirectReply::Value(v) | DirectReply::Okay(v) => v,
                        DirectReply::ServerError(_) => Value::Bool(false),
                    };
                    array
                        .push(elem)
                        .map_err(|e| ClientError::Message(e.to_string()))?;
                }
                Ok(DirectReply::Value(Value::from(array)))
            }
            b'-' => {
                let (start, end) = self.read_line_span(stream).await?;
                let msg = String::from_utf8_lossy(&self.buf[start + 1..end]).into_owned();
                self.reset_if_drained();
                Ok(DirectReply::ServerError(msg))
            }
            b'_' => {
                let _ = self.read_line_span(stream).await?;
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::from(PhpArray::new())))
            }
            b'$' => {
                let (start, end) = self.read_line_span(stream).await?;
                let len = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if len >= 0 {
                    let _ = self.read_bulk_vec(stream, len as usize).await?;
                }
                Ok(DirectReply::Value(Value::from(PhpArray::new())))
            }
            _ => {
                let resp = self.read_resp_value(stream).await?;
                if let RespValue::ServerError(msg) = resp {
                    return Ok(DirectReply::ServerError(msg));
                }
                if matches!(resp, RespValue::Nil) {
                    return Ok(DirectReply::Value(Value::from(PhpArray::new())));
                }
                if matches!(resp, RespValue::Boolean(false)) {
                    return Ok(DirectReply::Value(Value::Bool(false)));
                }
                let items = crate::reply::items(resp);
                let mut array = PhpArray::with_capacity(items.len());
                let opts = ReplyOptions {
                    reply_literal: literal,
                    ..ReplyOptions::default()
                };
                for item in items {
                    let v = match item {
                        RespValue::BulkString(b) => crate::reply::bulk_string(b),
                        other => crate::reply::raw::convert(other, &opts)
                            .map_err(|e| ClientError::Message(format!("{e:?}")))?,
                    };
                    array
                        .push(v)
                        .map_err(|e| ClientError::Message(e.to_string()))?;
                }
                Ok(DirectReply::Value(Value::from(array)))
            }
        }
    }

    async fn read_direct_floats<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        tag: u8,
    ) -> ClientResult<DirectReply> {
        match tag {
            b'*' | b'~' => {
                let (start, end) = self.read_line_span(stream).await?;
                let count = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if count < 0 {
                    return Ok(DirectReply::Value(Value::Bool(false)));
                }
                let count = count as usize;
                let mut array = PhpArray::with_capacity(count.min(MAX_PREALLOC));
                for _ in 0..count {
                    let elem_tag = self.skip_attributes(stream).await?;
                    let elem = match self.read_direct_float(stream, elem_tag).await? {
                        DirectReply::Value(v) | DirectReply::Okay(v) => v,
                        DirectReply::ServerError(_) => Value::Bool(false),
                    };
                    array
                        .push(elem)
                        .map_err(|e| ClientError::Message(e.to_string()))?;
                }
                Ok(DirectReply::Value(Value::from(array)))
            }
            b'-' => {
                let (start, end) = self.read_line_span(stream).await?;
                let msg = String::from_utf8_lossy(&self.buf[start + 1..end]).into_owned();
                self.reset_if_drained();
                Ok(DirectReply::ServerError(msg))
            }
            _ => {
                let resp = self.read_resp_value(stream).await?;
                match resp {
                    RespValue::ServerError(msg) => Ok(DirectReply::ServerError(msg)),
                    RespValue::Nil | RespValue::Boolean(false) => {
                        Ok(DirectReply::Value(Value::Bool(false)))
                    }
                    other => {
                        let items = crate::reply::items(other);
                        let mut array = PhpArray::with_capacity(items.len());
                        for item in items {
                            array
                                .push(crate::reply::float_value(item))
                                .map_err(|e| ClientError::Message(e.to_string()))?;
                        }
                        Ok(DirectReply::Value(Value::from(array)))
                    }
                }
            }
        }
    }

    /// Reads an associative pair reply (`HGETALL`, `HRANDFIELD WITHVALUES`, etc.)
    /// directly from `read_buf` into a pre-sized `PhpArray` map with zero
    /// intermediate `Vec<RespValue>` or per-field `Vec<u8>`.
    async fn read_direct_pairs<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        tag: u8,
        literal: bool,
    ) -> ClientResult<DirectReply> {
        match tag {
            b'*' => {
                let (start, end) = self.read_line_span(stream).await?;
                let count = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if count < 0 {
                    return Ok(DirectReply::Value(Value::Bool(false)));
                }
                if count == 0 {
                    return Ok(DirectReply::Value(Value::from(PhpArray::new())));
                }
                let count = count as usize;
                let first_tag = self.skip_attributes(stream).await?;
                if first_tag == b'*' {
                    // Nested RESP3 pair array: `[[k, v], ...]`.
                    let mut map = PhpArray::with_map_capacity(count.min(MAX_PREALLOC));
                    for idx in 0..count {
                        let pair_tag = if idx == 0 {
                            first_tag
                        } else {
                            self.skip_attributes(stream).await?
                        };
                        let pair = self.read_resp_value_with_tag(stream, pair_tag).await?;
                        let mut iter = crate::reply::items(pair).into_iter();
                        let k = iter.next().unwrap_or(RespValue::Nil);
                        let v = iter.next().unwrap_or(RespValue::Nil);
                        let opts = ReplyOptions {
                            reply_literal: literal,
                            ..ReplyOptions::default()
                        };
                        let val = match v {
                            RespValue::BulkString(b) => crate::reply::bulk_string(b),
                            other => crate::reply::raw::convert(other, &opts)
                                .map_err(|e| ClientError::Message(format!("{e:?}")))?,
                        };
                        map.insert(crate::reply::key_from_bytes(crate::reply::bytes(k)), val);
                    }
                    return Ok(DirectReply::Value(Value::from(map)));
                }
                // Hot path: flat RESP2 `[k1, v1, k2, v2, ...]`.
                let pair_count = count.div_ceil(2);
                let mut map = PhpArray::with_map_capacity(pair_count.min(MAX_PREALLOC));
                let mut remaining = count;
                let mut pending_first = Some(first_tag);
                while remaining > 0 {
                    let k_tag = match pending_first.take() {
                        Some(t) => t,
                        None => self.skip_attributes(stream).await?,
                    };
                    let key = self.read_direct_key(stream, k_tag).await?;
                    remaining -= 1;
                    let val = if remaining > 0 {
                        remaining -= 1;
                        let v_tag = self.skip_attributes(stream).await?;
                        match self.read_direct_value(stream, v_tag, literal).await? {
                            DirectReply::Value(v) | DirectReply::Okay(v) => v,
                            DirectReply::ServerError(_) => Value::Bool(false),
                        }
                    } else {
                        Value::Bool(false)
                    };
                    map.insert(key, val);
                }
                Ok(DirectReply::Value(Value::from(map)))
            }
            b'%' => {
                let (start, end) = self.read_line_span(stream).await?;
                let count = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if count < 0 {
                    return Ok(DirectReply::Value(Value::Bool(false)));
                }
                let count = count as usize;
                let mut map = PhpArray::with_map_capacity(count.min(MAX_PREALLOC));
                for _ in 0..count {
                    let k_tag = self.skip_attributes(stream).await?;
                    let key = self.read_direct_key(stream, k_tag).await?;
                    let v_tag = self.skip_attributes(stream).await?;
                    let val = match self.read_direct_value(stream, v_tag, literal).await? {
                        DirectReply::Value(v) | DirectReply::Okay(v) => v,
                        DirectReply::ServerError(_) => Value::Bool(false),
                    };
                    map.insert(key, val);
                }
                Ok(DirectReply::Value(Value::from(map)))
            }
            b'-' => {
                let (start, end) = self.read_line_span(stream).await?;
                let msg = String::from_utf8_lossy(&self.buf[start + 1..end]).into_owned();
                self.reset_if_drained();
                Ok(DirectReply::ServerError(msg))
            }
            b'_' => {
                let _ = self.read_line_span(stream).await?;
                self.reset_if_drained();
                Ok(DirectReply::Value(Value::Bool(false)))
            }
            b'$' => {
                let (start, end) = self.read_line_span(stream).await?;
                let len = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if len < 0 {
                    Ok(DirectReply::Value(Value::Bool(false)))
                } else {
                    let _ = self.read_bulk_vec(stream, len as usize).await?;
                    Ok(DirectReply::Value(Value::from(PhpArray::new())))
                }
            }
            _ => {
                let resp = self.read_resp_value(stream).await?;
                match resp {
                    RespValue::ServerError(msg) => Ok(DirectReply::ServerError(msg)),
                    RespValue::Nil | RespValue::Boolean(false) => {
                        Ok(DirectReply::Value(Value::Bool(false)))
                    }
                    _ => Ok(DirectReply::Value(Value::from(PhpArray::new()))),
                }
            }
        }
    }

    #[inline]
    async fn read_direct_key<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        tag: u8,
    ) -> ClientResult<ArrayKey> {
        if tag == b'$' {
            let (start, end) = self.read_line_span(stream).await?;
            let len = parse_i64(&self.buf[start + 1..end])?;
            self.reset_if_drained();
            if len < 0 {
                return Ok(ArrayKey::interned(b""));
            }
            return self.read_bulk_key(stream, len as usize).await;
        }
        if tag == b':' {
            let (start, end) = self.read_line_span(stream).await?;
            let n = parse_i64(&self.buf[start + 1..end])?;
            self.reset_if_drained();
            return Ok(ArrayKey::Int(n));
        }
        if tag == b'+' {
            let (start, end) = self.read_line_span(stream).await?;
            let key = key_from_slice(&self.buf[start + 1..end]);
            self.reset_if_drained();
            return Ok(key);
        }
        let resp = self.read_resp_value(stream).await?;
        Ok(crate::reply::key_from_bytes(crate::reply::bytes(resp)))
    }

    /// Helper when `tag` was already peeked (not consumed).
    async fn read_resp_value_with_tag<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
        _tag: u8,
    ) -> ClientResult<RespValue> {
        self.read_resp_value(stream).await
    }

    /// Reads the outer array header of a `MULTI` `EXEC` reply:
    /// returns `Ok(None)` when `EXEC` aborted or returned nil (`*-1`, `$-1`, `_`, `-ERR ...`),
    /// or `Ok(Some(count))` when `*<count>\r\n` was read and `count` element replies follow.
    pub async fn read_exec_header<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
    ) -> ClientResult<Option<usize>> {
        let tag = self.skip_attributes(stream).await?;
        match tag {
            b'*' => {
                let (start, end) = self.read_line_span(stream).await?;
                let count = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if count < 0 {
                    Ok(None)
                } else {
                    Ok(Some(count as usize))
                }
            }
            b'-' => {
                let _ = self.read_line_span(stream).await?;
                self.reset_if_drained();
                Ok(None)
            }
            b'!' => {
                let (start, end) = self.read_line_span(stream).await?;
                let len = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if len >= 0 {
                    let _ = self.read_bulk_vec(stream, len as usize).await?;
                }
                Ok(None)
            }
            b'_' => {
                let _ = self.read_line_span(stream).await?;
                self.reset_if_drained();
                Ok(None)
            }
            b'$' => {
                let (start, end) = self.read_line_span(stream).await?;
                let len = parse_i64(&self.buf[start + 1..end])?;
                self.reset_if_drained();
                if len >= 0 {
                    let _ = self.read_bulk_vec(stream, len as usize).await?;
                }
                Ok(None)
            }
            _ => {
                let _ = self.read_resp_value(stream).await?;
                Ok(None)
            }
        }
    }

    /// Fast `PING` check: returns `true` iff the server replied with a simple string (`+PONG`).
    pub async fn read_ping_ok<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
    ) -> ClientResult<bool> {
        let tag = self.skip_attributes(stream).await?;
        if tag == b'+' {
            let _ = self.read_line_span(stream).await?;
            self.reset_if_drained();
            return Ok(true);
        }
        let resp = self.read_resp_value(stream).await?;
        Ok(matches!(resp, RespValue::SimpleString(_) | RespValue::Okay))
    }

    /// Fast `RESET` reply consumption: succeeds on any non-error RESP reply.
    pub async fn read_reset_ok<S: AsyncRead + Unpin>(
        &mut self,
        stream: &mut S,
    ) -> ClientResult<()> {
        let tag = self.skip_attributes(stream).await?;
        if tag == b'+' {
            let _ = self.read_line_span(stream).await?;
            self.reset_if_drained();
            return Ok(());
        }
        match self.read_resp_value(stream).await? {
            RespValue::ServerError(msg) => Err(ClientError::Message(msg)),
            _ => Ok(()),
        }
    }
}

/// Parses `<signed-i64>\r\n` starting at `buf[*p]`, advancing `*p` past `\r\n`.
/// Returns `Ok(Some(n))` on success, `Ok(None)` if incomplete (`NeedMore`),
/// or `Err(())` if malformed (triggers fallback/error path).
#[inline(always)]
fn scan_i64_crlf(buf: &[u8], p: &mut usize) -> Result<Option<i64>, ()> {
    let mut i = *p;
    let len = buf.len();
    if i >= len {
        return Ok(None);
    }
    let first = buf[i];
    // Ultra-fast common path: non-negative decimal integer (lengths, counters).
    if first.is_ascii_digit() {
        let mut acc = u64::from(first - b'0');
        i += 1;
        while i < len {
            let b = buf[i];
            if b == b'\r' {
                if i + 1 >= len {
                    return Ok(None);
                }
                if buf[i + 1] != b'\n' {
                    return Err(());
                }
                if acc > i64::MAX as u64 {
                    return Err(());
                }
                *p = i + 2;
                return Ok(Some(acc as i64));
            }
            let d = b.wrapping_sub(b'0');
            if d > 9 {
                return Err(());
            }
            acc = acc
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(d)))
                .ok_or(())?;
            i += 1;
        }
        return Ok(None);
    }
    if first == b'-' {
        i += 1;
        if i >= len {
            return Ok(None);
        }
        // Very common `$-1\r\n` / `*-1\r\n` fast check.
        if buf[i] == b'1' && i + 2 < len && buf[i + 1] == b'\r' && buf[i + 2] == b'\n' {
            *p = i + 3;
            return Ok(Some(-1));
        }
        let start = i;
        let mut acc: u64 = 0;
        while i < len {
            let b = buf[i];
            if b == b'\r' {
                if i == start {
                    return Err(());
                }
                if i + 1 >= len {
                    return Ok(None);
                }
                if buf[i + 1] != b'\n' {
                    return Err(());
                }
                if acc > i64::MIN.unsigned_abs() {
                    return Err(());
                }
                *p = i + 2;
                return Ok(Some((acc as i64).wrapping_neg()));
            }
            let d = b.wrapping_sub(b'0');
            if d > 9 {
                return Err(());
            }
            acc = acc
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(d)))
                .ok_or(())?;
            i += 1;
        }
        return Ok(None);
    }
    Err(())
}

/// Scans until `\r\n` starting at `buf[*p]`, returning `Some(&buf[start..cr])`
/// and advancing `*p` past `\r\n`. Returns `None` if incomplete.
#[inline(always)]
fn scan_line_crlf<'a>(buf: &'a [u8], p: &mut usize) -> Option<&'a [u8]> {
    let start = *p;
    let rest = &buf[start..];
    // Fast short-line check (covers `+OK\r\n`, `+PONG\r\n`, `+QUEUED\r\n`, `+string\r\n`).
    let mut i = 0;
    let short_limit = rest.len().min(16);
    while i < short_limit {
        if rest[i] == b'\r' {
            if i + 1 < rest.len() {
                if rest[i + 1] == b'\n' {
                    *p = start + i + 2;
                    return Some(&rest[..i]);
                }
            } else {
                return None;
            }
        }
        i += 1;
    }
    let mut offset = i;
    while offset < rest.len() {
        let rel = memchr::memchr(b'\r', &rest[offset..])?;
        let cr = offset + rel;
        if cr + 1 >= rest.len() {
            return None;
        }
        if rest[cr + 1] == b'\n' {
            *p = start + cr + 2;
            return Some(&rest[..cr]);
        }
        offset = cr + 1;
    }
    None
}

/// Scans one bulk string payload slice given `buf[*p - 1] == b'$'`.
/// Returns `Ok(Some(Some(slice)))` for a bulk string, `Ok(Some(None))` for `$-1`,
/// `Ok(None)` if `NeedMore`, or `Err(())` for fallback/malformed/large.
#[inline(always)]
fn scan_bulk_slice<'a>(buf: &'a [u8], p: &mut usize) -> Result<Option<Option<&'a [u8]>>, ()> {
    let Some(len) = scan_i64_crlf(buf, p)? else {
        return Ok(None);
    };
    if len < 0 {
        return Ok(Some(None));
    }
    let len = len as usize;
    if len > LARGE_BULK_THRESHOLD {
        return Err(());
    }
    let start = *p;
    let end = start.checked_add(len).ok_or(())?;
    let after = end.checked_add(2).ok_or(())?;
    if after > buf.len() {
        return Ok(None);
    }
    if buf[end] != b'\r' || buf[end + 1] != b'\n' {
        return Err(());
    }
    *p = after;
    Ok(Some(Some(&buf[start..end])))
}

#[inline(always)]
fn try_decode_value_sync(buf: &[u8], p: &mut usize, literal: bool) -> TryDecode {
    if *p >= buf.len() {
        return TryDecode::NeedMore;
    }
    let tag = buf[*p];
    if tag == b'$' {
        *p += 1;
        return match scan_bulk_slice(buf, p) {
            Ok(Some(Some(slice))) => TryDecode::Ready(DirectReply::Value(Value::from_bytes(slice))),
            Ok(Some(None)) => TryDecode::Ready(DirectReply::Value(Value::Bool(false))),
            Ok(None) => TryDecode::NeedMore,
            Err(()) => TryDecode::Fallback,
        };
    }
    try_decode_raw_sync(buf, p, literal)
}

#[inline(always)]
fn try_decode_raw_sync(buf: &[u8], p: &mut usize, literal: bool) -> TryDecode {
    if *p >= buf.len() {
        return TryDecode::NeedMore;
    }
    let tag = buf[*p];
    *p += 1;
    match tag {
        b'+' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            let is_ok = line == b"OK";
            let val = if literal {
                if is_ok {
                    Value::from("OK")
                } else {
                    Value::from_bytes(line)
                }
            } else {
                Value::Bool(true)
            };
            TryDecode::Ready(if is_ok {
                DirectReply::Okay(val)
            } else {
                DirectReply::Value(val)
            })
        }
        b':' => match scan_i64_crlf(buf, p) {
            Ok(Some(n)) => TryDecode::Ready(DirectReply::Value(Value::Int(n))),
            Ok(None) => TryDecode::NeedMore,
            Err(()) => TryDecode::Fallback,
        },
        b'$' => match scan_bulk_slice(buf, p) {
            Ok(Some(Some(slice))) => TryDecode::Ready(DirectReply::Value(Value::from_bytes(slice))),
            Ok(Some(None)) => TryDecode::Ready(DirectReply::Value(Value::Bool(false))),
            Ok(None) => TryDecode::NeedMore,
            Err(()) => TryDecode::Fallback,
        },
        b'-' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            TryDecode::Ready(DirectReply::ServerError(
                String::from_utf8_lossy(line).into_owned(),
            ))
        }
        b'_' => {
            if scan_line_crlf(buf, p).is_none() {
                return TryDecode::NeedMore;
            }
            TryDecode::Ready(DirectReply::Value(Value::Bool(false)))
        }
        b'#' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            match line {
                b"t" => TryDecode::Ready(DirectReply::Value(Value::Bool(true))),
                b"f" => TryDecode::Ready(DirectReply::Value(Value::Bool(false))),
                _ => TryDecode::Fallback,
            }
        }
        _ => TryDecode::Fallback,
    }
}

fn try_decode_bool_sync(buf: &[u8], p: &mut usize) -> TryDecode {
    if *p >= buf.len() {
        return TryDecode::NeedMore;
    }
    let tag = buf[*p];
    *p += 1;
    match tag {
        b':' => match scan_i64_crlf(buf, p) {
            Ok(Some(n)) => TryDecode::Ready(DirectReply::Value(Value::Bool(n != 0))),
            Ok(None) => TryDecode::NeedMore,
            Err(()) => TryDecode::Fallback,
        },
        b'+' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            if line == b"OK" {
                TryDecode::Ready(DirectReply::Okay(Value::Bool(true)))
            } else {
                TryDecode::Ready(DirectReply::Value(Value::Bool(false)))
            }
        }
        b'-' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            TryDecode::Ready(DirectReply::ServerError(
                String::from_utf8_lossy(line).into_owned(),
            ))
        }
        _ => TryDecode::Fallback,
    }
}

fn try_decode_float_sync(buf: &[u8], p: &mut usize) -> TryDecode {
    if *p >= buf.len() {
        return TryDecode::NeedMore;
    }
    let tag = buf[*p];
    *p += 1;
    match tag {
        b'$' => match scan_bulk_slice(buf, p) {
            Ok(Some(Some(slice))) => {
                TryDecode::Ready(DirectReply::Value(Value::Float(parse_f64_lossy(slice))))
            }
            Ok(Some(None)) => TryDecode::Ready(DirectReply::Value(Value::Bool(false))),
            Ok(None) => TryDecode::NeedMore,
            Err(()) => TryDecode::Fallback,
        },
        b':' => match scan_i64_crlf(buf, p) {
            Ok(Some(n)) => TryDecode::Ready(DirectReply::Value(Value::Float(n as f64))),
            Ok(None) => TryDecode::NeedMore,
            Err(()) => TryDecode::Fallback,
        },
        b'-' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            TryDecode::Ready(DirectReply::ServerError(
                String::from_utf8_lossy(line).into_owned(),
            ))
        }
        _ => TryDecode::Fallback,
    }
}

fn try_decode_type_sync(buf: &[u8], p: &mut usize) -> TryDecode {
    if *p >= buf.len() {
        return TryDecode::NeedMore;
    }
    let tag = buf[*p];
    *p += 1;
    match tag {
        b'+' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            let code = match line {
                b"string" => 1,
                b"set" => 2,
                b"list" => 3,
                b"zset" => 4,
                b"hash" => 5,
                b"stream" => 6,
                b"vectorset" => 7,
                _ => 0,
            };
            TryDecode::Ready(DirectReply::Value(Value::Int(code)))
        }
        b'-' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            TryDecode::Ready(DirectReply::ServerError(
                String::from_utf8_lossy(line).into_owned(),
            ))
        }
        _ => TryDecode::Fallback,
    }
}

fn try_decode_values_sync(buf: &[u8], p: &mut usize, literal: bool) -> TryDecode {
    if *p >= buf.len() {
        return TryDecode::NeedMore;
    }
    let tag = buf[*p];
    *p += 1;
    match tag {
        b'*' | b'~' => {
            let count = match scan_i64_crlf(buf, p) {
                Ok(Some(n)) => n,
                Ok(None) => return TryDecode::NeedMore,
                Err(()) => return TryDecode::Fallback,
            };
            if count <= 0 {
                return TryDecode::Ready(DirectReply::Value(Value::from(PhpArray::new())));
            }
            let count = count as usize;
            let mut array = PhpArray::with_capacity(count.min(MAX_PREALLOC));
            for _ in 0..count {
                match try_decode_value_sync(buf, p, literal) {
                    TryDecode::Ready(DirectReply::Value(v) | DirectReply::Okay(v)) => {
                        if array.push(v).is_err() {
                            return TryDecode::Fallback;
                        }
                    }
                    TryDecode::Ready(DirectReply::ServerError(_)) => {
                        if array.push(Value::Bool(false)).is_err() {
                            return TryDecode::Fallback;
                        }
                    }
                    TryDecode::NeedMore => return TryDecode::NeedMore,
                    TryDecode::Fallback => return TryDecode::Fallback,
                }
            }
            TryDecode::Ready(DirectReply::Value(Value::from(array)))
        }
        b'-' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            TryDecode::Ready(DirectReply::ServerError(
                String::from_utf8_lossy(line).into_owned(),
            ))
        }
        b'_' => {
            if scan_line_crlf(buf, p).is_none() {
                return TryDecode::NeedMore;
            }
            TryDecode::Ready(DirectReply::Value(Value::from(PhpArray::new())))
        }
        _ => TryDecode::Fallback,
    }
}

fn try_decode_floats_sync(buf: &[u8], p: &mut usize) -> TryDecode {
    if *p >= buf.len() {
        return TryDecode::NeedMore;
    }
    let tag = buf[*p];
    *p += 1;
    match tag {
        b'*' | b'~' => {
            let count = match scan_i64_crlf(buf, p) {
                Ok(Some(n)) => n,
                Ok(None) => return TryDecode::NeedMore,
                Err(()) => return TryDecode::Fallback,
            };
            if count < 0 {
                return TryDecode::Ready(DirectReply::Value(Value::Bool(false)));
            }
            let count = count as usize;
            let mut array = PhpArray::with_capacity(count.min(MAX_PREALLOC));
            for _ in 0..count {
                match try_decode_float_sync(buf, p) {
                    TryDecode::Ready(DirectReply::Value(v) | DirectReply::Okay(v)) => {
                        if array.push(v).is_err() {
                            return TryDecode::Fallback;
                        }
                    }
                    TryDecode::Ready(DirectReply::ServerError(_)) => {
                        if array.push(Value::Bool(false)).is_err() {
                            return TryDecode::Fallback;
                        }
                    }
                    TryDecode::NeedMore => return TryDecode::NeedMore,
                    TryDecode::Fallback => return TryDecode::Fallback,
                }
            }
            TryDecode::Ready(DirectReply::Value(Value::from(array)))
        }
        b'-' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            TryDecode::Ready(DirectReply::ServerError(
                String::from_utf8_lossy(line).into_owned(),
            ))
        }
        _ => TryDecode::Fallback,
    }
}

fn try_decode_pairs_sync(buf: &[u8], p: &mut usize, literal: bool) -> TryDecode {
    if *p >= buf.len() {
        return TryDecode::NeedMore;
    }
    let tag = buf[*p];
    *p += 1;
    match tag {
        b'*' => {
            let count = match scan_i64_crlf(buf, p) {
                Ok(Some(n)) => n,
                Ok(None) => return TryDecode::NeedMore,
                Err(()) => return TryDecode::Fallback,
            };
            if count < 0 {
                return TryDecode::Ready(DirectReply::Value(Value::Bool(false)));
            }
            if count == 0 {
                return TryDecode::Ready(DirectReply::Value(Value::from(PhpArray::new())));
            }
            if *p >= buf.len() {
                return TryDecode::NeedMore;
            }
            if buf[*p] == b'*' || buf[*p] == b'|' {
                return TryDecode::Fallback;
            }
            let count = count as usize;
            let pair_count = count.div_ceil(2);
            let mut map = PhpArray::with_map_capacity(pair_count.min(MAX_PREALLOC));
            let mut remaining = count;
            while remaining > 0 {
                if *p >= buf.len() {
                    return TryDecode::NeedMore;
                }
                let key = match buf[*p] {
                    b'$' => {
                        *p += 1;
                        match scan_bulk_slice(buf, p) {
                            Ok(Some(Some(slice))) => key_from_slice(slice),
                            Ok(Some(None)) => ArrayKey::interned(b""),
                            Ok(None) => return TryDecode::NeedMore,
                            Err(()) => return TryDecode::Fallback,
                        }
                    }
                    b':' => {
                        *p += 1;
                        match scan_i64_crlf(buf, p) {
                            Ok(Some(n)) => ArrayKey::Int(n),
                            Ok(None) => return TryDecode::NeedMore,
                            Err(()) => return TryDecode::Fallback,
                        }
                    }
                    b'+' => {
                        *p += 1;
                        let Some(line) = scan_line_crlf(buf, p) else {
                            return TryDecode::NeedMore;
                        };
                        key_from_slice(line)
                    }
                    _ => return TryDecode::Fallback,
                };
                remaining -= 1;
                let val = if remaining > 0 {
                    remaining -= 1;
                    match try_decode_value_sync(buf, p, literal) {
                        TryDecode::Ready(DirectReply::Value(v) | DirectReply::Okay(v)) => v,
                        TryDecode::Ready(DirectReply::ServerError(_)) => Value::Bool(false),
                        TryDecode::NeedMore => return TryDecode::NeedMore,
                        TryDecode::Fallback => return TryDecode::Fallback,
                    }
                } else {
                    Value::Bool(false)
                };
                map.insert(key, val);
            }
            TryDecode::Ready(DirectReply::Value(Value::from(map)))
        }
        b'-' => {
            let Some(line) = scan_line_crlf(buf, p) else {
                return TryDecode::NeedMore;
            };
            TryDecode::Ready(DirectReply::ServerError(
                String::from_utf8_lossy(line).into_owned(),
            ))
        }
        b'_' => {
            if scan_line_crlf(buf, p).is_none() {
                return TryDecode::NeedMore;
            }
            TryDecode::Ready(DirectReply::Value(Value::Bool(false)))
        }
        _ => TryDecode::Fallback,
    }
}

/// Whether `shape` and `options` can be decoded directly from `ReadBuf` into a
/// PHP `Value` without running any async PHP callback or building `RespValue`.
#[inline]
pub fn can_decode_direct(shape: Shape, options: &ReplyOptions) -> bool {
    matches!(options.serializer, Serializer::None)
        && matches!(
            shape,
            Shape::Raw
                | Shape::Literal
                | Shape::Value
                | Shape::Bool
                | Shape::Float
                | Shape::Type
                | Shape::Values
                | Shape::Floats
                | Shape::Pairs
                | Shape::RawPairs
        )
}

/// Converts a borrowed byte slice to a normalized PHP `ArrayKey` with zero extra
/// allocations for short non-numeric keys (`<= 38` bytes inline in `PhpString`).
#[inline]
pub fn key_from_slice(bytes: &[u8]) -> ArrayKey {
    if bytes.len() <= 1 {
        return ArrayKey::interned(bytes);
    }
    let first = bytes[0];
    if !first.is_ascii_digit() && first != b'-' {
        ArrayKey::str(PhpString::from(bytes))
    } else {
        ArrayKey::from_string(PhpString::from(bytes))
    }
}

/// Hand-rolled ASCII signed 64-bit integer parser (zero UTF-8 validation overhead).
#[inline]
pub fn parse_i64(bytes: &[u8]) -> ClientResult<i64> {
    let (&first, rest) = bytes
        .split_first()
        .ok_or_else(|| protocol_error("Empty RESP integer"))?;
    let (neg, digits) = if first == b'-' {
        (true, rest)
    } else if first == b'+' {
        (false, rest)
    } else {
        (false, bytes)
    };
    if digits.is_empty() {
        return Err(protocol_error("Invalid RESP integer"));
    }
    let mut acc: u64 = 0;
    for &b in digits {
        let d = b.wrapping_sub(b'0');
        if d > 9 {
            return Err(protocol_error("Invalid RESP integer digit"));
        }
        acc = acc
            .checked_mul(10)
            .and_then(|v| v.checked_add(u64::from(d)))
            .ok_or_else(|| protocol_error("RESP integer overflow"))?;
    }
    if neg {
        if acc > i64::MIN.unsigned_abs() {
            return Err(protocol_error("RESP integer underflow"));
        }
        Ok((acc as i64).wrapping_neg())
    } else if acc > i64::MAX as u64 {
        Err(protocol_error("RESP integer overflow"))
    } else {
        Ok(acc as i64)
    }
}

fn parse_f64(bytes: &[u8]) -> ClientResult<f64> {
    match bytes {
        b"inf" | b"+inf" => return Ok(f64::INFINITY),
        b"-inf" => return Ok(f64::NEG_INFINITY),
        b"nan" => return Ok(f64::NAN),
        _ => (),
    }
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .ok_or_else(|| protocol_error("Invalid RESP float"))
}

fn parse_f64_lossy(bytes: &[u8]) -> f64 {
    match bytes {
        b"inf" | b"+inf" => f64::INFINITY,
        b"-inf" => f64::NEG_INFINITY,
        b"nan" => f64::NAN,
        _ => std::str::from_utf8(bytes)
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0),
    }
}

fn protocol_error(message: impl Into<String>) -> ClientError {
    ClientError::Io(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        message.into(),
    ))
}

#[inline]
async fn read_once<S: AsyncRead + Unpin>(stream: &mut S, dst: &mut [u8]) -> std::io::Result<usize> {
    poll_fn(|cx| {
        let mut buf = TokioReadBuf::new(dst);
        match Pin::new(&mut *stream).poll_read(cx, &mut buf) {
            std::task::Poll::Pending => std::task::Poll::Pending,
            std::task::Poll::Ready(Ok(())) => std::task::Poll::Ready(Ok(buf.filled().len())),
            std::task::Poll::Ready(Err(e)) => std::task::Poll::Ready(Err(e)),
        }
    })
    .await
}

/// Writes every byte of `data` to `stream` and flushes (flush is a no-op for TCP/Unix,
/// and drains TLS buffers for `TlsStream`).
#[inline]
pub async fn write_all_and_flush<S: AsyncWrite + Unpin>(
    stream: &mut S,
    mut data: &[u8],
    needs_flush: bool,
) -> ClientResult<()> {
    while !data.is_empty() {
        let n = poll_fn(|cx| Pin::new(&mut *stream).poll_write(cx, data)).await?;
        if n == 0 {
            return Err(ClientError::Io(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "Failed to write RESP command to socket",
            )));
        }
        data = &data[n..];
    }
    if needs_flush {
        poll_fn(|cx| Pin::new(&mut *stream).poll_flush(cx)).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::task::{Context, Poll};

    /// Wraps a byte slice and returns at most `chunk` bytes per `poll_read`
    /// to test fragmented TCP reads across every RESP boundary.
    struct ChunkedReader<'a> {
        data: Cursor<&'a [u8]>,
        chunk: usize,
    }

    impl AsyncRead for ChunkedReader<'_> {
        fn poll_read(
            mut self: Pin<&mut Self>,
            _cx: &mut Context<'_>,
            buf: &mut TokioReadBuf<'_>,
        ) -> Poll<std::io::Result<()>> {
            let pos = self.data.position() as usize;
            let slice = *self.data.get_ref();
            let rem = &slice[pos..];
            let take = rem.len().min(self.chunk).min(buf.remaining());
            buf.put_slice(&rem[..take]);
            self.data.set_position((pos + take) as u64);
            Poll::Ready(Ok(()))
        }
    }

    #[test]
    fn short_command_stays_inline_and_spills_without_changing_binary_arguments() {
        let mut cmd = WireCmd::new("BRPOP");
        cmd.arg_pair(b"ns:", b"a\0b").arg(1_i64);
        assert!(!cmd.body.spilled());
        let mut wire = Vec::new();
        cmd.write_into(&mut wire);
        assert_eq!(wire, b"*3\r\n$5\r\nBRPOP\r\n$6\r\nns:a\0b\r\n$1\r\n1\r\n");
        cmd.arg_bytes(&[0xff; 128]);
        assert!(cmd.body.spilled());
        wire.clear();
        cmd.write_into(&mut wire);
        assert!(wire.starts_with(b"*4\r\n$5\r\nBRPOP\r\n$6\r\nns:a\0b\r\n$1\r\n1\r\n$128\r\n"));
        assert!(wire.ends_with(&[&[0xff; 128][..], b"\r\n"].concat()));
    }

    #[tokio::test]
    async fn fragmented_reads_decode_all_resp_types() {
        let wire = concat!(
            "+OK\r\n",
            "+PONG\r\n",
            ":42\r\n",
            ":-9223372036854775808\r\n",
            "$-1\r\n",
            "$5\r\nhe\rlo\r\n",
            "-ERR bad\r\n",
            "*2\r\n$1\r\na\r\n$1\r\nb\r\n",
            "_\r\n",
            "#t\r\n",
            ",3.5\r\n",
            "%1\r\n$1\r\nk\r\n$1\r\nv\r\n",
            "|1\r\n$1\r\na\r\n:1\r\n:99\r\n",
        );
        for chunk in [1, 2, 3, 7, 64] {
            let mut reader = ChunkedReader {
                data: Cursor::new(wire.as_bytes()),
                chunk,
            };
            let mut buf = ReadBuf::new();
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Okay
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::SimpleString(s) if s == "PONG"
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Int(42)
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Int(i64::MIN)
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Nil
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::BulkString(b) if b == b"he\rlo"
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::ServerError(e) if e == "ERR bad"
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Array(v) if v.len() == 2
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Nil
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Boolean(true)
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Double(d) if (d - 3.5).abs() < 1e-12
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Map(m) if m.len() == 1
            ));
            assert!(matches!(
                buf.read_resp_value(&mut reader).await.unwrap(),
                RespValue::Int(99)
            ));
        }
    }

    #[test]
    fn prefixed_bulk_lengths_match_at_decimal_boundaries() {
        for len in [0, 1, 9, 10, 11, 99, 100, 999, 1000, 4096] {
            let bytes = vec![0xff; len];
            let (prefix, key) = bytes.split_at(len / 2);
            let mut wire = Vec::new();
            write_bulk_pair(&mut wire, prefix, key);
            assert_eq!(
                wire,
                [format!("${len}\r\n").as_bytes(), &bytes, b"\r\n"].concat()
            );
        }
    }

    #[tokio::test]
    async fn fragmented_direct_arrays_leave_the_next_reply_intact() {
        let data = b"*4\r\n$3\r\na\0b\r\n$-1\r\n$0\r\n\r\n:42\r\n+OK\r\n";
        let options = ReplyOptions::default();
        for chunk in 1..=data.len() {
            let mut reader = ChunkedReader {
                data: Cursor::new(data),
                chunk,
            };
            let mut buf = ReadBuf::new();
            let DirectReply::Value(Value::Array(arr)) = buf
                .read_direct(&mut reader, Shape::Values, &options)
                .await
                .unwrap()
            else {
                panic!("expected array")
            };
            assert_eq!(arr.len(), 4);
            assert_eq!(
                arr.get(&ArrayKey::Int(0)).and_then(Value::as_str_bytes),
                Some(b"a\0b".as_slice())
            );
            assert_eq!(arr.get(&ArrayKey::Int(1)), Some(&Value::Bool(false)));
            assert_eq!(
                arr.get(&ArrayKey::Int(2)).and_then(Value::as_str_bytes),
                Some(b"".as_slice())
            );
            assert_eq!(arr.get(&ArrayKey::Int(3)), Some(&Value::Int(42)));
            assert!(matches!(
                buf.read_direct(&mut reader, Shape::Raw, &options)
                    .await
                    .unwrap(),
                DirectReply::Okay(_)
            ));
        }
    }

    #[tokio::test]
    async fn direct_decode_hgetall_and_mget() {
        let hgetall = b"*4\r\n$2\r\nf0\r\n$3\r\nval\r\n$2\r\n12\r\n$1\r\nx\r\n";
        let mut reader = ChunkedReader {
            data: Cursor::new(hgetall),
            chunk: 5,
        };
        let mut buf = ReadBuf::new();
        let DirectReply::Value(Value::Array(arr)) = buf
            .read_direct(&mut reader, Shape::Pairs, &ReplyOptions::default())
            .await
            .unwrap()
        else {
            panic!("expected array");
        };
        assert_eq!(arr.len(), 2);
        assert_eq!(
            arr.get(&ArrayKey::str("f0")).and_then(Value::as_str_bytes),
            Some(b"val".as_slice())
        );
        assert_eq!(
            arr.get(&ArrayKey::Int(12)).and_then(Value::as_str_bytes),
            Some(b"x".as_slice())
        );
    }
}
