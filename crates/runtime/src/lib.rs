//! Ties the pieces together: loads the extensions, compiles files through a
//! shared cache, and runs each script or web request in a VM of its own.
//!
//! A [`Runtime`] is cheap to clone and safe to share between threads. Every
//! worker thread holds a clone; all clones use the same extension registry
//! and the same compiled code.

pub mod adapters;
mod boot;
mod boot_changes;
mod cache;
mod constant_calls;
mod debugger;
mod environment;
mod error;
#[cfg(test)]
mod extension_introspection_tests;
mod http;
mod http_client;
mod http_server;
pub mod image;
#[cfg(test)]
mod ini_tests;
mod log;
#[cfg(test)]
mod native_parameter_tests;
mod native_registry;
#[cfg(test)]
mod native_trace_tests;
mod platform;
mod prefix;
mod preload;
#[cfg(test)]
mod process_oracle_tests;
mod snapshots;
mod turn;
mod websocket;
mod worker_code_cache;

use phera_value::Shared;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use phera_bytecode::CompiledUnit;
use phera_dotenv::Environment;
use phera_ext_http::{RequestHeaders, Sapi, UploadedFiles};
use phera_ext_standard::environment::{RequestEnvironment, php_array};
use phera_extension_api::Registry;
use phera_value::{PhpArray, Value};
use phera_vm::{NativeTables, Vm};

use cache::{CodeCache, FileMode};
use worker_code_cache::{RequestCodeCache, WorkerCodeCache};

pub use boot::BootReport;
pub use error::RuntimeError;
pub use http::{HttpRequest, HttpResponse, web_output::WebOutput};
pub use http_server::{PendingServe, RouteBootReport, RouteDispatch};
pub use phera_aot::{AotImage, ImageTarget};
pub use phera_ext_http::ResponseHead;
pub use phera_extension_api::web_log::flush as flush_web_log;
pub use phera_extension_api::websocket::{WebSocketEvent, WebSocketEventOutcome, WebSocketSink};
use phera_vm::hot_profile::{HotProfileSink, HotProfileWorker};
pub use phera_vm::native_aot::NativeAotRegistry;
pub use phera_vm::{DebugConfig, DebugTimeLimit, OutputSink};
pub use preload::PreloadSummary;
pub use snapshots::{remembered as snapshot_remembered, requests_from_the_top};

/// Default cap on concurrently forked request VMs per worker thread.
/// Extra HTTP requests stay parked as lightweight Tokio futures until an
/// active VM drops, keeping memory bounded under high-concurrency spikes
/// while keeping database connection pools saturated.
const DEFAULT_MAX_CONCURRENT_REQUESTS_PER_WORKER: usize = 32;

fn default_max_concurrent_requests_per_worker() -> Option<usize> {
    match std::env::var("PHERA_MAX_CONCURRENT_REQUESTS_PER_WORKER") {
        Ok(value) => match value.trim().parse::<usize>() {
            Ok(0) => None,
            Ok(limit) => Some(limit),
            Err(_) => Some(DEFAULT_MAX_CONCURRENT_REQUESTS_PER_WORKER),
        },
        Err(_) => Some(DEFAULT_MAX_CONCURRENT_REQUESTS_PER_WORKER),
    }
}

#[derive(Clone)]
pub struct Runtime {
    registry: Arc<Registry>,
    web_registry: Arc<Registry>,
    cache: CodeCache,
    web_cache: CodeCache,
    environment: Arc<Environment>,
    startup_ini: Arc<[(String, String)]>,
    web_development: bool,
    no_process: bool,
    /// Whether a worker declares in its snapshot the classes its requests
    /// autoloaded (`--no-class-warmup` turns this off).
    class_warmup: bool,
    /// When included files, and the files of a snapshot, are checked for
    /// changes: opcache's settings from the start-up INI.
    include_policy: phera_vm::IncludeCachePolicy,
    /// Scripts that run PHP source Phera ships in place of the file (an
    /// adapter's entry script), by the script's path.
    entry_scripts: Arc<std::collections::HashMap<std::path::PathBuf, &'static str>>,
    debug: Option<Arc<DebugConfig>>,
    /// WebSocket hub exposed to `Phera\WebSocket\*` when running under `phera serve`.
    websocket_sink: Option<Arc<dyn phera_extension_api::websocket::WebSocketSink>>,
    /// Maximum number of active request VMs running concurrently on one worker
    /// thread (`None` means unbounded).
    max_concurrent_requests_per_worker: Option<usize>,
    /// Optional pre-compiled `.phb` AOT image backing this runtime.
    image: Option<Arc<phera_aot::AotImage>>,
    /// Optional native AOT compiled Rust function registry.
    native_registry: Option<Arc<NativeAotRegistry>>,
    hot_profile: Option<HotProfileSink>,
}

/// A web worker links the process's native definitions once on its own
/// thread, and keeps the snapshots of the scripts it booted. Cheap to clone:
/// the clones share everything, on the same thread.
#[derive(Clone)]
pub struct WebWorker {
    runtime: Runtime,
    /// The worker's number, for its log lines.
    index: usize,
    native: Rc<NativeTables>,
    environment: Shared<PhpArray>,
    server_storage: Rc<std::cell::RefCell<http::ServerStorage>>,
    snapshots: Rc<snapshots::WorkerSnapshots>,
    prefix: Rc<prefix::WorkerPrefix>,
    realpaths: phera_ext_streams::RealpathCache,
    /// Whether this worker runs on a `LocalSet`, where a boot can run in
    /// the background (`phera serve`); see [`WebWorker::with_background_boots`].
    background_boots: bool,
    code: Rc<WorkerCodeCache>,
    output_factory: Option<Rc<dyn phera_vm::WebOutputFactory>>,
    /// Bounds concurrently forked request VMs on this worker thread.
    active_requests: Option<Rc<tokio::sync::Semaphore>>,
    /// Whether the client of the current request is gone; see
    /// [`WebWorker::with_client_check`].
    client_left: Option<fn() -> bool>,
    /// Optional booted `Phera\Http\Router` persistent VM pool for this worker.
    router: Rc<http_server::WorkerRouter>,
    hot_profile: Option<Rc<HotProfileWorker>>,
}

impl WebWorker {
    /// A debug-enabled server can pause its request deadline while PHP waits for the IDE.
    pub async fn handle_debug_request(
        &self,
        script: &Path,
        document_root: &Path,
        request: HttpRequest,
        time_limit: Option<DebugTimeLimit>,
    ) -> HttpResponse {
        self.runtime
            .handle_web_request::<true>(self, script, document_root, request, time_limit)
            .await
    }

    /// Lets this worker boot scripts in the background (a first request
    /// that reached `Phera\snapshot()`, a changed file). Only for a worker
    /// whose requests run on a Tokio `LocalSet`, as `phera serve`'s do.
    pub fn with_background_boots(mut self) -> Self {
        self.background_boots = true;
        self
    }

    /// The worker's number.
    pub fn index(&self) -> usize {
        self.index
    }

    /// Returns the attached native AOT registry, if any.
    pub fn native_registry(&self) -> Option<&Arc<NativeAotRegistry>> {
        self.runtime.native_registry()
    }

    /// Give scripts a way to open a transport if they flush or finish early.
    pub fn with_web_output<F, T>(mut self, factory: F) -> Self
    where
        F: Fn(Option<&[u8]>) -> Option<T> + 'static,
        T: WebOutput + 'static,
    {
        self.output_factory = Some(Rc::new(http::web_output::TransportFactory(factory)));
        self
    }

    /// The classes this worker's requests of `script` autoloaded so far.
    pub fn warmup_classes(&self, script: &Path) -> Vec<String> {
        self.snapshots.warmup_classes(script)
    }

    /// How many warm-up boots this worker ran for `script` (a boot a
    /// changed file started does not count).
    pub fn warmup_boots(&self, script: &Path) -> u32 {
        self.snapshots.warmup_boots(script)
    }

    // Not `async`: a future around this one would hold the request twice.
    pub fn handle_request<'a>(
        &'a self,
        script: &'a Path,
        document_root: &'a Path,
        request: HttpRequest,
    ) -> impl Future<Output = HttpResponse> + 'a {
        self.runtime
            .handle_web_request::<false>(self, script, document_root, request, None)
    }

    /// Runs one WebSocket lifecycle event (`onOpen`, `onMessage`, or `onClose`).
    pub async fn handle_websocket_event(
        &self,
        script: &Path,
        document_root: &Path,
        connection_id: &str,
        handler_class: &str,
        event: phera_extension_api::websocket::WebSocketEvent,
    ) -> phera_extension_api::websocket::WebSocketEventOutcome {
        self.runtime
            .handle_websocket_event(
                self,
                script,
                document_root,
                connection_id,
                handler_class,
                event,
            )
            .await
    }

    /// A fork of the snapshot this worker booted for `script`, without a
    /// request run in it; `None` if the worker has no snapshot of it. For
    /// tools that measure what a fork costs by itself (`examples/fork_cost.rs`).
    pub fn fork_snapshot(&self, script: &Path) -> Option<Result<Box<phera_vm::Vm>, String>> {
        self.snapshots
            .snapshot(script)
            .or_else(|| self.prefix.lookup(script))
            .map(|snapshot| snapshot.fork())
    }

    /// How many requests this worker observed, to find out how far a script
    /// does the same in every request. For tests: such a request is slow.
    #[doc(hidden)]
    pub fn observed_requests(&self) -> usize {
        self.prefix.observations()
    }
}

/// What a command-line script did.
pub struct RunResult {
    /// Instructions executed, including those of included files.
    pub executed_instructions: u64,
    pub output: Vec<u8>,
    /// The exit status: 0, the argument of `exit()`, or 255 after an
    /// uncaught error.
    pub status: i32,
    /// Set when the script called `Phera\Http\serve($router, ...)` on the CLI,
    /// asking the CLI binary to hand off to the unified `phera serve` engine.
    pub pending_serve: Option<PendingServe>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

impl Runtime {
    pub fn new() -> Self {
        Self::with_environment(Environment::process())
    }

    pub fn with_environment(environment: Environment) -> Self {
        // `phera add` downloads with reqwest, which takes the provider of the process.
        static TLS: std::sync::Once = std::sync::Once::new();
        TLS.call_once(|| {
            let _ = phera_io_pool::tls::provider()
                .as_ref()
                .clone()
                .install_default();
        });
        let registry = native_registry::cli();
        let web_registry = native_registry::web();
        Runtime {
            web_cache: CodeCache::new(web_registry.clone(), FileMode::Web),
            web_registry,
            cache: CodeCache::new(registry.clone(), FileMode::Cli),
            registry,
            environment: Arc::new(environment),
            startup_ini: Arc::new([]),
            web_development: false,
            no_process: false,
            debug: None,
            class_warmup: true,
            include_policy: phera_vm::IncludeCachePolicy::default(),
            entry_scripts: Arc::default(),
            websocket_sink: None,
            max_concurrent_requests_per_worker: default_max_concurrent_requests_per_worker(),
            image: None,
            native_registry: None,
            hot_profile: None,
        }
    }

    /// Serves and runs pre-compiled bytecode from `image` without re-parsing
    /// or re-compiling files included in the image.
    pub fn with_image(mut self, image: Arc<phera_aot::AotImage>) -> Self {
        if image.mode() == phera_bytecode::facts::BuildMode::Strict {
            self.include_policy.validate_timestamps = false;
        }
        self.cache = self.cache.with_image(image.clone());
        self.web_cache = self.web_cache.with_image(image.clone());
        self.image = Some(image);
        self
    }

    /// Returns the attached AOT image, if any.
    pub fn image(&self) -> Option<&Arc<phera_aot::AotImage>> {
        self.image.as_ref()
    }

    /// Attaches an AOT-compiled native Rust function registry to all VMs
    /// created by this runtime and its web workers.
    ///
    /// A VM takes the registry only when the registry's ABI hash for that
    /// VM's built-in inventory (CLI or web) matches this runtime's, so stale
    /// compiled code can never execute, and a CLI process never loads the web
    /// inventory to check it. Use [`Self::try_with_native_registry`] to
    /// surface a mismatch as an explicit error.
    pub fn with_native_registry(mut self, registry: Arc<NativeAotRegistry>) -> Self {
        self.native_registry = Some(registry);
        self
    }

    /// Fallible variant of [`Self::with_native_registry`] that returns an error
    /// unless `registry` matches both of this runtime's built-in inventories.
    pub fn try_with_native_registry(
        mut self,
        registry: Arc<NativeAotRegistry>,
    ) -> Result<Self, RuntimeError> {
        if registry.abi() != crate::image::native_abi() {
            return Err(RuntimeError::Internal(
                "native AOT registry runtime ABI hash mismatch".into(),
            ));
        }
        self.native_registry = Some(registry);
        Ok(self)
    }

    /// Returns the attached native AOT registry, if any.
    pub fn native_registry(&self) -> Option<&Arc<NativeAotRegistry>> {
        self.native_registry.as_ref()
    }

    /// Attaches the WebSocket hub used by `Phera\WebSocket\*`.
    pub fn with_websocket_sink(
        mut self,
        sink: Arc<dyn phera_extension_api::websocket::WebSocketSink>,
    ) -> Self {
        self.websocket_sink = Some(sink);
        self
    }

    /// Caps how many request VMs may run concurrently on a single worker thread.
    /// `None` removes the cap.
    pub fn with_max_concurrent_requests_per_worker(mut self, limit: Option<usize>) -> Self {
        self.max_concurrent_requests_per_worker = limit.filter(|&limit| limit > 0);
        self
    }

    /// Runs `source` whenever a request goes to `script`, compiled under
    /// that file's name (see [`adapters`]).
    pub fn with_entry_script(mut self, script: std::path::PathBuf, source: &'static str) -> Self {
        Arc::make_mut(&mut self.entry_scripts).insert(script, source);
        self
    }

    /// The compiled code a request to `script` runs.
    async fn entry_unit(
        &self,
        code: &RequestCodeCache,
        script: &Path,
    ) -> Result<Arc<CompiledUnit>, RuntimeError> {
        match self.entry_scripts.get(script) {
            Some(source) => self
                .web_cache
                .compile_shipped(source, &script.to_string_lossy()),
            None => code.entry(script, self.include_policy).await,
        }
    }

    /// Settings supplied by the host before each request begins.
    pub fn with_startup_ini(mut self, settings: Vec<(String, String)>) -> Self {
        for (name, value) in &settings {
            self.include_policy.set_ini(name, value.as_bytes());
        }
        self.startup_ini = settings.into();
        self
    }

    /// Display diagnostics and validate source files on each web request.
    pub fn with_web_development(mut self, enabled: bool) -> Self {
        self.web_development = enabled;
        if enabled {
            // As for includes: every request looks for changed files.
            self.include_policy.validate_timestamps = true;
            self.include_policy.revalidate_freq = std::time::Duration::ZERO;
        }
        self
    }

    /// What a request does while a changed snapshot boots again.
    fn stale_snapshots(&self) -> snapshots::Stale {
        if self.web_development {
            snapshots::Stale::RunFromTheTop
        } else {
            snapshots::Stale::ForkOld
        }
    }

    pub fn without_web_processes(mut self, disabled: bool) -> Self {
        self.no_process = disabled;
        self
    }

    /// Turn off declaring in the snapshot the classes requests autoload.
    pub fn without_class_warmup(mut self, disabled: bool) -> Self {
        self.class_warmup = !disabled;
        self
    }

    /// Compiles a file, or returns it from the cache.
    pub async fn compile_file(
        &self,
        path: impl AsRef<Path>,
    ) -> Result<Arc<CompiledUnit>, RuntimeError> {
        self.web_cache.compile(path.as_ref().to_path_buf()).await
    }

    /// Runs a script as the command line does: `arguments` become `$argv`,
    /// and output goes to `sink` as it is produced.
    pub async fn run_file(
        &self,
        path: impl AsRef<Path>,
        arguments: &[String],
        sink: Option<Box<dyn OutputSink>>,
    ) -> Result<RunResult, RuntimeError> {
        let path = path.as_ref();
        let compiled = self.cache.compile(path.to_path_buf()).await;
        self.run_compiled_cli(compiled, path, arguments, sink).await
    }

    async fn run_compiled_cli(
        &self,
        compiled: Result<Arc<CompiledUnit>, RuntimeError>,
        path: &Path,
        arguments: &[String],
        sink: Option<Box<dyn OutputSink>>,
    ) -> Result<RunResult, RuntimeError> {
        let mut vm = self.new_cli_vm();
        if let Some(sink) = sink {
            vm.set_sink(sink);
        }
        let unit = match compiled {
            Ok(unit) => unit,
            Err(RuntimeError::Compile(error)) => {
                vm.report_entry_compile_failure(error);
                return Ok(RunResult {
                    executed_instructions: 0,
                    output: vm.output,
                    status: 255,
                    pending_serve: None,
                });
            }
            Err(error) => return Err(error),
        };
        vm.set_args(arguments);
        phera_ext_standard::set_cli_arguments(vm.state_mut(), arguments);
        let server = Shared::new(environment::cli_server(
            php_array(self.environment.iter()),
            path,
            arguments,
        ));
        phera_ext_filter::capture_server(vm.state_mut(), &server);
        vm.set_global("_SERVER", Value::Array(server));
        for name in ["_GET", "_POST", "_COOKIE", "_FILES"] {
            vm.set_global(name, Value::from(PhpArray::new()));
        }
        for (name, stream) in phera_ext_streams::standard_constants() {
            phera_ext_streams::track_standard(vm.state_mut(), &stream);
            vm.set_constant(name, stream);
        }
        if self.debug.is_some() {
            self.connect_debugger(&mut vm, &unit.file, None).await;
        }
        let status = vm.run(unit).await;
        let pending_serve = vm
            .state_mut()
            .take::<http_server::PendingServeSlot>()
            .and_then(|slot| slot.0);
        Ok(RunResult {
            executed_instructions: vm.executed_instructions,
            output: vm.output,
            status,
            pending_serve,
        })
    }

    /// Create this on the thread that will run the web requests; `index`
    /// is the worker's number.
    pub fn web_worker(&self, index: usize) -> WebWorker {
        WebWorker {
            runtime: self.clone(),
            index,
            native: Rc::new(NativeTables::new(self.web_registry.clone())),
            environment: self.inherited_environment(),
            server_storage: Default::default(),
            snapshots: Default::default(),
            prefix: Default::default(),
            realpaths: Default::default(),
            background_boots: false,
            code: Rc::new(WorkerCodeCache::new(self.web_cache.clone())),
            output_factory: None,
            active_requests: self
                .max_concurrent_requests_per_worker
                .map(|limit| Rc::new(tokio::sync::Semaphore::new(limit))),
            client_left: None,
            router: Default::default(),
            hot_profile: self.hot_profile.as_ref().map(HotProfileSink::worker),
        }
    }

    /// Run one standalone web request. Use [`Self::web_worker`] to serve successive requests.
    pub async fn handle_request(
        &self,
        script: &Path,
        document_root: &Path,
        request: HttpRequest,
    ) -> HttpResponse {
        self.web_worker(0)
            .handle_request(script, document_root, request)
            .await
    }

    fn prepare_worker_vm(
        &self,
        worker: &WebWorker,
        script: &Path,
        document_root: &Path,
        unit_ready: bool,
    ) -> (Box<Vm>, Option<boot_changes::Carried>, Option<usize>) {
        let (plan, reboot) =
            worker
                .snapshots
                .plan(script, self.include_policy, self.stale_snapshots());
        if reboot {
            worker.server_storage.borrow_mut().clear();
            worker.boot_in_background(script, document_root);
        }
        let mut carried = None;
        let mut warmup_before = None;
        let vm = match plan {
            snapshots::Plan::Fork(snapshot, changes) if unit_ready => match snapshot.fork() {
                Ok(mut vm) => {
                    carried = Some(changes.carry(&vm));
                    if self.class_warmup {
                        let sink = worker.snapshots.warmup_sink(script);
                        warmup_before = Some(sink.borrow().len());
                        vm.set_warmup_sink(sink);
                    }
                    vm
                }
                Err(error) => {
                    eprintln!(
                        "phera: worker {}: DEFECT: this request to {} runs from the top: {error}",
                        worker.index,
                        script.display()
                    );
                    snapshots::count_from_the_top();
                    Box::new(self.new_classic_vm(worker))
                }
            },
            _ => Box::new(self.new_classic_vm(worker)),
        };
        (vm, carried, warmup_before)
    }

    fn record_warmup_growth(
        &self,
        worker: &WebWorker,
        script: &Path,
        document_root: &Path,
        warmup_before: Option<usize>,
    ) {
        if let Some(before) = warmup_before {
            let grew = worker.snapshots.warmup_sink(script).borrow().len() > before;
            if worker.snapshots.note_forked_request(script, grew) {
                worker.boot_in_background(script, document_root);
            }
        }
    }

    async fn handle_websocket_event(
        &self,
        worker: &WebWorker,
        script: &Path,
        document_root: &Path,
        connection_id: &str,
        handler_class: &str,
        event: phera_extension_api::websocket::WebSocketEvent,
    ) -> phera_extension_api::websocket::WebSocketEventOutcome {
        let code = Rc::new(RequestCodeCache::new(worker.code.clone()));
        let unit = match self.entry_unit(&code, script).await {
            Ok(unit) => unit,
            Err(RuntimeError::Compile(error)) => {
                let mut vm = self.new_classic_vm(worker);
                vm.configure_web_diagnostics(self.web_development, |_| None);
                vm.report_entry_compile_failure(error);
                return phera_extension_api::websocket::WebSocketEventOutcome { close_1011: true };
            }
            Err(error) => {
                phera_extension_api::web_log::write(
                    format!(
                        "phera-server: WebSocket event failed to load {}: {error}\n",
                        script.display()
                    )
                    .into_bytes(),
                );
                return phera_extension_api::websocket::WebSocketEventOutcome { close_1011: true };
            }
        };

        let (mut vm, carried, warmup_before) =
            self.prepare_worker_vm(worker, script, document_root, true);
        let forked = vm.is_fork();
        vm.set_local_loader(code);
        if !forked {
            http::define_boot_superglobals(
                &mut vm,
                script,
                document_root,
                worker.environment.as_ref().clone(),
            );
        }
        if let Some(carried) = carried {
            carried.apply(&mut vm);
        }
        vm.configure_web_diagnostics(self.web_development, |_| None);
        phera_ext_streams::set_request(
            vm.state_mut(),
            script.parent().map(Path::to_path_buf),
            Vec::new().into(),
        );

        let outcome = vm
            .run_websocket_event(
                (!forked).then_some(unit),
                connection_id,
                handler_class,
                event,
            )
            .await;

        if !forked && vm.snapshot_called() && !worker.snapshots.knows(script) {
            snapshots::remember(script);
            worker.boot_in_background(script, document_root);
        }
        self.record_warmup_growth(worker, script, document_root, warmup_before);
        outcome
    }

    async fn handle_web_request<const DEBUG: bool>(
        &self,
        worker: &WebWorker,
        script: &Path,
        document_root: &Path,
        request: HttpRequest,
        debug_time_limit: Option<DebugTimeLimit>,
    ) -> HttpResponse {
        // A form with files is read before the script starts, as in PHP,
        // and its files are written on a thread that may block. PHP gives
        // such a request no raw body to read afterwards.
        let mut request = request;
        let boundary = http::form_boundary(&request);
        let (form, form_warning) = match boundary {
            http::Boundary::Valid(boundary) => {
                let body = std::mem::take(&mut request.body);
                (Box::pin(http::receive_form(body, boundary)).await, None)
            }
            http::Boundary::Invalid(warning) => (None, Some(warning)),
            http::Boundary::OtherMediaType => (None, None),
        };

        let _vm_permit = match &worker.active_requests {
            Some(limit) => match limit.try_acquire() {
                Ok(permit) => Some(permit),
                Err(_) => match worker.wait_for_turn(limit).await {
                    Some(permit) => Some(permit),
                    None => return turn::not_started(),
                },
            },
            None => None,
        };

        let code = Rc::new(RequestCodeCache::new(worker.code.clone()));
        let eligible = cfg!(unix)
            && !DEBUG
            && form_warning.is_none()
            && self.image.is_none()
            && self.native_registry.is_none()
            // Without stamps, only an ordinary include can look a path up again.
            && (self.include_policy.validate_timestamps || !self.include_policy.revalidate_path)
            && self.debug.is_none()
            && !self.entry_scripts.contains_key(script)
            && !worker.snapshots.knows(script);
        let prefix = if eligible {
            worker.prefix.prepare(script, worker)
        } else {
            None
        };
        let (compiled, resumed) = match prefix {
            Some((unit, vm)) => (Ok(unit), Some(vm)),
            None => match self.entry_unit(&code, script).await {
                Ok(unit) => (Ok(unit), None),
                Err(RuntimeError::Compile(error)) => (Err(error), None),
                Err(RuntimeError::Read { .. }) => {
                    return HttpResponse::plain(404, "File not found.\n");
                }
                Err(_) => return HttpResponse::plain(500, ""),
            },
        };

        struct ManagedVm(Box<Vm>);

        impl std::ops::Deref for ManagedVm {
            type Target = Vm;
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::ops::DerefMut for ManagedVm {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }

        impl Drop for ManagedVm {
            fn drop(&mut self) {
                self.0.recycle();
            }
        }

        let prefixed = resumed.is_some();
        let (vm, carried, warmup_before) = match resumed {
            Some(vm) => (vm, None, None),
            None => self.prepare_worker_vm(worker, script, document_root, compiled.is_ok()),
        };
        let mut vm = ManagedVm(vm);
        let forked = prefixed || vm.is_fork();
        if eligible
            && !forked
            && let Ok(unit) = &compiled
            && worker.prefix.begin(script, unit)
        {
            vm.track_prefix(
                std::mem::take(self.new_web_vm(worker).state_mut()),
                script.to_owned(),
                http::is_request_key,
                worker.prefix.copy_at(script),
            );
        }
        vm.set_local_loader(code);
        let (uploads, server) = http::define_superglobals(
            &mut vm,
            &request,
            script,
            document_root,
            &worker.environment,
            &worker.server_storage,
            form,
        );
        if let Some(carried) = carried {
            carried.apply(&mut vm);
        }
        let buffered_post = request.method == "POST"
            && request
                .header("Content-Type")
                .is_some_and(|content_type| !http::is_multipart(content_type));
        *vm.state_mut().get_or_default::<RequestHeaders>() = RequestHeaders {
            fields: request.headers,
            method: request.method,
            target: request.target,
            protocol: request.protocol,
        };
        vm.prepare_web_headers_with(ResponseHead::prepare, ResponseHead::set_error_status);
        if let Some(factory) = &worker.output_factory {
            vm.set_web_output_factory(factory.clone());
        }
        vm.configure_web_diagnostics(self.web_development, RequestHeaders::request_line);
        *vm.state_mut().get_or_default::<UploadedFiles>() = UploadedFiles::new(uploads);
        phera_ext_streams::set_request(
            vm.state_mut(),
            script.parent().map(Path::to_path_buf),
            request.body.into(),
        );
        if buffered_post && let Some(input) = phera_ext_streams::request_input(vm.state_mut()) {
            input.mark_post_read();
        }
        if let Some(warning) = form_warning {
            vm.request_startup_warning(warning);
        }
        if DEBUG && let Ok(unit) = &compiled {
            Box::pin(self.connect_debugger(&mut vm, &unit.file, debug_time_limit)).await;
        }
        match compiled {
            Ok(_) if forked => {
                vm.resume().await;
            }
            Ok(unit) => {
                vm.run(unit).await;
                if !vm.snapshot_called()
                    && !vm
                        .prefix_lost()
                        .is_some_and(|place| worker.prefix.try_again(script, place, worker))
                    && let Some(prefix) = vm.take_prefix()
                {
                    worker
                        .prefix
                        .publish(script, prefix, worker, self.include_policy);
                }
            }
            Err(error) => {
                vm.report_entry_compile_failure(error);
                ResponseHead::prepare(vm.state_mut());
            }
        }
        // The first start of a script that snapshots cannot know it
        // does: the request that first reaches the call has the
        // worker boot it.
        if vm.snapshot_called() && !worker.snapshots.knows(script) {
            snapshots::remember(script);
            worker.boot_in_background(script, document_root);
        }
        // A forked request that autoloaded new classes grows the warm-up
        // list; once the list settles, the worker boots again in the
        // background and the new snapshot declares the classes.
        self.record_warmup_growth(worker, script, document_root, warmup_before);
        let head = vm.state_mut().take::<ResponseHead>().unwrap_or_default();
        let websocket = vm
            .state_mut()
            .take::<websocket::PendingWebSocketAccept>()
            .and_then(|pending| pending.0);
        let body = std::mem::take(&mut vm.output);
        worker.server_storage.borrow_mut().reclaim(server);
        // Free the forked VM before waking the next parked request.
        drop(vm);
        drop(_vm_permit);
        HttpResponse {
            status: head.status,
            headers: head.headers,
            body,
            websocket,
        }
    }

    /// [`Runtime::run_file`] for callers that are not async: starts a
    /// single-threaded Tokio runtime for the duration of the script.
    pub fn run_file_blocking(
        &self,
        path: impl AsRef<Path>,
        arguments: &[String],
        sink: Option<Box<dyn OutputSink>>,
    ) -> Result<RunResult, RuntimeError> {
        let executor = single_threaded_executor()?;
        let path = path.as_ref();
        let compiled = self.cache.compile_cli_entry(path);
        // PHP values are not `Send`, so a script's future can only run on a
        // `LocalSet`, which keeps its tasks on this thread.
        tokio::task::LocalSet::new().block_on(
            &executor,
            self.run_compiled_cli(compiled, path, arguments, sink),
        )
    }

    /// The bytecode listing of a file, for `phera --dump`.
    pub fn dump_file_blocking(&self, path: impl AsRef<Path>) -> Result<String, RuntimeError> {
        let unit = self.cache.compile_cli_entry(path.as_ref())?;
        Ok(unit.to_string())
    }

    /// Collect function entry counts across CLI and web executions.
    pub fn with_hot_profile(mut self, sink: HotProfileSink) -> Self {
        self.hot_profile = Some(sink);
        self
    }

    fn new_cli_vm(&self) -> Vm {
        let mut vm = self.new_vm(
            &NativeTables::new(self.registry.clone()),
            Sapi::Cli,
            self.inherited_environment(),
        );
        if let Some(profile) = &self.hot_profile {
            vm.set_hot_profile(profile.worker());
        }
        vm
    }

    fn new_web_vm(&self, worker: &WebWorker) -> Vm {
        let mut vm = self.new_vm(&worker.native, Sapi::Web, worker.environment.clone());
        worker.realpaths.attach(vm.state_mut());
        if let Some(profile) = &worker.hot_profile {
            vm.set_hot_profile(profile.clone());
        }
        vm
    }

    /// Render compilation failure with the CLI request's startup settings.
    pub fn cli_compile_output(&self, error: phera_compiler::CompileError) -> Vec<u8> {
        let mut vm = self.new_cli_vm();
        vm.report_entry_compile_failure(error);
        vm.output
    }

    fn inherited_environment(&self) -> Shared<PhpArray> {
        Shared::new(php_array(self.environment.iter()))
    }

    /// A request VM that runs its script from the top.
    fn new_classic_vm(&self, worker: &WebWorker) -> Vm {
        let mut vm = self.new_web_vm(worker);
        vm.set_snapshot_mode(phera_vm::SnapshotMode::Classic);
        vm
    }

    fn new_vm(&self, native: &NativeTables, sapi: Sapi, environment: Shared<PhpArray>) -> Vm {
        let mut vm = Vm::with_native_tables(native);
        if let Some(native_registry) = &self.native_registry {
            let target = match sapi {
                Sapi::Cli => phera_aot::ImageTarget::Cli,
                Sapi::Web => phera_aot::ImageTarget::Web,
            };
            if crate::image::native_abi_matches(native_registry, target) {
                vm.set_native_registry(native_registry.clone());
            }
        }
        vm.set_websocket_sink(self.websocket_sink.clone());
        *vm.state_mut().get_or_default::<Sapi>() = sapi;
        if matches!(sapi, Sapi::Web) {
            vm.use_web_execution_time();
            phera_ext_process::configure_web(vm.state_mut(), self.no_process);
        }
        for (name, value) in self.startup_ini.iter() {
            vm.set_startup_ini(name, value);
        }
        if matches!(sapi, Sapi::Web) && self.web_development {
            vm.set_startup_ini("opcache.validate_timestamps", "1");
            vm.set_startup_ini("opcache.revalidate_freq", "0");
        }
        if self
            .image
            .as_ref()
            .is_some_and(|image| image.mode() == phera_bytecode::facts::BuildMode::Strict)
        {
            vm.set_startup_ini("opcache.validate_timestamps", "0");
        }
        // A script's writes copy the inherited array before changing it.
        phera_ext_filter::capture_environment(vm.state_mut(), &environment);
        vm.set_global("_ENV", Value::Array(environment));
        *vm.state_mut().get_or_default::<RequestEnvironment>() =
            RequestEnvironment::new(self.environment.clone());
        if matches!(sapi, Sapi::Cli) {
            vm.set_local_loader(Rc::new(self.cache.clone()));
        }
        if let Some(image) = &self.image
            && (!image.allows_eval() || !image.allows_class_alias())
        {
            *vm.state_mut()
                .get_or_default::<phera_extension_api::ImageSeal>() =
                phera_extension_api::ImageSeal {
                    forbid_eval: !image.allows_eval(),
                    forbid_class_alias: !image.allows_class_alias(),
                };
        }
        vm
    }
}

/// For a thread that only helps the one of the script: a signal for the
/// process goes to any thread that does not block it, also when the script
/// does (`pcntl_sigprocmask()`).
fn leave_signals_to_script() {
    // The system refuses only an unknown `how`.
    let _ = nix::sys::signal::SigSet::all().thread_block();
}

fn single_threaded_executor() -> Result<tokio::runtime::Runtime, RuntimeError> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .on_thread_start(leave_signals_to_script)
        .build()
        .map_err(|error| RuntimeError::Internal(error.to_string()))
}

#[cfg(test)]
mod future_sizes {
    use std::future::Future;

    use super::*;

    /// The server copies this future to the heap for every request. Work
    /// that few requests need (a debugger, an upload) is boxed on its own,
    /// and so is the VM.
    #[test]
    fn request_future_stays_small() {
        fn size<'a, F: Future>(
            _: fn(&'a WebWorker, &'a Path, &'a Path, HttpRequest) -> F,
        ) -> usize {
            std::mem::size_of::<F>()
        }
        let request = size(WebWorker::handle_request);
        assert!(
            request <= 2304,
            "the future of a request is {request} bytes, over its limit of 2304"
        );
    }
}
