//! The runtime side of AOT 2.0: the contract with generated bodies.

pub mod abi;
mod arrays;
mod bridge;
mod callbacks;
mod calls;
mod cells;
mod frames;
mod getters;
mod heap;
mod host;
mod loops;
mod natives;
mod paths;
mod program;
mod targets;
mod words;
mod world;

pub use crate::fast_tier::{Kernel, kernel_functions};
pub use natives::{CHANGES_ARRAYS, NativeFacts, native_facts};
pub use program::{
    Aot2Entry, Aot2Program, ClassRow, ClosureRow, CopyRow, LoopRow, ProgramTables, UnitRow, Wanted,
    fallback_sites, layout_hash,
};
pub use words::often_declines;
pub(crate) use world::{Aot2Code, Aot2State};

/// The text of [`abi`], for a build that compiles generated code on its own.
pub const ABI_SOURCE: &str = concat!(
    include_str!("abi.rs"),
    "\nmod phera_value { pub mod val8 {\n",
    include_str!("../../../value/src/val8/val.rs"),
    "\n} }\n",
);
