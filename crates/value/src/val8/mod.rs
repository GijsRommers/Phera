//! One 8-byte `Copy` value for registers, array elements and object
//! properties, over one heap of flat tables.
//!
//! ```text
//! Val(u64)      a double, or a 16-bit tag and a 48-bit payload
//! ValHeap       rcs[kind][handle]   reference counts, apart from the payloads
//!               arrays / objects / strings / cells   the payloads, by handle
//! ValArray      vals [v v v v]                       packed
//!               vals [v v v v]  keys [k k k k]       mixed
//!               hashes [h h h h]  index [u32; 2^n]
//! ValObject     props [v v v v]     one word per declared property
//! ```
//!
//! Registers alone in this form lose: while arrays and objects store the
//! 16-byte [`Value`](crate::Value), every element or property that crosses
//! into a register is converted and counted twice. Here the word in a
//! register is the word in the array, so a crossing is a load.
//!
//! # Ownership
//!
//! A [`Val`] is `Copy` and has no `Drop`: the counts are explicit. A method
//! says whether it *borrows* a value (its count stays as it is) or *consumes*
//! it (the reference moves into the heap). [`ValHeap::inc_ref`] and
//! [`ValHeap::dec_ref`] are the only two ways to change a count by hand, and
//! both want a value for which [`Val::is_rc`] holds.
//!
//! # Destructors
//!
//! Nothing here runs PHP code. Giving up the last reference to an object
//! whose class has a `__destruct` keeps the object alive in a queue, and the
//! release answers [`DecRefOutcome::NeedsDtor`]; see
//! [`ValHeap::take_due_destructor`].
//!
//! # What is not here
//!
//! There is no cycle collector yet: a cycle stays until
//! [`ValHeap::purge_request`]. AOT uses this same word layout. Each
//! heap owns its own handles, so moving a counted word to another heap
//! requires transferring its payload and ownership.
//!
//! The native generator's `aot2_codegen` test checks the shared layout
//! against its public `Aot2Val` type.

mod array;
mod bridge;
mod heap;
mod object;
mod strings;
mod val;

pub use array::{ArrayKey8, Key, Probe, ValArray};
pub use bridge::{Bridge, ObjectMode, from_legacy_value, to_legacy_value};
pub use heap::{ClassTemplate, DecRefOutcome, LiveHandles, ValHeap};
pub use object::ValObject;
pub use strings::{InternTable, StrTable, StrView};
pub use val::Val;
