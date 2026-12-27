//! Names of classes and functions in any case, found without a lowercase
//! copy.
//!
//! ```php
//! $class = 'App\Models\Post';
//! new $class;                          // the name as it is declared
//! class_exists('app\models\POST');     // the same class
//! $format = 'strToUpper';
//! $format($title);                     // strtoupper()
//! ```
//!
//! A name a script holds in a string is hashed and compared eight bytes at
//! a time with its ASCII letters folded, so a lookup reads the name twice
//! and writes nothing. The table keeps lowercase names.

use hashbrown::HashTable;

/// The byte `0x01` in each place of a word.
const ONES: u64 = u64::from_ne_bytes([1; 8]);

/// The hash of a name, the same in any case.
#[derive(Clone, Copy)]
pub struct NameHash(u64);

impl NameHash {
    #[inline]
    pub fn of(name: &[u8]) -> Self {
        // `| 0x20` also makes a few other bytes equal (`[` and `{`): that is
        // enough for a hash, and `same_name` tells them apart.
        let mut hash = name.len() as u64;
        for_each_word(name, |word| {
            let mixed =
                u128::from(hash ^ (word | (ONES * 0x20))) * u128::from(0x9E37_79B9_7F4A_7C15_u64);
            hash = mixed as u64 ^ (mixed >> 64) as u64;
            true
        });
        Self(hash)
    }
}

/// `name` in words of eight bytes. The last word of a longer name overlaps
/// the one before; a shorter name is one word filled up with zeros.
#[inline(always)]
fn for_each_word(name: &[u8], mut visit: impl FnMut(u64) -> bool) -> bool {
    let (words, rest) = name.as_chunks::<8>();
    for word in words {
        if !visit(u64::from_le_bytes(*word)) {
            return false;
        }
    }
    if rest.is_empty() {
        return true;
    }
    let last = name.last_chunk::<8>().map_or_else(
        || {
            rest.iter()
                .rev()
                .fold(0, |word, byte| word << 8 | u64::from(*byte))
        },
        |last| u64::from_le_bytes(*last),
    );
    visit(last)
}

/// `word` with `A` to `Z` as `a` to `z`.
#[inline(always)]
fn lowercase(word: u64) -> u64 {
    let low = word & (ONES * 0x7F);
    let from_a = low + ONES * (0x80 - b'A' as u64);
    let after_z = low + ONES * (0x7F - b'Z' as u64);
    let upper = (from_a & !after_z) & !word & (ONES * 0x80);
    word | upper >> 2
}

/// Whether `name` in lowercase is `stored`, which is lowercase already.
#[inline]
pub fn same_name(stored: &[u8], name: &[u8]) -> bool {
    if stored.len() != name.len() {
        return false;
    }
    let (mut words, rest) = {
        let (words, rest) = stored.as_chunks::<8>();
        (words.iter(), rest)
    };
    let short = || {
        rest.iter()
            .rev()
            .fold(0, |word, byte| word << 8 | u64::from(*byte))
    };
    for_each_word(name, |word| {
        let stored = words.next().map_or_else(
            || {
                stored
                    .last_chunk::<8>()
                    .map_or_else(short, |last| u64::from_le_bytes(*last))
            },
            |stored| u64::from_le_bytes(*stored),
        );
        lowercase(word) == stored
    })
}

/// What each name stands for: a number.
#[derive(Clone)]
pub struct NameTable<T> {
    names: HashTable<(Box<str>, T)>,
}

impl<T> Default for NameTable<T> {
    fn default() -> Self {
        Self {
            names: HashTable::new(),
        }
    }
}

impl<T: Copy> NameTable<T> {
    /// What `name`, whose hash is `hash`, stands for.
    #[inline]
    pub fn get(&self, hash: NameHash, name: &[u8]) -> Option<T> {
        self.names
            .find(hash.0, |(stored, _)| same_name(stored.as_bytes(), name))
            .map(|(_, number)| *number)
    }

    /// [`Self::get`] of a name that was not hashed before.
    #[inline]
    pub fn named(&self, name: &[u8]) -> Option<T> {
        self.get(NameHash::of(name), name)
    }

    /// Makes `name` stand for `number`, also if it stood for another one.
    pub fn insert(&mut self, name: &str, number: T) {
        let hash = |name: &str| NameHash::of(name.as_bytes()).0;
        let same = |(stored, _): &(Box<str>, T)| same_name(stored.as_bytes(), name.as_bytes());
        if let Some((_, known)) = self.names.find_mut(hash(name), same) {
            *known = number;
            return;
        }
        self.names.insert_unique(
            hash(name),
            (name.to_ascii_lowercase().into(), number),
            |(stored, _)| hash(stored),
        );
    }

    /// The lowercase names, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, T)> {
        self.names.iter().map(|(name, number)| (&**name, *number))
    }
}

#[cfg(test)]
mod tests {
    use super::{NameHash, NameTable, same_name};

    #[test]
    fn every_byte_folds_as_php_folds_it_at_every_place() {
        for length in [1, 7, 8, 9, 16, 19] {
            for place in 0..length {
                for byte in 0..=u8::MAX {
                    for other in [byte, byte.to_ascii_lowercase(), byte ^ 0x20, byte ^ 0x80] {
                        let mut name = vec![b'x'; length];
                        name[place] = byte;
                        let mut stored = vec![b'x'; length];
                        stored[place] = other;
                        let same = byte.to_ascii_lowercase() == other;
                        assert_eq!(same_name(&stored, &name), same, "{byte} {other}");
                        if same {
                            assert_eq!(NameHash::of(&stored).0, NameHash::of(&name).0);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn names_of_any_length_are_found_in_any_case() {
        let mut names = NameTable::default();
        let all: Vec<String> = (1..70)
            .filter_map(|length| "Ab\\C_9é".repeat(9).get(..length).map(str::to_owned))
            .collect();
        for (number, name) in all.iter().enumerate() {
            names.insert(name, number);
        }
        for (number, name) in all.iter().enumerate() {
            for name in [
                name.clone(),
                name.to_ascii_uppercase(),
                name.to_ascii_lowercase(),
            ] {
                let hash = NameHash::of(name.as_bytes());
                assert_eq!(names.get(hash, name.as_bytes()), Some(number), "{name}");
            }
            let longer = format!("{name}z");
            let hash = NameHash::of(longer.as_bytes());
            assert_eq!(names.get(hash, longer.as_bytes()), None);
        }
        assert_eq!(names.iter().count(), all.len());
    }
}
