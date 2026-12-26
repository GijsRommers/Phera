//! Intrinsics inspect the caller scope and request state directly.

use phera_extension_api::{NativeError, NativeResult, Param, ParamType};
use phera_value::{Flag, Value};

use crate::{Vm, calls::callback_binding::ArgumentOrigin, intrinsics::Intrinsic};

impl Vm {
    /// Callback entry preserves weak scalar binding without changing the PHP body mode.
    pub(crate) fn intrinsic_origin(
        &mut self,
        intrinsic: Intrinsic,
        arguments: Vec<Value>,
        origin: ArgumentOrigin,
        dynamic: bool,
    ) -> phera_extension_api::LocalFuture<'_, NativeResult> {
        if matches!(intrinsic, Intrinsic::ArrayMap) {
            Box::pin(self.map_arrays(arguments))
        } else {
            Box::pin(self.request_intrinsic(intrinsic, arguments, origin, dynamic))
        }
    }

    /// Other request services may suspend while loading classes or entering a callback.
    async fn request_intrinsic(
        &mut self,
        intrinsic: Intrinsic,
        arguments: Vec<Value>,
        origin: ArgumentOrigin,
        dynamic: bool,
    ) -> NativeResult {
        if self.runs_at_once(intrinsic, arguments.first(), arguments.get(1)) {
            return self.synchronous_intrinsic(intrinsic, arguments, origin, dynamic);
        }
        let argument = arguments.first().cloned().unwrap_or_default();
        let diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        match intrinsic {
            Intrinsic::ParentProperty(operation) => {
                diagnostics
                    .vm
                    .parent_property_fallback(operation, arguments)
                    .await
            }
            Intrinsic::Clone => diagnostics.vm.clone_intrinsic(arguments).await,
            Intrinsic::ArrayMap => Err(internal_error!("array map intrinsic routing")),
            Intrinsic::Snapshot => {
                drop(diagnostics);
                self.snapshot_intrinsic(None, arguments).await
            }
            Intrinsic::Handler(function) => {
                diagnostics
                    .vm
                    .handler_intrinsic(function, arguments, origin)
                    .await
            }
            Intrinsic::Output(function) => {
                drop(diagnostics);
                Box::pin(self.output_function(function, arguments)).await
            }
            Intrinsic::Gc(function) => {
                drop(diagnostics);
                Box::pin(self.gc_intrinsic(function, arguments, origin)).await
            }
            Intrinsic::Class(function) => {
                drop(diagnostics);
                Box::pin(self.class_intrinsic(function, arguments, origin)).await
            }
            Intrinsic::SplAutoload(function) => {
                drop(diagnostics);
                self.spl_autoload_intrinsic(function, arguments, origin)
                    .await
            }
            Intrinsic::IsCallable => {
                drop(diagnostics);
                Box::pin(self.callable_introspection(arguments, origin)).await
            }
            Intrinsic::CallUserFunc => {
                if arguments.is_empty() {
                    return Err(NativeError::argument_count_error(
                        "call_user_func() expects at least 1 argument, 0 given",
                    ));
                }
                diagnostics
                    .vm
                    .load_user_callable(&argument, "call_user_func")
                    .await?;
                let callee = diagnostics
                    .vm
                    .resolve_callable(&argument)
                    .map_err(|error| {
                        diagnostics.vm.invalid_callback(
                            "call_user_func",
                            1,
                            "callback",
                            &argument,
                            error,
                            false,
                        )
                    })?;
                return diagnostics
                    .vm
                    .invoke_callable_origin(
                        callee,
                        arguments.into_iter().skip(1),
                        ArgumentOrigin::Callback,
                    )
                    .await;
            }
            Intrinsic::CallUserFuncArray => {
                diagnostics
                    .vm
                    .call_user_func_array(argument, arguments)
                    .await
            }
            Intrinsic::Define => {
                drop(diagnostics);
                Box::pin(self.define_named_by_object(arguments, origin)).await
            }
            Intrinsic::Defined | Intrinsic::Constant | Intrinsic::FunctionExists => {
                drop(diagnostics);
                Box::pin(self.name_intrinsic(intrinsic, arguments, origin)).await
            }
            Intrinsic::Runtime(_)
            | Intrinsic::GetDefinedVars
            | Intrinsic::Compact
            | Intrinsic::Extract
            | Intrinsic::FuncNumArgs
            | Intrinsic::FuncGetArgs
            | Intrinsic::FuncGetArg
            | Intrinsic::ErrorReporting => Err(internal_error!("synchronous intrinsic")),
        }
    }
}

impl Vm {
    /// Callback arguments are copied from the PHP array before entering the callable.
    async fn call_user_func_array(
        &mut self,
        argument: Value,
        arguments: Vec<Value>,
    ) -> NativeResult {
        if arguments.len() != 2 {
            return Err(NativeError::argument_count_error(format!(
                "call_user_func_array() expects exactly 2 arguments, {} given",
                arguments.len(),
            )));
        }
        let array = arguments.get(1).cloned().unwrap_or_default();
        let Value::Array(array) = array else {
            return Err(Self::callback_array_type_error(array));
        };
        self.load_user_callable(&argument, "call_user_func_array")
            .await?;
        let callee = self.resolve_callable(&argument).map_err(|error| {
            self.invalid_callback(
                "call_user_func_array",
                1,
                "callback",
                &argument,
                error,
                false,
            )
        })?;
        self.invoke_array_callback_origin(callee, &array, ArgumentOrigin::Callback)
            .await
    }
}

const DEFINE: &[Param] = &[
    Param::new("constant_name", ParamType::String),
    Param::new("value", ParamType::Mixed),
    Param::new("case_insensitive", ParamType::Bool).optional(),
];

impl Vm {
    /// Duplicate define calls warn and leave the existing request constant unchanged.
    pub(crate) fn define_constant(
        &mut self,
        mut arguments: Vec<Value>,
        origin: ArgumentOrigin,
    ) -> NativeResult {
        if let Err(error) = self.with_argument_origin(origin, |vm| {
            vm.prepare_call_with_trace("define", DEFINE, &mut arguments)
        }) {
            self.failed_native = Some(crate::error_traces::NativeTrace::new("define", &arguments));
            return Err(error);
        }
        let Some(name) = arguments.first().and_then(Value::str_ref) else {
            return Err(internal_error!("constant name"));
        };
        let name = name.to_string_lossy();
        if name.contains("::") {
            self.failed_native = Some(crate::error_traces::NativeTrace::new("define", &arguments));
            return Err(NativeError::value_error(
                "define(): Argument #1 ($constant_name) cannot be a class constant",
            ));
        }
        if matches!(arguments.get(2), Some(Value::Boolean(Flag::True))) {
            self.warn(
                "define(): Argument #3 ($case_insensitive) is ignored since declaration of \
                 case-insensitive constants is no longer supported"
                    .to_owned(),
            );
        }
        if self.constants.contains_key(&name) {
            self.warn_duplicate_constant(&name);
            return Ok(Value::Bool(false));
        }
        let origin = self
            .current()
            .map(|frame| crate::constant_table::ConstantOrigin::Define(frame.frame.function));
        self.constants.insert(
            name,
            arguments.get(1).cloned().unwrap_or_default(),
            origin,
            None,
        );
        Ok(Value::Bool(true))
    }

    /// `define($object, ...)`: its `__toString()` gives the name.
    async fn define_named_by_object(
        &mut self,
        mut arguments: Vec<Value>,
        origin: ArgumentOrigin,
    ) -> NativeResult {
        if self.native_strings_needed(DEFINE, &arguments, origin) {
            self.coerce_native_strings("define", DEFINE, &mut arguments, origin)
                .await?;
        }
        self.traced_synchronous_intrinsic(Intrinsic::Define, "define", arguments, origin, false)
    }
}
