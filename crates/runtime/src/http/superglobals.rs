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

/// Whether a request can fill this key of `$_SERVER`. Every other key holds
/// the worker's environment, the same in each request, so a script may read
/// it before the automatic checkpoint. The families are wider than what
/// [`fill_server`] writes today.
///
/// ```php
/// $_SERVER['REQUEST_URI'];   // a request's
/// $_SERVER['HTTP_COOKIE'];   // a request's, also when it sends no cookie
/// $_SERVER['APP_ENV'];       // the worker's
/// ```
pub(crate) fn is_request_key(key: &[u8]) -> bool {
    const FAMILIES: [&[u8]; 9] = [
        b"HTTP",
        b"REQUEST_",
        b"SERVER_",
        b"REMOTE_",
        b"SCRIPT_",
        b"CONTENT_",
        b"PHP_",
        b"AUTH_",
        b"REDIRECT_",
    ];
    const NAMES: [&[u8]; 7] = [
        b"QUERY_STRING",
        b"DOCUMENT_ROOT",
        b"DOCUMENT_URI",
        b"GATEWAY_INTERFACE",
        b"PATH_INFO",
        b"PATH_TRANSLATED",
        b"ORIG_PATH_INFO",
    ];
    FAMILIES.iter().any(|family| key.starts_with(family))
        || NAMES.contains(&key)
        || matches!(key, b"argv" | b"argc")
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
    storage: &RefCell<ServerStorage>,
    form: Option<Form>,
) -> (Vec<TempPath>, ActiveServer) {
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
    let (server, active) =
        storage
            .borrow_mut()
            .prepare(request, &headers, script, document_root, environment);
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
    (temporary_files, active)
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

// Keep at most one populated array per worker. Every extra idle copy would
// change PHP-visible reference counts of the inherited strings and keys.
const MAX_INPUT_BYTES: usize = 8192;
const MAX_HEADERS: usize = 64;
const MAX_SERVER_FIELDS: usize = 512;

#[derive(Default)]
pub(crate) struct ServerStorage {
    idle: Option<IdleServer>,
    generation: u64,
}

struct IdleServer {
    server: Shared<PhpArray>,
    layout: Layout,
}

/// Only a weak handle while PHP runs, so debug_zval_dump sees the same
/// number of owners. A cancelled request simply drops this handle.
pub(crate) struct ActiveServer {
    server: WeakValue<PhpArray>,
    layout: Layout,
    generation: u64,
}

struct Layout {
    // When all header fields were appended, pop just that suffix on
    // a layout change. A collision with an inherited key requires a rebuild.
    suffix: Option<usize>,
    headers: Vec<HeaderName>,
    https: bool,
}

impl Layout {
    /// Joined names are unique. A permutation changes PHP iteration order
    /// but needs neither new keys nor a copy of the environment. If any
    /// header had overwritten an earlier key, the suffix is not independent.
    fn arrange(&mut self, https: bool, headers: &[JoinedHeader<'_>]) -> Option<usize> {
        if self.https != https || self.headers.len() != headers.len() {
            return None;
        }
        let mut remove = 0;
        for (i, header) in headers.iter().enumerate() {
            if self.headers[i].sent.eq_ignore_ascii_case(header.name) {
                continue;
            }
            remove = self.suffix?;
            let offset = self.headers[i + 1..]
                .iter()
                .position(|h| h.sent.eq_ignore_ascii_case(header.name))?;
            self.headers.swap(i, i + 1 + offset);
        }
        Some(remove)
    }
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
    pub(crate) fn clear(&mut self) {
        self.idle = None;
        // An older request may still be running when the worker reloads.
        self.generation = self.generation.wrapping_add(1);
    }

    pub(crate) fn reclaim(&mut self, active: ActiveServer) {
        if active.generation != self.generation {
            return;
        }
        let Some(server) = active.server.upgrade() else {
            return;
        };
        self.idle = Some(IdleServer {
            server,
            layout: active.layout,
        });
    }

    fn prepare(
        &mut self,
        request: &HttpRequest,
        headers: &[JoinedHeader<'_>],
        script: &Path,
        document_root: &Path,
        environment: &PhpArray,
    ) -> (Shared<PhpArray>, ActiveServer) {
        let reused = self.idle.take().and_then(|mut slot| {
            let array = Shared::get_mut(&mut slot.server)?;
            let remove = slot.layout.arrange(request.https, headers)?;
            for _ in 0..remove {
                array.pop()?;
            }
            Some(slot)
        });
        let fresh = reused.is_none();
        let IdleServer {
            mut server,
            mut layout,
        } = reused.unwrap_or_else(|| IdleServer {
            server: Shared::new(environment.clone()),
            layout: Layout {
                suffix: None,
                headers: headers.iter().map(|h| HeaderName::new(h.name)).collect(),
                https: request.https,
            },
        });
        // Every field outside the immutable environment is overwritten,
        // including addresses, timestamps, paths and joined header values.
        let before_headers = fill_server(
            Shared::make_mut(&mut server),
            request,
            layout.headers.iter().zip(headers),
            script,
            document_root,
        );
        if fresh {
            let fields = headers.len()
                + layout
                    .headers
                    .iter()
                    .filter(|h| h.unprefixed.is_some())
                    .count();
            layout.suffix = (server.len() == before_headers + fields).then_some(fields);
        }
        // Bound both the array size and the variable-length input we retain.
        // Environment strings are already owned by the worker.
        let retain = server.len() <= MAX_SERVER_FIELDS
            && headers.len() <= MAX_HEADERS
            && request.target.len()
                + request.path.len()
                + request.query.len()
                + request.method.len()
                + request.protocol.len()
                + script.as_os_str().len()
                + document_root.as_os_str().len()
                + headers
                    .iter()
                    .map(|h| h.name.len() + h.value.len())
                    .sum::<usize>()
                <= MAX_INPUT_BYTES;
        // Keep the layout alive while PHP runs even for oversized requests.
        // Its header keys contribute to observable string reference counts.
        let active = ActiveServer {
            server: if retain {
                Shared::downgrade(&server)
            } else {
                WeakValue::default()
            },
            layout,
            generation: self.generation,
        };
        (server, active)
    }
}

fn fill_server<'a>(
    server: &mut PhpArray,
    request: &HttpRequest,
    headers: impl Iterator<Item = (&'a HeaderName, &'a JoinedHeader<'a>)>,
    script: &Path,
    document_root: &Path,
) -> usize {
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

    let before_headers = server.len();
    for (name, header) in headers {
        if let Some(key) = &name.unprefixed {
            server.insert(key.clone(), Value::from(header.value.as_ref()));
        }
        server.insert(name.key.clone(), Value::from(header.value.as_ref()));
    }
    before_headers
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

    fn request() -> HttpRequest {
        HttpRequest {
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
        }
    }

    fn build(storage: &mut ServerStorage, req: &HttpRequest) -> (Shared<PhpArray>, ActiveServer) {
        let mut env = PhpArray::new();
        env.insert(ArrayKey::str("HTTP_X_TAG"), Value::from("from-env"));
        storage.prepare(
            req,
            &join_repeated_headers(req),
            Path::new("/index.php"),
            Path::new("/"),
            &env,
        )
    }

    /// A key that the server starts to write has to be known as a request's.
    #[test]
    fn every_key_the_server_writes_is_a_request_key() {
        let mut req = request();
        req.https = true;
        req.headers
            .push(("Content-Type".into(), b"text/plain".to_vec()));
        req.headers.push(("Content-Length".into(), b"0".to_vec()));
        req.headers.push(("Proxy".into(), b"x".to_vec()));
        let mut server = PhpArray::new();
        let names: Vec<_> = req
            .headers
            .iter()
            .map(|(n, _)| HeaderName::new(n))
            .collect();
        let joined = join_repeated_headers(&req);
        let (script, root) = (Path::new("/index.php"), Path::new("/"));
        fill_server(&mut server, &req, names.iter().zip(&joined), script, root);
        assert!(server.len() > 20);
        for (key, _) in server.iter() {
            let name = key.to_name_value();
            assert!(is_request_key(name.as_str_bytes().unwrap()), "{name:?}");
        }
        assert!(!is_request_key(b"APP_ENV") && !is_request_key(b"PATH"));
    }

    #[test]
    fn overlapping_requests_leave_only_one_reusable_server() {
        let mut storage = ServerStorage::default();
        let mut req = request();
        req.headers.push(("Cookie".into(), b"a=1".to_vec()));
        req.headers.push(("Accept".into(), b"text/plain".to_vec()));
        let (first, one) = build(&mut storage, &req);

        req.headers.swap(1, 2);
        let (second, two) = build(&mut storage, &req);

        assert!(!Shared::ptr_eq(&first, &second));
        storage.reclaim(one);
        storage.reclaim(two);
        drop((first, second));

        req.headers.swap(1, 2);
        req.headers[1].1 = b"a=2".to_vec();
        req.headers.push(("cookie".into(), b"b=3".to_vec()));
        let (a, _) = build(&mut storage, &req);
        assert!(storage.idle.is_none());
        assert_eq!(
            a.get(&ArrayKey::str("HTTP_COOKIE")),
            Some(&Value::from("a=2, b=3"))
        );
        req.headers.swap(1, 2);
        let (b, _) = build(&mut storage, &req);
        assert!(!Shared::ptr_eq(&a, &b));
        assert!(storage.idle.is_none());
    }

    #[test]
    fn header_order_changes_reuse_the_array_and_preserve_inherited_fields() {
        let mut storage = ServerStorage::default();
        let mut req = request();
        req.headers = vec![
            ("Accept".into(), b"*/*".to_vec()),
            ("Content-Type".into(), b"text/plain".to_vec()),
        ];
        let (first, active) = build(&mut storage, &req);
        let allocation = Shared::as_ptr(&first);
        storage.reclaim(active);
        drop(first);

        req.headers.reverse();
        let (second, active) = build(&mut storage, &req);
        assert_eq!(Shared::as_ptr(&second), allocation);
        assert_eq!(second.last().unwrap().0, ArrayKey::str("HTTP_ACCEPT"));
        storage.reclaim(active);
        drop(second);

        req.headers = vec![
            ("X-Tag".into(), b"private".to_vec()),
            ("Host".into(), b"example".to_vec()),
        ];
        let (third, active) = build(&mut storage, &req);
        assert_eq!(
            third.get(&ArrayKey::str("HTTP_X_TAG")),
            Some(&Value::from("private"))
        );
        assert!(!third.contains_key(&ArrayKey::str("CONTENT_TYPE")));
        assert!(!third.contains_key(&ArrayKey::str("HTTP_CONTENT_TYPE")));
        storage.reclaim(active);
        drop(third);

        assert!(storage.idle.as_ref().unwrap().layout.suffix.is_none());
        req.headers.reverse();
        let (reversed, active) = build(&mut storage, &req);
        assert_eq!(reversed.first().unwrap().0, ArrayKey::str("HTTP_X_TAG"));
        assert_eq!(reversed.last().unwrap().0, ArrayKey::str("HTTP_HOST"));
        storage.reclaim(active);
        drop(reversed);
        req.headers.clear();
        let (last, _) = build(&mut storage, &req);
        assert_eq!(
            last.get(&ArrayKey::str("HTTP_X_TAG")),
            Some(&Value::from("from-env"))
        );
    }

    #[test]
    fn storage_is_bounded_and_late_returns_cannot_repopulate_it_after_reload() {
        let mut storage = ServerStorage::default();
        let mut req = request();
        let burst: Vec<_> = (0..10).map(|_| build(&mut storage, &req)).collect();
        for (server, active) in burst {
            storage.reclaim(active);
            drop(server);
        }
        assert!(storage.idle.is_some());
        let (live, active) = build(&mut storage, &req);
        storage.clear();
        storage.reclaim(active);
        drop(live);
        assert!(storage.idle.is_none());

        req.headers[0].1 = vec![b'x'; MAX_INPUT_BYTES + 1];
        let (large, active) = build(&mut storage, &req);
        storage.reclaim(active);
        assert!(storage.idle.is_none());
        assert_eq!(
            large
                .get(&ArrayKey::str("HTTP_X_TAG"))
                .unwrap()
                .as_str_bytes(),
            Some(req.headers[0].1.as_slice())
        );
    }

    #[test]
    fn reused_server_inputs_match_fresh_arrays_across_requests() {
        let mut storage = ServerStorage::default();
        let mut request = request();
        let (first, active) = build(&mut storage, &request);
        let allocation = Shared::as_ptr(&first);
        assert_eq!(Shared::strong_count(&first), 1);
        storage.reclaim(active);
        drop(first);
        request.headers[0].1 = b"public".to_vec();
        request.target = "/b".into();
        let (second, active) = build(&mut storage, &request);
        assert_eq!(allocation, Shared::as_ptr(&second));
        let tag = ArrayKey::str("HTTP_X_TAG");
        assert_eq!(second.get(&tag), Some(&Value::from("public")));
        request.headers[0].1 = b"third".to_vec();
        storage.reclaim(active);
        let (third, active) = build(&mut storage, &request);
        assert!(!Shared::ptr_eq(&second, &third));
        assert_eq!(second.get(&tag), Some(&Value::from("public")));
        assert_eq!(third.get(&tag), Some(&Value::from("third")));
        storage.reclaim(active);
        drop(third);
        request.https = true;
        request.headers = vec![("Cookie".into(), b"a=1".to_vec())];
        let (tls, active) = build(&mut storage, &request);
        assert_eq!(tls.get(&tag), Some(&Value::from("from-env")));
        storage.reclaim(active);
        drop(tls);
        request.headers.clear();
        request.https = false;
        let (plain, _) = build(&mut storage, &request);
        assert!(!plain.contains_key(&ArrayKey::str("HTTPS")));
        assert!(!plain.contains_key(&ArrayKey::str("HTTP_COOKIE")));
    }
}
