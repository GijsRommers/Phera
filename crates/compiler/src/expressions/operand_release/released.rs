//! Which temporaries are empty because an earlier `Clear` ran.
//!
//! ```php
//! $x = $first ? [$object] : make(1);
//! // Only `make(1)` clears the register of its argument. After the other arm
//! // the same register still holds `$object`, and the statement's end has to
//! // clear it.
//! ```

use std::collections::HashSet;

use phera_bytecode::Reg;

/// Temporaries cleared right after the call that consumed them, on every path
/// that leads here. The statement's end need not clear them again until they
/// are allocated anew.
#[derive(Default)]
pub(crate) struct Released {
    registers: HashSet<u16>,
    /// Where each was cleared, in the order of the code.
    clears: Vec<(usize, u16)>,
}

impl Released {
    pub(crate) fn contains(&self, index: usize) -> bool {
        u16::try_from(index).is_ok_and(|index| self.registers.contains(&index))
    }

    /// The instruction at `position` clears `register`.
    pub(crate) fn insert(&mut self, register: Reg, position: usize) {
        self.registers.insert(register.0);
        self.clears.push((position, register.0));
    }

    /// The register can hold a value again.
    pub(crate) fn remove(&mut self, register: u16) {
        self.registers.remove(&register);
    }

    /// A jump at `from` lands at `to`, without the clears between them.
    pub(crate) fn skip(&mut self, from: usize, to: usize) {
        let start = self
            .clears
            .partition_point(|(position, _)| *position <= from);
        let end = self.clears.partition_point(|(position, _)| *position < to);
        if start < end {
            for (_, register) in self.clears.drain(start..end) {
                self.registers.remove(&register);
            }
        }
    }
}
