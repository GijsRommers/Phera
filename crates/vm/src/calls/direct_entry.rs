//! A call whose arguments need no call of their own, entered in one step.
//!
//! ```php
//! $row = $this->find($id, 10, static::class);
//! // InitMethodCall, SendLocal, LoadInt, SendValue, FetchClassName, SendTake, Call
//! ```
//!
//! The instruction that finds a PHP callee reserves the callee's window and
//! goes on with what follows it: each send writes its argument straight to
//! its parameter's register, and the loads between them (a literal, a copied
//! variable, a class name, an array element) run in place. A parameter that
//! takes a reference gets one to the variable or property. When that reaches
//! the `Call`, the frame is pushed around the window: no record of a call
//! being prepared was made, and no argument was moved twice.
//!
//! The first instruction that is anything else (another call among the
//! arguments, an undefined variable, a type to convert) stops
//! it. Every instruction before that one has run, once and for good, so the
//! window becomes the prepared call it would have been
//! (`calls::prepared_call`) and the loop goes on there as it always did.
//!
//! ```php
//! $row = $this->find($this->key($id), 10);   // `key` runs before `find`'s sends
//! ```
//!
//! Once that other call has given its result, the same loop picks the
//! record up again and fills the rest of the window
//! ([`Machine::fill_window`]): the record is read once and written once,
//! however many arguments are left.

use phera_bytecode::{CallbackArguments, Instruction, Reg, TypeMask};
use phera_value::Shared;
use phera_value::{Object, Value};

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::prepared_call::{CallFlags, CallKind, PreparedCall, PreparedCallee};
use crate::classes::ClassIndex;
use crate::code_table::{FunctionIndex, FunctionShape};
use crate::fast::{ScalarStep, duplicate, store, store_integer};
use crate::function_facts::{FunctionFacts, FunctionLeaf};

/// How far the sends of a call went.
pub(super) struct Sent {
    /// The first instruction that did not run.
    pub(super) ip: usize,
    /// How many arguments have their register.
    pub(super) count: usize,
    /// Where the result goes, when that instruction is a `Call` that can be
    /// made as it is.
    pub(super) destination: Option<Reg>,
}

impl Sent {
    /// Nothing ran, and the loop goes on at `ip`.
    pub(super) fn none(ip: usize) -> Self {
        Self {
            ip,
            count: 0,
            destination: None,
        }
    }
}

impl Machine<'_> {
    /// Call the PHP function `function`, found by the instruction before
    /// `position`: run its sends and its `Call`, as far as they go.
    /// `receiver` is a method's `$this`; a static method has its called
    /// class in `called` instead.
    #[inline(always)]
    pub(super) fn enter_with_sends<const GUARDED: bool>(
        &mut self,
        position: Position,
        function: FunctionIndex,
        kind: CallKind,
        receiver: Option<Value>,
        called: Option<ClassIndex>,
    ) -> Step {
        let start = self.registers.len();
        let facts = self.code.facts(function);
        self.registers
            .grow_to(start + kind.prefix() + super::pending::window_of(facts));
        let mut call = PreparedCall::of_kind(PreparedCallee::Php(function), kind, start);
        if let Some(this) = receiver {
            self.registers.put_empty(start, this);
        } else if called != facts.class() {
            call.called = called;
        }
        self.fill_window::<GUARDED>(position, function, call, false)
    }

    /// Whether a call may be answered without a frame. In the guarded loop
    /// a destructor that is due goes first, and the debugger, which steps
    /// through that loop's instructions, has to stop inside every function.
    #[inline(always)]
    pub(super) fn may_skip_frame<const GUARDED: bool>(&self) -> bool {
        // `echo` is absent only where instructions run one at a time.
        !GUARDED || (!self.ids.has_doomed() && self.echo.is_some())
    }

    /// Whether the next instruction may run here: in the guarded loop a
    /// destructor that is due goes first.
    #[inline(always)]
    pub(super) fn no_destructor_waits<const GUARDED: bool>(&self) -> bool {
        !GUARDED || !self.ids.has_doomed()
    }

    /// The innermost prepared call, when it is to a PHP function and has
    /// nothing but arguments by position that passed their checks:
    /// [`Self::fill_window`] can go on with it.
    #[inline(always)]
    pub(super) fn plain_php_call(&self) -> Option<(FunctionIndex, PreparedCall)> {
        let call = self.stack.last_call()?;
        match call.callee {
            PreparedCallee::Php(function) if call.flags == CallFlags::default() => {
                Some((function, *call))
            }
            _ => None,
        }
    }

    /// Run the sends of `call`, a call of `function`, from `position` on,
    /// and its `Call`, as far as they go. `recorded` says whether the stack
    /// of prepared calls holds `call` already; if not, it is put there only
    /// when something stops the sends.
    ///
    /// `GUARDED` where a value can have a destructor: a load or a `Clear`
    /// that made one due stops the sends too, because it runs before the
    /// next instruction.
    #[inline(never)]
    pub(super) fn fill_window<const GUARDED: bool>(
        &mut self,
        position: Position,
        function: FunctionIndex,
        mut call: PreparedCall,
        recorded: bool,
    ) -> Step {
        let facts = self.code.facts(function);
        if !self.no_destructor_waits::<GUARDED>() {
            return self.stop_filling::<GUARDED>(position, call, recorded);
        }
        if facts.shape != FunctionShape::Plain {
            return self.fill_variadic::<GUARDED>(position, function, call, recorded);
        }
        let base = call.base();
        let Sent {
            ip,
            count: sent,
            destination,
        } = self.run_sends::<GUARDED>(position, function, facts, (base, call.sent as usize));
        let Some(destination) = destination else {
            if sent > 0 {
                call.mark_sent(sent - 1, true);
            }
            return self.stop_filling::<GUARDED>(Position { ip, ..position }, call, recorded);
        };
        let at = Position { ip, ..position };
        self.enter_filled::<GUARDED>(at, (function, facts), (call, recorded), sent, destination)
    }

    /// The `Call` at `position` of `call`, whose first `sent` arguments are
    /// in their registers and passed their checks. `recorded` says whether
    /// the stack of prepared calls holds it.
    #[inline(always)]
    fn enter_filled<const GUARDED: bool>(
        &mut self,
        position: Position,
        (function, facts): (FunctionIndex, &FunctionFacts),
        (call, recorded): (PreparedCall, bool),
        sent: usize,
        destination: Reg,
    ) -> Step {
        let (ip, base) = (position.ip, call.base());
        if recorded {
            // Before a leaf's result is sent on: that send is the outer
            // call's.
            let _ = self.stack.pop_plain();
        }
        let kind = call.kind;
        // A closure without a frame has its own way (`calls::closure_calls`),
        // and a parameter by reference may hold an argument that was sent
        // before this loop began.
        if matches!(kind, CallKind::Function | CallKind::Method)
            && facts.takes_values_only()
            && self.may_skip_frame::<GUARDED>()
            && !(GUARDED && self.registers.frees_any(call.start(), base + sent))
            && let Some(value) = self.entered_leaf(function, facts, (call.start(), base, sent))
        {
            if GUARDED {
                self.registers.release_frame(self.ids, call.start(), base);
            } else {
                self.registers.release_prepared(call.start(), base + sent);
            }
            let after = Position {
                ip: ip + 1,
                ..position
            };
            return self.finish_leaf::<GUARDED>(after, destination, value, function);
        }
        self.publish(ip + 1);
        let mut frame = Frame::of_kind(function, kind, base, Some(destination))
            .with_fast_return(kind != CallKind::Constructor && facts.is_fast_return());
        if sent < usize::from(facts.parameters) {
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

    /// The sends of a call of `function` from `position` on, and the loads
    /// between them, up to its `Call`: the arguments go to the registers from
    /// `base` up, of which `sent` have theirs. The function takes its
    /// arguments one by one ([`FunctionShape::Plain`]).
    #[inline(always)]
    pub(super) fn run_sends<const GUARDED: bool>(
        &mut self,
        position: Position,
        function: FunctionIndex,
        facts: &FunctionFacts,
        (base, mut sent): (usize, usize),
    ) -> Sent {
        use Instruction as I;
        let table = self.code;
        let caller = position.frame.function;
        let caller_base = position.frame.base();
        let code = table.instructions(caller);
        // Empty, and the cold record not read, when no parameter has a type.
        let masks: &[TypeMask] = if facts.typed_parameters() == 0 {
            &[]
        } else {
            table.parameter_masks(function)
        };
        let mut ip = position.ip;
        let destination = loop {
            let Some(instruction) = code.get(ip) else {
                break None;
            };
            let mut value = match *instruction {
                I::SendLocal { local: src }
                | I::SendValue { src, .. }
                | I::SendUserCallback {
                    src,
                    arguments: CallbackArguments::Positional,
                } => {
                    if !facts.takes_value(sent) {
                        if self.put_reference(position, (ip, instruction), (function, base, sent)) {
                            sent += 1;
                            ip += 1;
                            continue;
                        }
                        break None;
                    }
                    let slot = caller_base + src.index();
                    let operand = self.registers.slot_at(slot);
                    let Some(Some(stored)) = operand.as_deref() else {
                        break None;
                    };
                    if stored.is_reference() {
                        let Ok(target) = stored.try_deref() else {
                            break None;
                        };
                        duplicate(&target)
                    } else {
                        duplicate(stored)
                    }
                }
                I::SendTake { src, .. } => {
                    if !facts.takes_value(sent) {
                        break None;
                    }
                    let slot = caller_base + src.index();
                    let Some(Some(stored)) = self.registers.stored_at(slot) else {
                        break None;
                    };
                    if stored.is_reference() {
                        break None;
                    }
                    // An accepted argument changes registers where it is,
                    // including its heap handle. Only a conversion needs
                    // the value itself.
                    let ty = crate::types::own_type(stored);
                    let is_object = ty == TypeMask::OBJECT;
                    if passes(facts, masks, sent, ty)
                        || (is_object && self.accepts_object_argument(function, sent, stored))
                    {
                        self.registers.move_slot(slot, base + sent);
                        sent += 1;
                        ip += 1;
                        continue;
                    }
                    if is_object {
                        break None;
                    }
                    let Some(mut value) = self.registers.take_defined(slot) else {
                        break None;
                    };
                    if !self.accepts_on_second_look(function, sent, &mut value) {
                        self.registers.put_empty(slot, value);
                        break None;
                    }
                    value
                }
                I::SendConst { constant } => {
                    if !facts.takes_value(sent) {
                        break None;
                    }
                    match table.cache(caller).constants.get(constant.index()) {
                        Some(literal) => literal.clone(),
                        None => break None,
                    }
                }
                I::SendPath { path } => {
                    if !facts.takes_value(sent) {
                        if self.put_reference(position, (ip, instruction), (function, base, sent)) {
                            sent += 1;
                            ip += 1;
                            continue;
                        }
                        break None;
                    }
                    let at = Position {
                        ip: ip + 1,
                        ..position
                    };
                    match self.path_value(at, path) {
                        Some(value) => value,
                        None => break None,
                    }
                }
                // What an argument was computed from, such as the index of
                // `$list[$i]`.
                I::Clear { reg } => {
                    drop(self.registers.take_defined(caller_base + reg.index()));
                    ip += 1;
                    if !self.no_destructor_waits::<GUARDED>() {
                        break None;
                    }
                    continue;
                }
                I::ClearSet { registers } => {
                    let slots = &mut self.registers.tail_mut(caller_base);
                    let mut next = ip + 1;
                    let step = crate::fast::clear_set::<GUARDED, _>(registers, slots, &mut next);
                    if step == ScalarStep::Fallback {
                        break None;
                    }
                    ip = next;
                    if step == ScalarStep::Released && !self.no_destructor_waits::<GUARDED>() {
                        break None;
                    }
                    continue;
                }
                I::LoadInt { dst, value } => {
                    let slots = &mut self.registers.tail_mut(caller_base);
                    let stored = store_integer::<GUARDED, _>(slots, dst, i64::from(value));
                    ip += 1;
                    if stored == ScalarStep::Released && !self.no_destructor_waits::<GUARDED>() {
                        break None;
                    }
                    continue;
                }
                I::Call { dst, .. }
                    if sent >= usize::from(facts.required)
                        && sent <= usize::from(facts.parameters)
                        && self.stack.depth() < self.frame_limit =>
                {
                    break Some(dst);
                }
                _ => {
                    let at = Position {
                        ip: ip + 1,
                        ..position
                    };
                    let Some((dst, value)) = self.operand(at, instruction) else {
                        break None;
                    };
                    let slots = &mut self.registers.tail_mut(caller_base);
                    let stored = store::<GUARDED, _>(slots, dst, value);
                    ip += 1;
                    if stored == ScalarStep::Released && !self.no_destructor_waits::<GUARDED>() {
                        break None;
                    }
                    continue;
                }
            };
            if !masks.is_empty()
                && !passes(facts, masks, sent, crate::types::own_type(&value))
                && !self.accepts_on_second_look(function, sent, &mut value)
            {
                break None;
            }
            self.registers.put_empty(base + sent, value);
            sent += 1;
            ip += 1;
        };
        Sent {
            ip,
            count: sent,
            destination,
        }
    }

    /// The send `instruction` at `ip` to a parameter that takes no value:
    /// its reference in the register for argument `index` of `function`.
    /// Whether the send is done.
    #[inline(never)]
    fn put_reference(
        &mut self,
        position: Position,
        (ip, instruction): (usize, &Instruction),
        (function, base, index): (FunctionIndex, usize, usize),
    ) -> bool {
        let at = Position {
            ip: ip + 1,
            ..position
        };
        let Some(reference) = self.sent_reference(at, instruction, (function, index)) else {
            return false;
        };
        self.registers.put_empty(base + index, reference);
        true
    }

    /// The register and value of a load that feeds a later send, when the
    /// loop itself would finish it without the VM. Nothing is stored yet.
    #[inline(never)]
    pub(super) fn operand(
        &mut self,
        position: Position,
        load: &Instruction,
    ) -> Option<(Reg, Value)> {
        use Instruction as I;
        let caller = position.frame.function;
        let base = position.frame.base();
        Some(match *load {
            I::Move { dst, src } => {
                let operand = self.registers.slot_at(base + src.index());
                let value = operand.as_deref()?.as_ref()?;
                let value = value.try_deref().ok()?;
                (dst, duplicate(&value))
            }
            I::FetchClassName { dst, class } => (dst, self.class_name(position, class)?),
            I::FetchNamedClassConstant { dst, class, name } => {
                (dst, self.ready_named_class_constant(position, class, name)?)
            }
            I::FetchIndex {
                dst,
                base: array,
                index,
                mode,
                ..
            } => {
                let slots = &mut self.registers.tail_mut(base);
                (
                    dst,
                    crate::fast_values::array_element(slots, array, index, mode)?,
                )
            }
            I::LoadConst { dst, constant } => {
                let constants = &self.code.cache(caller).constants;
                (dst, constants.get(constant.index())?.clone())
            }
            I::LoadNull { dst } => (dst, Value::Null),
            I::LoadBool { dst, value } => (dst, Value::Bool(value)),
            _ => return None,
        })
    }

    /// `f(...$list)` and `call_user_func_array($f, $list)` from the unpacked
    /// array at `position` on, when that is the last argument and fills
    /// parameters of `function` that take its elements as they are: runs the
    /// `Call` too. `None`, with nothing changed, for any other.
    #[inline(never)]
    fn spread_and_enter<const GUARDED: bool>(
        &mut self,
        position: Position,
        function: FunctionIndex,
        call: PreparedCall,
    ) -> Option<Step> {
        let code = self.code.instructions(position.frame.function);
        let [
            Instruction::SendSpread { src }
            | Instruction::SendUserCallback {
                src,
                arguments: CallbackArguments::Array,
            },
            Instruction::Call { dst, .. },
            ..,
        ] = code.get(position.ip..)?
        else {
            return None;
        };
        let list = {
            let operand = self.registers.slot_at(position.frame.base() + src.index());
            let value = operand.as_deref()?.as_ref()?.try_deref().ok()?;
            let Value::Array(list) = &*value else {
                return None;
            };
            // Names are for the general way.
            list.list_slots()?;
            list.clone()
        };
        let facts = self.code.facts(function);
        if facts.shape != FunctionShape::Plain
            || !facts.takes_values_only()
            || call.flags != CallFlags::default()
            || self.stack.depth() >= self.frame_limit
        {
            return None;
        }
        let (_, elements) = list.list_slots()?;
        let first = call.sent as usize;
        let sent = first + elements.len();
        if sent < usize::from(facts.required) || sent > usize::from(facts.parameters) {
            return None;
        }
        let masks = match facts.typed_parameters() {
            0 => &[],
            _ => self.code.parameter_masks(function),
        };
        let fits = |(index, element): (usize, &Option<Value>)| match element {
            None | Some(Value::Reference(_)) => false,
            Some(value) => {
                masks.is_empty()
                    || passes(facts, masks, first + index, crate::types::own_type(value))
            }
        };
        if !elements.iter().enumerate().all(fits) {
            return None;
        }
        let base = call.base();
        for (index, value) in elements.iter().flatten().enumerate() {
            self.registers
                .put_empty(base + first + index, duplicate(value));
        }
        let at = Position {
            ip: position.ip + 1,
            ..position
        };
        Some(self.enter_filled::<GUARDED>(at, (function, facts), (call, false), sent, *dst))
    }

    /// Records the call whose window [`Self::fill_window`] could not finish,
    /// and goes on at the instruction it stopped at: a send that binds a
    /// reference, spreads an array or has no parameter of its own runs here
    /// too (`calls::fast_wide_calls`). The loop then comes
    /// back for what follows it.
    #[inline(never)]
    pub(super) fn stop_filling<const GUARDED: bool>(
        &mut self,
        position: Position,
        call: PreparedCall,
        recorded: bool,
    ) -> Step {
        // Most often the rest of the call needs no more than that.
        if !recorded
            && self.no_destructor_waits::<GUARDED>()
            && let PreparedCallee::Php(function) = call.callee
            && self.goes_on_wide(&call, position)
        {
            if self.is_spread(position)
                && let Some(step) = self.spread_and_enter::<GUARDED>(position, function, call)
            {
                return step;
            }
            let step = self.fill_wide::<GUARDED>(position, true, (call, function), false);
            if !matches!(step, Step::Slow) {
                return step;
            }
        }
        if !recorded {
            self.stack.push_call(call, None);
        } else if let Some(record) = self.stack.last_call_mut() {
            *record = call;
        }
        if !self.no_destructor_waits::<GUARDED>() {
            return Step::Done(position.ip);
        }
        let Some(&instruction) = self
            .code
            .instructions(position.frame.function)
            .get(position.ip)
        else {
            return Step::Done(position.ip);
        };
        let after = Position {
            ip: position.ip + 1,
            ..position
        };
        // Most often an argument has to be computed first.
        if !matches!(
            instruction,
            Instruction::SendLocal { .. }
                | Instruction::SendTake { .. }
                | Instruction::SendValue { .. }
                | Instruction::SendConst { .. }
                | Instruction::SendPath { .. }
                | Instruction::SendSpread { .. }
                | Instruction::SendUserCallback { .. }
                | Instruction::NameArgument { .. }
                | Instruction::Call { .. }
        ) {
            return Step::Done(position.ip);
        }
        // A plain function's sends stop at a reference, more than any other.
        let binds = self.takes_one_more(&call);
        let mut step = match binds {
            true => self.send_one(after, instruction),
            false => Step::Slow,
        };
        if matches!(step, Step::Slow) {
            step = self.continue_wide::<GUARDED>(position, true);
        }
        if !binds && matches!(step, Step::Slow) {
            step = self.send_one(after, instruction);
        }
        match step {
            Step::Slow => Step::Done(position.ip),
            step => step,
        }
    }

    /// Whether the instruction at `position` unpacks an array of arguments.
    #[inline]
    fn is_spread(&self, position: Position) -> bool {
        let code = self.code.instructions(position.frame.function);
        matches!(
            code.get(position.ip),
            Some(
                Instruction::SendSpread { .. }
                    | Instruction::SendUserCallback {
                        arguments: CallbackArguments::Array,
                        ..
                    }
            )
        )
    }

    /// Whether the instruction at `position` is one that only
    /// [`Self::fill_wide`] runs: a named argument, an unpacked array, an
    /// argument past the last parameter, or the `Call` after such.
    fn goes_on_wide(&self, call: &PreparedCall, position: Position) -> bool {
        let code = self.code.instructions(position.frame.function);
        match code.get(position.ip) {
            Some(
                Instruction::NameArgument { .. }
                | Instruction::SendSpread { .. }
                | Instruction::SendUserCallback {
                    arguments: CallbackArguments::Array,
                    ..
                }
                | Instruction::Call { .. },
            ) => true,
            Some(
                Instruction::SendLocal { .. }
                | Instruction::SendTake { .. }
                | Instruction::SendValue { .. }
                | Instruction::SendConst { .. }
                | Instruction::SendPath { .. },
            ) => !self.takes_one_more(call),
            _ => false,
        }
    }

    /// Whether the function is a plain one with a parameter for the next
    /// argument by position.
    fn takes_one_more(&self, call: &PreparedCall) -> bool {
        let PreparedCallee::Php(function) = call.callee else {
            return true;
        };
        let facts = self.code.facts(function);
        facts.shape == FunctionShape::Plain && call.sent < u32::from(facts.parameters)
    }

    /// The result of a call that needs no frame. Its window starts at
    /// register `start`; the `count` arguments, checked, are from `base` up.
    #[inline(always)]
    pub(super) fn entered_leaf(
        &self,
        function: FunctionIndex,
        facts: &FunctionFacts,
        (start, base, count): (usize, usize, usize),
    ) -> Option<Value> {
        if facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF != 0 {
            let arguments = self.registers.window(base, count);
            return self.direct_leaf_value(function, facts, arguments);
        }
        if facts.leaf == FunctionLeaf::ReturnParentCall
            && count == 1
            && let Some(Some(Value::Object(this))) = self.registers.stored_at(start)
            && self.stack.depth().saturating_add(1) < self.frame_limit
        {
            return self.parent_reader_value(
                function,
                facts,
                this,
                self.registers.one(base).as_slice(),
            );
        }
        None
    }

    /// `return parent::offsetGet($key);` where the parent's method is a
    /// native read of the object: its result, without either frame.
    #[inline(never)]
    pub(super) fn parent_reader_value(
        &self,
        function: FunctionIndex,
        facts: &FunctionFacts,
        this: &Shared<Object>,
        arguments: &[Option<Value>],
    ) -> Option<Value> {
        let (handler, mask) = self.parent_reader(function)?;
        if (self.classes.has_lazy_objects && this.lazy().is_some())
            || !this
                .class
                .as_any()
                .downcast_ref::<crate::classes::Class>()?
                .derives_from_index(facts.class()?)
        {
            return None;
        }
        let [Some(argument)] = arguments else {
            return None;
        };
        if !mask.intersects(super::native_signature::native_type(argument)) {
            return None;
        }
        let value = handler(this, arguments)?;
        facts
            .return_mask
            .is_none_or(|mask| super::fast_calls::return_fits(mask, &value))
            .then_some(value)
    }
}

/// Whether an argument of type `ty` passes parameter `index`, which takes a
/// value, by its built-in types alone. `masks` is empty when no parameter of
/// the function has a type.
#[inline(always)]
fn passes(facts: &FunctionFacts, masks: &[TypeMask], index: usize, ty: TypeMask) -> bool {
    // An untyped parameter's mask takes all but a resource, which has no bit.
    masks.get(index).is_none_or(|mask| mask.intersects(ty)) || !facts.is_typed(index)
}
