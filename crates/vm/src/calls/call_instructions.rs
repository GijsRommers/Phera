//! `MakeCallable`, `ReceiveDefault`, `DeclareFunction` and the start of a
//! method site's written-out call.

use phera_bytecode::{FunctionId, Reg, Target};
use phera_extension_api::NativeError;
use phera_value::Value;

use crate::Vm;
use crate::function_table::FunctionTable;

impl Vm {
    /// `CallMethod` that the loop handed over: run the `InitMethodCall` that
    /// follows it and go on after that, with the sends.
    pub(crate) fn start_written_out_call<const TRACK_GENERATORS: bool>(
        &mut self,
    ) -> Result<(), NativeError> {
        let frame = *self
            .call_stack
            .current()
            .ok_or_else(|| internal_error!("no frame"))?;
        let ip = frame.ip();
        let instruction = self.code.instructions(frame.function).get(ip);
        // A site on `$this`: its `FetchThis` and `InitMethodCall` run next.
        if let Some(phera_bytecode::Instruction::FetchThis { .. }) = instruction {
            return Ok(());
        }
        let Some(&phera_bytecode::Instruction::InitMethodCall { receiver, method }) = instruction
        else {
            return Err(internal_error!("a method site without its InitMethodCall"));
        };
        self.jump(Target(ip as u32 + 1))?;
        if !(TRACK_GENERATORS && self.prepare_ready_native_method(receiver, method)) {
            self.init_method_call::<TRACK_GENERATORS>(receiver, method)?;
        }
        Ok(())
    }

    /// Implements PHP MakeCallable semantics outside the dispatch loop.
    pub(crate) fn make_callable(&mut self, destination: Reg) -> Result<(), NativeError> {
        let callee = self.take_prepared_callee()?;
        let object = self.closure_from_callee(callee)?;
        self.set(destination, Value::Object(object));
        Ok(())
    }

    /// Implements PHP ReceiveDefault semantics outside the dispatch loop.
    pub(crate) fn receive_default(
        &mut self,
        param: Reg,
        passed: Target,
    ) -> Result<(), NativeError> {
        if self
            .current()
            .and_then(|frame| frame.slots(&self.registers).get(param.index()))
            .is_some_and(|x| x.is_some())
        {
            self.jump(passed)?;
        }
        Ok(())
    }

    /// `function f() {}` reached inside a condition: declare it now.
    pub(crate) fn declare_function(&mut self, function: FunctionId) -> Result<(), NativeError> {
        let frame = self
            .current()
            .ok_or_else(|| internal_error!("declaration"))?;
        let main = self.code.facts(frame.frame.function).unit_first;
        let index = self.code.declared(main, function.index());
        let written = &self.code.function(index).name;
        let name = written.to_ascii_lowercase();
        let previous = if let Some(previous) = self.code.names.get(name.as_bytes()) {
            let previous_line = self.code.function(previous).definition_line;
            let previous_file = &self.code.unit(previous).file;
            Some(format!(
                " (previously declared in {previous_file}:{previous_line})"
            ))
        } else if FunctionTable::is_builtin(&self.registry, &name) {
            Some(String::new())
        } else {
            None
        };
        if let Some(previous) = previous {
            let message = format!("Cannot redeclare function {written}(){previous}");
            let location = self.location();
            return Err(self.fatal_error(1, message, location));
        }
        self.code.names.insert(&name, index);
        self.functions_declared();
        Ok(())
    }
}
