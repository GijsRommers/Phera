//! PHP locals instruction handlers, separate from dispatch.

use phera_bytecode::{
    FetchMode, Instruction, PathBase, PathId, Reg, RegisterSet, Step, Target, TypeId,
};
use phera_extension_api::NativeError;
use phera_value::Value;

use crate::Vm;
use crate::access_mode::Missing;
use crate::calls::execution_loop::BatchExit;

/// A read of offsets from a variable, and the copies of keys before it.
struct OffsetFetch {
    /// Position of the first copy.
    first: usize,
    /// Position of the read.
    fetch: usize,
    base: Reg,
    path: PathId,
    dst: Reg,
}

impl Vm {
    /// Implements PHP Move semantics outside the dispatch loop. `false` if
    /// `read_offsets_of_undefined` has to do it.
    pub(crate) fn move_local(&mut self, destination: Reg, source: Reg) -> bool {
        if self.read_defined_local(source).is_none()
            && self.fetch_from_undefined(destination).is_some()
        {
            return false;
        }
        let value = self.read_local(source);
        self.set(destination, value);
        true
    }

    /// The compiler copies the variables among the keys of a read right before
    /// the read. Finds that read from the first copy, which is to `key`, when
    /// the variable it starts from does not exist either.
    #[cold]
    fn fetch_from_undefined(&self, key: Reg) -> Option<OffsetFetch> {
        let frame = self.current()?;
        let function = frame.function();
        let first = frame.ip().checked_sub(1)?;
        let copies = function
            .instructions
            .get(first..)?
            .iter()
            .take_while(|instruction| matches!(instruction, Instruction::Move { .. }))
            .count();
        let fetch = first + copies;
        let (Instruction::Fetch {
            dst,
            path,
            mode: FetchMode::Read,
        }
        | Instruction::FetchIndex {
            dst,
            path,
            mode: FetchMode::Read,
            ..
        }) = *function.instructions.get(fetch)?
        else {
            return None;
        };
        let place = function.paths.get(path.index())?;
        let PathBase::Register(base) = place.base else {
            return None;
        };
        let only_offsets = place
            .steps
            .iter()
            .all(|step| matches!(step, Step::Index(_)));
        // The copy can also be an argument: `f($u, $v[$k])`.
        let is_key = place
            .steps
            .iter()
            .any(|step| matches!(step, Step::Index(index) if *index == key));
        // `$p[$x ?? $q]` reads `$q` before the brackets do anything: there a
        // jump lands behind the copy.
        let is_arm = || {
            function.instructions.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::Jump { target }
                        | Instruction::JumpIf { target, .. }
                        | Instruction::JumpIfNot { target, .. }
                        | Instruction::JumpIfNull { target, .. }
                        | Instruction::JumpIfNotNull { target, .. }
                    if (first + 1..=fetch).contains(&(target.0 as usize))
                )
            })
        };
        (base.index() < function.locals.len()
            && only_offsets
            && is_key
            && self.read_defined_local(base).is_none()
            && !is_arm())
        .then_some(OffsetFetch {
            first,
            fetch,
            base,
            path,
            dst,
        })
    }

    /// `$p[$q][$r]` without a `$p`: PHP names the variable before the key, and
    /// each key right before its offset of null. An error handler that throws
    /// leaves the destination as it was.
    pub(crate) async fn read_offsets_of_undefined(&mut self, key: Reg) -> Result<(), NativeError> {
        let Some(read) = self.fetch_from_undefined(key) else {
            return Ok(());
        };
        self.read_local(read.base);
        self.settle_diagnostics().await?;
        for step in 0.. {
            let Some(function) = self.current().map(|frame| frame.function()) else {
                break;
            };
            let Some(&Step::Index(key)) = function
                .paths
                .get(read.path.index())
                .and_then(|place| place.steps.get(step))
            else {
                break;
            };
            let copied = function.instructions[read.first..read.fetch]
                .iter()
                .find_map(|instruction| match *instruction {
                    Instruction::Move { dst, src } if dst == key => Some(src),
                    _ => None,
                });
            if let Some(variable) = copied {
                self.read_local(variable);
                self.settle_diagnostics().await?;
            }
            self.read_nonarray_offset(Value::Null, Missing::Warn)?;
            self.settle_diagnostics().await?;
        }
        self.set(read.dst, Value::Null);
        self.jump(Target(read.fetch as u32 + 1))
    }

    /// Moves the value out of a register; null for an empty one.
    pub(crate) fn take_local(&mut self, register: Reg) -> Value {
        self.current_slot_mut(register)
            .and_then(Option::take)
            .unwrap_or_default()
    }

    /// Implements PHP Clear semantics outside the dispatch loop.
    pub(crate) fn clear_local(&mut self, register: Reg) -> Result<(), NativeError> {
        if let Some(slot) = self.current_slot_mut(register) {
            let previous = slot.take();
            if let Some(phera_value::Value::Reference(reference)) = previous {
                self.release_property_reference(reference);
            }
        }
        Ok(())
    }

    /// Runs a `ClearSet` outside the dispatch loop, as its `Clear`s one after
    /// another. A release that leaves a destructor due stops it there, with
    /// the frame back on this instruction: the destructor runs first, as it
    /// would between two `Clear`s, and the instruction then starts again,
    /// finding the registers it has cleared already empty.
    pub(crate) fn clear_set(&mut self, registers: RegisterSet) -> Result<(), NativeError> {
        let last = registers.last();
        for register in registers.iter() {
            let held = self
                .current_slot_mut(register)
                .is_some_and(|slot| slot.is_some());
            self.clear_local(register)?;
            if held && register != last && self.destructors_due() {
                if let Some(frame) = self.call_stack.current_mut() {
                    frame.set_ip(frame.ip() - 1);
                }
                return Ok(());
            }
        }
        Ok(())
    }

    /// Implements PHP Assign semantics outside the dispatch loop.
    pub(crate) fn execute_assign(
        &mut self,
        local: Reg,
        source: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let value = self.get(source);
        if matches!(value, Value::Object(_)) && self.local_reference_needs_string(local, &value) {
            return Ok(Some(BatchExit::Instruction(Instruction::Assign {
                local,
                src: source,
            })));
        }
        if let Some(converted) = self.assign_and_convert(local, value)? {
            self.set_cast_assignment_result(source, converted);
        }
        Ok(None)
    }

    /// The compiler uses the evaluated operand as the expression's result.
    /// A dead operand can be folded into a named local, which remains unchanged.
    pub(crate) fn set_cast_assignment_result(&mut self, source: Reg, value: phera_value::Value) {
        if self
            .current()
            .is_some_and(|frame| source.index() >= frame.function().locals.len())
        {
            self.set(source, value);
        }
    }

    /// Implements PHP CheckType semantics outside the dispatch loop.
    pub(crate) fn check_local_type(
        &mut self,
        local: Reg,
        declaration_type: TypeId,
    ) -> Result<(), NativeError> {
        let value = self.check_default(local, declaration_type)?;
        self.assign_local(local, value)?;
        Ok(())
    }
}
