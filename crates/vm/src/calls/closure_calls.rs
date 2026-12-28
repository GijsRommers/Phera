//! Calls of a closure: `$next($request)`.
//!
//! ```php
//! $scale = fn (int $value) => $value * $factor;
//! $total += $scale(3);            // InitDynamicCall, LoadInt, SendValue, Call
//! $trim = trim(...);              // a closure too, but one of a function:
//! $name = $trim($name);           // it is called as `trim($name)` is
//! ```
//!
//! A closure says what it runs in one small record ([`ClosureEntry`]), made
//! with it. The closure of a named function or method is then called like
//! that function or method. The window of a closure written in PHP holds the
//! closure, its `$this`, the arguments and the values it captured:
//!
//! ```text
//! [ closure, $this | $value | $factor, locals... ]
//! ```
//!
//! The arguments go there first. Everything else only has to be there when
//! the call gets a frame, or when another call comes between the arguments:
//! the body of `$scale` above is one operation, which reads `$factor` where
//! the closure keeps it.

use phera_value::Shared;

use phera_bytecode::{CallbackArguments, Instruction, Reg, Visibility};
use phera_value::{Object, Value};

use crate::calls::call_state::CallTarget;
use crate::calls::direct_entry::Sent;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::native_loop_callbacks::put_captures;
use crate::calls::prepared_call::{CallKind, PreparedCall, PreparedCallee};
use crate::classes::class::ClassOrigin;
use crate::classes::{Class, ClassIndex, ClassTable, MethodBody};
use crate::closures::{ClosureEntry, ClosureState};
use crate::code_table::{FunctionIndex, FunctionShape};
use crate::function_facts::FunctionFacts;

impl Machine<'_> {
    /// `InitDynamicCall`, and `InitUserCallback` of `call_user_func()`: a
    /// closure or an invokable object, most often, or a function by its name,
    /// else any other callable value.
    #[inline(always)]
    pub(super) fn init_dynamic_call<const GUARDED: bool>(
        &mut self,
        position: Position,
        callee: Reg,
    ) -> Step {
        let slot = position.frame.base() + callee.index();
        let object = match self.registers.value_at(slot) {
            Some(Value::Object(object)) => Some(object.clone()),
            Some(Value::InternedStr(_) | Value::String(_)) => {
                return self.call_named::<GUARDED>(position, callee);
            }
            Some(Value::Reference(cell)) => match cell.try_borrow().as_deref() {
                Ok(Value::Object(object)) => Some(object.clone()),
                _ => None,
            },
            _ => None,
        };
        match object {
            Some(object) => self.call_object::<GUARDED>(position, callee, object),
            None => self.prepare_callable::<GUARDED>(position, callee),
        }
    }

    /// Call `object`, the value of register `callee`: run the sends and the
    /// `Call` from `position` on, as far as they go.
    #[inline(never)]
    pub(super) fn call_object<const GUARDED: bool>(
        &mut self,
        position: Position,
        callee: Reg,
        object: Shared<Object>,
    ) -> Step {
        let Ok(native) = object.native.try_borrow() else {
            return self.prepare_callable::<GUARDED>(position, callee);
        };
        let state = native
            .as_ref()
            .and_then(|state| state.downcast_ref::<ClosureState>());
        let Some((state, ClosureEntry::Closure(function))) =
            state.map(|state| (state, state.entry))
        else {
            let entry = state.map(|state| (state.entry, method_context(state)));
            drop(native);
            return self.call_wrapped::<GUARDED>((position, callee), object, entry);
        };
        let facts = self.code.facts(function);
        if let Some(step) = self.call_without_frame::<GUARDED>(position, (function, facts), state) {
            return step;
        }
        let start = self.registers.len();
        let base = start + CallKind::Closure.prefix();
        self.registers
            .grow_to(base + super::pending::window_of(facts));
        let sent = match facts.shape {
            FunctionShape::Plain if self.no_destructor_waits::<GUARDED>() => {
                self.run_sends::<GUARDED>(position, function, facts, (base, 0))
            }
            _ => Sent::none(position.ip),
        };
        let this = state
            .context
            .as_ref()
            .and_then(|context| context.receiver.as_ref());
        if let Some(this) = this {
            self.registers
                .put_empty(start + 1, Value::Object(this.clone()));
        }
        if !state.captures.is_empty() {
            put_captures(self.registers, base + usize::from(facts.parameters), state);
        }
        drop(native);
        self.registers.put_empty(start, Value::Object(object));
        let Some(destination) = sent.destination else {
            let mut call =
                PreparedCall::of_kind(PreparedCallee::Php(function), CallKind::Closure, start);
            if sent.count > 0 {
                call.mark_sent(sent.count - 1, true);
            }
            let stopped = Position {
                ip: sent.ip,
                ..position
            };
            return self.stop_filling::<GUARDED>(stopped, call, false);
        };
        self.publish(sent.ip + 1);
        let mut frame = Frame::of_kind(function, CallKind::Closure, base, Some(destination))
            .with_fast_return(facts.is_fast_return());
        if sent.count < usize::from(facts.parameters) {
            frame = frame.with_passed(sent.count);
        }
        self.stack.push(frame);
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(0)
    }

    /// [`Self::call_object`] for an object that is not a closure written in
    /// PHP: the closure of a named function or method, which runs `entry`, or
    /// an object with `__invoke`.
    #[inline(never)]
    fn call_wrapped<const GUARDED: bool>(
        &mut self,
        (position, callee): (Position, Reg),
        object: Shared<Object>,
        entry: Option<(ClosureEntry, Option<MethodCall>)>,
    ) -> Step {
        let code = self.code.instructions(position.frame.function);
        // `$closure(...)` is `$closure`: the VM's way finds it.
        if matches!(
            code.get(position.ip),
            Some(Instruction::MakeCallable { .. })
        ) {
            return self.prepare_callable::<GUARDED>(position, callee);
        }
        let (function, (this, called)) = match entry {
            Some((ClosureEntry::Function(function), _)) => {
                return self.enter_with_sends::<GUARDED>(
                    position,
                    function,
                    CallKind::Function,
                    None,
                    None,
                );
            }
            Some((ClosureEntry::Native(id), _)) => {
                return match self.prepare_native::<GUARDED>(position, id) {
                    Step::Slow => self.prepare_callable::<GUARDED>(position, callee),
                    step => step,
                };
            }
            Some((ClosureEntry::Method(function), Some(method))) => (function, method),
            None if let Some(function) = invoke_method(self.classes, &object) => {
                (function, (Some(object), None))
            }
            _ => return self.prepare_callable::<GUARDED>(position, callee),
        };
        self.prepare_php_method::<GUARDED>(position, function, this, called)
    }

    /// The class scope (`self::`) of `frame`, the running frame of a closure.
    #[inline]
    pub(super) fn closure_scope(&self, frame: Frame) -> Option<ClassIndex> {
        let Some(Value::Object(closure)) = self.registers.value_at(frame.start()) else {
            return None;
        };
        let native = closure.native.borrow();
        let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
        Some(state.context.as_ref()?.scope.index)
    }

    /// A call whose body is one operation on its arguments and captures, and
    /// whose arguments are at hand: `$scale($value, 2)`. `None`, with nothing
    /// changed, for any other call.
    #[inline(always)]
    fn call_without_frame<const GUARDED: bool>(
        &mut self,
        position: Position,
        (function, facts): (FunctionIndex, &FunctionFacts),
        state: &ClosureState,
    ) -> Option<Step> {
        use Instruction as I;
        if facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF == 0
            || usize::from(facts.parameters) > LEAF_ARGUMENTS
            || !self.may_skip_frame::<GUARDED>()
            || self.stack.depth() >= self.frame_limit
        {
            return None;
        }
        let base = position.frame.base();
        let mut code = self
            .code
            .instructions(position.frame.function)
            .get(position.ip..)?
            .iter();
        // The caller's registers with the arguments, and one bit for each
        // that the call empties.
        let mut arguments = [0; LEAF_ARGUMENTS];
        let mut taken = 0u8;
        let mut count = 0;
        let destination = loop {
            let slot = match *code.next()? {
                I::SendLocal { local: src }
                | I::SendValue { src, .. }
                | I::SendUserCallback {
                    src,
                    arguments: CallbackArguments::Positional,
                } => base + src.index(),
                I::SendTake { src, .. } => {
                    taken |= 1 << count;
                    base + src.index()
                }
                // Loading a literal again would change nothing, so a call
                // that is not made here may start over. The arguments stay in
                // their registers: `$sub(5, 3)` needs one of them twice.
                I::LoadInt { dst, value } => {
                    let slot = base + dst.index();
                    if arguments[..count].contains(&slot)
                        || !matches!(
                            self.registers.value_at(slot),
                            None | Some(Value::Int(_) | Value::Null | Value::Boolean(_))
                        )
                    {
                        return None;
                    }
                    self.registers.put_fast(slot, Value::Int(i64::from(value)));
                    continue;
                }
                I::Call { dst, .. } => break dst,
                _ => return None,
            };
            let value = self.registers.value_at(slot)?;
            if count == usize::from(facts.parameters)
                || value.is_reference()
                || (facts.is_typed(count)
                    && !self.code.parameter_masks(function)[count]
                        .intersects(crate::types::own_type(value)))
                || (GUARDED && matches!(value, Value::Object(_) | Value::Array(_)))
            {
                return None;
            }
            arguments[count] = slot;
            count += 1;
        };
        let registers = &*self.registers;
        let value = self.leaf_value(
            function,
            facts,
            count,
            |index| registers.value_at(*arguments.get(index)?),
            &state.captures,
        )?;
        for (index, &slot) in arguments[..count].iter().enumerate() {
            if taken >> index & 1 != 0 {
                self.registers.take_defined(slot);
            }
        }
        let after = self.code.instructions(position.frame.function).len() - code.len();
        self.registers.put_fast(base + destination.index(), value);
        if self.no_destructor_waits::<GUARDED>() && self.spend_work() {
            self.publish(after);
            return Some(Step::Yield);
        }
        Some(Step::Done(after))
    }
}

/// The most arguments of a call without a frame.
const LEAF_ARGUMENTS: usize = 3;

/// The `$this` of a call of a method, or its called class without one.
pub(crate) type MethodCall = (Option<Shared<Object>>, Option<ClassIndex>);

/// The `__invoke` written in PHP that a call of `object` runs.
pub(crate) fn invoke_method(classes: &ClassTable, object: &Object) -> Option<FunctionIndex> {
    let class = object.class.as_any().downcast_ref::<Class>()?;
    let method = class.magic.as_ref()?.invoke.as_ref()?;
    let MethodBody::User(function) = method.body else {
        return None;
    };
    (class.origin == ClassOrigin::User
        && !method.is_abstract
        && !method.is_static
        && method.visibility == Visibility::Public
        && !(classes.has_lazy_objects && object.lazy().is_some()))
    .then_some(function)
}

/// How the closure of a method calls that method.
#[inline]
pub(crate) fn method_context(state: &ClosureState) -> Option<MethodCall> {
    let context = match state.target() {
        None => state.context.as_ref()?,
        Some(CallTarget::Method { context, .. }) => context,
        Some(_) => return None,
    };
    let this = context.receiver.clone();
    let called = this.is_none().then_some(context.called.index);
    Some((this, called))
}
