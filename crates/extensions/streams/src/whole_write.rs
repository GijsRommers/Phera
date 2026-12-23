//! `file_put_contents('report.txt', ['a', 'b'], FILE_APPEND | LOCK_EX)` appends "ab".

use std::io;

use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeResult, Value, args,
    value::{PhpArray, PhpString, to_php_string},
};
use rustix::fs::{FlockOperation, flock};

use crate::errors::warn_false;
use crate::handles::read_notice;
use crate::io_policy::{CHUNK, IoPolicy};
use crate::request::files;
use crate::resource::stream_argument;
use crate::stream::{Stream, Wrapper};
use crate::transfer::{finish_write, read, write_bytes};
use crate::whole_file::{APPEND, USE_PATH, name};
use crate::wrapper::open;

const LOCK_EX: i64 = 2;

pub fn file_put_contents(
    context: &mut dyn Context,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let function = "file_put_contents";
        let name = name(&arguments, function, 3)?;
        let flags = args::int(&arguments, 2).unwrap_or(0);
        let data = args::value(&arguments, 1);
        let source = if matches!(data, Value::Resource(_)) {
            Some(stream_argument(data, function, "#2 ($data)").map_err(|_| {
                NativeError::type_error(
                    "file_put_contents(): supplied resource is not a valid stream resource",
                )
            })?)
        } else {
            None
        };
        let lock = flags & LOCK_EX != 0;
        let mode = if flags & APPEND != 0 {
            b"ab"
        } else if lock {
            if name.windows(3).any(|slice| slice == b"://")
                && !name
                    .get(..7)
                    .is_some_and(|part| part.eq_ignore_ascii_case(b"file://"))
            {
                return warn_false(
                    context,
                    "file_put_contents(): Exclusive locks may only be set for regular files".into(),
                );
            }
            b"cb"
        } else {
            b"wb"
        };
        if !lock
            && let Some(stream) = crate::filters::open_request_filter(
                context,
                function,
                name,
                mode,
                flags & USE_PATH != 0,
                args::value(&arguments, 3),
            )
            .await?
        {
            return write_request_filter(
                context,
                stream,
                function,
                data,
                source.map(|stream| stream.as_ref()),
            )
            .await;
        }
        if flags & crate::whole_file::NO_DEFAULT_CONTEXT == 0 {
            files(context).use_default_context(args::value(&arguments, 3));
        }
        if let Some(wrapper) = crate::user_wrappers::locate(context, name) {
            let explicit = args::value(&arguments, 3);
            let supplied =
                if explicit.is_null() && flags & crate::whole_file::NO_DEFAULT_CONTEXT == 0 {
                    crate::context_options::default_for_wrapper(context)
                } else {
                    explicit.clone()
                };
            let options = if flags & USE_PATH != 0 {
                crate::user_wrappers::USE_PATH
            } else {
                0
            };
            let Some(file) =
                crate::user_file::open(context, wrapper, function, name, mode, options, supplied)
                    .await?
            else {
                return Ok(Value::Bool(false));
            };
            files(context).claim_id();
            let written = async {
                if lock
                    && (!file.lock(context, function, 0).await?
                        || !file.lock(context, function, LOCK_EX).await?)
                {
                    return Ok(None);
                }
                if mode == b"cb" && context.has_method(&file.object, "stream_truncate") {
                    file.truncate(context, function, 0).await?;
                }
                write_user(
                    context,
                    &file,
                    function,
                    name,
                    data,
                    source.map(|stream| stream.as_ref()),
                )
                .await
                .map(Some)
            }
            .await;
            // PHP calls no method of the wrapper while an exception is thrown.
            let written = written?;
            file.close(context).await?;
            return match written {
                Some(value) => Ok(value),
                None => warn_false(
                    context,
                    "file_put_contents(): Exclusive locks are not supported for this stream".into(),
                ),
            };
        }
        let Some(mut stream) = open(context, function, name, mode, flags & USE_PATH != 0).await?
        else {
            return Ok(Value::Bool(false));
        };
        files(context).claim_id();
        if lock {
            let (locked, restored) = IoPolicy::Blocking
                .run(move || {
                    let locked = stream
                        .descriptor()
                        .is_some_and(|file| flock(file, FlockOperation::LockExclusive).is_ok());
                    if locked && mode == b"cb" {
                        let _ = stream.truncate(0);
                    }
                    (locked, stream)
                })
                .await?;
            stream = restored;
            if !locked {
                return warn_false(
                    context,
                    "file_put_contents(): Exclusive locks are not supported for this stream".into(),
                );
            }
        }
        let mut failure = None;
        let bytes = if let Some(resource) = source {
            let input = if let Some(file) = crate::user_file::resource_file(resource) {
                Ok(file.collect(context, function, None).await?)
            } else {
                read(resource, None).await?
            };
            match input {
                Ok(bytes) => bytes,
                Err(error) => {
                    read_notice(context, function, &error, CHUNK as u64);
                    return Ok(Value::Bool(false));
                }
            }
        } else {
            let Some(joined) = join_data(context, data).await? else {
                return Ok(Value::Bool(false));
            };
            failure = joined.failure;
            joined.bytes
        };
        let size = bytes.len();
        let wrapper = stream.wrapper;
        let (bytes, result) = write_owned(stream, bytes).await?;
        if let Some(failure) = failure {
            return Err(failure);
        }
        if let Ok(count) = result
            && count != size
        {
            return warn_false(
                context,
                format!(
                    "{}(): Only {count} of {size} bytes written, possibly out of free disk space",
                    function
                ),
            );
        }
        finish_write(context, wrapper, &bytes, function, result)
    })
}

async fn write_request_filter(
    context: &mut dyn Context,
    stream: Value,
    function: &str,
    data: &Value,
    source: Option<&phera_extension_api::value::Resource>,
) -> NativeResult {
    let Value::Resource(resource) = &stream else {
        return Ok(stream);
    };
    let result = async {
        let mut failure = None;
        let bytes = if let Some(source) = source {
            match crate::transfer::read_context(context, source, function, None, false).await? {
                Ok(bytes) => bytes,
                Err(error) => {
                    read_notice(context, function, &error, CHUNK as u64);
                    return Ok(Value::Bool(false));
                }
            }
        } else if let Some(joined) = join_data(context, data).await? {
            failure = joined.failure;
            joined.bytes
        } else {
            return Ok(Value::Bool(false));
        };
        let written = crate::transfer::write(context, resource, &bytes, function).await;
        failure.map_or(written, Err)
    }
    .await;
    crate::filtered_files::close_after(context, stream, function, result).await
}

/// Appends the bytes of `error_log($message, 3, $destination)` using the
/// request's stream wrappers and working directory.
pub async fn append_log(
    context: &mut dyn Context,
    destination: &[u8],
    message: &[u8],
) -> NativeResult {
    let function = "error_log";
    let Some(stream) = open(context, function, destination, b"a", false).await? else {
        return Ok(Value::Bool(false));
    };
    let wrapper = stream.wrapper;
    let (bytes, written) = write_owned(stream, message.to_vec()).await?;
    // PHP's read-only memory wrappers reject this write silently.
    if matches!(wrapper, Wrapper::Input | Wrapper::Data) && written.is_err() {
        return Ok(Value::Bool(false));
    }
    match finish_write(context, wrapper, &bytes, function, written)? {
        Value::Int(count) => Ok(Value::Bool(count as usize == bytes.len())),
        _ => Ok(Value::Bool(false)),
    }
}

async fn write_owned(
    mut stream: Stream,
    bytes: Vec<u8>,
) -> Result<(Vec<u8>, io::Result<usize>), NativeError> {
    if stream.wrapper == Wrapper::Output {
        let result = stream.write(&bytes);
        return Ok((bytes, result));
    }
    stream
        .write_policy(bytes.len() as u64)
        .run(move || {
            let result =
                write_bytes(&mut stream, &bytes).and_then(|count| stream.finish().map(|()| count));
            (bytes, result)
        })
        .await
}

/// What `file_put_contents()` writes, and what ended the conversion of an
/// element. PHP writes the elements one by one, so those around an element
/// that throws are written all the same.
struct Joined {
    bytes: Vec<u8>,
    failure: Option<NativeError>,
}

async fn join_data(context: &mut dyn Context, data: &Value) -> Result<Option<Joined>, NativeError> {
    let mut joined = Joined {
        bytes: Vec::new(),
        failure: None,
    };
    match data {
        Value::Array(parts) => {
            for part in parts.values() {
                if let Some(text) = text_of_part(context, part, &mut joined.failure).await {
                    joined.bytes.extend_from_slice(text.as_bytes());
                }
            }
        }
        Value::Object(object) if context.has_method(object, "__toString") => {
            joined.bytes = context.stringify(data).await?.as_bytes().to_vec();
        }
        Value::Object(_) => return Ok(None),
        value => {
            joined.bytes = to_php_string(value, context.diagnostics())?
                .as_bytes()
                .to_vec()
        }
    }
    Ok(Some(joined))
}

/// An element as text. After a failure PHP calls no `__toString()` any more.
async fn text_of_part(
    context: &mut dyn Context,
    part: &Value,
    failure: &mut Option<NativeError>,
) -> Option<PhpString> {
    if failure.is_some() && part.is_object() {
        return None;
    }
    match context.stringify(part).await {
        Ok(text) => Some(text),
        Err(error) => {
            failure.get_or_insert(error);
            None
        }
    }
}

/// `file_put_contents('wrapper://name', ['a', 'b'])` calls `stream_write()`
/// for every element that has text.
async fn write_user_parts(
    context: &mut dyn Context,
    file: &crate::user_file::UserFile,
    function: &str,
    name: &[u8],
    parts: &PhpArray,
) -> NativeResult {
    let mut total = 0;
    let mut failure = None;
    for part in parts.values() {
        let Some(text) = text_of_part(context, part, &mut failure).await else {
            continue;
        };
        let size = text.as_bytes().len();
        if size == 0 {
            continue;
        }
        let written = if failure.is_none() {
            file.write(context, function, text.as_bytes()).await?
        } else {
            None
        };
        let problem = match written {
            Some(count) if count == size => {
                total += size as i64;
                continue;
            }
            Some(count) => {
                format!("Only {count} of {size} bytes written, possibly out of free disk space")
            }
            None => format!(
                "Failed to write {size} bytes to {}",
                String::from_utf8_lossy(name)
            ),
        };
        let refused = warn_false(context, format!("{function}(): {problem}"));
        return failure.map_or(refused, Err);
    }
    failure.map_or(Ok(Value::Int(total)), Err)
}

async fn write_user(
    context: &mut dyn Context,
    file: &crate::user_file::UserFile,
    function: &str,
    name: &[u8],
    value: &Value,
    source: Option<&phera_extension_api::value::Resource>,
) -> NativeResult {
    if let Value::Array(parts) = value {
        return write_user_parts(context, file, function, name, parts).await;
    }
    let bytes = if let Some(source) = source {
        if let Some(user) = crate::user_file::resource_file(source) {
            user.collect(context, function, None).await?
        } else {
            match read(source, None).await? {
                Ok(data) => data,
                Err(error) => {
                    read_notice(context, function, &error, CHUNK as u64);
                    return Ok(Value::Bool(false));
                }
            }
        }
    } else {
        let Some(joined) = join_data(context, value).await? else {
            return Ok(Value::Bool(false));
        };
        joined.bytes
    };
    let Some(count) = file.write(context, function, &bytes).await? else {
        return Ok(Value::Bool(false));
    };
    if count == bytes.len() {
        Ok(Value::Int(count as i64))
    } else {
        warn_false(
            context,
            format!(
                "{function}(): Only {count} of {} bytes written, possibly out of free disk space",
                bytes.len()
            ),
        )
    }
}
