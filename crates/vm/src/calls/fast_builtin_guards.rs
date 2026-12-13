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
    #[inline(never)]
    pub(super) fn builtin_guard(&self, position: Position) -> Step {
        let function = position.frame.function;
        let ip = position.ip;
        let result = self.code.builtin_resolution(function, ip);
        if matches!(result, Some(Resolution::Builtin)) {
            return Step::Done(ip);
        }
        let Some(&Instruction::GuardBuiltin {
            function: symbol,
            call,
        }) = self.code.instructions(function).get(ip - 1)
        else {
            return Step::Slow;
        };
        match result.or_else(|| {
            self.code
                .bind_builtin(self.functions, self.registry, function, ip, symbol)
        }) {
            Some(Resolution::Builtin) => Step::Done(ip),
            Some(Resolution::Namespaced) => Step::Done(call.index()),
            None => Step::Slow,
        }
    }
}
