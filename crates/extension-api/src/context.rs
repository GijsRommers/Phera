use phera_value::Shared;
use std::future::Future;
use std::pin::Pin;
use std::{cell::RefCell, rc::Rc};

use phera_value::{ArrayKey, Diagnostics, Object, PhpArray, PhpString, Value};

use crate::{
    CompileDiagnostic, CompileDiagnosticKind, CompileDiagnosticSite, NativeError, NativeResult,
    RequestState,
};

/// A future that stays on the worker thread it was created on. PHP values are
/// reference counted with `Rc`, so nothing that holds one can be `Send`.
pub type LocalFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// Generator operations that can resume PHP code, through a method or iterator cursor.
pub enum GeneratorOperation {
    Method(crate::traversal::IteratorStep),
    Cursor {
        step: crate::traversal::IteratorStep,
        by_reference: bool,
    },
    Send(Value),
    Throw(Value),
    GetReturn,
    /// The name of its function, which never runs PHP code.
    Name,
}

/// When a callback registered by PHP runs.
#[derive(Clone, Copy)]
pub enum RequestCallback {
    Headers,
    Shutdown,
}

/// What [`Context::column_property`] found.
pub enum ColumnProperty<'a> {
    Stored(Option<Value>),
    /// `__isset()` and `__get()`, or a hook, have to run.
    Code(LocalFuture<'a, Result<Option<Value>, NativeError>>),
}

/// Properties provided to an inspection operation that may run PHP code.
pub enum PropertyView {
    Snapshot(Shared<PhpArray>),
    DebugInfo(Shared<PhpArray>),
    /// var_dump displays typed slots even when the object does not store a value.
    DebugSlots {
        slots: Shared<PhpArray>,
        uninitialized: std::collections::HashMap<phera_value::ArrayKey, String>,
    },
    Recursive,
}

/// The part of a [`Context`] that a native function needs when it only
/// computes a value: its request's extension state, its diagnostics, the
/// INI settings it reads, and the calling file's `strict_types`.
///
/// ```php
/// preg_match('/(\d+)/', $line, $matches); // state, warnings, a by-ref write
/// mb_substr($title, 0, 40);               // state (the internal encoding)
/// ```
///
/// A native function written against this trait ([`crate::LeanFn`]) runs
/// unchanged in both places: the VM passes itself, and the interpreter loop
/// passes a small environment of its own, without leaving the loop. Every
/// method is required, so that no environment answers with a default that
/// is silently wrong for it.
pub trait NativeEnv {
    /// Validate an array result before overwriting an output parameter
    /// that may alias a typed PHP property.
    fn check_array_output(&self, _cell: &Shared<RefCell<Value>>) -> Result<(), NativeError> {
        Ok(())
    }

    /// Where warnings, notices and deprecations go.
    fn diagnostics(&mut self) -> &mut dyn Diagnostics;

    /// Per-request storage for extensions; see [`RequestState`].
    fn state(&mut self) -> &mut RequestState;

    /// The current string value of a registered INI directive.
    fn ini_get(&self, name: &[u8]) -> Option<PhpString>;

    /// A registered INI string before PHP's public ini_get() maps null to empty.
    fn ini_value(&self, name: &[u8]) -> Option<PhpString>;

    /// Decimal precision for serialization and PHP variable dumps.
    fn serialization_precision(&self) -> i32;

    /// Whether the PHP file making this call declared `strict_types=1`, which
    /// turns off scalar coercion of arguments.
    fn strict_types(&self) -> bool;

    /// Whether PHP code called the running native function and leaves its
    /// result alone, as in `$db->query($sql);`. To ask before anything else
    /// runs. False if in doubt.
    fn result_is_unused(&self) -> bool {
        false
    }

    /// The location of the first write that committed the response headers.
    fn output_origin(&self) -> Option<(&str, usize)> {
        None
    }

    /// Attach the caller-visible function frame to an error raised by a
    /// native handler itself. A PHP callback already owns its trace.
    fn native_call_error(
        &mut self,
        name: &str,
        arguments: &[Value],
        error: NativeError,
    ) -> NativeError;

    fn warning(&mut self, message: String);

    /// Warnings containing PHP strings may need to preserve non-UTF-8 bytes.
    fn warning_bytes(&mut self, message: &[u8]);

    fn notice(&mut self, message: String);

    fn deprecated(&mut self, message: String);
}

/// What a native function may ask of the runtime that called it.
///
/// One context belongs to one running request. The VM implements it; tests use
/// [`crate::testing::TestContext`].
pub trait Context: NativeEnv {
    /// Appends to the request's output, as `echo` does.
    fn write(&mut self, bytes: &[u8]);

    /// Request a breakpoint if a debugger is attached to this context.
    fn break_into_debugger(&mut self) -> bool {
        false
    }

    /// Return whether a standard descriptor should also receive this write.
    fn debugger_output(&mut self, _stderr: bool, _bytes: &[u8]) -> bool {
        true
    }

    /// Write a piece of an asynchronous transfer, waiting for the web
    /// transport when it needs to send that piece before the next read.
    fn write_chunk(&mut self, bytes: &[u8]) -> Option<LocalFuture<'_, Result<(), NativeError>>> {
        self.write(bytes);
        None
    }

    /// PHP's connection status, a bitmask of client abort and script timeout.
    fn connection_status(&self) -> i64 {
        0
    }

    /// Tracked live memory bytes for the current request (`memory_get_usage(false)`).
    fn memory_usage(&self) -> i64 {
        0
    }

    /// Peak tracked live memory bytes for the current request (`memory_get_peak_usage(false)`).
    fn memory_peak_usage(&self) -> i64 {
        0
    }

    /// Resets the tracked peak memory mark for the current request (`memory_reset_peak_usage()`).
    fn reset_memory_peak(&mut self) {}

    /// Finish the HTTP response while the PHP request keeps running.
    fn finish_response(&mut self, _function: &'static str) -> LocalFuture<'_, NativeResult> {
        Box::pin(async { Ok(Value::Bool(false)) })
    }

    /// Delivers diagnostics from conversions before a native emits output.
    fn pending_output_diagnostics(&mut self) -> Option<LocalFuture<'_, OutputDiagnostics>> {
        None
    }
    /// Snapshot PHP callers without retaining references to live parameter slots.
    fn backtrace(&mut self, _objects: bool, _arguments: bool, _limit: i32) -> Value {
        Value::from(PhpArray::new())
    }

    /// Print a trace using the request's exception string parameter limit.
    fn print_backtrace(&mut self, _trace: &Value) {}

    /// The most recent diagnostic that reached PHP's default error handler.
    fn last_error(&self) -> Value {
        Value::Null
    }

    /// Reset the request's last diagnostic.
    fn clear_last_error(&mut self) {}

    /// Look up a global constant by its exact name, as the INI scanner does.
    fn named_constant(&mut self, _name: &str) -> Option<Value> {
        None
    }

    /// Try the native overload of an operator, for built-ins such as pow().
    fn native_binary(
        &mut self,
        _operator: crate::NativeBinaryOp,
        _left: &Value,
        _right: &Value,
    ) -> Result<Option<Value>, NativeError> {
        Ok(None)
    }

    /// Time available to wait on a child process or its pipes.
    fn process_wait_budget(&self) -> Option<std::time::Duration> {
        None
    }

    /// Include elapsed child I/O waits in the request execution budget.
    fn process_wait_elapsed(&mut self, _elapsed: std::time::Duration) {}

    /// End PHP execution after a child I/O wait uses the remaining budget.
    fn process_wait_expired(&mut self) -> NativeError {
        NativeError::error("Process wait exceeded the execution time limit")
    }

    /// Current PHP scope for diagnostics emitted by object handlers.
    fn diagnostic_function(&self) -> Option<&str> {
        None
    }

    /// Whether this execution can still create an application snapshot.
    fn is_snapshot_boot(&self) -> bool {
        false
    }

    /// The PHP source location of the current operation.
    fn source_location(&self) -> Option<(String, usize)> {
        None
    }

    /// Looks up a request global such as `$_COOKIE`.
    fn request_global(&self, _name: &str) -> Option<Value> {
        None
    }

    /// Replaces the symbol, retaining aliases to the old variable.
    fn replace_request_global(&mut self, _name: &str, _value: Value) {}

    /// Replace a symbol in the executing PHP scope, leaving its old aliases intact.
    fn replace_caller_variable(&mut self, _name: &str, _value: Value) -> Result<(), NativeError> {
        Ok(())
    }

    /// Flushes an extension after user shutdown callbacks and output finalization.
    fn register_request_finalizer(&mut self, _callback: crate::AsyncFn) {}

    /// Private per-request data owned by an extension.
    fn extension_value(&self, _key: &'static str) -> Option<Value> {
        None
    }

    fn set_extension_value(&mut self, _key: &'static str, _value: Value) {}

    /// Releases resources after output and extension finalizers have run.
    fn register_resource_finalizer(&mut self, _key: &'static str, _callback: crate::AsyncFn) {}

    /// Schedule a native close callback when an application handle is dropped.
    fn resource_release(
        &self,
        _kind: &'static str,
        _id: i64,
    ) -> Option<phera_value::ResourceRelease> {
        None
    }

    /// The PHP file making this call, for include-path lookups.
    fn script_path(&self) -> Option<std::path::PathBuf> {
        None
    }

    /// The script selected by the SAPI, independent of the current included file.
    fn entry_script_path(&self) -> Option<std::path::PathBuf> {
        self.script_path()
    }

    /// Files executed by this request, in first-include order.
    fn included_files(&self) -> crate::PhpArray {
        crate::PhpArray::new()
    }

    /// The request's include path, used by the VM and by the file wrappers.
    fn include_path(&self) -> phera_value::PhpString {
        ".".into()
    }

    /// The request's wrapper table can intercept or disable an include.
    fn set_include_wrappers(&mut self, _enabled: bool) {}

    /// The converter provided by the registered iconv module.
    fn iconv_converter(&self) -> Option<crate::IconvConverter> {
        None
    }

    /// Change a user-modifiable setting, returning its previous value.
    fn ini_set(
        &mut self,
        _function: &str,
        _name: &[u8],
        _value: PhpString,
    ) -> Result<Option<PhpString>, NativeError> {
        Ok(None)
    }

    /// Restore a directive to its startup value.
    fn ini_restore(&mut self, _name: &[u8]) -> Result<(), NativeError> {
        Ok(())
    }

    /// List the INI settings for a module, or every loaded module.
    fn ini_list(&mut self, _module: Option<&PhpString>, _details: bool) -> NativeResult {
        Ok(Value::Bool(false))
    }

    /// Calls a PHP callable (a closure, a function name, `[$object, 'method']`)
    /// and waits for its result.
    ///
    /// Only async native functions can await this, which is why anything taking
    /// a callback (`array_map`, `usort`) is an async native function. An error
    /// from the callback must be passed on unchanged.
    fn call<'a>(
        &'a mut self,
        callable: &'a Value,
        arguments: Vec<Value>,
    ) -> LocalFuture<'a, NativeResult>;

    /// Reports an error that native code caught where a script would have
    /// ended, as PHP reports an uncaught one ("PHP Fatal error:  Uncaught
    /// Exception: ..."), and lets the script go on. `Phera\Http\Server`
    /// calls it when a request handler throws: that request is answered 500
    /// and the worker serves the next one. `exit()` is not an error to
    /// report: it comes back unchanged.
    fn report_unhandled(&mut self, error: NativeError) -> Result<(), NativeError> {
        Err(error)
    }

    /// The error that ends the script as `exit()` does, keeping its exit
    /// status: native code returns it, and the script's shutdown functions
    /// and destructors run as after `exit()`. An extra worker of
    /// `Phera\Http\Server` ends with it when the server stops.
    fn exit_script(&mut self) -> NativeError {
        NativeError::error("exit() is not available here")
    }

    /// The fiber on this PHP stack, or none on the request's main stack.
    fn current_fiber(&self) -> Option<Shared<Object>> {
        None
    }

    fn fiber_operation(
        &mut self,
        _object: Shared<Object>,
        _operation: crate::fiber::FiberOperation,
    ) -> LocalFuture<'_, NativeResult> {
        Box::pin(std::future::ready(crate::fiber::unavailable()))
    }

    fn suspend_fiber(&mut self, _value: Option<Value>) -> LocalFuture<'_, NativeResult> {
        let error = crate::fiber::fiber_error("Cannot suspend outside of a fiber");
        Box::pin(std::future::ready(Err(error)))
    }

    fn inspect_fiber(
        &mut self,
        _object: Shared<Object>,
        _inspection: crate::fiber::FiberInspection,
    ) -> LocalFuture<'_, NativeResult> {
        Box::pin(std::future::ready(crate::fiber::unavailable()))
    }

    /// Resolves a callable in the registering scope and keeps it until the given request phase.
    fn register_request_callback(
        &mut self,
        _phase: RequestCallback,
        _arguments: Vec<Value>,
    ) -> LocalFuture<'_, NativeResult> {
        Box::pin(async { Err(NativeError::error("This context has no request lifecycle")) })
    }

    /// Registers or removes a named slot without changing its order among shutdown callbacks.
    fn named_shutdown(
        &mut self,
        _key: &'static str,
        _callback: Option<&'static str>,
    ) -> LocalFuture<'_, NativeResult> {
        Box::pin(async { Err(NativeError::error("This context has no request lifecycle")) })
    }

    /// Whether an object declares this method, including inherited methods.
    fn has_method(&self, _object: &Object, _name: &str) -> bool {
        false
    }

    /// Convert a value to a PHP string. A VM context may run __toString.
    fn stringify<'a>(
        &'a mut self,
        value: &'a Value,
    ) -> LocalFuture<'a, Result<PhpString, NativeError>> {
        let result = phera_value::to_php_string(value, self.diagnostics()).map_err(Into::into);
        Box::pin(std::future::ready(result))
    }

    /// Whether an operation raised a PHP exception. Some PHP functions finish
    /// a native side effect before propagating the exception to their caller.
    fn is_exception(&self, error: &NativeError) -> bool {
        matches!(error, NativeError::Throw { .. })
    }

    /// The PHP object of an exception that a callback threw, for native code
    /// that handles it instead of passing it on: a server answers a failed
    /// call with the exception's status and keeps serving.
    fn thrown_object(&self, _error: &NativeError) -> Option<Shared<Object>> {
        None
    }

    /// Link a new exception to the PHP exception that was already pending.
    fn chain_exception(&mut self, error: NativeError, _previous: NativeError) -> NativeError {
        error
    }

    /// Loose comparisons may invoke __toString on mixed string/object pairs.
    fn compare<'a>(
        &'a mut self,
        left: &'a Value,
        right: &'a Value,
    ) -> LocalFuture<'a, Result<i8, NativeError>> {
        let result = phera_value::compare(left, right, self.diagnostics()).map_err(Into::into);
        Box::pin(std::future::ready(result))
    }

    /// Runs the autoloader for the class a callable names, if it is missing.
    /// The VM does it for `ParamType::Callable`; a function that finds its
    /// callbacks elsewhere asks before it validates them.
    fn load_callback<'a>(
        &'a mut self,
        _callable: &'a Value,
    ) -> LocalFuture<'a, Result<(), NativeError>> {
        Box::pin(std::future::ready(Ok(())))
    }

    /// Validates a callable before a native operation starts its work.
    fn validate_callback(
        &mut self,
        _function: &str,
        _number: usize,
        _parameter: &str,
        _callable: &Value,
    ) -> Result<(), NativeError> {
        Err(NativeError::error(
            "Cannot resolve a PHP callback without a runtime",
        ))
    }

    /// Passes numeric arguments positionally and string keys as names.
    fn call_array(
        &mut self,
        _callable: &Value,
        _arguments: &PhpArray,
    ) -> LocalFuture<'_, NativeResult> {
        Box::pin(std::future::ready(Err(NativeError::error(
            "Cannot call a PHP callback without a runtime",
        ))))
    }

    /// Calls a PHP callback with the active late-static class when it has a compatible scope.
    fn forward_static_callback(
        &mut self,
        function: &str,
        _callable: &Value,
        _arguments: &PhpArray,
    ) -> LocalFuture<'_, NativeResult> {
        let error = NativeError::error(format!(
            "Cannot call {function}() when no class scope is active"
        ));
        Box::pin(std::future::ready(Err(error)))
    }

    /// Calls an instance method with ordinary PHP method dispatch.
    fn call_method(
        &mut self,
        object: Shared<Object>,
        name: &str,
        arguments: Vec<Value>,
    ) -> LocalFuture<'_, NativeResult> {
        drop(arguments);
        let message = format!(
            "Cannot call {}::{name}() without a runtime",
            object.class.name()
        );
        Box::pin(std::future::ready(Err(NativeError::error(message))))
    }

    /// Expose a native operation in the trace for the duration of its PHP callback.
    fn push_callback_frame(
        &mut self,
        _name: &'static str,
        _object: Option<Shared<Object>>,
        _args: Vec<Value>,
    ) {
    }

    /// Restore the previous trace boundary after an opted-in native operation.
    fn pop_callback_frame(&mut self) {}

    /// Invokes an overridable method in a native class's own inheritance scope.
    fn call_protected_method(
        &mut self,
        object: Shared<Object>,
        name: &str,
        arguments: Vec<Value>,
    ) -> LocalFuture<'_, NativeResult> {
        self.call_method(object, name, arguments)
    }

    /// Invokes a public instance method required by a PHP language protocol.
    fn call_protocol_method(
        &mut self,
        object: Shared<Object>,
        name: &str,
        arguments: Vec<Value>,
    ) -> LocalFuture<'_, NativeResult> {
        self.call_method(object, name, arguments)
    }

    /// Resolve an object header, invoking autoload when the class is missing.
    fn serialization_class<'a>(
        &'a mut self,
        _name: &'a str,
    ) -> LocalFuture<'a, Result<Option<crate::serialization::SerializationClass>, NativeError>>
    {
        Box::pin(std::future::ready(Ok(None)))
    }

    /// Consult the configured fallback after ordinary object autoload fails.
    fn unserialize_class_callback<'a>(
        &'a mut self,
        _name: &'a str,
    ) -> LocalFuture<'a, Result<Option<crate::serialization::SerializationClass>, NativeError>>
    {
        Box::pin(std::future::ready(Ok(None)))
    }

    /// Resolve an enum case through the runtime's canonical case table.
    fn unserialize_enum_case<'a>(
        &'a mut self,
        _class: &'a str,
        _case: &'a str,
    ) -> LocalFuture<'a, Result<crate::serialization::EnumCaseLookup, NativeError>> {
        Box::pin(std::future::ready(Ok(
            crate::serialization::EnumCaseLookup::MissingClass,
        )))
    }

    /// Read serialization metadata from an object's linked class.
    fn serialization_forbidden(&self, _object: &Object) -> bool {
        false
    }

    /// Serialization invokes linked magic methods even if declared non-public.
    fn has_serialization_method(&self, _object: &Object, _method: &str) -> bool {
        false
    }

    /// Says that the next method this calls is `levels` deep in a walk that
    /// PHP does by recursion, such as `json_encode()` of an object whose
    /// `jsonSerialize()` returns another such object. Too deep, the method
    /// throws the `Error` for the native stack instead of running.
    ///
    /// `text` is the length of what the walk has written so far and still
    /// holds. The indentation makes it grow with the square of the depth, so
    /// it can take gigabytes first: the error is PHP's fatal one when it is
    /// more than `memory_limit`.
    fn nested_call(&mut self, _levels: usize, _text: usize) -> Result<(), NativeError> {
        Ok(())
    }

    fn call_serialization_method(
        &mut self,
        object: Shared<Object>,
        name: &str,
        arguments: Vec<Value>,
    ) -> LocalFuture<'_, NativeResult> {
        self.call_method(object, name, arguments)
    }

    /// Allocate with declaration defaults but without constructor side effects.
    fn create_unserialized_object(&mut self, name: &str) -> NativeResult {
        self.create_object(name, PhpArray::new())
    }

    /// Publish a table of scalar properties verified against the class's linked layout.
    fn create_plain_unserialized_object(
        &mut self,
        _class: &dyn crate::value::ClassHandle,
        _properties: PhpArray,
    ) -> Option<Shared<Object>> {
        None
    }

    /// Enumerate stored properties in declaration order, including mangled names.
    fn serialization_properties(&mut self, object: &Object) -> Result<PhpArray, NativeError> {
        self.object_properties(object, crate::PropertyPurpose::Serialize)
    }

    /// An immutable class layout that can be emitted without a property callback.
    fn plain_serialization_fields(
        &self,
        _object: &Object,
    ) -> Option<Rc<[crate::serialization::SerializedProperty]>> {
        None
    }

    fn has_uninitialized_serialized_property(&self, _object: &Object, _key: &ArrayKey) -> bool {
        false
    }

    /// Map a serialized property's spelling to the destination declaration.
    fn unserialized_property_key(
        &mut self,
        _object: &Object,
        key: ArrayKey,
    ) -> Result<Option<ArrayKey>, NativeError> {
        Ok(Some(key))
    }

    fn unserialized_dynamic_property(
        &mut self,
        _object: &Object,
        _key: &ArrayKey,
    ) -> Result<(), NativeError> {
        Ok(())
    }

    /// Install raw properties without dispatching __set or checking caller visibility.
    fn finish_unserialized_object(
        &mut self,
        object: &Shared<Object>,
        properties: PhpArray,
    ) -> Result<(), NativeError> {
        for (key, value) in properties.iter() {
            object.set(key, value.clone());
        }
        Ok(())
    }

    /// Throws an exception object the script itself made, as `throw $object`
    /// would. The returned error is what the native function hands back.
    fn throw_object(&mut self, _object: Shared<Object>) -> NativeError {
        NativeError::error("Cannot throw an object without a runtime")
    }

    /// Countable results are converted to integers even without a declared return type.
    fn count_object(&mut self, object: Shared<Object>) -> LocalFuture<'_, NativeResult> {
        Box::pin(async move {
            let value = self
                .call_protocol_method(object, "count", Vec::new())
                .await?;
            Ok(Value::Int(phera_value::to_int(&value, self.diagnostics())?))
        })
    }

    /// Resolves a class name, including autoloading and class aliases.
    fn lookup_class<'a>(
        &'a mut self,
        _name: &'a str,
    ) -> LocalFuture<'a, Result<Option<Rc<dyn phera_value::ClassHandle>>, NativeError>> {
        Box::pin(std::future::ready(Ok(None)))
    }

    /// Tests whether a language operation should dispatch to a PHP implementation.
    fn is_user_method(&self, _object: &Object, _name: &str) -> bool {
        false
    }

    /// Writes an existing property from the object's own scope for a native protocol callback.
    fn set_protocol_property(
        &mut self,
        object: &Object,
        name: &str,
        value: Value,
    ) -> Result<Option<crate::ArrayKey>, NativeError> {
        let key = crate::ArrayKey::str(name);
        if object.get(&key).is_none() {
            return Ok(None);
        }
        object.set(key.clone(), value);
        Ok(Some(key))
    }

    /// The class selected by a native static method call, including inherited factories.
    fn called_class(&self) -> Option<&str> {
        None
    }

    /// Projects a native object's properties for the requesting PHP operation.
    fn object_properties(
        &mut self,
        object: &Object,
        _purpose: crate::PropertyPurpose,
    ) -> Result<PhpArray, NativeError> {
        Ok(object.to_array())
    }

    /// Whether the requesting operation will need to run a PHP property hook.
    /// An object walk observes PHP state, and aliases the resulting property slots.
    fn lazy_object_for_iteration(
        &mut self,
        object: Shared<Object>,
    ) -> LocalFuture<'_, Result<Shared<Object>, crate::NativeError>> {
        Box::pin(std::future::ready(Ok(object)))
    }

    fn track_iterated_property(
        &mut self,
        _object: &Shared<Object>,
        _key: &crate::ArrayKey,
        _reference: &Shared<RefCell<Value>>,
    ) -> Result<(), crate::NativeError> {
        Ok(())
    }

    fn property_view_runs_code(&self, _object: &Object, _purpose: crate::PropertyPurpose) -> bool {
        false
    }

    /// Whether a stored property exists and is visible to the current PHP caller.
    fn has_visible_property(&self, object: &Object, name: &str) -> bool {
        object.has(&phera_value::ArrayKey::str(name))
    }

    /// Gives a variable that was passed by reference a value of another type.
    /// A typed property that holds the reference converts or refuses it.
    fn assign_reference(
        &mut self,
        reference: &Shared<RefCell<Value>>,
        value: Value,
    ) -> Result<(), crate::NativeError> {
        *reference.borrow_mut() = value;
        Ok(())
    }

    /// `(object) $value`.
    fn to_object(&mut self, value: Value) -> crate::NativeResult {
        if value.is_object() {
            return Ok(value);
        }
        Err(crate::NativeError::error("No class to make an object of"))
    }

    /// The property of a row of `array_column($rows, 'id')`, or none when the
    /// calling code sees no such property.
    fn column_property(
        &mut self,
        object: &Shared<Object>,
        name: &crate::ArrayKey,
    ) -> ColumnProperty<'_> {
        ColumnProperty::Stored(object.get(name).map(|value| value.deref().clone()))
    }

    /// Whether the caller can return a `PropertyViewRequest` and resume later.
    fn property_view_can_suspend(
        &self,
        _object: &Object,
        _purpose: crate::PropertyPurpose,
    ) -> bool {
        false
    }

    /// Retrieves a property view for an inspector that can await a PHP hook.
    fn property_view(
        &mut self,
        object: Shared<Object>,
        purpose: crate::PropertyPurpose,
        _function: &'static str,
        _arguments: &[Value],
    ) -> LocalFuture<'_, Result<PropertyView, NativeError>> {
        let view = self
            .object_properties(&object, purpose)
            .map(|properties| PropertyView::Snapshot(Shared::new(properties)));
        Box::pin(std::future::ready(view))
    }

    /// Acquires a cursor for an object that implements Traversable.
    fn traverse(
        &mut self,
        object: Shared<Object>,
    ) -> LocalFuture<'_, crate::traversal::TraversalResult> {
        let message = format!("Cannot iterate {} without a runtime", object.class.name());
        Box::pin(std::future::ready(Err(NativeError::error(message))))
    }

    /// Performs a generator operation that can finish now.
    fn generator_ready(
        &mut self,
        _object: &Object,
        _operation: &GeneratorOperation,
    ) -> Option<NativeResult> {
        None
    }

    /// Runs a generator method or iteration step on the VM.
    fn generator_operation(
        &mut self,
        _object: Shared<Object>,
        _operation: GeneratorOperation,
    ) -> crate::traversal::StepFuture<'_> {
        crate::traversal::StepFuture::ready(Err(NativeError::error(
            "Cannot resume a Generator without a runtime",
        )))
    }

    /// Wraps a native cursor in PHP's InternalIterator class.
    fn create_iterator(&mut self, _iterator: Box<dyn crate::NativeIterator>) -> NativeResult {
        Err(NativeError::error(
            "Cannot create an InternalIterator without a runtime",
        ))
    }

    /// Checks a factory target even when there will be no objects in the result.
    fn ensure_instantiable(&self, _class: &str) -> Result<(), NativeError> {
        Ok(())
    }

    /// Creates an object of the named class with these properties, without
    /// calling its constructor. This is how `json_decode` and `(object)`
    /// make a `stdClass`: classes belong to the VM, so native code asks for
    /// an object instead of building one.
    ///
    /// `properties` are keyed the way [`phera_value::Object`] stores them.
    /// The default refuses, for contexts that have no classes.
    fn create_object(&mut self, class: &str, properties: PhpArray) -> NativeResult {
        let _ = properties;
        Err(NativeError::error(format!(
            "An object of class {class} cannot be created here"
        )))
    }

    /// Adds an object of the class to `objects` for each of `rows`, which are
    /// its properties as for [`Context::create_object`]. None of their values
    /// is a PHP reference. This is `$statement->fetchAll(PDO::FETCH_OBJ)`,
    /// where the class is the same for all rows.
    fn create_objects(
        &mut self,
        class: &str,
        rows: &mut dyn Iterator<Item = PhpArray>,
        objects: &mut PhpArray,
    ) -> Result<(), NativeError> {
        for row in rows {
            objects.push(self.create_object(class, row)?)?;
        }
        Ok(())
    }

    /// Creates an object from the columns of a database row, which are set as
    /// the class itself would set its properties: private ones too, and
    /// converted to their types. None of the values is a PHP reference.
    ///
    /// With `whole`, a class that declares no property and no `__set()` gets
    /// the row as its properties without a word about dynamic ones.
    ///
    /// Setting a column of a class with `__set()` or property hooks can run
    /// PHP code. For such a class the columns stay in `row`, and the caller
    /// gives each to [`Context::set_row_column`]:
    ///
    /// ```php
    /// class Row { public $data = []; function __set($name, $value) { $this->data[$name] = $value; } }
    /// ```
    fn create_row_object(
        &mut self,
        class: &str,
        row: &mut dyn Iterator<Item = (ArrayKey, Value)>,
        _whole: bool,
    ) -> NativeResult {
        self.create_object(class, row.collect())
    }

    /// Sets the properties of an object like [`Context::create_row_object`].
    fn fill_row_object(
        &mut self,
        object: &Object,
        row: &mut dyn Iterator<Item = (ArrayKey, Value)>,
    ) -> Result<(), NativeError> {
        for (name, value) in row {
            object.set(name, value);
        }
        Ok(())
    }

    /// Sets a column that [`Context::create_row_object`] or
    /// [`Context::fill_row_object`] left, which can call `__set()` or a hook.
    fn set_row_column<'a>(
        &'a mut self,
        object: &'a Shared<Object>,
        name: ArrayKey,
        value: Value,
    ) -> LocalFuture<'a, Result<(), NativeError>> {
        object.set(name, value);
        Box::pin(std::future::ready(Ok(())))
    }

    /// The class of this name, if a row becomes an object of it at once: it is
    /// loaded, it can be instantiated, and it has no constructor, `__set()` or
    /// property hook that would run.
    fn plain_row_class(&self, _name: &str) -> Option<Rc<dyn phera_value::ClassHandle>> {
        None
    }

    /// Whether [`Context::call_hydration_constructor`] has something to call.
    fn has_constructor(&self, _object: &Object) -> bool {
        true
    }

    /// Invoke an allocated object's constructor in its declaring scope.
    /// Factories may call this after hydrating properties, including for private constructors.
    fn call_hydration_constructor(
        &mut self,
        _object: Shared<Object>,
        _arguments: &PhpArray,
    ) -> LocalFuture<'_, NativeResult> {
        Box::pin(std::future::ready(Ok(Value::Null)))
    }

    /// Access to the runtime's cold reflection queries.
    fn reflection(&mut self) -> Option<&mut dyn crate::reflection::ReflectionContext> {
        None
    }

    /// Publishes scanner diagnostics with PHP's severity and location.
    fn compile_diagnostic(
        &mut self,
        diagnostic: &CompileDiagnostic,
        site: CompileDiagnosticSite<'_>,
    ) {
        match diagnostic.kind {
            CompileDiagnosticKind::Warning | CompileDiagnosticKind::HandledWarning => {
                let file = match site {
                    CompileDiagnosticSite::Caller => "Unknown",
                    CompileDiagnosticSite::Source(file) => file,
                };
                self.write(diagnostic.render(file, diagnostic.line).as_bytes());
            }
            CompileDiagnosticKind::Deprecated => self.deprecated(diagnostic.message.clone()),
        }
    }

    /// Host WebSocket hub when running inside `phera serve`.
    fn websocket_sink(&self) -> Option<&std::sync::Arc<dyn crate::websocket::WebSocketSink>> {
        None
    }

    /// Whether the current VM run is handling a WebSocket lifecycle event.
    fn is_websocket_event(&self) -> bool {
        false
    }

    /// Stores a PHP handler resolver callable kept across snapshot forks.
    fn set_websocket_resolver(&mut self, _resolver: Value) -> Result<(), NativeError> {
        Err(NativeError::error(
            "WebSocket handler resolvers require a Phera VM",
        ))
    }

    /// Checks that `handler` resolves to an instantiable `Phera\WebSocket\Handler`.
    fn verify_websocket_handler<'a>(
        &'a mut self,
        handler: &'a str,
    ) -> LocalFuture<'a, Result<String, NativeError>> {
        Box::pin(std::future::ready(Ok(handler.to_owned())))
    }
}

/// What an output native must do after running its diagnostic handler.
pub enum OutputDiagnostics {
    Ready,
    WriteThenUnwind(NativeError),
    Stop(NativeError),
}

/// Runs pending diagnostics before a native's first write. An exception or
/// exit travels separately so the caller can write before propagating it.
pub async fn before_output(context: &mut dyn Context) -> Result<Option<NativeError>, NativeError> {
    let Some(pending) = context.pending_output_diagnostics() else {
        return Ok(None);
    };
    match pending.await {
        OutputDiagnostics::Ready => Ok(None),
        OutputDiagnostics::WriteThenUnwind(error) => Ok(Some(error)),
        OutputDiagnostics::Stop(error) => Err(error),
    }
}

pub async fn write_after_diagnostics(
    context: &mut dyn Context,
    bytes: &[u8],
) -> Result<(), NativeError> {
    let unwind = before_output(context).await?;
    context.write(bytes);
    unwind.map_or(Ok(()), Err)
}

/// The [`NativeEnv`] methods of an environment that has no INI settings of
/// its own and sends every diagnostic to its [`NativeEnv::diagnostics`]:
/// stand-in contexts of tests, and wrappers that only redirect diagnostics.
/// The environment still writes `diagnostics`, `state` and `strict_types`
/// itself.
///
/// ```ignore
/// impl NativeEnv for TestContext {
///     fn diagnostics(&mut self) -> &mut dyn Diagnostics { &mut self.diagnostics }
///     fn state(&mut self) -> &mut RequestState { &mut self.state }
///     fn strict_types(&self) -> bool { self.strict_types }
///     phera_extension_api::native_env_without_ini!();
/// }
/// ```
#[macro_export]
macro_rules! native_env_without_ini {
    () => {
        fn ini_get(&self, _name: &[u8]) -> Option<$crate::PhpString> {
            None
        }

        fn ini_value(&self, _name: &[u8]) -> Option<$crate::PhpString> {
            None
        }

        fn serialization_precision(&self) -> i32 {
            -1
        }

        fn native_call_error(
            &mut self,
            _name: &str,
            _arguments: &[$crate::Value],
            error: $crate::NativeError,
        ) -> $crate::NativeError {
            error
        }

        fn warning(&mut self, message: String) {
            $crate::Diagnostics::warning($crate::NativeEnv::diagnostics(self), message);
        }

        fn warning_bytes(&mut self, message: &[u8]) {
            $crate::NativeEnv::warning(self, String::from_utf8_lossy(message).into_owned());
        }

        fn notice(&mut self, message: String) {
            $crate::Diagnostics::notice($crate::NativeEnv::diagnostics(self), message);
        }

        fn deprecated(&mut self, message: String) {
            $crate::Diagnostics::deprecated($crate::NativeEnv::diagnostics(self), message);
        }
    };
}
