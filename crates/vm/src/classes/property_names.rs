//! Find instance declarations by their case-sensitive PHP name. Private
//! declarations with the same name keep their original, root-first order.
//!
//! ```php
//! $model->$key;              // a dynamic name: looked up by its text
//! property_exists($m, 'id'); // the same lookup
//! ```
//!
//! Each declaration's name is kept as a 32-bit hash next to the
//! declarations, in their order: a lookup hashes the name once, compares
//! numbers, and compares names only where the numbers match. The storage
//! keys (`title`, `\0*\0table`, `\0Model\0guarded`) have such a column
//! too, for the code that holds a key and asks what declares it.
use super::Class;
use super::class::PropertyDefault;
use phera_bytecode::Visibility;
use phera_value::{ArrayKey, Candidates, key_hash};
use std::hash::BuildHasher;

/// The hash of each declaration's name, in the declarations' order, then
/// the hash of each one's storage key ([`key_hash`]): one slice, so that a
/// class is no bigger for the second column.
#[derive(Default)]
pub(crate) struct PropertyNames(Box<[u32]>);

impl PropertyNames {
    pub(super) fn new(defaults: &[PropertyDefault]) -> Self {
        let names = defaults.iter().map(|property| name_hash(&property.name));
        let keys = defaults.iter().map(|property| key_hash(&property.key));
        Self(names.chain(keys).collect())
    }

    fn names(&self) -> &[u32] {
        &self.0[..self.0.len() / 2]
    }

    fn keys(&self) -> &[u32] {
        &self.0[self.0.len() / 2..]
    }
}

/// A fixed hash, the same in every request of the process.
#[inline]
fn name_hash(name: &str) -> u32 {
    foldhash::fast::FixedState::with_seed(0x7068_6572_615f_7072).hash_one(name) as u32
}

impl Class {
    pub(crate) fn instance_property_named(&self, name: &str, scope: Option<&str>) -> Option<usize> {
        let hashes = self.property_names.names();
        // A class made without the hashes (one with no declarations).
        if hashes.len() != self.defaults.len() {
            return select(
                self.defaults
                    .iter()
                    .enumerate()
                    .filter(|(_, property)| property.name == name),
                scope,
            );
        }
        let hash = name_hash(name);
        let matches = hashes
            .iter()
            .enumerate()
            .filter(|&(_, &candidate)| candidate == hash)
            .map(|(position, _)| (position, &self.defaults[position]))
            .filter(|(_, property)| property.name == name);
        if scope.is_none() {
            return matches.last().map(|(position, _)| position);
        }
        select(matches, scope)
    }

    /// The declarations stored under `key`, in order, with their
    /// positions: a redeclared property has more than one.
    #[inline]
    pub(crate) fn defaults_keyed<'a, 'k>(
        &'a self,
        key: &'k ArrayKey,
    ) -> impl Iterator<Item = (usize, &'a PropertyDefault)> + use<'a, 'k> {
        // Only a class with no declarations is made without the column.
        debug_assert_eq!(self.property_names.keys().len(), self.defaults.len());
        Candidates::new(self.property_names.keys(), key)
            .filter_map(|position| Some((position, self.defaults.get(position)?)))
            .filter(move |(_, property)| property.key == *key)
    }

    /// The first declaration stored under `key` that `wanted` accepts. Out
    /// of line: it is asked on the way to a slower path, and inlined into
    /// the native-call return paths it made their common case slower.
    #[inline(never)]
    pub(crate) fn default_keyed<'a>(
        &'a self,
        key: &ArrayKey,
        wanted: impl Fn(&PropertyDefault) -> bool,
    ) -> Option<&'a PropertyDefault> {
        self.defaults_keyed(key)
            .map(|(_, property)| property)
            .find(|property| wanted(property))
    }
}

/// A lexical private declaration wins. Otherwise PHP uses the last declaration.
fn select<'a>(
    matches: impl Iterator<Item = (usize, &'a PropertyDefault)>,
    scope: Option<&str>,
) -> Option<usize> {
    let mut last = None;
    for (position, property) in matches {
        if property.visibility == Visibility::Private && Some(property.declaring.as_str()) == scope
        {
            return Some(position);
        }
        last = Some(position);
    }
    last
}
