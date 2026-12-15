//! Calling an extension's own functions and methods: every argument becomes
//! a `phera_value::Value` and the result becomes a word again.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::task::{Context as TaskContext, Poll, Waker};

use phera_extension_api::{
    Context, FunctionEntry, LocalFuture, MethodEntry, MethodPreparation, NativeEnv, NativeError,
    NativeFn, NativeMethod, NativeResult, RequestState, prepare_arguments, prepare_call,
};
use phera_value::{
    ClassHandle, CollectDiagnostics, Diagnostics, Object, PhpArray, PhpString, Value,
};
use phera_vm::word_vm::{Res, WordVal, WordVm};

use super::{RuntimeHost, host_state, raise};

/// What an extension sees of the program that called it.
struct HostContext<'a> {
    host: &'a RuntimeHost,
    request: &'a mut RequestState,
    output: &'a mut Vec<u8>,
    diagnostics: CollectDiagnostics,
    strict_types: bool,
    called_class: Option<&'a str>,
    /// Something the word VM cannot answer was asked; the result is void.
    missing: Cell<Option<&'static str>>,
}

impl HostContext<'_> {
    fn miss(&self, what: &'static str) {
        self.missing.set(Some(what));
    }
}

impl NativeEnv for HostContext<'_> {
    fn diagnostics(&mut self) -> &mut dyn Diagnostics {
        &mut self.diagnostics
    }

    fn state(&mut self) -> &mut RequestState {
        self.request
    }

    fn ini_get(&self, name: &[u8]) -> Option<PhpString> {
        // `ini_set` is refused, so every directive has its default.
        let (_, definition) = self.host.registry.ini_entry(name)?;
        Some(PhpString::from(
            definition.default.as_deref().unwrap_or_default(),
        ))
    }

    fn ini_value(&self, name: &[u8]) -> Option<PhpString> {
        let (_, definition) = self.host.registry.ini_entry(name)?;
        definition.default.as_deref().map(PhpString::from)
    }

    fn serialization_precision(&self) -> i32 {
        -1
    }

    fn strict_types(&self) -> bool {
        self.strict_types
    }

    fn native_call_error(&mut self, _: &str, _: &[Value], error: NativeError) -> NativeError {
        error
    }

    fn warning(&mut self, message: String) {
        self.diagnostics.warning(message);
    }

    fn warning_bytes(&mut self, message: &[u8]) {
        self.warning(String::from_utf8_lossy(message).into_owned());
    }

    fn notice(&mut self, message: String) {
        self.diagnostics.notice(message);
    }

    fn deprecated(&mut self, message: String) {
        self.diagnostics.deprecated(message);
    }
}

impl Context for HostContext<'_> {
    fn write(&mut self, bytes: &[u8]) {
        self.output.extend_from_slice(bytes);
    }

    fn call<'a>(&'a mut self, _: &'a Value, _: Vec<Value>) -> LocalFuture<'a, NativeResult> {
        self.miss("a callback of this built-in");
        Box::pin(async { Err(NativeError::error("no callback")) })
    }

    fn create_object(&mut self, class: &str, properties: PhpArray) -> NativeResult {
        let Some(entry) = self.host.registry.get_class(class) else {
            self.miss("an object a built-in makes");
            return Err(NativeError::error("no such class"));
        };
        let object = new_object(entry.name);
        object.update(|table| table.replace_all(properties));
        Ok(Value::Object(object))
    }

    fn called_class(&self) -> Option<&str> {
        self.called_class
    }

    fn backtrace(&mut self, _: bool, _: bool, _: i32) -> Value {
        self.miss("a backtrace in this built-in");
        Value::Null
    }

    fn last_error(&self) -> Value {
        self.miss("error_get_last()");
        Value::Null
    }

    fn named_constant(&mut self, _: &str) -> Option<Value> {
        self.miss("constants in an ini string");
        None
    }

    fn request_global(&self, _: &str) -> Option<Value> {
        self.miss("superglobals in this built-in");
        None
    }

    fn replace_request_global(&mut self, _: &str, _: Value) {
        self.miss("superglobals in this built-in");
    }

    fn included_files(&self) -> PhpArray {
        self.miss("get_included_files()");
        PhpArray::new()
    }

    fn iconv_converter(&self) -> Option<phera_extension_api::IconvConverter> {
        self.host.registry.iconv_converter()
    }
}

/// The class of an object an extension keeps its state in.
struct HostClassHandle(&'static str);

impl ClassHandle for HostClassHandle {
    fn name(&self) -> &str {
        self.0
    }

    fn is_instance_of(&self, name: &str) -> bool {
        self.0.eq_ignore_ascii_case(name)
            || name.eq_ignore_ascii_case("DateTimeInterface")
                && matches!(self.0, "DateTime" | "DateTimeImmutable")
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn new_object(class: &'static str) -> Rc<Object> {
    Rc::new(Object::new(1, Rc::new(HostClassHandle(class))))
}

/// What to do about the arguments after the call.
struct Arguments {
    /// The variables passed by reference and their new values.
    cells: Vec<(WordVal, Rc<RefCell<Value>>)>,
    /// An array among them has elements that are references of the program.
    shares_references: bool,
}

/// The arguments as values. One passed by reference becomes a reference
/// cell, remembered to be written back.
fn convert(vm: &mut WordVm<'_>, name: &str, args: &[WordVal]) -> Res<(Vec<Value>, Arguments)> {
    let mut values = Vec::with_capacity(args.len());
    let mut cells = Vec::new();
    for &argument in args {
        let Some(value) = vm.to_value(argument) else {
            return vm.refuse(&format!("passing this object or array to {name}()"));
        };
        if argument.is_ref() {
            let cell = Rc::new(RefCell::new(value));
            cells.push((argument, cell.clone()));
            values.push(Value::Reference(cell));
        } else {
            values.push(value);
        }
    }
    let shares_references = args.iter().any(|&argument| vm.shares_references(argument));
    Ok((
        values,
        Arguments {
            cells,
            shares_references,
        },
    ))
}

/// Runs an extension's code and hands its effects to the VM: output,
/// diagnostics, changed references, and the result or the exception.
fn run(
    host: &RuntimeHost,
    vm: &mut WordVm<'_>,
    called_class: Option<&str>,
    arguments: Arguments,
    body: impl FnOnce(&mut HostContext<'_>) -> NativeResult,
) -> Res<Value> {
    let Arguments {
        cells,
        shares_references,
    } = arguments;
    let mut request = std::mem::take(&mut host_state(vm).request);
    let mut output = Vec::new();
    let mut context = HostContext {
        host,
        request: &mut request,
        output: &mut output,
        diagnostics: CollectDiagnostics::default(),
        strict_types: vm.strict_types(),
        called_class,
        missing: Cell::new(None),
    };
    let result = body(&mut context);
    let (diagnostics, missing) = (context.diagnostics, context.missing.take());
    host_state(vm).request = request;
    if let Some(missing) = missing {
        return vm.refuse(missing);
    }
    // `printf` converts everything, with its warnings, before it writes.
    let reported = vm.report(diagnostics);
    vm.output.extend_from_slice(&output);
    reported?;
    if shares_references && (!cells.is_empty() || matches!(result, Ok(Value::Array(_)))) {
        return vm.refuse("an array with references, changed or copied by a built-in");
    }
    for (reference, cell) in cells {
        let value = vm.from_value(&cell.borrow())?;
        vm.assign_reference(reference, value)?;
    }
    match result {
        Ok(value) => Ok(value),
        Err(error) => raise(vm, error).map(|_| Value::Null),
    }
}

/// Runs a built-in that may wait. Most never do: they are done the first
/// time they are asked, and the executor is left out of it.
fn wait(
    context: &mut HostContext<'_>,
    start: impl for<'c> FnOnce(&'c mut dyn Context) -> LocalFuture<'c, NativeResult>,
) -> NativeResult {
    let host = context.host;
    let mut running = start(context);
    let first = running
        .as_mut()
        .poll(&mut TaskContext::from_waker(Waker::noop()));
    match first {
        Poll::Ready(result) => result,
        Poll::Pending => host.executor.block_on(running),
    }
}

pub(super) fn call_function(
    host: &RuntimeHost,
    vm: &mut WordVm<'_>,
    entry: &FunctionEntry,
    args: &[WordVal],
) -> Res<WordVal> {
    let (mut values, cells) = convert(vm, entry.name, args)?;
    if cells.shares_references && entry.name == "serialize" {
        return vm.refuse("serialize() of an array with references");
    }
    let result = run(host, vm, None, cells, |context| {
        if matches!(
            entry.handler,
            NativeFn::DeprecatedSync(_) | NativeFn::DeprecatedAsync(_)
        ) {
            // Its notice is in a catalog that only the general VM reads.
            context.miss("a deprecated built-in");
        }
        prepare_arguments(entry, &mut values, context)?;
        let handler = match values.first() {
            Some(Value::Object(_)) => host
                .registry
                .object_handler(entry.name)
                .map_or(entry.handler, NativeFn::Async),
            _ => entry.handler,
        };
        match handler {
            NativeFn::Sync(run) | NativeFn::DeprecatedSync(run) => run(context, &values),
            NativeFn::Lean(run) => run(context, &values),
            NativeFn::Async(run) | NativeFn::DeprecatedAsync(run) => {
                wait(context, |context| run(context, values))
            }
        }
    })?;
    vm.from_value(&result)
}

pub(super) fn call_method(
    host: &RuntimeHost,
    vm: &mut WordVm<'_>,
    name: &str,
    entry: &MethodEntry,
    this: WordVal,
    class: u32,
    args: &[WordVal],
) -> Res<WordVal> {
    let receiver = if this.is_undef() {
        None
    } else {
        match vm.host_state_of::<Object>(this) {
            Some(object) => Some(object),
            None => {
                // `new` made the object; the extension's half follows here,
                // just before the constructor.
                let declaring = name.split("::").next().unwrap_or_default();
                let Some(class) = host.registry.get_class(declaring) else {
                    return vm.refuse("this class");
                };
                let object = new_object(class.name);
                vm.set_host_state(this, object.clone());
                Some(object)
            }
        }
    };
    let (mut values, cells) = convert(vm, name, args)?;
    let called = vm.class_name(class).to_owned();
    let result = run(host, vm, Some(&called), cells, |context| {
        match entry.preparation {
            Some(prepare) => match prepare(context, entry.params, &mut values)? {
                MethodPreparation::Default => {
                    prepare_call(name, entry.params, &mut values, context)?;
                }
                MethodPreparation::Prepared => {}
                MethodPreparation::Return(value) => return Ok(value),
            },
            None => prepare_call(name, entry.params, &mut values, context)?,
        }
        match entry.handler {
            NativeMethod::Sync(run) => run(context, receiver.as_ref(), &values),
            NativeMethod::Async(run) => {
                wait(context, |context| run(context, receiver.clone(), values))
            }
            NativeMethod::Window(window) => wait(context, |context| {
                (window.run)(context, receiver.clone(), values)
            }),
            NativeMethod::AsyncNamed(_) | NativeMethod::Abstract => {
                context.miss("this method");
                Ok(Value::Null)
            }
        }
    })?;
    // `$date->modify()` answers the object itself.
    if let (Value::Object(result), Some(receiver)) = (&result, &receiver)
        && Rc::ptr_eq(result, receiver)
    {
        return Ok(vm.heap.own(this));
    }
    vm.from_value(&result)
}
