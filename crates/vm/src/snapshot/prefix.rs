//! Observe one real request. A rejected operation still runs exactly once,
//! in that same request. Only the copy stops before the operation.
use super::{
    Snapshot,
    dependencies::{Dependencies, Pending},
};
use crate::class_function::ClassFunction;
use crate::function_introspection::RuntimeFunction;
use crate::{
    Vm,
    calls::{
        call_state::CallTarget,
        execution_loop::{BatchExit, YIELD_AFTER_STEPS},
        prepared_call::PreparedCallee,
    },
    classes::MethodBody,
    closure_methods::ClosureMethod,
    error_handlers::HandlerFunction,
    intrinsics::Intrinsic,
    output_buffer::OutputFunction,
    spl_autoload::SplAutoload,
};
use phera_bytecode::{BuiltinFrame, CallResult, Instruction as I, PathBase, PathId, Reg, Step};
use phera_extension_api::{DependsOn, NativeError, RequestState};
use phera_value::{Shared, Value};
use std::path::PathBuf;

pub(super) struct Probe {
    clean: RequestState,
    paths: Vec<PathBuf>,
    steps: usize,
    active: bool,
    next_fallback: usize,
    captured: Option<Checkpoint>,
    /// Where an earlier observation found that the copy should be.
    copy_at: Option<PrefixPlace>,
    /// The instructions before which a copy was possible, in the order in
    /// which they ran, and the step of the last one.
    places: Vec<usize>,
    last_place: usize,
    lost: Option<PrefixPlace>,
    dependencies: Dependencies,
    pending: Option<Pending>,
    /// Set while a function runs whose registration says that it uses no
    /// extension state: how often the state was used before.
    state_uses: Option<u32>,
    /// Where the answer of a function goes that only leaves no trace when it
    /// succeeds (`DependsOn::Success`).
    answer: Option<Reg>,
    /// Whether the server fills this key of `$_SERVER` from a request.
    is_request_key: fn(&[u8]) -> bool,
    /// The arguments of the call being prepared hold `$_SERVER`.
    sends_input: bool,
}

/// An instruction and how many times it has been reached, see
/// [`Vm::prefix_lost`]. Not a number of steps: a file that only declares
/// classes takes fewer of them once the worker knows it.
#[derive(Clone, Copy)]
pub struct PrefixPlace {
    /// Its address. The worker keeps the code between two requests. After an
    /// edit the address can mean nothing, or something else.
    instruction: usize,
    visit: usize,
}

// Paths and dependency checks are append-only during observation. A saved
// VM must be paired with exactly the evidence collected up to its IP.
struct Checkpoint {
    copy: Snapshot,
    step: usize,
    paths: usize,
    checks: usize,
}

/// After how many observed steps the worker's other requests get a turn. One
/// takes about eight times as long as a round of a plain loop, which is what
/// [`YIELD_AFTER_STEPS`] counts. They are counted over all calls: each
/// callback of a built-in function runs in an interpreter loop of its own.
const STEPS_PER_TURN: usize = YIELD_AFTER_STEPS / 8;

const INPUTS: [&str; 6] = ["_SERVER", "_GET", "_POST", "_COOKIE", "_REQUEST", "_FILES"];

impl Vm {
    /// Start with the worker's pre-request extension state for the copy.
    /// `is_request_key` says which keys of `$_SERVER` a request can fill; the
    /// others hold the worker's environment. `copy_at` is what
    /// [`Vm::prefix_lost`] said after an earlier request.
    pub fn track_prefix(
        &mut self,
        clean: RequestState,
        entry: PathBuf,
        is_request_key: fn(&[u8]) -> bool,
        copy_at: Option<PrefixPlace>,
    ) {
        self.snapshot.prefix = Some(Box::new(Probe {
            clean,
            paths: vec![entry],
            steps: 0,
            active: true,
            next_fallback: 0,
            captured: None,
            copy_at,
            places: Vec::new(),
            last_place: 0,
            lost: None,
            dependencies: Default::default(),
            pending: None,
            state_uses: None,
            answer: None,
            is_request_key,
            sends_input: false,
        }));
    }

    pub(crate) fn tracking_prefix(&self) -> bool {
        self.snapshot.prefix.as_ref().is_some_and(|p| p.active)
    }

    /// Ends the observation in the middle of a step.
    pub(crate) fn cancel_prefix(&mut self) {
        if let Some(probe) = self.snapshot.prefix.as_mut() {
            probe.active = false;
            let copied = probe.captured.as_ref().map(|copy| copy.step);
            if copied.is_none_or(|step| step < probe.last_place) {
                probe.lost = probe.places.last().map(|&instruction| PrefixPlace {
                    instruction,
                    visit: probe.places.iter().filter(|&&p| p == instruction).count(),
                });
            }
        }
    }

    /// Ends the observation where a copy was possible, or not wanted.
    fn finish_prefix(&mut self) {
        if let Some(probe) = self.snapshot.prefix.as_mut() {
            probe.active = false;
        }
    }

    /// The place at which the copy should have been taken. What ended the
    /// observation can be inside a callback of a built-in function, an
    /// autoloader or an instruction that throws:
    ///
    /// ```php
    /// $config = array_map(fn ($part) => $part->load(time()), $parts);
    /// ```
    ///
    /// The copy cannot hold the frame of `array_map`, and the step before it
    /// is over. Taking a copy before every such call would cost more than it
    /// brings, so the next request takes it: it does the same up to there. If
    /// it does not after all, the copy is taken somewhere else, at a step that
    /// was observed like any other.
    pub fn prefix_lost(&self) -> Option<PrefixPlace> {
        self.snapshot.prefix.as_ref()?.lost
    }

    /// The selected include paths still need revision checks by the runtime.
    pub fn take_prefix(&mut self) -> Option<(Snapshot, Vec<PathBuf>)> {
        let mut p = self.snapshot.prefix.take()?;
        let Checkpoint {
            mut copy,
            paths,
            checks,
            ..
        } = p.captured?;
        p.paths.truncate(paths);
        p.dependencies.truncate(paths, checks);
        copy.dependencies = p.dependencies;
        Some((copy, p.paths))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn prefix_batch(
        &mut self,
        stop: usize,
        work: &mut usize,
    ) -> Result<BatchExit, NativeError> {
        loop {
            let mut probe = self.snapshot.prefix.take().unwrap();
            // What a callback does is not the calling function's own.
            probe.state_uses = None;
            let sent_input = std::mem::take(&mut probe.sends_input);
            let frame = self
                .current()
                .ok_or_else(|| internal_error!("missing prefix frame"))?;
            let instruction = frame
                .function()
                .instructions
                .get(frame.ip())
                .ok_or_else(|| internal_error!("invalid IP"))?;
            let place = std::ptr::from_ref(instruction).addr();
            let instruction = *instruction;
            let can_copy = stop == 0 && !sent_input && !self.inside_a_call();
            let at_copy = can_copy
                && probe
                    .copy_at
                    .as_mut()
                    .filter(|at| at.instruction == place)
                    .is_some_and(|at| {
                        at.visit = at.visit.saturating_sub(1);
                        at.visit == 0
                    });
            let clean = self.diagnostic_reporter.raised == 0
                && probe
                    .pending
                    .take()
                    .is_none_or(|pending| pending.finish(self, &mut probe.dependencies))
                && probe.answer.take().is_none_or(|dst| match self.get(dst) {
                    Value::Null => false,
                    Value::Boolean(answer) => answer.get(),
                    _ => true,
                })
                && !self.call_stack.memory.is_exceeded()
                && self.output.is_empty()
                && !self.pending_callbacks
                && !self.destructors_due()
                && self.generator_releases.is_none()
                && self.error_handlers.pending.is_empty()
                && self
                    .autoload
                    .callbacks
                    .iter()
                    .flatten()
                    .all(|loader| php_target(&loader.callee.target));
            if !clean
                || probe.dependencies.full()
                || probe.steps >= 100_000
                || probe.paths.len() > 256
                || at_copy
                || !self.prefix_instruction(instruction, &mut probe)
            {
                let copies = clean && can_copy;
                if copies {
                    self.capture_prefix(&mut probe);
                }
                self.snapshot.prefix = Some(probe);
                if copies {
                    self.finish_prefix();
                } else {
                    self.cancel_prefix();
                }
                return self.run_batch(stop, work);
            }
            // An autoloader can stop inside a callback. Native iterators and
            // caught exceptions can leave uncopyable roots. Keep one fallback.
            // Back off after a failed copy so an uncopyable root in a loop
            // cannot trigger a graph traversal on every iteration.
            if can_copy
                && probe.captured.is_none()
                && probe.steps >= probe.next_fallback
                && self.prefix_boundary(instruction)
            {
                self.capture_prefix(&mut probe);
            }
            if can_copy {
                probe.places.push(place);
                probe.last_place = probe.steps;
            }
            probe.steps += 1;
            let slice_ends = probe.steps.is_multiple_of(STEPS_PER_TURN);
            let scratch = self.input_scratch(instruction);
            self.snapshot.prefix = Some(probe);
            // Use the ordinary one-op handler. Even the debugger's fast
            // handler can combine a call with the following argument sends.
            let exit = if matches!(instruction, I::Call { .. })
                && self
                    .call_stack
                    .last_call()
                    .is_some_and(|call| call.callee == PreparedCallee::Constructed)
            {
                // Constructors without a body finish in the machine. This
                // Call has no more arguments to send and runs no PHP code.
                self.debug_instruction(instruction, stop, work)?
            } else {
                let frame = self.call_stack.current_mut().unwrap();
                frame.set_ip(frame.ip() + 1);
                self.executed_instructions += 1;
                self.describe_native_call(&instruction);
                self.execute::<false>(instruction, stop, work)?
            };
            self.check_state_uses();
            // Reading a key of `$_SERVER` leaves the whole table in the
            // path's scratch register.
            if let Some(scratch) = scratch {
                self.set(scratch, Value::Null);
            }
            if let Some(exit) = exit {
                if stop == 0 && matches!(exit, BatchExit::Returned(_)) {
                    self.finish_prefix();
                }
                return Ok(exit);
            }
            if self.destructors_due() {
                self.cancel_prefix();
                return Ok(BatchExit::Destructors);
            }
            if self.pending_callbacks || self.generator_releases_pending() {
                self.cancel_prefix();
                return Ok(BatchExit::Handlers);
            }
            if *work >= YIELD_AFTER_STEPS || slice_ends {
                *work = 0;
                self.check_execution_time()?;
                return Ok(BatchExit::Yield);
            }
        }
    }

    /// Whether every request gets the same from this call of a built-in
    /// function. `base` is the register of its first argument, `count` their
    /// number and `used` the register of an answer that is read.
    fn prefix_native(
        &self,
        entry: &phera_extension_api::FunctionEntry,
        (base, count): (usize, usize),
        used: Option<Reg>,
        probe: &mut Probe,
    ) -> bool {
        if entry.depends_on != DependsOn::Unknown {
            return self.prefix_declared(entry.depends_on, used, probe);
        }
        self.registers.with_arguments(base, count, |arguments| {
            let is_text = |slot: &Option<Value>| {
                slot.as_ref()
                    .is_some_and(|value| value.as_str_bytes().is_some())
            };
            match (entry.name, arguments) {
                ("assert", _) => successful_assert(arguments),
                // No by-reference count, array traversal or __toString().
                ("str_replace" | "str_ireplace", [_, _, _]) => arguments.iter().all(is_text),
                // INI defaults and environment belong to this worker.
                // putenv() stops the probe.
                ("ini_get" | "getenv", [name]) => is_text(name),
                ("ini_set", [Some(name), Some(_)]) => name
                    .as_str_bytes()
                    .is_some_and(|name| self.ini_stays_in_vm(name)),
                (name, [Some(value)]) => {
                    probe.pending = used.and_then(|dst| Pending::start(self, name, value, dst));
                    probe.pending.is_some()
                }
                _ => false,
            }
        })
    }

    /// Whether a built-in with this declaration does the same in every
    /// request, and what has to be checked after it.
    fn prefix_declared(&self, on: DependsOn, used: Option<Reg>, probe: &mut Probe) -> bool {
        match on {
            DependsOn::Unknown => false,
            DependsOn::Arguments => {
                probe.state_uses = Some(self.state.uses());
                true
            }
            DependsOn::Worker => true,
            DependsOn::Success => {
                probe.answer = used;
                used.is_some()
            }
        }
    }

    /// A built-in runs another one that PHP code passed to it, as in
    /// `array_map('time', $list)`. No instruction names that call, so it is
    /// judged here, before it runs.
    #[cold]
    pub(crate) fn observe_native_callback(&mut self) {
        let Some(mut probe) = self.snapshot.prefix.take() else {
            return;
        };
        let same = self.prefix_call(&mut probe, None);
        self.snapshot.prefix = Some(probe);
        if !same {
            self.cancel_prefix();
        }
    }

    /// Debug builds check what the registration of the function that just
    /// ran says about extension state. A diagnostic can use the state too,
    /// and ends the observation anyway.
    fn check_state_uses(&mut self) {
        let uses = self.state.uses();
        let Some(probe) = self.snapshot.prefix.as_mut() else {
            return;
        };
        if let Some(before) = probe.state_uses.take() {
            debug_assert!(
                before == uses || self.diagnostic_reporter.raised != 0,
                "a function declared to depend on its arguments used extension state"
            );
        }
    }

    fn prefix_boundary(&self, op: I) -> bool {
        match op {
            I::NewDynamic { .. }
            | I::BuiltinFrame {
                op: BuiltinFrame::AssertionsDisabled,
                ..
            } => true,
            I::New { class } => self.symbol_class(class).is_ok_and(|class| {
                class.is_none_or(|class| class.origin == crate::classes::class::ClassOrigin::Native)
            }),
            I::IterStart { src, .. } => self.get(src).is_object(),
            _ => false,
        }
    }

    /// Whether something waits for the running code that a copy cannot hold.
    /// `array_map` and a class load run PHP code in the same loop as the
    /// code that needs them.
    fn inside_a_call(&self) -> bool {
        !self.closure_captures.is_empty()
            || !self.native_callback_sites.is_empty()
            || !self.call_stack.native_loops.is_empty()
            || self.pending_dimension.is_some()
            || self.initializer_class.is_some()
    }

    /// Never retain HTTP inputs, including the filter extension's copies.
    /// The table keeps its vacant slots so global iteration order survives.
    /// Resume has no synthetic return value and uses the unadvanced IP.
    fn capture_prefix(&mut self, probe: &mut Probe) {
        // For a few short includes, validating paths and copying the
        // live frames can cost more than simply running the script. Charge
        // the same minimum for each native lookup the fork must repeat.
        if (self.code.units_len() < 8
            && probe.steps < 128 * probe.dependencies.realpath_calls().max(1))
            || !INPUTS.iter().all(|key| {
                // Reading `$_SERVER['KEY']` puts the table in a cell.
                self.globals
                    .get(key)
                    .is_some_and(|table| matches!(&*table.deref(), Value::Array(_)))
            })
        {
            return;
        }
        probe.next_fallback = (probe.steps * 2).max(128);
        let saved = INPUTS.map(|key| self.globals.take(key));
        debug_assert!(
            !self.registers_hold(saved[0].as_ref()),
            "a register of the checkpoint holds $_SERVER"
        );
        // The copy and each fork of it free their own arrays that hold
        // themselves.
        self.state.move_cycle_references(&mut probe.clean);
        std::mem::swap(&mut self.state, &mut probe.clean);
        self.classes.build_method_tables();
        // Snapshot bookkeeping belongs to the worker.
        let copy = {
            let _guard = phera_value::memory::ActiveGuard::enter(std::rc::Rc::new(
                std::cell::Cell::new(phera_value::memory::BudgetSnapshot::UNTRACKED),
            ));
            self.freeze_snapshot()
        };
        std::mem::swap(&mut self.state, &mut probe.clean);
        probe.clean.move_cycle_references(&mut self.state);
        for (key, value) in INPUTS.into_iter().zip(saved) {
            if let Some(value) = value {
                self.globals.insert(key, value);
            }
        }
        if let Ok(copy) = copy {
            probe.captured = Some(Checkpoint {
                copy,
                step: probe.steps,
                paths: probe.paths.len(),
                checks: probe.dependencies.checks(),
            });
        }
    }

    /// Check the resolved target, including calls through variables. User
    /// code stays under observation, even when called by an autoloader.
    fn prefix_call(&self, probe: &mut Probe, used: Option<Reg>) -> bool {
        let Some(call) = self.call_stack.last_call() else {
            return false;
        };
        let id = match call.callee {
            PreparedCallee::Php(_) | PreparedCallee::Constructed => return true,
            PreparedCallee::Native(id) => id,
            PreparedCallee::General => {
                let Some(callee) = self.call_stack.top_callee() else {
                    return false;
                };
                match &callee.target {
                    CallTarget::Native(id) => *id,
                    CallTarget::Intrinsic(Intrinsic::Class(ClassFunction::GetClassVars)) => {
                        // Only inspect linked, literal defaults. Evaluating a
                        // deferred initializer can trigger more class loading.
                        if call.sent != 1 || self.call_stack.top_named().is_some() {
                            return false;
                        }
                        return self
                            .registers
                            .value_at(call.base())
                            .and_then(Value::as_str_bytes)
                            .and_then(|bytes| std::str::from_utf8(bytes).ok())
                            .and_then(|name| self.classes.get_ref(name))
                            .is_some_and(|class| {
                                class
                                    .defaults
                                    .iter()
                                    .chain(&class.static_properties)
                                    .all(|p| p.initializer.is_none())
                            });
                    }
                    // The VM keeps the handlers, and a fork copies them.
                    CallTarget::Intrinsic(Intrinsic::Handler(function)) => {
                        return !matches!(function, HandlerFunction::TriggerError);
                    }
                    CallTarget::Intrinsic(Intrinsic::Output(OutputFunction::Level)) => {
                        return self.output_writer.buffers.len() == 0;
                    }
                    CallTarget::Intrinsic(i) => {
                        return matches!(
                            i,
                            Intrinsic::Class(
                                ClassFunction::ClassExists
                                    | ClassFunction::ClassAlias
                                    | ClassFunction::InterfaceExists
                                    | ClassFunction::MethodExists
                                    | ClassFunction::GetObjectVars
                            ) | Intrinsic::Runtime(
                                RuntimeFunction::ExtensionLoaded | RuntimeFunction::PhpVersion
                            ) | Intrinsic::IsCallable
                                | Intrinsic::ErrorReporting
                                | Intrinsic::Defined
                                | Intrinsic::Define
                                | Intrinsic::FunctionExists
                                | Intrinsic::ArrayMap
                                | Intrinsic::SplAutoload(
                                    SplAutoload::Register | SplAutoload::Unregister
                                )
                        );
                    }
                    CallTarget::Method { method, .. } => {
                        return match &method.body {
                            MethodBody::User(_)
                            | MethodBody::Closure(
                                ClosureMethod::Bind
                                | ClosureMethod::BindTo
                                | ClosureMethod::FromCallable,
                            ) => true,
                            MethodBody::Native(entry) => {
                                self.prefix_declared(entry.depends_on, used, probe)
                            }
                            _ => false,
                        };
                    }
                    target => return php_target(target),
                }
            }
        };
        let Ok(entry) = self.native_entry(id) else {
            return false;
        };
        // A name says nothing about where an argument is.
        (entry.depends_on != DependsOn::Unknown || self.call_stack.top_named().is_none())
            && self.prefix_native(&entry, (call.base(), call.sent as usize), used, probe)
    }

    /// Whether this path means the same place, and the same value, in every
    /// request.
    fn prefix_path(&self, path: PathId) -> bool {
        match self.current().unwrap().function().paths[path.index()].base {
            PathBase::Globals | PathBase::Named(_) => false,
            PathBase::GlobalNamed { name, .. } => self
                .get(name)
                .as_str_bytes()
                .and_then(|v| std::str::from_utf8(v).ok())
                .is_some_and(|s| !reserved(s)),
            PathBase::This { .. }
            | PathBase::Register(_)
            | PathBase::NamedStaticProperty { .. }
            | PathBase::StaticProperty { .. } => true,
        }
    }

    /// The scratch register of a path that starts at `$_SERVER`.
    fn server_path(&self, path: PathId) -> Option<Reg> {
        let PathBase::GlobalNamed { name, scratch } =
            self.current()?.function().paths[path.index()].base
        else {
            return None;
        };
        (self.get(name).as_str_bytes() == Some(b"_SERVER")).then_some(scratch)
    }

    /// Whether `path` reads one key of `$_SERVER` that no request can fill,
    /// so that it is the worker's environment or missing in every request:
    ///
    /// ```php
    /// $environment = $_SERVER['APP_ENV'] ?? 'production';   // the same
    /// $method = $_SERVER['REQUEST_METHOD'];                 // not the same
    /// ```
    fn reads_worker_key(&self, path: PathId, probe: &Probe) -> bool {
        self.server_path(path).is_some()
            && matches!(
                self.current().unwrap().function().paths[path.index()].steps.as_slice(),
                [Step::Index(key)] if self.is_worker_key(&self.get(*key), probe)
            )
    }

    fn is_worker_key(&self, key: &Value, probe: &Probe) -> bool {
        key.as_str_bytes()
            .is_some_and(|key| !(probe.is_request_key)(key))
    }

    /// Whether `path` is all of `$_SERVER` as the second argument of
    /// `array_key_exists()` with a key that no request can fill. The call is
    /// the next instruction, and no copy is made while its arguments wait.
    fn sends_server(&self, path: PathId, probe: &Probe) -> bool {
        let Some(call) = self.call_stack.last_call() else {
            return false;
        };
        let id = match (call.callee, self.call_stack.top_callee().map(|c| &c.target)) {
            (PreparedCallee::Native(id), _) => id,
            (_, Some(CallTarget::Native(id))) => *id,
            _ => return false,
        };
        self.server_path(path).is_some()
            && self.current().unwrap().function().paths[path.index()]
                .steps
                .is_empty()
            && call.sent == 1
            && self.call_stack.top_named().is_none()
            && self
                .native_entry(id)
                .is_ok_and(|entry| matches!(entry.name, "array_key_exists" | "key_exists"))
            && self
                .registers
                .value_at(call.base())
                .is_some_and(|key| self.is_worker_key(key, probe))
    }

    /// Whether a live register has this table, for the check on
    /// [`Vm::input_scratch`].
    fn registers_hold(&self, table: Option<&Value>) -> bool {
        let table = table.map(|table| table.deref().clone());
        let Some(Value::Array(table)) = table else {
            return false;
        };
        self.registers
            .with_arguments(0, self.registers.len(), |slots| {
                slots.iter().flatten().any(
                    |value| matches!(&*value.deref(), Value::Array(array) if Shared::ptr_eq(array, &table)),
                )
            })
    }

    /// The register in which `op` leaves `$_SERVER`.
    fn input_scratch(&self, op: I) -> Option<Reg> {
        match op {
            I::Fetch { path, .. }
            | I::FetchIndex { path, .. }
            | I::IssetPath { path, .. }
            | I::SendPath { path } => self.server_path(path),
            _ => None,
        }
    }

    /// Whether an instruction does the same in every request, so that the
    /// copy can be taken after it. What is not known to stops the
    /// observation. A new instruction has to be listed here: there is no
    /// rest to fall into.
    fn prefix_instruction(&self, op: I, probe: &mut Probe) -> bool {
        let frame = self.current().unwrap();
        let unit = frame.unit();
        let function = frame.function();
        if function.is_generator
            || function
                .locals
                .iter()
                .any(|id| reserved(&unit.names[id.index()]))
        {
            return false;
        }
        match op {
            I::Include { path, .. } => {
                let value = self.get(path);
                let Some(path) = value
                    .as_str_bytes()
                    .and_then(|b| std::str::from_utf8(b).ok())
                else {
                    return false;
                };
                if path.contains('\0') {
                    return false;
                }
                let path = if path.starts_with('/') {
                    path.into()
                } else if let Some(selected) =
                    probe
                        .dependencies
                        .relative_source(self, path, probe.paths.len())
                {
                    selected
                } else {
                    return false;
                };
                probe.paths.push(path);
                true
            }
            // Reads that `$_SERVER` can be part of.
            I::Fetch { path, .. } | I::FetchIndex { path, .. } | I::IssetPath { path, .. } => {
                self.prefix_path(path) || self.reads_worker_key(path, probe)
            }
            I::SendPath { path } => {
                probe.sends_input = self.sends_server(path, probe);
                probe.sends_input || self.prefix_path(path)
            }
            // Magic methods, property hooks and `ArrayAccess` are PHP code,
            // or methods of an object that `eligible_class` let through.
            I::FetchProp { path, .. }
            | I::AssignProp { path, .. }
            | I::IncDecProp { path, .. }
            | I::AssignPath { path, .. }
            | I::AssignPathFromLocal { path, .. }
            | I::AssignOpPath { path, .. }
            | I::IncDecPath { path, .. }
            | I::UnsetPath { path }
            | I::MakeReference { path, .. }
            | I::BindReference { path, .. }
            | I::IterStartReference { path, .. } => self.prefix_path(path),
            I::CallNativeDirect {
                function,
                args,
                count,
                dst,
                result,
            } => {
                let name = &unit.symbols[function.index()].name;
                // The only function of the VM's own among these. What it
                // calls is observed.
                if name == "array_map" {
                    return true;
                }
                self.registry
                    .get_folded_function(name)
                    .is_some_and(|entry| {
                        self.prefix_native(
                            entry,
                            (frame.base() + args.index(), usize::from(count)),
                            (result == CallResult::Used).then_some(dst),
                            probe,
                        )
                    })
            }
            I::BindGlobal { name, .. } => !reserved(&unit.names[name.index()]),
            I::Call { dst, result } => {
                self.prefix_call(probe, (result == CallResult::Used).then_some(dst))
            }
            // Unpacking anything else runs an iterator.
            I::ArraySpread { src, .. } | I::SendSpread { src } => self.get(src).is_array(),
            // Dynamic instanceof only consults the linked class table. No
            // autoload, coercion or effects for valid class operands.
            I::DynamicInstanceOf { class, .. }
            | I::DynamicInstanceOfBranch { class, .. }
            | I::DynamicInstanceOfBranchIf { class, .. } => {
                let value = self.get(class);
                value.is_string() || value.is_object()
            }
            // Both forms retry a class miss after the observed autoload
            // callback. Check the linked class again on that retry.
            I::NewDynamic { class } => self
                .get(class)
                .as_str_bytes()
                .and_then(|b| std::str::from_utf8(b).ok())
                .is_some_and(|name| {
                    self.classes
                        .get_ref(name)
                        .is_none_or(|class| eligible_class(class))
                }),
            I::New { class } => self
                .symbol_class(class)
                .is_ok_and(|class| class.as_deref().is_none_or(eligible_class)),
            I::Clone { src, .. } => match &self.get(src) {
                Value::Object(object) => object
                    .class
                    .as_any()
                    .downcast_ref::<crate::classes::Class>()
                    .is_some_and(eligible_class),
                _ => false,
            },
            I::BuiltinUnary { op, .. } | I::NamespacedBuiltin { op, .. } => {
                use phera_bytecode::BuiltinUnary::*;
                matches!(
                    op,
                    Strlen
                        | Count
                        | Sizeof
                        | TypeCheck(_)
                        | IsResource
                        | GetType
                        | GetClass
                        | Defined
                        | StrToLower
                )
            }
            // The assertion switch belongs to the copied INI state, and the
            // other operations read the running call.
            I::BuiltinFrame { .. }
            | I::LoadInt { .. }
            | I::LoadNull { .. }
            | I::LoadBool { .. }
            | I::LoadConst { .. }
            | I::Move { .. }
            | I::Assign { .. }
            | I::AssignTake { .. }
            | I::AssignConst { .. }
            | I::Clear { .. }
            | I::ClearSet { .. }
            | I::Nop
            | I::UnsetLocal { .. }
            | I::IssetLocal { .. }
            | I::IncDecLocal { .. }
            | I::IncLocalJump { .. }
            | I::AssignOp { .. }
            | I::AssignOpTake { .. }
            | I::Cast { .. }
            | I::AppendLocal { .. }
            | I::GuardBuiltin { .. }
            | I::Unary { .. }
            | I::Binary { .. }
            | I::BinaryInt { .. }
            | I::BinaryBranch { .. }
            | I::BinaryBranchIf { .. }
            | I::BinaryIntBranch { .. }
            | I::BinaryIntBranchIf { .. }
            | I::Jump { .. }
            | I::JumpIf { .. }
            | I::JumpIfNot { .. }
            | I::JumpIfNull { .. }
            | I::JumpIfNotNull { .. }
            | I::FetchThis { .. }
            | I::ThisOrNull { .. }
            | I::InitCall { .. }
            | I::InitMethodCall { .. }
            | I::InitStaticCall { .. }
            | I::InitUserCallback { .. }
            | I::InitDynamicCall { .. }
            | I::StaticCall { .. }
            | I::CallMethod { .. }
            | I::CallDirect { .. }
            | I::SendValue { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendLocal { .. }
            | I::SendUserCallback { .. }
            | I::CheckType { .. }
            | I::ReceiveDefault { .. }
            | I::Return { .. }
            | I::ReturnNull
            | I::ReturnChecked { .. }
            | I::CheckReturn { .. }
            | I::IterNext { .. }
            | I::IterNextKeyed { .. }
            | I::IterStart { .. }
            | I::IterEnd { .. }
            | I::NewArray { .. }
            | I::ArraySet { .. }
            | I::ArrayFill { .. }
            | I::ArrayPush { .. }
            | I::ArrayPushReference { .. }
            | I::ArraySetReference { .. }
            | I::ArrayKeyExists { .. }
            | I::InLiteralArray { .. }
            | I::FetchConstant { .. }
            | I::FetchClassName { .. }
            | I::FetchClassConstant { .. }
            | I::FetchNamedClassConstant { .. }
            | I::InstanceOf { .. }
            | I::InstanceOfBranch { .. }
            | I::InstanceOfBranchIf { .. }
            | I::DeclareClass { .. }
            | I::DeclareFunction { .. }
            | I::DeclareConstant { .. }
            | I::Capture { .. }
            | I::MakeClosure { .. }
            | I::MakeCallable { .. }
            | I::NameArgument { .. }
            | I::BindStatic { .. }
            | I::InitStatic { .. }
            | I::ReturnReference { .. } => true,
            // Output, the end of the script, and code or names that are
            // only known when they run.
            I::Echo { .. }
            | I::Exit { .. }
            | I::Eval { .. }
            | I::BindDynamicGlobal { .. }
            | I::DynamicMethodCall { .. }
            | I::FetchDynamicClassConstant { .. } => false,
            // Diagnostics, and what changes how they are reported.
            I::Raise { .. }
            | I::BeginSilence
            | I::EndSilence
            | I::AttributeDiagnostics
            | I::ReturnMissing => false,
            // Frames that the copy cannot hold: a running generator, a
            // `finally` block or an exception on its way.
            I::GeneratorStart
            | I::Yield { .. }
            | I::YieldFrom { .. }
            | I::GeneratorReturn { .. }
            | I::FinallyCall { .. }
            | I::FinallyReturn { .. }
            | I::FinallyDiscard { .. }
            | I::Throw { .. } => false,
        }
    }
}

// Only the unconditional success path. A description object can invoke
// __toString even when the assertion holds.
fn successful_assert(args: &[Option<Value>]) -> bool {
    matches!(
        args,
        [Some(Value::Boolean(b))]
        | [Some(Value::Boolean(b)), Some(Value::String(_) | Value::InternedStr(_) | Value::Null)]
            if b.get()
    )
}

/// Whether `new` of this class makes an object that a fork can copy: one of
/// PHP properties only, or one whose built-in state has a hook for it. The
/// constructor is a call of its own.
fn eligible_class(class: &crate::classes::Class) -> bool {
    use crate::classes::class::ClassOrigin;
    matches!(class.origin, ClassOrigin::User | ClassOrigin::Native)
        && !class.is_throwable
        && class
            .hooks
            .as_ref()
            .is_none_or(|hooks| hooks.fork.is_some())
}

/// Superglobals that hold the request. `$_ENV` is not one of them: it is the
/// worker's environment, and the copy has what the script wrote to it.
fn reserved(name: &str) -> bool {
    matches!(name, "GLOBALS" | "_SESSION") || INPUTS.contains(&name)
}

fn php_target(target: &CallTarget) -> bool {
    match target {
        CallTarget::Method { method, .. } => matches!(method.body, MethodBody::User(_)),
        CallTarget::Magic(call) => matches!(call.method.body, MethodBody::User(_)),
        CallTarget::User(_) => true,
        // `time(...)` is a closure too.
        CallTarget::Closure(closure) => crate::closures::closure_function(closure).is_some(),
        CallTarget::Native(_) | CallTarget::Intrinsic(_) => false,
    }
}

impl Snapshot {
    /// Entry already validated together with the rest of the prefix.
    pub fn prefix_entry(&self) -> Option<std::sync::Arc<phera_bytecode::CompiledUnit>> {
        let entry = self.frozen.include_state.entry_script()?;
        Some(self.frozen.code.unit(entry).clone())
    }

    /// Canonical filenames and immutable code-cache revision IDs.
    pub fn prefix_revisions(&self) -> impl Iterator<Item = (&str, Option<u32>)> {
        self.frozen
            .code
            .loaded_units()
            .map(|unit| (unit.file.as_str(), unit.metadata.as_ref().map(|m| m.id)))
    }
}
