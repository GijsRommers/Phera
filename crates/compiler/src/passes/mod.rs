//! Emit bytecode from IR, then optimize operands without changing PHP evaluation order.

pub(crate) mod direct_calls;
pub(crate) mod direct_destinations;
pub(crate) mod direct_operands;
pub(crate) mod emission_places;
pub(crate) mod integer_operands;
pub(crate) mod lower;
pub(crate) mod lowering;
pub(crate) mod lowering_tables;
pub(crate) mod method_calls;
pub(crate) mod native_results;
pub(crate) mod optimize;
pub(crate) mod register_mapping;
pub(crate) mod takes;

mod array_returns;
mod callee_operands;
mod clear_flow;
mod clear_sets;
mod guard_layout;
mod known_returns;
mod object_liveness;
mod scratch;
mod walked_copies;
pub use known_returns::return_type_proven;
pub use scratch::string_scratch_dead;

pub(crate) use phera_bytecode::operands as operand_regs;
pub use phera_bytecode::operands::visit as register_operands;
pub(crate) mod word_lower;
