//! Emit bytecode from IR, then optimize operands without changing PHP evaluation order.

pub(crate) mod binary_constants;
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
pub(crate) mod native_sites;
pub(crate) mod optimize;
pub(crate) mod register_mapping;
pub(crate) mod takes;

mod clear_flow;
mod clear_sets;
mod object_liveness;
mod operand_regs;

pub use operand_regs::visit as register_operands;
