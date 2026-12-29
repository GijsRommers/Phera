use std::{
    io::{self, SeekFrom},
    path::Path,
    time::Duration,
};

use bytes::Bytes;
use futures_util::TryStreamExt;
use http::{HeaderMap, Method, StatusCode, header::CONTENT_LENGTH};
use http_body_util::{BodyExt, Full, StreamBody};
use hyper::body::{Frame, Incoming};
use sha2::{Digest, Sha256};
use tempfile::{NamedTempFile, TempPath};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
    task::spawn_blocking,
    time::{sleep, timeout},
};
use tokio_util::io::ReaderStream;

use crate::{
    Error, Result,
    config::Config,
    connector::{self, Body},
    sign::{self, Request},
    xml,
};

#[derive(Default)]
pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
    pub size: u64,
    pending: Option<TempPath>,
}

impl Reply {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name)?.to_str().ok()
    }
    pub fn failure(&self) -> Error {
        let xml = xml::parse(&self.body).ok();
        let field = |key: &str| xml.as_ref().and_then(|root| root.field(key));
        Error {
            status: self.status.as_u16(),
            code: field("Code").unwrap_or("HttpError").into(),
            message: field("Message")
                .or_else(|| self.status.canonical_reason())
                .unwrap_or("S3 request failed")
                .into(),
            id: field("RequestId")
                .or_else(|| self.header("x-amz-request-id"))
                .unwrap_or_default()
                .into(),
        }
    }
}

/// A file range is replayable without holding a part or the object in memory.
pub enum Payload<'a> {
    Bytes(Bytes),
    File {
        path: &'a Path,
        offset: u64,
        len: u64,
    },
}

impl Payload<'_> {
    pub fn empty() -> Self {
        Self::Bytes(Bytes::new())
    }

    async fn prepare(&self) -> Result<(Body, String, u64)> {
        match self {
            Self::Bytes(b) => Ok((
                Full::new(b.clone())
                    .map_err(|never| match never {})
                    .boxed_unsync(),
                sign::hash(b),
                b.len() as u64,
            )),
            Self::File { path, offset, len } => {
                let mut file = File::open(path).await?;
                file.seek(SeekFrom::Start(*offset)).await?;
                let mut digest = Sha256::new();
                let mut buf = vec![0; 64 * 1024];
                let mut left = *len;
                while left > 0 {
                    let n = left.min(buf.len() as u64) as usize;
                    file.read_exact(&mut buf[..n]).await?;
                    digest.update(&buf[..n]);
                    left -= n as u64;
                }
                file.seek(SeekFrom::Start(*offset)).await?;
                let stream =
                    ReaderStream::with_capacity(file.take(*len), 64 * 1024).map_ok(Frame::data);
                Ok((
                    StreamBody::new(stream).boxed_unsync(),
                    sign::hex(&digest.finalize()),
                    *len,
                ))
            }
        }
    }
}

pub struct Session<'a> {
    pub config: &'a Config,
    pub remaining: usize,
}

impl Session<'_> {
    pub async fn send(
        &self,
        req: &Request,
        payload: Payload<'_>,
        dest: Option<&Path>,
    ) -> Result<Reply> {
        for attempt in 0..=self.config.retries {
            let result = timeout(self.config.timeout, self.exchange(req, &payload, dest))
                .await
                .unwrap_or_else(|_| Err(Error::new("Timeout", "S3 request timed out")));
            match result {
                Ok(mut reply) => {
                    if let (Some(tmp), Some(path)) = (reply.pending.take(), dest) {
                        // A blocking rename cannot be cancelled. Commit outside
                        // the retry timer so two attempts never race to publish.
                        let path = path.to_owned();
                        spawn_blocking(move || tmp.persist(path).map_err(|e| e.error))
                            .await
                            .map_err(io::Error::other)??;
                    }
                    return Ok(reply);
                }
                Err(e) if attempt < self.config.retries && e.retryable() => {
                    sleep(Duration::from_millis(50 << attempt.min(5))).await;
                }
                other => return other,
            }
        }
        unreachable!()
    }

    async fn exchange(
        &self,
        req: &Request,
        payload: &Payload<'_>,
        dest: Option<&Path>,
    ) -> Result<Reply> {
        let (body, hash, len) = payload.prepare().await?;
        let (uri, headers) = req.sign(&self.config.credentials, &sign::now(), &hash, None)?;
        let mut request = http::Request::new(body);
        *request.uri_mut() = uri;
        *request.method_mut() = req.method.clone();
        *request.headers_mut() = headers;
        if matches!(req.method, Method::PUT | Method::POST) {
            request.headers_mut().insert(CONTENT_LENGTH, len.into());
        }
        let response = connector::send(request).await.map_err(Error::transport)?;
        let (parts, mut stream) = response.into_parts();
        let mut reply = Reply {
            status: parts.status,
            headers: parts.headers,
            ..Reply::default()
        };
        let length = reply
            .header("content-length")
            .and_then(|s| s.parse::<u64>().ok());
        if req.method == Method::HEAD {
            reply.size = length.unwrap_or_default();
        } else if let Some(path) = dest.filter(|_| reply.status.is_success()) {
            let (size, tmp) = download(path, &mut stream).await?;
            reply.size = size;
            reply.pending = Some(tmp);
        } else {
            let limit = if reply.status.is_success() {
                self.remaining
            } else {
                self.remaining.min(1024 * 1024)
            };
            let too_large = || {
                // Preserve service status for retry decisions, even if the
                // error document is too large to retain.
                if !parts.status.is_success() {
                    return Error {
                        status: parts.status.as_u16(),
                        code: "HttpError".into(),
                        message: parts.status.to_string(),
                        id: reply
                            .headers
                            .get("x-amz-request-id")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default()
                            .into(),
                    };
                }
                Error::new("MemoryLimitExceeded", "S3 response exceeds memory_limit")
            };
            if length.is_some_and(|len| len > limit as u64) {
                return Err(too_large());
            }
            while let Some(frame) = stream.frame().await {
                if let Ok(data) = frame.map_err(Error::transport)?.into_data() {
                    if data.len() > limit.saturating_sub(reply.body.len()) {
                        return Err(too_large());
                    }
                    if reply.body.capacity() - reply.body.len() < data.len() {
                        let desired = (reply.body.len() + data.len())
                            .max(reply.body.capacity().saturating_mul(2))
                            .min(limit);
                        reply
                            .body
                            .try_reserve_exact(desired - reply.body.len())
                            .map_err(|_| too_large())?;
                    }
                    reply.body.extend_from_slice(&data);
                }
            }
            reply.size = reply.body.len() as u64;
        }
        if !reply.status.is_success() {
            return Err(reply.failure());
        }
        Ok(reply)
    }
}

/// A failed or interrupted transfer leaves the previous destination intact.
async fn download(path: &Path, stream: &mut Incoming) -> Result<(u64, TempPath)> {
    let dir = path
        .parent()
        .ok_or_else(|| Error::invalid("Invalid destination path"))?
        .to_owned();
    let (file, tmp) =
        spawn_blocking(move || NamedTempFile::new_in(dir).map(NamedTempFile::into_parts))
            .await
            .map_err(io::Error::other)??;
    let mut file = File::from_std(file);
    let mut size = 0;
    while let Some(frame) = stream.frame().await {
        if let Ok(data) = frame.map_err(Error::transport)?.into_data() {
            file.write_all(&data).await?;
            size += data.len() as u64;
        }
    }
    file.flush().await?;
    drop(file);
    Ok((size, tmp))
}
