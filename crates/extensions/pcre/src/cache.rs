//! The compiled patterns of a worker thread, so that `preg_match('/a/', $s)`
//! in a loop compiles `/a/` once.
//!
//! Phera runs one single-threaded runtime per core, so each worker thread
//! has its own cache, without locks, shared by the requests it serves. As
//! in PHP, it holds 4096 patterns and drops the oldest eighth when full.
//!
//! A pattern written as a literal in the PHP source arrives as an interned
//! string, which lives as long as the process and is the only interned
//! string with its bytes. Such a pattern is found by the string's address
//! in a few slots in front of the table ([`get_value`]), without hashing or
//! comparing its bytes:
//!
//! ```php
//! preg_match('/^\d+$/', $id);   // a literal: found by address
//! preg_match($pattern, $id);    // built at run time: hashed and compared
//! ```
//!
//! A pattern built at run time is often built again with the same bytes
//! on the next call, as in `preg_match('/^' . self::UNITS . '/', $s)` in a
//! loop. The last few such patterns are compared in front of the table
//! ([`Recent`]), by length and then bytes, so that a repeat does not hash
//! the whole pattern again.

use crate::compile::{self, Compiled};
use crate::errors::{self, Error};
use crate::settings::{self, Settings};
use foldhash::fast::RandomState;
use hashbrown::HashTable;
use phera_extension_api::{InternedStr, NativeEnv, Value};
use std::cell::RefCell;
use std::hash::{BuildHasher, Hash, Hasher};
use std::rc::Rc;

const CAPACITY: usize = 4096;

/// How many literal patterns the slots in front of the table remember.
const LITERAL_SLOTS: usize = 128;

/// How many recent run-time patterns are compared before the table.
const RECENT_SLOTS: usize = 4;

/// One compiled pattern, filed under the hash of its settings and bytes.
/// The pattern bytes are stored once, here.
struct Entry {
    hash: u64,
    settings: Settings,
    /// Shared with [`Recent`], which then needs no copy of its own.
    pattern: Rc<[u8]>,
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
    /// The run-time patterns found or added last, the newest at `next - 1`.
    recent: [Option<Recent>; RECENT_SLOTS],
    next: usize,
}

/// A run-time pattern found or added lately.
struct Recent {
    pattern: Rc<[u8]>,
    settings: Settings,
    compiled: Rc<Compiled>,
}

/// A literal pattern's compiled form under the settings it was compiled
/// with.
struct Literal {
    pattern: &'static InternedStr,
    settings: Settings,
    compiled: Rc<Compiled>,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
    /// Direct-mapped by the literal's address: a literal that shares a
    /// slot with another replaces it, and is found in the table again.
    static LITERALS: RefCell<[Option<Literal>; LITERAL_SLOTS]> =
        const { RefCell::new([const { None }; LITERAL_SLOTS]) };
}

/// The slot of a literal pattern: the top bits of its address, mixed.
fn literal_slot(pattern: &'static InternedStr) -> usize {
    let address = std::ptr::from_ref(pattern).addr() as u64;
    (address.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (64 - LITERAL_SLOTS.trailing_zeros())) as usize
}

impl Cache {
    /// The hash a pattern is filed under.
    fn hash(&self, pattern: &[u8], settings: Settings) -> u64 {
        let mut hasher = self.hasher.build_hasher();
        settings.hash(&mut hasher);
        pattern.hash(&mut hasher);
        hasher.finish()
    }

    /// The compiled pattern of a recent pattern with these bytes and
    /// settings. A length differs for most other patterns, so most
    /// comparisons stop before the bytes.
    fn recent(&self, pattern: &[u8], settings: Settings) -> Option<Rc<Compiled>> {
        self.recent.iter().flatten().find_map(|recent| {
            (recent.pattern.len() == pattern.len()
                && recent.settings == settings
                && *recent.pattern == *pattern)
                .then(|| recent.compiled.clone())
        })
    }

    /// Remembers a pattern of the table as the newest recent one.
    fn remember(&mut self, pattern: Rc<[u8]>, settings: Settings, compiled: Rc<Compiled>) {
        self.recent[self.next] = Some(Recent {
            pattern,
            settings,
            compiled,
        });
        self.next = (self.next + 1) % RECENT_SLOTS;
    }
}

/// The compiled pattern, or `None` after PHP's warning for a pattern that
/// does not compile (which also sets `PREG_INTERNAL_ERROR`).
pub(crate) fn get(
    context: &mut dyn NativeEnv,
    function: &str,
    pattern: &[u8],
) -> Option<Rc<Compiled>> {
    let found = lookup(pattern, settings::read(context));
    compiled_or_warn(context, function, found)
}

/// [`get`] for a pattern argument as it was passed: a literal is found by
/// its address.
pub(crate) fn get_value(
    context: &mut dyn NativeEnv,
    function: &str,
    pattern: &Value,
) -> Option<Rc<Compiled>> {
    let Value::InternedStr(literal) = pattern else {
        return get(
            context,
            function,
            pattern.as_str_bytes().unwrap_or_default(),
        );
    };
    let found = lookup_literal(literal, settings::read(context));
    compiled_or_warn(context, function, found)
}

fn compiled_or_warn(
    context: &mut dyn NativeEnv,
    function: &str,
    found: Result<Rc<Compiled>, String>,
) -> Option<Rc<Compiled>> {
    match found {
        Ok(compiled) => Some(compiled),
        Err(message) => {
            context.warning(format!("{function}(): {message}"));
            errors::set(context, Error::Internal);
            None
        }
    }
}

/// [`lookup`] for a literal pattern: by its address in the slots, else in
/// the table, after which the literal takes its slot.
pub(crate) fn lookup_literal(
    pattern: &'static InternedStr,
    settings: Settings,
) -> Result<Rc<Compiled>, String> {
    let slot = literal_slot(pattern);
    let hit = LITERALS.with_borrow(|literals| match &literals[slot] {
        Some(literal) if std::ptr::eq(literal.pattern, pattern) && literal.settings == settings => {
            Some(literal.compiled.clone())
        }
        _ => None,
    });
    if let Some(compiled) = hit {
        return Ok(compiled);
    }
    let compiled = lookup(pattern.as_bytes(), settings)?;
    LITERALS.with_borrow_mut(|literals| {
        literals[slot] = Some(Literal {
            pattern,
            settings,
            compiled: compiled.clone(),
        });
    });
    Ok(compiled)
}

/// The compiled pattern, or the text of the warning.
pub(crate) fn lookup(pattern: &[u8], settings: Settings) -> Result<Rc<Compiled>, String> {
    let (hash, cached) = CACHE.with(|cache| {
        let cache = &mut *cache.borrow_mut();
        if let Some(compiled) = cache.recent(pattern, settings) {
            return (0, Some(compiled));
        }
        let hash = cache.hash(pattern, settings);
        let found = cache
            .entries
            .find(hash, |entry| {
                entry.hash == hash && entry.settings == settings && *entry.pattern == *pattern
            })
            .map(|entry| (entry.pattern.clone(), entry.compiled.clone()));
        let found = found.map(|(bytes, compiled)| {
            cache.remember(bytes, settings, compiled.clone());
            compiled
        });
        (hash, found)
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
        let bytes: Rc<[u8]> = pattern.into();
        cache.entries.insert_unique(
            hash,
            Entry {
                hash,
                settings,
                pattern: bytes.clone(),
                compiled: compiled.clone(),
                added: cache.added,
            },
            |entry| entry.hash,
        );
        cache.added += 1;
        cache.remember(bytes, settings, compiled.clone());
    });
    Ok(compiled)
}

#[cfg(test)]
mod tests {
    use super::{CACHE, CAPACITY, InternedStr, Settings, lookup, lookup_literal};

    #[test]
    fn literals_are_found_by_address_under_their_settings() {
        let pattern = InternedStr::try_intern(b"/literal-slot/").unwrap();
        let first = lookup_literal(pattern, Settings::default()).unwrap();
        let again = lookup_literal(pattern, Settings::default()).unwrap();
        assert!(std::rc::Rc::ptr_eq(&first, &again));
        // The same bytes from the table: one compiled pattern for both.
        let dynamic = lookup(b"/literal-slot/", Settings::default()).unwrap();
        assert!(std::rc::Rc::ptr_eq(&first, &dynamic));
        // Other settings compile the pattern again.
        let limited = Settings {
            backtrack: 1,
            ..Settings::default()
        };
        let other = lookup_literal(pattern, limited).unwrap();
        assert!(!std::rc::Rc::ptr_eq(&first, &other));
        assert!(lookup_literal(InternedStr::try_intern(b"/(/").unwrap(), limited).is_err());
    }

    #[test]
    fn recent_run_time_patterns_are_found_before_the_table() {
        CACHE.with(|cache| *cache.borrow_mut() = Default::default());
        let built = |suffix: &str| format!("/^(recent|{suffix})/").into_bytes();
        let first = lookup(&built("a"), Settings::default()).unwrap();
        // The same bytes in another buffer, with patterns of other lengths
        // and bytes of the same length in between.
        lookup(&built("bb"), Settings::default()).unwrap();
        lookup(&built("c"), Settings::default()).unwrap();
        let again = lookup(&built("a"), Settings::default()).unwrap();
        assert!(std::rc::Rc::ptr_eq(&first, &again));
        let limited = Settings {
            backtrack: 1,
            ..Settings::default()
        };
        let other = lookup(&built("a"), limited).unwrap();
        assert!(!std::rc::Rc::ptr_eq(&first, &other));
        // More patterns than recent slots: the table still has the first.
        for index in 0..2 * super::RECENT_SLOTS {
            lookup(&built(&format!("x{index}")), Settings::default()).unwrap();
        }
        let table = lookup(&built("a"), Settings::default()).unwrap();
        assert!(std::rc::Rc::ptr_eq(&first, &table));
    }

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
        assert!(plain.matcher.regex.is_match(b"a").unwrap());
    }
}
