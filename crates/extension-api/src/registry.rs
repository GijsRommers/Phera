//! `extension_loaded('Core')` reflects PHP modules registered for this runtime.

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, OnceLock},
};

use phera_value::Value;
use phera_value::names::{NameHash, NameTable};

use crate::{ClassEntry, FunctionEntry};

/// The value of a constant an extension defines. Kept apart from [`Value`] so
/// a registry holds no `Rc` and can be shared between worker threads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConstantValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(&'static str),
    /// `[]`, the only array a default value needs.
    EmptyArray,
}

impl ConstantValue {
    pub fn to_value(&self) -> Value {
        match self {
            ConstantValue::Null => Value::Null,
            ConstantValue::Bool(value) => Value::Bool(*value),
            ConstantValue::Int(value) => Value::Int(*value),
            ConstantValue::Float(value) => Value::Float(*value),
            ConstantValue::String(value) => Value::interned(value.as_bytes()),
            ConstantValue::EmptyArray => Value::empty_array(),
        }
    }
}

impl From<bool> for ConstantValue {
    fn from(value: bool) -> Self {
        ConstantValue::Bool(value)
    }
}

impl From<i64> for ConstantValue {
    fn from(value: i64) -> Self {
        ConstantValue::Int(value)
    }
}

impl From<f64> for ConstantValue {
    fn from(value: f64) -> Self {
        ConstantValue::Float(value)
    }
}

impl From<&'static str> for ConstantValue {
    fn from(value: &'static str) -> Self {
        ConstantValue::String(value)
    }
}

/// Collects what extensions provide so the runtime can expose it to PHP code.
/// Once populated, the registry can be shared read-only by worker threads.
#[derive(Clone, Default)]
pub struct Registry {
    entries: Registration,
    deferred: Option<Arc<DeferredRegistration>>,
}

struct DeferredRegistration {
    entries: OnceLock<Registration>,
    load: fn(&mut Registry),
}

impl DeferredRegistration {
    fn load(&self) -> &Registration {
        self.entries.get_or_init(|| {
            let mut registry = Registry::new();
            (self.load)(&mut registry);
            registry.entries
        })
    }
}

/// A quiet implementation for an exact string and up to two integer arguments.
/// It must decline before any observable effect if binding, diagnostics or a
/// different argument shape require the ordinary window handler.
pub type StringWindowFn = fn(&crate::RequestState, crate::StrRef<'_>, &[i64]) -> Option<Value>;

/// A lean function's name, with its body for a register window (see
/// [`Registry::read_in_place`]).
pub type InPlace = (&'static str, crate::WindowFn);

/// A quiet call with two exact string inputs and one writable reference.
/// Return None before changing PHP state when diagnostics or binding are
/// required. On success always overwrite the output, independently of
/// its previous contents. Compiled calls pass an empty cell. The handler
/// must not call user code.
pub type StringOutputFn = fn(
    &mut crate::RequestState,
    crate::StrRef<'_>,
    crate::StrRef<'_>,
    &std::cell::RefCell<Value>,
) -> Option<Value>;

/// A checked argument shape can select an async function's synchronous
/// implementation, or borrow the registers of a lean native directly.
#[derive(Clone, Copy)]
enum ArgumentHandler {
    Select(crate::Selector),
    Window(crate::WindowFn, Option<StringWindowFn>),
    Output(crate::WindowFn, StringOutputFn),
}

#[derive(Clone, Default)]
struct Registration {
    iconv_converter: Option<crate::IconvConverter>,
    /// Every native function, in registration order; a function's
    /// [`NativeId`](crate::NativeId) is its index here.
    functions: Vec<FunctionEntry>,
    /// The index of each function by lowercase name: PHP function names are
    /// case-insensitive. Used when a name is linked, not when a call runs.
    function_ids: NameTable<crate::NativeId>,
    /// The functions PHP runs in another way when a call is compiled with
    /// two plain arguments ([`Registry::two_argument_function`]): the
    /// ordinary function and the other one. A short list, scanned.
    two_arguments: Vec<(crate::NativeId, crate::NativeId)>,
    /// Only calls already holding a first-argument object need to check this
    /// table. Only `count()` and `sizeof()` are in it: a short list, scanned.
    object_handlers: Vec<(&'static str, crate::AsyncFn)>,
    sync_selectors: HashMap<&'static str, crate::Selector>,
    /// The same selectors by function number, next to `functions`, so that
    /// a call finds its function's selector without hashing the name.
    argument_handlers: Vec<Option<ArgumentHandler>>,
    /// The few functions whose callbacks can run on the VM's frame stack
    /// (`callback_loop`), by function number: a short list, scanned.
    callback_loops: Vec<(crate::NativeId, crate::CallbackLoopFn)>,
    extra_named_handlers: HashMap<&'static str, crate::SyncFn>,
    trace_redacted_argument_errors: HashSet<&'static str>,
    callback_frames: HashSet<&'static str>,
    function_modules: HashMap<&'static str, &'static str>,
    function_return_types: HashMap<&'static str, &'static str>,
    function_order: Vec<&'static str>,
    ini: crate::ini::Catalog,
    extensions: Vec<&'static str>,
    /// Modules whose version is not PHP's, by lowercase name.
    module_versions: HashMap<String, &'static str>,
    bundles: Vec<&'static str>,
    constants: HashMap<String, NativeConstant>,
    constant_order: Vec<String>,
    registering_module: Option<&'static str>,
    /// In registration order, which puts every parent before its children.
    classes: Vec<ClassEntry>,
    class_modules: HashMap<&'static str, &'static str>,
    /// How a fork of a snapshot gets each extension's request state.
    state_forks: HashMap<std::any::TypeId, crate::state::StateFork>,
    /// How a fork copies an open resource, by the resource's kind.
    resource_forks: HashMap<&'static str, ResourceFork>,
    resource_releases: HashMap<&'static str, ResourceReleaseFn>,
    /// Classes Phera ships written in PHP, by lowercase name: the file name
    /// their code reports and its source.
    bundled_classes: HashMap<String, BundledSource>,
}

/// PHP source that Phera ships for a class in its own namespace.
#[derive(Clone, Copy)]
pub struct BundledSource {
    /// The file name the code reports (`__FILE__`, traces).
    pub file: &'static str,
    pub source: &'static str,
}

/// Copies the data of an open resource of one kind for a fork of a
/// snapshot, or says why it cannot be copied (an open file, a socket).
pub type ResourceFork =
    fn(&dyn std::any::Any, &mut phera_value::Fork<'_>) -> Result<Box<dyn std::any::Any>, String>;

pub type ResourceReleaseFn = for<'a> fn(
    &'a mut dyn crate::Context,
    i64,
) -> crate::LocalFuture<'a, Result<(), crate::NativeError>>;

#[derive(Clone)]
struct NativeConstant {
    value: ConstantValue,
    module: &'static str,
    deprecated: Option<&'static str>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    /// An embedding can publish built-ins without registering them until first use.
    pub fn deferred(load: fn(&mut Self)) -> Self {
        Self {
            deferred: Some(Arc::new(DeferredRegistration {
                entries: OnceLock::new(),
                load,
            })),
            ..Self::default()
        }
    }

    fn entries(&self) -> &Registration {
        match &self.deferred {
            Some(deferred) => deferred.load(),
            None => &self.entries,
        }
    }

    fn entries_mut(&mut self) -> &mut Registration {
        if let Some(deferred) = self.deferred.take() {
            self.entries = deferred.load().clone();
        }
        &mut self.entries
    }

    pub fn set_iconv_converter(&mut self, converter: crate::IconvConverter) {
        self.entries_mut().iconv_converter = Some(converter);
    }

    pub fn iconv_converter(&self) -> Option<crate::IconvConverter> {
        self.entries().iconv_converter
    }

    /// Says how a fork of a snapshot gets the request state of type `T`
    /// (see [`crate::RequestState::fork`]). Every state type an extension
    /// stores must be registered, or a snapshot that holds it is refused.
    pub fn fork_state<T: 'static>(&mut self, fork: crate::state::StateFork) {
        self.entries_mut()
            .state_forks
            .insert(std::any::TypeId::of::<T>(), fork);
    }

    /// Ships a class written in PHP: when a script uses `name` and no class
    /// of that name is declared, the VM compiles `source` and runs it.
    pub fn bundled_class(&mut self, name: &str, source: BundledSource) {
        self.entries_mut()
            .bundled_classes
            .insert(name.to_ascii_lowercase(), source);
    }

    /// The PHP source of a bundled class, by lowercase name.
    pub fn bundled_source(&self, lowercase_name: &str) -> Option<BundledSource> {
        self.entries().bundled_classes.get(lowercase_name).copied()
    }

    /// All distinct bundled PHP sources shipped by this registry, sorted by file name.
    pub fn bundled_sources(&self) -> Vec<BundledSource> {
        let mut by_file: std::collections::BTreeMap<&'static str, BundledSource> =
            std::collections::BTreeMap::new();
        for &source in self.entries().bundled_classes.values() {
            by_file.entry(source.file).or_insert(source);
        }
        by_file.into_values().collect()
    }

    /// Says how a fork copies an open resource of this kind (`"stream"`).
    pub fn fork_resource(&mut self, kind: &'static str, fork: ResourceFork) {
        self.entries_mut().resource_forks.insert(kind, fork);
    }

    /// How a fork copies a resource of this kind, if it can.
    pub fn resource_fork(&self, kind: &str) -> Option<ResourceFork> {
        self.entries().resource_forks.get(kind).copied()
    }

    pub fn register_resource_release(&mut self, kind: &'static str, release: ResourceReleaseFn) {
        self.entries_mut().resource_releases.insert(kind, release);
    }

    pub fn resource_release(&self, kind: &str) -> Option<ResourceReleaseFn> {
        self.entries().resource_releases.get(kind).copied()
    }

    /// The registered forks of request state, by type.
    pub fn state_forks(&self) -> &HashMap<std::any::TypeId, crate::state::StateFork> {
        &self.entries().state_forks
    }

    /// Runs the extension's registration against this registry.
    pub fn load(&mut self, extension: &dyn crate::Extension) {
        let previous = std::mem::replace(
            &mut self.entries_mut().registering_module,
            extension.php_module(),
        );
        extension.register(self);
        self.entries_mut().registering_module = previous;
        self.entries_mut().bundles.push(extension.name());
        if let Some(module) = extension.php_module() {
            self.php_module(module);
            if let Some(version) = extension.module_version() {
                self.entries_mut()
                    .module_versions
                    .insert(module.to_ascii_lowercase(), version);
            }
        }
    }

    /// The version a module reports for itself, when it is not PHP's.
    pub fn module_version(&self, name: &str) -> Option<&'static str> {
        let entries = self.entries();
        entries
            .module_versions
            .get(&name.to_ascii_lowercase())
            .copied()
    }

    /// Engine-provided PHP modules can register without an extension crate.
    pub fn php_module(&mut self, name: &'static str) {
        let entries = self.entries_mut();
        if entries
            .extensions
            .iter()
            .any(|module| module.eq_ignore_ascii_case(name))
        {
            return;
        }
        entries.ini.register(name);
        entries.extensions.push(name);
    }

    /// Register SAPI settings without reporting them as a loaded extension.
    pub fn sapi_ini(&mut self, name: &str) {
        let entries = self.entries_mut();
        entries.ini.register(name);
    }

    /// Names and defaults for INI settings of modules loaded by this runtime.
    pub fn ini_entries(
        &self,
    ) -> impl Iterator<Item = (usize, &'static crate::ini::IniDefinition)> + '_ {
        let entries = self.entries();
        entries.ini.entries()
    }

    pub fn ini_entry(&self, name: &[u8]) -> Option<(usize, &'static crate::ini::IniDefinition)> {
        let entries = self.entries();
        entries.ini.get(name)
    }

    /// Register the effect of a setting already described by the PHP catalog.
    pub fn ini_update(&mut self, name: &'static str, update: crate::ini::IniUpdate) {
        let entries = self.entries_mut();
        entries.ini.update(name, update);
    }

    pub fn ini_hook(&self, name: &str) -> Option<crate::ini::IniUpdate> {
        let entries = self.entries();
        entries.ini.hook(name)
    }

    pub fn extensions(&self) -> impl Iterator<Item = &'static str> + '_ {
        let entries = self.entries();
        entries.extensions.iter().copied()
    }

    pub fn bundles(&self) -> impl Iterator<Item = &'static str> + '_ {
        let entries = self.entries();
        entries.bundles.iter().copied()
    }

    /// Panics on a duplicate name: extensions are linked at compile time, so a
    /// clash is a build bug, not something to recover from at runtime.
    pub fn function(&mut self, entry: FunctionEntry) {
        let entries = self.entries_mut();
        assert!(
            entries.function_ids.named(entry.name.as_bytes()).is_none(),
            "function {}() is already registered",
            entry.name
        );
        if let Some(module) = entries.registering_module {
            entries.function_modules.insert(entry.name, module);
        }
        if entry.calls_back() {
            entries.callback_frames.insert(entry.name);
        }
        entries.function_order.push(entry.name);
        let id = crate::NativeId(entries.functions.len() as u32);
        entries.function_ids.insert(entry.name, id);
        entries.functions.push(FunctionEntry { id, ..entry });
        let selector = entries.sync_selectors.get(entry.name).copied();
        entries
            .argument_handlers
            .push(selector.map(ArgumentHandler::Select));
    }

    /// Register the same lean implementation for bound values and a contiguous
    /// window of checked argument registers.
    pub fn window_function(&mut self, entry: FunctionEntry, body: crate::WindowFn) {
        self.register_window(entry, ArgumentHandler::Window(body, None));
    }

    /// Lets already registered lean functions read their arguments in the
    /// registers of the call: each body is the same implementation for a
    /// register window. A function with several parameters then needs no
    /// array of its own for them on every call.
    pub fn read_in_place(&mut self, functions: &[InPlace]) {
        let entries = self.entries_mut();
        for &(name, body) in functions {
            let id = entries.function_ids.named(name.as_bytes());
            let id = id.unwrap_or_else(|| panic!("function {name}() is not registered"));
            let slot = &mut entries.argument_handlers[id.0 as usize];
            assert!(slot.is_none(), "{name}() already has an argument handler");
            *slot = Some(ArgumentHandler::Window(body, None));
        }
    }

    /// Also accept borrowed string calls without constructing argument registers.
    pub fn string_window_function(
        &mut self,
        entry: FunctionEntry,
        body: crate::WindowFn,
        borrowed: StringWindowFn,
    ) {
        self.register_window(entry, ArgumentHandler::Window(body, Some(borrowed)));
    }

    /// Also accept two string inputs and an existing reference as output.
    pub fn string_output_function(
        &mut self,
        entry: FunctionEntry,
        body: crate::WindowFn,
        borrowed: StringOutputFn,
    ) {
        self.register_window(entry, ArgumentHandler::Output(body, borrowed));
    }

    #[inline]
    pub fn string_output_body(&self, id: crate::NativeId) -> Option<StringOutputFn> {
        match self.entries().argument_handlers.get(id.0 as usize)? {
            Some(ArgumentHandler::Output(_, body)) => Some(*body),
            _ => None,
        }
    }

    fn register_window(&mut self, entry: FunctionEntry, handler: ArgumentHandler) {
        self.function(entry);
        let entries = self.entries_mut();
        *entries
            .argument_handlers
            .last_mut()
            .expect("registered function") = Some(handler);
    }

    #[inline]
    pub fn string_window_body(&self, id: crate::NativeId) -> Option<StringWindowFn> {
        match self.entries().argument_handlers.get(id.0 as usize)? {
            Some(ArgumentHandler::Window(_, body)) => *body,
            _ => None,
        }
    }

    #[inline]
    pub fn window_body(&self, id: crate::NativeId) -> Option<crate::WindowFn> {
        match self.entries().argument_handlers.get(id.0 as usize)? {
            Some(ArgumentHandler::Window(body, _) | ArgumentHandler::Output(body, _)) => {
                Some(*body)
            }
            _ => None,
        }
    }

    /// Panics on a duplicate name, like [`Registry::function`].
    pub fn constant(&mut self, name: &str, value: impl Into<ConstantValue>) {
        self.register_constant(name, value.into(), None);
    }

    /// A retained PHP constant reports its stub deprecation only when read.
    pub fn deprecated_constant(&mut self, name: &str, value: impl Into<ConstantValue>) {
        use phera_source::deprecations::{ItemKind, kept_constant_notice};
        self.register_constant(
            name,
            value.into(),
            kept_constant_notice(ItemKind::Constant, name),
        );
    }

    fn register_constant(
        &mut self,
        name: &str,
        value: ConstantValue,
        deprecated: Option<&'static str>,
    ) {
        let entries = self.entries_mut();
        assert!(
            !entries.constants.contains_key(name),
            "constant {name} is already registered"
        );
        entries.constant_order.push(name.to_owned());
        entries.constants.insert(
            name.to_owned(),
            NativeConstant {
                value,
                module: entries.registering_module.unwrap_or("Core"),
                deprecated,
            },
        );
    }

    /// Panics on a duplicate name or an unregistered parent or interface:
    /// both are build bugs, like a duplicate function.
    pub fn class(&mut self, entry: ClassEntry) {
        assert!(
            self.get_class(entry.name).is_none(),
            "class {} is already registered",
            entry.name
        );
        for required in entry.parent.iter().chain(entry.interfaces) {
            assert!(
                self.get_class(required).is_some(),
                "class {} needs {required}, which is not registered before it",
                entry.name
            );
        }
        let entries = self.entries_mut();
        if let Some(module) = entries.registering_module {
            entries.class_modules.insert(entry.name, module);
        }
        entries.classes.push(entry);
    }

    /// Clear exception trace arguments when a native function rejects its parameter list.
    pub fn redact_argument_error_trace(&mut self, function: &'static str) {
        let entries = self.entries_mut();
        entries.trace_redacted_argument_errors.insert(function);
    }

    pub fn argument_error_trace_is_redacted(&self, function: &str) -> bool {
        let entries = self.entries();
        entries.trace_redacted_argument_errors.contains(function)
    }

    /// Registers a class implemented by a bundle on behalf of a PHP module.
    pub fn class_in_module(&mut self, module: &'static str, entry: ClassEntry) {
        self.class(entry);
        self.entries_mut().class_modules.insert(entry.name, module);
    }

    /// PHP extension name for a native class's canonical name.
    pub fn class_module(&self, name: &str) -> Option<&'static str> {
        let entries = self.entries();
        entries.class_modules.get(name).copied()
    }

    /// Class names ignore case, like function names.
    pub fn get_class(&self, name: &str) -> Option<&ClassEntry> {
        let entries = self.entries();
        entries
            .classes
            .iter()
            .find(|entry| entry.name.eq_ignore_ascii_case(name))
    }

    /// Every class, parents before children.
    pub fn classes(&self) -> impl Iterator<Item = &ClassEntry> {
        let entries = self.entries();
        entries.classes.iter()
    }

    /// PHP module owning a native function's canonical name.
    pub fn function_module(&self, name: &str) -> Option<&'static str> {
        let entries = self.entries();
        entries.function_modules.get(name).copied()
    }

    /// Describe the return type and PHP ownership without growing native call entries.
    pub fn describe_function(
        &mut self,
        name: &'static str,
        return_type: &'static str,
        module: Option<&'static str>,
    ) {
        let entries = self.entries_mut();
        entries.function_return_types.insert(name, return_type);
        if let Some(module) = module {
            entries.function_modules.insert(name, module);
        }
    }

    pub fn function_return_type(&self, name: &str) -> Option<&'static str> {
        let entries = self.entries();
        entries.function_return_types.get(name).copied()
    }

    pub fn get_function(&self, name: &str) -> Option<&FunctionEntry> {
        self.get_folded_function(name)
    }

    /// The number of the function `name`, in any case, whose hash is `hash`.
    #[inline]
    pub fn function_named(&self, hash: NameHash, name: &[u8]) -> Option<crate::NativeId> {
        self.entries().function_ids.get(hash, name)
    }

    /// [`Registry::get_function`] for a name already in lowercase.
    pub fn get_folded_function(&self, lowercase_name: &str) -> Option<&FunctionEntry> {
        let entries = self.entries();
        let id = entries.function_ids.named(lowercase_name.as_bytes())?;
        entries.functions.get(id.0 as usize)
    }

    /// The function a compiled call names: an ordinary name, or one that ends
    /// in [`phera_source::TWO_ARGUMENTS`]. A name that a script computes is never such a
    /// name, so those go to [`Registry::get_function`].
    pub fn get_called_function(&self, lowercase_name: &str) -> Option<&FunctionEntry> {
        let Some(name) = lowercase_name.strip_suffix(phera_source::TWO_ARGUMENTS) else {
            return self.get_folded_function(lowercase_name);
        };
        let ordinary = self.get_folded_function(name)?.id;
        let &(_, id) = self
            .entries()
            .two_arguments
            .iter()
            .find(|(of, _)| *of == ordinary)?;
        self.function_at(id)
    }

    /// The body a call `name($a, $b)` runs when both arguments are written
    /// out, for a function where PHP's own differs from the one that
    /// `name(...$arguments)` or `call_user_func('name', $a, $b)` runs.
    /// `entry` has the name of an ordinary function, registered before. It
    /// shares that function's name in traces, and nothing lists it.
    pub fn two_argument_function(&mut self, entry: FunctionEntry, selector: crate::Selector) {
        let ordinary = self
            .get_function(entry.name)
            .unwrap_or_else(|| panic!("function {}() is not registered", entry.name))
            .id;
        let entries = self.entries_mut();
        let id = crate::NativeId(entries.functions.len() as u32);
        entries.functions.push(FunctionEntry { id, ..entry });
        entries
            .argument_handlers
            .push(Some(ArgumentHandler::Select(selector)));
        entries.two_arguments.push((ordinary, id));
    }

    /// Every [`Registry::two_argument_function`].
    pub fn two_argument_functions(&self) -> impl Iterator<Item = &FunctionEntry> {
        let entries = self.entries();
        entries
            .two_arguments
            .iter()
            .filter_map(|(_, id)| entries.functions.get(id.0 as usize))
    }

    /// The function with this number.
    #[inline]
    pub fn function_at(&self, id: crate::NativeId) -> Option<&FunctionEntry> {
        self.entries().functions.get(id.0 as usize)
    }

    pub fn get_constant(&self, name: &str) -> Option<&ConstantValue> {
        let entries = self.entries();
        entries.constants.get(name).map(|constant| &constant.value)
    }

    /// `constant('PHP_VERSION')` may be folded. A deprecated constant still
    /// needs a runtime access so it can raise its diagnostic.
    pub fn persistent_constant(&self, name: &str) -> Option<ConstantValue> {
        let entries = self.entries();
        let constant = entries.constants.get(name)?;
        constant.deprecated.is_none().then_some(constant.value)
    }

    /// Keep a synchronous implementation for other arguments, such as count($array).
    pub fn function_with_object_handler(&mut self, entry: FunctionEntry, callback: crate::AsyncFn) {
        self.function(entry);
        self.entries_mut()
            .object_handlers
            .push((entry.name, callback));
    }

    /// The first argument is already bound and checked when the VM selects this handler.
    pub fn object_handler(&self, name: &str) -> Option<crate::AsyncFn> {
        let entries = self.entries();
        entries
            .object_handlers
            .iter()
            .find_map(|&(function, handler)| (function == name).then_some(handler))
    }

    /// An async function that calls PHP back once per item, with the same
    /// built-in written as a [`crate::CallbackLoop`]: the VM runs that one
    /// when it can enter the callbacks on its own frame stack.
    pub fn function_with_callback_loop(
        &mut self,
        entry: FunctionEntry,
        start: crate::CallbackLoopFn,
    ) {
        self.function(entry);
        let entries = self.entries_mut();
        let id = crate::NativeId(entries.functions.len() as u32 - 1);
        entries.callback_loops.push((id, start));
        entries.callback_frames.insert(entry.name);
    }

    /// The callback loop of the function numbered `id`, if it has one.
    pub fn callback_loop(&self, id: crate::NativeId) -> Option<crate::CallbackLoopFn> {
        let entries = self.entries();
        entries
            .callback_loops
            .iter()
            .find_map(|&(loop_id, start)| (loop_id == id).then_some(start))
    }

    /// An async function can select a synchronous handler for an exact shape.
    pub fn register_sync_selector(&mut self, name: &'static str, selector: crate::SyncSelector) {
        self.register_selector(name, crate::Selector::Full(selector));
    }

    /// [`Registry::register_sync_selector`] for a body that needs only a
    /// [`crate::NativeEnv`], which the interpreter loop can run itself.
    pub fn register_lean_selector(&mut self, name: &'static str, selector: crate::LeanSelector) {
        self.register_selector(name, crate::Selector::Lean(selector));
    }

    /// Try a quiet operation in the interpreter, preserving the existing
    /// full-context selector for shapes it declines.
    pub fn register_quiet(
        &mut self,
        name: &'static str,
        handler: fn(&mut dyn crate::MethodEnv, &[Option<Value>]) -> Option<Value>,
    ) {
        let fallback = match self.sync_selector(name) {
            Some(crate::Selector::Full(selector)) => Some(selector),
            None => None,
            _ => panic!("duplicate selector for {name}"),
        };
        self.register_selector(name, crate::Selector::Quiet(handler, fallback));
    }

    fn register_selector(&mut self, name: &'static str, selector: crate::Selector) {
        let entries = self.entries_mut();
        entries.sync_selectors.insert(name, selector);
        if let Some(id) = entries.function_ids.named(name.as_bytes())
            && let Some(slot) = entries.argument_handlers.get_mut(id.0 as usize)
            && !matches!(
                slot,
                Some(ArgumentHandler::Window(..) | ArgumentHandler::Output(..))
            )
        {
            *slot = Some(ArgumentHandler::Select(selector));
        }
    }

    pub fn sync_selector(&self, name: &str) -> Option<crate::Selector> {
        let entries = self.entries();
        entries.sync_selectors.get(name).copied()
    }

    /// [`Registry::sync_selector`] of the function numbered `id`.
    #[inline]
    pub fn sync_selector_at(&self, id: crate::NativeId) -> Option<crate::Selector> {
        let entries = self.entries();
        let index = id.0 as usize;
        match entries.argument_handlers.get(index)? {
            Some(ArgumentHandler::Select(selector)) => Some(*selector),
            // Preserve explicit selector registrations on window handlers.
            // Lean calls already have their body and do not query this path.
            Some(ArgumentHandler::Window(..) | ArgumentHandler::Output(..)) => entries
                .sync_selectors
                .get(entries.functions[index].name)
                .copied(),
            None => None,
        }
    }

    /// Provide an alternate body when a native variadic call supplies extra names.
    pub fn function_with_extra_named_handler(
        &mut self,
        entry: FunctionEntry,
        handler: crate::SyncFn,
    ) {
        self.function(entry);
        self.register_extra_named_handler(entry.name, handler);
    }

    /// Attach the extra-name handler independently of the function's frame policy.
    pub fn register_extra_named_handler(&mut self, name: &'static str, handler: crate::SyncFn) {
        self.entries_mut()
            .extra_named_handlers
            .insert(name, handler);
    }

    pub fn extra_named_handler(&self, name: &str) -> Option<crate::SyncFn> {
        let entries = self.entries();
        entries.extra_named_handlers.get(name).copied()
    }

    /// Register an async function whose PHP callbacks run through an internal stack frame.
    pub fn function_with_callback_frame(
        &mut self,
        name: &'static str,
        params: &'static [crate::Param],
        handler: crate::AsyncFn,
    ) {
        self.function_with_native_frame(FunctionEntry::asynchronous(name, params, handler));
    }

    /// Keep this function in PHP exception traces when its async body throws or calls PHP.
    pub fn function_with_native_frame(&mut self, entry: FunctionEntry) {
        self.function(entry);
        self.entries_mut().callback_frames.insert(entry.name);
    }

    pub fn has_callback_frame(&self, name: &str) -> bool {
        let entries = self.entries();
        entries.callback_frames.contains(name)
    }

    pub fn functions(&self) -> impl Iterator<Item = &FunctionEntry> {
        let entries = self.entries();
        entries
            .function_order
            .iter()
            .filter_map(|name| self.get_function(name))
    }

    pub fn constants(&self) -> impl Iterator<Item = (&str, &ConstantValue)> {
        let entries = self.entries();
        entries
            .constants
            .iter()
            .map(|(name, constant)| (name.as_str(), &constant.value))
    }

    pub fn constant_names(&self) -> impl Iterator<Item = (&str, &'static str)> {
        let entries = self.entries();
        entries.constant_order.iter().filter_map(|name| {
            entries
                .constants
                .get(name)
                .map(|constant| (name.as_str(), constant.module))
        })
    }

    /// Every constant with its value and deprecation note, in registration
    /// order (the order is deterministic, so callers need not sort).
    pub fn constant_entries_in_order(
        &self,
    ) -> impl Iterator<Item = (&str, &ConstantValue, Option<&'static str>)> {
        let entries = self.entries();
        entries.constant_order.iter().filter_map(|name| {
            entries
                .constants
                .get(name)
                .map(|constant| (name.as_str(), &constant.value, constant.deprecated))
        })
    }

    pub fn constant_entries(
        &self,
    ) -> impl Iterator<Item = (&str, &ConstantValue, Option<&'static str>)> {
        let entries = self.entries();
        entries
            .constants
            .iter()
            .map(|(name, constant)| (name.as_str(), &constant.value, constant.deprecated))
    }
}

/// A PHP function or class name in lowercase, the form name lookups use
/// (PHP's names are case-insensitive). Most names are written in
/// lowercase already, and are given back as they are, without a copy.
pub fn folded_name(name: &str) -> std::borrow::Cow<'_, str> {
    if name.bytes().any(|byte| byte.is_ascii_uppercase()) {
        std::borrow::Cow::Owned(name.to_ascii_lowercase())
    } else {
        std::borrow::Cow::Borrowed(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TestContext;
    use crate::{Context, Extension, NativeFn, NativeResult, Param, ParamType};

    struct Demo;

    fn demo_answer(_: &mut dyn Context, _: &[Value]) -> NativeResult {
        Ok(Value::Int(42))
    }

    impl Extension for Demo {
        fn name(&self) -> &'static str {
            "demo"
        }

        fn register(&self, registry: &mut Registry) {
            const PARAMS: &[Param] = &[
                Param::new("a", ParamType::Int),
                Param::new("b", ParamType::Int).optional(),
            ];
            registry.function(FunctionEntry::sync("demo_answer", PARAMS, demo_answer));
            registry.constant("DEMO_VERSION", "1.0");
        }
    }

    #[test]
    fn loads_extension_functions_and_constants() {
        let mut registry = Registry::new();
        registry.load(&Demo);

        let entry = registry.get_function("DEMO_Answer").unwrap();
        assert_eq!((entry.min_args(), entry.max_args()), (1, Some(2)));
        let NativeFn::Sync(answer) = entry.handler else {
            panic!("expected a sync function");
        };
        let result = answer(&mut TestContext::default(), &[]).unwrap();
        assert_eq!(result, Value::Int(42));

        assert_eq!(
            registry.get_constant("DEMO_VERSION"),
            Some(&ConstantValue::String("1.0"))
        );
        assert_eq!(registry.get_constant("demo_version"), None);
    }

    #[test]
    fn deferred_registration_is_shared_until_a_clone_is_modified() {
        use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

        static REGISTRATIONS: AtomicUsize = AtomicUsize::new(0);
        let registry = Registry::deferred(|registry| {
            REGISTRATIONS.fetch_add(1, Relaxed);
            registry.load(&Demo);
        });
        let mut modified = registry.clone();

        assert_eq!(REGISTRATIONS.load(Relaxed), 0);
        assert!(registry.get_function("DEMO_ANSWER").is_some());
        modified.constant("EXTRA", 7);
        assert_eq!(REGISTRATIONS.load(Relaxed), 1);
        assert_eq!(modified.get_constant("EXTRA"), Some(&ConstantValue::Int(7)));
        assert_eq!(registry.get_constant("EXTRA"), None);
    }

    #[test]
    #[should_panic(expected = "already registered")]
    fn rejects_duplicate_functions() {
        let mut registry = Registry::new();
        registry.load(&Demo);
        registry.load(&Demo);
    }
}
