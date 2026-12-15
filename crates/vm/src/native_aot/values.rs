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
//! instructions is `#[inline(never)]`, and all register storage uses 8-byte
//! `Copy` [`VmVal`] handles backed by `VmHeap` so zero `drop_in_place::<Value>`
//! glue is ever copied into generated code.

use std::rc::Rc;

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CastKind, ConstId, FetchMode, IncDec, PathId, Reg, UnaryOp,
};
use phera_value::{PhpArray, Value, to_bool};

use super::{CompiledExit, NativeAotCtx};
use crate::fast::{
    ScalarStep, array_index_step, assign_literal, identity_condition, integer_arithmetic,
    integer_condition,
};
use crate::fast_values::{
    array_key_exists, array_push, array_set, assign_op_value, binary_condition, binary_int_value,
    binary_value, cast_value, unary_value,
};
use crate::operators::fast_binary;
use crate::vm_val::VmVal;

impl<const G: bool> NativeAotCtx<'_, '_, G> {
    // -------------------------------------------------------------------------
    // Writing registers
    // -------------------------------------------------------------------------

    /// Writes a `VmVal` into `dst` for the instruction at `ip`.
    #[inline(always)]
    pub(super) fn put_vm(&mut self, ip: u32, dst: Reg, val: VmVal) -> Result<(), CompiledExit> {
        let index = self.base + dst.index();
        if !self.machine.registers.has_window(index, 1) {
            self.machine.registers.heap.dec_ref(val);
            return Err(CompiledExit::Interpret { ip });
        }
        let freed = self.machine.registers.write_val(index, val);
        if G && freed {
            return self.done(ip);
        }
        Ok(())
    }

    /// Writes `value` into `dst` for the instruction at `ip`. In the guarded
    /// loop a release that made a destructor due leaves for it.
    #[inline(always)]
    pub(super) fn put(&mut self, ip: u32, dst: Reg, value: Value) -> Result<(), CompiledExit> {
        let index = self.base + dst.index();
        if !self.machine.registers.has_window(index, 1) {
            return Err(CompiledExit::Interpret { ip });
        }
        let val = self.machine.registers.heap.from_value(value);
        let freed = self.machine.registers.write_val(index, val);
        if G && freed {
            return self.done(ip);
        }
        Ok(())
    }

    /// [`Self::put`] of an integer.
    #[inline(always)]
    fn put_int(&mut self, ip: u32, dst: Reg, value: i64) -> Result<(), CompiledExit> {
        let val = self.machine.registers.heap.from_int(value);
        self.put_vm(ip, dst, val)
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
        self.machine.registers.int_at(self.base + reg.index())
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
        let written = self.write_vm(dst, VmVal::from_bool(value));
        G && matches!(written, Err(CompiledExit::Destructors { .. }))
    }

    /// Writes null into `dst`. Answers whether a destructor became due.
    #[inline(always)]
    pub fn load_null(&mut self, dst: Reg) -> bool {
        let written = self.write_vm(dst, VmVal::NULL);
        G && matches!(written, Err(CompiledExit::Destructors { .. }))
    }

    /// Writes a float into `dst`. Answers whether a destructor became due.
    #[inline(always)]
    pub fn load_float(&mut self, dst: Reg, value: f64) -> bool {
        let written = self.write_vm(dst, VmVal::from_f64(value));
        G && matches!(written, Err(CompiledExit::Destructors { .. }))
    }

    #[inline(never)]
    fn write_vm(&mut self, reg: Reg, val: VmVal) -> Result<(), CompiledExit> {
        self.put_vm(0, reg, val)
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
        self.machine.registers.clear_val(self.base + reg.index())
    }

    // -------------------------------------------------------------------------
    // Loads, moves and assignments
    // -------------------------------------------------------------------------

    /// Empties a run of registers that follow each other's `Clear`s in one
    /// block (`Clear` at `ip`, `ip + 1`, ...): one call for the whole run.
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

    /// The integer `reg` holds, for a `switch` over integer cases.
    #[inline(always)]
    pub fn switch_int(&self, reg: Reg) -> Option<i64> {
        self.int_at(reg)
    }

    /// The bytes of the string `reg` holds, for a `switch` whose cases are
    /// strings that are not numeric (so that `==` is byte equality).
    #[inline(always)]
    pub fn switch_str(&mut self, reg: Reg) -> Option<&[u8]> {
        let val = self.val(reg);
        self.machine
            .registers
            .heap
            .str_bytes(val, &mut self.small_buf)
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
        let val = self.machine.registers.heap.from_value_ref(value);
        self.put_vm(ip, dst, val)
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
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = assign_literal::<G, _>(slots, rc_bits, self.base, heap, local, literal);
        self.after_value_step(ip, step)
    }

    /// `Move`: a copy of `src` (seen through a reference) into `dst`.
    #[inline(never)]
    pub fn move_reg(&mut self, ip: u32, dst: Reg, src: Reg) -> Result<(), CompiledExit> {
        let val = self.val(src);
        if val.is_undef() {
            return Err(CompiledExit::Interpret { ip });
        }
        let dup = self.machine.registers.heap.duplicate_deref(val);
        self.put_vm(ip, dst, dup)
    }

    /// `Assign`: `$local = $src`. A local holding a PHP reference writes
    /// through it on the VM's path.
    #[inline(never)]
    pub fn assign_reg(&mut self, ip: u32, local: Reg, src: Reg) -> Result<(), CompiledExit> {
        if self.val(local).is_ref_handle() {
            return self.general(ip);
        }
        let val = self.val(src);
        if val.is_undef() {
            return self.general(ip);
        }
        let dup = self.machine.registers.heap.duplicate_deref(val);
        self.put_vm(ip, local, dup)
    }

    /// `AssignTake`: moves the temporary `src` into `local`.
    #[inline(never)]
    pub fn assign_take(&mut self, ip: u32, local: Reg, src: Reg) -> Result<(), CompiledExit> {
        let dst_idx = self.base + local.index();
        let src_idx = self.base + src.index();
        if !self.machine.registers.has_window(dst_idx, 1)
            || !self.machine.registers.has_window(src_idx, 1)
        {
            return Err(CompiledExit::Interpret { ip });
        }
        let dst_val = self.machine.registers.val_at(dst_idx);
        let src_val = self.machine.registers.val_at(src_idx);
        if dst_val.is_ref_handle() || src_val.is_undef() || src_val.is_ref_handle() {
            return Err(CompiledExit::Interpret { ip });
        }
        let val = self.machine.registers.take_val(src_idx);
        self.put_vm(ip, local, val)
    }

    /// `UnsetLocal` of a local that holds no array, object or reference
    /// (those forget a bound global and close generators on the VM's path).
    #[inline(never)]
    pub fn unset_local(&mut self, ip: u32, local: Reg) -> Result<(), CompiledExit> {
        let idx = self.base + local.index();
        if !self.machine.registers.has_window(idx, 1) {
            return Err(CompiledExit::Interpret { ip });
        }
        let val = self.machine.registers.val_at(idx);
        if val.is_arr_handle() || val.is_empty_arr() || val.is_obj_handle() || val.is_ref_handle() {
            return Err(CompiledExit::Interpret { ip });
        }
        self.machine.registers.clear_val(idx);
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
                return self.put_vm(ip, dst, VmVal::from_bool(holds));
            }
        }
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = binary_value::<G>(slots, rc_bits, self.base, heap, op, dst, (lhs, rhs));
        self.after_value_step(ip, step)
    }

    /// `Binary` concatenation, `$text = $left . $right`: appended in place
    /// when `dst` is `lhs`, as interpolation builds its strings.
    #[inline(never)]
    pub fn concat(&mut self, ip: u32, dst: Reg, lhs: Reg, rhs: Reg) -> Result<(), CompiledExit> {
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = binary_value::<G>(
            slots,
            rc_bits,
            self.base,
            heap,
            BinaryOp::Concat,
            dst,
            (lhs, rhs),
        );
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
        let lv = self.val(lhs);
        let rv = self.val(rhs);
        if let Some(same) = lv.fast_scalar_identical(rv) {
            return self.put_vm(ip, dst, VmVal::from_bool(same != negate));
        }
        let op = if negate {
            BinaryOp::NotIdentical
        } else {
            BinaryOp::Identical
        };
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = binary_value::<G>(slots, rc_bits, self.base, heap, op, dst, (lhs, rhs));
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
                return self.put_vm(ip, dst, VmVal::from_bool(holds));
            }
        }
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = binary_int_value::<G>(slots, rc_bits, self.base, heap, op, dst, (lhs, rhs));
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
        if let (Some(left), Some(right)) = (self.int_at(local), self.int_at(src))
            && let Some(value) = integer_arithmetic(op, left, right)
        {
            if take {
                self.machine.registers.clear_val(self.base + src.index());
            }
            return self.put_int(ip, local, value);
        }
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = assign_op_value::<G>(slots, rc_bits, self.base, heap, op, local, src, take);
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
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = assign_op_value::<G>(
            slots,
            rc_bits,
            self.base,
            heap,
            BinaryOp::Concat,
            local,
            src,
            take,
        );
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
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = unary_value::<G>(slots, rc_bits, self.base, heap, op, dst, src);
        self.after_value_step(ip, step)
    }

    /// `Cast`: `(string)`, `(int)`, `(bool)`, `(float)` or `(array)`, where
    /// the conversion raises nothing.
    #[inline(never)]
    pub fn cast(&mut self, ip: u32, to: CastKind, dst: Reg, src: Reg) -> Result<(), CompiledExit> {
        let val = self.val(src);
        let same = match to {
            CastKind::Bool => val.as_bool().is_some(),
            CastKind::Int => val.is_i48() || val.is_boxed_int_handle(),
            CastKind::Float => val.is_float(),
            CastKind::String => val.is_string(),
            CastKind::Array => val.is_empty_arr() || val.is_arr_handle(),
            _ => false,
        };
        if same {
            self.machine.registers.heap.inc_ref(val);
            return self.put_vm(ip, dst, val);
        }
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = cast_value::<G>(slots, rc_bits, self.base, heap, to, dst, src);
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
        let Some(old) = self.int_at(local) else {
            return Err(CompiledExit::Interpret { ip });
        };
        let delta = match mode {
            IncDec::PreIncrement | IncDec::PostIncrement => 1,
            IncDec::PreDecrement | IncDec::PostDecrement => -1,
        };
        let Some(new) = old.checked_add(delta) else {
            return Err(CompiledExit::Interpret { ip });
        };
        let new_val = self.machine.registers.heap.from_int(new);
        self.machine
            .registers
            .write_val(self.base + local.index(), new_val);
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
        if let Some(current) = self.int_at(local)
            && let Some(next) = current.checked_add(i64::from(delta))
        {
            let next_val = self.machine.registers.heap.from_int(next);
            self.machine
                .registers
                .write_val(self.base + local.index(), next_val);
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
        let val = self.val(reg);
        if val.is_undef() {
            return Err(CompiledExit::Interpret { ip });
        }
        Ok(self.machine.registers.heap.is_truthy(val))
    }

    /// `JumpIfNull` / `JumpIfNotNull`: whether `reg` holds null (seen
    /// through a reference). An unset register warns on the VM's path.
    #[inline(never)]
    pub fn is_null(&mut self, ip: u32, reg: Reg) -> Result<bool, CompiledExit> {
        let val = self.val(reg);
        if val.is_undef() {
            return Err(CompiledExit::Interpret { ip });
        }
        if val.is_null() {
            return Ok(true);
        }
        if let Some(cell) = self.machine.registers.heap.as_ref_cell(val) {
            return Ok(cell.borrow().is_null());
        }
        Ok(false)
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
        let lv = self.val(lhs);
        let rv = self.val(rhs);
        if matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
            && let Some(same) = lv.fast_scalar_identical(rv)
        {
            return Ok(same == (op == BinaryOp::Identical));
        }
        let (Some(left), Some(right)) = (
            self.machine.registers.heap.to_value_deref(lv),
            self.machine.registers.heap.to_value_deref(rv),
        ) else {
            return Err(CompiledExit::Interpret { ip });
        };
        if let Some(value) = fast_binary(op, &left, &right) {
            return Ok(match value {
                Value::Bool(holds) => holds,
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
        let Some(left) = self
            .machine
            .registers
            .read_value_deref(self.base + lhs.index())
        else {
            return Err(CompiledExit::Interpret { ip });
        };
        if let Some(value) = fast_binary(op, &left, &Value::Int(right)) {
            return Ok(to_bool(&value));
        }
        binary_condition(op, &left, &Value::Int(right)).ok_or(CompiledExit::Interpret { ip })
    }

    // -------------------------------------------------------------------------
    // Arrays and unary built-ins
    // -------------------------------------------------------------------------

    /// `NewArray`: `[]`, sized for `capacity` elements. An empty one is the
    /// immediate `VmVal::EMPTY_ARR` (zero allocation, zero refcount).
    #[inline(never)]
    pub fn new_array(&mut self, ip: u32, dst: Reg, capacity: u16) -> Result<(), CompiledExit> {
        if capacity == 0 {
            return self.put_vm(ip, dst, VmVal::EMPTY_ARR);
        }
        let array = Rc::new(PhpArray::with_capacity(capacity as usize));
        let val = self.machine.registers.heap.alloc_array(array);
        self.put_vm(ip, dst, val)
    }

    /// `ArrayPush`: `$array[] = $src` while an array literal is built.
    #[inline(never)]
    pub fn array_push(&mut self, ip: u32, array: Reg, src: Reg) -> Result<(), CompiledExit> {
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = array_push(slots, rc_bits, self.base, heap, array, src);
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
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = array_set(slots, rc_bits, self.base, heap, array, key, src);
        self.after_value_step(ip, step)
    }

    /// `AppendLocal`: `$list[] = $src` on a local array.
    #[inline(never)]
    pub fn append_local(&mut self, ip: u32, local: Reg, src: Reg) -> Result<(), CompiledExit> {
        let Some(value) = self
            .machine
            .registers
            .read_value_deref(self.base + src.index())
        else {
            return self.general(ip);
        };
        let slot = self.base + local.index();
        let root_val = self.machine.registers.val_at(slot);
        if !root_val.is_arr_handle() && !root_val.is_empty_arr() {
            return self.general(ip);
        }
        let mut v = root_val;
        let Some(array) = self.machine.registers.heap.make_array_mut(&mut v) else {
            return self.general(ip);
        };
        let res = array.push(value);
        if v != root_val {
            self.machine.registers.slots[slot] = v;
            if v.is_rc() && !root_val.is_rc() {
                self.machine.registers.set_rc_bit(slot, true);
            }
        }
        match res {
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
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        let step = array_key_exists::<G>(slots, rc_bits, self.base, heap, dst, key, array);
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
        let val = self.val(src);
        let Some(out) =
            crate::builtin_calls::builtin_vm_val(op, val, &mut self.machine.registers.heap)
        else {
            return Err(CompiledExit::Interpret { ip });
        };
        self.put_vm(ip, dst, out)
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
        let (slots, rc_bits, heap) = self.machine.registers.tail_parts_mut(self.base);
        match array_index_step::<G, _>(dst, base, index, mode, slots, rc_bits, self.base, heap) {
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
