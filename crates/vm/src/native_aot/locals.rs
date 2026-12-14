//! Fused direct calls. The operand list lives in read-only data. Only the
//! PHP inputs and final result touch the frame on the successful path.

use super::{CompiledExit, NativeAotCtx};
use crate::function_facts::FunctionFacts;
use phera_bytecode::{ConstId, Reg, SymbolId};
use phera_value::Value;

/// An argument producer in bytecode order.
pub enum Operand {
    Copy(Reg),
    Constant(ConstId),
    Int(i32),
    Reference(Reg),
}

/// Only already established global bindings are sticky. An unset bit must
/// still run the original guard at the original point in program order.
pub struct BoundGroups(u16);

impl BoundGroups {
    #[inline(always)]
    pub fn contains(&self, ip: u32) -> bool {
        self.0 & FunctionFacts::builtin_bit(ip as usize + 1) != 0
    }
}

impl<const G: bool> NativeAotCtx<'_, '_, G> {
    pub fn bound_builtin_groups(&self) -> BoundGroups {
        BoundGroups(
            self.machine
                .code
                .facts(self.frame.function)
                .bound_groups
                .get(),
        )
    }

    #[inline(never)]
    pub fn local_call(
        &mut self,
        start: u32,
        symbol: SymbolId,
        args: Reg,
        dst: Reg,
        inputs: &[Operand],
    ) -> Result<Value, CompiledExit> {
        let ip = start + inputs.len() as u32;
        let window = self
            .machine
            .registers
            .window(self.base + args.index(), inputs.len());
        // A live previous argument may own the last destructor reference.
        // Fall back before copying anything so each release keeps its IP.
        if window.len() != inputs.len()
            || window.iter().any(Option::is_some)
            || self.slot(dst).is_none()
        {
            return Err(CompiledExit::Interpret { ip: start });
        }
        match self
            .machine
            .local_native(self.position(ip), symbol, inputs, dst)
        {
            Some(Ok(value)) => Ok(value),
            Some(Err(step)) => {
                self.finish_plain(ip, step)?;
                unreachable!("diagnostic replay always yields")
            }
            None => Err(CompiledExit::Interpret { ip: start }),
        }
    }

    /// The result is a Rust local until this first observable write.
    #[inline(never)]
    pub fn local_result(&mut self, ip: u32, dst: Reg, value: Value) -> Result<(), CompiledExit> {
        self.put(ip, dst, value)
    }

    /// Bypass the temporary for a forward jump to AssignTake. A previously
    /// occupied result, by-reference target or pending destructor requires
    /// both original program points, without invoking the native again.
    #[inline(never)]
    pub fn local_assign(
        &mut self,
        ip: u32,
        dst: Reg,
        value: Value,
        assign: u32,
        local: Reg,
    ) -> Result<(), CompiledExit> {
        if matches!(self.slot(dst), Some(None))
            && !matches!(self.slot(local), None | Some(Some(Value::Reference(_))))
            && !matches!(value, Value::Reference(_))
            && !(G && self.machine.ids.has_doomed())
        {
            self.put(assign, local, value)
        } else {
            self.put(ip, dst, value)?;
            self.assign_take(assign, local, dst)
        }
    }
}
