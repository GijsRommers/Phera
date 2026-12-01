//! The compiled patterns of a worker thread, so that `preg_match('/a/', $s)`
//! in a loop compiles `/a/` once.
//!
//! Phera runs one single-threaded runtime per core, so each worker thread
//! has its own cache, without locks, shared by the requests it serves. As
//! in PHP, it holds 4096 patterns and drops the oldest eighth when full.

use crate::compile::{self, Compiled};
use crate::errors::{self, Error};
use crate::settings::{self, Settings};
use foldhash::fast::RandomState;
use hashbrown::HashTable;
use phera_extension_api::Context;
use std::cell::RefCell;
use std::hash::{BuildHasher, Hash, Hasher};
use std::rc::Rc;

const CAPACITY: usize = 4096;

/// One compiled pattern, filed under the hash of its settings and bytes.
/// The pattern bytes are stored once, here.
struct Entry {
    hash: u64,
    settings: Settings,
    pattern: Box<[u8]>,
    compiled: Rc<Compiled>,
    /// When it was added: the oldest go first when the cache is full.
    added: u64,
}

/// A single flat table, so that a hit costs one fast hash of the pattern
/// and one comparison of its bytes, and allocates nothing.
#[derive(Default)]
struct Cache {
    entries: HashTable<Entry>,
    added: u64,
    /// Seeded per worker, so that patterns built from request input cannot
    /// be chosen to collide.
    hasher: RandomState,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

impl Cache {
    /// The hash a pattern is filed under.
    fn hash(&self, pattern: &[u8], settings: Settings) -> u64 {
        let mut hasher = self.hasher.build_hasher();
        settings.hash(&mut hasher);
        pattern.hash(&mut hasher);
        hasher.finish()
    }
}

/// The compiled pattern, or `None` after PHP's warning for a pattern that
/// does not compile (which also sets `PREG_INTERNAL_ERROR`).
pub(crate) fn get(
    context: &mut dyn Context,
    function: &str,
    pattern: &[u8],
) -> Option<Rc<Compiled>> {
    match lookup(pattern, settings::read(context)) {
        Ok(compiled) => Some(compiled),
        Err(message) => {
            context.warning(format!("{function}(): {message}"));
            errors::set(context, Error::Internal);
            None
        }
    }
}

/// The compiled pattern, or the text of the warning.
pub(crate) fn lookup(pattern: &[u8], settings: Settings) -> Result<Rc<Compiled>, String> {
    let (hash, cached) = CACHE.with(|cache| {
        let cache = cache.borrow();
        let hash = cache.hash(pattern, settings);
        let found = cache.entries.find(hash, |entry| {
            entry.hash == hash && entry.settings == settings && *entry.pattern == *pattern
        });
        (hash, found.map(|entry| entry.compiled.clone()))
    });
    if let Some(compiled) = cached {
        return Ok(compiled);
    }
    let compiled = Rc::new(compile::compile(pattern, settings)?);
    CACHE.with(|cache| {
        let cache = &mut *cache.borrow_mut();
        if cache.entries.len() >= CAPACITY {
            // As PHP does: drop the oldest eighth.
            let oldest_kept = cache.added - (CAPACITY - CAPACITY / 8) as u64;
            cache.entries.retain(|entry| entry.added >= oldest_kept);
        }
        cache.entries.insert_unique(
            hash,
            Entry {
                hash,
                settings,
                pattern: pattern.into(),
                compiled: compiled.clone(),
                added: cache.added,
            },
            |entry| entry.hash,
        );
        cache.added += 1;
    });
    Ok(compiled)
}

#[cfg(test)]
mod tests {
    use super::{CACHE, CAPACITY, Settings, lookup};

    #[test]
    fn full_pattern_keys_and_bounded_worker_storage() {
        CACHE.with(|cache| *cache.borrow_mut() = Default::default());
        let plain = lookup(b"/a/", Settings::default()).unwrap();
        let cached = lookup(b"/a/", Settings::default()).unwrap();
        let insensitive = lookup(b"/a/i", Settings::default()).unwrap();
        assert!(std::rc::Rc::ptr_eq(&plain, &cached));
        assert!(!std::rc::Rc::ptr_eq(&plain, &insensitive));
        for index in 0..CAPACITY {
            lookup(format!("/entry{index}/").as_bytes(), Settings::default()).unwrap();
        }
        CACHE.with(|cache| assert!(cache.borrow().entries.len() <= CAPACITY));
        assert!(plain.regex.is_match(b"a").unwrap());
    }
}
