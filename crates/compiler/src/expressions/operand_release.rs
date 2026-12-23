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
//! instruction, inside a loop on every round. The same goes for a copy of a
//! variable that the expression does not assign (`$i < $n` reads `$n` into
//! a register): the variable still holds the value, so releasing the copy
//! frees nothing. (A function the expression calls could still change the
//! variable through a PHP reference; the copy then lives until its register
//! is reused or the statement-end clear, a rare and short delay.)

mod owned_values;

use std::collections::HashSet;
use std::ops::Range;

use phera_bytecode::Reg;

use crate::Compiler;
use crate::ir::Instruction;
use owned_values::Expression;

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
        self.release_call_operands_impl(start, result, line, false);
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
        self.release_call_operands_impl(start, result, line, true);
    }

    fn release_call_operands_impl(
        &mut self,
        start: TemporariesStart,
        result: Reg,
        line: usize,
        clear_local_copies: bool,
    ) {
        let operands = self.temporaries_since(start);
        // A sibling operand may have handed a register back without
        // clearing it, so one this call never writes may own something.
        for register in self.owning(&operands, Some(result), false, clear_local_copies) {
            self.emit(Instruction::Clear { register }, line);
            self.released.insert(register.0);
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
        for register in self.owning(&operands, None, true, false) {
            self.emit(Instruction::Clear { register }, line);
            self.released.insert(register.0);
        }
    }

    /// Clears the temporaries of an expression that has been used (a loop
    /// subject). A branch calls this on each way out.
    pub(crate) fn clear_owning_temporaries(&mut self, temporaries: &Temporaries, line: usize) {
        let owning = self.owning_temporaries(temporaries);
        self.clear_registers(&owning, line);
    }

    /// The temporaries of a used expression that may own an object. For a
    /// statement with many ways out (a `switch` with a body per case), it
    /// is found once and cleared on each with [`Self::clear_registers`].
    pub(crate) fn owning_temporaries(&self, temporaries: &Temporaries) -> Vec<Reg> {
        self.owning(temporaries, None, false, false)
    }

    pub(crate) fn clear_registers(&mut self, registers: &[Reg], line: usize) {
        for &register in registers {
            self.emit(Instruction::Clear { register }, line);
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
        for register in self.owning(temporaries, None, true, false) {
            self.emit(Instruction::Clear { register }, line);
        }
    }

    pub(crate) fn condition_owning_temporaries(&self, temporaries: &Temporaries) -> Vec<Reg> {
        self.owning(temporaries, None, true, false)
    }

    /// `clean_start`: the registers own nothing when the expression begins.
    fn owning(
        &self,
        temporaries: &Temporaries,
        keep: Option<Reg>,
        clean_start: bool,
        clear_local_copies: bool,
    ) -> Vec<Reg> {
        let code = self
            .function
            .instructions
            .get(temporaries.instructions())
            .unwrap_or_default();
        let locals: HashSet<Reg> = self.locals.values().copied().collect();
        let expression = Expression::new(code, &locals, clean_start, clear_local_copies);
        // A register an inner call released was cleared then, and holds
        // nothing until it is allocated again. Skipping those keeps nested
        // calls (`new A(new A(new A(...)))`) from looking at every register
        // of every inner call.
        temporaries
            .registers()
            .filter(|index| {
                clear_local_copies
                    || !u16::try_from(*index).is_ok_and(|index| self.released.contains(&index))
            })
            .map(|index| Reg(index as u16))
            .filter(|register| Some(*register) != keep)
            .filter(|register| !locals.contains(register))
            .filter(|register| !expression.holds_a_scalar(temporaries.instructions.0, *register))
            .collect()
    }
}
