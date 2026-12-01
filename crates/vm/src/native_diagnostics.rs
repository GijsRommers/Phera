//! Native warnings get the frame of the call that raised them, built only
//! when one is raised.
//!
//! ```php
//! set_error_handler(function () { var_dump(debug_backtrace()[1]['args']); });
//! strlen(null);   // the handler sees strlen(NULL): the value before conversion
//! strlen('abc');  // no warning, so no frame is built at all
//! ```
//!
//! With a PHP error handler installed, a warning is queued and the handler
//! runs later, when the native call's arguments may be gone. So the frame is
//! built from the arguments as they are when the queue grows. A warning
//! raised while the parser converts argument `n` shows the arguments before
//! `n` converted, and `n` and those after it as they were passed.

use crate::Vm;
use crate::calls::callback_binding::ArgumentBinding;
use phera_extension_api::{NativeError, Param, ParamType, prepare_call, prepare_single_argument};
use phera_value::Value;

impl Vm {
    /// Without a user handler, use the ordinary one-pass native parser. With a
    /// handler, a warning gets the frame of the arguments as they were then.
    pub(crate) fn prepare_call_with_trace(
        &mut self,
        name: &str,
        parameters: &[Param],
        arguments: &mut [Value],
    ) -> Result<(), NativeError> {
        self.prepare_call_recording(name, parameters, arguments, ArgumentBinding::Caller)
    }

    pub(crate) fn prepare_call_recording(
        &mut self,
        name: &str,
        parameters: &[Param],
        arguments: &mut [Value],
        binding: ArgumentBinding,
    ) -> Result<(), NativeError> {
        let callbacks = parameters
            .iter()
            .any(|parameter| parameter.ty == ParamType::Callable);
        let traced = binding.has_native_frame()
            && self.error_handlers.error.is_some()
            && !self.error_handlers.active;
        if !callbacks && !traced {
            return prepare_call(name, parameters, arguments, self);
        }
        let required = parameters
            .iter()
            .filter(|parameter| !parameter.optional)
            .count();
        let variadic = parameters
            .last()
            .is_some_and(|parameter| parameter.variadic);
        if arguments.len() < required || (!variadic && arguments.len() > parameters.len()) {
            let start = self.error_handlers.pending.len();
            let prepared = prepare_call(name, parameters, arguments, self);
            if traced && self.error_handlers.pending.len() > start {
                let trace = self.native_parameter_trace(name, parameters, arguments);
                self.attach_native_trace(start, trace);
            }
            return prepared;
        }
        for index in 0..arguments.len() {
            // The arity check above leaves an argument past the list only
            // for a variadic last parameter.
            let Some(parameter) = parameters.get(index).or(parameters.last()) else {
                break;
            };
            let start = self.error_handlers.pending.len();
            // The value before conversion, for a warning's frame; kept only
            // when the parser may convert it.
            let original = (traced && may_convert(parameter, &arguments[index]))
                .then(|| arguments[index].deref().clone());
            let mut prepared =
                prepare_single_argument(name, index, parameter, &mut arguments[index], self);
            if prepared.is_ok()
                && let Some(parameter) = parameters
                    .get(index)
                    .filter(|parameter| parameter.ty == ParamType::Callable)
            {
                let value = &arguments[index];
                if !(parameter.nullable && value.is_null()) {
                    prepared = self.resolve_callable(value).map(|_| ()).map_err(|error| {
                        self.invalid_callback(
                            name,
                            index + 1,
                            parameter.name,
                            value,
                            error,
                            parameter.nullable,
                        )
                    });
                }
            }
            if traced && self.error_handlers.pending.len() > start {
                let replaced = original.as_ref().map(|original| (index, original));
                let trace = self.native_trace_replacing(name, parameters, arguments, replaced);
                self.attach_native_trace(start, trace);
            }
            prepared?;
        }
        Ok(())
    }
}

/// Whether the parser may convert `value` for `parameter`, and so raise a
/// warning about it. A value of a type the parameter takes as it is stays
/// untouched.
fn may_convert(parameter: &Param, value: &Value) -> bool {
    if matches!(
        parameter.ty,
        ParamType::Untyped
            | ParamType::Mixed
            | ParamType::Callable
            | ParamType::ReflectedObject
            | ParamType::Class(_)
    ) {
        return false;
    }
    let mut plain = *parameter;
    plain.by_ref = false;
    plain.variadic = false;
    !crate::calls::native_signature::exact_types(&plain)
        .intersects(crate::calls::native_signature::native_type(&value.deref()))
}
