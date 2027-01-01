//! A call reserves registers before evaluating its arguments.
//!
//! For `f(1, g(2))`, Send writes directly into the reserved parameter slots.
//! The inner call is above the unfinished outer call; returning releases only g.
//!
//! ```text
//! low addresses                              high addresses
//! [caller locals][f: 1, undefined, locals][g: 2, locals]
//!                  waiting                 executing
//! ```
//!
//! Call turns the filled window into an activation; Return releases it. Named
//! arguments, unpacking, native callbacks and exception unwinding use the same stack.

mod access_steps;
mod aot_steps;
pub(crate) mod argument_errors;
mod argument_types;
mod array_literals;
pub(crate) mod call_execution;
pub(crate) mod call_instructions;
pub(crate) mod call_stack;
pub(crate) mod call_state;
pub(crate) mod call_view;
pub(crate) mod callback_arguments;
pub(crate) mod callback_binding;
mod callback_bodies;
pub(crate) mod callback_execution;
pub(crate) mod callback_references;
mod class_loads;
pub(crate) mod closure_calls;
pub(crate) mod closure_sites;
mod direct_entry;
mod discarded_results;
pub(crate) mod execution_loop;
mod fast_arguments;
mod fast_builtin_guards;
mod fast_call_sites;
pub(crate) mod fast_calls;
pub(crate) mod fast_class_constants;
mod fast_class_names;
mod fast_class_queries;
mod fast_compound_assignments;
mod fast_dimensions;
pub(crate) mod fast_element_writes;
mod fast_foreach;
mod fast_globals;
mod fast_instance_of;
mod fast_iterators;
mod fast_leaf;
mod fast_local_elements;
pub(crate) mod fast_magic;
pub(crate) use fast_magic::plain_magic_get;
mod element_write_steps;
pub(crate) mod fast_callables;
mod fast_closures;
mod fast_methods;
pub(crate) mod fast_named_calls;
mod fast_native_methods;
pub(crate) mod fast_natives;
mod fast_objects;
mod fast_offsets;
mod fast_path_sends;
mod fast_places;
pub(crate) mod fast_properties;
mod fast_property_elements;
mod fast_reference_returns;
mod fast_references;
mod fast_static_properties;
mod fast_throws;
mod fast_wide_calls;
pub(crate) mod frame;
pub(crate) mod frame_extras;
pub(crate) mod frame_view;
mod further_steps;
pub(crate) mod leaf_methods;
mod lean_natives;
mod magic_arguments;
pub(crate) mod magic_dispatch;
mod method_expression;
pub(crate) mod method_steps;
mod native;
mod native_attributes;
mod native_calls;
mod native_defaults;
mod native_extension_loops;
pub(crate) mod native_frames;
mod native_function;
mod native_loop_callbacks;
pub(crate) mod native_loop_returns;
pub(crate) mod native_loop_starts;
pub(crate) mod native_loop_steps;
mod native_loops;
mod native_method;
mod native_ready;
mod native_retries;
pub(crate) mod native_signature;
pub(crate) mod native_sites;
mod native_sorts;
pub(crate) mod parameter_binding;
mod path_reads;
pub(crate) mod pending;
pub(crate) mod php_windows;
pub(crate) mod prepared_call;
mod promoted_constructors;
pub(crate) mod registers;
pub(crate) mod returns;
mod scope;
pub(crate) mod sends;
mod sequences;
pub(crate) mod step_operands;
pub(crate) mod sync_native;
mod sync_native_method;
#[cfg(test)]
mod tests;
pub(crate) mod text_conversions;
mod user_callback;
mod variadic_calls;
pub(crate) mod window_context;
mod window_natives;

mod string_arguments;
