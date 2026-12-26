//! A direct `call_user_func($callback, work())` resolves the callback before
//! evaluating `work()`. The callback enters from the original PHP caller.

use phera_bytecode::{CallbackArguments, Reg};
use phera_extension_api::NativeError;
use phera_value::{ArrayKey, PhpArray, Value};

use super::native_frames::NativeFrame;
use crate::Vm;
use crate::error_traces::{NativeCaller, NativeTrace};
use crate::intrinsics::Intrinsic;

impl Vm {
    pub(crate) async fn autoload_user_callback(
        &mut self,
        callback: Reg,
        arguments: CallbackArguments,
    ) -> Result<(), NativeError> {
        let callback = self.read_local(callback);
        self.load_user_callable(&callback, arguments.function())
            .await?;
        self.prepare_user_callback(callback, arguments)
    }

    pub(crate) fn prepare_user_callback(
        &mut self,
        callback: Value,
        arguments: CallbackArguments,
    ) -> Result<(), NativeError> {
        let callee = self.resolve_callable(&callback).map_err(|error| {
            self.invalid_callback(arguments.function(), 1, "callback", &callback, error, false)
        })?;
        self.prepare_call(callee)
    }

    pub(crate) fn send_user_callback(
        &mut self,
        source: Reg,
        arguments: CallbackArguments,
    ) -> Result<(), NativeError> {
        let value = self.read_local(source);
        match arguments {
            CallbackArguments::Positional => {
                let index = self.call_stack.top_call()?.sent as usize;
                self.store_sent_value(index, value)?;
                self.warn_callback_reference_at(index);
            }
            CallbackArguments::Array => {
                let Value::Array(array) = value else {
                    return Err(Self::callback_array_type_error(value));
                };
                self.route_callback_array(&array)?;
                self.warn_callback_references();
            }
        }
        Ok(())
    }

    pub(crate) fn callback_array_type_error(value: Value) -> NativeError {
        NativeError::type_error(format!(
            "call_user_func_array(): Argument #2 ($args) must be of type array, {} given",
            value.value_name(),
        ))
    }

    /// `call_user_func()` and `call_user_func_array()` called as built-ins:
    /// they stand in the traces of the callback, as `array_map()` does.
    pub(super) async fn forward_call(
        &mut self,
        intrinsic: Intrinsic,
        arguments: Vec<Value>,
        named: &[(usize, phera_value::PhpString)],
        origin: super::callback_binding::ArgumentOrigin,
    ) -> phera_extension_api::NativeResult {
        let name = match intrinsic {
            Intrinsic::CallUserFunc => "call_user_func",
            _ => "call_user_func_array",
        };
        let mut retained = self.call_stack.native_arguments();
        retained.extend_from_slice(&arguments);
        let site = if named.is_empty() {
            NativeCaller::Function {
                name,
                arguments: retained,
            }
        } else {
            let trace = named_arguments_trace(name, &retained, named);
            self.call_stack.recycle_native_arguments(retained);
            NativeCaller::Saved(trace)
        };
        self.push_native_callback(site);
        let result = if matches!(intrinsic, Intrinsic::CallUserFunc) && !named.is_empty() {
            self.invoke_named_user_callback(arguments, named).await
        } else {
            self.intrinsic_origin(intrinsic, arguments, origin, false)
                .await
        };
        // What the callback raised is handled while the site is there.
        let result = match result {
            Ok(value) if !self.error_handlers.pending.is_empty() => {
                self.drain_error_handlers().await.map(|()| value)
            }
            result => result,
        };
        match self.native_callback_sites.pop().map(|site| site.native) {
            Some(NativeCaller::Function { arguments, .. }) => {
                if let Err(error) = &result {
                    self.record_native_failure(error, NativeFrame::Function(name), &arguments);
                }
                self.call_stack.recycle_native_arguments(arguments);
            }
            Some(NativeCaller::Saved(trace)) => {
                if let Err(error) = &result
                    && self.needs_native_failure_frame(error)
                {
                    self.failed_native = Some(trace);
                }
            }
            _ => {}
        }
        result
    }

    /// A regular call_user_func can receive names for the callback's parameters.
    pub(crate) async fn invoke_named_user_callback(
        &mut self,
        arguments: Vec<Value>,
        named: &[(usize, phera_value::PhpString)],
    ) -> phera_extension_api::NativeResult {
        use super::callback_binding::ArgumentOrigin;

        let mut arguments = arguments.into_iter();
        let callback = arguments
            .next()
            .ok_or_else(|| internal_error!("callback argument"))?;
        self.load_user_callable(&callback, "call_user_func").await?;
        let callee = self.resolve_callable(&callback).map_err(|error| {
            self.invalid_callback("call_user_func", 1, "callback", &callback, error, false)
        })?;
        let mut forwarded = PhpArray::new();
        let mut names = named.iter().peekable();
        for (offset, value) in arguments.enumerate() {
            if let Some((position, name)) = names.peek()
                && *position == offset + 1
            {
                forwarded.insert(ArrayKey::String(name.clone()), value);
                names.next();
            } else {
                forwarded.push(value)?;
            }
        }
        self.invoke_array_callback_origin(callee, &forwarded, ArgumentOrigin::Callback)
            .await
    }
}

/// `call_user_func($callback, 1, last: 2)` shows the arguments the callback
/// takes by name under their names.
fn named_arguments_trace(
    name: &str,
    arguments: &[Value],
    named: &[(usize, phera_value::PhpString)],
) -> NativeTrace {
    let mut trace = NativeTrace::new(name, arguments);
    let mut keyed = PhpArray::new();
    if let Value::Array(values) = &trace.arguments {
        for (index, value) in values.values().enumerate() {
            match named.iter().find(|(position, _)| *position == index) {
                Some((_, name)) => {
                    keyed.insert(ArrayKey::String(name.clone()), value.clone());
                }
                None => {
                    let _ = keyed.push(value.clone());
                }
            }
        }
    }
    trace.arguments = Value::from(keyed);
    trace
}
