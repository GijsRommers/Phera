//! `file_get_contents('data:text/plain,Hello%20there')` reads bytes from a URL.

use std::fs;
use std::io::{self, Cursor};
use std::os::fd::AsFd;
use std::path::PathBuf;

use phera_extension_api::{Context, NativeError, Value};
use rustix::io::fcntl_dupfd_cloexec;

use crate::errors::{
    nonempty_path, open_failure_message, reason, wrapper_message, wrapper_warning,
};
use crate::gzip::{GzipOptions, open_gzip};
use crate::io_policy::IoPolicy;
use crate::mode::Mode;
use crate::request::{directory, files, path, resource, search};
use crate::stream::{Backing, Stream, Wrapper};

const TEMP_DEFAULT: u64 = 2 * 1024 * 1024;

pub enum Target<'a> {
    File(&'a [u8]),
    Gzip(&'a [u8]),
    RemoteFile,
    Php(&'a [u8]),
    Data(&'a [u8]),
    Unavailable(&'a [u8]),
}

impl<'a> Target<'a> {
    pub fn parse(name: &'a [u8]) -> Self {
        if let Some(rest) = name.strip_prefix(b"data:") {
            return Self::Data(rest.strip_prefix(b"//").unwrap_or(rest));
        }
        let prefix = name
            .iter()
            .take_while(|byte| byte.is_ascii_alphanumeric() || b"+-.".contains(byte))
            .count();
        if prefix <= 1 || !name[prefix..].starts_with(b"://") {
            return Self::File(name);
        }
        let protocol = &name[..prefix];
        let rest = &name[prefix + 3..];
        if protocol.eq_ignore_ascii_case(b"file") {
            if rest.starts_with(b"/") {
                Self::File(rest)
            } else if rest
                .get(..10)
                .is_some_and(|host| host.eq_ignore_ascii_case(b"localhost/"))
            {
                Self::File(&rest[9..])
            } else {
                Self::RemoteFile
            }
        } else if protocol.eq_ignore_ascii_case(b"compress.zlib") {
            Self::Gzip(rest)
        } else if protocol.eq_ignore_ascii_case(b"php") {
            Self::Php(rest)
        } else {
            Self::Unavailable(protocol)
        }
    }
}

struct OpenFailure {
    detail: Vec<u8>,
    resolved: Option<PathBuf>,
}

impl OpenFailure {
    fn new(detail: impl Into<Vec<u8>>) -> Self {
        Self {
            detail: detail.into(),
            resolved: None,
        }
    }
}

pub async fn open(
    context: &mut dyn Context,
    function: &str,
    name: &[u8],
    mode: &[u8],
    include_path: bool,
) -> Result<Option<Stream>, NativeError> {
    open_with_errors(
        context,
        function,
        name,
        mode,
        include_path,
        OpenErrors::Warn,
    )
    .await
}

#[derive(Clone, Copy)]
pub(crate) enum OpenErrors {
    Warn,
    Throw,
}

impl OpenErrors {
    fn report(self, context: &mut dyn Context, message: String) -> Result<(), NativeError> {
        match self {
            Self::Warn => {
                context.warning(message);
                Ok(())
            }
            Self::Throw => Err(NativeError::throw("RuntimeException", message)),
        }
    }
}

pub(crate) async fn open_with_errors(
    context: &mut dyn Context,
    function: &str,
    name: &[u8],
    mode: &[u8],
    include_path: bool,
    errors: OpenErrors,
) -> Result<Option<Stream>, NativeError> {
    nonempty_path(name)?;
    // The PHP mode parser takes a C string and keeps at most 15 bytes in metadata.
    let mode = mode.split(|byte| *byte == 0).next().unwrap_or_default();
    let original = Target::parse(name);
    let disabled = match original {
        Target::Php(_) | Target::Data(_) | Target::Gzip(_) => {
            crate::user_wrappers::disabled_scheme(context, name)
        }
        _ => None,
    };
    let filter = if matches!(original, Target::Php(_)) && disabled.is_none() {
        match crate::filters::FilterUri::parse(name) {
            Ok(filter) => filter,
            Err(message) => return Err(NativeError::error(message)),
        }
    } else {
        None
    };
    let target_name = filter.as_ref().map_or(name, |filter| filter.path);
    if filter.is_some() {
        nonempty_path(target_name)?;
    }
    let target = if let Some(scheme) = disabled {
        Target::Unavailable(scheme)
    } else if filter.is_some() {
        Target::parse(target_name)
    } else {
        original
    };
    let (result, warning) = match target {
        Target::Gzip(filename) => {
            let opened = open_gzip(
                context,
                function,
                filename,
                name,
                mode,
                GzipOptions {
                    include_path,
                    level: None,
                    wrapper: Wrapper::Gzip,
                },
            )
            .await?;
            return Ok(opened.map(|stream| attach_filters(context, stream, filter, function)));
        }
        Target::File(filename) => {
            let files = files(context);
            let disabled = files
                .wrappers
                .as_ref()
                .is_some_and(|wrappers| wrappers.get(b"file").is_none());
            let mask = files.mask;
            let result = if disabled {
                errors.report(
                    context,
                    format!(
                        "{function}(): file:// wrapper is disabled in the server configuration"
                    ),
                )?;
                Err(OpenFailure::new("no suitable wrapper could be found"))
            } else {
                open_file(context, filename, target_name, mode, include_path, mask).await?
            };
            (result, None)
        }
        Target::RemoteFile => (
            Err(OpenFailure::new("no suitable wrapper could be found")),
            Some(format!(
                "{function}(): Remote host file access not supported, {}",
                String::from_utf8_lossy(name)
            )),
        ),
        Target::Php(target) => {
            match open_php(target, mode, target_name, files(context).input.clone()).await? {
                Some(result) => (
                    result.map_err(|error| OpenFailure::new(reason(&error))),
                    None,
                ),
                None => (
                    Err(OpenFailure::new("operation failed")),
                    Some(format!("{function}(): Invalid php:// URL specified")),
                ),
            }
        }
        Target::Data(data) => (
            crate::data_uri::open(data, mode, target_name).map_err(OpenFailure::new),
            None,
        ),
        Target::Unavailable(scheme) => {
            if matches!(errors, OpenErrors::Throw) || include_path {
                errors.report(context, wrapper_message(function, scheme))?;
            }
            wrapper_warning(context, function, scheme);
            let mask = files(context).mask;
            (
                open_file(context, target_name, name, mode, false, mask).await?,
                None,
            )
        }
    };
    if let Some(warning) = warning {
        errors.report(context, warning)?;
    }
    match result {
        Ok(stream) => Ok(Some(attach_filters(context, stream, filter, function))),
        Err(failure) => {
            let uri = failure
                .resolved
                .as_deref()
                .map_or(name, crate::request::bytes);
            let message = open_failure_message(function, uri, &failure.detail);
            match errors {
                OpenErrors::Warn => context.warning_bytes(&message),
                OpenErrors::Throw => {
                    return Err(NativeError::throw_bytes("RuntimeException", message));
                }
            }
            Ok(None)
        }
    }
}

async fn open_file(
    context: &mut dyn Context,
    filename: &[u8],
    uri: &[u8],
    mode: &[u8],
    include_path: bool,
    mask: u32,
) -> Result<Result<Stream, OpenFailure>, NativeError> {
    let Some(parsed) = Mode::parse(mode) else {
        return Ok(Err(OpenFailure::new(
            [b"`".as_slice(), mode, b"' is not a valid mode for fopen"].concat(),
        )));
    };
    let include = include_path.then(|| (context.include_path(), context.script_path()));
    let found = include
        .and_then(|(include, script)| search(context, filename, &include, script.as_deref()));
    let found_by_include = found.is_some();
    let filename = match found.map_or_else(|| directory(context).resolve(path(filename)), Ok) {
        Ok(filename) => filename,
        Err(error) => return Ok(Err(OpenFailure::new(reason(&error)))),
    };
    let filename = if found_by_include {
        filename
    } else {
        crate::realpath::expand_filepath(context, &filename).unwrap_or(filename)
    };
    let mode = mode[..mode.len().min(15)].to_vec();
    let uri = uri.to_vec();
    let resolved = found_by_include.then(|| filename.clone());
    // Opening a FIFO can wait for the other endpoint even before the first read.
    let policy = match fs::metadata(&filename) {
        Ok(metadata) if !metadata.is_file() && !metadata.is_dir() => IoPolicy::Blocking,
        _ => IoPolicy::Inline,
    };
    policy
        .run(move || {
            parsed
                .open(&filename, mask)
                .map(|file| {
                    let mut stream = Stream::file(file, Wrapper::File, &mode, &uri);
                    stream.blocked = parsed.blocked();
                    stream.path = Some(filename.clone());
                    stream
                })
                .map_err(|error| {
                    let detail = if error.kind() == io::ErrorKind::NotADirectory {
                        reason(&rustix::io::Errno::NOENT.into())
                    } else {
                        reason(&error)
                    };
                    OpenFailure {
                        detail: detail.into_bytes(),
                        resolved,
                    }
                })
        })
        .await
}

/// Open an inline `php://` stream (`memory`, `temp`, `input`, `output`)
/// without allocating a lowercased copy or touching the blocking pool.
pub(crate) fn open_php_inline(
    target: &[u8],
    mode: &[u8],
    uri: &[u8],
    input: &crate::input::RequestInput,
) -> Option<Stream> {
    if target.eq_ignore_ascii_case(b"temp") {
        let mut stream = buffer(Wrapper::Temp, mode, uri);
        stream.spill_limit = Some(TEMP_DEFAULT);
        return Some(stream);
    }
    if target.eq_ignore_ascii_case(b"memory") {
        return Some(buffer(Wrapper::Memory, mode, uri));
    }
    if target.eq_ignore_ascii_case(b"input") {
        return Some(Stream::new(
            Backing::Input(input.open()),
            Wrapper::Input,
            b"rb",
            uri,
        ));
    }
    if target.eq_ignore_ascii_case(b"output") {
        return Some(Stream::new(Backing::Output, Wrapper::Output, b"wb", uri));
    }
    if target.len() > 4 && target[..4].eq_ignore_ascii_case(b"temp") {
        let mut stream = buffer(Wrapper::Temp, mode, uri);
        let limit = target
            .get(4..15)
            .filter(|prefix| prefix.eq_ignore_ascii_case(b"/maxmemory:"))
            .and_then(|_| std::str::from_utf8(&target[15..]).ok())
            .and_then(|number| number.parse().ok())
            .unwrap_or(TEMP_DEFAULT);
        stream.spill_limit = Some(limit);
        return Some(stream);
    }
    None
}

async fn open_php(
    target: &[u8],
    mode: &[u8],
    uri: &[u8],
    input: crate::input::RequestInput,
) -> Result<Option<io::Result<Stream>>, NativeError> {
    if let Some(stream) = open_php_inline(target, mode, uri, &input) {
        return Ok(Some(Ok(stream)));
    }
    let target = target.to_ascii_lowercase();
    match target.as_slice() {
        b"stdin" | b"stdout" | b"stderr" => {
            let mode = mode[..mode.len().min(15)].to_vec();
            let uri = uri.to_vec();
            IoPolicy::Blocking
                .run(move || Some(standard(&target, &mode, &uri)))
                .await
        }
        _ => Ok(None),
    }
}

fn buffer(kind: Wrapper, mode: &[u8], uri: &[u8]) -> Stream {
    let effective: &[u8] = if mode.contains(&b'a') {
        b"a+b"
    } else if mode.contains(&b'w') || mode.contains(&b'+') {
        b"w+b"
    } else {
        b"rb"
    };
    Stream::new(
        Backing::Memory(Cursor::new(Vec::new())),
        kind,
        effective,
        uri,
    )
}

fn standard(target: &[u8], mode: &[u8], uri: &[u8]) -> io::Result<Stream> {
    let descriptor = match target {
        b"stdin" => fcntl_dupfd_cloexec(io::stdin().as_fd(), 0)?,
        b"stdout" => fcntl_dupfd_cloexec(io::stdout().as_fd(), 0)?,
        _ => fcntl_dupfd_cloexec(io::stderr().as_fd(), 0)?,
    };
    Ok(Stream::file(
        descriptor.into(),
        Wrapper::Standard,
        mode,
        uri,
    ))
}

/// The three CLI-only constants own independent duplicates of the process descriptors.
pub fn standard_constants() -> impl Iterator<Item = (&'static str, Value)> {
    [
        (
            "STDIN",
            1,
            b"stdin".as_slice(),
            b"rb".as_slice(),
            b"php://stdin".as_slice(),
        ),
        ("STDOUT", 2, b"stdout", b"wb", b"php://stdout"),
        ("STDERR", 3, b"stderr", b"wb", b"php://stderr"),
    ]
    .into_iter()
    .filter_map(|(constant, id, target, mode, uri)| {
        standard(target, mode, uri)
            .ok()
            .map(|stream| (constant, resource(id, "stream", stream)))
    })
}

pub fn resolve_file(context: &mut dyn Context, name: &[u8]) -> io::Result<std::path::PathBuf> {
    match Target::parse(name) {
        Target::File(bytes) => directory(context).resolve(path(bytes)),
        _ => Err(io::ErrorKind::Unsupported.into()),
    }
}

fn attach_filters(
    context: &mut dyn Context,
    mut stream: Stream,
    filter: Option<crate::filters::FilterUri<'_>>,
    function: &str,
) -> Stream {
    if let Some(filter) = filter {
        stream.filters = Some(Box::new(filter.build(context, function, &stream.mode)));
    }
    stream
}
