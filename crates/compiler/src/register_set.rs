//! Register membership during lowering. Register IDs are u16 and can be
//! sparse before final numbering. Keep the low 64 slots inline.

use phera_bytecode::Reg;

#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct RegisterSet {
    first: u64,
    rest: Vec<u64>,
}

impl RegisterSet {
    pub(crate) fn contains(&self, reg: Reg) -> bool {
        let index = reg.index();
        let word = if index < 64 {
            self.first
        } else {
            self.rest.get(index / 64 - 1).copied().unwrap_or(0)
        };
        word & (1 << (index % 64)) != 0
    }

    pub(crate) fn insert(&mut self, reg: Reg) {
        let index = reg.index();
        let mask = 1 << (index % 64);
        if index < 64 {
            self.first |= mask;
        } else {
            let word = index / 64;
            if self.rest.len() < word {
                self.rest.resize(word, 0);
            }
            self.rest[word - 1] |= mask;
        }
    }

    pub(crate) fn remove(&mut self, reg: Reg) {
        let index = reg.index();
        let mask = 1 << (index % 64);
        if index < 64 {
            self.first &= !mask;
        } else if let Some(word) = self.rest.get_mut(index / 64 - 1) {
            *word &= !mask;
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.first == 0 && self.rest.iter().all(|word| *word == 0)
    }

    pub(crate) fn union(&mut self, other: &Self) {
        self.first |= other.first;
        if self.rest.len() < other.rest.len() {
            self.rest.resize(other.rest.len(), 0);
        }
        for (word, &bits) in self.rest.iter_mut().zip(&other.rest) {
            *word |= bits;
        }
    }

    /// Liveness only queries registers below the function's register count.
    pub(crate) fn mark_all(&mut self, registers: u16) {
        self.first = u64::MAX;
        self.rest
            .resize(usize::from(registers.saturating_sub(1)) / 64, 0);
        self.rest.fill(u64::MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_slots_cross_word_boundaries_without_aliasing() {
        let mut locals = RegisterSet::default();
        for index in [0, 63, 64, 128, u16::MAX - 1] {
            locals.insert(Reg(index));
        }
        let mut reads = RegisterSet::default();
        reads.union(&locals);
        for index in [1, 62, 65, 127, 129, u16::MAX] {
            assert!(!reads.contains(Reg(index)));
        }
        for index in [0, 63, 64, 128, u16::MAX - 1] {
            assert!(reads.contains(Reg(index)));
            reads.remove(Reg(index));
            assert!(locals.contains(Reg(index)));
        }
        assert!(reads.is_empty());
        reads.mark_all(129);
        assert!((0..129).all(|index| reads.contains(Reg(index))));
    }
}
