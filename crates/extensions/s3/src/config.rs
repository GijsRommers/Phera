use std::time::Duration;

use http::{HeaderMap, HeaderName, HeaderValue, Uri};
use phera_ext_standard::environment::RequestEnvironment;
use phera_extension_api::{Context, PhpArray, Value};

use crate::{
    Error, Result,
    sign::{Credentials, canonical_host, encode},
};

#[derive(Clone)]
pub struct Config {
    pub credentials: Credentials,
    bucket: Option<String>,
    endpoint: Uri,
    path_style: bool,
    pub timeout: Duration,
    pub retries: u32,
    pub threshold: u64,
}

pub fn utf8(bytes: &[u8]) -> Result<&str> {
    std::str::from_utf8(bytes).map_err(|_| Error::invalid("Expected UTF-8 string"))
}

fn invalid(name: &str) -> Error {
    Error::invalid(format!("Invalid S3 option '{name}'"))
}

pub struct Options<'a>(pub &'a PhpArray);
impl Options<'_> {
    pub fn text(&self, key: &str) -> Result<Option<String>> {
        self.0
            .get_str_bytes(key.as_bytes())
            .map(|v| {
                let v = v.deref();
                let b = v.as_str_bytes().ok_or_else(|| invalid(key))?;
                Ok(utf8(b)?.to_owned())
            })
            .transpose()
    }

    pub fn number(&self, key: &str, default: u64) -> Result<u64> {
        match self
            .0
            .get_str_bytes(key.as_bytes())
            .map(Value::deref)
            .as_deref()
        {
            None => Ok(default),
            Some(Value::Int(n)) if *n >= 0 => Ok(*n as u64),
            _ => Err(invalid(key)),
        }
    }

    pub fn headers(&self, fields: &[(&str, &'static str)]) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        for &(option, name) in fields {
            if let Some(value) = self.text(option)? {
                headers.insert(name, HeaderValue::from_str(&value)?);
            }
        }
        Ok(headers)
    }

    pub fn write_headers(&self) -> Result<HeaderMap> {
        let mut headers = self.headers(&[
            ("contentType", "content-type"),
            ("cacheControl", "cache-control"),
            ("acl", "x-amz-acl"),
            ("storageClass", "x-amz-storage-class"),
        ])?;
        if let Some(value) = self.0.get_str_bytes(b"metadata") {
            let value = value.deref();
            let Value::Array(values) = &*value else {
                return Err(invalid("metadata"));
            };
            for (key, value) in values.iter() {
                let name = key.to_name_value();
                let name = utf8(
                    name.as_str_bytes()
                        .filter(|s| !s.is_empty())
                        .ok_or_else(|| invalid("metadata"))?,
                )?;
                let header = HeaderName::from_bytes(format!("x-amz-meta-{name}").as_bytes())
                    .map_err(|_| invalid("metadata"))?;
                let value = value.deref();
                let bytes = value.as_str_bytes().ok_or_else(|| invalid("metadata"))?;
                headers.insert(header, HeaderValue::from_bytes(bytes)?);
            }
        }
        Ok(headers)
    }
}

impl Config {
    pub fn new(ctx: &mut dyn Context, options: Options<'_>) -> Result<Self> {
        let env = ctx
            .state()
            .get::<RequestEnvironment>()
            .map(RequestEnvironment::effective_environment);
        let setting = |key: &str, name: &str| -> Result<Option<String>> {
            if let Some(value) = options.text(key)? {
                return Ok(Some(value));
            }
            if let Some(env) = &env {
                return env
                    .iter()
                    .find(|(k, _)| *k == name.as_bytes())
                    .map(|(_, v)| utf8(v).map(str::to_owned))
                    .transpose();
            }
            Ok(std::env::var(name).ok())
        };
        let access = setting("accessKey", "AWS_ACCESS_KEY_ID")?
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("accessKey"))?;
        let secret = setting("secretKey", "AWS_SECRET_ACCESS_KEY")?
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("secretKey"))?;
        let token = setting("sessionToken", "AWS_SESSION_TOKEN")?.filter(|s| !s.is_empty());
        let region = setting("region", "AWS_REGION")?.unwrap_or_else(|| "us-east-1".into());
        if region.is_empty()
            || !region
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(invalid("region"));
        }
        let endpoint = setting("endpoint", "AWS_ENDPOINT_URL")?;
        let path_style = match options
            .0
            .get_str_bytes(b"pathStyle")
            .map(Value::deref)
            .as_deref()
        {
            Some(Value::Boolean(flag)) => flag.get(),
            None => endpoint.is_some(),
            _ => return Err(invalid("pathStyle")),
        };
        let endpoint = endpoint.unwrap_or_else(|| format!("https://s3.{region}.amazonaws.com"));
        if endpoint.contains(['#', '?']) {
            return Err(invalid("endpoint"));
        }
        let endpoint: Uri = endpoint.parse().map_err(|_| invalid("endpoint"))?;
        if !matches!(endpoint.scheme_str(), Some("https" | "http"))
            || endpoint
                .authority()
                .is_none_or(|a| a.as_str().contains('@') || a.host().is_empty())
        {
            return Err(invalid("endpoint"));
        }
        let timeout = Duration::from_millis(options.number("timeoutMs", 30_000)?);
        if timeout.is_zero() {
            return Err(invalid("timeoutMs"));
        }
        let retries = options
            .number("maxRetries", 2)?
            .try_into()
            .map_err(|_| invalid("maxRetries"))?;
        Ok(Self {
            credentials: Credentials {
                access,
                secret,
                region,
                token,
            },
            bucket: options.text("bucket")?,
            endpoint,
            path_style,
            timeout,
            retries,
            threshold: options.number("multipartThreshold", 8 * 1024 * 1024)?,
        })
    }

    pub fn bucket(&self, options: &Options<'_>) -> Result<String> {
        let bucket = options
            .text("bucket")?
            .or_else(|| self.bucket.clone())
            .ok_or_else(|| Error::invalid("A bucket is required"))?;
        Self::validate_bucket(&bucket, "bucket")?;
        Ok(bucket)
    }

    pub fn validate_bucket(bucket: &str, option: &str) -> Result<()> {
        if bucket.is_empty()
            || matches!(bucket, "." | "..")
            || !bucket
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(invalid(option));
        }
        Ok(())
    }

    pub fn url(&self, bucket: &str, key: Option<&str>) -> Result<Uri> {
        if key == Some("") {
            return Err(Error::invalid("Empty object key"));
        }
        let endpoint = &self.endpoint;
        let scheme = endpoint.scheme_str().unwrap();
        let host = canonical_host(endpoint)?;
        let prefix = endpoint.path().trim_end_matches('/');
        let key = encode(key.unwrap_or_default(), true);
        let url = if self.path_style {
            format!("{scheme}://{host}{prefix}/{bucket}/{key}")
        } else {
            let bucket = bucket.to_ascii_lowercase();
            format!("{scheme}://{bucket}.{host}{prefix}/{key}")
        };
        url.parse()
            .map_err(|_| Error::invalid("Invalid object URI"))
    }
}
