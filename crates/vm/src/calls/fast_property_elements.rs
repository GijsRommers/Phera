//! Array key helpers for the interpreter loop's fast element reads and writes.

use phera_bytecode::Reg;
use phera_value::{ArrayKey, InternedStr, PhpArray, PhpString, Value};

use crate::calls::execution_loop::{Machine, Position};

/// A borrowed integer or string array key from a VM register, avoiding any
/// `PhpString` clone or refcount traffic on array lookups.
#[derive(Clone, Copy)]
pub(super) enum FastKey<'a> {
    Int(i64),
    Interned(&'static InternedStr),
    Small([u8; 5], u8),
    Str(&'a PhpString),
}

impl FastKey<'_> {
    /// Looks up this key in `array` using the fastest available lookup path
    /// (direct integer hash, precomputed interned hash, or borrowed bytes).
    #[inline]
    pub(super) fn get(self, array: &PhpArray) -> Option<&Value> {
        match self {
            Self::Int(integer) => array.get_int(integer),
            Self::Interned(string) => array.get_interned(string),
            Self::Small(buf, len) => array.get_str_bytes(&buf[..len as usize]),
            Self::Str(string) => array.get_str(string),
        }
    }
}

impl Machine<'_> {
    /// An integer or string key in a register, borrowed without cloning [`PhpString`].
    #[inline]
    pub(super) fn array_key_ref(&self, position: Position, register: Reg) -> Option<FastKey<'_>> {
        let val = self
            .registers
            .val_at(position.frame.base() + register.index());
        if let Some(integer) = self.registers.heap.as_int(val) {
            return Some(FastKey::Int(integer));
        }
        if val.is_interned() {
            return Some(FastKey::Interned(val.intern_id().resolve()));
        }
        if val.is_small_str() {
            let (buf, len) = val.small_str_bytes();
            return Some(FastKey::Small(buf, len as u8));
        }
        if let Some(string) = self.registers.heap.as_php_string(val) {
            return Some(FastKey::Str(string));
        }
        None
    }

    /// An integer or string key in a register, as PHP converts it.
    pub(super) fn array_key(&self, position: Position, register: Reg) -> Option<ArrayKey> {
        let val = self
            .registers
            .val_at(position.frame.base() + register.index());
        if let Some(integer) = self.registers.heap.as_int(val) {
            return Some(ArrayKey::Int(integer));
        }
        if val.is_interned() {
            return Some(val.intern_id().resolve().to_array_key());
        }
        if val.is_small_str() {
            let (buf, len) = val.small_str_bytes();
            return Some(ArrayKey::from_string(PhpString::from(&buf[..len])));
        }
        if let Some(string) = self.registers.heap.as_php_string(val) {
            return Some(ArrayKey::from_string(string.clone()));
        }
        None
    }
}
