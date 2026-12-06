//! Eligibility rules deciding which compiled PHP functions are lowered to
//! native safe-Rust [`CompiledBody`](phera_vm::native_aot::CompiledBody)
//! functions versus left to Phera's interpreter.
//!
//! Skipping an ineligible function is always 100% sound: `CodeTable` simply
//! leaves its `compiled_bodies` slot as `None` and runs it in `Machine::run`.

use phera_bytecode::Function;

/// Maximum register count lowered in Phase 1.
pub const MAX_NATIVE_REGISTERS: u16 = 255;

/// Why a function was skipped during native Rust code generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// Function is a PHP generator (`yield` / `yield from`).
    Generator,
    /// Function returns by reference (`function &f()`).
    ReturnsReference,
    /// Function observes raw call arguments (`func_get_args`, etc.).
    ObservesArguments,
    /// Non-main function uses dynamic symbol scope (`extract`, `compact`, `$$x`, `eval`).
    DynamicScope,
    /// Function exceeds [`MAX_NATIVE_REGISTERS`].
    TooManyRegisters,
    /// Function has no bytecode instructions.
    EmptyBody,
}

/// Checks whether `function` (at unit `ordinal`, where `0` is `{main}` and
/// `1..=N` are `unit.functions[ordinal - 1]`) is eligible for Phase 1 native
/// Rust code generation.
pub fn check_eligibility(function: &Function, ordinal: u32) -> Result<(), SkipReason> {
    if function.is_generator {
        return Err(SkipReason::Generator);
    }
    if function.returns_reference {
        return Err(SkipReason::ReturnsReference);
    }
    if function.observes_arguments {
        return Err(SkipReason::ObservesArguments);
    }
    // Top-level `{main}` (ordinal 0) always sets `dynamic_scope = true` in
    // Phera, yet executes its locals directly in canonical registers with exact
    // fallback for dynamic ops. Skip non-main functions with `dynamic_scope`.
    if ordinal > 0 && function.dynamic_scope {
        return Err(SkipReason::DynamicScope);
    }
    if function.registers > MAX_NATIVE_REGISTERS {
        return Err(SkipReason::TooManyRegisters);
    }
    if function.instructions.is_empty() {
        return Err(SkipReason::EmptyBody);
    }
    Ok(())
}

/// Convenience boolean wrapper around [`check_eligibility`].
#[inline]
pub fn is_eligible(function: &Function, ordinal: u32) -> bool {
    check_eligibility(function, ordinal).is_ok()
}
