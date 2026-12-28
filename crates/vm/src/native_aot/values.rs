//! Register, operator and array helpers for generated native code: one
//! function per instruction, out of line.
//!
//! ```php
//! $label = $prefix . $name;    // concat(ip, dst, lhs, rhs)
//! if ($kind === 'json') {}     // identical(...), then is_truthy(...)
//! $items[] = $item;            // array_push(...)
//! ```
//!
//! # Code size
//!
//! A generated function calls one helper per instruction, so the code of a
//! PHP function is a row of calls: a few register moves, one `call`, one
//! test of the answer. Every helper with more than a handful of machine
//! instructions is `#[inline(never)]`, and a release of a heap value goes
//! through one cold function, so neither the helpers nor `Value`'s drop glue
//! are copied into the generated code at each of the thousands of places
//! that use them.
//!
//! # Semantics
//!
//! Each helper first does what the interpreter loop's simple step does for
//! its instruction (`crate::fast::scalar_step`), then what the value tier
//! does (`crate::fast_values`), in the same order and on the same
//! conditions, without building an [`Instruction`](phera_bytecode::Instruction)
//! or passing a `match` over every instruction. Whatever neither does (a
//! warning, an object operand, a PHP reference) leaves the instruction to
//! the interpreter, `CompiledExit::Interpret { ip }`, whose general handler
//! applies every PHP rule.

use std::rc::Rc;

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CastKind, ConstId, FetchMode, IncDec, PathId, Reg, UnaryOp,
};
use phera_value::{Value, to_bool};

use super::{CompiledExit, NativeAotCtx};
use crate::fast::{
    ScalarStep, any_index_step, assign_literal, duplicate, holds_plain, identity_condition,
    integer_arithmetic, integer_condition, owns_heap_values,
};
use crate::fast_values::{
    array_key_exists, array_push, array_set, assign_op_value, binary_condition, binary_int_value,
    binary_value, cast_value, unary_value,
};
use crate::operators::fast_binary;

/// Drops a value that owns memory. Out of line and cold, so that the drop
/// glue of `Value` is not copied into every helper that overwrites a
/// register.
#[cold]
#[inline(never)]
pub(super) fn release(value: Option<Value>) {
    drop(value);
}

/// Writes `value` into a register outside the guarded loop: over a value
/// that owns no memory with a plain store, over anything else through
/// [`release`].
#[inline(always)]
fn write_register(slot: &mut Option<Value>, value: Value) {
    let old = slot.replace(value);
    if holds_plain(&old) {
        std::mem::forget(old);
    } else {
        release(old);
    }
}

impl<const G: bool> NativeAotCtx<'_, '_, G> {
    // -------------------------------------------------------------------------
    // Writing registers
    // -------------------------------------------------------------------------

    /// Writes `value` into `dst` for the instruction at `ip`. In the guarded
    /// loop a release that made a destructor due leaves for it.
    #[inline(always)]
    pub(super) fn put(&mut self, ip: u32, dst: Reg, value: Value) -> Result<(), CompiledExit> {
        let Some(slot) = self.machine.registers.slot_mut_at(self.base + dst.index()) else {
            return Err(CompiledExit::Interpret { ip });
        };
        if G && owns_heap_values(slot) {
            if crate::fast::replace(slot, value) == ScalarStep::Released {
                return self.done(ip);
            }
            return Ok(());
        }
        write_register(slot, value);
        Ok(())
    }

    /// [`Self::put`] of an integer, in place over an integer.
    #[inline(always)]
    fn put_int(&mut self, ip: u32, dst: Reg, value: i64) -> Result<(), CompiledExit> {
        if let Some(slot) = self.machine.registers.slot_mut_at(self.base + dst.index()) {
            match slot {
                Some(Value::Int(target)) => {
                    *target = value;
                    return Ok(());
                }
                None => {
                    *slot = Some(Value::Int(value));
                    return Ok(());
                }
                _ => {}
            }
        }
        self.put(ip, dst, Value::Int(value))
    }

    /// Where an operation of the value tier (`crate::fast_values`) leaves
    /// the instruction at `ip`.
    #[inline(always)]
    fn after_value_step(&self, ip: u32, step: ScalarStep) -> Result<(), CompiledExit> {
        match step {
            ScalarStep::Complete => Ok(()),
            ScalarStep::Released => self.done(ip),
            ScalarStep::Fallback => Err(CompiledExit::Interpret { ip }),
        }
    }

    /// The integer in register `reg`, if it holds one.
    #[inline(always)]
    fn int_at(&self, reg: Reg) -> Option<i64> {
        match self.slot(reg).as_deref() {
            Some(Some(Value::Int(value))) => Some(*value),
            _ => None,
        }
    }

    /// Writes an integer into `dst`. Answers whether the write made a
    /// destructor due (only ever in the guarded loop).
    #[inline(always)]
    pub fn load_int(&mut self, dst: Reg, value: i64) -> bool {
        let written = self.write_int(dst, value);
        G && matches!(written, Err(CompiledExit::Destructors { .. }))
    }

    #[inline(never)]
    fn write_int(&mut self, dst: Reg, value: i64) -> Result<(), CompiledExit> {
        self.put_int(0, dst, value)
    }

    /// Writes a boolean into `dst`. Answers whether a destructor became due.
    #[inline(always)]
    pub fn load_bool(&mut self, dst: Reg, value: bool) -> bool {
        self.set_reg(dst, Value::Bool(value))
    }

    /// Writes null into `dst`. Answers whether a destructor became due.
    #[inline(always)]
    pub fn load_null(&mut self, dst: Reg) -> bool {
        self.set_reg(dst, Value::Null)
    }

    /// Writes a float into `dst`. Answers whether a destructor became due.
    #[inline(always)]
    pub fn load_float(&mut self, dst: Reg, value: f64) -> bool {
        self.set_reg(dst, Value::Float(value))
    }

    /// Writes `value` directly into register `reg`. Answers whether the
    /// guarded loop's release made a destructor due.
    #[inline(always)]
    pub fn set_reg(&mut self, reg: Reg, value: Value) -> bool {
        let written = self.write_value(reg, value);
        G && matches!(written, Err(CompiledExit::Destructors { .. }))
    }

    #[inline(never)]
    fn write_value(&mut self, reg: Reg, value: Value) -> Result<(), CompiledExit> {
        self.put(0, reg, value)
    }

    /// Empties register `reg`. Answers whether the guarded loop's release
    /// made a destructor due.
    #[inline(always)]
    pub fn clear_reg(&mut self, reg: Reg) -> bool {
        let released = self.empty_register(reg);
        G && released && self.machine.ids.has_doomed()
    }

    #[inline(never)]
    fn empty_register(&mut self, reg: Reg) -> bool {
        let Some(slot) = self.machine.registers.slot_mut_at(self.base + reg.index()) else {
            return false;
        };
        if G {
            *slot = None;
            return true;
        }
        let old = slot.take();
        if holds_plain(&old) {
            std::mem::forget(old);
        } else {
            release(old);
        }
        false
    }

    // -------------------------------------------------------------------------
    // Loads, moves and assignments
    // -------------------------------------------------------------------------

    /// Empties a run of registers that follow each other's `Clear`s in one
    /// block (`Clear` at `ip`, `ip + 1`, ...): one call for the whole run.
    /// In the guarded loop the run stops at the release that made a
    /// destructor due, exactly where single `Clear`s would have.
    #[inline(never)]
    pub fn clear_regs(&mut self, ip: u32, regs: &[Reg]) -> Result<(), CompiledExit> {
        for (offset, &reg) in (0u32..).zip(regs) {
            if self.empty_register(reg) && G && self.machine.ids.has_doomed() {
                return Err(CompiledExit::Destructors {
                    ip: ip + offset + 1,
                });
            }
        }
        Ok(())
    }

    /// Empties the registers of one bytecode instruction in their original
    /// order. If a destructor interrupts the set, resume at the same
    /// instruction so the slots already cleared are empty on re-entry.
    #[inline(never)]
    pub fn clear_set(
        &mut self,
        ip: u32,
        registers: phera_bytecode::RegisterSet,
    ) -> Result<(), CompiledExit> {
        for reg in registers.iter() {
            if self.clear_reg(reg) {
                let ip = if reg == registers.last() { ip + 1 } else { ip };
                return Err(CompiledExit::Destructors { ip });
            }
        }
        Ok(())
    }

    /// The integer `reg` holds, for a `switch` over integer cases
    /// (a run of `BinaryIntBranchIf` `==` on one register): generated
    /// code then jumps straight to the matching case. `None` (anything
    /// but a plain integer) runs the comparisons one by one.
    #[inline(always)]
    pub fn switch_int(&self, reg: Reg) -> Option<i64> {
        self.int_at(reg)
    }

    /// The bytes of the string `reg` holds, for a `switch` whose cases are
    /// strings that are not numeric (so that `==` is byte equality):
    /// generated code then jumps straight to the matching case. `None`
    /// (anything but a plain string) runs the comparisons one by one.
    #[inline(always)]
    pub fn switch_str(&self, reg: Reg) -> Option<&[u8]> {
        match self.slot(reg).as_deref() {
            Some(Some(Value::InternedStr(text))) => Some(text.as_bytes()),
            Some(Some(Value::String(_))) => self
                .machine
                .registers
                .stored_at(self.base + reg.index())?
                .as_ref()?
                .as_str_bytes(),
            _ => None,
        }
    }

    /// `LoadConst`: unit constant `constant` into `dst`.
    #[inline(never)]
    pub fn load_const(&mut self, ip: u32, dst: Reg, constant: ConstId) -> Result<(), CompiledExit> {
        let Some(value) = self
            .machine
            .code
            .cache(self.frame.function)
            .constants
            .get(constant.index())
        else {
            return Err(CompiledExit::Interpret { ip });
        };
        let value = value.clone();
        self.put(ip, dst, value)
    }

    /// `AssignConst`: a copy of unit constant `constant` into `local`.
    #[inline(never)]
    pub fn assign_const(
        &mut self,
        ip: u32,
        local: Reg,
        constant: ConstId,
    ) -> Result<(), CompiledExit> {
        let Some(literal) = self
            .machine
            .code
            .cache(self.frame.function)
            .constants
            .get(constant.index())
        else {
            return Err(CompiledExit::Interpret { ip });
        };
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = assign_literal::<G, _>(slots, local, literal);
        self.after_value_step(ip, step)
    }

    /// `Move`: a copy of `src` (seen through a reference) into `dst`.
    #[inline(never)]
    pub fn move_reg(&mut self, ip: u32, dst: Reg, src: Reg) -> Result<(), CompiledExit> {
        let value = match self.slot(src).as_deref() {
            Some(Some(Value::Int(value))) => {
                let value = *value;
                return self.put_int(ip, dst, value);
            }
            Some(Some(value)) => duplicate(&value.deref()),
            _ => return Err(CompiledExit::Interpret { ip }),
        };
        self.put(ip, dst, value)
    }

    /// `Assign`: `$local = $src`. A local holding a PHP reference writes
    /// through it on the VM's path.
    #[inline(never)]
    pub fn assign_reg(&mut self, ip: u32, local: Reg, src: Reg) -> Result<(), CompiledExit> {
        if matches!(self.slot(local).as_deref(), Some(Some(Value::Reference(_)))) {
            return self.general(ip);
        }
        let value = match self.slot(src).as_deref() {
            Some(Some(Value::Int(value))) => {
                let value = *value;
                return self.put_int(ip, local, value);
            }
            Some(Some(value)) => duplicate(&value.deref()),
            _ => return self.general(ip),
        };
        self.put(ip, local, value)
    }

    /// `AssignTake`: moves the temporary `src` into `local`.
    #[inline(never)]
    pub fn assign_take(&mut self, ip: u32, local: Reg, src: Reg) -> Result<(), CompiledExit> {
        match (self.slot(local).as_deref(), self.slot(src).as_deref()) {
            (Some(Some(Value::Reference(_))), _)
            | (_, Some(Some(Value::Reference(_)) | None) | None)
            | (None, _) => return Err(CompiledExit::Interpret { ip }),
            _ => {}
        }
        let Some(value) = self.machine.registers.take_defined(self.base + src.index()) else {
            return Err(CompiledExit::Interpret { ip });
        };
        self.put(ip, local, value)
    }

    /// `UnsetLocal` of a local that holds no array, object or reference
    /// (those forget a bound global and close generators on the VM's path).
    #[inline(never)]
    pub fn unset_local(&mut self, ip: u32, local: Reg) -> Result<(), CompiledExit> {
        let Some(slot) = self
            .machine
            .registers
            .slot_mut_at(self.base + local.index())
        else {
            return Err(CompiledExit::Interpret { ip });
        };
        if matches!(
            slot,
            Some(Value::Object(_) | Value::Array(_) | Value::Reference(_))
        ) {
            return Err(CompiledExit::Interpret { ip });
        }
        let old = slot.take();
        if holds_plain(&old) {
            std::mem::forget(old);
        } else {
            release(old);
        }
        Ok(())
    }

    // -------------------------------------------------------------------------
    // Operators
    // -------------------------------------------------------------------------

    /// `Binary` with any operator but `.`, `===` and `!==` (see
    /// [`Self::concat`], [`Self::identical`]).
    #[inline(never)]
    pub fn binary_op(
        &mut self,
        ip: u32,
        op: BinaryOp,
        dst: Reg,
        lhs: Reg,
        rhs: Reg,
    ) -> Result<(), CompiledExit> {
        if let (Some(left), Some(right)) = (self.int_at(lhs), self.int_at(rhs)) {
            if let Some(value) = integer_arithmetic(op, left, right) {
                return self.put_int(ip, dst, value);
            }
            if let Some(holds) = integer_condition(op, left, right) {
                return self.put(ip, dst, Value::Bool(holds));
            }
        } else if let (Some(Some(left)), Some(Some(right))) =
            (self.slot(lhs).as_deref(), self.slot(rhs).as_deref())
            && let Some(value) = fast_binary(op, left, right)
        {
            return self.put(ip, dst, value);
        }
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = binary_value::<G>(slots, op, dst, (lhs, rhs));
        self.after_value_step(ip, step)
    }

    /// `Binary` concatenation, `$text = $left . $right`: appended in place
    /// when `dst` is `lhs`, as interpolation builds its strings.
    #[inline(never)]
    pub fn concat(&mut self, ip: u32, dst: Reg, lhs: Reg, rhs: Reg) -> Result<(), CompiledExit> {
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = binary_value::<G>(slots, BinaryOp::Concat, dst, (lhs, rhs));
        self.after_value_step(ip, step)
    }

    /// `Binary` identity: `$a === $b`, or `$a !== $b` with `negate`.
    #[inline(never)]
    pub fn identical(
        &mut self,
        ip: u32,
        dst: Reg,
        (lhs, rhs): (Reg, Reg),
        negate: bool,
    ) -> Result<(), CompiledExit> {
        if let (Some(left), Some(right)) = (self.int_at(lhs), self.int_at(rhs)) {
            return self.put(ip, dst, Value::Bool((left == right) != negate));
        }
        let op = if negate {
            BinaryOp::NotIdentical
        } else {
            BinaryOp::Identical
        };
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = binary_value::<G>(slots, op, dst, (lhs, rhs));
        self.after_value_step(ip, step)
    }

    /// `BinaryInt`: `dst = lhs <op> rhs` with an integer literal `rhs`.
    #[inline(never)]
    pub fn binary_int(
        &mut self,
        ip: u32,
        op: BinaryOp,
        dst: Reg,
        lhs: Reg,
        rhs: i32,
    ) -> Result<(), CompiledExit> {
        let right = i64::from(rhs);
        if let Some(left) = self.int_at(lhs) {
            if let Some(value) = integer_arithmetic(op, left, right) {
                return self.put_int(ip, dst, value);
            }
            if let Some(holds) = integer_condition(op, left, right) {
                return self.put(ip, dst, Value::Bool(holds));
            }
        } else if let Some(Some(left)) = self.slot(lhs).as_deref()
            && let Some(value) = fast_binary(op, left, &Value::Int(right))
        {
            return self.put(ip, dst, value);
        }
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = binary_int_value::<G>(slots, op, dst, (lhs, rhs));
        self.after_value_step(ip, step)
    }

    /// `AssignOp` (`$local <op>= $src`), or `AssignOpTake` with `take`,
    /// which also empties the dead temporary `src`.
    #[inline(never)]
    pub fn assign_op(
        &mut self,
        ip: u32,
        op: BinaryOp,
        (local, src): (Reg, Reg),
        take: bool,
    ) -> Result<(), CompiledExit> {
        // Read the right operand before borrowing the local: `$x += $x`
        // uses the old value on both sides.
        if let Some(right) = self.int_at(src)
            && let Some(Some(Value::Int(left))) = self
                .machine
                .registers
                .slot_mut_at(self.base + local.index())
        {
            if let Some(value) = integer_arithmetic(op, *left, right) {
                // A taken `src` holds an integer: nothing to release.
                *left = value;
                return Ok(());
            }
        } else if !(take && G && self.slot(src).as_deref().is_some_and(owns_heap_values))
            && let (Some(Some(left)), Some(Some(right))) =
                (self.slot(local).as_deref(), self.slot(src).as_deref())
            && let Some(value) = fast_binary(op, left, right)
        {
            let written = self.put(ip, local, value);
            if take && !matches!(written, Err(CompiledExit::Interpret { .. })) {
                self.empty_register(src);
            }
            return written;
        }
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = assign_op_value::<G>(slots, op, local, src, take);
        self.after_value_step(ip, step)
    }

    /// `AssignOp` concatenation, `$text .= $more` (`AssignOpTake` with
    /// `take`): appended in place.
    #[inline(never)]
    pub fn assign_concat(
        &mut self,
        ip: u32,
        local: Reg,
        src: Reg,
        take: bool,
    ) -> Result<(), CompiledExit> {
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = assign_op_value::<G>(slots, BinaryOp::Concat, local, src, take);
        self.after_value_step(ip, step)
    }

    /// `Unary`: `-$x` of an integer, or `!`, `-`, `~`, `+` of a plain value.
    #[inline(never)]
    pub fn unary_op(
        &mut self,
        ip: u32,
        op: UnaryOp,
        dst: Reg,
        src: Reg,
    ) -> Result<(), CompiledExit> {
        if op == UnaryOp::Negate
            && let Some(negative) = self.int_at(src).and_then(i64::checked_neg)
        {
            return self.put_int(ip, dst, negative);
        }
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = unary_value::<G>(slots, op, dst, src);
        self.after_value_step(ip, step)
    }

    /// `Cast`: `(string)`, `(int)`, `(bool)`, `(float)` or `(array)`, where
    /// the conversion raises nothing.
    #[inline(never)]
    pub fn cast(&mut self, ip: u32, to: CastKind, dst: Reg, src: Reg) -> Result<(), CompiledExit> {
        // A cast to the type the value has already: a copy.
        let same = match (to, self.slot(src).as_deref()) {
            (CastKind::Bool, Some(Some(value @ Value::Boolean(_))))
            | (CastKind::Int, Some(Some(value @ Value::Int(_))))
            | (CastKind::Float, Some(Some(value @ Value::Double(_))))
            | (CastKind::String, Some(Some(value @ (Value::InternedStr(_) | Value::String(_)))))
            | (CastKind::Array, Some(Some(value @ Value::Array(_)))) => Some(value.clone()),
            _ => None,
        };
        if let Some(value) = same {
            return self.put(ip, dst, value);
        }
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = cast_value::<G>(slots, to, dst, src);
        self.after_value_step(ip, step)
    }

    /// `IncDecLocal`: `$i++`, `++$i`, `$i--`, `--$i` of an integer, the
    /// expression's value into `dst`.
    #[inline(never)]
    pub fn inc_dec_local(
        &mut self,
        ip: u32,
        mode: IncDec,
        dst: Reg,
        local: Reg,
    ) -> Result<(), CompiledExit> {
        let Some(Some(Value::Int(current))) = self
            .machine
            .registers
            .slot_mut_at(self.base + local.index())
        else {
            return Err(CompiledExit::Interpret { ip });
        };
        let old = *current;
        let delta = match mode {
            IncDec::PreIncrement | IncDec::PostIncrement => 1,
            IncDec::PreDecrement | IncDec::PostDecrement => -1,
        };
        let Some(new) = old.checked_add(delta) else {
            return Err(CompiledExit::Interpret { ip });
        };
        *current = new;
        let result = match mode {
            IncDec::PostIncrement | IncDec::PostDecrement => old,
            IncDec::PreIncrement | IncDec::PreDecrement => new,
        };
        // The variable has changed, so this store must not fall back. The
        // result goes to a temporary that never holds an object.
        match self.put_int(ip, dst, result) {
            Err(CompiledExit::Interpret { .. }) => Ok(()),
            other => other,
        }
    }

    /// `IncLocalJump`'s increment: `$i += delta` of an integer in place.
    #[inline(never)]
    pub fn inc_local(&mut self, ip: u32, local: Reg, delta: i8) -> Result<(), CompiledExit> {
        if let Some(Some(Value::Int(current))) = self
            .machine
            .registers
            .slot_mut_at(self.base + local.index())
            && let Some(next) = current.checked_add(i64::from(delta))
        {
            *current = next;
            return Ok(());
        }
        Err(CompiledExit::Interpret { ip })
    }

    // -------------------------------------------------------------------------
    // Conditions of branches
    // -------------------------------------------------------------------------

    /// `JumpIf` / `JumpIfNot`: whether `reg` is truthy.
    #[inline(never)]
    pub fn is_truthy(&mut self, ip: u32, reg: Reg) -> Result<bool, CompiledExit> {
        match self.slot(reg).as_deref() {
            Some(Some(Value::Boolean(value))) => Ok(value.get()),
            Some(Some(value)) => {
                super::direct::condition(value).ok_or(CompiledExit::Interpret { ip })
            }
            _ => Err(CompiledExit::Interpret { ip }),
        }
    }

    /// `JumpIfNull` / `JumpIfNotNull`: whether `reg` holds null (seen
    /// through a reference). An unset register warns on the VM's path.
    #[inline(never)]
    pub fn is_null(&mut self, ip: u32, reg: Reg) -> Result<bool, CompiledExit> {
        match self.slot(reg).as_deref() {
            Some(Some(value)) => Ok(value.deref().is_null()),
            _ => Err(CompiledExit::Interpret { ip }),
        }
    }

    /// [`Self::is_null`] for a quiet test, to which an unset register is null.
    #[inline(never)]
    pub fn is_null_or_unset(&mut self, ip: u32, reg: Reg) -> Result<bool, CompiledExit> {
        match self.slot(reg).as_deref() {
            Some(None) => Ok(true),
            _ => self.is_null(ip, reg),
        }
    }

    /// `BinaryBranch` / `BinaryBranchIf`: whether `lhs <op> rhs` holds.
    #[inline(never)]
    pub fn compare_branch(
        &mut self,
        ip: u32,
        op: BinaryOp,
        lhs: Reg,
        rhs: Reg,
    ) -> Result<bool, CompiledExit> {
        if let (Some(left), Some(right)) = (self.int_at(lhs), self.int_at(rhs))
            && let Some(holds) = integer_condition(op, left, right)
        {
            return Ok(holds);
        }
        let other_operand = self.slot(lhs);
        let operand = self.slot(rhs);
        let (Some(Some(left)), Some(Some(right))) = (other_operand.as_deref(), operand.as_deref())
        else {
            return Err(CompiledExit::Interpret { ip });
        };
        let left = left.deref();
        let right = right.deref();
        if let Some(value) = fast_binary(op, &left, &right) {
            return Ok(match value {
                Value::Boolean(holds) => holds.get(),
                other => to_bool(&other),
            });
        }
        if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
            && let Some(same) = identity_condition(&left, &right)
        {
            return Ok(same == (op == BinaryOp::Identical));
        }
        binary_condition(op, &left, &right).ok_or(CompiledExit::Interpret { ip })
    }

    /// `BinaryIntBranch` / `BinaryIntBranchIf`: whether `lhs <op> rhs` holds
    /// for an integer literal `rhs`.
    #[inline(never)]
    pub fn compare_int_branch(
        &mut self,
        ip: u32,
        op: BinaryOp,
        lhs: Reg,
        rhs: i32,
    ) -> Result<bool, CompiledExit> {
        let right = i64::from(rhs);
        if let Some(left) = self.int_at(lhs)
            && let Some(holds) = integer_condition(op, left, right)
        {
            return Ok(holds);
        }
        let operand = self.slot(lhs);
        let Some(Some(left)) = operand.as_deref() else {
            return Err(CompiledExit::Interpret { ip });
        };
        if let Some(value) = fast_binary(op, left, &Value::Int(right)) {
            return Ok(to_bool(&value));
        }
        binary_condition(op, &left.deref(), &Value::Int(right))
            .ok_or(CompiledExit::Interpret { ip })
    }

    // -------------------------------------------------------------------------
    // Arrays and unary built-ins
    // -------------------------------------------------------------------------

    /// `NewArray`: `[]`, sized for `capacity` elements. See
    /// [`crate::arrays::new_array`].
    #[inline(never)]
    pub fn new_array(&mut self, ip: u32, dst: Reg, capacity: u16) -> Result<(), CompiledExit> {
        self.put(ip, dst, crate::arrays::new_array(capacity))
    }

    /// `ArrayPush`: `$array[] = $src` while an array literal is built.
    #[inline(never)]
    pub fn array_push(&mut self, ip: u32, array: Reg, src: Reg) -> Result<(), CompiledExit> {
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = array_push(slots, array, src);
        self.after_value_step(ip, step)
    }

    /// `ArraySet`: `$array[$key] = $src` while an array literal is built.
    #[inline(never)]
    pub fn array_set(
        &mut self,
        ip: u32,
        array: Reg,
        key: Reg,
        src: Reg,
    ) -> Result<(), CompiledExit> {
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = array_set(slots, array, key, src);
        self.after_value_step(ip, step)
    }

    /// `ArrayFill`: the element at `position` of the array literal gets the
    /// value of `src`.
    #[inline(never)]
    pub fn array_fill(
        &mut self,
        ip: u32,
        array: Reg,
        src: Reg,
        position: usize,
    ) -> Result<(), CompiledExit> {
        let value = match self.slot(src).as_deref() {
            Some(Some(value)) => duplicate(&value.deref()),
            _ => return self.general(ip),
        };
        let slot = self
            .machine
            .registers
            .slot_mut_at(self.base + array.index());
        if let Some(Some(Value::Array(array))) = slot
            && array.for_filling().fill(position, value)
        {
            return Ok(());
        }
        self.general(ip)
    }

    /// `AppendLocal`: `$list[] = $src` on a local array.
    #[inline(never)]
    pub fn append_local(&mut self, ip: u32, local: Reg, src: Reg) -> Result<(), CompiledExit> {
        let operand = self.slot(src);
        let Some(Some(value)) = operand.as_deref() else {
            return self.general(ip);
        };
        let value = duplicate(&value.deref());
        let Some(Some(Value::Array(array))) = self
            .machine
            .registers
            .slot_mut_at(self.base + local.index())
        else {
            return self.general(ip);
        };
        match Rc::make_mut(array).push(value) {
            Ok(_) => Ok(()),
            Err(_) => self.general(ip),
        }
    }

    /// `ArrayKeyExists`: `array_key_exists($key, $array)` into `dst`.
    #[inline(never)]
    pub fn array_key_exists(
        &mut self,
        ip: u32,
        dst: Reg,
        key: Reg,
        array: Reg,
    ) -> Result<(), CompiledExit> {
        let slots = &mut self.machine.registers.tail_mut(self.base);
        let step = array_key_exists::<G>(slots, dst, key, array);
        self.after_value_step(ip, step)
    }

    /// `BuiltinUnary` and `NamespacedBuiltin`: `strlen`, `count`, `is_*`,
    /// `gettype` and the other one-argument built-ins that only look at
    /// their operand.
    #[inline(never)]
    pub fn builtin_unary(
        &mut self,
        ip: u32,
        op: BuiltinUnary,
        dst: Reg,
        src: Reg,
    ) -> Result<(), CompiledExit> {
        let value = match self.slot(src).as_deref() {
            Some(Some(value)) => crate::builtin_calls::builtin_value(op, value),
            _ => None,
        };
        match value {
            Some(Value::Int(value)) => self.put_int(ip, dst, value),
            Some(value) => self.put(ip, dst, value),
            None => Err(CompiledExit::Interpret { ip }),
        }
    }

    /// `FetchIndex`: `$base[$index]`, an integer key first, then string keys
    /// and string offsets, then the VM's element read.
    #[inline(never)]
    pub fn fetch_index_at(
        &mut self,
        ip: u32,
        dst: Reg,
        (base, index): (Reg, Reg),
        _path: PathId,
        mode: FetchMode,
    ) -> Result<(), CompiledExit> {
        let slots = &mut self.machine.registers.tail_mut(self.base);
        match any_index_step::<G, _>(dst, base, index, mode, slots) {
            ScalarStep::Complete => Ok(()),
            ScalarStep::Released => self.done(ip),
            ScalarStep::Fallback => {
                let step = self
                    .machine
                    .aot_fetch_index::<G>(self.position(ip), (dst, base, index, mode));
                self.finish_plain(ip, step)
            }
        }
    }
}
