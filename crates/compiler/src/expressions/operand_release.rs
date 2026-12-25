//! Releasing a call's operands when the call returns.
//!
//! ```php
//! class A { function __destruct() { echo "freed\n"; } }
//! var_dump(get_class(new A));   // "freed", then string(1) "A"
//! if ((new A)->ok()) { ... }    // "freed" before the body runs
//! ```
//!
//! PHP frees the temporary values a call was built from (the receiver, the
//! closure, the arguments) as soon as the callee returns, so an object that
//! only lived in one of them is destroyed, and its destructor runs, before
//! the result is used. Phera evaluates each operand into a temporary
//! register and passes a copy, so the compiler clears those registers right
//! after the call. The registers are temporaries the compiler allocated
//! while it compiled the call; nothing reads them afterwards.
//!
//! The same holds for the temporaries of a condition (`if`, `while`,
//! `for`, `switch`) and of a `foreach` subject, which no statement-end clear
//! covers: they are cleared on each way out of the branch or loop.
//!
//! A register that provably holds a scalar when it is cleared (its last
//! write is a literal, arithmetic, a comparison) owns nothing that could
//! have a destructor, so it is left alone: clearing it would only cost an
//! instruction, inside a loop on every round.
//!
//! Inside a statement the same goes for a copy of a variable that the
//! expression does not assign (`f($n + 1)` reads `$n` into a register): the
//! variable still holds the value, and the end of the statement clears the
//! copy. A condition has no such end. In `if ($c ?? null) { $c = null; }`
//! the copy of `$c` would keep the object alive in the body, so the copies
//! are cleared too. Most of them are gone by then: a later pass lets the
//! instruction read the variable itself, and with that drops the clear.

mod owned_values;
mod released;

use std::collections::HashSet;
use std::ops::Range;

use phera_ast as ast;
use phera_bytecode::Reg;

use crate::ir::{Instruction, PlaceScope};
use crate::{CompileError, Compiler};
use owned_values::Expression;
pub(crate) use released::Released;

/// The temporaries of one expression: the registers allocated and the
/// instructions emitted while it was compiled (as `start..end` pairs, so
/// that the value can be copied into a loop's cleanup).
#[derive(Clone, Copy)]
pub(crate) struct Temporaries {
    registers: (usize, usize),
    instructions: (usize, usize),
}

impl Temporaries {
    fn registers(&self) -> Range<usize> {
        self.registers.0..self.registers.1
    }

    fn instructions(&self) -> Range<usize> {
        self.instructions.0..self.instructions.1
    }
}

/// What to do with a register that holds a copy of a variable.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LocalCopies {
    /// The variable owns the value, and the end of the statement comes soon.
    Keep,
    /// Nothing else clears the copy before other code runs.
    Clear,
    /// As `Clear`, and also what an inner call released on its own path.
    ClearAgain,
}

/// Where an expression's temporaries begin; see
/// [`Compiler::temporaries_start`].
#[derive(Clone, Copy)]
pub(crate) struct TemporariesStart {
    next: usize,
    position: usize,
    /// The highest register the enclosing code had reached.
    outer_reach: usize,
}

impl Compiler<'_> {
    /// Where the next expression's temporaries begin. Registers are handed
    /// back and allocated again within an expression (see
    /// `crate::temporaries`), so the expression's registers are those from
    /// here up to the highest one it reaches.
    pub(crate) fn temporaries_start(&mut self) -> TemporariesStart {
        let start = TemporariesStart {
            next: self.next,
            position: self.position(),
            outer_reach: self.reach,
        };
        self.reach = self.next;
        start
    }

    /// The temporaries of the expression compiled since `start`.
    pub(crate) fn temporaries_since(&mut self, start: TemporariesStart) -> Temporaries {
        let end = self.reach.max(self.next);
        self.reach = start.outer_reach.max(end);
        Temporaries {
            registers: (start.next, end),
            instructions: (start.position, self.position()),
        }
    }

    /// Clears the temporaries a call was built from, right after the call;
    /// `result` is the call's own result and stays.
    pub(crate) fn release_call_operands(
        &mut self,
        start: TemporariesStart,
        result: Reg,
        line: usize,
    ) {
        self.release_call_operands_impl(start, result, line, LocalCopies::Keep);
    }

    /// A guarded arm hands its slots back without extending the join's
    /// cleanup. Even a copy of a named local must be cleared here because
    /// the call can replace that local through an escaped reference.
    pub(super) fn release_guarded_call_operands(
        &mut self,
        start: TemporariesStart,
        result: Reg,
        line: usize,
    ) {
        self.release_call_operands_impl(start, result, line, LocalCopies::ClearAgain);
    }

    fn release_call_operands_impl(
        &mut self,
        start: TemporariesStart,
        result: Reg,
        line: usize,
        local_copies: LocalCopies,
    ) {
        let operands = self.temporaries_since(start);
        // A sibling operand may have handed a register back without
        // clearing it, so one this call never writes may own something.
        for register in self.owning(&operands, Some(result), false, local_copies) {
            self.release(register, line);
        }
    }

    /// Clears the temporaries of an operand that was handed on: an argument
    /// once it is sent, an element once it is in its array. The call or the
    /// array then owns the value alone, as in PHP, so that a parameter set
    /// to null frees it and an array frees its elements in their order.
    pub(crate) fn release_consumed(&mut self, start: TemporariesStart, line: usize) {
        let operands = self.temporaries_since(start);
        // A literal or a copy of a variable, which is most of them.
        let code = self.function.instructions.get(operands.instructions());
        if code.is_some_and(|code| {
            code.iter()
                .all(|instruction| matches!(instruction, Instruction::Load { .. }))
        }) {
            return;
        }
        // What an earlier operand left in a register that this one never
        // writes is not this one's to release.
        for register in self.owning(&operands, None, true, LocalCopies::Keep) {
            self.release(register, line);
        }
    }

    /// Clears what an operand of `&&` or `||` was computed from, once it is
    /// decided: PHP frees it before what follows.
    /// Only what this operand wrote; the end of the statement or condition
    /// clears the rest.
    pub(crate) fn release_decided(&mut self, temporaries: &Temporaries, line: usize) {
        let owning = self.owning(temporaries, None, true, LocalCopies::Keep);
        self.clear_registers(&owning, line);
    }

    /// As [`Self::release_decided`], for the condition of `?:`, where each way
    /// out clears for itself.
    pub(super) fn release_condition(&mut self, temporaries: &Temporaries, line: usize) {
        for register in self.owning(temporaries, None, true, LocalCopies::Keep) {
            self.release(register, line);
        }
    }

    /// Clears the temporaries of a part of a statement that no other clear
    /// follows: the step of a `for`, or a `foreach` that ends. A branch calls
    /// this on each way out.
    pub(crate) fn clear_owning_temporaries(&mut self, temporaries: &Temporaries, line: usize) {
        let owning = self.loop_owning_temporaries(temporaries);
        self.clear_registers(&owning, line);
    }

    /// The temporaries of a part of a statement that no other clear follows.
    pub(crate) fn loop_owning_temporaries(&self, temporaries: &Temporaries) -> Vec<Reg> {
        self.owning(temporaries, None, false, LocalCopies::Clear)
    }

    /// Clears what the subject of a `foreach` was computed from, before the
    /// loop starts.
    pub(crate) fn release_all_but(&mut self, operands: &Temporaries, subject: Reg, line: usize) {
        for register in self.owning(operands, Some(subject), true, LocalCopies::Clear) {
            self.release(register, line);
        }
    }

    /// Compiles an expression whose value the statement goes on with, and
    /// clears what it was computed from: `(1 === new A)[$key]` destroys the
    /// `A` before it reads `$key`.
    pub(super) fn compile_subject(
        &mut self,
        expression: &ast::Expression,
    ) -> Result<Reg, CompileError> {
        let start = self.temporaries_start();
        let subject = self.compile_expression(expression)?;
        let operands = self.temporaries_since(start);
        let line = self.lines.line(expression.span.start);
        for register in self.owning(&operands, Some(subject), true, LocalCopies::Keep) {
            self.release(register, line);
        }
        Ok(subject)
    }

    /// The temporaries of a used expression that may own an object. The end
    /// of the statement clears the copies of variables.
    pub(crate) fn owning_temporaries(&self, temporaries: &Temporaries) -> Vec<Reg> {
        self.owning(temporaries, None, false, LocalCopies::Keep)
    }

    /// Whether `register`, which holds the result of the expression compiled
    /// since `start`, may be the only owner of an object, or hold a copy of a
    /// variable that the program could empty before the statement ends.
    pub(crate) fn result_may_own(&mut self, start: TemporariesStart, register: Reg) -> bool {
        let temporaries = self.temporaries_since(start);
        // A later pass lets an instruction read a plain variable itself.
        if let Some([Instruction::Read { place, .. }]) =
            self.function.instructions.get(temporaries.instructions())
            && place.path.is_empty()
            && matches!(place.scope, PlaceScope::Local)
            && self.locals.values().any(|local| *local == place.base)
        {
            return false;
        }
        self.owning(&temporaries, None, true, LocalCopies::Clear)
            .contains(&register)
    }

    /// Clears a temporary that nothing reads until it is allocated again.
    pub(super) fn release(&mut self, register: Reg, line: usize) {
        let position = self.emit(Instruction::Clear { register }, line);
        self.released.insert(register, position);
    }

    pub(crate) fn clear_registers(&mut self, registers: &[Reg], line: usize) {
        for &register in registers {
            let position = self.emit(Instruction::Clear { register }, line);
            self.released.clear(register, position);
        }
    }

    /// Clears the temporaries of an `if`, `while`, `do` or `for` condition,
    /// on each way out of the branch.
    ///
    /// A condition starts a statement, or a new round of a loop, when every
    /// free register is empty or holds what owns nothing: the previous
    /// statement's end cleared them, and the previous round cleared what it
    /// owned. So a register a short-circuited path never writes owns
    /// nothing either.
    pub(crate) fn clear_condition_temporaries(&mut self, temporaries: &Temporaries, line: usize) {
        let owning = self.condition_owning_temporaries(temporaries);
        self.clear_registers(&owning, line);
    }

    pub(crate) fn condition_owning_temporaries(&self, temporaries: &Temporaries) -> Vec<Reg> {
        self.owning(temporaries, None, true, LocalCopies::Clear)
    }

    /// `clean_start`: the registers own nothing when the expression begins.
    fn owning(
        &self,
        temporaries: &Temporaries,
        keep: Option<Reg>,
        clean_start: bool,
        local_copies: LocalCopies,
    ) -> Vec<Reg> {
        let code = self
            .function
            .instructions
            .get(temporaries.instructions())
            .unwrap_or_default();
        let locals: HashSet<Reg> = self.locals.values().copied().collect();
        let expression = Expression::new(
            code,
            &locals,
            clean_start,
            local_copies != LocalCopies::Keep,
        );
        // A register an inner call released was cleared then, and holds
        // nothing until it is allocated again. Skipping those keeps nested
        // calls (`new A(new A(new A(...)))`) from looking at every register
        // of every inner call.
        temporaries
            .registers()
            .filter(|index| {
                local_copies == LocalCopies::ClearAgain || !self.released.contains(*index)
            })
            .map(|index| Reg(index as u16))
            .filter(|register| Some(*register) != keep)
            .filter(|register| !locals.contains(register))
            .filter(|register| !expression.holds_a_scalar(temporaries.instructions.0, *register))
            .collect()
    }
}
