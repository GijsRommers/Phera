mod auth;

use std::{
    collections::BTreeMap,
    convert::Infallible,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use base64::{Engine, engine::general_purpose::STANDARD};
use bytes::Bytes;
use http::{Method, Request, Response};
use http_body_util::{BodyExt, Full};
use hyper::{body::Incoming, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use md5::{Digest, Md5};
use tokio::{net::TcpListener, sync::Notify};

type Reply = Response<Full<Bytes>>;
#[derive(Default)]
pub struct Mock {
    pub data: Mutex<Store>,
    pub entered: Notify,
    pub release: Notify,
    pub cleaned: Notify,
    pub connections: AtomicUsize,
}
#[derive(Default)]
pub struct Store {
    objects: BTreeMap<String, Bytes>,
    metadata: BTreeMap<String, http::HeaderMap>,
    parts: Vec<Bytes>,
    pub aborted: usize,
    pub retries: usize,
    pub batches: Vec<usize>,
    pub completed: usize,
}

pub async fn start() -> (String, Arc<Mock>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let state = Arc::new(Mock::default());
    let server = state.clone();
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            let mock = server.clone();
            mock.connections.fetch_add(1, Ordering::Relaxed);
            tokio::spawn(async move {
                let service = service_fn(move |request| handle(mock.clone(), request));
                let _ = http1::Builder::new()
                    .serve_connection(TokioIo::new(socket), service)
                    .await;
            });
        }
    });
    (endpoint, state)
}

fn response(status: u16, body: impl Into<Bytes>) -> Reply {
    Response::builder()
        .status(status)
        .header("x-amz-request-id", "header-id")
        .body(Full::new(body.into()))
        .unwrap()
}

fn error(status: u16, code: &str) -> Reply {
    response(
        status,
        format!(
            "<Error><Code>{code}</Code><Message>bad &amp; gone</Message><RequestId>xml-id</RequestId></Error>"
        ),
    )
}

async fn handle(mock: Arc<Mock>, req: Request<Incoming>) -> Result<Reply, Infallible> {
    let (parts, body) = req.into_parts();
    let body = body.collect().await.unwrap().to_bytes();
    let query = auth::verify(&parts, &body);
    let path = auth::decode(parts.uri.path());
    let key = path.strip_prefix("/store/").unwrap();
    let h = parts.headers;
    if key == "cancel" && parts.method == Method::PUT {
        assert_eq!(query["partNumber"], "1");
        mock.data.lock().unwrap().parts.push(body);
        mock.entered.notify_one();
        return std::future::pending().await;
    }
    if key == "slow" || key == "timeout" {
        mock.entered.notify_one();
        mock.release.notified().await;
        return Ok(response(200, "released"));
    }
    let mut store = mock.data.lock().unwrap();
    if key == "denied" {
        return Ok(error(403, "AccessDenied"));
    }
    if key == "retry" {
        store.retries += 1;
        return Ok(if store.retries == 1 {
            error(503, "SlowDown")
        } else {
            response(200, "retried")
        });
    }
    if key == "fast" {
        return Ok(response(200, "fast"));
    }
    if key == "huge" {
        return Ok(response(200, vec![42; 3 * 1024 * 1024]));
    }
    if key == "chunked" {
        return Ok(Response::builder()
            .header("transfer-encoding", "chunked")
            .body(Full::new(Bytes::from(vec![42; 3 * 1024 * 1024])))
            .unwrap());
    }
    if query.contains_key("uploads") {
        assert_eq!(parts.method, Method::POST);
        assert!(store.parts.is_empty());
        return Ok(response(
            200,
            "<InitiateMultipartUploadResult><UploadId>id+/=</UploadId></InitiateMultipartUploadResult>",
        ));
    }
    if let Some(id) = query.get("uploadId") {
        assert_eq!(id, "id+/=");
        return Ok(match parts.method {
            Method::PUT => {
                let number = query["partNumber"].parse::<usize>().unwrap();
                assert_eq!(number, store.parts.len() + 1);
                if number == 2 && key == "broken" {
                    return Ok(error(400, "BadPart"));
                }
                store.parts.push(body);
                Response::builder()
                    .header("etag", format!("\"part-{number}\""))
                    .body(Full::default())
                    .unwrap()
            }
            Method::DELETE => {
                assert_eq!(store.parts.len(), 1);
                store.parts.clear();
                store.aborted += 1;
                mock.cleaned.notify_one();
                response(204, "")
            }
            Method::POST => {
                let xml = std::str::from_utf8(&body).unwrap();
                assert_eq!(store.parts.len(), 2);
                for n in 1..=2 {
                    assert!(xml.contains(&format!(
                        "<PartNumber>{n}</PartNumber><ETag>&quot;part-{n}&quot;</ETag>"
                    )));
                }
                let object = store.parts.concat();
                store.parts.clear();
                store.objects.insert(key.into(), object.into());
                store.completed += 1;
                response(
                    200,
                    "<CompleteMultipartUploadResult><ETag>complete</ETag></CompleteMultipartUploadResult>",
                )
            }
            _ => panic!(),
        });
    }
    if query.contains_key("delete") {
        assert_eq!(parts.method, Method::POST);
        assert_eq!(h["content-md5"], STANDARD.encode(Md5::digest(&body)));
        let xml = std::str::from_utf8(&body).unwrap();
        let mut result = String::from("<DeleteResult>");
        let mut count = 0;
        for item in xml.split("<Key>").skip(1) {
            let name = item.split_once("</Key>").unwrap().0;
            count += 1;
            if name == "protected" {
                result.push_str("<Error><Key>protected</Key><Code>AccessDenied</Code><Message>locked</Message></Error>")
            } else {
                store
                    .objects
                    .remove(quick_xml::escape::unescape(name).unwrap().as_ref());
                result.push_str(&format!("<Deleted><Key>{name}</Key></Deleted>"));
            }
        }
        store.batches.push(count);
        result.push_str("</DeleteResult>");
        return Ok(response(200, result));
    }
    if query.contains_key("list-type") {
        assert_eq!(query["list-type"], "2");
        assert_eq!(query["prefix"], "a &/");
        let xml = if let Some(token) = query.get("continuation-token") {
            assert_eq!(token, "+/=&");
            "<IsTruncated>false</IsTruncated><Contents><Key>a &amp;/b</Key><Size>8</Size></Contents>"
        } else {
            assert_eq!(query["max-keys"], "1");
            assert_eq!(query["delimiter"], "/");
            assert_eq!(query["start-after"], "a &/0");
            "<IsTruncated>true</IsTruncated><NextContinuationToken>+/=&amp;</NextContinuationToken><Contents><Key>a &amp;/a</Key><Size>7</Size><ETag>&quot;a&quot;</ETag></Contents><CommonPrefixes><Prefix>a &amp;/sub/</Prefix></CommonPrefixes>"
        };
        return Ok(response(
            200,
            format!(
                "<ListBucketResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\">{xml}</ListBucketResult>"
            ),
        ));
    }
    Ok(match parts.method {
        Method::PUT if h.contains_key("x-amz-copy-source") => {
            if key == "bad-copy" {
                return Ok(error(200, "InternalError"));
            }
            let src = h["x-amz-copy-source"].to_str().unwrap();
            assert_eq!(src, "/store/a%20%26/%2B%25");
            assert_eq!(h["x-amz-metadata-directive"], "REPLACE");
            let data = store.objects[&auth::decode(src)[7..]].clone();
            store.objects.insert(key.into(), data);
            response(
                200,
                "<CopyObjectResult><ETag>copied</ETag></CopyObjectResult>",
            )
        }
        Method::PUT => {
            if key == "a &/+%" {
                assert_eq!(h["content-type"], "text/plain");
                assert_eq!(h["cache-control"], "no-store");
                assert_eq!(h["x-amz-meta-name"], "test");
                assert_eq!(h["x-amz-acl"], "private");
                assert_eq!(h["x-amz-storage-class"], "STANDARD");
            }
            if key == "presigned" {
                assert_eq!(query["X-Amz-SignedHeaders"], "content-type;host")
            }
            let metadata = h
                .iter()
                .filter(|(k, _)| k.as_str().starts_with("x-amz-meta-"))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            store.metadata.insert(key.into(), metadata);
            store.objects.insert(key.into(), body);
            Response::builder()
                .header("etag", "tag")
                .header("x-amz-version-id", "v1")
                .body(Full::default())
                .unwrap()
        }
        Method::GET | Method::HEAD => {
            if h.contains_key("if-none-match") {
                return Ok(response(304, ""));
            }
            if key == "presigned" {
                assert_eq!(
                    query["response-content-disposition"],
                    "attachment; filename=a+b.txt"
                )
            }
            let Some(data) = store.objects.get(key) else {
                return Ok(error(404, "NoSuchKey"));
            };
            let (status, data) = if let Some(range) = h.get("range") {
                assert_eq!(range, "bytes=1-2");
                (206, data.slice(1..3))
            } else {
                (200, data.clone())
            };
            let mut response = Response::builder()
                .status(status)
                .header("etag", "tag")
                .header("content-type", "text/plain")
                .header("last-modified", "Fri, 24 May 2013 00:00:00 GMT")
                .header("content-length", data.len());
            if let Some(metadata) = store.metadata.get(key) {
                response.headers_mut().unwrap().extend(metadata.clone());
            }
            response.body(Full::new(data)).unwrap()
        }
        Method::DELETE => {
            store.objects.remove(key);
            response(204, "")
        }
        _ => panic!(),
    })
}
