//! Evidence collected by the cold prefix observer. A stat taken at the end
//! of the request alone could describe a different file from the one PHP
//! saw. Check the actual return register before allowing another instruction.
use crate::{RelativeInclude, Snapshot, Vm};
use phera_bytecode::Reg;
use phera_value::Value;
use rustix::fs::{Access, access};
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

const MAX_CHECKS: usize = 64;

#[derive(Default)]
pub(super) struct Dependencies {
    files: Vec<Check>,
    relative: Vec<(usize, RelativeInclude)>,
}

pub(super) struct Pending {
    path: PathBuf,
    dst: Reg,
    query: Query,
}

#[derive(Clone, Copy)]
enum Query {
    Exists,
    Readable,
    File,
    Directory,
    Mtime,
    Stat,
    Realpath,
}

struct Check {
    path: PathBuf,
    stamp: Option<Stamp>,
    result: ResultGuard,
}

#[derive(PartialEq)]
struct Stamp {
    dev: u64,
    ino: u64,
    mode: u32,
    size: u64,
    mtime: (i64, i64),
    ctime: (i64, i64),
}

impl From<&Metadata> for Stamp {
    fn from(m: &Metadata) -> Self {
        Self {
            dev: m.dev(),
            ino: m.ino(),
            mode: m.mode(),
            size: m.len(),
            mtime: (m.mtime(), m.mtime_nsec()),
            ctime: (m.ctime(), m.ctime_nsec()),
        }
    }
}

enum ResultGuard {
    Missing,
    Access(Access, bool),
    Metadata,
    Stat(Box<[i64; 13]>),
    Realpath(Option<PathBuf>),
}

// The numeric and named keys of stat() expose these same fields, including
// atime, which most other predicates do not observe.
fn fields(m: &Metadata) -> [i64; 13] {
    [
        m.dev() as i64,
        m.ino() as i64,
        i64::from(m.mode()),
        m.nlink() as i64,
        i64::from(m.uid()),
        i64::from(m.gid()),
        m.rdev() as i64,
        m.len() as i64,
        m.atime(),
        m.mtime(),
        m.ctime(),
        m.blksize() as i64,
        m.blocks() as i64,
    ]
}

fn metadata(path: &Path) -> Option<Option<Metadata>> {
    match fs::metadata(path) {
        Ok(m) if m.is_file() || m.is_dir() => Some(Some(m)),
        Err(e) if e.kind() == ErrorKind::NotFound => Some(None),
        _ => None,
    }
}

impl Pending {
    pub(super) fn start(vm: &Vm, name: &str, value: &Value, dst: Reg) -> Option<Self> {
        let query = match name {
            "file_exists" => Query::Exists,
            "is_readable" => Query::Readable,
            "is_file" => Query::File,
            "is_dir" => Query::Directory,
            "filemtime" => Query::Mtime,
            "stat" => Query::Stat,
            "realpath"
                if vm
                    .ini_get(b"open_basedir")
                    .is_none_or(|v| v.as_bytes().is_empty()) =>
            {
                Query::Realpath
            }
            _ => return None,
        };
        let path = std::str::from_utf8(value.as_str_bytes()?).ok()?;
        if !path.starts_with('/') || path.contains('\0') {
            return None;
        }
        Some(Self {
            path: path.into(),
            dst,
            query,
        })
    }

    pub(super) fn finish(self, vm: &Vm, deps: &mut Dependencies) -> bool {
        let value = vm.get(self.dst);
        let Some(meta) = metadata(&self.path) else {
            return false;
        };
        let m = meta.as_ref();
        let boolean = |expected| matches!(&value, Value::Boolean(b) if b.get() == expected);
        let result = match self.query {
            Query::Exists | Query::Readable => {
                let mode = if matches!(self.query, Query::Exists) {
                    Access::EXISTS
                } else {
                    Access::READ_OK
                };
                let answer = access(&self.path, mode).is_ok();
                if !boolean(answer) {
                    return false;
                }
                ResultGuard::Access(mode, answer)
            }
            Query::File if boolean(m.is_some_and(Metadata::is_file)) => ResultGuard::Metadata,
            Query::Directory if boolean(m.is_some_and(Metadata::is_dir)) => ResultGuard::Metadata,
            Query::Mtime if matches!(&value, Value::Int(t) if Some(*t) == m.map(MetadataExt::mtime)) => {
                ResultGuard::Metadata
            }
            Query::Stat => {
                let (Some(m), Value::Array(a)) = (m, &value) else {
                    return false;
                };
                let stat = fields(m);
                if !stat
                    .iter()
                    .enumerate()
                    .all(|(i, x)| matches!(a.get_int(i as i64), Some(Value::Int(v)) if v == x))
                {
                    return false;
                }
                ResultGuard::Stat(Box::new(stat))
            }
            Query::Realpath => {
                let resolved = self.path.canonicalize().ok();
                match &resolved {
                    Some(p) if value.as_str_bytes() == Some(p.as_os_str().as_encoded_bytes()) => {}
                    None if m.is_none() && boolean(false) => {}
                    _ => return false,
                }
                ResultGuard::Realpath(resolved)
            }
            _ => return false,
        };
        deps.files.push(Check {
            path: self.path,
            stamp: m.map(Stamp::from),
            result,
        });
        true
    }
}

impl Dependencies {
    pub(super) fn checks(&self) -> usize {
        self.files.len()
    }

    pub(super) fn truncate(&mut self, paths: usize, checks: usize) {
        self.files.truncate(checks);
        self.relative.retain(|(index, _)| *index < paths);
    }

    pub(super) fn full(&self) -> bool {
        self.files.len() >= MAX_CHECKS
    }

    /// These queries still run in the fork to preserve PHP cache effects.
    pub(super) fn realpath_calls(&self) -> usize {
        self.files
            .iter()
            .filter(|check| matches!(check.result, ResultGuard::Realpath(_)))
            .count()
    }

    // Only the first ordinary file can win. Refuse ambiguous candidates
    // (permissions, wrappers, non-files) and retain all preceding misses.
    pub(super) fn relative_source(&mut self, vm: &Vm, name: &str, index: usize) -> Option<PathBuf> {
        use crate::include_lookup::{IncludeDirectory, IncludeLookup, path_spelling};
        use phera_extension_api::WorkingDirectory;
        if name.contains(':') || name.is_empty() {
            return None;
        }
        let cwd = vm.state.get::<WorkingDirectory>()?.path()?.to_owned();
        let search = !(name.starts_with("./") || name.starts_with("../"));
        let lookup = IncludeLookup::Relative(RelativeInclude {
            name: name.into(),
            cwd: IncludeDirectory::Known(cwd),
            caller: if search {
                Path::new(&vm.location().file).parent().map(Path::to_owned)
            } else {
                None
            },
            include_path: search.then(|| path_spelling(vm.include_path().as_bytes()).into_owned()),
        });
        let mut missing = Vec::new();
        for path in lookup.candidates() {
            if !path.is_absolute() || self.files.len() + missing.len() >= MAX_CHECKS {
                return None;
            }
            match metadata(&path)? {
                None => missing.push(Check {
                    path,
                    stamp: None,
                    result: ResultGuard::Missing,
                }),
                Some(m) if m.is_file() => {
                    let IncludeLookup::Relative(key) = lookup else {
                        return None;
                    };
                    self.relative.push((index, key));
                    self.files.extend(missing);
                    return Some(path);
                }
                _ => return None,
            }
        }
        None
    }
}

impl Check {
    fn valid(&self) -> bool {
        let Some(m) = metadata(&self.path) else {
            return false;
        };
        if m.as_ref().map(Stamp::from) != self.stamp {
            return false;
        }
        match &self.result {
            ResultGuard::Missing | ResultGuard::Metadata => true,
            ResultGuard::Access(mode, expected) => access(&self.path, *mode).is_ok() == *expected,
            ResultGuard::Stat(expected) => m.is_some_and(|m| fields(&m) == **expected),
            ResultGuard::Realpath(expected) => self.path.canonicalize().ok() == *expected,
        }
    }
}

impl Snapshot {
    /// Relative lookup key, when a source depended on include_path.
    pub fn prefix_relative(&self, index: usize) -> Option<&RelativeInclude> {
        self.dependencies
            .relative
            .iter()
            .find(|(i, _)| *i == index)
            .map(|(_, key)| key)
    }

    /// Check positive and negative predicates before using an automatic prefix.
    pub fn prefix_dependencies_valid(&self) -> bool {
        self.dependencies.files.iter().all(Check::valid)
    }

    /// PHP exposes cache contents and expiration through realpath_cache_get.
    /// The fork must perform the same native lookups, in order, even when
    /// the filesystem still resolves every spelling to the same target.
    pub fn fork_prefix(&self) -> Option<Box<Vm>> {
        let mut vm = self.fork().ok()?;
        for check in &self.dependencies.files {
            let ResultGuard::Realpath(expected) = &check.result else {
                continue;
            };
            let body = vm
                .registry
                .get_function("realpath")
                .and_then(|f| f.handler.sync_body())?;
            let argument = Value::from(check.path.as_os_str().as_encoded_bytes().to_vec());
            let value = body.call(&mut *vm, &[argument]).ok()?;
            match expected {
                Some(p) if value.as_str_bytes() == Some(p.as_os_str().as_encoded_bytes()) => {}
                None if matches!(value, Value::Boolean(b) if !b.get()) => {}
                _ => return None,
            }
        }
        Some(vm)
    }
}
