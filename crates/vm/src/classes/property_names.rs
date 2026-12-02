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
//! numbers, and compares names only where the numbers match.
use super::Class;
use super::class::PropertyDefault;
use phera_bytecode::Visibility;
use std::hash::BuildHasher;

/// The hash of each declaration's name, in the declarations' order.
#[derive(Default)]
pub(crate) struct PropertyNames(Box<[u32]>);

impl PropertyNames {
    pub(super) fn new(defaults: &[PropertyDefault]) -> Self {
        Self(
            defaults
                .iter()
                .map(|property| name_hash(&property.name))
                .collect(),
        )
    }
}

/// A fixed hash, the same in every request of the process.
#[inline]
fn name_hash(name: &str) -> u32 {
    foldhash::fast::FixedState::with_seed(0x7068_6572_615f_7072).hash_one(name) as u32
}

impl Class {
    pub(crate) fn instance_property_named(&self, name: &str, scope: Option<&str>) -> Option<usize> {
        let hashes = &self.property_names.0;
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
