use std::fmt::Write;
use std::time::SystemTime;

use chrono::{DateTime, Utc};
use hmac::{Hmac, KeyInit, Mac};
use http::{HeaderMap, HeaderValue, Method, Uri};
use sha2::{Digest, Sha256};

use crate::{Error, Result};

#[derive(Clone)]
pub struct Credentials {
    pub access: String,
    pub secret: String,
    pub region: String,
    pub token: Option<String>,
}

/// S3 paths are opaque. In particular neither repeated slashes nor dot
/// segments may be normalized by a URL parser.
pub fn encode(input: &str, path: bool) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) || (path && b == b'/') {
            out.push(char::from(b));
        } else {
            write!(out, "%{b:02X}").unwrap();
        }
    }
    out
}

fn query_string(pairs: &[(&str, String)]) -> String {
    let mut encoded: Vec<_> = pairs
        .iter()
        .map(|(k, v)| (encode(k, false), encode(v, false)))
        .collect();
    encoded.sort_unstable();
    encoded
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}

pub fn now() -> String {
    DateTime::<Utc>::from(SystemTime::now())
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}

pub fn hash(body: &[u8]) -> String {
    hex(&Sha256::digest(body))
}

pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(out, "{b:02x}").unwrap();
    }
    out
}

fn mac(key: &[u8], data: &str) -> [u8; 32] {
    let mut h = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    h.update(data.as_bytes());
    h.finalize().into_bytes().into()
}

pub struct Request {
    pub method: Method,
    pub url: Uri,
    pub query: Vec<(&'static str, String)>,
    pub headers: HeaderMap,
}

impl Request {
    pub fn new(method: Method, url: Uri) -> Self {
        Self {
            method,
            url,
            query: Vec::new(),
            headers: HeaderMap::new(),
        }
    }

    /// The map is single-valued. Sign every application-supplied header,
    /// leaving transport-added headers (including content-length) out.
    pub fn sign(
        &self,
        creds: &Credentials,
        date: &str,
        payload: &str,
        expires: Option<i64>,
    ) -> Result<(Uri, HeaderMap)> {
        let scope = format!("{}/{}/s3/aws4_request", &date[..8], creds.region);
        let credential = format!("{}/{scope}", creds.access);
        let mut headers = self.headers.clone();
        let host = self
            .url
            .authority()
            .ok_or_else(|| Error::invalid("Missing host"))?;
        headers.insert("host", HeaderValue::from_str(host.as_str())?);
        if expires.is_none() {
            headers.insert("x-amz-date", HeaderValue::from_str(date)?);
            headers.insert("x-amz-content-sha256", HeaderValue::from_str(payload)?);
            if let Some(token) = &creds.token {
                headers.insert("x-amz-security-token", HeaderValue::from_str(token)?);
            }
        }
        let mut names: Vec<_> = headers.keys().map(|k| k.as_str()).collect();
        names.sort_unstable();
        let signed = names.join(";");
        let mut canonical = String::new();
        for name in names {
            let value = headers[name]
                .to_str()
                .map_err(|_| Error::invalid("Expected ASCII header value"))?;
            writeln!(
                canonical,
                "{name}:{}",
                value.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
            )
            .unwrap();
        }
        let mut pairs = self.query.clone();
        if let Some(ttl) = expires {
            pairs.extend([
                ("X-Amz-Algorithm", "AWS4-HMAC-SHA256".into()),
                ("X-Amz-Credential", credential.clone()),
                ("X-Amz-Date", date.into()),
                ("X-Amz-Expires", ttl.to_string()),
                ("X-Amz-SignedHeaders", signed.clone()),
            ]);
            if let Some(token) = &creds.token {
                pairs.push(("X-Amz-Security-Token", token.clone()));
            }
        }
        let mut query = query_string(&pairs);
        let request = format!(
            "{}\n{}\n{query}\n{canonical}\n{signed}\n{payload}",
            self.method,
            self.url.path()
        );
        let to_sign = format!(
            "AWS4-HMAC-SHA256\n{date}\n{scope}\n{}",
            hash(request.as_bytes())
        );
        let day = mac(format!("AWS4{}", creds.secret).as_bytes(), &date[..8]);
        let region = mac(&day, &creds.region);
        let key = mac(&mac(&region, "s3"), "aws4_request");
        let signature = hex(&mac(&key, &to_sign));
        if expires.is_some() {
            write!(query, "&X-Amz-Signature={signature}").unwrap();
        } else {
            let auth = format!(
                "AWS4-HMAC-SHA256 Credential={credential}, SignedHeaders={signed}, Signature={signature}"
            );
            headers.insert("authorization", HeaderValue::from_str(&auth)?);
        }
        let uri = if query.is_empty() {
            self.url.clone()
        } else {
            format!("{}?{query}", self.url)
                .parse()
                .map_err(|_| Error::invalid("Invalid request URI"))?
        };
        Ok((uri, headers))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // AWS S3 Developer Guide, sig-v4-header-based-auth and sigv4-query-string-auth.
    #[test]
    fn aws_get_object_examples() {
        let credentials = Credentials {
            access: "AKIAIOSFODNN7EXAMPLE".into(),
            secret: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into(),
            region: "us-east-1".into(),
            token: None,
        };
        let mut req = Request::new(
            Method::GET,
            "https://examplebucket.s3.amazonaws.com/test.txt"
                .parse()
                .unwrap(),
        );
        let date = "20130524T000000Z";
        let (url, _) = req
            .sign(&credentials, date, "UNSIGNED-PAYLOAD", Some(86400))
            .unwrap();
        assert!(url.to_string().ends_with(
            "X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
        ));
        req.headers
            .insert("range", HeaderValue::from_static("bytes=0-9"));
        let (_, headers) = req.sign(&credentials, date, &hash(b""), None).unwrap();
        assert!(headers["authorization"].to_str().unwrap().ends_with(
            "Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
        ));
    }

    #[test]
    fn path_and_query_use_distinct_encoding() {
        assert_eq!(encode("a//../é %2F+~", true), "a//../%C3%A9%20%252F%2B~");
        assert_eq!(
            query_string(&[("a!", "1".into()), ("a", "z".into()), ("a", "/".into())]),
            "a=%2F&a=z&a%21=1"
        );
    }
}
