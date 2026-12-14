//! Offline, deterministic selection of canonical bodies. Profile counts are
//! fetches, not calls: a loop backedge can dominate a request at one entry.
use std::collections::{BTreeMap, BTreeSet};

use crate::SelectedUnit;

pub(crate) type Key = ([u8; 16], u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Budget {
    pub(crate) bytes: u64,
    pub(crate) limit: u64,
    // Dynamic fetches and, optionally, the body's symbol size from a prior link.
    pub(crate) entries: BTreeMap<Key, (u64, Option<u64>)>,
}

impl Budget {
    pub(crate) fn select(&self, units: &mut Vec<SelectedUnit<'_>>) -> usize {
        let mut ranked = Vec::new();
        for (_, hash, functions) in units.iter() {
            for &(ordinal, function) in functions {
                let key = (*hash, ordinal);
                let (ops, measured) = self.entries[&key];
                // Charge a fixed entry/resume cost plus the canonical
                // instruction estimate. Recalibrate with linked sizes.
                let bytes = measured.unwrap_or(512 + 80 * function.instructions.len() as u64);
                ranked.push((key, ops, bytes));
            }
        }
        ranked.sort_unstable_by(|&(a, x, m), &(b, y, n)| {
            (u128::from(y) * u128::from(m))
                .cmp(&(u128::from(x) * u128::from(n)))
                .then_with(|| a.cmp(&b))
        });
        let mut remaining = self.bytes;
        let mut keep = BTreeSet::new();
        let candidates = ranked.len();
        for (key, ops, bytes) in ranked {
            if keep.len() as u64 >= self.limit || ops == 0 {
                break;
            }
            if bytes <= remaining {
                remaining -= bytes;
                keep.insert(key);
            }
        }
        units.retain_mut(|(_, hash, functions)| {
            functions.retain(|(ordinal, _)| keep.contains(&(*hash, *ordinal)));
            !functions.is_empty()
        });
        candidates - keep.len()
    }
}
