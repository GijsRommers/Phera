//! Lean native functions run by the interpreter loop itself.
//!
//! ```php
//! if (preg_match('/^(\d+)-(\d+)$/', $range, $matches)) { ... }
//! $title = mb_substr($title, 0, 40);
//! ```
//!
//! A native function written as a [`LeanFn`] needs only a [`NativeEnv`]: the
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
use phera_extension_api::{LeanFn, NativeEnv, NativeError, NativeResult, RequestState};
use phera_value::{Diagnostics, PhpString, Value};

use super::callback_binding::{ArgumentBinding, ArgumentOrigin};
use super::execution_loop::{BatchExit, HandedBack, Machine, Position, Step};
use crate::Vm;
use crate::fast::store;
use crate::ini::IniView;

/// How many arguments a lean call in the loop passes at most: as many as
/// `CallNativeDirect` checks (see `NativeLink`).
pub(crate) const LEAN_ARGUMENTS: usize = 4;

/// The environment of a lean native function run by the interpreter loop.
pub(crate) struct LoopEnv<'a> {
    state: &'a mut RequestState,
    ini: IniView<'a>,
    strict_types: bool,
    /// What the function raised, in order, for the VM to publish.
    raised: Vec<(&'static str, PhpString)>,
    /// The frame the function asked to attach to its exception (see
    /// [`NativeEnv::native_call_error`]): its name and arguments.
    failed: Option<Box<(String, Vec<Value>)>>,
}

impl<'a> LoopEnv<'a> {
    fn new(state: &'a mut RequestState, ini: IniView<'a>, strict_types: bool) -> Self {
        Self {
            state,
            ini,
            strict_types,
            raised: Vec::new(),
            failed: None,
        }
    }

    /// Nothing for the VM to publish.
    fn is_quiet(&self) -> bool {
        self.raised.is_empty() && self.failed.is_none()
    }
}

impl Diagnostics for LoopEnv<'_> {
    fn float_precision(&self) -> i32 {
        self.ini.float_precision()
    }

    fn warning(&mut self, message: String) {
        self.raised.push(("Warning", message.into()));
    }

    fn notice(&mut self, message: String) {
        self.raised.push(("Notice", message.into()));
    }

    fn deprecated(&mut self, message: String) {
        self.raised.push(("Deprecated", message.into()));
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
            self.failed = Some(Box::new((name.to_owned(), arguments.to_vec())));
        }
        error
    }

    fn warning(&mut self, message: String) {
        Diagnostics::warning(self, message);
    }

    fn warning_bytes(&mut self, message: &[u8]) {
        self.raised.push(("Warning", message.into()));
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

impl Machine<'_> {
    /// Run the lean function `body` on the arguments in `arguments` (the
    /// first `count`, already out of their registers) and store its result
    /// in `destination`, which the caller has checked exists.
    #[inline(never)]
    pub(super) fn run_lean<const GUARDED: bool>(
        &mut self,
        position: Position,
        (body, name): (LeanFn, &'static str),
        (arguments, count): ([Value; LEAN_ARGUMENTS], usize),
        destination: Reg,
    ) -> Step {
        let strict_types = self.code.function(position.frame.function).strict_types;
        let mut env = LoopEnv::new(self.state, self.ini, strict_types);
        let result = body(&mut env, &arguments[..count]);
        if env.is_quiet()
            && let Ok(value) = result
        {
            // The arguments go before the result is stored, as in the VM:
            // in the guarded loop, `run` sees a destructor they made due.
            drop(arguments);
            let slots = self.registers.tail_mut(position.frame.base());
            let _ = store::<GUARDED, _>(slots, destination, value);
            return Step::Done(position.ip);
        }
        let LoopEnv { raised, failed, .. } = env;
        self.publish(position.ip);
        self.stack.handed_back = Some(HandedBack::Lean(Box::new(LeanReplay {
            name,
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
    /// whose `strict_types` is the calling file's.
    #[inline(always)]
    pub(super) fn runs_lean(&self) -> bool {
        self.argument_origin == ArgumentOrigin::Php
    }
}

impl Vm {
    /// Publish what a lean call the loop ran raised, and store its result
    /// or finish its error, as `Vm::invoke_sync_function` does when the VM
    /// runs the function itself.
    #[cold]
    #[inline(never)]
    pub(crate) fn replay_lean(
        &mut self,
        replay: Box<LeanReplay>,
    ) -> Result<Option<BatchExit>, NativeError> {
        let LeanReplay {
            name,
            arguments,
            count,
            result,
            raised,
            failed,
            destination,
        } = *replay;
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
