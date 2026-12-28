//! PHP keeps successful absolute path resolutions on the worker. A request
//! owns its cwd, never a relative cache key or another request's PHP values.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use phera_extension_api::{
    ArrayKey, Context, NativeResult, PhpArray, RequestState, Value, ini::parse_quantity,
};

use crate::request::{Files, bytes, directory, files, path};

/// Clones share a worker's cache, including in snapshot forks. Standalone
/// scripts allocate their own on first use.
#[derive(Clone, Default)]
pub struct RealpathCache(Rc<RefCell<Option<Cache>>>);

impl RealpathCache {
    pub fn attach(&self, state: &mut RequestState) {
        state.get_or_default::<Files>().realpaths = Some(self.clone());
    }
}

pub(crate) fn resolve(context: &mut dyn Context, name: &[u8]) -> Option<PathBuf> {
    let owned;
    let absolute = if name.starts_with(b"/") {
        name
    } else {
        owned = directory(context).resolve(path(name)).ok()?;
        bytes(&owned)
    };
    if let Some(roots) = context.ini_get(b"open_basedir").filter(|s| !s.is_empty()) {
        // A restricted request must neither reuse nor publish worker paths.
        let resolved = crate::request::canonical(path(absolute)).ok()?;
        for root in std::env::split_paths(path(roots.as_bytes()).as_os_str()) {
            if !root.as_os_str().is_empty()
                && let Ok(root) = directory(context)
                    .resolve(&root)
                    .and_then(|p| p.canonicalize())
                && resolved.starts_with(root)
            {
                return Some(resolved);
            }
        }
        context.warning(format!(
            "realpath(): open_basedir restriction in effect. File({}) is not within the allowed path(s): ({})",
            resolved.display(), roots.to_string_lossy()
        ));
        return None;
    }
    cached(context, absolute, Resolution::Existing)
}

/// Include searches require an existing file, just like realpath().
pub(crate) fn expand(context: &mut dyn Context, absolute: &Path) -> Option<PathBuf> {
    if restricted(context) {
        return crate::request::canonical(absolute).ok();
    }
    cached(context, bytes(absolute), Resolution::Existing)
}

/// PHP expands paths before opening a stream or creating a link. Missing
/// components are kept for the OS but never cached.
pub(crate) fn expand_filepath(context: &mut dyn Context, absolute: &Path) -> Option<PathBuf> {
    let name = bytes(absolute);
    let mut expanded = if restricted(context) {
        // Resolve even dangling destinations without consulting or
        // populating the worker's cache. The default has a zero byte limit.
        Cache::default()
            .resolve(name, Resolution::FilePath, false, 0, &mut 0)?
            .0
    } else {
        cached(context, name, Resolution::FilePath)?
    };
    // A trailing slash must still require a directory.
    if name.ends_with(b"/") {
        expanded.push("");
    }
    Some(expanded)
}

fn restricted(context: &dyn Context) -> bool {
    context
        .ini_get(b"open_basedir")
        .is_some_and(|s| !s.is_empty())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Resolution {
    Existing,
    FilePath,
}

fn cached(context: &mut dyn Context, absolute: &[u8], mode: Resolution) -> Option<PathBuf> {
    with_cache(context, |cache, now| {
        cache
            .resolve(absolute, mode, false, now, &mut 0)
            .map(|(resolved, _)| resolved)
    })
}

fn with_cache<T>(context: &mut dyn Context, action: impl FnOnce(&mut Cache, i64) -> T) -> T {
    let state = files(context);
    let handle = state
        .realpaths
        .get_or_insert_with(RealpathCache::default)
        .clone();
    let first = !std::mem::replace(&mut state.entry_resolved, true);
    let mut slot = handle.0.borrow_mut();
    let cache = slot.get_or_insert_with(|| Cache::new(context));
    let now = if cache.ttl == 0 {
        -1
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64
    };
    // PHP opens the entry script before executing it. Phera may have its
    // bytecode already, so defer this work until a path operation needs it.
    if first
        && cache.limit > 0
        && let Some(entry) = context.entry_script_path()
    {
        cache.resolve(bytes(&entry), Resolution::Existing, false, now, &mut 0);
    }
    action(cache, now)
}

pub(crate) fn clear(context: &mut dyn Context, name: Option<&[u8]>) {
    if let Some(name) = name {
        if !restricted(context) {
            with_cache(context, |cache, _| cache.remove(name));
        }
    } else {
        let state = files(context);
        state.entry_resolved = true;
        if let Some(handle) = &state.realpaths {
            *handle.0.borrow_mut() = None;
        }
    }
}

fn inspect<T: Default>(context: &mut dyn Context, read: impl FnOnce(&Cache) -> T) -> T {
    if restricted(context) {
        return T::default();
    }
    with_cache(context, |cache, _| read(cache))
}

pub(crate) fn size(context: &mut dyn Context, _: &[Value]) -> NativeResult {
    Ok(Value::Int(inspect(context, |cache| cache.used as i64)))
}

pub(crate) fn entries(context: &mut dyn Context, _: &[Value]) -> NativeResult {
    Ok(Value::from(inspect(context, Cache::entries)))
}

// Zend exposes the bucket order, hash and byte charge to PHP. On 64-bit
// Unix the bucket header occupies 48 bytes, including alignment padding.
const BUCKETS: usize = 1024;
const HEADER: usize = 48;
const MAX_PATH: usize = if cfg!(target_os = "linux") {
    4096
} else {
    1024
};

fn key(name: &[u8]) -> u64 {
    name.iter().fold(2_166_136_261_u64, |hash, &byte| {
        hash.wrapping_mul(16_777_619) ^ (byte as i8 as u64)
    })
}

struct Entry {
    hash: u64,
    name: Box<[u8]>,
    // The usual case is a canonical input, needing just one copy.
    target: Option<Box<[u8]>>,
    expires: i64,
    is_dir: bool,
}

impl Entry {
    fn resolved(&self) -> &[u8] {
        self.target.as_deref().unwrap_or(&self.name)
    }

    fn charge(&self) -> usize {
        HEADER + self.name.len() + 1 + self.target.as_ref().map_or(0, |p| p.len() + 1)
    }
}

#[derive(Default)]
struct Cache {
    buckets: Vec<Vec<Entry>>,
    used: usize,
    limit: usize,
    ttl: i64,
}

impl Cache {
    fn new(context: &dyn Context) -> Self {
        let setting = |name, default| {
            context
                .ini_get(name)
                .map_or(default, |s| parse_quantity(s.as_bytes()).0)
        };
        let limit = setting(b"realpath_cache_size", 4096 * 1024).max(0) as usize;
        let ttl = setting(b"realpath_cache_ttl", 120);
        Self {
            limit,
            ttl,
            ..Self::default()
        }
    }

    fn remove(&mut self, name: &[u8]) {
        if let Some(bucket) = self.buckets.get_mut(key(name) as usize % BUCKETS)
            && let Some(i) = bucket.iter().position(|entry| &*entry.name == name)
        {
            self.used -= bucket.remove(i).charge();
        }
    }

    fn lookup(&mut self, hash: u64, name: &[u8], now: i64) -> Option<&Entry> {
        let bucket = self.buckets.get_mut(hash as usize % BUCKETS)?;
        // Expiration is lazy. Inspection alone must not prune old entries.
        for i in (0..bucket.len()).rev() {
            if self.ttl != 0 && bucket[i].expires < now {
                self.used -= bucket.remove(i).charge();
            } else if bucket[i].hash == hash && &*bucket[i].name == name {
                return Some(&bucket[i]);
            }
        }
        None
    }

    fn add(&mut self, hash: u64, name: &[u8], resolved: &[u8], is_dir: bool, now: i64) {
        let charge = HEADER
            + name.len()
            + 1
            + if name == resolved {
                0
            } else {
                resolved.len() + 1
            };
        if charge > self.limit - self.used {
            return;
        }
        if self.buckets.is_empty() {
            self.buckets.resize_with(BUCKETS, Vec::new);
        }
        self.buckets[hash as usize % BUCKETS].push(Entry {
            hash,
            name: name.into(),
            target: (name != resolved).then(|| resolved.into()),
            expires: now.wrapping_add(self.ttl),
            is_dir,
        });
        self.used += charge;
    }

    fn entries(&self) -> PhpArray {
        let mut result = PhpArray::new();
        for entry in self.buckets.iter().flat_map(|bucket| bucket.iter().rev()) {
            let hash = match i64::try_from(entry.hash) {
                Ok(hash) => Value::Int(hash),
                Err(_) => Value::Float(entry.hash as f64),
            };
            let mut fields = PhpArray::with_capacity(4);
            fields.insert(ArrayKey::str("key"), hash);
            fields.insert(ArrayKey::str("is_dir"), Value::Bool(entry.is_dir));
            fields.insert(
                ArrayKey::str("realpath"),
                Value::from(entry.resolved().to_vec()),
            );
            fields.insert(ArrayKey::str("expires"), Value::Int(entry.expires));
            result.insert(ArrayKey::str(entry.name.to_vec()), Value::from(fields));
        }
        result
    }

    /// Probe the exact spelling first, then its parents. Work back down
    /// only after reaching a known directory. This retains PHP's order of
    /// admission at a small byte limit, and avoids caching failed lookups.
    fn resolve(
        &mut self,
        name: &[u8],
        mode: Resolution,
        mut directory: bool,
        now: i64,
        links: &mut u8,
    ) -> Option<(PathBuf, bool)> {
        if name.len() >= MAX_PATH - 1 || !name.starts_with(b"/") {
            return None;
        }
        enum Step {
            Parent,
            Append {
                end: usize,
                start: usize,
                hash: u64,
                is_dir: Option<bool>,
            },
        }
        let mut pending = Vec::new();
        let mut prefix = name;
        let (mut resolved, mut is_dir) = loop {
            if prefix.len() <= 1 {
                break (PathBuf::from("/"), true);
            }
            let slash = prefix.iter().rposition(|&b| b == b'/')?;
            let start = slash + 1;
            match &prefix[start..] {
                b"" | b"." => {}
                b".." => pending.push(Step::Parent),
                _ => {
                    let hash = key(prefix);
                    if let Some(entry) = self.lookup(hash, prefix, now) {
                        if directory && !entry.is_dir {
                            return None;
                        }
                        break (path(entry.resolved()).to_owned(), entry.is_dir);
                    }
                    let is_dir = match std::fs::symlink_metadata(path(prefix)) {
                        // Continue up to the nearest existing ancestor. Only
                        // components with metadata qualify for admission.
                        Err(_) if mode == Resolution::FilePath => None,
                        Err(_) => return None,
                        Ok(metadata) if metadata.is_symlink() => {
                            if *links == 32 {
                                return None;
                            }
                            *links += 1;
                            let target = std::fs::read_link(path(prefix)).ok()?;
                            let target = path(&prefix[..start]).join(target);
                            let (resolved, is_dir) =
                                self.resolve(bytes(&target), mode, directory, now, links)?;
                            self.add(hash, prefix, bytes(&resolved), is_dir, now);
                            break (resolved, is_dir);
                        }
                        Ok(metadata) => Some(metadata.is_dir()),
                    };
                    if directory && is_dir == Some(false) {
                        return None;
                    }
                    pending.push(Step::Append {
                        end: prefix.len(),
                        start,
                        hash,
                        is_dir,
                    });
                }
            }
            prefix = &prefix[..slash];
            directory = true;
        };
        for step in pending.into_iter().rev() {
            match step {
                Step::Parent => {
                    resolved.pop();
                    is_dir = true;
                }
                Step::Append {
                    end,
                    start,
                    hash,
                    is_dir: dir,
                } => {
                    resolved.push(path(&name[start..end]));
                    if bytes(&resolved).len() >= MAX_PATH - 1 {
                        return None;
                    }
                    is_dir = dir.unwrap_or(false);
                    if let Some(dir) = dir {
                        self.add(hash, &name[..end], bytes(&resolved), dir, now);
                    }
                }
            }
        }
        Some((resolved, is_dir))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache(limit: usize, ttl: i64) -> Cache {
        Cache {
            limit,
            ttl,
            ..Cache::default()
        }
    }

    #[test]
    fn exact_limit_and_lazy_expiration() {
        let name = b"/item";
        let hash = key(name);
        let capacity = HEADER + name.len() + 1;
        let mut paths = cache(capacity, 10);
        paths.add(hash, name, name, false, 100);
        assert_eq!(paths.used, capacity);
        paths.add(key(b"/x"), b"/x", b"/x", false, 101);
        assert!(paths.lookup(key(b"/x"), b"/x", 101).is_none());
        assert!(paths.lookup(hash, name, 110).is_some());
        assert_eq!(paths.entries().len(), 1);
        assert!(paths.lookup(hash, name, 111).is_none());
        assert_eq!(paths.used, 0);
        paths.add(hash, name, b"/alias", false, 112);
        assert_eq!(paths.used, 0);
    }

    #[test]
    fn zero_ttl_keeps_links_until_explicit_eviction() {
        let name = b"/alias";
        let hash = key(name);
        let mut paths = cache(1024, 0);
        paths.add(hash, name, b"/target", true, -1);
        assert_eq!(
            paths.lookup(hash, name, i64::MAX).unwrap().resolved(),
            b"/target"
        );
        paths.remove(b"/target");
        assert_ne!(paths.used, 0);
        paths.remove(name);
        assert_eq!(paths.used, 0);
    }
}
