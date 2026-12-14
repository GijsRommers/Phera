//! Shared interpreter and native guards. Failure resumes at the original call.
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::code_table::FunctionIndex;
use phera_bytecode::{Instruction, Reg, SymbolId, TypeMask};

impl Machine<'_> {
    #[inline(never)]
    pub(crate) fn whole_app_step(&self, instruction: Instruction, position: Position) -> Step {
        let (ok, fallback) = match instruction {
            Instruction::GuardCha {
                kind,
                symbol,
                fallback,
            } => (
                self.check_cha_guard(position.frame.function, kind, symbol),
                fallback,
            ),
            Instruction::GuardType {
                reg,
                mask,
                fallback,
            } => (self.check_type_guard(position, reg, mask), fallback),
            _ => return Step::Slow,
        };
        Step::Done(if ok { position.ip } else { fallback.index() })
    }

    pub(crate) fn check_cha_guard(
        &self,
        function: FunctionIndex,
        kind: phera_bytecode::ChaGuardKind,
        symbol: SymbolId,
    ) -> bool {
        use phera_bytecode::ChaGuardKind;
        if self.stack.depth() >= self.frame_limit {
            return false;
        }
        let unit = self.code.unit(function);
        let world = unit.cha_world;
        if world == 0 {
            return false;
        }
        match kind {
            ChaGuardKind::WorldOnly => self.classes.cha_ok(world),
            // These declarations cannot be overridden. Check their actual
            // origin, so unrelated aliases and dynamic subclasses are harmless.
            // In particular a class alias must never satisfy a static guard.
            ChaGuardKind::ClassDeclared => self
                .classes
                .declared_by_key(self.code.unit_symbol_key(function, symbol))
                .and_then(|class| class.declaration)
                .is_some_and(|(main, _)| self.code.unit(main).cha_world == world),
            ChaGuardKind::FunctionDeclared => self
                .functions
                .get(&unit.symbols[symbol.index()].name)
                .is_some_and(|callee| self.code.unit(callee).cha_world == world),
        }
    }

    #[inline(always)]
    pub(crate) fn check_type_guard(&self, position: Position, reg: Reg, mask: TypeMask) -> bool {
        self.registers
            .slot_at(position.frame.base() + reg.index())
            .and_then(Option::as_ref)
            .is_some_and(|v| mask.intersects(crate::types::own_type(v)))
    }
}
