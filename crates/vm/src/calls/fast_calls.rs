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

use phera_bytecode::{FunctionId, Reg};
use phera_value::Value;

use crate::calls::call_state::CallTarget;
use crate::calls::discarded_results::{frees_on_drop, result_discarded};
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::frame_extras::IssetEntry;
use crate::calls::prepared_call::{CallFlags, CallKind, PreparedCallee};
use crate::code_table::{FunctionIndex, FunctionShape};
use crate::function_facts::FunctionFacts;
use crate::vm_heap::VmHeap;
use crate::vm_val::VmVal;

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
            let val = self.registers.val_at(from);
            if val.is_undef() || val.is_ref_handle() {
                return Step::Slow;
            }
            self.registers.grow_to(base + size);
            if by_copy {
                self.registers.heap.inc_ref(val);
                self.registers.write_val_empty(base, val);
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
            return Step::Switched(Position { frame, ip: 0 });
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
        let arguments = self.registers.window_vals(from, count);
        let mut typed = facts.typed_parameters();
        if typed == 0 {
            for &val in arguments {
                if val.is_undef() || val.is_ref_handle() {
                    return Step::Slow;
                }
            }
        } else {
            let heap = &self.registers.heap;
            for (index, (&val, mask)) in arguments
                .iter()
                .zip(self.code.parameter_masks(function).iter())
                .enumerate()
            {
                if val.is_undef() || val.is_ref_handle() {
                    return Step::Slow;
                }
                if typed & 1 != 0 && !mask.intersects(heap.own_type(val)) {
                    let mut scratch = Value::Null;
                    let value = heap.borrow_value(val, &mut scratch);
                    if !self.code.function(function).parameters[index]
                        .ty
                        .is_some_and(|declared| self.class_type_matches(function, declared, value))
                    {
                        return Step::Slow;
                    }
                }
                typed >>= 1;
            }
        }
        if !GUARDED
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
            let step = self.finish_leaf(caller, destination, value, function);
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
        Step::Switched(Position { frame, ip: 0 })
    }

    /// `Return` from a function or method frame that keeps nothing else in
    /// the side table, returns to PHP code, and whose value passes its
    /// return type's bit test: write the value (for a constructor, the new
    /// object) into the caller's register and empty the callee's.
    #[inline(always)]
    pub(crate) fn leave_plain<const GUARDED: bool>(
        &mut self,
        frame: Frame,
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
        // Hot inline path: free of side state, non-constructor PHP return (both
        // untyped `is_fast_return()` and built-in typed returns).
        let kind = frame.kind();
        if let Some(destination) = frame.destination()
            && !frame.has_side_state()
            && kind != CallKind::Constructor
        {
            let depth = self.stack.depth();
            let start = frame.base() - kind.prefix();
            if depth <= self.stop + 1 || self.stack.has_calls_from(start) {
                return Step::Slow;
            }
            let Some(caller) = self.stack.caller().copied() else {
                return Step::Slow;
            };
            let val = if frame.is_fast_return() {
                match source {
                    Some(source) => {
                        match self
                            .registers
                            .take_non_ref_val(frame.base() + source.index())
                        {
                            Some(val) => val,
                            None => {
                                return self.leave_plain_general::<GUARDED>(frame, Some(source));
                            }
                        }
                    }
                    None => VmVal::NULL,
                }
            } else {
                if facts.local().is_none() {
                    return Step::Slow;
                }
                let accepted = match (source, facts.return_mask) {
                    (Some(source), mask) => self
                        .registers
                        .take_non_ref_val_if(frame.base() + source.index(), |val, heap| {
                            mask.is_none_or(|mask| return_fits_vm(mask, val, heap))
                        }),
                    (None, mask) => mask
                        .is_none_or(|mask| return_fits_vm(mask, VmVal::NULL, &self.registers.heap))
                        .then_some(VmVal::NULL),
                };
                let Some(val) = accepted else {
                    return self.leave_class_typed::<GUARDED>(frame, caller, source);
                };
                val
            };
            // The registers go in PHP's order below; only an unused
            // temporary result that is the last handle on its value is freed
            // before them, the slower way out.
            if GUARDED
                && self.registers.heap.would_free_on_drop(val)
                && self.discards_result(frame, caller, source, destination)
            {
                let value = self.registers.heap.take_value(val).unwrap_or_default();
                return self.leave_in_order(frame, caller, (source, destination), value);
            }
            return self.finish_plain_return_vm(frame, caller, destination, val);
        }
        self.leave_plain_general::<GUARDED>(frame, source)
    }

    #[inline(always)]
    pub(super) fn finish_plain_return_vm(
        &mut self,
        frame: Frame,
        caller: Frame,
        destination: Reg,
        val: VmVal,
    ) -> Step {
        let start = frame.base() - frame.kind().prefix();
        self.stack.pop_for_return();
        self.registers.release_returned(start, frame.base());
        self.registers
            .write_val(caller.base() + destination.index(), val);
        Step::Switched(Position {
            frame: caller,
            ip: caller.ip(),
        })
    }

    #[inline(always)]
    pub(super) fn finish_plain_return(
        &mut self,
        frame: Frame,
        caller: Frame,
        destination: Reg,
        value: Value,
    ) -> Step {
        let val = self.registers.heap.from_value(value);
        self.finish_plain_return_vm(frame, caller, destination, val)
    }

    /// The rest of [`Self::leave_plain`] for a value that fails the bit test
    /// of its return type, usually because the type names a class: an object
    /// the type takes is returned as plainly as any other value.
    #[inline(never)]
    fn leave_class_typed<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        caller: Frame,
        source: Option<Reg>,
    ) -> Step {
        if let Some(destination) = frame.destination()
            && let Some(register) = source
            && let val = self.registers.val_at(frame.base() + register.index())
            && val.is_obj_handle()
            && self.returns_declared_class(frame, val)
        {
            let val = self.registers.take_val(frame.base() + register.index());
            if GUARDED
                && self.registers.heap.would_free_on_drop(val)
                && self.discards_result(frame, caller, source, destination)
            {
                let value = self.registers.heap.take_value(val).unwrap_or_default();
                return self.leave_in_order(frame, caller, (source, destination), value);
            }
            return self.finish_plain_return_vm(frame, caller, destination, val);
        }
        self.leave_plain_general::<GUARDED>(frame, source)
    }

    /// Whether the class type `frame`'s function declares takes `value`.
    /// `static` is the class of `$this`, or a static method's called class.
    fn returns_declared_class(&self, frame: Frame, value: VmVal) -> bool {
        let Some(declared) = self.code.function(frame.function).return_type else {
            return false;
        };
        let called = if frame.kind() == CallKind::Method {
            match self.registers.object_at(frame.base() - 1) {
                Some(this) => this
                    .class
                    .as_any()
                    .downcast_ref::<crate::classes::Class>()
                    .map(|class| class.index),
                None => self
                    .stack
                    .called(self.stack.depth() - 1)
                    .or(self.code.facts(frame.function).class()),
            }
        } else {
            None
        };
        crate::class_types::fast_class_type_matches_in(
            self.code,
            self.classes,
            frame.function,
            declared,
            self.registers.heap.borrow_value(value, &mut Value::Null),
            called,
        )
    }

    #[inline(never)]
    pub(super) fn leave_plain_general<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        source: Option<Reg>,
    ) -> Step {
        let Some(destination) = frame.destination() else {
            return if frame.discards_result() {
                self.leave_discarded(frame, source)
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
        let val = match source {
            Some(source) => {
                let v = self.registers.val_at(frame.base() + source.index());
                if v.is_ref_handle() {
                    if !GUARDED
                        && kind != CallKind::Constructor
                        && (!frame.has_side_state() || self.plain_return_can_release(frame, depth))
                        && !self.code.function(frame.function).returns_reference
                    {
                        let Ok(result) = self
                            .registers
                            .heap
                            .as_ref_cell(v)
                            .map_or(Ok(Value::Null), |cell| {
                                cell.try_borrow().map(|value| value.clone())
                            })
                        else {
                            return Step::Slow;
                        };
                        if facts
                            .return_mask
                            .is_some_and(|mask| !return_fits(mask, &result))
                        {
                            return Step::Slow;
                        }
                        return self.finish_plain_return(frame, caller, destination, result);
                    }
                    return Step::Slow;
                }
                if v.is_undef() {
                    return Step::Slow;
                }
                v
            }
            None => VmVal::NULL,
        };
        if let Some(mask) = facts.return_mask
            && !return_fits_vm(mask, val, &self.registers.heap)
            && !self.returns_declared_class(frame, val)
        {
            return Step::Slow;
        }
        // A `__get` the loop entered drops its guard; a `__clone` it
        // entered gives the copy (`$this`) as its result, an `__isset` a
        // bool, or the `__get` that follows it (`calls::fast_magic`).
        let result = if kind == CallKind::Constructor {
            MagicResult::This
        } else if frame.has_extras() && self.stack.extras(depth - 1).holds_magic_entry() {
            match self.release_magic_extras(depth) {
                Some(result) => result,
                None => return Step::Slow,
            }
        } else {
            MagicResult::Value
        };
        let returns_this = result == MagicResult::This;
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
        // An unused temporary result that is the last handle on its value
        // is freed before the registers, the slower way out (see
        // `leave_plain`).
        if GUARDED
            && !returns_this
            && frees_on_drop(&value)
            && self.discards_result(frame, caller, source, destination)
        {
            return self.leave_in_order(frame, caller, (source, destination), value);
        }
        self.stack.pop_for_return();
        self.registers.release_returned(start, frame.base());
        self.registers
            .put_fast(caller.base() + destination.index(), value);
        Step::Switched(Position {
            frame: caller,
            ip: caller.ip(),
        })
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
    fn releases_on_return<const GUARDED: bool>(&self, frame: Frame, depth: usize) -> bool {
        (!self.stack.current_iterates() || (!GUARDED && self.stack.current_iterates_only_arrays()))
            && (!frame.has_extras()
                || self
                    .stack
                    .extras(depth - 1)
                    .loop_return_can_release(!GUARDED))
    }

    /// The side state a frame the loop entered for a magic method holds:
    /// pops the `__get` or `__isset` guard it pushed, and says what the
    /// frame's result becomes. Only once the return can no longer fall
    /// back to the VM, which would pop the guard again; `None`, with
    /// nothing changed, for an `__isset` that a `__get` follows, which the
    /// VM's return enters (`Vm::finish_return_value`).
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
        let kept = self.property_guards.len().saturating_sub(guards);
        self.property_guards.truncate(kept);
        Some(result)
    }

    /// A plain return whose unused temporary result is the last handle on
    /// its value: the result is freed first (see `discarded_results`), then
    /// the variables, then `$this` and the closure.
    #[cold]
    #[inline(never)]
    fn leave_in_order(
        &mut self,
        frame: Frame,
        caller: Frame,
        (source, destination): (Option<Reg>, Reg),
        value: Value,
    ) -> Step {
        let value = if self.discards_result(frame, caller, source, destination) {
            drop(value);
            None
        } else {
            Some(value)
        };
        self.stack.pop_for_return();
        self.registers.release_frame(frame.start(), frame.base());
        if let Some(value) = value {
            self.registers
                .put(caller.base() + destination.index(), value);
        }
        Step::Switched(Position {
            frame: caller,
            ip: caller.ip(),
        })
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
        let val = match (kind, source) {
            (CallKind::Constructor, _) => {
                let v = self.registers.val_at(frame.base() - 1);
                if v.is_undef() {
                    return Step::Slow;
                }
                v
            }
            (_, Some(source)) => {
                let v = self.registers.val_at(frame.base() + source.index());
                if v.is_undef() || v.is_ref_handle() {
                    return Step::Slow;
                }
                v
            }
            (_, None) => VmVal::NULL,
        };
        if kind != CallKind::Constructor
            && let Some(mask) = facts.return_mask
            && !return_fits_vm(mask, val, &self.registers.heap)
        {
            let value = self.registers.heap.to_value_defined(val);
            if !function
                .return_type
                .is_some_and(|declared| self.class_type_matches(frame.function, declared, &value))
            {
                return Step::Slow;
            }
        }
        let value = match (kind, source) {
            (CallKind::Constructor, _) => self.registers.take(frame.base() - 1),
            (_, Some(source)) => self.registers.take(frame.base() + source.index()),
            (_, None) => Value::Null,
        };
        self.stack.pop_for_return();
        self.registers.release_frame(frame.start(), frame.base());
        self.stack.handed_back = Some(super::execution_loop::HandedBack::Native(value));
        Step::Yield
    }

    /// A plain return of a callback of a native loop (`array_map`'s
    /// closure), as the VM makes it: the frame goes, and the value goes to
    /// the batch loop, which hands it to the built-in's next step
    /// (`calls::native_loops`). The cases `leave_to_native` leaves to the
    /// VM stay with it here too.
    #[inline(never)]
    fn leave_to_native_loop<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        source: Option<Reg>,
    ) -> Step {
        let facts = self.code.facts(frame.function);
        let depth = self.stack.depth();
        let function = self.code.function(frame.function);
        if facts.local().is_none()
            || function.is_generator
            || function.returns_reference
            || (frame.has_side_state()
                && (self.stack.extras(depth - 1).holds_magic_entry()
                    || !self.releases_on_return::<GUARDED>(frame, depth)))
            || self.stack.has_calls_from(frame.start())
        {
            return Step::Slow;
        }
        let val = match source {
            Some(source) => {
                let v = self.registers.val_at(frame.base() + source.index());
                if v.is_undef() || v.is_ref_handle() {
                    return Step::Slow;
                }
                v
            }
            None => VmVal::NULL,
        };
        if let Some(mask) = facts.return_mask
            && !return_fits_vm(mask, val, &self.registers.heap)
        {
            let value = self.registers.heap.to_value_defined(val);
            if !function
                .return_type
                .is_some_and(|declared| self.class_type_matches(frame.function, declared, &value))
            {
                return Step::Slow;
            }
        }
        let mut value = match source {
            Some(source) => self.registers.take(frame.base() + source.index()),
            None => Value::Null,
        };
        self.stack.pop_for_return();
        self.registers.release_frame(frame.start(), frame.base());
        if !self.ids.has_doomed()
            && let Some(next_frame) = crate::calls::native_loops::try_continue_in_machine(
                self.code,
                self.classes,
                self.stack,
                self.registers,
                self.frame_limit,
                &mut value,
            )
        {
            self.code.record_hot_if_enabled(next_frame.function);
            if self.spend_work() {
                return Step::Yield;
            }
            return Step::Switched(Position {
                frame: next_frame,
                ip: 0,
            });
        }
        self.stack.handed_back = Some(super::execution_loop::HandedBack::NativeLoop(value));
        Step::Yield
    }

    /// A setter with no suspended caller action returns without publishing a result.
    #[inline(never)]
    fn leave_discarded(&mut self, frame: Frame, source: Option<Reg>) -> Step {
        if self.stack.depth() <= self.stop + 1
            || frame.has_side_state()
            || self.stack.has_calls_from(frame.start())
        {
            return Step::Slow;
        }
        let val = match source {
            None => VmVal::NULL,
            Some(source) => {
                let v = self.registers.val_at(frame.base() + source.index());
                if v.is_undef() || v.is_ref_handle() {
                    return Step::Slow;
                }
                v
            }
        };
        if self
            .code
            .facts(frame.function)
            .return_mask
            .is_some_and(|mask| !return_fits_vm(mask, val, &self.registers.heap))
        {
            return Step::Slow;
        }
        let Some(caller) = self.stack.caller().copied() else {
            return Step::Slow;
        };
        self.stack.pop_for_return();
        self.registers.truncate(frame.start());
        Step::Switched(Position {
            frame: caller,
            ip: caller.ip(),
        })
    }

    /// Whether the caller throws away the temporary that `frame` returns.
    #[inline(never)]
    fn discards_result(
        &self,
        frame: Frame,
        caller: Frame,
        source: Option<Reg>,
        destination: Reg,
    ) -> bool {
        matches!(
            frame.kind(),
            CallKind::Function | CallKind::Method | CallKind::Closure
        ) && source
            .is_some_and(|source| source.index() >= self.code.function(frame.function).locals.len())
            && result_discarded(
                self.code.instructions(caller.function),
                caller.ip(),
                destination,
            )
    }
}

impl Machine<'_> {
    /// `SendValue` or `SendLocal` to a by-value parameter whose declared
    /// type accepts the value as it is: write it into the window directly on `VmVal`.
    #[inline(never)]
    pub(super) fn send(&mut self, position: Position, source: Reg) -> Step {
        let val = self
            .registers
            .val_at(position.frame.base() + source.index());
        if val.is_undef() {
            return Step::Slow;
        }
        if !val.is_ref_handle()
            && let Some(call) = self.stack.last_call().copied()
            && let PreparedCallee::Php(function) = call.callee
            && !call.flags.contains(CallFlags::SIDE_ENTRIES)
        {
            let index = call.sent as usize;
            if self.accepts_argument_vm(function, index, val) {
                self.registers.heap.inc_ref(val);
                self.registers.write_val_empty(call.base() + index, val);
                if let Some(call) = self.stack.last_call_mut() {
                    call.mark_sent(index, true);
                }
                return Step::Done(position.ip);
            }
        }
        let Some(value) = self.registers.heap.to_value_deref(val) else {
            return Step::Slow;
        };
        self.send_owned(position, value).unwrap_or(Step::Slow)
    }

    /// `SendTake`: a temporary read once, moved into the callee's window.
    /// Zero RC traffic when moving directly into a matching PHP parameter!
    #[inline(never)]
    pub(super) fn send_take(&mut self, position: Position, source: Reg) -> Step {
        let slot = position.frame.base() + source.index();
        let val = self.registers.val_at(slot);
        if val.is_undef() || val.is_ref_handle() {
            return Step::Slow;
        }
        if let Some(call) = self.stack.last_call().copied()
            && let PreparedCallee::Php(function) = call.callee
            && !call.flags.contains(CallFlags::SIDE_ENTRIES)
        {
            let index = call.sent as usize;
            if self.accepts_argument_vm(function, index, val) {
                self.registers.move_slot(slot, call.base() + index);
                if let Some(call) = self.stack.last_call_mut() {
                    call.mark_sent(index, true);
                }
                return Step::Done(position.ip);
            }
        }
        let Some(value) = self.registers.take_defined(slot) else {
            return Step::Slow;
        };
        match self.send_owned(position, value) {
            Ok(step) => step,
            Err(value) => {
                self.registers.put(slot, value);
                Step::Slow
            }
        }
    }

    #[inline(always)]
    pub(crate) fn accepts_argument_vm(
        &self,
        function: FunctionIndex,
        index: usize,
        val: VmVal,
    ) -> bool {
        let facts = self.code.facts(function);
        if !facts.takes_value(index) {
            return false;
        }
        !facts.is_typed(index)
            || self.code.parameter_masks(function)[index]
                .intersects(self.registers.heap.own_type(val))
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
    /// for `float $x` stays in the loop). `false`, with `value` untouched, for
    /// anything else.
    #[inline(never)]
    pub(crate) fn accepts_on_second_look(
        &self,
        function: FunctionIndex,
        index: usize,
        value: &mut Value,
    ) -> bool {
        let facts = self.code.facts(function);
        if let Value::Object(_) = value {
            return self.accepts_object_argument(function, index, value);
        }
        let Value::Int(integer) = *value else {
            return false;
        };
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
                .is_some_and(|declared| {
                    crate::types::closure_for_callable(
                        value,
                        &self.code.unit(function).types[declared.index()],
                    ) || self.class_type_matches(function, declared, value)
                })
    }

    /// Whether `value` is an object of a class that the absolute class, union,
    /// or intersection type `declared` of `function` allows, checked directly
    /// by pre-interned `NameKey` and pointer-walk ancestry with no cache.
    #[inline]
    fn class_type_matches(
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
        // `spl_object_id($object)`: an object needs no coercion, and the
        // batch loop answers the call (`Vm::object_id_call`).
        if let CallTarget::Intrinsic(crate::intrinsics::Intrinsic::Class(
            crate::class_intrinsics::ClassFunction::ObjectId,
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

    /// For a lean native call: a by-value parameter that is not variadic,
    /// or any argument of a function whose parameters all take values,
    /// its variadic one collecting arguments by position (their types are
    /// the function's to check, at the call).
    #[inline(never)]
    fn native_accepts(&self, id: phera_extension_api::NativeId, index: usize) -> bool {
        let Some(entry) = self.registry.function_at(id) else {
            return false;
        };
        match entry.params.get(index) {
            Some(parameter) if !parameter.variadic => !parameter.by_ref,
            _ => {
                entry.params.last().is_some_and(|last| last.variadic)
                    && entry.params.iter().all(|parameter| !parameter.by_ref)
            }
        }
    }

    /// `Call` of a prepared function, method or closure written in PHP whose
    /// arguments all arrived positionally and passed their checks: push the
    /// frame. `$this` and a closure's captures are in the window already.
    #[inline(never)]
    pub(super) fn enter_prepared<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
    ) -> Step {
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
            return Step::Slow;
        }
        if !GUARDED && call.kind == CallKind::Method {
            let value = match facts.leaf {
                crate::function_facts::FunctionLeaf::ReturnParentCall
                    if sent == 1
                        && facts.takes_value(0)
                        && self.stack.depth().saturating_add(1) < self.frame_limit =>
                {
                    self.registers.object_at(call.start()).and_then(|this| {
                        self.parent_reader_value(function, this, self.registers.val_at(call.base()))
                    })
                }
                crate::function_facts::FunctionLeaf::ReturnBinaryInt(..)
                    if facts.takes_value(0) =>
                {
                    self.direct_leaf_value(
                        function,
                        facts,
                        self.registers.window_vals(call.base(), sent),
                    )
                }
                crate::function_facts::FunctionLeaf::ReturnBinary(..) => {
                    let args = self.registers.window_vals(call.base(), sent);
                    super::fast_leaf::BinaryLeaf::of(facts)
                        .and_then(|leaf| leaf.evaluate_vm(args, &self.registers.heap, &[]))
                }
                _ => None,
            };
            if let Some(value) = value {
                if self.stack.pop_plain().is_none() {
                    return Step::Slow;
                }
                self.registers.truncate(call.start());
                return self.finish_leaf(position, destination, value, function);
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
            frame.mark_called();
        }
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(Position { frame, ip: 0 })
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

/// Zero-conversion `VmVal` version of [`return_fits`].
#[inline(always)]
pub(crate) fn return_fits_vm(mask: phera_bytecode::TypeMask, val: VmVal, heap: &VmHeap) -> bool {
    mask.intersects(heap.own_type(val))
        || (mask.intersects(phera_bytecode::TypeMask::VOID) && val.is_null())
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
