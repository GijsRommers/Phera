//! Inline synchronous fast paths for common stream built-ins.
//!
//! ```php
//! $stream = fopen('php://temp', 'rw+');
//! fwrite($stream, $body);
//! rewind($stream);
//! $chunk = fread($stream, 8192);
//! ```
//!
//! Ordinary in-memory (`php://temp`, `php://memory`, `php://input`) and inline
//! local stream operations need no PHP callbacks, no async future boxing, and
//! no diagnostics. Registering them as quiet handlers lets the interpreter loop
//! answer them directly in place. User wrappers, user filters, sockets, child
//! pipes, gzip, blocking transfers, coercions, and any warning or error decline
//! to `None` so the general async or sync function runs with full PHP semantics.

use std::borrow::Cow;
use std::fs;
use std::io::SeekFrom;

use phera_extension_api::{
    MethodEnv, Registry, RequestState, Value, WorkingDirectory, value::Resource,
};

use crate::handles::seek_from;
use crate::io_policy::{CHUNK, INLINE_LIMIT, IoPolicy};
use crate::metadata::{metadata_fields, stat_value};
use crate::request::{Files, path, resource};
use crate::stream::{Backing, Stream, Wrapper};
use crate::stream_options::metadata;
use crate::wrapper::{Target, open_php_inline};

pub(crate) fn register(registry: &mut Registry) {
    registry.register_quiet("fopen", quiet_fopen);
    registry.register_quiet("fclose", quiet_fclose);
    registry.register_quiet("feof", quiet_feof);
    registry.register_quiet("ftell", quiet_ftell);
    registry.register_quiet("fstat", quiet_fstat);
    registry.register_quiet("rewind", quiet_rewind);
    registry.register_quiet("fseek", quiet_fseek);
    registry.register_quiet("fread", quiet_fread);
    registry.register_quiet("fwrite", quiet_fwrite);
    registry.register_quiet("fputs", quiet_fwrite);
    registry.register_quiet("stream_get_contents", quiet_stream_get_contents);
    registry.register_quiet("stream_get_meta_data", quiet_stream_get_meta_data);
    registry.register_quiet("get_resource_type", quiet_get_resource_type);
    registry.register_quiet("get_resource_id", quiet_get_resource_id);
    registry.register_quiet("file_get_contents", quiet_file_get_contents);
}

#[inline]
fn stream_resource(slot: Option<&Value>) -> Option<&Resource> {
    let Some(Value::Resource(resource)) = slot else {
        return None;
    };
    if resource.is_closed() || resource.kind != "stream" {
        return None;
    }
    Some(resource)
}

#[inline]
fn with_plain_stream<T>(
    resource: &Resource,
    work: impl FnOnce(&mut Stream) -> Option<T>,
) -> Option<T> {
    let mut slot = resource.data.try_borrow_mut().ok()?;
    let stream = slot.as_mut()?.downcast_mut::<Stream>()?;
    work(stream)
}

#[inline]
fn with_plain_stream_ref<T>(
    resource: &Resource,
    work: impl FnOnce(&Stream) -> Option<T>,
) -> Option<T> {
    let slot = resource.data.try_borrow().ok()?;
    let stream = slot.as_ref()?.downcast_ref::<Stream>()?;
    work(stream)
}

#[inline]
fn has_user_filters(state: &RequestState, id: i64) -> bool {
    crate::filters::user::has_any(state, id)
}

#[inline]
fn has_custom_wrappers(state: &RequestState) -> bool {
    state
        .get::<Files>()
        .is_some_and(|files| files.wrappers.is_some())
}

fn quiet_fopen(env: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    if !(2..=4).contains(&slots.len()) {
        return None;
    }
    let name = slots[0].as_ref()?.as_str_bytes()?;
    if name.is_empty() || name.contains(&0) {
        return None;
    }
    let mode = slots[1].as_ref()?.as_str_bytes()?;
    if let Some(include_path) = slots.get(2)
        && !matches!(include_path, Some(Value::Boolean(flag)) if !flag.get())
    {
        return None;
    }
    if let Some(context) = slots.get(3)
        && !matches!(context, Some(Value::Null))
    {
        return None;
    }
    let state = env.native().state();
    if has_custom_wrappers(state) {
        return None;
    }
    let Target::Php(target) = Target::parse(name) else {
        return None;
    };
    let mode = mode.split(|&byte| byte == 0).next().unwrap_or_default();
    let files = state.get_or_default::<Files>();
    let stream = open_php_inline(target, mode, name, &files.input)?;
    files.use_default_context(&Value::Null);
    let id = files.claim_id();
    let value = resource(id, "stream", stream);
    files.track(&value);
    Some(value)
}

fn quiet_fclose(env: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [slot] = slots else {
        return None;
    };
    let resource = stream_resource(slot.as_ref())?;
    let state = env.native().state();
    if has_user_filters(state, resource.id) {
        return None;
    }
    let can_close = with_plain_stream(resource, |stream| {
        if stream.wrapper.is_gzip()
            || stream
                .filters
                .as_ref()
                .is_some_and(|filters| filters.write.active())
            || stream.attachment.is_some()
        {
            return None;
        }
        if let Backing::Socket(socket) = &stream.backing {
            socket.retire();
        }
        Some(())
    });
    can_close?;
    crate::resource::close_backing(resource);
    if state
        .get::<Files>()
        .is_some_and(|files| !files.stream_contexts.is_empty())
    {
        state
            .get_or_default::<Files>()
            .stream_contexts
            .remove(&resource.id);
    }
    Some(Value::Bool(true))
}

fn quiet_feof(env: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [slot] = slots else {
        return None;
    };
    let resource = stream_resource(slot.as_ref())?;
    if has_user_filters(env.native().state(), resource.id) {
        return None;
    }
    with_plain_stream_ref(resource, |stream| {
        let eof = match &stream.backing {
            Backing::Socket(socket) => socket.eof(),
            _ => stream.eof,
        };
        Some(Value::Bool(eof))
    })
}

fn quiet_ftell(_: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [slot] = slots else {
        return None;
    };
    let resource = stream_resource(slot.as_ref())?;
    with_plain_stream_ref(resource, |stream| Some(Value::Int(stream.position as i64)))
}

fn quiet_fstat(_: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [slot] = slots else {
        return None;
    };
    let resource = stream_resource(slot.as_ref())?;
    let fields = with_plain_stream_ref(resource, |stream| {
        if let Ok(meta) = stream.metadata() {
            Some(Some(metadata_fields(&meta)))
        } else {
            Some(
                stream
                    .memory_size()
                    .map(|size| [12, 0, 0o100666, 1, 0, 0, -1, size as i64, 0, 0, 0, -1, -1]),
            )
        }
    })?;
    Some(fields.map_or(Value::Bool(false), stat_value))
}

fn quiet_rewind(_: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [slot] = slots else {
        return None;
    };
    let resource = stream_resource(slot.as_ref())?;
    with_plain_stream(resource, |stream| {
        if !stream.seekable || !matches!(stream.seek_policy(), IoPolicy::Inline) {
            return None;
        }
        Some(Value::Bool(stream.seek(SeekFrom::Start(0)).is_ok()))
    })
}

fn quiet_fseek(_: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let (resource, offset, whence) = match slots {
        [stream, Some(Value::Int(offset))] => (stream_resource(stream.as_ref())?, *offset, 0),
        [stream, Some(Value::Int(offset)), Some(Value::Int(whence))] => {
            (stream_resource(stream.as_ref())?, *offset, *whence)
        }
        _ => return None,
    };
    with_plain_stream(resource, |stream| {
        if !stream.seekable
            || stream.wrapper.is_gzip()
            || !matches!(stream.seek_policy(), IoPolicy::Inline)
        {
            return None;
        }
        let ok = seek_from(offset, whence).is_some_and(|seek| stream.seek(seek).is_ok());
        Some(Value::Int(if ok { 0 } else { -1 }))
    })
}

fn quiet_fread(env: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [stream, Some(Value::Int(length))] = slots else {
        return None;
    };
    if *length <= 0 {
        return None;
    }
    let length = *length as u64;
    let resource = stream_resource(stream.as_ref())?;
    if has_user_filters(env.native().state(), resource.id) {
        return None;
    }
    with_plain_stream(resource, |stream| {
        if matches!(stream.backing, Backing::Socket(_))
            || stream.child_pipe.is_some()
            || !matches!(stream.read_policy(Some(length)), IoPolicy::Inline)
        {
            return None;
        }
        if let Some(value) = stream.read_memory(Some(length)) {
            return Some(value);
        }
        if stream.filters.is_some() {
            return None;
        }
        match &stream.backing {
            Backing::Input(_) => stream.read(Some(length)).ok().map(Value::from),
            // A single-chunk regular file read is atomic on I/O error: if it
            // fails before advancing `position`, declining replays cleanly.
            Backing::File(_) if length <= CHUNK as u64 => {
                stream.read(Some(length)).ok().map(Value::from)
            }
            _ => None,
        }
    })
}

fn quiet_fwrite(env: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let (stream, data, limit) = match slots {
        [stream, Some(data)] => (stream, data.as_str_bytes()?, None),
        [stream, Some(data), Some(Value::Null)] => (stream, data.as_str_bytes()?, None),
        [stream, Some(data), Some(Value::Int(limit))] => {
            (stream, data.as_str_bytes()?, Some(*limit))
        }
        _ => return None,
    };
    let resource = stream_resource(stream.as_ref())?;
    if has_user_filters(env.native().state(), resource.id) {
        return None;
    }
    let length = limit.map_or(data.len(), |limit| {
        usize::try_from(limit.max(0))
            .unwrap_or(usize::MAX)
            .min(data.len())
    });
    let slice = &data[..length];
    with_plain_stream(resource, |stream| {
        if matches!(stream.backing, Backing::Socket(_))
            || stream.child_pipe.is_some()
            || stream.filters.is_some()
            || matches!(
                stream.wrapper,
                Wrapper::Output | Wrapper::Standard | Wrapper::Data | Wrapper::Input
            )
            || (matches!(stream.backing, Backing::Memory(_)) && !stream.is_writable())
            || !matches!(stream.write_policy(slice.len() as u64), IoPolicy::Inline)
        {
            return None;
        }
        stream
            .write(slice)
            .ok()
            .map(|written| Value::Int(written as i64))
    })
}

fn quiet_stream_get_contents(env: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let (stream, length, offset) = match slots {
        [stream] => (stream, None, None),
        [stream, length] => (stream, parse_contents_length(length.as_ref()?)?, None),
        [stream, length, offset] => (
            stream,
            parse_contents_length(length.as_ref()?)?,
            parse_contents_offset(offset.as_ref()?)?,
        ),
        _ => return None,
    };
    let resource = stream_resource(stream.as_ref())?;
    if has_user_filters(env.native().state(), resource.id) {
        return None;
    }
    with_plain_stream(resource, |stream| {
        if stream.filters.is_some()
            || stream.child_pipe.is_some()
            || !matches!(stream.backing, Backing::Memory(_) | Backing::Input(_))
        {
            return None;
        }
        let target_pos = offset.unwrap_or(stream.position);
        let total = match &stream.backing {
            Backing::Memory(cursor) => cursor.get_ref().len() as u64,
            Backing::Input(input) => input.size_hint() as u64,
            _ => return None,
        };
        let planned = length.unwrap_or_else(|| total.saturating_sub(target_pos));
        if planned > INLINE_LIMIT {
            return None;
        }
        if let Some(offset) = offset
            && offset != stream.position
        {
            if !stream.seekable || !matches!(stream.seek_policy(), IoPolicy::Inline) {
                return None;
            }
            stream.seek(SeekFrom::Start(offset)).ok()?;
        }
        if let Some(value) = stream.read_memory(length) {
            return Some(value);
        }
        stream.read(length).ok().map(Value::from)
    })
}

#[inline]
fn parse_contents_length(value: &Value) -> Option<Option<u64>> {
    match value {
        Value::Null | Value::Int(-1) => Some(None),
        Value::Int(n) if *n >= 0 => Some(Some(*n as u64)),
        _ => None,
    }
}

#[inline]
fn parse_contents_offset(value: &Value) -> Option<Option<u64>> {
    match value {
        Value::Int(-1) => Some(None),
        Value::Int(n) if *n >= 0 => Some(Some(*n as u64)),
        _ => None,
    }
}

fn quiet_stream_get_meta_data(_: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [slot] = slots else {
        return None;
    };
    let resource = stream_resource(slot.as_ref())?;
    with_plain_stream_ref(resource, |stream| Some(Value::from(metadata(stream))))
}

fn quiet_get_resource_type(_: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [Some(Value::Resource(resource))] = slots else {
        return None;
    };
    Some(Value::from(if resource.is_closed() {
        "Unknown"
    } else {
        resource.kind
    }))
}

fn quiet_get_resource_id(_: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [Some(Value::Resource(resource))] = slots else {
        return None;
    };
    Some(Value::Int(resource.id))
}

fn quiet_file_get_contents(env: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [Some(name)] = slots else {
        return None;
    };
    let name = name.as_str_bytes()?;
    if name.is_empty() || name.contains(&0) {
        return None;
    }
    let state = env.native().state();
    if has_custom_wrappers(state) {
        return None;
    }
    match Target::parse(name) {
        Target::Php(target) if target.eq_ignore_ascii_case(b"input") => {
            let files = state.get_or_default::<Files>();
            if files.input.bytes().len() as u64 > INLINE_LIMIT {
                return None;
            }
            files.use_default_context(&Value::Null);
            let mut stream = Stream::new(
                Backing::Input(files.input.open()),
                Wrapper::Input,
                b"rb",
                name,
            );
            files.claim_id();
            stream.read(None).ok().map(Value::from)
        }
        Target::File(filename) => {
            let file = path(filename);
            let resolved = if file.is_absolute() {
                Cow::Borrowed(file)
            } else {
                let directory = state.get_or_default::<WorkingDirectory>();
                Cow::Owned(directory.resolve(file).ok()?)
            };
            let meta = fs::metadata(&resolved).ok()?;
            if !meta.is_file() || meta.len() > INLINE_LIMIT {
                return None;
            }
            let bytes = fs::read(&resolved).ok()?;
            let files = state.get_or_default::<Files>();
            files.use_default_context(&Value::Null);
            files.claim_id();
            Some(Value::from(bytes))
        }
        _ => None,
    }
}
