//! `Call` turns a prepared argument window into a running frame.
//!
//! The arguments are already in the callee's registers (`Send` put them
//! there). Entering checks what can only be checked once every argument is
//! known (missing arguments, deferred type coercions, variadics) and pushes
//! a frame of the call's kind; `$this` and a closure are in the window
//! already. User code never recurses through the Rust stack.

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{FunctionId, Instruction, Reg};
use phera_extension_api::NativeError;
use phera_value::{ArrayKey, Object, PhpArray, PhpString, Value};

use crate::Vm;
use crate::calls::call_view::{ArgumentSlots, CallView};
use crate::calls::callback_binding::ArgumentOrigin;
use crate::calls::execution_loop::BatchExit;
use crate::calls::frame::Frame;
use crate::calls::prepared_call::{CallDetails, CallFlags, CallKind, PreparedCall, PreparedCallee};
use crate::calls::window_context::WindowContext;
use crate::code_table::FunctionIndex;
use crate::diagnostics::SourceLocation;

pub(crate) enum CallEntry {
    Php,
    Native,
    /// An argument needs PHP code first (`Vm::prepare_call_arguments`).
    PrepareArguments,
}

impl Vm {
    /// Attach a worker recorder before executing PHP. Snapshot forks start with fresh counters.
    pub fn set_hot_profile(&mut self, worker: Rc<crate::hot_profile::HotProfileWorker>) {
        self.code.set_hot_profile(worker);
    }

    pub(crate) fn push_php_frame(&mut self, frame: Frame) {
        self.code.record_hot_if_enabled(frame.function);
        self.call_stack.push(frame);
    }

    /// A resolved method with an exact positional argument list can create the
    /// running window directly. Other arguments need the ordinary binder.
    pub(crate) fn enter_exact_method(
        &mut self,
        function: FunctionIndex,
        receiver: &Shared<Object>,
        argument: Option<&Value>,
        destination: Option<Reg>,
    ) -> Result<bool, NativeError> {
        let facts = self.code.facts(function);
        let count = usize::from(argument.is_some());
        if facts.parameters as usize != count
            || facts.shape != crate::function_facts::FunctionShape::Plain
            || argument.is_some_and(|value| {
                !facts.takes_value(0)
                    || (facts.is_typed(0)
                        && !self.code.parameter_masks(function)[0]
                            .intersects(crate::types::own_type(value)))
            })
        {
            return Ok(false);
        }
        self.check_frame_limit()?;
        let base = self.registers.len() + 1;
        self.registers.grow_to(base + facts.registers as usize);
        self.registers
            .put(base - 1, Value::Object(receiver.clone()));
        if let Some(argument) = argument {
            self.registers.put(base, argument.clone());
        }
        self.push_php_frame(Frame::of_kind(
            function,
            CallKind::Method,
            base,
            destination,
        ));
        self.check_nested_call()?;
        Ok(true)
    }

    /// Enter ordinary PHP frames directly. Native calls and arguments whose
    /// check must run PHP code are left for the asynchronous interpreter.
    pub(crate) fn enter_prepared_call(
        &mut self,
        destination: Option<Reg>,
    ) -> Result<CallEntry, NativeError> {
        let call = self.call_stack.top_call()?;
        if call.callee == PreparedCallee::General {
            if !call.flags.contains(CallFlags::MAGIC) {
                return Ok(CallEntry::Native);
            }
            self.expand_magic_call()?;
        } else if call.flags.contains(CallFlags::CODE_ARGUMENT)
            && self.arguments_need_code(self.argument_origin)
        {
            return Ok(CallEntry::PrepareArguments);
        }
        self.check_frame_limit()?;
        let (call, details) = self.call_stack.pop_call()?;
        self.enter_call(call, details, destination)?;
        Ok(CallEntry::Php)
    }

    /// `CallDirect` when the interpreter loop's quick entry does not apply
    /// (an argument to convert, too few arguments, a variadic): send the
    /// argument registers as an ordinary prepared call and enter that.
    pub(crate) fn call_direct_general(
        &mut self,
        declared: FunctionId,
        args: Reg,
        count: u16,
        destination: Reg,
        by_copy: bool,
        work: &mut usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        let frame = self
            .current()
            .ok_or_else(|| internal_error!("call without frame"))?;
        let from = frame.base() + args.index();
        let first = self.code.facts(frame.frame.function).unit_first;
        let (function, _) = self
            .code
            .declared_facts(first, declared.index())
            .ok_or_else(|| internal_error!("direct call target"))?;
        self.prepare_php_call(function);
        for index in 0..count as usize {
            // Every parameter of a direct call takes a value (the compiler
            // makes no direct call to a function with a by-reference
            // parameter), so a reference that a call returned straight into
            // the argument area is read here: `grow(refret())` must not
            // change the variable `refret` returned.
            let value = if by_copy {
                self.read_local(Reg(args.0 + index as u16))
            } else {
                match self.registers.take(from + index) {
                    reference @ Value::Reference(_) => reference.deref().clone(),
                    value => value,
                }
            };
            self.store_sent_value(index, value)?;
        }
        *work += 1;
        match self.enter_prepared_call(Some(destination))? {
            CallEntry::Php => Ok(None),
            CallEntry::PrepareArguments => Ok(Some(BatchExit::BindCall(destination))),
            CallEntry::Native => Err(internal_error!("native direct PHP call")),
        }
    }

    /// Bind the arguments, then push the frame. The frame is pushed even when
    /// binding fails, so that the error's trace shows the call.
    fn enter_call(
        &mut self,
        call: PreparedCall,
        details: Option<CallDetails>,
        destination: Option<Reg>,
    ) -> Result<(), NativeError> {
        let PreparedCallee::Php(function) = call.callee else {
            return Err(internal_error!("native target in PHP entry"));
        };
        let details = details.unwrap_or_default();
        let slots = CallView::new(
            &self.code,
            call,
            details.callee.as_ref(),
            Some(&details.named),
        )
        .slots();
        let extra_named = details.named.extra;
        let closure = details.named.invoked;
        let internal = call.flags.contains(CallFlags::INVOKE);
        let origin = match internal {
            true => ArgumentOrigin::Callback,
            false => self.argument_origin,
        };
        // `$closure->__invoke(...)`; PHP itself calls `offsetGet()` and its
        // like without a frame between.
        let invoked = call
            .flags
            .contains(CallFlags::TRACED_INVOKE)
            .then(|| self.sent_values(&call, slots, &extra_named));
        let is_variadic = self.code.function(function).argument_layout
            == phera_bytecode::ArgumentLayout::Variadic;
        let parameters = usize::from(self.code.facts(function).parameters);
        // The frame itself can count most surplus arguments.
        let surplus = (call.sent as usize)
            .checked_sub(parameters)
            .filter(|&surplus| {
                call.sent == call.counted
                    && surplus <= Frame::MAX_SURPLUS
                    && (is_variadic || surplus > 0)
            });
        let arguments = match surplus {
            Some(_) => None,
            None => self.window_argument_facts(function, &call),
        };
        let mut announced = call.flags.contains(CallFlags::ANNOUNCED);
        self.diagnostic_reporter.muted = call.flags.contains(CallFlags::CHECKED_ONCE);
        let result = self.with_argument_origin(origin, |vm| {
            vm.bind_window(function, &call, slots, &extra_named, &mut announced)
        });
        self.diagnostic_reporter.muted = false;
        let mut frame = Frame::of_kind(function, call.kind, call.base(), destination);
        if let Some(surplus) = surplus {
            frame = frame.with_surplus(surplus);
        }
        if result.is_ok() {
            self.code.record_hot_if_enabled(function);
        }
        self.call_stack.push(frame);
        if let Some(called) = call.called {
            self.call_stack.set_called(called);
        }
        if let Some(arguments) = arguments {
            self.call_stack.current_extras_mut().arguments = arguments;
        }
        if invoked.is_some() {
            self.call_stack.current_extras_mut().invoked = invoked.map(|arguments| {
                Box::new(super::frame_extras::Invoked {
                    arguments,
                    bound: false,
                    closure,
                })
            });
        }
        if announced {
            self.call_stack.current_extras_mut().announced = true;
        }
        if result.is_err() {
            let parameters = &self.code.function(function).parameters;
            let refused = parameters.get(self.bound_parameter as usize);
            self.call_stack.current_extras_mut().refused_at = refused.map(|it| it.line);
        }
        if is_variadic && let Some(index) = parameters.checked_sub(1) {
            let collected = if result.is_err() && (self.bound_parameter as usize) < index {
                // Binding stopped before the list was made. The trace still
                // shows what the call passed: `f(zz: 1)`.
                let passed = self.passed_variadic(&call, slots, index, &extra_named);
                Some(Shared::new(passed))
            } else {
                match self.registers.value_at(slots.base + index) {
                    Some(Value::Array(collected)) => Some(collected.clone()),
                    _ => None,
                }
            };
            if let Some(collected) = collected {
                let window = slots.slot(parameters);
                self.registers.put(window - 1, Value::Array(collected));
                if result.is_ok() {
                    self.registers.truncate(window);
                }
            }
        }
        result
    }

    /// The arguments of a prepared call as they were sent, those a variadic
    /// parameter collects by name last.
    #[inline(never)]
    fn sent_values(
        &self,
        call: &PreparedCall,
        slots: ArgumentSlots,
        extra_named: &[(usize, PhpString)],
    ) -> Shared<PhpArray> {
        let sent = call.sent as usize;
        let value = |index| {
            self.registers
                .one(slots.slot(index))
                .as_slice()
                .first()
                .cloned()
        };
        let positional = (0..sent).filter(|index| !extra_named.iter().any(|(at, _)| at == index));
        let mut values = PhpArray::from_values(positional.filter_map(value).flatten(), sent);
        for (index, name) in extra_named {
            if let Some(value) = value(*index).flatten() {
                values.insert(ArrayKey::String(name.clone()), value);
            }
        }
        Shared::new(values)
    }

    /// The window of a prepared call to PHP code, to read its `$this`,
    /// closure and class context while its arguments are bound.
    pub(crate) fn prepared_context(
        &self,
        function: FunctionIndex,
        call: &PreparedCall,
    ) -> WindowContext<'_> {
        WindowContext {
            kind: call.kind,
            function,
            base: call.base(),
            called: call.called,
            code: &self.code,
            registers: &self.registers,
            classes: &self.classes,
        }
    }

    /// Whether the function just entered is one PHP calls from native code,
    /// nested too deep. Its frame has not run an instruction, so the error
    /// is raised where PHP raises it.
    #[inline]
    pub(crate) fn check_nested_call(&mut self) -> Result<(), NativeError> {
        if std::mem::take(&mut self.refuse_next_call) || self.call_stack.nests_too_deep(&self.code)
        {
            return Err(self.recursion_error());
        }
        Ok(())
    }

    /// What ends a recursion that is too deep.
    #[cold]
    pub(crate) fn recursion_error(&mut self) -> NativeError {
        let line = self.first_line();
        let location = SourceLocation {
            line: line.unwrap_or_default(),
            ..self.location()
        };
        let error = NativeError::error(phera_value::stack::overflow_message());
        let previous = self.diagnostic_location.replace(location);
        let error = self.materialize_error(error);
        self.diagnostic_location = previous;
        error
    }

    /// Checks `memory_limit` against tracked allocations, long traces, live objects, and VM buffers.
    #[inline]
    pub(crate) fn check_memory_limit(&mut self) -> Result<(), NativeError> {
        let limit = self.call_stack.memory.limit();
        if limit == u64::MAX {
            return Ok(());
        }
        let extra = self.vm_buffer_bytes();
        if self
            .call_stack
            .memory
            .exceeds_limit(self.object_ids.live(), extra)
        {
            return Err(self.memory_error());
        }
        Ok(())
    }

    #[inline]
    pub(crate) fn vm_buffer_bytes(&self) -> u64 {
        (self.registers.heap_bytes() + self.output.capacity()) as u64
    }

    /// The fatal error of a recursion or allocation that took more than `memory_limit`.
    #[cold]
    #[inline(never)]
    pub(crate) fn memory_error(&mut self) -> NativeError {
        let message = self.call_stack.memory.message();
        self.call_stack.memory.mark_exhausted();
        phera_value::memory::clear_exceeded_for(&self.call_stack.memory.budget());
        self.set_hidden_fatal_status();
        self.fatal_error(1, message, self.location())
    }

    /// Like [`Self::memory_error`], keeping the failing native function at the top of the trace.
    #[cold]
    #[inline(never)]
    pub(crate) fn memory_native_error(&mut self, name: &str, arguments: &[Value]) -> NativeError {
        let message = self.call_stack.memory.message();
        self.call_stack.memory.mark_exhausted();
        phera_value::memory::clear_exceeded_for(&self.call_stack.memory.budget());
        self.set_hidden_fatal_status();
        self.fatal_native_error(1, message, name, arguments)
    }

    /// The line the current function goes on at. For one that has just been
    /// entered that is the first line PHP runs: the default of the first
    /// parameter that was not passed, else the body, else, when PHP checks
    /// the types of the arguments first, the declaration.
    fn first_line(&self) -> Option<usize> {
        let frame = self.current()?;
        let function = frame.function();
        let mut first = frame.ip();
        if first == 0 && function.parameters.iter().any(|it| it.ty.is_some()) {
            return function.parameters.first().map(|it| it.line as usize);
        }
        while let Some(Instruction::ReceiveDefault { param, passed }) =
            function.instructions.get(first)
            && self
                .registers
                .stored_at(frame.base() + param.0 as usize)
                .is_some_and(Option::is_some)
        {
            first = passed.0 as usize;
        }
        function.lines.get(first).map(|&line| line as usize)
    }

    /// PHP frame depth is independent of the Rust stack and checked before committing entry.
    pub(crate) fn check_frame_limit(&self) -> Result<(), NativeError> {
        if self.call_stack.depth() >= self.frame_limit {
            return Err(NativeError::error(format!(
                "Maximum call stack depth of {} exceeded",
                self.frame_limit,
            )));
        }
        Ok(())
    }
}
