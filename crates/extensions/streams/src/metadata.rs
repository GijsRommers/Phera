//! `is_file('link')` follows a symlink. `lstat('link')` describes the link itself.

use std::borrow::Cow;
use std::fs::{self, Metadata};
use std::future::ready;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::Path;

use phera_extension_api::{
    ArrayKey, Context, FunctionEntry, InternedStr, LocalFuture, MethodEnv, NativeError,
    NativeResult, Param, ParamType, Registry, RowShape, Value, args,
};
use rustix::fs::{Access, access, statvfs};

use crate::errors::{check_path, reason, warn_false, wrapper_warning};
use crate::handles::{FILENAME, STREAM};
use crate::request::{directory, path};
use crate::resource::{argument_resource, stream_arg, with_stream};
use crate::user_wrappers::{self, UserWrapper};
use crate::wrapper::Target;

pub fn register(registry: &mut Registry) {
    const DIRECTORY: &[Param] = &[Param::new("directory", ParamType::String)];
    const PATH: &[Param] = &[Param::new("path", ParamType::String)];
    const CACHE: &[Param] = &[
        Param::new("clear_realpath_cache", ParamType::Bool).optional(),
        FILENAME.optional(),
    ];
    for entry in [
        FunctionEntry::asynchronous("file_exists", &[FILENAME], file_exists),
        FunctionEntry::asynchronous("is_file", &[FILENAME], is_file),
        FunctionEntry::asynchronous("is_dir", &[FILENAME], is_dir),
        FunctionEntry::asynchronous("is_link", &[FILENAME], is_link),
        FunctionEntry::asynchronous("is_readable", &[FILENAME], is_readable),
        FunctionEntry::asynchronous("is_writable", &[FILENAME], is_writable),
        FunctionEntry::asynchronous("is_writeable", &[FILENAME], is_writeable),
        FunctionEntry::asynchronous("is_executable", &[FILENAME], is_executable),
        FunctionEntry::asynchronous("filesize", &[FILENAME], filesize),
        FunctionEntry::asynchronous("filemtime", &[FILENAME], filemtime),
        FunctionEntry::asynchronous("fileatime", &[FILENAME], fileatime),
        FunctionEntry::asynchronous("filectime", &[FILENAME], filectime),
        FunctionEntry::asynchronous("fileperms", &[FILENAME], fileperms),
        FunctionEntry::asynchronous("fileinode", &[FILENAME], fileinode),
        FunctionEntry::asynchronous("fileowner", &[FILENAME], fileowner),
        FunctionEntry::asynchronous("filegroup", &[FILENAME], filegroup),
        FunctionEntry::asynchronous("filetype", &[FILENAME], filetype),
        FunctionEntry::asynchronous("stat", &[FILENAME], stat),
        FunctionEntry::asynchronous("lstat", &[FILENAME], lstat),
        FunctionEntry::asynchronous("fstat", &[STREAM], fstat),
        FunctionEntry::sync("clearstatcache", CACHE, crate::user_stat::clear),
        FunctionEntry::sync("realpath", PATH, realpath),
        FunctionEntry::sync("disk_free_space", DIRECTORY, disk_free_space),
        FunctionEntry::sync("diskfreespace", DIRECTORY, diskfreespace),
        FunctionEntry::sync("disk_total_space", DIRECTORY, disk_total_space),
    ] {
        registry.function(entry);
    }
    register_quiet(registry);
}

/// The questions about an ordinary path need no warning and no PHP code, so
/// the interpreter loop asks them itself: `file_exists($path)` is one system
/// call. A path of a stream wrapper, and a failure to report, go to the
/// functions above.
fn register_quiet(registry: &mut Registry) {
    macro_rules! quiet {
        ($($name:literal => $query:expr),* $(,)?) => {
            $(registry.register_quiet($name, |env, slots| $query.quiet_path(env, slots));)*
        };
    }
    quiet! {
        "file_exists" => Query::Access(Access::EXISTS),
        "is_readable" => Query::Access(Access::READ_OK),
        "is_writable" => Query::Access(Access::WRITE_OK),
        "is_writeable" => Query::Access(Access::WRITE_OK),
        "is_executable" => Query::Access(Access::EXEC_OK),
        "is_file" => Query::IsFile,
        "is_dir" => Query::IsDirectory,
        "is_link" => Query::IsLink,
        "filetype" => Query::Type,
        "stat" => Query::Stat,
        "lstat" => Query::LinkStat,
        "filesize" => Query::Field(StatField::Size),
        "filemtime" => Query::Field(StatField::Mtime),
        "fileatime" => Query::Field(StatField::Atime),
        "filectime" => Query::Field(StatField::Ctime),
        "fileperms" => Query::Field(StatField::Mode),
        "fileinode" => Query::Field(StatField::Inode),
        "fileowner" => Query::Field(StatField::Uid),
        "filegroup" => Query::Field(StatField::Gid),
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Query {
    Access(Access),
    IsFile,
    IsDirectory,
    IsLink,
    Type,
    Stat,
    LinkStat,
    Field(StatField),
}

enum StatPath {
    Ready(NativeResult),
    Wrapper(UserWrapper),
}

impl Query {
    pub(crate) fn quiet(self) -> bool {
        matches!(
            self,
            Self::Access(_) | Self::IsFile | Self::IsDirectory | Self::IsLink
        )
    }

    pub(crate) fn follow(self) -> bool {
        !matches!(self, Self::IsLink | Self::LinkStat | Self::Type)
    }

    /// The answer for an ordinary path, or `None` for the general function to
    /// find it: another kind of path, a registered stream wrapper, or
    /// anything PHP warns about.
    fn quiet_path(self, env: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
        let [Some(name)] = slots else {
            return None;
        };
        let name = name.as_str_bytes()?;
        if name.is_empty() {
            return Some(Value::Bool(false));
        }
        if name.contains(&0) {
            return self.quiet().then_some(Value::Bool(false));
        }
        let Target::File(file) = Target::parse(name) else {
            return None;
        };
        let state = env.native().state();
        if state
            .get::<crate::request::Files>()
            .is_some_and(|files| files.wrappers.is_some())
        {
            return None;
        }
        let file = path(file);
        let resolved = if file.is_absolute() {
            Cow::Borrowed(file)
        } else {
            let directory = state.get_or_default::<phera_extension_api::WorkingDirectory>();
            Cow::Owned(directory.resolve(file).ok()?)
        };
        match self.look_up(&resolved) {
            Some(answer) => answer.ok(),
            None => self.quiet().then_some(Value::Bool(false)),
        }
    }

    /// What the file system says of `path`; `None` when it has no such file.
    fn look_up(self, path: &Path) -> Option<NativeResult> {
        if let Self::Access(mode) = self {
            return Some(Ok(Value::Bool(access(path, mode).is_ok())));
        }
        let metadata = if self.follow() {
            fs::metadata(path)
        } else {
            fs::symlink_metadata(path)
        };
        Some(self.value(&metadata.ok()?))
    }

    fn run<'a>(
        self,
        context: &'a mut dyn Context,
        args: Vec<Value>,
        function: &'static str,
    ) -> LocalFuture<'a, NativeResult> {
        match self.local_path(context, args::bytes(&args, 0), function, false) {
            StatPath::Ready(result) => Box::pin(ready(result)),
            StatPath::Wrapper(wrapper) => Box::pin(async move {
                crate::user_stat::url_stat(
                    context,
                    wrapper,
                    args::bytes(&args, 0),
                    function,
                    self,
                    false,
                )
                .await
            }),
        }
    }

    pub(crate) async fn path_async(
        self,
        context: &mut dyn Context,
        name: &[u8],
        function: &str,
        throws: bool,
    ) -> NativeResult {
        match self.local_path(context, name, function, throws) {
            StatPath::Ready(result) => result,
            StatPath::Wrapper(wrapper) => {
                crate::user_stat::url_stat(context, wrapper, name, function, self, throws).await
            }
        }
    }

    /// Built-in paths finish here. A user wrapper needs an asynchronous PHP call.
    fn local_path(
        self,
        context: &mut dyn Context,
        name: &[u8],
        function: &str,
        throws: bool,
    ) -> StatPath {
        let Some(target) = self.target(context, name, function) else {
            return StatPath::Ready(Ok(Value::Bool(false)));
        };
        if !matches!(target, Target::RemoteFile)
            && let Some(wrappers) = user_wrappers::active(context)
        {
            if let Some(wrapper) = wrappers.locate(name) {
                return StatPath::Wrapper(wrapper);
            }
            if matches!(target, Target::File(_)) && wrappers.get(b"file").is_none() {
                return StatPath::Ready(self.failed(context, name, function, throws));
            }
        }
        StatPath::Ready(self.builtin_path(context, target, name, function, throws))
    }

    pub(crate) fn path(
        self,
        context: &mut dyn Context,
        name: &[u8],
        function: &str,
        throws: bool,
    ) -> NativeResult {
        let Some(target) = self.target(context, name, function) else {
            return Ok(Value::Bool(false));
        };
        self.builtin_path(context, target, name, function, throws)
    }

    fn target<'a>(
        self,
        context: &mut dyn Context,
        name: &'a [u8],
        function: &str,
    ) -> Option<Target<'a>> {
        if name.is_empty() {
            return None;
        }
        // Unlike the path-typed APIs, PHP's stat family parses an ordinary string.
        if name.contains(&0) {
            if !self.quiet() {
                context.warning(format!("{function}(): Filename contains null byte"));
            }
            return None;
        }
        Some(Target::parse(name))
    }

    fn builtin_path(
        self,
        context: &mut dyn Context,
        target: Target<'_>,
        name: &[u8],
        function: &str,
        throws: bool,
    ) -> NativeResult {
        let file = match target {
            Target::File(file) => Some(file),
            Target::Unavailable(scheme) => {
                wrapper_warning(context, function, scheme);
                Some(name)
            }
            _ => None,
        };
        let resolved = file.map(path).and_then(|file| {
            if file.is_absolute() {
                Some(Cow::Borrowed(file))
            } else {
                directory(context).resolve(file).ok().map(Cow::Owned)
            }
        });
        if let Some(answer) = resolved.and_then(|path| self.look_up(&path)) {
            return answer;
        }
        self.failed(context, name, function, throws)
    }

    pub(crate) fn failed(
        self,
        context: &mut dyn Context,
        name: &[u8],
        function: &str,
        throws: bool,
    ) -> NativeResult {
        if self.quiet() {
            return Ok(Value::Bool(false));
        }
        let operation = if self.follow() { "stat" } else { "Lstat" };
        let message = format!(
            "{function}(): {operation} failed for {}",
            String::from_utf8_lossy(name)
        );
        if throws {
            Err(NativeError::throw("RuntimeException", message))
        } else {
            warn_false(context, message)
        }
    }

    fn value(self, meta: &Metadata) -> NativeResult {
        Ok(match self {
            Self::IsFile => Value::Bool(meta.is_file()),
            Self::IsDirectory => Value::Bool(meta.is_dir()),
            Self::IsLink => Value::Bool(meta.is_symlink()),
            Self::Type => Value::from(file_type(meta.file_type())),
            Self::Field(field) => Value::Int(match field {
                StatField::Inode => meta.ino() as i64,
                StatField::Mode => i64::from(meta.mode()),
                StatField::Uid => i64::from(meta.uid()),
                StatField::Gid => i64::from(meta.gid()),
                StatField::Size => meta.len() as i64,
                StatField::Atime => meta.atime(),
                StatField::Mtime => meta.mtime(),
                StatField::Ctime => meta.ctime(),
            }),
            Self::Stat | Self::LinkStat => return stat_array(metadata_fields(meta)),
            Self::Access(_) => Value::Bool(true),
        })
    }
}

fn file_type(kind: fs::FileType) -> &'static str {
    match kind {
        kind if kind.is_file() => "file",
        kind if kind.is_dir() => "dir",
        kind if kind.is_symlink() => "link",
        kind if kind.is_fifo() => "fifo",
        kind if kind.is_socket() => "socket",
        kind if kind.is_char_device() => "char",
        kind if kind.is_block_device() => "block",
        _ => "unknown",
    }
}

fn file_exists(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Access(Access::EXISTS).run(context, args, "file_exists")
}
fn is_readable(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Access(Access::READ_OK).run(context, args, "is_readable")
}
fn is_writable(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Access(Access::WRITE_OK).run(context, args, "is_writable")
}
fn is_writeable(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Access(Access::WRITE_OK).run(context, args, "is_writeable")
}
fn is_executable(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Access(Access::EXEC_OK).run(context, args, "is_executable")
}
fn is_file(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::IsFile.run(context, args, "is_file")
}
fn is_dir(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::IsDirectory.run(context, args, "is_dir")
}
fn is_link(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::IsLink.run(context, args, "is_link")
}
fn filetype(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Type.run(context, args, "filetype")
}
fn stat(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Stat.run(context, args, "stat")
}
fn lstat(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::LinkStat.run(context, args, "lstat")
}
fn filesize(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Field(StatField::Size).run(context, args, "filesize")
}
fn filemtime(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Field(StatField::Mtime).run(context, args, "filemtime")
}
fn fileatime(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Field(StatField::Atime).run(context, args, "fileatime")
}
fn filectime(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Field(StatField::Ctime).run(context, args, "filectime")
}
fn fileperms(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Field(StatField::Mode).run(context, args, "fileperms")
}
fn fileinode(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Field(StatField::Inode).run(context, args, "fileinode")
}
fn fileowner(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Field(StatField::Uid).run(context, args, "fileowner")
}
fn filegroup(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Query::Field(StatField::Gid).run(context, args, "filegroup")
}

pub(crate) fn metadata_fields(meta: &Metadata) -> [i64; 13] {
    [
        meta.dev() as i64,
        meta.ino() as i64,
        i64::from(meta.mode()),
        meta.nlink() as i64,
        i64::from(meta.uid()),
        i64::from(meta.gid()),
        meta.rdev() as i64,
        meta.len() as i64,
        meta.atime(),
        meta.mtime(),
        meta.ctime(),
        meta.blksize() as i64,
        meta.blocks() as i64,
    ]
}

#[derive(Clone, Copy)]
pub(crate) enum StatField {
    Inode = 1,
    Mode = 2,
    Uid = 4,
    Gid = 5,
    Size = 7,
    Atime = 8,
    Mtime = 9,
    Ctime = 10,
}

pub(crate) const STAT_NAMES: [&str; 13] = [
    "dev", "ino", "mode", "nlink", "uid", "gid", "rdev", "size", "atime", "mtime", "ctime",
    "blksize", "blocks",
];

pub(crate) fn stat_array(fields: [i64; 13]) -> NativeResult {
    Ok(stat_value(fields))
}

pub(crate) fn stat_value(fields: [i64; 13]) -> Value {
    thread_local! {
        static SHAPE: RowShape = {
            let keys = (0..13_i64)
                .map(ArrayKey::Int)
                .chain(STAT_NAMES.into_iter().map(|name| {
                    InternedStr::try_intern(name.as_bytes())
                        .map_or_else(|| ArrayKey::str(name), ArrayKey::Interned)
                }));
            RowShape::new(keys).expect("stat keys are distinct")
        };
    }
    SHAPE.with(|shape| Value::from(shape.row(fields.into_iter().chain(fields).map(Value::Int))))
}

fn fstat(context: &mut dyn Context, args: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let resource = argument_resource(args::value(&args, 0), "fstat", "#1 ($stream)")?;
        if let Some(file) = crate::user_file::resource_file(resource) {
            return match file.stat(context, "fstat").await? {
                Some(Value::Array(fields)) => {
                    stat_array(crate::user_stat::fields(context, &fields)?)
                }
                _ => Ok(Value::Bool(false)),
            };
        }
        fstat_native(resource, &args)
    })
}

fn fstat_native(resource: &phera_extension_api::value::Resource, args: &[Value]) -> NativeResult {
    if crate::directory::is_open(resource) {
        return Ok(Value::Bool(false));
    }
    let stream = stream_arg(args, "fstat")?;
    let fields = with_stream(stream, |stream| {
        if let Ok(meta) = stream.metadata() {
            Some(metadata_fields(&meta))
        } else {
            stream
                .memory_size()
                .map(|size| [12, 0, 0o100666, 1, 0, 0, -1, size as i64, 0, 0, 0, -1, -1])
        }
    })?;
    fields.map_or(Ok(Value::Bool(false)), stat_array)
}

fn realpath(context: &mut dyn Context, args: &[Value]) -> NativeResult {
    let name = args::bytes(args, 0);
    check_path("realpath", "#1 ($path)", name)?;
    Ok(real_path(context, name))
}

pub(crate) fn real_path(context: &mut dyn Context, name: &[u8]) -> Value {
    use std::os::unix::ffi::OsStringExt;
    crate::realpath::resolve(context, name).map_or(Value::Bool(false), |path| {
        Value::from(path.into_os_string().into_vec())
    })
}

fn disk_free_space(context: &mut dyn Context, args: &[Value]) -> NativeResult {
    disk_space(context, args, "disk_free_space", |stats| stats.f_bavail)
}
fn diskfreespace(context: &mut dyn Context, args: &[Value]) -> NativeResult {
    disk_space(context, args, "diskfreespace", |stats| stats.f_bavail)
}
fn disk_total_space(context: &mut dyn Context, args: &[Value]) -> NativeResult {
    disk_space(context, args, "disk_total_space", |stats| stats.f_blocks)
}
fn disk_space(
    context: &mut dyn Context,
    args: &[Value],
    function: &str,
    field: fn(&rustix::fs::StatVfs) -> u64,
) -> NativeResult {
    let name = args::bytes(args, 0);
    check_path(function, "#1 ($directory)", name)?;
    if name.is_empty() {
        return Ok(Value::Bool(false));
    }
    let result = directory(context)
        .resolve(path(name))
        .and_then(|name| statvfs(name).map_err(Into::into));
    match result {
        Ok(stats) => Ok(Value::Float(field(&stats) as f64 * stats.f_frsize as f64)),
        Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => Ok(Value::Bool(false)),
        Err(error) => warn_false(context, format!("{function}(): {}", reason(&error))),
    }
}
