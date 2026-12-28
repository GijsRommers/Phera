//! Building `$_SERVER`, `$_GET`, `$_POST`, `$_COOKIE` and `$_REQUEST` from a
//! request.
//!
//! A header the client sends more than once reaches PHP once, its values
//! joined with ", " in the order they arrived:
//!
//! ```text
//! X-Tag: one
//! x-tag: two              $_SERVER['HTTP_X_TAG'] === 'one, two'
//! ```
//!
//! That joined value is what PHP itself looks at afterwards, so two `Cookie`
//! headers give one cookie string, and two `Content-Type` headers describe a
//! form only when the form type comes first.

use phera_value::{Shared, WeakValue};
use std::cell::RefCell;
use std::path::Path;
use std::path::PathBuf;
use std::sync::LazyLock;

use std::time::{SystemTime, UNIX_EPOCH};
use tempfile::TempPath;

use phera_value::{ArrayKey, InternedStr, PhpArray, Value};
use phera_vm::Vm;

use super::query::{Duplicates, parse_pairs};
use super::{Form, HttpRequest, is_urlencoded};

/// The names in `$_SERVER` that do not come from the client, and the two
/// constant values.
#[derive(Clone, Copy)]
enum Text {
    ServerSoftware,
    ServerProtocol,
    ServerAddr,
    ServerPort,
    RemoteAddr,
    RemotePort,
    Https,
    RequestMethod,
    RequestUri,
    QueryString,
    DocumentRoot,
    ScriptFilename,
    ScriptName,
    PhpSelf,
    RequestTime,
    RequestTimeFloat,
    ServerName,
    Phera,
    On,
}

impl Text {
    const TEXTS: [&str; 19] = [
        "SERVER_SOFTWARE",
        "SERVER_PROTOCOL",
        "SERVER_ADDR",
        "SERVER_PORT",
        "REMOTE_ADDR",
        "REMOTE_PORT",
        "HTTPS",
        "REQUEST_METHOD",
        "REQUEST_URI",
        "QUERY_STRING",
        "DOCUMENT_ROOT",
        "SCRIPT_FILENAME",
        "SCRIPT_NAME",
        "PHP_SELF",
        "REQUEST_TIME",
        "REQUEST_TIME_FLOAT",
        "SERVER_NAME",
        "Phera",
        "on",
    ];

    /// The key, interned once for the process.
    fn key(self) -> ArrayKey {
        static KEYS: LazyLock<[Option<&'static InternedStr>; Text::TEXTS.len()]> =
            LazyLock::new(|| Text::TEXTS.map(|text| InternedStr::try_intern(text.as_bytes())));
        match KEYS[self as usize] {
            Some(text) => ArrayKey::Interned(text),
            None => ArrayKey::str(Text::TEXTS[self as usize]),
        }
    }
}

/// Per-thread cache of `$_SERVER` entries that are constant for a
/// `(script, document_root)` pair. Building the path strings and script name
/// once avoids re-allocating them on every request; cloning the cached
/// `Value`s is an `Rc` bump. The cache is only populated when the script is
/// under the document root: the fallback script name depends on the request
/// path and cannot be cached.
struct ServerTemplate {
    script: PathBuf,
    document_root: PathBuf,
    document_root_value: Value,
    script_filename_value: Value,
    script_name_value: Value,
}

thread_local! {
    static SERVER_TEMPLATE: RefCell<Option<ServerTemplate>> = const { RefCell::new(None) };
}

/// Returns the cached constant `$_SERVER` values for this `(script,
/// document_root)`, building them on first use. `None` when the script is
/// outside the document root (the caller falls back to the request path).
fn server_template(script: &Path, document_root: &Path) -> Option<(Value, Value, Value)> {
    SERVER_TEMPLATE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let stale = borrow
            .as_ref()
            .is_none_or(|t| t.script != script || t.document_root != document_root);
        if stale {
            if let Ok(relative) = script.strip_prefix(document_root) {
                let script_name = format!("/{}", relative.to_string_lossy());
                *borrow = Some(ServerTemplate {
                    script: script.to_path_buf(),
                    document_root: document_root.to_path_buf(),
                    document_root_value: Value::from(document_root.to_string_lossy().into_owned()),
                    script_filename_value: Value::from(script.to_string_lossy().into_owned()),
                    script_name_value: Value::from(script_name),
                });
            } else {
                *borrow = None;
            }
        }
        borrow.as_ref().map(|t| {
            (
                t.document_root_value.clone(),
                t.script_filename_value.clone(),
                t.script_name_value.clone(),
            )
        })
    })
}

/// Defines the superglobals for one request before its script starts.
pub(crate) fn define_superglobals(
    vm: &mut Vm,
    request: &HttpRequest,
    script: &Path,
    document_root: &Path,
    environment: &PhpArray,
    storage: &mut ServerStorage,
    form: Option<Form>,
) -> Vec<TempPath> {
    let mut get = PhpArray::new();
    parse_pairs(
        &mut get,
        request.query.as_bytes(),
        b'&',
        Duplicates::Replace,
    );

    let headers = join_repeated_headers(request);

    let mut post = PhpArray::new();
    // PHP fills `$_POST` for the method `POST` only, spelled exactly so. A
    // form body sent with `PUT`, `GET` or `post` stays in the raw request
    // body.
    let mut files = PhpArray::new();
    let mut temporary_files = Vec::new();
    if let Some(form) = form {
        // A form with files: already read, the files already on disk.
        (post, files, temporary_files) = form.into_variables();
    } else if request.method == "POST"
        && header(&headers, "content-type").is_some_and(is_urlencoded)
    {
        parse_pairs(&mut post, &request.body, b'&', Duplicates::Replace);
    }

    let mut cookie = PhpArray::new();
    if let Some(cookies) = header(&headers, "cookie") {
        parse_pairs(&mut cookie, cookies, b';', Duplicates::KeepFirst);
    }

    // PHP's default `request_order` is "GP": POST values override GET ones,
    // and cookies are left out.
    let server = storage.prepare(request, &headers, script, document_root, environment);
    // Empty superglobals share the pristine thread-local empty array; PHP
    // copy-on-write separates it on the script's first write. The filter
    // extension's `capture_http_inputs` keeps no reference to empty arrays.
    let get = if get.is_empty() {
        PhpArray::empty_rc()
    } else {
        Shared::new(get)
    };
    let merged = if post.is_empty() {
        get.clone()
    } else {
        let mut merged = (*get).clone();
        for (key, value) in post.iter() {
            merged.insert(key.clone(), value.clone());
        }
        Shared::new(merged)
    };
    let post = if post.is_empty() {
        PhpArray::empty_rc()
    } else {
        Shared::new(post)
    };
    let cookie = if cookie.is_empty() {
        PhpArray::empty_rc()
    } else {
        Shared::new(cookie)
    };
    phera_ext_filter::capture_http_inputs(vm.state_mut(), &get, &post, &cookie, &server);
    vm.set_global("_SERVER", Value::Array(server));
    vm.set_global("_GET", Value::Array(get));
    vm.set_global("_POST", Value::Array(post));
    vm.set_global("_COOKIE", Value::Array(cookie));
    vm.set_global("_REQUEST", Value::Array(merged));
    vm.set_global(
        "_FILES",
        if files.is_empty() {
            Value::empty_array()
        } else {
            Value::from(files)
        },
    );
    temporary_files
}

/// One request header as PHP sees it.
struct JoinedHeader<'a> {
    /// Header names do not distinguish case.
    name: &'a str,
    /// Every value sent under this name, joined with ", ".
    value: std::borrow::Cow<'a, [u8]>,
}

/// Collects the headers by name, in the order each name first appeared.
fn join_repeated_headers(request: &HttpRequest) -> Vec<JoinedHeader<'_>> {
    let mut joined: Vec<JoinedHeader<'_>> = Vec::with_capacity(request.headers.len());
    for (name, value) in &request.headers {
        let earlier = joined
            .iter_mut()
            .find(|header| header.name.eq_ignore_ascii_case(name));
        match earlier {
            Some(header) => {
                let joined = header.value.to_mut();
                joined.extend_from_slice(b", ");
                joined.extend_from_slice(value);
            }
            None => joined.push(JoinedHeader {
                name,
                value: std::borrow::Cow::Borrowed(value),
            }),
        }
    }
    joined
}

/// The joined value of the header with this lower-case name.
fn header<'a>(headers: &'a [JoinedHeader<'_>], name: &str) -> Option<&'a [u8]> {
    headers
        .iter()
        .find(|header| header.name.eq_ignore_ascii_case(name))
        .map(|header| header.value.as_ref())
}

/// A worker can take the original, unmodified filter input back at
/// shutdown. While PHP runs, only a weak handle is kept here so that
/// debug_zval_dump sees the same number of owners. Each in-flight request
/// owns its own storage and header layout.
#[derive(Default)]
pub(crate) struct ServerStorage {
    server: Option<Shared<PhpArray>>,
    active: WeakValue<PhpArray>,
    headers: Vec<HeaderName>,
    https: bool,
}

/// A header's name, with its keys in `$_SERVER`: clients send the same
/// headers again and again.
struct HeaderName {
    sent: String,
    /// `Accept-Language` is `HTTP_ACCEPT_LANGUAGE`, CGI's convention.
    key: ArrayKey,
    /// The two headers that describe the body are also there without the
    /// prefix, as with PHP's own server.
    unprefixed: Option<ArrayKey>,
}

impl HeaderName {
    fn new(sent: &str) -> Self {
        let upper = sent.to_ascii_uppercase().replace('-', "_");
        Self {
            sent: sent.to_owned(),
            key: ArrayKey::str(format!("HTTP_{upper}").as_str()),
            unprefixed: matches!(upper.as_str(), "CONTENT_TYPE" | "CONTENT_LENGTH")
                .then(|| ArrayKey::str(upper.as_str())),
        }
    }
}

impl ServerStorage {
    pub(crate) fn reclaim(&mut self) {
        self.server = std::mem::take(&mut self.active).upgrade();
    }

    fn prepare(
        &mut self,
        request: &HttpRequest,
        headers: &[JoinedHeader<'_>],
        script: &Path,
        document_root: &Path,
        environment: &PhpArray,
    ) -> Shared<PhpArray> {
        let mut server = self
            .server
            .take()
            .and_then(|mut server| {
                (self.https == request.https
                    && self.headers.len() == headers.len()
                    && self
                        .headers
                        .iter()
                        .zip(headers)
                        .all(|(name, h)| name.sent.eq_ignore_ascii_case(h.name))
                    && Shared::get_mut(&mut server).is_some())
                .then_some(server)
            })
            .unwrap_or_else(|| {
                self.https = request.https;
                self.headers.clear();
                self.headers
                    .extend(headers.iter().map(|h| HeaderName::new(h.name)));
                Shared::new(environment.clone())
            });
        // Every field outside the immutable environment is overwritten,
        // including addresses, timestamps, paths and joined header values.
        fill_server(
            Shared::make_mut(&mut server),
            request,
            self.headers.iter().zip(headers),
            script,
            document_root,
        );
        self.active = Shared::downgrade(&server);
        server
    }
}

fn fill_server<'a>(
    server: &mut PhpArray,
    request: &HttpRequest,
    headers: impl Iterator<Item = (&'a HeaderName, &'a JoinedHeader<'a>)>,
    script: &Path,
    document_root: &Path,
) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();

    // Constant entries use pre-interned keys and values: no per-request
    // heap allocation or hashing for the key strings.
    server.insert(
        Text::ServerSoftware.key(),
        Text::Phera.key().to_name_value(),
    );
    server.insert(
        Text::ServerProtocol.key(),
        Value::from(request.protocol.as_str()),
    );
    server.insert(
        Text::ServerAddr.key(),
        Value::from(request.local_addr.ip().to_string()),
    );
    server.insert(
        Text::ServerPort.key(),
        Value::from(request.local_addr.port().to_string()),
    );
    server.insert(
        Text::RemoteAddr.key(),
        Value::from(request.remote_addr.ip().to_string()),
    );
    server.insert(
        Text::RemotePort.key(),
        Value::from(request.remote_addr.port().to_string()),
    );
    if request.https {
        // The key is absent for plain HTTP, which is what scripts test.
        server.insert(Text::Https.key(), Text::On.key().to_name_value());
    }
    server.insert(
        Text::RequestMethod.key(),
        Value::from(request.method.as_str()),
    );
    server.insert(Text::RequestUri.key(), Value::from(request.target.as_str()));
    server.insert(Text::QueryString.key(), Value::from(request.query.as_str()));

    // Paths and the script name are constant per (script, document_root):
    // reuse the cached values when the script is under the document root.
    let (document_root_value, script_filename_value, script_name_value) =
        match server_template(script, document_root) {
            Some(cached) => cached,
            None => {
                let script_name = request.path.clone();
                (
                    Value::from(document_root.to_string_lossy().into_owned()),
                    Value::from(script.to_string_lossy().into_owned()),
                    Value::from(script_name),
                )
            }
        };
    server.insert(Text::DocumentRoot.key(), document_root_value);
    server.insert(Text::ScriptFilename.key(), script_filename_value);
    server.insert(Text::ScriptName.key(), script_name_value.clone());
    server.insert(Text::PhpSelf.key(), script_name_value);
    server.insert(Text::RequestTime.key(), Value::Int(now.as_secs() as i64));
    server.insert(
        Text::RequestTimeFloat.key(),
        Value::Float(now.as_secs_f64()),
    );

    // The host without its port, as the client named it.
    let host = request.header("Host").unwrap_or_default();
    let name = host.split(|&byte| byte == b':').next().unwrap_or_default();
    server.insert(Text::ServerName.key(), Value::from(name));

    for (name, header) in headers {
        if let Some(key) = &name.unprefixed {
            server.insert(key.clone(), Value::from(header.value.as_ref()));
        }
        server.insert(name.key.clone(), Value::from(header.value.as_ref()));
    }
}

/// The superglobals of a boot run (see `crate::boot`): no request. `$_SERVER`
/// holds the environment and what PHP's command line sets without a
/// request: the script's paths (`SCRIPT_FILENAME`, `SCRIPT_NAME`,
/// `PHP_SELF`), `DOCUMENT_ROOT`, `SERVER_SOFTWARE` and the start time
/// (`REQUEST_TIME`, `REQUEST_TIME_FLOAT`), which each request replaces with
/// its own. Nothing a client sends is there.
pub(crate) fn define_boot_superglobals(
    vm: &mut Vm,
    script: &Path,
    document_root: &Path,
    mut server: PhpArray,
) {
    let script_name = script
        .strip_prefix(document_root)
        .map(|relative| format!("/{}", relative.to_string_lossy()))
        .unwrap_or_else(|_| script.to_string_lossy().into_owned());
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    server.insert(
        Text::ServerSoftware.key(),
        Text::Phera.key().to_name_value(),
    );
    server.insert(
        Text::DocumentRoot.key(),
        Value::from(document_root.to_string_lossy().into_owned()),
    );
    server.insert(
        Text::ScriptFilename.key(),
        Value::from(script.to_string_lossy().into_owned()),
    );
    server.insert(Text::ScriptName.key(), Value::from(script_name.as_str()));
    server.insert(Text::PhpSelf.key(), Value::from(script_name.as_str()));
    server.insert(Text::RequestTime.key(), Value::Int(now.as_secs() as i64));
    server.insert(
        Text::RequestTimeFloat.key(),
        Value::Float(now.as_secs_f64()),
    );
    vm.set_global("_SERVER", Value::from(server));
    for name in ["_GET", "_POST", "_COOKIE", "_REQUEST", "_FILES"] {
        vm.set_global(name, Value::empty_array());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reused_server_inputs_match_fresh_arrays_across_requests() {
        let mut storage = ServerStorage::default();
        let mut env = PhpArray::new();
        env.insert(ArrayKey::str("HTTP_X_TAG"), Value::from("from-env"));
        let mut request = HttpRequest {
            method: "GET".into(),
            target: "/a".into(),
            path: "/a".into(),
            query: String::new(),
            protocol: "HTTP/1.1".into(),
            headers: vec![("X-Tag".into(), b"private".to_vec())],
            body: Vec::new(),
            remote_addr: "127.0.0.1:8080".parse().unwrap(),
            local_addr: "127.0.0.1:80".parse().unwrap(),
            https: false,
        };
        let build = |storage: &mut ServerStorage, req: &HttpRequest| {
            storage.prepare(
                req,
                &join_repeated_headers(req),
                Path::new("/index.php"),
                Path::new("/"),
                &env,
            )
        };
        let first = build(&mut storage, &request);
        let allocation = Shared::as_ptr(&first);
        assert_eq!(Shared::strong_count(&first), 1);
        storage.reclaim();
        drop(first);
        request.headers[0].1 = b"public".to_vec();
        request.target = "/b".into();
        let second = build(&mut storage, &request);
        assert_eq!(allocation, Shared::as_ptr(&second));
        let tag = ArrayKey::str("HTTP_X_TAG");
        assert_eq!(second.get(&tag), Some(&Value::from("public")));
        request.headers[0].1 = b"third".to_vec();
        storage.reclaim();
        let third = build(&mut storage, &request);
        assert!(!Shared::ptr_eq(&second, &third));
        assert_eq!(second.get(&tag), Some(&Value::from("public")));
        assert_eq!(third.get(&tag), Some(&Value::from("third")));
        storage.reclaim();
        drop(third);
        request.https = true;
        request.headers = vec![("Cookie".into(), b"a=1".to_vec())];
        let tls = build(&mut storage, &request);
        assert_eq!(tls.get(&tag), Some(&Value::from("from-env")));
        storage.reclaim();
        drop(tls);
        request.headers.clear();
        request.https = false;
        let plain = build(&mut storage, &request);
        assert!(!plain.contains_key(&ArrayKey::str("HTTPS")));
        assert!(!plain.contains_key(&ArrayKey::str("HTTP_COOKIE")));
    }
}
