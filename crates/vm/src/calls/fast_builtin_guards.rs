//! `GuardBuiltin` in the interpreter loop.
//!
//! ```php
//! namespace App;
//! if (is_null($value)) { ... }   // GuardBuiltin, then BuiltinUnary
//! ```
//!
//! Remember the first global binding even before any namespace shadows
//! exist. A later eval can change the answer only for sites still unseen.

use crate::builtin_guards::Resolution;
use crate::calls::execution_loop::{Machine, Position, Step};
use phera_bytecode::Instruction;

impl Machine<'_> {
    pub(super) fn builtin_guard(&self, position: Position) -> Step {
        self.code
            .guard_target(
                self.functions,
                self.registry,
                position.frame.function,
                position.ip,
            )
            .map_or(Step::Slow, Step::Done)
    }
}

impl crate::code_table::CodeTable {
    /// Resolve at the guard, before evaluating any argument. The scalar
    /// loop holds a mutable register window, so only borrow the tables.
    #[inline(never)]
    pub(super) fn guard_target(
        &self,
        functions: &crate::function_table::FunctionTable,
        registry: &phera_extension_api::Registry,
        function: crate::code_table::FunctionIndex,
        ip: usize,
    ) -> Option<usize> {
        let result = self.builtin_resolution(function, ip);
        if matches!(result, Some(Resolution::Builtin)) {
            return Some(ip);
        }
        let (symbol, call) = match self.instructions(function).get(ip - 1) {
            Some(&Instruction::GuardBuiltin {
                function: symbol,
                call,
            }) => (symbol, call),
            Some(&Instruction::GuardedNativeSite { site, call, .. }) => (
                self.function(function)
                    .native_sites
                    .get(site.index())?
                    .guard?,
                call,
            ),
            _ => return None,
        };
        match result.or_else(|| self.bind_builtin(functions, registry, function, ip, symbol)) {
            Some(Resolution::Builtin) => Some(ip),
            Some(Resolution::Namespaced) => Some(call.index()),
            None => None,
        }
    }
}
