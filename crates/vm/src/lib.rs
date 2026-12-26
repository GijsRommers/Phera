//! Request-local async interpreter. PHP calls push detachable heap frames.

use std::{pin::pin, rc::Rc, sync::Arc};

use phera_bytecode::{CompiledUnit, Reg};
use phera_extension_api::{Registry, RequestState};
use phera_value::{PhpArray, Value};

pub use native_functions::{native_class_constant, native_function, native_parameters};
pub use native_tables::NativeTables;
pub use snapshot::WarmupSink;
pub use snapshot::{BootOutcome, Snapshot, SnapshotMode};

use crate::calls::frame::{Frame, FrameView};
use crate::path::AccessPath;

/// Compiler invariant failures are PHP errors. Keep literal construction here:
/// formatting a dynamic detail changed code generation enough to miss the speed gate.
macro_rules! internal_error {
    ($detail:literal) => {
        phera_extension_api::NativeError::error(concat!("Phera internal error: ", $detail))
    };
}

mod access_mode;
pub mod aot2;
mod array_map;
mod array_slots;
mod arrays;
mod attribute_diagnostics;
mod autoload;
mod builtin_calls;
mod builtin_guards;
mod bundled_classes;
mod callable_classes;
mod callable_introspection;
mod callables;
mod callback_errors;
mod calls;
mod class_alias;
mod class_constants;
mod class_function;
mod class_intrinsics;
mod class_listings;
mod class_member_queries;
mod class_queries;
mod class_relation_queries;
mod class_types;
mod classes;
mod closure_binding;
mod closure_cycles;
mod closure_drop;
mod closure_dump;
mod closure_equality;
mod closure_initializers;
mod closure_methods;
#[cfg(test)]
mod closure_tests;
mod closure_types;
mod closures;
mod code_table;
mod column_properties;
mod compile_failures;
mod constant_listings;
mod constant_table;
mod constants;
mod context;
mod control_flow;
mod cycles;
mod debug_info;
mod debugger;
mod declaration_diagnostics;
mod default_autoload;
mod deferred_stores;
#[cfg(test)]
mod destructor_tests;
mod destructors;
mod diagnostic_output;
mod diagnostic_reporter;
mod diagnostics;
mod dimension_instructions;
mod dimensions;
mod dispatch;
mod dynamic_variables;
mod element_writes;
mod error_handler_signatures;
mod error_handlers;
mod error_traces;
mod error_values;
mod errors;
mod eval;
mod exception_rendering;
#[cfg(test)]
mod exception_tests;
mod exception_traces;
mod exception_unwind;
mod exceptions;
mod execution_time;
mod extract;
mod failed_construction;
mod failed_updates;
mod fast;
mod fast_tier;
mod fast_values;
mod fibers;
mod finally;
mod function_facts;
mod function_introspection;
mod function_table;
mod generators;
mod global_instructions;
mod global_paths;
mod globals;
mod handler_installation;
mod hooked_property_iteration;
mod hooked_property_views;
mod include_lookup;
mod include_scope;
mod include_state;
mod includes;
mod ini;
mod initializer_tasks;
mod initializers;
mod inline_stack;
mod instructions;
mod integer_arithmetic;
mod internal_iterator;
mod interpreter;
mod intrinsic_calls;
mod intrinsics;
mod word_type;

/// Whether the engine supplies a function independently of extension registration.
pub fn is_intrinsic_function(name: &str) -> bool {
    intrinsics::Intrinsic::resolve(name).is_some()
}

/// Whether calls of `name`, a function of the engine or a built-in without a
/// synchronous body, may pass their arguments by position in the caller's
/// registers. The interpreter loop runs `array_map` and its like from there
/// (`calls::native_loop_starts`); the others need a prepared call. `name` is
/// in lowercase.
pub fn loop_takes_direct_calls(name: &str) -> bool {
    calls::native_loop_starts::takes_direct_calls(name)
}

/// Whether `PHERA_INSTRUCTION_COUNT` asks for the count of executed
/// instructions, which `phera run` prints at the end. Read once per process.
pub fn instruction_count_requested() -> bool {
    static REQUESTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *REQUESTED.get_or_init(|| std::env::var_os("PHERA_INSTRUCTION_COUNT").is_some())
}
pub mod hot_profile;
mod iteration;
mod iterator_instructions;
mod iterator_objects;
mod iterators;
mod last_error;
mod lazy_continuation;
mod lazy_defaults;
mod lazy_objects;
mod lazy_property_access;
mod locals;
mod magic_method;
mod magic_mutations;
mod magic_path_instructions;
mod magic_places;
mod magic_properties;
mod magic_property_write;
mod magic_references;
pub mod native_aot;
mod native_diagnostics;
mod native_functions;
mod native_property_views;
mod native_tables;
mod object_comparison;
mod object_iteration;
mod object_operators;
mod operators;
mod ops;
mod output;
mod output_buffer;
mod path;
mod path_dimensions;
mod path_instructions;
mod path_update;
mod place_mutation;
mod places;
mod properties;
mod property_hook_continuation;
mod property_hook_sites;
mod property_mutation;
mod property_plans;
mod property_set_visibility;
mod property_sites;
mod property_storage;
mod property_strings;
mod property_targets;
mod recursion_memory;
mod reference_holders;
mod references;
mod reflection;
mod request_callbacks;
mod request_end;
mod row_objects;
mod scope_intrinsics;
mod sensitive_parameters;
mod serialization;
mod settled;
mod snapshot;
mod spl_autoload;
mod static_places;
mod static_variables;
mod string_comparison;
mod string_offsets;
mod stringable;
mod synchronous_intrinsics;
mod traversable_foreach;
mod traversable_unpack;
mod traversal;
mod trigger_errors;
mod typed_increment;
mod typed_references;
mod types;
mod unit_caches;
mod unpacking;
mod unsupported_items;
mod web_output;
mod websocket;
mod worker_code;

pub use debugger::{DebugConfig, DebugTimeLimit, Start as DebugStart};

pub use include_lookup::{
    CodeLoadError, CodeLoader, IncludeCachePolicy, IncludeLoad, IncludeLookup, RelativeInclude,
    StreamInclude,
};
pub use web_output::{WebOutput, WebOutputFactory};

/// Receives each PHP output write while Vm also retains its output buffer.
pub trait OutputSink {
    fn write(&mut self, bytes: &[u8]);
    fn flush(&mut self) {}
}

impl OutputSink for Vec<u8> {
    fn write(&mut self, bytes: &[u8]) {
        self.extend_from_slice(bytes)
    }
}

/// Default limit permits 200,000-deep PHP recursion without consuming Rust stack.
pub const DEFAULT_FRAME_LIMIT: usize = 250_000;

/// One request interpreter; PHP calls use heap frames rather than Rust recursion.
pub struct Vm {
    classes: classes::ClassTable,
    /// The class table's id pool, held here as well so that the
    /// interpreter loop can read it while it borrows the class table.
    object_ids: Rc<phera_value::ObjectIds>,
    enum_cases: classes::enums::EnumCases,
    native_callback_sites: Vec<error_traces::NativeCallbackSite>,
    debug_objects: Vec<u32>,
    /// The callable being resolved is a callback, not a call written `$f()`.
    resolving_callback: bool,
    property_guards: Vec<magic_properties::PropertyGuard>,
    unset_typed_properties: foldhash::HashMap<u32, magic_properties::UnsetProperties>,
    closure_captures: Vec<closures::PendingCapture>,
    /// Pure defaults retain lexical class scope while running outside a method frame.
    initializer_scope: Option<String>,
    initializer_class: Option<initializers::InitializerClass>,
    argument_origin: calls::callback_binding::ArgumentOrigin,
    native_called_class: Option<std::rc::Rc<classes::Class>>,
    pending_dimension: Option<dimensions::DimensionPath>,
    returned_hook: Option<property_hook_continuation::ReturnedHook>,
    native_view_depth: Option<usize>,
    prelinked_classes: Rc<foldhash::HashSet<(usize, usize)>>,
    function_table: function_table::FunctionTable,
    /// Every loaded file and function of the request, by number.
    code: code_table::CodeTable,
    /// Static properties and evaluated class constants of this request.
    class_states: classes::class_state::ClassStates,
    globals: globals::Globals,
    extension_values: foldhash::HashMap<&'static str, Value>,
    static_variables: static_variables::StaticVariables,
    diagnostic_reporter: diagnostic_reporter::DiagnosticReporter,
    diagnostic_location: Option<diagnostics::SourceLocation>,
    include_state: include_state::IncludeState,
    call_stack: calls::call_stack::CallStack,
    /// Only entered finally subroutines allocate continuation storage.
    finally_stack: Vec<finally::SavedFinally>,
    aot2: aot2::Aot2State,
    generator_suspension: Option<generators::Suspension>,
    generator_traces: Vec<generators::trace::Site>,
    generator_releases: Option<std::rc::Rc<generators::cleanup::Releases>>,
    draining_generators: bool,
    closing_generator: Option<usize>,
    /// Number of dispatched instructions, for reproducible benchmark reports.
    /// Counted only while [`Vm::count_instructions`] is set.
    pub executed_instructions: u64,
    /// Whether the interpreter loop counts the instructions it runs into
    /// `executed_instructions`. Off by default, so that the loop does not
    /// pay for a counter per instruction; `PHERA_INSTRUCTION_COUNT` turns it
    /// on (see [`instruction_count_requested`]).
    pub count_instructions: bool,
    registry: Arc<Registry>,
    /// All PHP output emitted during this request.
    pub output: Vec<u8>,
    output_writer: output::Output,
    request_callbacks: request_callbacks::RequestCallbacks,
    registers: calls::registers::Registers,
    fast_stack: Option<Box<fast_tier::FastStack>>,
    constants: constant_table::ConstantTable,
    /// PHP call depth limit, independent of the native Rust stack.
    pub frame_limit: usize,
    /// The next PHP function that native code calls is nested too deep
    /// (`Context::nested_call`).
    refuse_next_call: bool,
    /// The parameter whose argument is bound now, for the line of its error.
    bound_parameter: u32,
    status: i32,
    error_handlers: error_handlers::ErrorHandlers,
    /// Whether output or a diagnostic needs to invoke a PHP callback.
    pending_callbacks: bool,
    failed_native: Option<error_traces::NativeTrace>,
    /// The arguments of a native call that missed a class, kept by the miss
    /// for its second call (see `calls::native_retries`).
    missed_native: Option<Vec<Value>>,
    /// What extensions remember during this request (response headers, ...).
    state: RequestState,
    reflection_cache: Option<Rc<reflection::ReflectionCache>>,
    property_references: std::rc::Rc<std::cell::RefCell<reference_holders::ReferenceHolders>>,
    autoload: autoload::Autoloaders,
    request_end: request_end::RequestEnd,
    cycles: cycles::CycleCollector,
    ini_overrides: ini::IniOverrides,
    execution_time: Rc<execution_time::ExecutionTime>,
    active_fiber: Option<Box<fibers::Active>>,
    fiber_bailout: bool,
    suspended_fibers: fibers::SuspendedFibers,
    debugger: Option<Box<debugger::Session>>,
    debug_evaluating: bool,
    websocket_sink: Option<Arc<dyn phera_extension_api::websocket::WebSocketSink>>,
    websocket_resolver: Option<Value>,
    websocket_is_event: bool,
    /// When this VM was forked from a snapshot, allows clean teardown to
    /// return its unmodified `CodeTable` and `ClassTable::local` back to the
    /// snapshot's recycle pool.
    code_recycle: Option<snapshot::CodeRecycle>,
    /// What `Phera\snapshot()` does here, and the state it kept. The last
    /// field: its drop looks whether everything above has let go of the
    /// objects that the next request is to use.
    snapshot: snapshot::SnapshotState,
}

impl Vm {
    /// Returns unmodified snapshot-shared tables (`CodeTable`,
    /// `ClassTable::local`) back to the originating snapshot's recycle pool
    /// before this VM is dropped. Safe to call on any VM (no-op for classic
    /// runs or forks that loaded/declared new symbols).
    pub fn recycle(&mut self) {
        if let Some(recycle) = self.code_recycle.take() {
            recycle.try_return(&mut self.code, &mut self.classes, &self.function_table);
        }
    }
}

impl Vm {
    /// Create isolated request state from an immutable native registry.
    pub fn new(registry: Arc<Registry>) -> Self {
        Self::with_native_tables(&NativeTables::new(registry))
    }

    /// Expose the debugger's PHP function and startup directives.
    pub fn register_debugger(registry: &mut Registry) {
        debugger::php_api::register(registry);
    }

    /// Register VM-owned fiber classes after Core and Reflection.
    pub fn register_fiber_classes(registry: &mut Registry) {
        fibers::register(registry);
    }

    /// Start a fresh request sharing the worker's built-in definitions.
    pub fn with_native_tables(native: &NativeTables) -> Self {
        let classes = classes::ClassTable::new(native.classes.clone(), native.linked.clone());
        let object_ids = classes.ids_handle();
        Self {
            enum_cases: classes::enums::EnumCases::default(),
            object_ids,
            classes,
            request_end: Default::default(),
            cycles: Default::default(),
            autoload: Default::default(),
            ini_overrides: Default::default(),
            execution_time: Default::default(),
            active_fiber: None,
            fiber_bailout: false,
            suspended_fibers: Default::default(),
            snapshot: Default::default(),
            debugger: None,
            debug_evaluating: false,
            websocket_sink: None,
            websocket_resolver: None,
            websocket_is_event: false,
            code_recycle: None,
            native_callback_sites: Vec::new(),
            debug_objects: Vec::new(),
            resolving_callback: false,
            property_guards: Vec::new(),
            unset_typed_properties: Default::default(),
            property_references: Default::default(),
            closure_captures: Vec::new(),
            initializer_scope: None,
            initializer_class: None,
            argument_origin: calls::callback_binding::ArgumentOrigin::Php,
            native_called_class: None,
            pending_dimension: None,
            returned_hook: None,
            native_view_depth: None,
            prelinked_classes: Default::default(),
            function_table: function_table::FunctionTable::new(),
            code: code_table::CodeTable::for_worker(&native.code),
            class_states: classes::class_state::ClassStates::for_worker(&native.slots),
            globals: globals::Globals::new(),
            extension_values: Default::default(),
            static_variables: static_variables::StaticVariables::new(),
            diagnostic_reporter: diagnostic_reporter::DiagnosticReporter::new(),
            diagnostic_location: None,
            include_state: include_state::IncludeState::new(),
            call_stack: calls::call_stack::CallStack::new(),
            finally_stack: Vec::new(),
            aot2: Default::default(),
            generator_suspension: None,
            generator_traces: Vec::new(),
            generator_releases: None,
            draining_generators: false,
            closing_generator: None,
            executed_instructions: 0,
            count_instructions: instruction_count_requested(),
            registry: native.registry.clone(),
            output: vec![],
            output_writer: output::Output::new(),
            request_callbacks: Default::default(),
            registers: calls::registers::Registers::new(),
            fast_stack: None,
            constants: constant_table::ConstantTable::new(native.constants.clone()),
            frame_limit: DEFAULT_FRAME_LIMIT,
            refuse_next_call: false,
            bound_parameter: 0,
            status: 0,
            error_handlers: error_handlers::ErrorHandlers::default(),
            pending_callbacks: false,
            failed_native: None,
            missed_native: None,
            state: RequestState::default(),
            reflection_cache: None,
        }
    }

    pub fn set_loader(&mut self, loader: Arc<dyn CodeLoader>) {
        self.set_local_loader(Rc::new(loader))
    }

    /// Attaches an AOT-compiled native Rust function registry to this VM.
    /// Matching units loaded into `CodeTable` will dispatch directly into
    /// their compiled bodies.
    pub fn set_native_registry(&mut self, registry: Arc<native_aot::NativeAotRegistry>) {
        self.code.set_native_registry(registry);
    }

    /// Returns the attached native AOT registry, if any.
    pub fn native_registry(&self) -> Option<&Arc<native_aot::NativeAotRegistry>> {
        self.code.native_registry()
    }

    /// A worker-local loader stays on the same thread as the VM.
    pub fn set_local_loader(&mut self, loader: Rc<dyn CodeLoader>) {
        self.include_state.set_loader(loader)
    }

    /// The startup policy also governs the script that begins a web request.
    pub fn include_cache_policy(&self) -> IncludeCachePolicy {
        self.include_state.policy
    }

    pub fn set_sink(&mut self, sink: Box<dyn OutputSink>) {
        self.output_writer.set_sink(sink)
    }

    /// Defines a request-local constant, such as a CLI stream.
    pub fn set_constant(&mut self, name: &str, value: Value) {
        self.constants.insert(name.to_owned(), value, None, None);
    }

    /// Defines a global variable before the script starts, such as a
    /// superglobal the runtime fills from the request.
    pub fn set_global(&mut self, name: &str, value: Value) {
        self.publish_global(name.into(), value);
    }

    /// The value of a global variable (seen through a reference), such as
    /// a superglobal the script may have changed.
    pub fn global(&self, name: &str) -> Option<Value> {
        self.globals.get(name).map(|value| value.deref().clone())
    }

    /// The extensions' per-request state, for the runtime to read once the
    /// script has finished.
    pub fn state_mut(&mut self) -> &mut RequestState {
        &mut self.state
    }

    /// Expose command-line arguments as PHP argv and argc globals.
    pub fn set_args(&mut self, arguments: &[String]) {
        let mut array = PhpArray::new();
        for argument in arguments {
            let _ = array.push(Value::from(argument.clone()));
        }
        self.globals
            .insert("argv".into(), Value::Array(Rc::new(array)));
        self.globals
            .insert("argc".into(), Value::Int(arguments.len() as i64));
    }

    /// Run a compiled top-level function on the request heap stack and report its exit status.
    pub async fn run(&mut self, unit: Arc<CompiledUnit>) -> i32 {
        let memory = self.call_stack.memory.budget();
        self.execution_time
            .clone()
            .track(memory, pin!(self.run_request(unit)))
            .await
    }

    /// Runs a request handler call with this VM's `memory_limit` budget active.
    pub fn memory_budget(&self) -> Rc<std::cell::Cell<phera_value::memory::BudgetSnapshot>> {
        self.call_stack.memory.budget()
    }

    /// Runs `future` with the given `memory_limit` budget active on the current thread.
    pub async fn with_memory_budget<T>(
        memory: Rc<std::cell::Cell<phera_value::memory::BudgetSnapshot>>,
        future: impl std::future::Future<Output = T>,
    ) -> T {
        let mut future = std::pin::pin!(future);
        std::future::poll_fn(|context| {
            let _guard = phera_value::memory::ActiveGuard::enter(memory.clone());
            future.as_mut().poll(context)
        })
        .await
    }

    /// Whether this VM ended with a `memory_limit` fatal error.
    pub fn memory_exhausted(&self) -> bool {
        self.call_stack.memory.was_exhausted()
    }

    pub(crate) fn load_entry_unit(
        &mut self,
        unit: &Arc<CompiledUnit>,
    ) -> Result<(), phera_extension_api::NativeError> {
        let main = self.code.load(unit);
        for id in &unit.hoisted {
            if let Some(function) = unit.functions.get(id.index()) {
                let index = self.code.declared(main, id.index());
                self.function_table
                    .insert(function.name.to_ascii_lowercase(), index);
            }
        }
        self.include_state.record_entry(main, unit.file.clone());
        let registers = unit.main.registers as usize;
        self.registers.grow_to(registers);
        self.push_php_frame(Frame::new(main, 0, None));
        for (index, name) in unit.main.locals.iter().enumerate() {
            if let Some(name) = unit.names.get(name.index()) {
                self.globals.declare(name);
                self.registers.one_mut(index)[0] = self.globals.take(name);
            }
        }
        self.publish_declaration_warnings(unit);
        self.hoist_classes(unit, main)
    }

    async fn run_request(&mut self, unit: Arc<CompiledUnit>) -> i32 {
        if let Err(error) = self.load_entry_unit(&unit) {
            self.unwind(error);
            return self.end_script(request_end::ScriptEnd::Fatal).await;
        }
        self.run_script_body().await
    }

    /// Runs the script from where its frames are to its end, then ends the
    /// request. A fork of a snapshot starts here (see `crate::snapshot`).
    async fn run_script_body(&mut self) -> i32 {
        let end = match self.interpret(0).await {
            Ok(_) => request_end::ScriptEnd::Destructible,
            // A boot run stopped at `Phera\snapshot()`: its state is kept,
            // and nothing more of it runs.
            Err(_) if self.snapshot.taken.is_some() => return self.status,
            Err(error) => {
                let mut error = self.materialize_error(error);
                // The frames the error left released their variables;
                // PHP runs those destructors before it reports the error.
                if let Err(failure) = self.run_destructors().await {
                    error = self.materialize_error(failure);
                }
                let end = request_end::ScriptEnd::of(&error);
                self.report_uncaught(error).await;
                end
            }
        };
        self.end_script(end).await
    }

    /// Output, shutdown functions, destructors and headers at the end.
    async fn end_script(&mut self, end: request_end::ScriptEnd) -> i32 {
        if self.output_pending()
            && let Err(error) = self.drain_output().await
        {
            self.unwind(error);
        }
        self.finish_request(end).await;
        self.finish_request_headers().await;
        self.finish_resource_finalizers().await;
        if self.debugger.is_some() {
            Box::pin(self.finish_debugger()).await;
        }
        self.complete_streamed_response().await;
        self.status
    }

    /// The running frame, with its code and side-table entry.
    #[inline]
    fn current(&self) -> Option<FrameView<'_>> {
        let depth = self.call_stack.depth().checked_sub(1)?;
        self.frame_at(depth)
    }

    /// The frame at `depth`, with its code and side-table entry.
    fn frame_at(&self, depth: usize) -> Option<FrameView<'_>> {
        Some(FrameView {
            frame: *self.call_stack.at(depth)?,
            code: &self.code,
            extras: self.call_stack.extras(depth),
            called: self.call_stack.called(depth),
            registers: &self.registers,
            classes: &self.classes,
        })
    }

    /// Every frame, from the script's top-level code to the running one.
    fn frames(&self) -> impl DoubleEndedIterator<Item = FrameView<'_>> + ExactSizeIterator {
        let (code, stack) = (&self.code, &self.call_stack);
        let (registers, classes) = (&self.registers, &self.classes);
        stack
            .frames()
            .iter()
            .enumerate()
            .map(move |(depth, frame)| FrameView {
                frame: *frame,
                code,
                extras: stack.extras(depth),
                called: stack.called(depth),
                registers,
                classes,
            })
    }

    /// Read an operator operand without creating another PHP value owner.
    #[inline]
    fn operand(&self, register: Reg) -> calls::registers::OperandRef<'_> {
        let operand = self
            .current()
            .and_then(|frame| frame.slots(&self.registers).get(register.index()));
        calls::registers::Operand::deref_or_null(operand)
    }

    #[inline]
    fn get(&self, register: Reg) -> Value {
        self.current()
            .map(|frame| frame.get(&self.registers, register))
            .unwrap_or_default()
    }

    /// A register of the running frame, for writing.
    #[inline]
    fn current_slot_mut(&mut self, register: Reg) -> Option<&mut Option<Value>> {
        let frame = self.current()?;
        let (base, count) = (frame.base(), frame.count());
        if register.index() >= count {
            return None;
        }
        self.registers.slot_mut_at(base + register.index())
    }

    #[inline]
    fn set(&mut self, register: Reg, value: Value) {
        if let Some(frame) = self.current() {
            let (base, count) = (frame.base(), frame.count());
            if register.index() < count {
                self.registers.put(base + register.index(), value);
            }
        }
    }
}
