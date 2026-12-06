//! Eligibility rules deciding which compiled PHP functions are lowered to
//! native safe-Rust [`CompiledBody`](phera_vm::native_aot::CompiledBody)
//! functions versus left to Phera's interpreter.
//!
//! Skipping an ineligible function is always 100% sound: `CodeTable` simply
//! leaves its `compiled_bodies` slot as `None` and runs it in `Machine::run`.
//!
//! Functions that reach their variables by name (`extract`, `compact`,
//! `$$name`, `get_defined_vars`) or read their raw arguments
//! (`func_get_args`, and every function that calls a closure or callable,
//! which the compiler marks the same way) are eligible: compiled code keeps
//! every variable in its canonical register and leaves the instructions that
//! reach variables by name, and the arguments saved on the frame, to the VM,
//! exactly as the interpreter loop does.

use phera_bytecode::Function;

use crate::cfg::partition_blocks;

/// Maximum register count lowered in Phase 1.
pub const MAX_NATIVE_REGISTERS: u16 = 255;

/// Maximum number of basic blocks in one lowered function: each block is one
/// level of nested labeled blocks in the generated Rust.
pub const MAX_NATIVE_BLOCKS: usize = 1024;

/// Why a function was skipped during native Rust code generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// Function is a PHP generator (`yield` / `yield from`).
    Generator,
    /// Function returns by reference (`function &f()`).
    ReturnsReference,
    /// Function exceeds [`MAX_NATIVE_REGISTERS`].
    TooManyRegisters,
    /// Function exceeds [`MAX_NATIVE_BLOCKS`].
    TooManyBlocks,
    /// Function has no bytecode instructions.
    EmptyBody,
}

/// Checks whether `function` (at unit `ordinal`, where `0` is `{main}` and
/// `1..=N` are `unit.functions[ordinal - 1]`) is eligible for native Rust code
/// generation.
pub fn check_eligibility(function: &Function, _ordinal: u32) -> Result<(), SkipReason> {
    if function.is_generator {
        return Err(SkipReason::Generator);
    }
    if function.returns_reference {
        return Err(SkipReason::ReturnsReference);
    }
    if function.registers > MAX_NATIVE_REGISTERS {
        return Err(SkipReason::TooManyRegisters);
    }
    if function.instructions.is_empty() {
        return Err(SkipReason::EmptyBody);
    }
    if partition_blocks(function).len() > MAX_NATIVE_BLOCKS {
        return Err(SkipReason::TooManyBlocks);
    }
    Ok(())
}

/// Convenience boolean wrapper around [`check_eligibility`].
#[inline]
pub fn is_eligible(function: &Function, ordinal: u32) -> bool {
    check_eligibility(function, ordinal).is_ok()
}
