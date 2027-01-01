//! Copy-only instruction dispatch over heap frames.

use phera_bytecode::{Instruction as I, PathBase, Step, Target};
use phera_extension_api::{LocalFuture, NativeError, NativeResult};
use phera_value::to_bool;

use crate::Vm;
use crate::calls::execution_loop::BatchExit;
use crate::dispatch::DispatchResult;

impl Vm {
    /// Runs frames until the call stack is back at depth `stop`.
    ///
    /// The inner loops return an error for anything that goes wrong. This outer
    /// loop turns that error into a PHP exception and looks for a `catch` or
    /// `finally` (`handle_exception`). If one is found, execution continues in
    /// that frame; if not, the error leaves the interpreter.
    ///
    /// The future is boxed because the interpreter is re-entered recursively
    /// (a native function calling back into PHP), and a recursive `async fn`
    /// needs a known size.
    pub(crate) fn interpret(&mut self, stop: usize) -> LocalFuture<'_, NativeResult> {
        self.continue_execution(stop, 0, None)
    }

    /// A caller that already ran a synchronous batch can hand its suspension to the async shell.
    pub(crate) fn continue_execution(
        &mut self,
        stop: usize,
        work: usize,
        pending: Option<Result<BatchExit, NativeError>>,
    ) -> LocalFuture<'_, NativeResult> {
        if self.debugger.is_some() || self.tracking_prefix() {
            self.continue_debug_execution(stop, work, pending)
        } else {
            self.continue_execution_path::<false>(stop, work, pending)
        }
    }

    #[cold]
    #[inline(never)]
    fn continue_debug_execution(
        &mut self,
        stop: usize,
        work: usize,
        pending: Option<Result<BatchExit, NativeError>>,
    ) -> LocalFuture<'_, NativeResult> {
        self.continue_execution_path::<true>(stop, work, pending)
    }

    fn continue_execution_path<const DEBUG: bool>(
        &mut self,
        stop: usize,
        work: usize,
        pending: Option<Result<BatchExit, NativeError>>,
    ) -> LocalFuture<'_, NativeResult> {
        Box::pin(self.execution_path::<DEBUG>(stop, work, pending))
    }

    /// The interpreter with its exception handling, for
    /// [`Vm::continue_execution_path`].
    async fn execution_path<const DEBUG: bool>(
        &mut self,
        stop: usize,
        mut work: usize,
        mut pending: Option<Result<BatchExit, NativeError>>,
    ) -> NativeResult {
        loop {
            match self
                .interpret_frames::<DEBUG>(stop, &mut work, &mut pending)
                .await
            {
                Ok(value) => return Ok(value),
                // Boxed: an error is rare, and its handling must not make
                // this future (boxed again at every re-entry from native
                // code) larger.
                Err(error) => {
                    if DEBUG && self.tracking_prefix() && !crate::autoload::ClassMiss::is(&error) {
                        self.cancel_prefix();
                    }
                    Box::pin(self.recover::<DEBUG>(error, stop)).await?;
                }
            }
        }
    }

    /// Takes an error out of the interpreter loop: loads the class a
    /// class miss asked for, or unwinds to the `catch` or `finally` that
    /// handles the exception. `Ok` means the loop goes on.
    async fn recover<const DEBUG: bool>(
        &mut self,
        error: NativeError,
        stop: usize,
    ) -> Result<(), NativeError> {
        let error = self.abandon_waiting_native_loop(error);
        // From compiled code, or an instruction of the async dispatch.
        let error = match self.start_class_load(error, stop) {
            Ok(()) => return Ok(()),
            Err(error) => error,
        };
        let error = match crate::autoload::ClassMiss::take(error) {
            Ok(miss) => match self.resume_class_fetch(miss).await {
                Ok(()) => return Ok(()),
                Err(error) => error,
            },
            Err(error) => error,
        };
        let error = if DEBUG && self.debugger.is_some() {
            self.debug_exception(error).await
        } else {
            error
        };
        let error = if self.error_handlers.pending.is_empty() {
            error
        } else {
            match self.drain_error_handlers().await {
                Ok(()) => error,
                Err(thrown) if self.fails_after_a_warning() => {
                    self.chain_after_handler(thrown, error)
                }
                Err(thrown) => thrown,
            }
        };
        let error = if self.generator_releases_pending() {
            self.unwind_generator_releases(error).await
        } else {
            error
        };
        if let Err(error) = self.unwind_to_handler(error, stop).await {
            return Err(if self.generator_releases_pending() {
                self.unwind_generator_releases(error).await
            } else {
                error
            });
        }
        Ok(())
    }
}

impl Vm {
    /// Await cold operations while the synchronous loop owns ordinary calls and scalar work.
    async fn interpret_frames<const DEBUG: bool>(
        &mut self,
        stop: usize,
        work: &mut usize,
        // Borrowed, so that the caller's future holds the only copy.
        pending: &mut Option<Result<BatchExit, NativeError>>,
    ) -> NativeResult {
        loop {
            let exit = match pending.take() {
                Some(exit) => exit?,
                None if DEBUG && self.tracking_prefix() => self.prefix_batch(stop, work)?,
                None if DEBUG && self.debugger.is_some() => {
                    let Some(exit) = self.debug_batch(stop, work)? else {
                        self.debugger_commands().await?;
                        continue;
                    };
                    exit
                }
                None => self.run_batch(stop, work)?,
            };
            match exit {
                BatchExit::Returned(value) => {
                    if self.generator_releases_pending() {
                        Box::pin(self.drain_released_generators()).await?;
                    }
                    return Ok(value);
                }
                BatchExit::GeneratorSuspended => {
                    let suspension = self.generator_suspension.take();
                    if self.pending_callbacks {
                        Box::pin(self.drain_pending_callbacks()).await?;
                    }
                    if self.generator_releases_pending() {
                        Box::pin(self.drain_released_generators()).await?;
                    }
                    self.generator_suspension = suspension;
                    if !self.runs_looped_generator() {
                        return Ok(phera_value::Value::Null);
                    }
                    self.land_suspension()?;
                }
                BatchExit::Yield => tokio::task::yield_now().await,
                BatchExit::Handlers => {}
                BatchExit::Destructors => Box::pin(self.run_destructors()).await?,
                BatchExit::GeneratorTracking => {}
                BatchExit::Compare(pending) => {
                    Box::pin(self.continue_comparison(pending)).await?;
                }
                BatchExit::UndefinedBinary { op, dst, lhs, rhs } => {
                    Box::pin(self.binary_with_undefined_operand(op, dst, lhs, rhs)).await?;
                }
                BatchExit::UndefinedBinaryBranch {
                    op,
                    lhs,
                    rhs,
                    target,
                    when,
                } => {
                    Box::pin(
                        self.binary_branch_with_undefined_operand(op, lhs, rhs, target, when, work),
                    )
                    .await?;
                }
                BatchExit::CompareBranch {
                    pending,
                    target,
                    when,
                } => {
                    let result = pending.destination;
                    Box::pin(self.continue_comparison(pending)).await?;
                    let value = self.get(result);
                    self.clear_local(result)?;
                    if to_bool(&value) == when {
                        if self.backward(target) {
                            *work += 1;
                        }
                        self.jump(target)?;
                    }
                }
                BatchExit::BindCall(destination) => {
                    self.prepare_call_arguments(self.argument_origin).await?;
                    if !matches!(
                        self.enter_prepared_call(Some(destination))?,
                        crate::calls::call_execution::CallEntry::Php
                    ) && let Some(value) =
                        self.finish_native_window_at(Some(destination)).await?
                    {
                        self.store_result(destination, value);
                    }
                }
                BatchExit::NativeCall(destination) => {
                    if let Some(value) = self.finish_native_window_at(Some(destination)).await? {
                        self.store_result(destination, value);
                    }
                }
                BatchExit::NativeView(destination, error) => {
                    if let Some(value) =
                        Box::pin(self.complete_native_view_result(destination, Err(*error))).await?
                    {
                        self.store_result(destination, value);
                    }
                }
                BatchExit::NativeMethodHook(destination, hook) => {
                    let (error, method) = *hook;
                    if let Some(value) = Box::pin(self.finish_native_method_continuation(
                        error,
                        &method,
                        Some(destination),
                    ))
                    .await?
                    {
                        self.store_result(destination, value);
                    }
                }
                BatchExit::Instruction(instruction) => {
                    if let DispatchResult::Returned(value) =
                        Box::pin(self.dispatch(instruction, stop)).await?
                    {
                        return Ok(value);
                    }
                }
            }
            if self.destructors_due() {
                Box::pin(self.run_destructors()).await?;
            }
            // The destructors' own code cleared the flag for a loop that
            // waited for them.
            if self.pending_callbacks || self.native_loop_waits() {
                Box::pin(self.drain_pending_callbacks()).await?;
            }
            if self.generator_releases_pending() {
                Box::pin(self.drain_released_generators()).await?;
            }
        }
    }

    /// Whether PHP does the instruction that failed in one step, so that it
    /// also fails when the handler of an earlier warning throws:
    /// `$undefined % 0` is a `DivisionByZeroError`, and what the handler threw
    /// is its previous exception. A handler that throws for a key, a missing
    /// element or the array of `$array[1] %= 0` ends the instruction.
    #[cold]
    fn fails_after_a_warning(&self) -> bool {
        let warning = self.error_handlers.threw_for.as_bytes();
        let variable = warning.strip_prefix(b"Undefined variable $");
        if variable.is_none() && !warning.starts_with(b"Undefined property: ") {
            return false;
        }
        let Some(frame) = self.current() else {
            return false;
        };
        let function = frame.function();
        let failed = frame
            .ip()
            .checked_sub(1)
            .and_then(|position| function.instructions.get(position));
        match failed {
            Some(
                I::Binary { .. }
                | I::BinaryInt { .. }
                | I::Unary { .. }
                | I::AssignOp { .. }
                | I::AssignOpTake { .. }
                | I::AppendLocal { .. },
            ) => true,
            // `$a[[]] = $a` copies the value first, in a step of its own.
            Some(I::AssignPath { path, src } | I::AssignPathFromLocal { path, src, .. })
                if function
                    .paths
                    .get(path.index())
                    .is_some_and(|place| place.base == PathBase::Register(*src)) =>
            {
                false
            }
            // Each step but the last is an instruction of its own in PHP.
            Some(
                I::AssignPath { path, .. }
                | I::AssignProp { path, .. }
                | I::AssignPathFromLocal { path, .. }
                | I::IncDecPath { path, .. }
                | I::IncDecProp { path, .. },
            ) => function
                .paths
                .get(path.index())
                .is_some_and(|place| place.steps.len() == 1),
            Some(I::AssignOpPath { path, src, .. }) => {
                let Some(place) = function.paths.get(path.index()) else {
                    return false;
                };
                let array = match place.base {
                    PathBase::Register(base) => function
                        .locals
                        .get(base.index())
                        .and_then(|name| frame.unit().names.get(name.index())),
                    _ => None,
                };
                // The operator reads its operand once it has the place.
                if place.steps.len() > 1 {
                    let operand = function
                        .locals
                        .get(src.index())
                        .and_then(|name| frame.unit().names.get(name.index()));
                    return operand.is_some_and(|name| variable == Some(name.as_bytes()));
                }
                match *place.steps {
                    [Step::Index(_)] => array.is_none_or(|name| variable != Some(name.as_bytes())),
                    [_] => true,
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// Closes released generators, then runs the destructors that closing
    /// them made due (the generators' variables), before the script goes
    /// on: `unset($generator); echo ...;` destructs its locals first.
    async fn drain_released_generators(&mut self) -> Result<(), NativeError> {
        // They wait in line with the objects released before and after them.
        if !self.destructors_due() {
            self.drain_generator_releases().await?;
        }
        if self.destructors_due() {
            self.run_destructors().await?;
        }
        Ok(())
    }

    async fn drain_pending_callbacks(&mut self) -> Result<(), NativeError> {
        let returned_hook = self.returned_hook.take();
        if !self.error_handlers.pending.is_empty() {
            self.drain_error_handlers().await?;
            // What the instruction stored replaced a last reference.
            if self.destructors_due() {
                Box::pin(self.run_destructors()).await?;
            }
        }
        if self.output_pending() {
            self.drain_output().await?;
        }
        if let Some(returned) = returned_hook {
            self.resume_property_hook(returned).await?;
            // `$this->hooked[9]`: the read went on here, and its result waits
            // for the handler of what it reported.
            if !self.error_handlers.pending.is_empty() {
                self.drain_error_handlers().await?;
                if self.destructors_due() {
                    Box::pin(self.run_destructors()).await?;
                }
            }
        }
        while self.native_loop_waits() {
            if !self.error_handlers.pending.is_empty() {
                self.drain_error_handlers().await?;
            }
            if self.generator_releases_pending() {
                Box::pin(self.drain_released_generators()).await?;
            } else if self.destructors_due() {
                Box::pin(self.run_destructors()).await?;
            }
            self.continue_waiting_native_loop().await?;
            // The built-in may be done, and have let go of its arguments.
            if self.destructors_due() {
                Box::pin(self.run_destructors()).await?;
            }
        }
        self.refresh_pending_callbacks();
        Ok(())
    }

    pub(crate) fn refresh_pending_callbacks(&mut self) {
        self.pending_callbacks = !self.error_handlers.pending.is_empty()
            || self.output_pending()
            || self.returned_hook.is_some()
            || self.native_loop_waits();
    }

    /// Backward branches consume the same fairness budget as calls.
    pub(crate) fn backward(&self, target: Target) -> bool {
        self.current()
            .is_some_and(|frame| target.index() < frame.ip())
    }

    /// Reject a target outside the current function as an internal PHP error.
    pub(crate) fn jump(&mut self, target: Target) -> Result<(), NativeError> {
        let length = self
            .current()
            .map_or(0, |frame| frame.function().instructions.len());
        match self.call_stack.current_mut() {
            Some(frame) if target.index() < length => {
                frame.set_ip(target.index());
                Ok(())
            }
            _ => Err(internal_error!("invalid jump")),
        }
    }
}

#[cfg(test)]
mod future_sizes {
    //! Every re-entry of the interpreter from native code (a callback, a
    //! generator) boxes [`Vm::execution_path`], and every exit of the
    //! interpreter loop to a native call builds the future of
    //! [`Vm::finish_native_window_at`] inside it. Each byte of these futures
    //! is allocated and copied on those paths, so rare work (an exception,
    //! a destructor, a property hook, a class miss) runs in futures boxed
    //! on their own, and an asynchronous native body in the one its handler
    //! boxed. These limits keep it that way: a new `.await` that makes one
    //! of them larger belongs in a `Box::pin`. The same goes for
    //! [`Vm::resume`], which is part of the future of every web request.

    use std::mem::size_of_val;
    use std::sync::Arc;

    use phera_extension_api::Registry;
    use phera_value::Value;

    use crate::Vm;
    use crate::calls::callback_binding::ArgumentOrigin;

    #[test]
    fn interpreter_futures_stay_small() {
        let mut vm = Vm::new(Arc::new(Registry::new()));
        let mut work = 0;
        let mut pending = None;
        let callable = Value::Null;
        // One statement each: every future borrows the VM.
        let execution = size_of_val(&vm.execution_path::<false>(0, 0, None));
        let frames = size_of_val(&vm.interpret_frames::<false>(0, &mut work, &mut pending));
        let window = size_of_val(&vm.finish_native_window_at(None));
        let native = size_of_val(&vm.finish_native_window());
        let callback = size_of_val(&vm.finish_callback(Ok(()), 0, 0, ArgumentOrigin::Php));
        let autoload = size_of_val(&vm.autoload_callable(&callable));
        let request = size_of_val(&vm.resume());
        let sizes = [
            ("execution_path", execution, 512),
            ("interpret_frames", frames, 384),
            ("finish_native_window_at", window, 224),
            ("finish_native_window", native, 240),
            ("finish_callback", callback, 512),
            ("autoload_callable", autoload, 96),
            ("resume", request, 1280),
        ];
        for (name, size, limit) in sizes {
            assert!(
                size <= limit,
                "the future of `{name}` is {size} bytes, over its limit of {limit}"
            );
        }
    }
}
