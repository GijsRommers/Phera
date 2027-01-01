//! Calls and returns that the interpreter loop makes without the VM.
//!
//! ```php
//! function add(int $a, int $b): int { return $a + $b; }   // CallDirect
//! $sum += $point->add($i, 2);                              // InitMethodCall, Send, Call
//! ```
//!
//! Each step here checks that its case is the plain one (a public method
//! found in the class's table, an argument that passes its parameter type's
//! bit test, a frame with nothing unusual to release) and otherwise answers
//! [`Step::Slow`] without having changed anything, so that `Vm::execute`
//! runs the instruction with every PHP rule.

use phera_bytecode::{FunctionId, Instruction, Reg, TypeMask};
use phera_value::Value;

use crate::calls::call_state::CallTarget;
use crate::calls::discarded_results::{frees_on_drop, result_discarded};
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::frame_extras::IssetEntry;
use crate::calls::prepared_call::{CallFlags, CallKind, PreparedCallee};
use crate::classes::ClassTable;
use crate::code_table::{CodeTable, FunctionIndex, FunctionShape};
use crate::function_facts::FunctionFacts;

impl Machine<'_> {
    /// `CallDirect` to a plain function with valid arguments: move (or copy,
    /// when `by_copy`) the arguments into a new window at the top of the
    /// register stack and push a frame. Anything unusual (too few arguments,
    /// an argument that fails its type's bit test, the frame limit) takes the
    /// general path.
    #[inline(always)]
    pub(crate) fn enter_direct<const GUARDED: bool>(
        &mut self,
        caller: Position,
        unit_first: FunctionIndex,
        declared: FunctionId,
        (args, count, by_copy): (Reg, u16, bool),
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        let Some((function, facts)) = self.code.declared_facts(unit_first, declared.index()) else {
            return Step::Slow;
        };
        let count = count as usize;
        if facts.shape != FunctionShape::Plain
            || count < facts.required as usize
            || count > facts.parameters as usize
            || self.stack.depth() >= self.frame_limit
        {
            return Step::Slow;
        }
        let from = caller.frame.base() + args.index();
        let base = self.registers.len();
        let size = facts.registers as usize;
        if from + count > base || count > size {
            return Step::Slow;
        }
        // Fast path: 1-argument untyped call (`f($k)`, `fibo($n)`, etc.).
        if count == 1
            && facts.typed_parameters() == 0
            && facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF == 0
        {
            let value = if by_copy {
                match self.registers.one(from).as_slice() {
                    [Some(Value::Int(integer))] => Value::Int(*integer),
                    [Some(value)] if !value.is_reference() => crate::fast::duplicate(value),
                    _ => return Step::Slow,
                }
            } else {
                if !self.registers.plain_value(from) {
                    return Step::Slow;
                }
                Value::Null
            };
            self.registers.grow_to(base + size);
            if by_copy {
                self.registers.put_empty(base, value);
            } else {
                self.registers.move_slot(from, base);
            }
            self.publish(caller.ip);
            let mut frame = Frame::new(function, base, Some(destination))
                .with_fast_return(facts.is_fast_return());
            if 1 < facts.parameters as usize {
                frame = frame.with_passed(1);
            }
            self.stack.push(frame);
            *work += 1;
            if *work >= crate::calls::execution_loop::YIELD_AFTER_STEPS {
                *work = 0;
                return Step::Yield;
            }
            return Step::Switched(0);
        }
        self.enter_direct_general::<GUARDED>(
            caller,
            (function, facts),
            (from, base, size, count, by_copy),
            destination,
            work,
        )
    }

    #[inline(never)]
    fn enter_direct_general<const GUARDED: bool>(
        &mut self,
        caller: Position,
        (function, facts): (FunctionIndex, &FunctionFacts),
        (from, base, size, count, by_copy): (usize, usize, usize, usize, bool),
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        let arguments = self.registers.window(from, count);
        let mut typed = facts.typed_parameters();
        if typed == 0 {
            for argument in arguments.iter() {
                let Some(value) = argument.as_ref() else {
                    return Step::Slow;
                };
                if value.is_reference() {
                    return Step::Slow;
                }
            }
        } else {
            for (index, (argument, mask)) in arguments
                .iter()
                .zip(self.code.parameter_masks(function).iter())
                .enumerate()
            {
                let Some(value) = argument.as_ref() else {
                    return Step::Slow;
                };
                if value.is_reference()
                    || (typed & 1 != 0
                        && !mask.intersects(crate::types::own_type(value))
                        && !self.code.function(function).parameters[index]
                            .ty
                            .is_some_and(|declared| {
                                self.class_type_matches(function, declared, value)
                            }))
                {
                    return Step::Slow;
                }
                typed >>= 1;
            }
        }
        if !(GUARDED && !by_copy && self.registers.frees_any(from, from + count))
            && self.may_skip_frame::<GUARDED>()
            && let Some(value) = if facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF != 0 {
                self.direct_leaf_value(function, facts, arguments)
            } else if count < usize::from(facts.parameters) {
                self.default_binary_value(function, facts, arguments)
            } else {
                None
            }
        {
            if !by_copy {
                self.registers.clear_arguments(from, count);
            }
            self.work = *work;
            let step = self.finish_leaf::<GUARDED>(caller, destination, value, function);
            *work = self.work;
            return step;
        }
        self.registers.grow_to(base + size);
        self.registers
            .transfer_arguments(from, base, count, by_copy);
        self.publish(caller.ip);
        let mut frame =
            Frame::new(function, base, Some(destination)).with_fast_return(facts.is_fast_return());
        if count < facts.parameters as usize {
            frame = frame.with_passed(count);
        }
        self.stack.push(frame);

        *work += 1;
        if *work >= crate::calls::execution_loop::YIELD_AFTER_STEPS {
            *work = 0;
            return Step::Yield;
        }
        Step::Switched(0)
    }

    /// `Return` from a function or method frame that keeps nothing else in
    /// the side table, returns to PHP code, and whose value passes its
    /// return type's bit test: write the value into the caller's register
    /// and empty the callee's.
    ///
    /// One call for the whole return, out of line: inside the interpreter
    /// loop it had to share the registers of the processor with it.
    #[inline(never)]
    pub(crate) fn leave_plain<const GUARDED: bool>(
        &mut self,
        frame: &Frame,
        source: Option<Reg>,
        facts: &FunctionFacts,
    ) -> Step {
        debug_assert_eq!(
            Some((frame.has_extras(), frame.has_iterators())),
            self.stack
                .current()
                .map(|frame| (frame.has_extras(), frame.has_iterators())),
            "the loop's frame lost its side-state marks"
        );
        if !frame.returns_plainly() {
            return self.leave_plain_general::<GUARDED>(*frame, source);
        }
        let [below @ .., _, _] = self.stack.frames() else {
            return Step::Slow;
        };
        if below.len() < self.stop || self.stack.prepares_for(frame) || facts.local().is_none() {
            return Step::Slow;
        }
        let accepts = facts.return_mask.unwrap_or(crate::types::ANY_KIND);
        let returned = self.hand_back::<GUARDED>(frame, source, accepts);
        match returned {
            Some(ip) => Step::Switched(ip),
            None => self.leave_class_typed::<GUARDED>(*frame, source),
        }
    }

    /// Leaves `frame`, which [`Frame::returns_plainly`], with its result in
    /// the caller's register, and answers where the caller goes on. `None`,
    /// with nothing changed, for a result that `accepts` refuses, a
    /// reference or undefined variable, a register of the caller whose old
    /// value has to be released, and an unused result that is the last
    /// handle on its value, which PHP frees in an order of its own.
    #[inline(always)]
    fn hand_back<const GUARDED: bool>(
        &mut self,
        frame: &Frame,
        source: Option<Reg>,
        accepts: TypeMask,
    ) -> Option<usize> {
        let caller = self.stack.caller()?;
        let ip = caller.ip();
        let target = caller.base() + frame.result_register().index();
        if GUARDED
            && let Some(register) = source
            && let Some(value) = self.registers.value_at(frame.base() + register.index())
            && frees_on_drop(value)
            && result_discarded(self.code.instructions(caller.function), ip)
        {
            return self.drop_result(frame, register, accepts).then_some(ip);
        }
        let window = (frame.base(), frame.kind());
        if !self
            .registers
            .leave_window::<GUARDED>(self.ids, window, source, target, accepts)
        {
            return None;
        }
        self.stack.pop_bare();
        Some(ip)
    }

    /// The part of [`Self::hand_back`] for a call used as a statement, such
    /// as `$query->where($x);` of a method that returns `$this`: the caller
    /// gets nothing. False, with nothing changed, for a result that
    /// `accepts` refuses, a reference or an undefined variable; and false
    /// with an empty register for a result whose destructor is due, which
    /// runs before the function is left (`Vm::leave_unused`).
    #[inline(never)]
    fn drop_result(&mut self, frame: &Frame, source: Reg, accepts: TypeMask) -> bool {
        let base = frame.base();
        let Some(slot) = self.registers.stored_at(base + source.index()) else {
            return false;
        };
        if !accepts.contains(crate::types::whole_kind(slot)) {
            return false;
        }
        self.drop_temporary(frame, source);
        if self.ids.has_doomed() {
            return false;
        }
        self.stack.pop_bare();
        self.registers.release_frame(self.ids, frame.start(), base);
        true
    }

    /// Frees an unused result before the variables of its function. One that
    /// is a variable itself goes with the others, in its own place.
    #[inline(always)]
    fn drop_temporary(&mut self, frame: &Frame, source: Reg) {
        if source.index() >= self.code.function(frame.function).locals.len() {
            drop(self.registers.take_defined(frame.base() + source.index()));
        }
    }

    /// [`Self::drop_temporary`] for a return that can have come through a
    /// `finally`, for which another temporary keeps the result.
    fn drop_temporaries(&mut self, frame: &Frame, source: Reg) {
        let function = self.code.function(frame.function);
        let (first, end) = (function.locals.len(), function.registers as usize);
        if source.index() >= first {
            self.registers
                .clear_arguments(frame.base() + first, end - first);
        }
    }

    /// Empties the registers of `frame`, which the call stack has let go,
    /// and gives the caller its result.
    #[inline(always)]
    pub(super) fn finish_plain_return<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        caller: Frame,
        destination: Reg,
        value: Value,
    ) -> Step {
        let start = frame.base() - frame.kind().prefix();
        if GUARDED {
            self.registers.release_frame(self.ids, start, frame.base());
        } else {
            self.registers.release_returned(start, frame.base());
        }
        self.registers
            .put_fast(caller.base() + destination.index(), value);
        Step::Switched(caller.ip())
    }

    /// The rest of [`Self::leave_plain`] for a value that fails its test of
    /// the return type, usually because the type names a class: an object
    /// the type takes, or the `false` of `string|false`, is returned as
    /// plainly as any other value.
    #[inline(never)]
    fn leave_class_typed<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        source: Option<Reg>,
    ) -> Step {
        let mask = self.code.facts(frame.function).return_mask;
        if let Some(register) = source
            && let Some(value) = self.registers.value_at(frame.base() + register.index())
            && !value.is_reference()
            && (mask.is_none_or(|mask| return_fits(mask, value))
                || self.returns_declared_class(frame, value))
            && let Some(ip) = self.hand_back::<GUARDED>(&frame, source, crate::types::ANY_KIND)
        {
            return Step::Switched(ip);
        }
        self.leave_plain_general::<GUARDED>(frame, source)
    }

    /// Whether the class type or `callable` that `frame`'s function declares
    /// takes `value`, which is no reference. `static` is the class of
    /// `$this`, or a static method's called class.
    pub(super) fn returns_declared_class(&self, frame: Frame, value: &Value) -> bool {
        if !value.is_object() {
            let mask = self.code.facts(frame.function).return_mask;
            return mask.is_some_and(|mask| self.accepts_callable(mask, value));
        }
        let called = if frame.kind() == CallKind::Method {
            match self.registers.stored_at(frame.base() - 1) {
                Some(Some(Value::Object(this))) => this
                    .class
                    .as_any()
                    .downcast_ref::<crate::classes::Class>()
                    .map(|class| class.index),
                _ => self
                    .stack
                    .called(self.stack.depth() - 1)
                    .or(self.code.facts(frame.function).class()),
            }
        } else {
            None
        };
        returns_class((self.code, self.classes), frame.function, value, called)
    }

    #[inline(never)]
    pub(super) fn leave_plain_general<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        source: Option<Reg>,
    ) -> Step {
        let Some(destination) = frame.destination() else {
            return if frame.discards_result() {
                self.leave_discarded::<GUARDED>(frame, source)
            } else if frame.returns_to_native_loop() {
                self.leave_to_native_loop::<GUARDED>(frame, source)
            } else if !GUARDED && self.stack.depth() == self.stop + 1 {
                self.leave_to_native(frame, source)
            } else {
                Step::Slow
            };
        };
        let depth = self.stack.depth();
        let kind = frame.kind();
        let start = frame.base() - kind.prefix();
        let facts = self.code.facts(frame.function);
        if depth <= self.stop + 1
            || facts.local().is_none()
            || (frame.has_side_state() && !self.releases_on_return::<GUARDED>(frame, depth))
            || self.stack.has_calls_from(start)
        {
            return Step::Slow;
        }
        let Some(caller) = self.stack.caller().copied() else {
            return Step::Slow;
        };
        let operand = source.map(|source| self.registers.one(frame.base() + source.index()));
        let value = match &operand {
            Some(slot) => match slot.as_slice() {
                // Return by value from a reference (often a static local).
                // Keep the cell in the frame and release it with its peers.
                [Some(value @ Value::Reference(_))]
                    if !GUARDED
                        && kind != CallKind::Constructor
                        && (!frame.has_side_state()
                            || self.plain_return_can_release(frame, depth))
                        && !self.code.function(frame.function).returns_reference =>
                {
                    let Ok(result) = value.try_deref().map(|value| value.clone()) else {
                        return Step::Slow;
                    };
                    if facts
                        .return_mask
                        .is_some_and(|mask| !return_fits(mask, &result))
                    {
                        return Step::Slow;
                    }
                    self.stack.pop_for_return();
                    return self.finish_plain_return::<GUARDED>(frame, caller, destination, result);
                }
                [Some(value)] if !value.is_reference() => value,
                _ => return Step::Slow,
            },
            None => &Value::Null,
        };
        if let Some(mask) = facts.return_mask
            && !return_fits(mask, value)
            && !self.returns_declared_class(frame, value)
        {
            return Step::Slow;
        }
        // A `__get` the loop entered drops its guard; a `__clone` it
        // entered gives the copy (`$this`) as its result, an `__isset` a
        // bool, or the `__get` that follows it (`calls::fast_magic`).
        let magic = frame.has_extras() && self.stack.extras(depth - 1).holds_magic_entry();
        let result = if kind == CallKind::Constructor {
            MagicResult::This
        } else if magic {
            if self.stack.extras(depth - 1).reads_after_isset() {
                return self.leave_isset::<GUARDED>(frame, caller, (source, destination));
            }
            if let Some(joined) = self.stack.extras(depth - 1).joined {
                return self.leave_joined::<GUARDED>(frame, caller, (source, destination), joined);
            }
            match self.release_magic_extras(depth) {
                Some(result) => result,
                None => return Step::Slow,
            }
        } else {
            MagicResult::Value
        };
        let returns_this = result == MagicResult::This;
        // An unused result goes before the registers. PHP itself takes the
        // result of a magic method. A frame with side state can hold the
        // arguments of a variadic parameter, which go after its variables.
        if GUARDED
            && !returns_this
            && !magic
            && let Some(source) = source
            && let Some(value) = self.registers.value_at(frame.base() + source.index())
            && (frame.has_extras() || frees_on_drop(value))
            && result_discarded(self.code.instructions(caller.function), caller.ip())
        {
            self.drop_temporaries(&frame, source);
            if self.ids.has_doomed() {
                return Step::Slow;
            }
            self.keep_collected(frame);
            self.stack.pop_for_return();
            self.registers.release_frame(self.ids, start, frame.base());
            return Step::Switched(caller.ip());
        }
        // `return f();` in a constructor.
        if GUARDED
            && kind == CallKind::Constructor
            && let Some(source) = source
        {
            self.drop_temporaries(&frame, source);
            if self.ids.has_doomed() {
                return Step::Slow;
            }
        }
        let value = match (returns_this, source) {
            (true, _) => self.registers.take(frame.base() - 1),
            (_, Some(source)) => self.registers.take(frame.base() + source.index()),
            (_, None) => Value::Null,
        };
        let value = if result == MagicResult::Isset {
            isset_result(value)
        } else {
            value
        };
        if GUARDED {
            self.keep_collected(frame);
        }
        self.stack.pop_for_return();
        if GUARDED {
            self.registers.release_frame(self.ids, start, frame.base());
        } else {
            self.registers.release_returned(start, frame.base());
        }
        self.registers
            .put_fast(caller.base() + destination.index(), value);
        Step::Switched(caller.ip())
    }
}

impl Machine<'_> {
    /// Whether `frame`, at `depth - 1`, holds nothing a plain return would
    /// have to release in a particular order.
    fn plain_return_can_release(&self, frame: Frame, depth: usize) -> bool {
        !self.stack.current_iterates()
            && (!frame.has_extras() || self.stack.extras(depth - 1).plain_return_can_release())
    }

    /// Whether a plain return may release the side state of `frame`, at
    /// `depth - 1`. Outside the guarded loop that includes a `return` from
    /// inside `foreach` over arrays: no object has a destructor due, so
    /// dropping the loops' array handles first is not observable.
    #[inline]
    pub(super) fn releases_on_return<const GUARDED: bool>(
        &self,
        frame: Frame,
        depth: usize,
    ) -> bool {
        (!self.stack.current_iterates() || (!GUARDED && self.stack.current_iterates_only_arrays()))
            && (!frame.has_extras() || self.stack.extras(depth - 1).loop_return_can_release())
    }

    /// The side state a frame the loop entered for a magic method holds:
    /// pops the `__get` or `__isset` guard it pushed, and says what the
    /// frame's result becomes. Only once the return can no longer fall
    /// back to the VM, which would pop the guard again. ([`Machine::leave_isset`]
    /// has taken the `__isset` that a `__get` follows, and
    /// [`Machine::leave_joined`] the `__toString` with text beside it.)
    #[cold]
    #[inline(never)]
    fn release_magic_extras(&mut self, depth: usize) -> Option<MagicResult> {
        let extras = self.stack.extras_mut(depth - 1);
        let result = match extras.isset {
            IssetEntry::Empty | IssetEntry::Coalesce => return None,
            IssetEntry::Isset => MagicResult::Isset,
            IssetEntry::None if extras.returns_this => MagicResult::This,
            IssetEntry::None => MagicResult::Value,
        };
        extras.isset = IssetEntry::None;
        let guards = extras.take_magic_guards();
        self.pop_guards(guards);
        Some(result)
    }

    /// A plain return of the function native code called (a callback of
    /// `array_map`, `usort`, a `Closure` called from native code), as the
    /// VM makes it (`Vm::finish_return_value` at the boundary): the frame
    /// goes, and the value is handed to the batch loop, which gives it back
    /// to the native caller as `BatchExit::Returned`. Generators, includes,
    /// functions returning by reference, frames with a pending call or side
    /// state to release, references, and a value the declared type does not
    /// take as it is stay with the VM.
    #[cold]
    #[inline(never)]
    fn leave_to_native(&mut self, frame: Frame, source: Option<Reg>) -> Step {
        let facts = self.code.facts(frame.function);
        let depth = self.stack.depth();
        let function = self.code.function(frame.function);
        if facts.local().is_none()
            || frame.returns_to_native_loop()
            || function.is_generator
            || function.returns_reference
            || (frame.has_side_state() && !self.plain_return_can_release(frame, depth))
            || self.stack.has_calls_from(frame.start())
        {
            return Step::Slow;
        }
        let kind = frame.kind();
        let operand = if kind == CallKind::Constructor {
            Some(self.registers.one(frame.base() - 1))
        } else {
            source.map(|source| self.registers.one(frame.base() + source.index()))
        };
        let value = match &operand {
            Some(slot) => match slot.as_slice() {
                [Some(value)] if kind == CallKind::Constructor || !value.is_reference() => value,
                _ => return Step::Slow,
            },
            None => &Value::Null,
        };
        if kind != CallKind::Constructor
            && let Some(mask) = facts.return_mask
            && !return_fits(mask, value)
            && !function
                .return_type
                .is_some_and(|declared| self.class_type_matches(frame.function, declared, value))
        {
            return Step::Slow;
        }
        let value = value.clone();
        self.stack.pop_for_return();
        self.registers.release_returned(frame.start(), frame.base());
        self.stack.handed_back = Some(super::execution_loop::HandedBack::Native(value));
        Step::Yield
    }

    /// A setter with no suspended caller action returns without publishing
    /// a result: a property hook, `__set`, `__unset` (whose guard goes),
    /// `offsetSet` or `offsetUnset`.
    #[inline(never)]
    fn leave_discarded<const GUARDED: bool>(&mut self, frame: Frame, source: Option<Reg>) -> Step {
        let depth = self.stack.depth();
        if depth <= self.stop + 1
            || (frame.has_side_state()
                && (!self.releases_on_return::<GUARDED>(frame, depth)
                    || self.stack.extras(depth - 1).property_hook.is_some()))
            || self.stack.has_calls_from(frame.start())
        {
            return Step::Slow;
        }
        let operand = source.map(|source| self.registers.one(frame.base() + source.index()));
        let value = match &operand {
            None => &Value::Null,
            Some(slot) => match slot.as_slice() {
                [Some(value)] if !value.is_reference() => value,
                _ => return Step::Slow,
            },
        };
        if self
            .code
            .facts(frame.function)
            .return_mask
            .is_some_and(|mask| !return_fits(mask, value))
        {
            return Step::Slow;
        }
        let Some(caller) = self.stack.caller().copied() else {
            return Step::Slow;
        };
        // The result goes last, as the VM drops it.
        let unused =
            source.and_then(|source| self.registers.take_defined(frame.base() + source.index()));
        if frame.has_extras() {
            let guards = self.stack.current_extras_mut().take_magic_guards();
            self.pop_guards(guards);
            if GUARDED {
                self.keep_collected(frame);
            }
        }
        self.stack.pop_for_return();
        if GUARDED {
            self.registers
                .release_frame(self.ids, frame.start(), frame.base());
        } else {
            self.registers.release_returned(frame.start(), frame.base());
        }
        drop(unused);
        Step::Switched(caller.ip())
    }

    /// Has the arguments a variadic parameter of `frame`, the current one,
    /// was given released in their place ([`super::registers::Registers::keep_past_locals`]).
    pub(super) fn keep_collected(&mut self, frame: Frame) {
        if frame.has_extras() {
            let collected = self.stack.current_extras_mut().take_outliving();
            self.registers.keep_past_locals(frame.start(), collected);
        }
    }
}

impl crate::Vm {
    /// A simple instruction that fell back only because the register it
    /// writes holds an array or an object: do it here, with the old value
    /// taken out and dropped (see `crate::fast`). Kept out of the machine
    /// loop, whose code a call here would slow down even where unused.
    #[inline(never)]
    pub(crate) fn release_and_store(&mut self, instruction: Instruction) -> bool {
        let Some(frame) = self.call_stack.current().copied() else {
            return false;
        };
        let slots = &mut self.registers.tail_mut(frame.base());
        match crate::fast::releasing_step(instruction, slots) {
            Some(released) => {
                drop(released);
                true
            }
            None => false,
        }
    }
}

impl Machine<'_> {
    /// `SendValue` or `SendLocal` to a by-value parameter whose declared
    /// type accepts the value as it is: write it into the window.
    #[inline(never)]
    pub(super) fn send(&mut self, position: Position, source: Reg) -> Step {
        let value = match self
            .registers
            .one(position.frame.base() + source.index())
            .as_slice()
        {
            [Some(value)] => value.deref().clone(),
            _ => return Step::Slow,
        };
        self.send_owned(position, value).unwrap_or(Step::Slow)
    }

    /// `SendTake`: a temporary read once, moved into the callee's window.
    /// A reference, or a call on the general path, gets it back.
    #[inline(never)]
    pub(super) fn send_take(&mut self, position: Position, source: Reg) -> Step {
        let slot = position.frame.base() + source.index();
        match self.registers.take_defined(slot) {
            Some(value) if !matches!(value, Value::Reference(_)) => {
                match self.send_owned(position, value) {
                    Ok(step) => step,
                    Err(value) => {
                        self.registers.put(slot, value);
                        Step::Slow
                    }
                }
            }
            other => {
                if let Some(value) = other {
                    self.registers.put(slot, value);
                }
                Step::Slow
            }
        }
    }

    /// Sends `value` as [`Self::send`] does, or gives it back untouched
    /// when the call takes the general path.
    #[inline(always)]
    pub(super) fn send_owned(
        &mut self,
        position: Position,
        mut value: Value,
    ) -> Result<Step, Value> {
        let Some(call) = self.stack.last_call().copied() else {
            return Err(value);
        };
        let index = call.sent as usize;
        let accepted = match call.callee {
            PreparedCallee::Php(function) => {
                !call.flags.contains(CallFlags::SIDE_ENTRIES)
                    && (self.accepts_argument(function, index, &value)
                        || self.accepts_on_second_look(function, index, &mut value))
            }
            // One out-of-line arm for both, so that the match keeps the
            // shape the loop was laid out with.
            PreparedCallee::General | PreparedCallee::Native(_) => {
                self.accept_native_send(call, index, &value)
            }
            PreparedCallee::Constructed => false,
        };
        if !accepted {
            return Err(value);
        }
        let Some(call) = self.stack.last_call_mut() else {
            return Err(value);
        };
        self.registers.put_empty(call.base() + index, value);
        call.mark_sent(index, true);
        Ok(Step::Done(position.ip))
    }

    /// Native and magic windows start with room for their declared
    /// parameters. Further positional arguments to a by-value variadic
    /// parameter extend this same contiguous window.
    #[inline(never)]
    pub(super) fn accept_native_send(
        &mut self,
        call: super::prepared_call::PreparedCall,
        index: usize,
        value: &Value,
    ) -> bool {
        if call.flags.contains(CallFlags::NAMED) {
            return false;
        }
        if !self.other_accepts(call.callee, index, value) {
            if call.callee != PreparedCallee::General || self.stack.top_named().is_some() {
                return false;
            }
            let Some(callee) = self.stack.top_callee() else {
                return false;
            };
            if index + 1 < callee.parameters.len()
                || !callee
                    .parameters
                    .last()
                    .is_some_and(|p| p.variadic && !p.by_reference && p.ty.is_none())
            {
                return false;
            }
        }
        self.registers.grow_to(call.base() + index + 1);
        true
    }

    /// The second look at an argument the first test refused, out of line:
    /// an object passes an absolute class/union/intersection type its class
    /// satisfies, and an integer sent to a `float` parameter becomes that
    /// float (the one conversion PHP makes in strict mode too, so `new Vec($i, 0)`
    /// for `float $x` stays in the loop), and `[$object, 'method']` passes a
    /// `callable`. `false`, with `value` untouched, for anything else.
    #[inline(never)]
    pub(crate) fn accepts_on_second_look(
        &self,
        function: FunctionIndex,
        index: usize,
        value: &mut Value,
    ) -> bool {
        if let Value::Object(_) = value {
            return self.accepts_object_argument(function, index, value);
        }
        let Value::Int(integer) = *value else {
            return self.accepts_callable_argument(function, index, value);
        };
        let facts = self.code.facts(function);
        let widens = facts.takes_value(index)
            && self
                .code
                .parameter_masks(function)
                .get(index)
                .is_some_and(|mask| mask.intersects(phera_bytecode::TypeMask::FLOAT));
        if widens {
            *value = Value::Float(integer as f64);
        }
        widens
    }

    /// Whether parameter `index` of `function` is a `callable` that takes
    /// the array or string `value` without any further resolving.
    fn accepts_callable_argument(
        &self,
        function: FunctionIndex,
        index: usize,
        value: &Value,
    ) -> bool {
        self.code.facts(function).takes_value(index)
            && self
                .code
                .parameter_masks(function)
                .get(index)
                .is_some_and(|mask| self.accepts_callable(*mask, value))
    }

    /// Whether a type with the built-in types `mask` has `callable` and
    /// `value` is one that is known to be callable: a public method pair, or
    /// the name of a function that was resolved before.
    pub(super) fn accepts_callable(&self, mask: phera_bytecode::TypeMask, value: &Value) -> bool {
        mask.intersects(phera_bytecode::TypeMask::CALLABLE)
            && match value {
                Value::Array(_) => crate::callables::is_public_method_pair(self.classes, value),
                Value::String(_) | Value::InternedStr(_) => value
                    .as_str_bytes()
                    .and_then(|name| self.natives.functions.with_resolved(name, |_| ()))
                    .is_some(),
                _ => false,
            }
    }

    /// Whether parameter `index` of `function` takes `value` as it is, by
    /// value: no declared type, or a built-in type the value has. Class types
    /// are checked directly in [`Self::accepts_on_second_look`].
    #[inline(always)]
    pub(crate) fn accepts_argument(
        &self,
        function: FunctionIndex,
        index: usize,
        value: &Value,
    ) -> bool {
        let facts = self.code.facts(function);
        if !facts.takes_value(index) {
            return false;
        }
        !facts.is_typed(index)
            || self.code.parameter_masks(function)[index].intersects(crate::types::own_type(value))
    }

    /// Whether object `value` passes parameter `index` of `function` by its
    /// class: the second look's test of an object, which changes nothing.
    #[inline(never)]
    pub(crate) fn accepts_object_argument(
        &self,
        function: FunctionIndex,
        index: usize,
        value: &Value,
    ) -> bool {
        self.code.facts(function).takes_value(index)
            && self
                .code
                .function(function)
                .parameters
                .get(index)
                .and_then(|parameter| parameter.ty)
                .is_some_and(|declared| self.accepts_declared_object(function, declared, value))
    }

    /// Whether object `value` has the type `declared` of `function` by its
    /// class.
    pub(super) fn accepts_declared_object(
        &self,
        function: FunctionIndex,
        declared: phera_bytecode::TypeId,
        value: &Value,
    ) -> bool {
        self.class_type_matches(function, declared, value)
            || crate::types::closure_for_callable(
                value,
                &self.code.unit(function).types[declared.index()],
            )
    }

    /// Whether `value` is an object of a class that the absolute class, union,
    /// or intersection type `declared` of `function` allows, checked directly
    /// by pre-interned `NameKey` and pointer-walk ancestry with no cache.
    #[inline]
    pub(super) fn class_type_matches(
        &self,
        function: FunctionIndex,
        declared: phera_bytecode::TypeId,
        value: &Value,
    ) -> bool {
        crate::class_types::fast_class_type_matches(
            self.code,
            self.classes,
            function,
            declared,
            value,
        )
    }

    /// The same for a general callee, which is native code: any value, for
    /// an untyped by-value parameter. A pending named argument takes the
    /// general path.
    #[inline(always)]
    fn general_accepts(&self, index: usize, value: &Value) -> bool {
        if self
            .stack
            .top_named()
            .is_some_and(|named| named.next.is_some())
        {
            return false;
        }
        let Some(callee) = self.stack.top_callee() else {
            return false;
        };
        // `spl_object_id($object)` and `spl_object_hash($object)`: an object
        // needs no coercion, and the batch loop answers the call
        // (`Vm::object_id_call`).
        if let CallTarget::Intrinsic(crate::intrinsics::Intrinsic::Class(
            crate::class_intrinsics::ClassFunction::ObjectId
            | crate::class_intrinsics::ClassFunction::ObjectHash,
        )) = callee.target
        {
            return index == 0 && matches!(value, Value::Object(_));
        }
        // An intrinsic (`class_exists`, `is_a`, `method_exists`, ...) takes
        // its arguments as the VM's send stores them: its parameters are
        // untyped, and it converts them itself. Only `extract($array)`
        // takes a variable as a reference, which the general send makes.
        if index == 0
            && matches!(
                callee.target,
                CallTarget::Intrinsic(crate::intrinsics::Intrinsic::Extract)
            )
        {
            return false;
        }
        callee.parameters.get(index).is_some_and(|parameter| {
            !parameter.by_reference && !parameter.variadic && parameter.ty.is_none()
        })
    }

    /// [`Machine::general_accepts`] for a described callee; for a lean
    /// native call, [`Machine::native_accepts`]. Inline, so that a
    /// described callee costs what it did before lean records existed.
    #[inline(never)]
    pub(super) fn other_accepts(
        &self,
        callee: PreparedCallee,
        index: usize,
        value: &Value,
    ) -> bool {
        match callee {
            PreparedCallee::Native(id) => self.native_accepts(id, index),
            _ => self.general_accepts(index, value),
        }
    }

    /// For a lean native call: a by-value parameter, or any argument past
    /// the others when a by-value variadic one collects them by position
    /// (their types are the function's to check, at the call).
    #[inline(never)]
    fn native_accepts(&self, id: phera_extension_api::NativeId, index: usize) -> bool {
        let Some(entry) = self.registry.function_at(id) else {
            return false;
        };
        match entry.params.get(index) {
            Some(parameter) if !parameter.variadic => !parameter.by_ref,
            _ => entry
                .params
                .last()
                .is_some_and(|last| last.variadic && !last.by_ref),
        }
    }

    /// `Call` of a prepared function, method or closure written in PHP whose
    /// arguments all arrived positionally and passed their checks: push the
    /// frame. `$this` and a closure's captures are in the window already.
    #[inline(never)]
    pub(super) fn enter_prepared<const GUARDED: bool>(
        &mut self,
        position: &Position,
        destination: Reg,
    ) -> Step {
        let position = *position;
        let Some(call) = self.stack.last_call().copied() else {
            return Step::Slow;
        };
        let function = match call.callee {
            PreparedCallee::Php(function) => function,
            PreparedCallee::Constructed => return self.finish_construction(position, destination),
            PreparedCallee::General => {
                return self.finish_general_call(position, destination, call);
            }
            // A pure built-in answers in the loop (`call_prepared_native`;
            // its store is the guarded one, which is right in either loop).
            // Any other lean native record answers `Step::Slow`, and the
            // batch loop runs it (`Vm::call_lean_native`).
            PreparedCallee::Native(id) => {
                return self.call_prepared_native::<true>(position, destination, call, id);
            }
        };
        let facts = self.code.facts(function);
        let sent = call.sent as usize;
        if call.flags != CallFlags::default()
            || sent < facts.required as usize
            || sent > facts.parameters as usize
            || facts.shape != FunctionShape::Plain
            || self.stack.depth() >= self.frame_limit
        {
            return self.enter_wide(position, destination, call, function);
        }
        if !GUARDED && call.kind == CallKind::Method {
            let value = match facts.leaf {
                crate::function_facts::FunctionLeaf::ReturnParentCall
                    if sent == 1
                        && facts.takes_value(0)
                        && self.stack.depth().saturating_add(1) < self.frame_limit =>
                {
                    match self.registers.stored_at(call.start()) {
                        Some(Some(Value::Object(this))) => self.parent_reader_value(
                            function,
                            facts,
                            this,
                            self.registers.one(call.base()).as_slice(),
                        ),
                        _ => None,
                    }
                }
                crate::function_facts::FunctionLeaf::ReturnBinaryInt(..)
                    if facts.takes_value(0) =>
                {
                    self.direct_leaf_value(
                        function,
                        facts,
                        self.registers.window(call.base(), sent),
                    )
                }
                crate::function_facts::FunctionLeaf::ReturnBinary(..) => {
                    let args = self.registers.values(call.base(), sent);
                    super::fast_leaf::BinaryLeaf::of(facts)
                        .and_then(|leaf| leaf.evaluate(|i| args.get(i)?.as_ref(), &[]))
                }
                _ => None,
            };
            if let Some(value) = value {
                if self.stack.pop_plain().is_none() {
                    return Step::Slow;
                }
                self.registers.truncate(call.start());
                return self.finish_leaf::<GUARDED>(position, destination, value, function);
            }
        }
        let Some(call) = self.stack.pop_plain() else {
            return Step::Slow;
        };
        self.publish(position.ip);
        let mut frame = Frame::of_kind(function, call.kind, call.base(), Some(destination))
            .with_fast_return(call.kind != CallKind::Constructor && facts.is_fast_return());
        if sent < facts.parameters as usize {
            frame = frame.with_passed(sent);
        }
        self.stack.push(frame);
        if let Some(called) = call.called {
            self.stack.set_called(called);
        }
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(0)
    }
}

impl Machine<'_> {
    /// `Call` after `new` of a class without a constructor: the object is the
    /// result, and the arguments, already evaluated, are dropped.
    #[cold]
    #[inline(never)]
    fn finish_construction(&mut self, position: Position, destination: Reg) -> Step {
        let Some(call) = self.stack.pop_plain() else {
            return Step::Slow;
        };
        let object = self.registers.take(call.base() - 1);
        self.registers.truncate(call.start());
        self.registers
            .put(position.frame.base() + destination.index(), object);
        Step::Done(position.ip)
    }
}

/// Whether a returned value passes the bit test of the declared return
/// type: `return;` of a `void` function returns null.
#[inline(always)]
pub(crate) fn return_fits(mask: phera_bytecode::TypeMask, value: &Value) -> bool {
    mask.intersects(crate::types::own_type(value))
        || (mask.intersects(phera_bytecode::TypeMask::VOID) && value.is_null())
}

/// Whether the type `function` declares takes `value`, an object, with
/// `called` for `static`.
pub(super) fn returns_class(
    (code, classes): (&CodeTable, &ClassTable),
    function: FunctionIndex,
    value: &Value,
    called: Option<crate::classes::ClassIndex>,
) -> bool {
    let Some(declared) = code.function(function).return_type else {
        return false;
    };
    crate::class_types::fast_class_type_matches_in(code, classes, function, declared, value, called)
        || crate::types::closure_for_callable(value, &code.unit(function).types[declared.index()])
}

/// What a returning frame's result becomes in the caller.
#[derive(Clone, Copy, PartialEq, Eq)]
enum MagicResult {
    /// The returned value itself.
    Value,
    /// The frame's `$this`: a constructor's new object, or `__clone`'s copy.
    This,
    /// `isset()` of a property, from what `__isset` returned.
    Isset,
}

/// `isset($object->name)` from what `__isset($name)` returned: `true` when
/// it is truthy, otherwise null, as the loop's `isset` reads a property.
pub(crate) fn isset_result(returned: Value) -> Value {
    if phera_value::to_bool(&returned) {
        Value::Bool(true)
    } else {
        Value::Null
    }
}
