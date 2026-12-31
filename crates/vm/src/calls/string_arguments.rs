//! The weak call `accept_string($object)` casts the object after argument
//! evaluation and before the callee starts, using the ordinary call window.
//! `accept_callable(['Lazy', 'go'])` loads the class at the same point.

use phera_extension_api::{NativeError, Param, ParamType};
use phera_value::Value;

use crate::Vm;
use crate::calls::call_view::{ArgumentSlots, CallView};
use crate::calls::callback_binding::ArgumentOrigin;
use crate::calls::prepared_call::{CallFlags, PreparedCall, PreparedCallee};
use crate::code_table::FunctionIndex;
use crate::diagnostics::SourceLocation;
use crate::error_traces::{EnteredFunction, NativeCaller};
use crate::exception_traces::materialize_trace_arguments;
use crate::sensitive_parameters::is_sensitive_at;

impl Vm {
    /// Whether the check of an argument has to run PHP code before the call
    /// can start (see [`crate::types::check_may_run_code`]).
    #[cold]
    pub(super) fn arguments_need_code(&self, origin: ArgumentOrigin) -> bool {
        let Ok(view) = CallView::top(&self.code, &self.call_stack) else {
            return false;
        };
        let checking = self.call_is_strict(origin, view.call.flags).into();
        let parameters = view.parameters();
        let slots = view.slots();
        (0..view.call.sent as usize).any(|index| {
            let operand = self.registers.one(slots.slot(index));
            parameters
                .receiving(index)
                .and_then(|parameter| parameters.ty(parameter))
                .zip(operand.as_slice()[0].as_ref())
                .is_some_and(|(ty, value)| {
                    self.needs_string_coercion(value, ty, checking)
                        || self.needs_callable_class(value, ty)
                })
        })
    }

    pub(crate) fn prepare_call_arguments(
        &mut self,
        origin: ArgumentOrigin,
    ) -> phera_extension_api::LocalFuture<'_, Result<(), NativeError>> {
        Box::pin(self.run_argument_code(origin))
    }

    /// Converts the objects sent for a `string` and loads the classes of the
    /// callables, in the order of the parameters. An argument that does not
    /// pass its check ends this: PHP looks at no later one.
    async fn run_argument_code(&mut self, origin: ArgumentOrigin) -> Result<(), NativeError> {
        let view = CallView::top(&self.code, &self.call_stack)?;
        let call = view.call;
        let PreparedCallee::Php(function) = call.callee else {
            return Ok(());
        };
        let slots = view.slots();
        let count = call.sent as usize;
        let origin = if call.flags.contains(CallFlags::INVOKE) {
            ArgumentOrigin::Callback
        } else {
            origin
        };
        let checking = self.call_is_strict(origin, call.flags).into();
        let flags = &mut self.call_stack.top_call_mut()?.flags;
        flags.remove(CallFlags::CODE_ARGUMENT);
        // PHP reports this before it checks any argument.
        if self.parameter_left_open(function, &call, slots).is_some() {
            return Ok(());
        }
        if self.announce_call(function) {
            let flags = &mut self.call_stack.top_call_mut()?.flags;
            flags.insert(CallFlags::ANNOUNCED);
            if !self.error_handlers.pending.is_empty() {
                Box::pin(self.drain_error_handlers()).await?;
            }
        }
        let flags = &mut self.call_stack.top_call_mut()?.flags;
        flags.insert(CallFlags::CHECKED_ONCE);
        for index in 0..count {
            let parameters = CallView::top(&self.code, &self.call_stack)?.parameters();
            let Some(parameter) = parameters.receiving(index) else {
                break;
            };
            let slot = slots.slot(index);
            let Some(value) = self.registers.one(slot).as_slice()[0].clone() else {
                if !self.code.function(function).parameters[parameter].has_default {
                    return Ok(());
                }
                continue;
            };
            let ty = parameters.ty(parameter);
            let text = ty.is_some_and(|ty| self.needs_string_coercion(&value, ty, checking));
            let class = ty.is_some_and(|ty| self.needs_callable_class(&value, ty));
            let mut value = value;
            if text || class {
                let entered = self.entered_function(function, &call, slots, parameter);
                self.push_native_callback(NativeCaller::Entering(Box::new(entered)));
                let result = match text {
                    true => self.coerce_stringable(value.clone()).await,
                    false => Box::pin(self.autoload_callable(&value))
                        .await
                        .map(|()| value),
                };
                self.native_callback_sites.pop();
                value = result?;
            }
            if !text {
                match self.with_argument_origin(origin, |vm| {
                    vm.check_window_argument((function, &call), parameter, index, value)
                }) {
                    Ok(checked) => value = checked,
                    // Normal entry supplies the frame and trace for a parameter error.
                    Err(_) => return Ok(()),
                }
            }
            self.registers.put(slot, value);
        }
        Ok(())
    }

    /// The frame a call will get, for the trace of a method that converts one
    /// of its arguments.
    fn entered_function(
        &mut self,
        entry: FunctionIndex,
        call: &PreparedCall,
        slots: ArgumentSlots,
        parameter: usize,
    ) -> EnteredFunction {
        let context = self.prepared_context(entry, call).method();
        let arguments = if self.error_handlers.trace_ignore_args {
            Value::empty_array()
        } else {
            let snapshot = (0..call.sent as usize)
                .map(|index| {
                    let value = self.registers.one(slots.slot(index)).as_slice()[0]
                        .as_ref()
                        .map_or(Value::Null, |value| value.deref().clone());
                    (None, value, is_sensitive_at(&self.code, entry, index))
                })
                .collect();
            materialize_trace_arguments(&mut self.classes, snapshot)
        };
        let function = self.code.function(entry);
        EnteredFunction {
            name: self.code.function_name(entry).to_owned(),
            scope: context.as_ref().map(|context| context.scope.name.clone()),
            object: context.and_then(|context| context.receiver),
            arguments,
            location: SourceLocation {
                file: self.code.unit(entry).file.clone(),
                line: function.parameters[parameter].line as usize,
            },
        }
    }

    pub(crate) fn call_is_strict(&self, origin: ArgumentOrigin, flags: CallFlags) -> bool {
        origin == ArgumentOrigin::Php
            && !flags.contains(CallFlags::INVOKE)
            && self
                .current()
                .is_some_and(|frame| frame.function().strict_types)
    }

    /// Check the value kind before even examining the declared native parameter.
    #[inline]
    pub(crate) fn native_strings_needed(
        &self,
        parameters: &[Param],
        arguments: &[Value],
        origin: ArgumentOrigin,
    ) -> bool {
        arguments.iter().enumerate().any(|(index, value)| {
            value.is_object()
                && native_string_param(parameters, index, value)
                && Self::has_string_conversion(value)
        }) && !self.call_is_strict(origin, CallFlags::default())
    }

    #[cold]
    pub(crate) async fn coerce_native_strings(
        &mut self,
        name: &str,
        parameters: &[Param],
        arguments: &mut [Value],
        origin: ArgumentOrigin,
    ) -> Result<(), NativeError> {
        let required = parameters
            .iter()
            .filter(|parameter| !parameter.optional)
            .count();
        if arguments.len() < required
            || (arguments.len() > parameters.len()
                && !parameters.last().is_some_and(|p| p.variadic))
        {
            return Ok(());
        }
        for (index, argument) in arguments.iter_mut().enumerate() {
            if native_string_param(parameters, index, argument)
                && Self::has_string_conversion(argument)
            {
                *argument = self.coerce_stringable(argument.clone()).await?;
            } else {
                let Some(param) = parameters.get(index).or(parameters.last()) else {
                    break;
                };
                self.with_argument_origin(origin, |vm| {
                    phera_extension_api::prepare_single_argument(name, index, param, argument, vm)
                })?;
            }
        }
        Ok(())
    }
}

fn native_string_param(parameters: &[Param], index: usize, value: &Value) -> bool {
    parameters
        .get(index)
        .or(parameters.last())
        .is_some_and(|parameter| {
            if let ParamType::ClassUnion(_) = parameter.ty {
                return parameter.ty.union_accepts_string()
                    && matches!(&*value.deref(), Value::Object(object)
                        if !parameter.ty.union_accepts_class(object.class.as_ref()));
            }
            matches!(
                parameter.ty,
                ParamType::String
                    | ParamType::ArrayOrString
                    | ParamType::IntOrString
                    | ParamType::StringOrNumber
                    | ParamType::CertificateOrString
            )
        })
}
