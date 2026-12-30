//! Move just the generator's own register window and the state that points into it.
//!
//! ```php
//! function sample($items) { foreach ($items as $item) printf('%s', yield $item); }
//! ```
//!
//! Here the active foreach and the unfinished printf call both survive a yield.

use phera_extension_api::NativeError;
use phera_value::Shared;
use phera_value::Value;

use crate::{
    Vm,
    calls::{
        call_stack::CallStack,
        call_state::CallTarget,
        execution_loop::Machine,
        frame::{Frame, IteratorState, Walked},
        frame_extras::FrameExtras,
        prepared_call::{CallDetails, CallKind, PreparedCall, PreparedCallee},
        registers::Registers,
    },
    classes::Invocation,
    closures::PendingCapture,
    exception_unwind::left_iterators,
    finally::SavedFinally,
    iterators::Iterators,
};

/// A suspended generator's frame. It stays in its generator: resuming swaps
/// the values it holds onto the stacks, and a `yield` swaps them back into the
/// same buffers. While the generator runs, and once it has ended, only the
/// buffers are left here.
pub(super) struct Activation {
    /// Its base is where the window starts in `registers`.
    pub(super) frame: Frame,
    registers: Registers,
    /// The running `foreach` loops, when `frame` is marked as having some.
    iterators: Iterators,
    /// What few generators have when they yield.
    rest: Option<Box<Rest>>,
}

/// The unfinished work of a generator that yielded in the middle of it.
/// Positions are relative to the start of its window.
struct Rest {
    extras: Option<FrameExtras>,
    calls: Vec<(PreparedCall, Option<CallDetails>)>,
    finally: Vec<SavedFinally>,
    captures: Vec<PendingCapture>,
    /// The error reporting masks of the `@` it yielded in.
    silence: Vec<i64>,
}

/// How the registers of a generator's function are divided.
#[derive(Clone, Copy)]
pub(super) struct Window {
    /// The variables come first, then the temporaries.
    locals: u16,
    registers: u16,
}

impl Window {
    #[inline]
    pub(super) fn of(function: &phera_bytecode::Function) -> Self {
        Self {
            locals: u16::try_from(function.locals.len()).unwrap_or(u16::MAX),
            registers: function.registers,
        }
    }
}

/// The object that a running loop may have the only hold on. What the other
/// loops walk is in a temporary too.
fn walked_object(running: &IteratorState) -> Option<Value> {
    let object = match &running.walked {
        Walked::Traversal { cursor, .. } => cursor.generator()?,
        Walked::Iterator(walk) => &walk.object,
        _ => return None,
    };
    Some(Value::Object(object.clone()))
}

/// Moves what is in the registers of `range` to `values`.
fn take(values: &mut Vec<Value>, registers: &mut Registers, range: std::ops::Range<usize>) {
    values.extend(range.filter_map(|index| registers.take_defined(index)));
}

impl Activation {
    /// The place for the frame of a generator that is about to be suspended
    /// for the first time.
    pub(super) fn new(frame: Frame) -> Self {
        Self {
            frame,
            registers: Registers::new(),
            iterators: Iterators::new(0),
            rest: None,
        }
    }

    /// Takes the frame out of a generator that is being released.
    pub(super) fn take(&mut self) -> Self {
        let empty = Self::new(self.frame);
        std::mem::replace(self, empty)
    }

    /// Whether the generator yielded inside `@`.
    pub(super) fn is_silenced(&self) -> bool {
        self.rest
            .as_ref()
            .is_some_and(|rest| !rest.silence.is_empty())
    }

    /// The copy for a fork of a snapshot: the generator's own register
    /// window and the calls it was preparing, with every value copied.
    pub(super) fn forked(&self, fork: &mut phera_value::Fork<'_>) -> Result<Self, String> {
        use crate::snapshot::ForkCopy;
        let rest = match &self.rest {
            None => None,
            Some(rest) if !rest.finally.is_empty() => {
                return Err("it is suspended inside a finally block".into());
            }
            Some(rest) => Some(Box::new(Rest {
                extras: rest.extras.as_ref().map(|extras| extras.fork_copy(fork)),
                calls: rest
                    .calls
                    .iter()
                    .map(|(call, details)| (*call, details.fork_copy(fork)))
                    .collect(),
                finally: Vec::new(),
                captures: rest
                    .captures
                    .iter()
                    .map(|capture| PendingCapture {
                        base: capture.base,
                        value: capture.value.fork_copy(fork),
                    })
                    .collect(),
                silence: rest.silence.clone(),
            })),
        };
        Ok(Activation {
            frame: self.frame,
            registers: self.registers.fork_copy(fork),
            iterators: self.iterators.fork_copy(fork),
            rest,
        })
    }

    /// What an abandoned generator still holds, the first one to release
    /// last. PHP lets go of its variables, `$this`, the arguments past its
    /// parameters, the calls it was preparing (the innermost first, `$this`
    /// after the arguments, and then the named ones that a variadic parameter
    /// collects), and then its temporaries and running loops.
    ///
    /// ```php
    /// function rows() { $lock = new Lock; foreach ($this->source() as $row) yield $row; }
    /// foreach ($table->rows() as $row) break;   // $lock, $table, the source
    /// ```
    pub(super) fn into_values(mut self, window: Window) -> Vec<Value> {
        let base = self.frame.base();
        let top = self.registers.len();
        let (locals, end) = (
            base + window.locals as usize,
            base + window.registers as usize,
        );
        if base == 0 && end >= top && self.rest.is_none() && self.iterators.is_empty() {
            // Its variables and then its temporaries, as they are.
            return self.registers.take_frame(0, base);
        }
        let (calls, named) = match self.rest.take() {
            Some(rest) => {
                let named = rest.extras.as_ref().and_then(|extras| extras.dynamic_count);
                (rest.calls, named.map_or(end, |count| base + count))
            }
            None => (Vec::new(), end),
        };
        self.leave_receivers(&calls, locals..end);
        let this = self.receiver().cloned();
        let sends = calls.last().map_or(top, |(call, _)| call.start());
        let mut values = Vec::with_capacity(top + 1);
        // Variables made by name (`$$name`) go before the others.
        take(&mut values, &mut self.registers, end..named);
        take(&mut values, &mut self.registers, base..locals);
        take(&mut values, &mut self.registers, 0..base);
        take(&mut values, &mut self.registers, named..sends);
        self.leave_calls(calls, this.as_ref(), &mut values);
        self.leave_temporaries(window, sends, &mut values);
        values.reverse();
        values
    }

    /// Releases the temporaries below `sends`, where the arguments of the
    /// unfinished calls start, and the running loops, by number.
    fn leave_temporaries(&mut self, window: Window, sends: usize, values: &mut Vec<Value>) {
        let base = self.frame.base();
        let end = base + window.registers as usize;
        // The compiler gives a loop the number of the temporary it takes the
        // place of, which need not be in the window.
        for number in window.locals..=u16::MAX {
            let index = base + number as usize;
            if index >= end && self.iterators.is_empty() {
                break;
            }
            if index < end.min(sends) {
                values.extend(self.registers.take_defined(index));
            }
            if let Some(running) = self.iterators.remove(&number) {
                values.extend(walked_object(&running));
            }
        }
    }

    /// What the temporaries and the running loops hold, by number. For a
    /// generator without unfinished calls.
    pub(super) fn leave_loops(&mut self, window: Window) -> Vec<Value> {
        let mut values = Vec::new();
        self.leave_temporaries(window, self.registers.len(), &mut values);
        values
    }

    /// Releases the calls that were being prepared, the innermost first.
    fn leave_calls(
        &mut self,
        calls: Vec<(PreparedCall, Option<CallDetails>)>,
        this: Option<&Shared<phera_value::Object>>,
        values: &mut Vec<Value>,
    ) {
        let mut sent = self.registers.len();
        for (call, details) in calls {
            let (start, first) = (call.start(), call.base());
            // PHP runs no destructor for an object it did not construct.
            if (call.kind == CallKind::Constructor || call.callee == PreparedCallee::Constructed)
                && let Some(Some(Value::Object(object))) = self.registers.stored_at(start)
            {
                object.mark_destructed();
            }
            let CallDetails { callee, named } = details.unwrap_or_default();
            // A built-in method and `__call` keep their object here.
            let context = callee.and_then(|callee| match callee.target {
                CallTarget::Method { context, .. } => Some(context),
                CallTarget::Magic(magic) => Some(magic.context.clone()),
                _ => None,
            });
            let receiver = context.and_then(|context| {
                let receiver = context.receiver?;
                if context.invocation == Invocation::Constructor {
                    receiver.mark_destructed();
                }
                let own = this.is_some_and(|this| Shared::ptr_eq(this, &receiver));
                (!own).then_some(Value::Object(receiver))
            });
            take(values, &mut self.registers, first..sent);
            // The arguments that a variadic parameter collects by name came
            // after all others.
            let collected = values.split_off(values.len().saturating_sub(named.extra.len()));
            take(values, &mut self.registers, start..first);
            values.extend(receiver);
            values.extend(collected);
            sent = start;
        }
    }

    /// What an abandoned generator lets go of on its way from the `yield` to
    /// a `finally` block, the first one to release last: its unfinished calls,
    /// and the temporaries and the loops inside the `try`.
    ///
    /// ```php
    /// try { foreach (rows() as $row) yield $row; } finally { echo 'done'; }   // rows(), 'done'
    /// ```
    pub(super) fn leave_try(
        &mut self,
        window: Window,
        function: &phera_bytecode::Function,
        handler: usize,
        target: phera_bytecode::Target,
    ) -> Vec<Value> {
        let base = self.frame.base();
        let Some(handler) = function.handlers.get(handler) else {
            return Vec::new();
        };
        let loops = match self.iterators.is_empty() {
            true => Vec::new(),
            false => left_iterators(&function.instructions, target.index()),
        };
        let calls = match &mut self.rest {
            Some(rest) => {
                rest.captures.clear();
                std::mem::take(&mut rest.calls)
            }
            None => Vec::new(),
        };
        let mut values = Vec::new();
        if !calls.is_empty() {
            let temporaries = base + window.locals as usize..base + window.registers as usize;
            self.leave_receivers(&calls, temporaries);
            let this = self.receiver().cloned();
            self.leave_calls(calls, this.as_ref(), &mut values);
        }
        let cleanup = &handler.cleanup;
        if loops.is_empty() {
            let held = cleanup.iter().map(|register| base + register.index());
            values.extend(held.filter_map(|index| self.registers.take_defined(index)));
            values.reverse();
            return values;
        }
        let mut numbers: Vec<u16> = cleanup.iter().map(|register| register.0).collect();
        numbers.extend(loops.iter().map(|iterator| iterator.0));
        numbers.sort_unstable();
        numbers.dedup();
        for number in numbers {
            if cleanup.iter().any(|register| register.0 == number) {
                values.extend(self.registers.take_defined(base + number as usize));
            }
            if loops.iter().any(|iterator| iterator.0 == number)
                && let Some(running) = self.iterators.remove(&number)
            {
                values.extend(walked_object(&running));
                if let Walked::Reference { walk, subject, .. } = running.walked
                    && let Some(Some(subject)) = self.registers.stored_at(base + subject.index())
                {
                    crate::iteration::end_walk(walk, subject);
                }
            }
        }
        values.reverse();
        values
    }

    /// Leaves each unfinished method call the only one to hold its object: a
    /// temporary in `temporaries` can have it too. `$this->call(...)` does not
    /// hold `$this` in PHP.
    fn leave_receivers(
        &mut self,
        calls: &[(PreparedCall, Option<CallDetails>)],
        temporaries: std::ops::Range<usize>,
    ) {
        for (call, details) in calls {
            let described = details
                .as_ref()
                .and_then(|details| details.callee.as_ref())
                .and_then(|callee| match &callee.target {
                    CallTarget::Method { context, .. } => context.receiver.clone(),
                    CallTarget::Magic(magic) => magic.context.receiver.clone(),
                    _ => None,
                });
            let receiver = match (described, self.registers.stored_at(call.start())) {
                (Some(receiver), _) => receiver,
                (None, Some(Some(Value::Object(receiver)))) if call.kind == CallKind::Method => {
                    receiver.clone()
                }
                _ => continue,
            };
            let own = self
                .receiver()
                .is_some_and(|this| Shared::ptr_eq(this, &receiver));
            for index in temporaries.clone().chain(own.then_some(call.start())) {
                if let Some(Some(Value::Object(object))) = self.registers.stored_at(index)
                    && Shared::ptr_eq(object, &receiver)
                {
                    drop(self.registers.take_defined(index));
                }
            }
        }
    }

    /// The registers and the running `foreach` loops, for the instructions
    /// that need no more than those.
    #[inline(always)]
    pub(super) fn window(&mut self) -> Option<(crate::calls::registers::Tail<'_>, &mut Iterators)> {
        if self.rest.is_some() || self.frame.has_extras() {
            return None;
        }
        Some((
            self.registers.tail_mut(self.frame.base()),
            &mut self.iterators,
        ))
    }

    /// Ends a frame that has only its registers left to release, in the order
    /// of a `return`, and answers what is in `source` (null without one).
    /// `None`, with nothing changed, when it has more, or no value there.
    #[inline]
    pub(super) fn finish<const GUARDED: bool>(
        &mut self,
        ids: &phera_value::ObjectIds,
        source: Option<phera_bytecode::Reg>,
    ) -> Option<Value> {
        if self.rest.is_some() || self.frame.has_side_state() {
            return None;
        }
        let base = self.frame.base();
        let value = match source {
            Some(source) => {
                let value = self.registers.stored_at(base + source.index())?;
                value.as_ref()?.deref().clone()
            }
            None => Value::Null,
        };
        if GUARDED {
            self.registers.release_frame(ids, 0, base);
        } else {
            self.registers.release_returned(0, base);
        }
        Some(value)
    }

    pub(super) fn receiver(&self) -> Option<&Shared<phera_value::Object>> {
        let slot = self.frame.base().checked_sub(1)?;
        match self.registers.stored_at(slot)?.as_ref()? {
            Value::Object(object) => Some(object),
            _ => None,
        }
    }

    pub(super) fn trace_arguments(
        &self,
        code: &crate::code_table::CodeTable,
    ) -> crate::exception_traces::TraceArguments {
        let function = code.function(self.frame.function);
        let base = self.frame.base();
        let slots = self
            .registers
            .values(base, self.registers.len().saturating_sub(base));
        let extras = self.rest.as_ref().and_then(|rest| rest.extras.as_ref());
        let arguments = extras.map(|extras| extras.arguments).unwrap_or_default();
        let passed = if function.argument_layout == phera_bytecode::ArgumentLayout::Variadic {
            arguments.count
        } else {
            arguments.supplied
        };
        let supplied = passed.unwrap_or_else(|| self.frame.arguments(function.parameters.len()));
        let count = extras
            .and_then(|extras| extras.dynamic_count)
            .unwrap_or(code.facts(self.frame.function).registers as usize);
        let is_variadic = function.argument_layout == phera_bytecode::ArgumentLayout::Variadic;
        let collected = match slots.get(count - 1) {
            Some(Some(Value::Array(collected))) if is_variadic => Some(&**collected),
            _ => None,
        };
        let surplus = supplied.saturating_sub(function.parameters.len());
        let extra = match is_variadic {
            true => &[],
            false => slots.get(count..count + surplus).unwrap_or_default(),
        };
        crate::exception_traces::snapshot_arguments(
            code,
            self.frame.function,
            supplied,
            &slots,
            extra,
            collected,
        )
    }

    /// Empties the register that receives what a `yield` evaluates to.
    #[inline]
    pub(super) fn clear_result(&mut self, destination: phera_bytecode::Reg) {
        if let Some(slot) = self
            .registers
            .slot_mut_at(self.frame.base() + destination.index())
        {
            *slot = None;
        }
    }

    pub(super) fn set_result(
        &mut self,
        destination: phera_bytecode::Reg,
        value: Value,
    ) -> Result<(), NativeError> {
        let slot = self
            .registers
            .slot_mut_at(self.frame.base() + destination.index())
            .ok_or_else(|| internal_error!("generator result register"))?;
        *slot = Some(value);
        Ok(())
    }
}

/// The stacks a running frame has its state on, borrowed from the VM or from
/// its interpreter loop.
pub(super) struct Stacks<'a> {
    pub(super) calls: &'a mut CallStack,
    pub(super) registers: &'a mut Registers,
    finally: &'a mut Vec<SavedFinally>,
    captures: &'a mut Vec<PendingCapture>,
}

impl Vm {
    pub(super) fn stacks(&mut self) -> Stacks<'_> {
        Stacks {
            calls: &mut self.call_stack,
            registers: &mut self.registers,
            finally: &mut self.finally_stack,
            captures: &mut self.closure_captures,
        }
    }
}

impl Machine<'_> {
    pub(super) fn stacks(&mut self) -> Stacks<'_> {
        Stacks {
            calls: self.stack,
            registers: self.registers,
            finally: self.finally_stack,
            captures: self.captures,
        }
    }
}

impl Stacks<'_> {
    /// Moves the frame on top into `activation`, with everything it holds.
    /// The masks of an open `@` are the caller's to add
    /// ([`Vm::suspend_generator_frame`]).
    #[inline]
    pub(super) fn suspend(&mut self, activation: &mut Activation) -> Result<(), NativeError> {
        let frame = *self
            .calls
            .current()
            .ok_or_else(|| internal_error!("generator frame"))?;
        let (start, base) = (frame.start(), frame.base());
        if frame.has_extras()
            || frame.has_called()
            || self.calls.has_calls_from(start)
            || self
                .finally
                .last()
                .is_some_and(|entry| entry.frame_base >= base)
            || self
                .captures
                .last()
                .is_some_and(|capture| capture.base >= base)
        {
            activation.rest = Some(self.suspend_rest(start, base)?);
        }
        activation.frame = self
            .calls
            .park_frame(&mut activation.iterators)
            .ok_or_else(|| internal_error!("generator frame"))?
            .moved_to(base - start);
        self.registers.detach(start, &mut activation.registers)
    }

    #[cold]
    #[inline(never)]
    fn suspend_rest(&mut self, start: usize, base: usize) -> Result<Box<Rest>, NativeError> {
        let mut calls = Vec::new();
        while self.calls.has_calls_from(start) {
            let (call, details) = self.calls.pop_call()?;
            calls.push((call.moved_to(call.base() - start), details));
        }
        let extras = self.calls.take_extras();
        let finally = self
            .finally
            .partition_point(|entry| entry.frame_base < base);
        let captures = self.captures.partition_point(|entry| entry.base < base);
        Ok(Box::new(Rest {
            extras,
            calls,
            finally: self.finally.drain(finally..).collect(),
            captures: self.captures.drain(captures..).collect(),
            silence: Vec::new(),
        }))
    }

    /// Puts the frame of `activation` on top, to run from where it is. The
    /// masks of the `@` it was suspended in are the caller's to put back
    /// ([`Activation::is_silenced`]).
    #[inline]
    pub(super) fn resume(&mut self, activation: &mut Activation) {
        let start = self.registers.len();
        let base = start + activation.frame.base();
        self.registers.attach(&mut activation.registers);
        self.calls.restore_frame(
            activation.frame.moved_to(base).as_callback(),
            &mut activation.iterators,
        );
        if let Some(rest) = activation.rest.take() {
            self.resume_rest(*rest, start, base);
        }
    }

    #[cold]
    #[inline(never)]
    fn resume_rest(&mut self, mut rest: Rest, start: usize, base: usize) {
        if let Some(extras) = rest.extras {
            *self.calls.current_extras_mut() = extras;
        }
        while let Some((call, details)) = rest.calls.pop() {
            self.calls
                .restore_call(call.moved_to(call.base() + start), details);
        }
        for mut entry in rest.finally {
            entry.frame_base = base;
            self.finally.push(entry);
        }
        for mut capture in rest.captures {
            capture.base = base;
            self.captures.push(capture);
        }
    }
}

impl Vm {
    /// Suspends the generator frame on top. The masks of an open `@`, those
    /// past `silence`, go with it.
    pub(super) fn suspend_generator_frame(
        &mut self,
        activation: &mut Activation,
        silence: usize,
    ) -> Result<(), NativeError> {
        let silence = self.diagnostic_reporter.suspend_silence(silence);
        self.stacks().suspend(activation)?;
        if !silence.is_empty() {
            activation
                .rest
                .get_or_insert_with(|| {
                    Box::new(Rest {
                        extras: None,
                        calls: Vec::new(),
                        finally: Vec::new(),
                        captures: Vec::new(),
                        silence: Vec::new(),
                    })
                })
                .silence = silence;
        }
        Ok(())
    }

    pub(super) fn restore_generator_frame(&mut self, activation: &mut Activation) {
        if let Some(rest) = &mut activation.rest {
            self.diagnostic_reporter
                .resume_silence(std::mem::take(&mut rest.silence));
        }
        self.stacks().resume(activation);
    }
}
