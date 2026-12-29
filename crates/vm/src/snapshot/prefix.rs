//! Observe one real request. A rejected operation still runs exactly once,
//! in that same request. Only the copy stops before the operation.
use super::Snapshot;
use crate::class_function::ClassFunction;
use crate::{
    Vm,
    calls::{
        call_state::CallTarget,
        execution_loop::{BatchExit, YIELD_AFTER_STEPS},
        prepared_call::PreparedCallee,
    },
    classes::MethodBody,
    intrinsics::Intrinsic,
    spl_autoload::SplAutoload,
};
use phera_bytecode::{Instruction as I, PathBase};
use phera_extension_api::{NativeError, RequestState};
use std::path::PathBuf;

pub(super) struct Probe {
    clean: RequestState,
    paths: Vec<PathBuf>,
    steps: usize,
    captured: Option<Snapshot>,
}

const INPUTS: [&str; 6] = ["_SERVER", "_GET", "_POST", "_COOKIE", "_REQUEST", "_FILES"];

impl Vm {
    /// Start with the worker's pre-request extension state for the copy.
    pub fn track_prefix(&mut self, clean: RequestState, entry: PathBuf) {
        self.snapshot.prefix = Some(Box::new(Probe {
            clean,
            paths: vec![entry],
            steps: 0,
            captured: None,
        }));
    }

    pub(crate) fn tracking_prefix(&self) -> bool {
        self.snapshot
            .prefix
            .as_ref()
            .is_some_and(|p| p.captured.is_none())
    }

    pub(crate) fn cancel_prefix(&mut self) {
        self.snapshot.prefix = None;
    }

    /// The absolute include spellings still need validation by the runtime.
    pub fn take_prefix(&mut self) -> Option<(Snapshot, Vec<PathBuf>)> {
        let p = self.snapshot.prefix.take()?;
        Some((p.captured?, p.paths))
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
            let frame = self
                .current()
                .ok_or_else(|| internal_error!("missing prefix frame"))?;
            let instruction = *frame
                .function()
                .instructions
                .get(frame.ip())
                .ok_or_else(|| internal_error!("invalid IP"))?;
            let clean = self.diagnostic_reporter.raised == 0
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
                || probe.steps >= 100_000
                || probe.paths.len() > 256
                || !self.prefix_instruction(instruction, &mut probe)
            {
                if clean
                    && stop == 0
                    && let Some(copy) = self.capture_prefix(&mut probe)
                {
                    probe.captured = Some(copy);
                    self.snapshot.prefix = Some(probe);
                }
                return self.run_batch(stop, work);
            }
            probe.steps += 1;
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
            if let Some(exit) = exit {
                if stop == 0 && matches!(exit, BatchExit::Returned(_)) {
                    self.cancel_prefix();
                }
                return Ok(exit);
            }
            if self.destructors_due() {
                self.snapshot.prefix = None;
                return Ok(BatchExit::Destructors);
            }
            if self.pending_callbacks || self.generator_releases_pending() {
                self.snapshot.prefix = None;
                return Ok(BatchExit::Handlers);
            }
            if *work >= YIELD_AFTER_STEPS {
                *work = 0;
                self.check_execution_time()?;
                return Ok(BatchExit::Yield);
            }
        }
    }

    /// Never retain HTTP inputs, including the filter extension's copies.
    /// The table keeps its vacant slots so global iteration order survives.
    /// Resume has no synthetic return value and uses the unadvanced IP.
    fn capture_prefix(&mut self, probe: &mut Probe) -> Option<Snapshot> {
        // For a few short includes, validating paths and copying the
        // live frames can cost more than simply running the script.
        if (self.code.units_len() < 8 && probe.steps < 128)
            || !self.closure_captures.is_empty()
            || !self.native_callback_sites.is_empty()
            || self.pending_dimension.is_some()
            || self.initializer_class.is_some()
            || !INPUTS
                .iter()
                .all(|key| matches!(self.globals.get(key), Some(phera_value::Value::Array(_))))
        {
            return None;
        }
        let saved = INPUTS.map(|key| self.globals.take(key));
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
        for (key, value) in INPUTS.into_iter().zip(saved) {
            if let Some(value) = value {
                self.globals.insert(key, value);
            }
        }
        copy.ok()
    }

    /// Check the resolved target, including calls through variables. User
    /// code stays under observation, even when called by an autoloader.
    fn prefix_call(&self) -> bool {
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
                    CallTarget::Intrinsic(i) => {
                        return matches!(
                            i,
                            Intrinsic::Class(
                                ClassFunction::ClassExists
                                    | ClassFunction::InterfaceExists
                                    | ClassFunction::MethodExists
                            ) | Intrinsic::IsCallable
                                | Intrinsic::ErrorReporting
                                | Intrinsic::Defined
                                | Intrinsic::Define
                                | Intrinsic::FunctionExists
                                | Intrinsic::SplAutoload(
                                    SplAutoload::Register | SplAutoload::Unregister
                                )
                        );
                    }
                    CallTarget::Method { method, .. } => {
                        return matches!(
                            method.body,
                            MethodBody::User(_)
                                | MethodBody::Closure(crate::closure_methods::ClosureMethod::Bind)
                        );
                    }
                    target => return php_target(target),
                }
            }
        };
        self.native_entry(id).is_ok_and(|entry| native(entry.name))
    }

    /// Closed list. New instructions, name-based symbol tables, relative
    /// search paths and unknown extension calls terminate observation.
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
                if !path.starts_with('/') || path.contains('\0') {
                    return false;
                }
                probe.paths.push(path.into());
                true
            }
            I::Fetch { path, .. }
            | I::FetchIndex { path, .. }
            | I::FetchProp { path, .. }
            | I::AssignProp { path, .. }
            | I::AssignPath { path, .. }
            | I::AssignPathFromLocal { path, .. }
            | I::SendPath { path, .. } => match function.paths[path.index()].base {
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
            },
            I::CallNativeDirect {
                function,
                args,
                count,
                ..
            } => {
                let name = &unit.symbols[function.index()].name;
                // The runtime has a fixed environment per worker. No writes
                // (putenv) or enumeration are allowed during observation.
                native(name) || (name == "getenv" && count == 1 && self.get(args).is_string())
            }
            I::Call { .. } => self.prefix_call(),
            I::NewDynamic { class } => self
                .get(class)
                .as_str_bytes()
                .and_then(|b| std::str::from_utf8(b).ok())
                .is_some_and(|name| {
                    self.classes
                        .get(name)
                        .is_some_and(|class| eligible_class(&class))
                }),
            // A class miss will retry this instruction after the observed
            // autoload callback. Resolve relative names in the caller's scope.
            I::New { class } => self
                .symbol_class(class)
                .is_ok_and(|class| class.as_deref().is_none_or(eligible_class)),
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
            I::LoadInt { .. }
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
            | I::ArrayPush { .. }
            | I::ArrayKeyExists { .. }
            | I::InLiteralArray { .. }
            | I::FetchConstant { .. }
            | I::FetchClassName { .. }
            | I::FetchNamedClassConstant { .. }
            | I::InstanceOf { .. }
            | I::InstanceOfBranch { .. }
            | I::InstanceOfBranchIf { .. }
            | I::DeclareClass { .. }
            | I::DeclareFunction { .. }
            | I::DeclareConstant { .. }
            | I::Capture { .. }
            | I::MakeClosure { .. } => true,
            _ => false,
        }
    }
}

fn eligible_class(class: &crate::classes::Class) -> bool {
    class.origin == crate::classes::class::ClassOrigin::User
        && !class.has_native_layout
        && !class.is_throwable
        && class.hooks.is_none()
}

fn reserved(name: &str) -> bool {
    matches!(name, "GLOBALS" | "_ENV" | "_SESSION") || INPUTS.contains(&name)
}

fn php_target(target: &CallTarget) -> bool {
    match target {
        CallTarget::Method { method, .. } => matches!(method.body, MethodBody::User(_)),
        CallTarget::User(_) | CallTarget::Closure(_) => true,
        _ => false,
    }
}

fn native(name: &str) -> bool {
    matches!(
        name,
        "getcwd"
            | "rtrim"
            | "in_array"
            | "array_keys"
            | "array_merge"
            | "dirname"
            | "strlen"
            | "strtolower"
            | "version_compare"
            | "extension_loaded"
            | "array_replace_recursive"
    )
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
