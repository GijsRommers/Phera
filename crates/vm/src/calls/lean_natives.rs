//! Lean native functions run by the interpreter loop itself.
//!
//! ```php
//! if (preg_match('/^(\d+)-(\d+)$/', $range, $matches)) { ... }
//! $title = mb_substr($title, 0, 40);
//! ```
//!
//! A native function written as a [`phera_extension_api::LeanFn`] needs only a [`NativeEnv`]: the
//! request's extension state, the INI settings, the calling file's
//! `strict_types`, and a place for its warnings. The loop has all of these
//! at hand (they are fields of the VM next to the registers it borrows), so
//! it runs such a function on its arguments where they are, in a
//! [`LoopEnv`] built on the stack of the call only, instead of leaving the
//! loop for `Vm::call_native_direct` and building the loop again after.
//!
//! The quiet case stays in the loop: a result and nothing raised. A call
//! that raised a diagnostic or failed has run all the same (its by-reference
//! writes and state changes are done), and the loop hands what it raised to
//! the VM as a [`LeanReplay`] (see `HandedBack::Lean`), which publishes the
//! diagnostics and the error exactly as `Vm::invoke_sync_function` does for
//! the same function run by the VM: the same order, the same native frame,
//! the same `set_error_handler`, `@` and `error_get_last()` behaviour.

use phera_bytecode::Reg;
use phera_extension_api::{NativeEnv, NativeError, NativeId, NativeResult, RequestState};
use phera_value::{Diagnostics, PhpString, Value};

use super::callback_binding::ArgumentBinding;
use super::execution_loop::{BatchExit, HandedBack, Machine, Position, Step, YIELD_AFTER_STEPS};
use super::sync_native::LeanBody;
use crate::Vm;
use crate::ini::IniView;

/// Keep short variadic calls in the loop as well as direct calls. Direct
/// links retain their smaller mask table.
pub(crate) const LEAN_ARGUMENTS: usize = 8;

/// The environment of a lean native function run by the interpreter loop.
pub(crate) struct LoopEnv<'a> {
    state: &'a mut RequestState,
    ini: IniView<'a>,
    strict_types: bool,
    pending: Option<Box<PendingDiagnostics>>,
}

#[derive(Default)]
struct PendingDiagnostics {
    /// What the function raised, in order, for the VM to publish.
    raised: Vec<(&'static str, PhpString)>,
    /// The frame the function asked to attach to its exception (see
    /// [`NativeEnv::native_call_error`]): its name and arguments.
    failed: Option<Box<(String, Vec<Value>)>>,
}

impl<'a> LoopEnv<'a> {
    pub(super) fn new(state: &'a mut RequestState, ini: IniView<'a>, strict_types: bool) -> Self {
        Self {
            state,
            ini,
            strict_types,
            pending: None,
        }
    }

    #[cold]
    fn pending(&mut self) -> &mut PendingDiagnostics {
        self.pending.get_or_insert_with(Default::default)
    }
}

impl Diagnostics for LoopEnv<'_> {
    fn float_precision(&self) -> i32 {
        self.ini.float_precision()
    }

    fn warning(&mut self, message: String) {
        self.pending().raised.push(("Warning", message.into()));
    }

    fn notice(&mut self, message: String) {
        self.pending().raised.push(("Notice", message.into()));
    }

    fn deprecated(&mut self, message: String) {
        self.pending().raised.push(("Deprecated", message.into()));
    }
}

impl NativeEnv for LoopEnv<'_> {
    fn diagnostics(&mut self) -> &mut dyn Diagnostics {
        self
    }

    fn state(&mut self) -> &mut RequestState {
        self.state
    }

    fn ini_get(&self, name: &[u8]) -> Option<PhpString> {
        self.ini.get(name)
    }

    fn ini_value(&self, name: &[u8]) -> Option<PhpString> {
        self.ini.value(name)
    }

    fn serialization_precision(&self) -> i32 {
        self.ini.serialization_precision()
    }

    fn strict_types(&self) -> bool {
        self.strict_types
    }

    fn native_call_error(
        &mut self,
        name: &str,
        arguments: &[Value],
        error: NativeError,
    ) -> NativeError {
        // What `Vm::native_call_error` records, recorded for the VM.
        if matches!(error, NativeError::Throw { .. }) {
            self.pending().failed = Some(Box::new((name.to_owned(), arguments.to_vec())));
        }
        error
    }

    fn warning(&mut self, message: String) {
        Diagnostics::warning(self, message);
    }

    fn warning_bytes(&mut self, message: &[u8]) {
        self.pending().raised.push(("Warning", message.into()));
    }

    fn notice(&mut self, message: String) {
        Diagnostics::notice(self, message);
    }

    fn deprecated(&mut self, message: String) {
        Diagnostics::deprecated(self, message);
    }
}

/// A lean call the loop ran that raised something or failed, for the VM to
/// publish (see the module documentation).
pub(crate) struct LeanReplay {
    name: &'static str,
    arguments: [Value; LEAN_ARGUMENTS],
    count: usize,
    result: NativeResult,
    raised: Vec<(&'static str, PhpString)>,
    failed: Option<Box<(String, Vec<Value>)>>,
    destination: Reg,
}

/// Materialize a checked window only when the handler needs ownership or
/// diagnostics have to outlive the interpreter loop.
#[inline(never)]
fn take_arguments(
    registers: &mut super::registers::Registers,
    base: usize,
    count: usize,
) -> [Value; LEAN_ARGUMENTS] {
    let mut arguments = [const { Value::Null }; LEAN_ARGUMENTS];
    for (out, slot) in arguments.iter_mut().zip(registers.window_mut(base, count)) {
        *out = slot.take().unwrap_or_default();
    }
    arguments
}

/// The environment of a lean call the loop makes from `$position`: the
/// calling file's `strict_types` is a bit of the caller's facts. A macro,
/// not a method, so that it borrows only the fields it reads, beside the
/// argument registers.
macro_rules! loop_env {
    ($machine:expr, $position:expr) => {{
        let strict_types = $machine.code.facts($position.frame.function).strict_types();
        // `runs_lean` holds only where the loop writes output (`echo`).
        let web_dev = $machine
            .echo
            .and_then(|echo| echo.output.web_diagnostics_dev());
        let ini = IniView::new($machine.registry, $machine.ini_overrides, web_dev);
        LoopEnv::new($machine.state, ini, strict_types)
    }};
}

impl Machine<'_> {
    /// Call from a committed activation. Until the last guard fails the
    /// operands belong to the caller. A diagnostic after invocation leaves
    /// a LeanReplay, never a request to invoke the handler a second time.
    pub(crate) fn native_from_locals(
        &mut self,
        symbol: phera_bytecode::SymbolId,
        slots: &mut [Option<Value>],
        destination: Reg,
    ) -> Option<Value> {
        use super::sync_native::LinkBody;
        use phera_extension_api::SyncBody;
        let function = self.stack.current()?.function;
        let link = self
            .code
            .cache(function)
            .direct_natives
            .get()?
            .get(symbol.index())?
            .get()?;
        let count = slots.len();
        if count > LEAN_ARGUMENTS || !link.takes(count) {
            return None;
        }
        if let Some(pure) = link.pure {
            return super::fast_natives::eval_pure_native(pure, slots);
        }
        if !self.runs_lean() || link.body == LinkBody::Full || !link.accepts(slots) {
            return None;
        }
        let (SyncBody::Lean(body), name) = link.select_body(self.registry, slots)? else {
            return None;
        };
        let web_dev = self.echo.and_then(|echo| echo.output.web_diagnostics_dev());
        let ini = IniView::new(self.registry, self.ini_overrides, web_dev);
        let mut env = LoopEnv::new(self.state, ini, self.code.function(function).strict_types);
        let take = |slots: &mut [Option<Value>]| {
            let mut values = [const { Value::Null }; LEAN_ARGUMENTS];
            for (dst, slot) in values.iter_mut().zip(slots) {
                *dst = slot.take().unwrap_or_default();
            }
            values
        };
        let mut owned = None;
        let result = if let Some(window) = self.registry.window_body(link.id) {
            window(&mut env, slots)
        } else {
            body(&mut env, &owned.insert(take(slots))[..count])
        };
        if env.is_quiet()
            && let Ok(value) = result
        {
            return Some(value);
        }
        self.stack.handed_back = Some(HandedBack::Lean(Box::new(LeanReplay {
            name,
            arguments: owned.unwrap_or_else(|| take(slots)),
            count,
            result,
            raised: env.raised,
            failed: env.failed,
            destination,
        })));
        None
    }

    /// Run checked arguments in their registers when the body accepts a
    /// window. Diagnostics retain the original arguments for the native frame.
    ///
    /// Everything the call needs was settled when it was linked: the body
    /// (register window or value slice) comes with the link, and the
    /// calling file's `strict_types` is a bit of the caller's facts, so the
    /// quiet case is the body's call, one look at what it raised, and the
    /// result's store. Inlined into its two callers, each of which is a
    /// single out-of-line step of the loop.
    #[inline(always)]
    pub(super) fn run_lean(
        &mut self,
        position: Position,
        (body, id): (LeanBody, NativeId),
        (base, count): (usize, usize),
        prepared: Option<usize>,
        destination: Reg,
    ) -> Step {
        let result = match body {
            LeanBody::Window(window_body) => {
                let mut env = loop_env!(self, position);
                let result = window_body(&mut env, self.registers.window(base, count));
                (result, env.pending)
            }
            LeanBody::Slice(body) => match self.registers.window(base, count) {
                [] => {
                    let mut env = loop_env!(self, position);
                    (body(&mut env, &[]), env.pending)
                }
                // A single initialized slot is already a contiguous Value slice.
                [Some(value)] => {
                    let mut env = loop_env!(self, position);
                    (body(&mut env, std::slice::from_ref(value)), env.pending)
                }
                _ => {
                    return self.run_lean_owned(
                        position,
                        (body, id),
                        (base, count),
                        prepared,
                        destination,
                    );
                }
            },
        };
        match result {
            (Ok(value), None) => {
                match prepared {
                    Some(start) => self.registers.release_prepared(start, base + count),
                    None => self.registers.clear_arguments(base, count),
                }
                // The caller checked the destination. Both loops finish this
                // instruction; the guarded loop observes any queued destructor.
                self.registers
                    .put_fast(position.frame.base() + destination.index(), value);
                Step::Done(position.ip)
            }
            raised => self.hand_back_lean(
                position,
                id,
                (base, count),
                (prepared, None),
                raised,
                destination,
            ),
        }
    }

    /// [`Machine::run_lean`] of a body that takes its arguments as a slice
    /// of values, for more than one argument: they move out of their
    /// registers into an array first.
    #[inline(never)]
    fn run_lean_owned(
        &mut self,
        position: Position,
        (body, id): (phera_extension_api::LeanFn, NativeId),
        (base, count): (usize, usize),
        prepared: Option<usize>,
        destination: Reg,
    ) -> Step {
        let arguments = take_arguments(self.registers, base, count);
        let mut env = loop_env!(self, position);
        let result = body(&mut env, &arguments[..count]);
        match (result, env.pending) {
            (Ok(value), None) => {
                if let Some(start) = prepared {
                    self.registers.release_prepared(start, base);
                }
                drop(arguments);
                self.registers
                    .put_fast(position.frame.base() + destination.index(), value);
                Step::Done(position.ip)
            }
            raised => self.hand_back_lean(
                position,
                id,
                (base, count),
                (prepared, Some(arguments)),
                raised,
                destination,
            ),
        }
    }

    /// The rest of [`Machine::run_lean`] for a call that raised something or
    /// failed: what it raised goes to the VM (see the module documentation).
    #[cold]
    #[inline(never)]
    fn hand_back_lean(
        &mut self,
        position: Position,
        id: NativeId,
        (base, count): (usize, usize),
        (prepared, owned): (Option<usize>, Option<[Value; LEAN_ARGUMENTS]>),
        (result, pending): (NativeResult, Option<Box<PendingDiagnostics>>),
        destination: Reg,
    ) -> Step {
        let PendingDiagnostics { raised, failed } =
            pending.map(|pending| *pending).unwrap_or_default();
        let arguments = owned.unwrap_or_else(|| take_arguments(self.registers, base, count));
        if let Some(start) = prepared {
            self.registers.release_prepared(start, base);
        }
        self.publish(position.ip);
        self.stack.handed_back = Some(HandedBack::Lean(Box::new(LeanReplay {
            name: self.registry.function_at(id).expect("linked native").name,
            arguments,
            count,
            result,
            raised,
            failed,
            destination,
        })));
        Step::Yield
    }

    /// Whether a lean function may run here: the loop runs PHP's own calls,
    /// whose `strict_types` is the calling file's, and is not the
    /// debugger's single step. Decided once per batch, in
    /// `Vm::run_batch_loop`: a `Machine` is built for every generator step,
    /// so it carries no more than this flag and two references for the
    /// lean calls.
    #[inline(always)]
    pub(super) fn runs_lean(&self) -> bool {
        self.lean
    }
}

impl Vm {
    /// The batch loop's step after a lean call that raised something:
    /// publish it (see [`Vm::replay_lean`]), then leave the batch for what
    /// that made due, or `None` to build the loop again. Out of line, so
    /// that `Vm::run_batch_loop`, entered for every generator step, stays
    /// the size it was.
    #[cold]
    #[inline(never)]
    pub(crate) fn after_lean<const TRACK_GENERATORS: bool>(
        &mut self,
        replay: LeanReplay,
        work: &mut usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        *work += 1;
        if let Some(exit) = self.replay_lean(replay)? {
            return Ok(Some(exit));
        }
        if self.destructors_due() {
            return Ok(Some(BatchExit::Destructors));
        }
        if self.pending_callbacks || (TRACK_GENERATORS && self.generator_releases_pending()) {
            return Ok(Some(BatchExit::Handlers));
        }
        if *work >= YIELD_AFTER_STEPS {
            *work = 0;
            return Ok(Some(BatchExit::Yield));
        }
        Ok(None)
    }

    /// Publish what a lean call the loop ran raised, and store its result
    /// or finish its error, as `Vm::invoke_sync_function` does when the VM
    /// runs the function itself.
    #[cold]
    #[inline(never)]
    pub(crate) fn replay_lean(
        &mut self,
        replay: LeanReplay,
    ) -> Result<Option<BatchExit>, NativeError> {
        let LeanReplay {
            name,
            arguments,
            count,
            result,
            raised,
            failed,
            destination,
        } = replay;
        self.invoke_sync_with(
            name,
            &arguments[..count],
            destination,
            ArgumentBinding::Caller,
            move |vm, _| {
                for (kind, message) in raised {
                    vm.publish_diagnostic(kind, message);
                }
                if let Some(failed) = failed {
                    let (name, arguments) = *failed;
                    vm.remember_failed_native(&name, &arguments);
                }
                result
            },
        )
    }
}
