//! Native methods receive the bound receiver, as in `$pdo->query($sql)`.

use super::callback_binding::ArgumentOrigin;
use super::native_frames::NativeFrame;
use crate::{Vm, classes::MethodBody};
use phera_extension_api::{NativeError, NativeResult};
use phera_value::Shared;
use phera_value::Value;

impl Vm {
    /// Native methods preserve constructor results and Closure wrapper argument naming.
    pub(crate) async fn native_method_window(
        &mut self,
        method: &crate::classes::Method,
        context: &crate::classes::MethodContext,
        mut arguments: Vec<Value>,
        named: &[(usize, phera_value::PhpString)],
        origin: ArgumentOrigin,
    ) -> Result<Value, NativeError> {
        let result = match &method.body {
            MethodBody::Enum(operation) => {
                let name = format!("{}::{}", method.declaring, method.name);
                let result = loop {
                    let result = self.with_argument_origin(origin, |vm| {
                        vm.call_enum_method(*operation, &name, &context.scope, &mut arguments)
                    });
                    let Err(error) = result else {
                        break result;
                    };
                    let miss = match crate::autoload::ClassMiss::take(error) {
                        Ok(miss) => miss,
                        Err(error) => break Err(error),
                    };
                    match Box::pin(self.lookup_class_from(&miss.name(), Some((&name, &arguments))))
                        .await
                    {
                        Ok(Some(_)) => {}
                        Ok(None) => break Err(miss.error()),
                        Err(error) => break Err(error),
                    }
                };
                if let Err(error) = &result {
                    self.record_native_failure(error, NativeFrame::Method(method), &arguments);
                }
                self.call_stack.recycle_native_arguments(arguments);
                result
            }
            MethodBody::Closure(operation) => {
                let retained = self.retain_native_arguments(&arguments);
                let result = self
                    .closure_window(
                        *operation,
                        context.receiver.clone(),
                        arguments,
                        named,
                        origin,
                    )
                    .await;
                self.finish_native_future(result, NativeFrame::Method(method), retained)
            }
            MethodBody::Native(entry) => {
                if !self.autoload.callbacks.is_empty()
                    && let Err(error) =
                        Box::pin(self.autoload_native_parameters(entry.params, &arguments)).await
                {
                    self.record_native_failure(&error, NativeFrame::Method(method), &arguments);
                    self.call_stack.recycle_native_arguments(arguments);
                    return Err(error);
                }
                let preparation = self.with_argument_origin(origin, |vm| match entry.preparation {
                    Some(prepare) => prepare(vm, entry.params, &mut arguments),
                    None => Ok(phera_extension_api::MethodPreparation::Default),
                });
                let preparation = match preparation {
                    Ok(preparation) => preparation,
                    Err(error) => {
                        self.record_native_failure(&error, NativeFrame::Method(method), &arguments);
                        self.call_stack.recycle_native_arguments(arguments);
                        return Err(error);
                    }
                };
                if matches!(preparation, phera_extension_api::MethodPreparation::Default) {
                    let mut prepared = self.with_argument_origin(origin, |vm| {
                        vm.prepare_native_method_arguments(method, entry.params, &mut arguments)
                    });
                    if prepared.is_err()
                        && self.native_strings_needed(entry.params, &arguments, origin)
                    {
                        let name = method.signature(&self.code).name.clone();
                        self.failed_native = None;
                        if let Err(error) = Box::pin(self.coerce_native_strings(
                            &name,
                            entry.params,
                            &mut arguments,
                            origin,
                        ))
                        .await
                        {
                            self.record_native_failure(
                                &error,
                                NativeFrame::Method(method),
                                &arguments,
                            );
                            self.call_stack.recycle_native_arguments(arguments);
                            return Err(error);
                        }
                        prepared = self.with_argument_origin(origin, |vm| {
                            vm.prepare_native_method_arguments(method, entry.params, &mut arguments)
                        });
                    }
                    prepared?;
                }
                if let phera_extension_api::MethodPreparation::Return(value) = preparation {
                    self.call_stack.recycle_native_arguments(arguments);
                    return Ok(value);
                }
                // The texts of an exception depend on settings of the request.
                if matches!(method.declaring.as_str(), "Exception" | "Error")
                    && let Some(object) = &context.receiver
                    && let Some(text) = self.throwable_method_result(&method.name, object)
                {
                    self.call_stack.recycle_native_arguments(arguments);
                    return Ok(text);
                }
                let previous = self.native_called_class.take();
                if method.is_static {
                    self.native_called_class = Some(context.called.clone());
                }
                let result = match entry.handler {
                    phera_extension_api::NativeMethod::Sync(handler) => {
                        // A warning gets the method's frame only once one
                        // is queued (see `native_diagnostics`).
                        let start = self.error_handlers.pending.len();
                        let result = handler(self, context.receiver.as_ref(), &arguments);
                        if self.error_handlers.pending.len() > start {
                            let trace = self.native_method_trace(method, &arguments);
                            self.attach_native_trace(start, trace);
                        }
                        // Kept for a second call (see `calls::native_retries`).
                        if let Err(error) = &result
                            && crate::autoload::ClassMiss::is(error)
                        {
                            self.keep_missed_arguments(&arguments);
                        }
                        if let Err(error) = &result {
                            self.record_native_failure(
                                error,
                                NativeFrame::Method(method),
                                &arguments,
                            );
                        }
                        self.call_stack.recycle_native_arguments(arguments);
                        result
                    }
                    handler => {
                        let retained = self.retain_native_arguments(&arguments);
                        let start = self.error_handlers.pending.len();
                        let result = match handler {
                            phera_extension_api::NativeMethod::Async(handler) => {
                                handler(self, context.receiver.clone(), arguments).await
                            }
                            phera_extension_api::NativeMethod::Window(window) => {
                                (window.run)(self, context.receiver.clone(), arguments).await
                            }
                            phera_extension_api::NativeMethod::AsyncNamed(handler) => {
                                handler(self, context.receiver.clone(), arguments, named).await
                            }
                            _ => Err(NativeError::error("Cannot call abstract method")),
                        };
                        if self.error_handlers.pending.len() > start {
                            let trace = self.native_method_trace(method, retained.as_slice());
                            self.attach_missing_native_trace(start, trace);
                        }
                        // Kept for a second call (see `calls::native_retries`).
                        if let Err(error) = &result
                            && crate::autoload::ClassMiss::is(error)
                        {
                            self.keep_missed_arguments(retained.as_slice());
                        }
                        self.finish_native_future(result, NativeFrame::Method(method), retained)
                    }
                };
                self.native_called_class = previous;
                result
            }
            MethodBody::User(_) => Err(internal_error!("user method in native call")),
        }?;
        if context.invocation == crate::classes::Invocation::Constructor {
            return Ok(context
                .receiver
                .clone()
                .map(Value::Object)
                .unwrap_or_default());
        }
        Ok(result)
    }
    /// Closure wrappers forward named variadic keys to the underlying window protocol.
    fn closure_window(
        &mut self,
        operation: crate::closure_methods::ClosureMethod,
        receiver: Option<Shared<phera_value::Object>>,
        arguments: Vec<Value>,
        named: &[(usize, phera_value::PhpString)],
        origin: ArgumentOrigin,
    ) -> phera_extension_api::LocalFuture<'_, NativeResult> {
        let names = named.iter().map(|(_, name)| name.clone()).collect();
        let start = named.first().map_or(0, |(index, _)| *index);
        Box::pin(self.closure_method_named(operation, receiver, arguments, start, names, origin))
    }
}
