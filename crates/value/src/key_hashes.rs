//! A short list of keys searched by a column of 32-bit hashes.
//!
//! A class lists its declared properties by key (`title`, `\0*\0table`,
//! `\0Model\0guarded`), and a lookup by key used to compare the key with
//! each of them in turn: an enum match and often a byte comparison per
//! entry, dozens of them for an Eloquent model. Here each key's hash sits
//! in a dense `u32` column next to the keys, in the same order. A lookup
//! hashes its key once (an interned key has its hash already), runs down
//! the column comparing numbers, and compares keys only where the numbers
//! match, which for a key that is not in the list is almost never.
//!
//! ```php
//! class Post extends Model { /* 40 declared properties */ }
//! $post->title;   // not declared: 40 number comparisons, no key comparison
//! ```
//!
//! A list of up to eight keys is compared key by key instead, as a small
//! `PhpArray` is: for a few keys that costs less than the hash.

use crate::array::{ArrayKey, hash_int_key, hash_str_bytes};

/// The hashes of a list of keys, in the list's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyHashes(Box<[u32]>);

impl KeyHashes {
    pub fn new<'a>(keys: impl IntoIterator<Item = &'a ArrayKey>) -> Self {
        Self(keys.into_iter().map(key_hash).collect())
    }

    /// The column itself, for a table that keeps it in a slice of its own.
    pub fn as_slice(&self) -> &[u32] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The positions whose hash is `key`'s, in order. The key at such a
    /// position is `key` only if it also compares equal; every position
    /// that holds `key` is among them. A short list gives every position
    /// without hashing `key`: comparing a few keys (interned ones by
    /// pointer) costs less than the hash, as in a small `PhpArray`.
    #[inline]
    pub fn candidates(&self, key: &ArrayKey) -> Candidates<'_> {
        Candidates::new(&self.0, key)
    }
}

/// A list this long or shorter is compared key by key.
const SCAN_LIMIT: usize = 8;

/// The positions [`KeyHashes::candidates`] gives.
pub struct Candidates<'a> {
    hashes: std::iter::Enumerate<std::slice::Iter<'a, u32>>,
    /// `None` for a short list: every position is a candidate.
    hash: Option<u32>,
}

impl<'a> Candidates<'a> {
    /// The candidates for `key` in a column of [`key_hash`]es kept
    /// elsewhere, as [`KeyHashes::candidates`] gives them.
    #[inline]
    pub fn new(hashes: &'a [u32], key: &ArrayKey) -> Self {
        let hash = (hashes.len() > SCAN_LIMIT).then(|| key_hash(key));
        Candidates {
            hashes: hashes.iter().enumerate(),
            hash,
        }
    }
}

impl Iterator for Candidates<'_> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        match self.hash {
            None => self.hashes.next().map(|(position, _)| position),
            Some(hash) => self
                .hashes
                .find(|&(_, &candidate)| candidate == hash)
                .map(|(position, _)| position),
        }
    }
}

/// A key's hash as `PhpArray` computes it, cut to 32 bits: an interned
/// key's is stored with it, and a string key with the same bytes gets
/// the same number, as the two compare equal.
#[inline]
pub fn key_hash(key: &ArrayKey) -> u32 {
    let hash = match key {
        ArrayKey::Int(integer) => hash_int_key(*integer),
        ArrayKey::Interned(name) => name.array_hash(),
        ArrayKey::String(name) => hash_str_bytes(name.as_bytes()),
    };
    hash as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PhpString;

    #[test]
    fn interned_and_string_keys_with_the_same_bytes_are_found_alike() {
        let keys = [
            ArrayKey::interned_str(b"\0*\0table"),
            ArrayKey::interned_str(b"title"),
            ArrayKey::Int(5),
        ];
        let hashes = KeyHashes::new(&keys);
        let found = |key: &ArrayKey| {
            hashes
                .candidates(key)
                .find(|&position| keys[position] == *key)
        };
        assert_eq!(found(&ArrayKey::interned_str(b"title")), Some(1));
        assert_eq!(
            found(&ArrayKey::String(PhpString::from("title".to_owned()))),
            Some(1)
        );
        assert_eq!(found(&ArrayKey::Int(5)), Some(2));
        assert_eq!(found(&ArrayKey::interned_str(b"body")), None);
    }

    #[test]
    fn a_long_list_is_searched_by_hash() {
        let keys: Vec<ArrayKey> = (0..40)
            .map(|index| ArrayKey::interned_str(format!("property{index}").as_bytes()))
            .collect();
        let hashes = KeyHashes::new(&keys);
        for (position, key) in keys.iter().enumerate() {
            let owned = ArrayKey::String(PhpString::from(key.as_str_bytes().unwrap()));
            assert_eq!(
                hashes.candidates(&owned).find(|&at| keys[at] == owned),
                Some(position)
            );
        }
        let absent = ArrayKey::interned_str(b"title");
        assert_eq!(
            hashes.candidates(&absent).find(|&at| keys[at] == absent),
            None
        );
    }
}
