//! Array key helpers for the interpreter loop's fast element reads and writes.

use phera_bytecode::{Reg, Step as PathStep};
use phera_value::KeyRef;

use crate::calls::execution_loop::{Machine, Position};
use crate::element_writes::{KeyRoom, Keys};

impl Machine<'_> {
    /// An integer or string key in a register, borrowed without cloning
    /// [`PhpString`](phera_value::PhpString) or decoding an immediate in the
    /// register word.
    #[inline]
    pub(super) fn array_key_ref(&self, position: Position, register: Reg) -> Option<KeyRef<'_>> {
        self.registers
            .array_key_at(position.frame.base() + register.index())
    }

    /// The keys of `steps` ([`Keys::read`]), from the running frame.
    #[inline(always)]
    pub(super) fn write_keys<'k>(
        &'k self,
        position: Position,
        steps: &[PathStep],
        room: &'k mut KeyRoom<'k>,
    ) -> Option<Keys<'k>> {
        Keys::read(steps, room, |register| {
            self.array_key_ref(position, register)
        })
    }
}
