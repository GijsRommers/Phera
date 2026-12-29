use std::{
    fmt::Write,
    path::{Path, PathBuf},
};

use base64::{Engine, engine::general_purpose::STANDARD};
use bytes::Bytes;
use http::{HeaderValue, Method, Uri};
use md5::{Digest, Md5};
use phera_extension_api::{
    ArrayKey, Context, PhpArray, Value, WorkingDirectory, args, ini::parse_quantity,
};

use crate::{
    Error, Result,
    config::{Config, Options, utf8},
    sign::{Request, encode},
    transport::{Payload, Reply, Session},
    xml,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Operation {
    Get,
    GetWithMetadata,
    Put,
    PutFile,
    GetToFile,
    Head,
    Exists,
    Delete,
    DeleteMany,
    Copy,
    List,
}

fn array<const N: usize>(items: [(&str, Value); N]) -> Value {
    Value::from(
        items
            .into_iter()
            .map(|(k, v)| (ArrayKey::str(k), v))
            .collect::<PhpArray>(),
    )
}
fn optional(s: Option<&str>) -> Value {
    s.map(Value::from).unwrap_or(Value::Null)
}
fn values(items: Vec<Value>) -> Value {
    let len = items.len();
    Value::from(PhpArray::from_values(items, len))
}

fn budget(ctx: &dyn Context) -> usize {
    let limit = ctx
        .ini_value(b"memory_limit")
        .map(|v| parse_quantity(v.as_bytes()).0)
        .unwrap_or(-1);
    if limit < 0 {
        usize::MAX
    } else {
        limit.saturating_sub(ctx.memory_usage()).max(0) as usize
    }
}

fn local_path(ctx: &mut dyn Context, args: &[Value]) -> Result<PathBuf> {
    let path = utf8(args::bytes(args, 1))?;
    if path.is_empty() || path.contains('\0') {
        return Err(Error::invalid("Invalid local file path"));
    }
    Ok(ctx
        .state()
        .get_or_default::<WorkingDirectory>()
        .resolve(Path::new(path))?)
}

pub async fn invoke(
    ctx: &mut dyn Context,
    config: &Config,
    arguments: &[Value],
    op: Operation,
) -> Result<Value> {
    use Operation::*;
    let index = match op {
        Put | PutFile | GetToFile | Copy => 2,
        _ => 1,
    };
    let empty = PhpArray::new();
    let options = Options(args::array(arguments, index).map_or(&empty, |a| a));
    let bucket = config.bucket(&options)?;
    let session = Session {
        config,
        remaining: budget(ctx),
    };
    let key = utf8(args::bytes(arguments, 0))?;
    let target = match op {
        List | DeleteMany => None,
        Copy => Some(utf8(args::bytes(arguments, 1))?),
        _ => Some(key),
    };
    let url = config.url(&bucket, target)?;
    match op {
        Get | GetWithMetadata | GetToFile | Head | Exists => {
            let head = matches!(op, Head | Exists);
            let mut req = Request::new(if head { Method::HEAD } else { Method::GET }, url);
            req.headers =
                options.headers(&[("range", "range"), ("ifNoneMatch", "if-none-match")])?;
            let dest = (op == GetToFile)
                .then(|| local_path(ctx, arguments))
                .transpose()?;
            let reply = match session.send(&req, Payload::empty(), dest.as_deref()).await {
                Err(e) if head && e.status == 404 => {
                    return Ok(if op == Exists {
                        Value::from(false)
                    } else {
                        Value::Null
                    });
                }
                other => other?,
            };
            match op {
                Exists => Ok(Value::from(true)),
                Get => Ok(Value::from(reply.body)),
                _ => Ok(metadata(reply, op == GetWithMetadata)),
            }
        }
        Put => {
            let mut req = Request::new(Method::PUT, url);
            req.headers = options.write_headers()?;
            let body = Payload::Bytes(Bytes::copy_from_slice(args::bytes(arguments, 1)));
            let reply = session.send(&req, body, None).await?;
            Ok(written(&reply, None))
        }
        PutFile => put_file(&session, url, &local_path(ctx, arguments)?, &options).await,
        Copy => {
            let mut req = Request::new(Method::PUT, url);
            req.headers = options.write_headers()?;
            let source = options.text("sourceBucket")?.unwrap_or(bucket);
            Config::validate_bucket(&source, "sourceBucket")?;
            if key.is_empty() {
                return Err(Error::invalid("Invalid copy source"));
            }
            let path = format!("/{}/{}", encode(&source, false), encode(key, true));
            req.headers
                .insert("x-amz-copy-source", HeaderValue::from_str(&path)?);
            if let Some(value) = options.text("metadataDirective")? {
                req.headers
                    .insert("x-amz-metadata-directive", HeaderValue::from_str(&value)?);
            }
            let reply = session.send(&req, Payload::empty(), None).await?;
            let root = xml::result(&reply, "CopyObjectResult")?;
            Ok(written(&reply, Some(root.required("ETag")?)))
        }
        Delete => {
            session
                .send(&Request::new(Method::DELETE, url), Payload::empty(), None)
                .await?;
            Ok(Value::Null)
        }
        DeleteMany => {
            delete_many(
                &session,
                url,
                args::array(arguments, 0).ok_or_else(|| Error::invalid("Expected keys"))?,
            )
            .await
        }
        List => list(&session, url, key, &options).await,
    }
}

fn metadata(reply: Reply, body: bool) -> Value {
    let mut meta = PhpArray::new();
    for (name, value) in &reply.headers {
        if let Some(key) = name.as_str().strip_prefix("x-amz-meta-") {
            meta.insert(
                ArrayKey::from_string(key.into()),
                Value::from(value.as_bytes()),
            );
        }
    }
    let mut result = PhpArray::new();
    if body {
        result.insert(ArrayKey::str("body"), Value::from(reply.body));
    }
    for (name, header) in [
        ("contentType", "content-type"),
        ("etag", "etag"),
        ("lastModified", "last-modified"),
    ] {
        result.insert(
            ArrayKey::str(name),
            optional(reply.headers.get(header).and_then(|v| v.to_str().ok())),
        );
    }
    result.insert(ArrayKey::str("size"), Value::Int(reply.size as i64));
    result.insert(ArrayKey::str("metadata"), Value::from(meta));
    result.insert(
        ArrayKey::str("status"),
        Value::Int(reply.status.as_u16().into()),
    );
    Value::from(result)
}

fn written(reply: &Reply, etag: Option<&str>) -> Value {
    array([
        ("etag", optional(etag.or_else(|| reply.header("etag")))),
        ("versionId", optional(reply.header("x-amz-version-id"))),
    ])
}

async fn list(
    session: &Session<'_>,
    url: Uri,
    prefix: &str,
    options: &Options<'_>,
) -> Result<Value> {
    let mut req = Request::new(Method::GET, url);
    req.query.push(("list-type", "2".into()));
    if !prefix.is_empty() {
        req.query.push(("prefix", prefix.into()))
    }
    if options.0.get_str_bytes(b"maxKeys").is_some() {
        let max = options.number("maxKeys", 1000)?;
        if max > 1000 {
            return Err(Error::invalid("maxKeys must not exceed 1000"));
        }
        req.query.push(("max-keys", max.to_string()));
    }
    for (key, name) in [
        ("delimiter", "delimiter"),
        ("continuationToken", "continuation-token"),
        ("startAfter", "start-after"),
    ] {
        if let Some(value) = options.text(key)? {
            req.query.push((name, value))
        }
    }
    let reply = session.send(&req, Payload::empty(), None).await?;
    let root = xml::result(&reply, "ListBucketResult")?;
    let mut objects = Vec::new();
    let mut prefixes = Vec::new();
    for item in &root.children {
        match item.name.as_str() {
            "Contents" => objects.push(array([
                ("key", Value::from(item.required("Key")?)),
                (
                    "size",
                    Value::Int(
                        item.required("Size")?
                            .parse()
                            .map_err(|_| Error::new("InvalidResponse", "Invalid object size"))?,
                    ),
                ),
                ("etag", optional(item.field("ETag"))),
                ("lastModified", optional(item.field("LastModified"))),
                ("storageClass", optional(item.field("StorageClass"))),
            ])),
            "CommonPrefixes" => prefixes.push(Value::from(item.required("Prefix")?)),
            _ => {}
        }
    }
    Ok(array([
        ("objects", values(objects)),
        ("prefixes", values(prefixes)),
        (
            "isTruncated",
            Value::from(root.field("IsTruncated") == Some("true")),
        ),
        (
            "nextContinuationToken",
            optional(root.field("NextContinuationToken")),
        ),
    ]))
}

fn delete_key(value: &Value) -> Result<&str> {
    let key = utf8(
        value
            .as_str_bytes()
            .ok_or_else(|| Error::invalid("Expected string key"))?,
    )?;
    if key.is_empty() {
        return Err(Error::invalid("Empty object key"));
    }
    if key.len() > 1024 {
        return Err(Error::invalid("Object key exceeds 1024 bytes"));
    }
    // XML 1.0 cannot represent these characters even as numeric references.
    if key.chars().any(|c| {
        (c < ' ' && !matches!(c, '\t' | '\n' | '\r')) || matches!(c, '\u{fffe}' | '\u{ffff}')
    }) {
        return Err(Error::invalid(
            "Object key cannot be encoded in DeleteObjects XML",
        ));
    }
    Ok(key)
}

async fn delete_many(session: &Session<'_>, url: Uri, keys: &PhpArray) -> Result<Value> {
    // Validate before the first destructive request. Walk the borrowed array
    // twice so only one batch of XML needs to be held at a time.
    for value in keys.values() {
        delete_key(&value.deref())?;
    }
    let mut deleted = Vec::new();
    let mut errors = Vec::new();
    let mut keys = keys.values().peekable();
    while keys.peek().is_some() {
        let mut body = String::from("<Delete xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\">");
        for value in keys.by_ref().take(1000) {
            let v = value.deref();
            let key = delete_key(&v)?;
            write!(body, "<Object><Key>{}</Key></Object>", xml::escape(key)).unwrap();
        }
        body.push_str("</Delete>");
        let mut req = Request::new(Method::POST, url.clone());
        req.query.push(("delete", String::new()));
        req.headers.insert(
            "content-md5",
            HeaderValue::from_str(&STANDARD.encode(Md5::digest(body.as_bytes())))?,
        );
        req.headers
            .insert("content-type", HeaderValue::from_static("application/xml"));
        let reply = session
            .send(&req, Payload::Bytes(body.into()), None)
            .await?;
        for entry in xml::result(&reply, "DeleteResult")?.children {
            match entry.name.as_str() {
                "Deleted" => deleted.push(Value::from(entry.required("Key")?)),
                "Error" => errors.push(array([
                    ("key", Value::from(entry.required("Key")?)),
                    ("code", optional(entry.field("Code"))),
                    ("message", optional(entry.field("Message"))),
                ])),
                _ => {}
            }
        }
    }
    Ok(array([
        ("deleted", values(deleted)),
        ("errors", values(errors)),
    ]))
}

/// Decide before creating an upload. S3 allows at most 10,000 parts of
/// 5 GiB each. Use 8 MiB parts until the object needs larger ones.
fn multipart_size(len: u64, threshold: u64) -> Result<Option<u64>> {
    let size = len.div_ceil(10_000);
    if size > 5 * 1024 * 1024 * 1024 {
        return Err(Error::invalid("File exceeds S3 multipart limits"));
    }
    Ok((len > threshold).then_some(size.max(8 * 1024 * 1024)))
}

async fn put_file(
    session: &Session<'_>,
    url: Uri,
    path: &Path,
    options: &Options<'_>,
) -> Result<Value> {
    let file = tokio::fs::metadata(path).await?;
    if !file.is_file() {
        return Err(Error::invalid("Expected a regular file"));
    }
    let len = file.len();
    let threshold = options.number("multipartThreshold", session.config.threshold)?;
    let mut req = Request::new(Method::PUT, url.clone());
    req.headers = options.write_headers()?;
    let Some(part_size) = multipart_size(len, threshold)? else {
        let reply = session
            .send(
                &req,
                Payload::File {
                    path,
                    offset: 0,
                    len,
                },
                None,
            )
            .await?;
        return Ok(written(&reply, None));
    };
    req.method = Method::POST;
    req.query.push(("uploads", String::new()));
    let reply = session.send(&req, Payload::empty(), None).await?;
    let root = xml::result(&reply, "InitiateMultipartUploadResult")?;
    let id = root.required("UploadId")?;
    let mut abort = Request::new(Method::DELETE, url.clone());
    abort.query.push(("uploadId", id.into()));
    let mut guard = UploadGuard {
        session,
        abort: Some(abort),
    };
    let result = multipart(session, &url, id, path, len, part_size).await;
    if result.is_err()
        && let Some(abort) = &guard.abort
    {
        let _ = session.send(abort, Payload::empty(), None).await;
    }
    guard.abort = None;
    result
}

/// A disconnected PHP request can drop the future at any await point.
/// Only that path needs an owned config for background cleanup.
struct UploadGuard<'a> {
    session: &'a Session<'a>,
    abort: Option<Request>,
}

impl Drop for UploadGuard<'_> {
    fn drop(&mut self) {
        if let Some(abort) = self.abort.take()
            && let Ok(runtime) = tokio::runtime::Handle::try_current()
        {
            let config = self.session.config.clone();
            let remaining = self.session.remaining;
            runtime.spawn(async move {
                let session = Session {
                    config: &config,
                    remaining,
                };
                let _ = session.send(&abort, Payload::empty(), None).await;
            });
        }
    }
}

async fn multipart(
    session: &Session<'_>,
    url: &Uri,
    id: &str,
    path: &Path,
    len: u64,
    part_size: u64,
) -> Result<Value> {
    let mut body = String::from("<CompleteMultipartUpload>");
    for number in 1..=len.div_ceil(part_size) {
        let offset = (number - 1) * part_size;
        let mut req = Request::new(Method::PUT, url.clone());
        req.query
            .extend([("partNumber", number.to_string()), ("uploadId", id.into())]);
        let payload = Payload::File {
            path,
            offset,
            len: (len - offset).min(part_size),
        };
        let reply = session.send(&req, payload, None).await?;
        let etag = reply
            .header("etag")
            .ok_or_else(|| Error::new("InvalidResponse", "Missing part ETag"))?;
        write!(
            body,
            "<Part><PartNumber>{number}</PartNumber><ETag>{}</ETag></Part>",
            xml::escape(etag)
        )
        .unwrap();
    }
    body.push_str("</CompleteMultipartUpload>");
    let mut req = Request::new(Method::POST, url.clone());
    req.query.push(("uploadId", id.into()));
    req.headers
        .insert("content-type", HeaderValue::from_static("application/xml"));
    let reply = session
        .send(&req, Payload::Bytes(body.into()), None)
        .await?;
    let root = xml::result(&reply, "CompleteMultipartUploadResult")?;
    Ok(written(&reply, Some(root.required("ETag")?)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipart_preflight_rejects_one_byte_over_the_limit() {
        let max_part = 5_u64 << 30;
        let max_file = 10_000 * max_part;
        assert_eq!(multipart_size(8, 8).unwrap(), None);
        assert_eq!(multipart_size(9, 8).unwrap(), Some(8 << 20));
        assert_eq!(multipart_size(max_file, 8).unwrap(), Some(max_part));
        assert_eq!(
            multipart_size(max_file + 1, 8).unwrap_err().code,
            "InvalidArgument"
        );
        assert!(multipart_size(u64::MAX, u64::MAX).is_err());
    }
}
