//! Which temporaries are empty because an earlier `Clear` ran.
//!
//! ```php
//! $x = $first ? [$object] : make(1);
//! // Only `make(1)` clears the register of its argument. After the other arm
//! // the same register still holds `$object`, and the statement's end has to
//! // clear it.
//! ```
//!
//! A jump brings along what the registers held where it left. In
//! `$a ? ($b ? f(1) : 2) : 3` the jump past `f(1)` leaves before the register
//! of the argument is filled, so that register is empty on both ways, and the
//! arm around it does not clear it again. Without this every level of nested
//! arms would clear the registers of all levels inside it.

use phera_bytecode::Reg;

/// Nothing filled the register since it was cleared or since the function
/// began, but the end of an expression still clears it.
const EMPTY: u32 = u32::MAX;
/// Cleared right after the call that consumed it, on every path that leads
/// here. The statement's end need not clear it again.
const RELEASED: u32 = u32::MAX - 1;

/// A register that was full from `filled` up to the `Clear` at `cleared`,
/// with a jump in between whose destination is not known yet.
struct Interval {
    filled: u32,
    cleared: u32,
    register: u16,
}

#[derive(Default)]
pub(crate) struct Released {
    /// For each register `EMPTY`, `RELEASED`, or else the position from which
    /// it may hold a value. Registers past the end are `EMPTY`.
    registers: Vec<u32>,
    /// In the order of `cleared`.
    intervals: Vec<Interval>,
    /// One bit for each instruction: a jump that waits for its destination.
    open: Vec<u64>,
}

impl Released {
    pub(crate) fn contains(&self, index: usize) -> bool {
        self.registers.get(index) == Some(&RELEASED)
    }

    /// The instruction at `position` clears `register`, and nothing reads it
    /// until it is allocated anew.
    pub(crate) fn insert(&mut self, register: Reg, position: usize) {
        self.clear(register, position);
        *self.state(register) = RELEASED;
    }

    /// The instruction at `position` clears `register`.
    pub(crate) fn clear(&mut self, register: Reg, position: usize) {
        let state = self.state(register);
        let (filled, cleared) = (*state, position as u32);
        if filled >= RELEASED {
            return;
        }
        *state = EMPTY;
        if has_open(&self.open, filled, cleared) {
            self.intervals.push(Interval {
                filled,
                cleared,
                register: register.0,
            });
        }
    }

    /// From `position` on the register can hold a value.
    pub(crate) fn fill(&mut self, register: Reg, position: usize) {
        let state = self.state(register);
        if *state >= RELEASED {
            *state = position as u32;
        }
    }

    /// The instruction at `position` jumps to where [`Self::land`] says later.
    pub(crate) fn leave(&mut self, position: usize) {
        let word = position / 64;
        if self.open.len() <= word {
            self.open.resize(word + 1, 0);
        }
        self.open[word] |= 1 << (position % 64);
    }

    /// The jump at `from` lands at `to`, without the clears between them. The
    /// registers that were full at `from` are full again.
    pub(crate) fn land(&mut self, from: usize, to: usize) {
        if let Some(word) = self.open.get_mut(from / 64) {
            *word &= !(1 << (from % 64));
        }
        let (from, to) = (from as u32, to as u32);
        let first = self
            .intervals
            .partition_point(|interval| interval.cleared <= from);
        let mut kept = first;
        for index in first..self.intervals.len() {
            let Interval {
                filled,
                cleared,
                register,
            } = self.intervals[index];
            if filled <= from && cleared < to {
                self.fill(Reg(register), to as usize);
            }
            // An outer jump may leave in this interval too.
            if has_open(&self.open, filled, cleared) {
                self.intervals.swap(kept, index);
                kept += 1;
            }
        }
        self.intervals.truncate(kept);
    }

    fn state(&mut self, register: Reg) -> &mut u32 {
        let index = register.index();
        if self.registers.len() <= index {
            self.registers.resize(index + 1, EMPTY);
        }
        &mut self.registers[index]
    }
}

/// Whether a jump in `start..end` waits for its destination.
fn has_open(open: &[u64], start: u32, end: u32) -> bool {
    let (start, end) = (start as usize, end as usize);
    let (first, last) = (start / 64, end / 64);
    let words = open.get(first..open.len().min(last + 1)).unwrap_or(&[]);
    words.iter().enumerate().any(|(offset, &word)| {
        let mut word = word;
        if offset == 0 {
            word &= u64::MAX << (start % 64);
        }
        if first + offset == last {
            word &= !(u64::MAX << (end % 64));
        }
        word != 0
    })
}

#[cfg(test)]
mod tests {
    use super::Released;
    use phera_bytecode::Reg;

    #[test]
    fn a_register_filled_inside_the_skipped_code_stays_released() {
        let mut released = Released::default();
        released.leave(3);
        released.fill(Reg(1), 4);
        released.insert(Reg(1), 6);
        released.land(3, 7);
        assert!(released.contains(1));
    }

    #[test]
    fn a_register_that_was_full_at_the_jump_is_full_where_it_lands() {
        let mut released = Released::default();
        released.fill(Reg(1), 2);
        released.leave(3);
        released.leave(5);
        released.insert(Reg(1), 6);
        // The inner jump lands first, and the outer one still counts.
        released.land(5, 7);
        assert!(!released.contains(1));
        released.insert(Reg(1), 7);
        released.land(3, 9);
        assert!(!released.contains(1));
    }

    #[test]
    fn a_jump_that_leaves_while_the_register_is_empty_brings_nothing() {
        let mut released = Released::default();
        released.fill(Reg(1), 2);
        released.leave(3);
        released.insert(Reg(1), 4);
        released.leave(70);
        released.land(3, 71);
        assert!(!released.contains(1));
        released.insert(Reg(1), 71);
        released.land(70, 140);
        assert!(released.contains(1));
    }
}
