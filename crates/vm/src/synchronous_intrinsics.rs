//! The intrinsics that run no PHP code and wait for nothing. The batch
//! loop calls them where they stand; a call made in any other way reaches
//! the same bodies through `intrinsic_calls`.

use phera_bytecode::Reg;
use phera_extension_api::{NativeError, NativeResult};
use phera_value::Value;

use crate::Vm;
use crate::calls::call_view::CallView;
use crate::calls::callback_binding::ArgumentOrigin;
use crate::calls::execution_loop::BatchExit;
use crate::calls::prepared_call::PreparedCall;
use crate::intrinsics::Intrinsic;

impl Vm {
    /// Whether a call with these first two arguments runs no PHP code and
    /// waits for nothing.
    pub(crate) fn runs_at_once(
        &self,
        intrinsic: Intrinsic,
        first: Option<&Value>,
        second: Option<&Value>,
    ) -> bool {
        match intrinsic {
            Intrinsic::GetDefinedVars
            | Intrinsic::Compact
            | Intrinsic::Extract
            | Intrinsic::FuncNumArgs
            | Intrinsic::FuncGetArgs
            | Intrinsic::FuncGetArg
            | Intrinsic::ErrorReporting
            | Intrinsic::Runtime(_) => true,
            Intrinsic::Define => !first.is_some_and(Value::is_object),
            Intrinsic::Output(function) => self.output_runs_at_once(function, first, second),
            Intrinsic::Handler(function) => self.handler_runs_at_once(function, first, second),
            _ => false,
        }
    }

    /// The call of an intrinsic that [`Vm::runs_at_once`].
    pub(crate) fn synchronous_intrinsic(
        &mut self,
        intrinsic: Intrinsic,
        arguments: Vec<Value>,
        origin: ArgumentOrigin,
        dynamic: bool,
    ) -> NativeResult {
        use crate::calls::argument_errors::ArgumentFunction;
        match intrinsic {
            Intrinsic::GetDefinedVars => self.defined_variables(arguments, dynamic),
            Intrinsic::Compact => self.compact_variables(arguments, dynamic),
            Intrinsic::Extract => self.extract_variables(arguments, dynamic),
            Intrinsic::Define => self.define_constant(arguments, origin),
            Intrinsic::FuncNumArgs => {
                self.argument_intrinsic(ArgumentFunction::Count, arguments, dynamic)
            }
            Intrinsic::FuncGetArgs => {
                self.argument_intrinsic(ArgumentFunction::All, arguments, dynamic)
            }
            Intrinsic::FuncGetArg => {
                self.argument_intrinsic(ArgumentFunction::One, arguments, dynamic)
            }
            Intrinsic::ErrorReporting => self.error_reporting_intrinsic(arguments),
            Intrinsic::Runtime(function) => self.runtime_function(function, arguments, origin),
            Intrinsic::Output(function) => self.output_at_once(function, arguments),
            Intrinsic::Handler(function) => self.handler_at_once(function, arguments, origin),
            _ => Err(internal_error!("synchronous intrinsic")),
        }
    }

    /// Runs the innermost prepared call where it stands, when it is a plain
    /// call of an intrinsic that [`Vm::runs_at_once`]. Any other call keeps
    /// its window for the general one.
    #[inline(never)]
    pub(crate) fn intrinsic_call(
        &mut self,
        intrinsic: Intrinsic,
        call: PreparedCall,
        destination: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let count = call.sent as usize;
        let plain = call.is_plain()
            && self
                .call_stack
                .top_callee()
                .is_some_and(|callee| callee.argument_binding.has_native_frame())
            && self
                .call_stack
                .top_named()
                .is_none_or(crate::calls::prepared_call::NamedArguments::is_empty);
        let slots = CallView::top(&self.code, &self.call_stack)?.slots();
        let at_once = plain && {
            let argument = |index: usize| match self.registers.stored_at(slots.slot(index)) {
                Some(Some(value)) if index < count => Some(value),
                _ => None,
            };
            (0..count).all(|index| argument(index).is_some())
                && self.runs_at_once(intrinsic, argument(0), argument(1))
        };
        if !at_once {
            return Ok(Some(BatchExit::NativeCall(destination)));
        }
        let mut arguments = self.call_stack.native_arguments();
        for index in 0..count {
            arguments.extend(self.registers.take_defined(slots.slot(index)));
        }
        let (_, details) = self.call_stack.pop_call()?;
        self.registers.truncate(call.start());
        let callee = details
            .as_ref()
            .and_then(|details| details.callee.as_ref())
            .ok_or_else(|| internal_error!("intrinsic target"))?;
        let origin = callee.argument_binding.origin(self.argument_origin);
        let dynamic = callee.argument_binding.is_dynamic() || origin == ArgumentOrigin::Callback;
        let value =
            self.traced_synchronous_intrinsic(intrinsic, &callee.name, arguments, origin, dynamic)?;
        self.store_result(destination, value);
        Ok(None)
    }
}
