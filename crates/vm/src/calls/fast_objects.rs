//! `new`, closure calls and `$this` in the interpreter loop.
//!
//! ```php
//! $point = new Point(1, 2);   // New: allocate, prepare the constructor
//! $total += $scale($value);   // InitDynamicCall of a closure
//! return $this;               // FetchThis
//! ```
//!
//! `new` of a class whose property defaults are all literals allocates the
//! object from the class's template and prepares the public constructor
//! written in PHP, if there is one, as a method call with the new object as
//! `$this`. A closure call puts the closure object, its bound `$this` and
//! its captured values into the window. Anything else (an abstract class,
//! defaults that run code, an inaccessible constructor, a closure made from a
//! callable) answers [`Step::Slow`] without having changed anything.

use std::rc::Rc;

use phera_bytecode::{ClassKind, Instruction, Reg, SymbolId, Visibility};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::native_loop_callbacks::put_captures;
use crate::calls::php_windows::{push_constructed, push_lexical_closure_call, push_php_call};
use crate::calls::prepared_call::CallKind;
use crate::classes::MethodBody;
use crate::classes::class::ClassOrigin;
use crate::closures::{ClosureOrigin, ClosureState};
use crate::code_table::FunctionShape;

impl Machine<'_> {
    /// `New` of a class this file has linked (including `self` and `static`),
    /// with literal defaults and no constructor or a public constructor.
    #[inline(always)]
    pub(super) fn new_object<const GUARDED: bool>(
        &mut self,
        position: Position,
        symbol: SymbolId,
    ) -> Step {
        use phera_bytecode::name_keys::{key_self, key_static};
        let function = position.frame.function;
        let class = if let Some(named) = self.code.unit_symbol_class(function, symbol, self.classes)
        {
            named.clone()
        } else {
            let key = self.code.unit_symbol_key(function, symbol);
            if key == key_static() {
                let Some(called) = self.current_context().and_then(|ctx| ctx.called()) else {
                    return Step::Slow;
                };
                called
            } else if key == key_self() {
                let Some(scope) = self.caller_scope(position) else {
                    return Step::Slow;
                };
                scope.clone()
            } else {
                return Step::Slow;
            }
        };
        let Some(template) = self.classes.template(&class) else {
            return Step::Slow;
        };
        // An object with a destructor makes the plain loop unsafe: the
        // general handler creates it, and the next batch is guarded.
        if class.origin == ClassOrigin::Closure
            || (class.origin == ClassOrigin::Native && class.name == "Generator")
            || class.kind != ClassKind::Class
            || crate::Vm::check_script_construction(&class).is_err()
            || class.is_abstract
            || class.is_throwable
            || (!GUARDED
                && class
                    .magic
                    .as_ref()
                    .is_some_and(|magic| magic.destruct.is_some()))
        {
            return Step::Slow;
        }
        let constructor = match &class.constructor {
            None => None,
            Some(method) => match method.body {
                MethodBody::User(function)
                    if method.visibility == Visibility::Public && !method.is_abstract =>
                {
                    Some(function)
                }
                MethodBody::Native(entry)
                    if method.visibility == Visibility::Public
                        && !method.is_abstract
                        && !method.is_static =>
                {
                    let template = template.clone();
                    let object = self
                        .classes
                        .allocate_with_properties(class.clone(), template);
                    if (entry.quiet.is_some() || entry.direct.is_some())
                        && let Some(ip) = self.construct_directly(position, entry, &object)
                    {
                        return Step::Done(ip);
                    }
                    let Some(scope) =
                        crate::classes::method_lookup::declaring_class(&class, method)
                    else {
                        return Step::Slow;
                    };
                    let method = method.clone();
                    let context = crate::classes::MethodContext {
                        scope,
                        called: class,
                        receiver: Some(object),
                        invocation: crate::classes::Invocation::Constructor,
                    };
                    // A native constructor needs its full invocation context
                    // at Call, including the receiver it will return.
                    return self.prepare_native_method(position, context, method);
                }
                _ => return Step::Slow,
            },
        };
        let template = template.clone();
        let object = self.classes.allocate_with_properties(class, template);
        if constructor.is_none()
            && let Some(Instruction::Call { dst, .. }) = self
                .code
                .instructions(position.frame.function)
                .get(position.ip)
        {
            let slots = &mut self.registers.tail_mut(position.frame.base());
            if let Some(slot) = slots.get_mut(dst.index())
                && (!GUARDED
                    || slot.as_ref().is_none_or(|v| {
                        matches!(
                            v,
                            Value::Null
                                | Value::Boolean(_)
                                | Value::Int(_)
                                | Value::Double(_)
                                | Value::InternedStr(_)
                                | Value::String(_)
                        )
                    }))
            {
                *slot = Some(Value::Object(object));
                return Step::Done(position.ip + 1);
            }
        }
        match constructor {
            Some(function) => {
                let this = Some(Value::Object(object));
                if !GUARDED {
                    return self.enter_with_sends(
                        position,
                        function,
                        CallKind::Constructor,
                        this,
                        None,
                    );
                }
                let parts = (&mut *self.stack, &mut *self.registers);
                push_php_call(self.code, parts, function, CallKind::Constructor, [this]);
            }
            None => push_constructed((&mut *self.stack, &mut *self.registers), object),
        }
        // The constructor's arguments, and its `Call`, run here too.
        self.continue_call::<GUARDED>(position, true)
    }

    /// `new ReflectionClass($name)` with arguments that are at hand: runs
    /// the built-in constructor on them, and answers where the function goes
    /// on. `None` with nothing changed when an argument has to be evaluated
    /// or converted first, or the constructor needs the VM.
    #[inline(never)]
    fn construct_directly(
        &mut self,
        position: Position,
        entry: phera_extension_api::MethodEntry,
        object: &Rc<phera_value::Object>,
    ) -> Option<usize> {
        use super::native_signature::{
            DIRECT_SITE_ARGUMENTS, direct_site, fits_positional, run_direct,
        };
        use Instruction as I;
        if !self.runs_lean() {
            return None;
        }
        let function = position.frame.function;
        let base = position.frame.base();
        let table = self.code;
        let code = table.instructions(function);
        let mut ip = position.ip;
        let mut arguments: [Option<Value>; DIRECT_SITE_ARGUMENTS] = [None, None, None];
        let mut count = 0;
        let destination = loop {
            let instruction = code.get(ip)?;
            ip += 1;
            let value = match instruction {
                &(I::SendLocal { local: src }
                | I::SendValue { src, .. }
                | I::SendTake { src, .. }) => match self.registers.stored_at(base + src.index()) {
                    Some(Some(value)) if !value.is_reference() => value.clone(),
                    _ => return None,
                },
                I::SendConst { constant } => table
                    .cache(function)
                    .constants
                    .get(constant.index())?
                    .clone(),
                &I::Call { dst, .. } => break dst,
                // A load that runs no code: the general sequence can do it
                // again when the constructor declines.
                load => {
                    let (register, value) = self.operand(Position { ip, ..position }, load)?;
                    self.registers.put(base + register.index(), value);
                    continue;
                }
            };
            *arguments.get_mut(count)? = Some(value);
            count += 1;
        };
        let sent = &arguments[..count];
        match entry.quiet {
            Some(handler) if fits_positional(entry, count) => {
                let mut env = super::fast_native_methods::quiet_env!(self, function);
                handler(&mut env, Some(object), object.class.name(), sent)?;
            }
            _ => {
                let (handler, masks) = direct_site(entry, count)?;
                run_direct((handler, &masks), object, sent)?;
            }
        }
        for instruction in &code[position.ip..ip] {
            if let &I::SendTake { src, .. } = instruction {
                drop(self.registers.take_defined(base + src.index()));
            }
        }
        self.registers
            .put(base + destination.index(), Value::Object(object.clone()));
        Some(ip)
    }

    /// `InitDynamicCall` of a closure written in PHP: when immediately followed
    /// by a 0-arg `Call` or 1-arg `Send* + Call`, enter the closure frame
    /// directly without pushing/popping a `PreparedCall`. Otherwise prepare the
    /// window with the closure object, bound `$this`, and captures.
    #[inline(always)]
    pub(super) fn prepare_closure<const GUARDED: bool>(
        &mut self,
        position: Position,
        callee: Reg,
    ) -> Step {
        let base = position.frame.base();
        let slot = base + callee.index();
        let Some(Some(Value::Object(object))) = self.registers.stored_at(slot) else {
            return Step::Slow;
        };
        if let Some(class) = object
            .class
            .as_any()
            .downcast_ref::<crate::classes::Class>()
            && class.origin == ClassOrigin::User
            && let Some(method) = class.magic.as_ref().and_then(|magic| magic.invoke.as_ref())
            && let MethodBody::User(function) = method.body
            && !method.is_abstract
            && !method.is_static
            && method.visibility == Visibility::Public
            && !(self.classes.has_lazy_objects && object.lazy().is_some())
            && !matches!(
                self.code
                    .instructions(position.frame.function)
                    .get(position.ip),
                Some(Instruction::MakeCallable { .. })
            )
        {
            return self.prepare_php_method::<GUARDED>(
                position,
                function,
                Some(object.clone()),
                None,
            );
        }
        let object = Rc::clone(object);
        if let Some(step) = self.try_enter_lexical_closure::<GUARDED>(position, base, object) {
            return step;
        }
        self.prepare_closure_window::<GUARDED>(position, slot)
    }

    #[inline(never)]
    fn prepare_closure_window<const GUARDED: bool>(
        &mut self,
        position: Position,
        slot: usize,
    ) -> Step {
        let Some(Some(Value::Object(object))) = self.registers.stored_at(slot) else {
            return Step::Slow;
        };
        let object = Rc::clone(object);
        if !GUARDED {
            return self.fill_closure_window(position, object);
        }
        let parts = (&mut *self.stack, &mut *self.registers);
        if !push_lexical_closure_call(self.code, parts, &object) {
            return Step::Slow;
        }
        self.continue_call::<GUARDED>(position, true)
    }

    /// A closure call of any number of arguments: its window, with the
    /// closure, `$this` and the captured values in place, is filled by the
    /// sends as a function's is (`calls::direct_entry`).
    fn fill_closure_window(&mut self, position: Position, object: Rc<phera_value::Object>) -> Step {
        use crate::calls::prepared_call::{PreparedCall, PreparedCallee};
        let native = object.native.borrow();
        let Some(state) = native
            .as_ref()
            .and_then(|state| state.downcast_ref::<ClosureState>())
            .filter(|state| state.origin == ClosureOrigin::Lexical)
        else {
            return Step::Slow;
        };
        let Some(function) = state.callee.user_function() else {
            return Step::Slow;
        };
        let start = self.registers.len();
        let call = PreparedCall::of_kind(PreparedCallee::Php(function), CallKind::Closure, start);
        let window = crate::calls::pending::php_window(self.code, function);
        self.registers.grow_to(call.base() + window);
        if let Some(this) = state
            .context
            .as_ref()
            .and_then(|context| context.receiver.clone())
        {
            self.registers.put_empty(start + 1, Value::Object(this));
        }
        put_captures(
            self.registers,
            call.base() + usize::from(self.code.facts(function).parameters),
            state,
        );
        drop(native);
        self.registers.put_empty(start, Value::Object(object));
        self.fill_window(position, function, call, false)
    }

    #[inline(never)]
    fn try_enter_lexical_closure<const GUARDED: bool>(
        &mut self,
        position: Position,
        base: usize,
        object: Rc<phera_value::Object>,
    ) -> Option<Step> {
        if self.stack.depth() >= self.frame_limit {
            return None;
        }
        let instructions = self.code.instructions(position.frame.function);
        let next0 = *instructions.get(position.ip)?;
        let (arg_send, destination, after_ip) = match next0 {
            Instruction::Call { dst, .. } => (None, dst, position.ip + 1),
            Instruction::SendLocal { local: src }
            | Instruction::SendValue { src, .. }
            | Instruction::SendTake { src, .. } => {
                let Instruction::Call { dst, .. } = *instructions.get(position.ip + 1)? else {
                    return None;
                };
                let take = matches!(next0, Instruction::SendTake { .. });
                (Some((src, take)), dst, position.ip + 2)
            }
            _ => return None,
        };
        let native = object.native.try_borrow().ok()?;
        let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
        if state.origin != ClosureOrigin::Lexical {
            return None;
        }
        let function = state.callee.user_function()?;
        let facts = self.code.facts(function);
        if facts.shape != FunctionShape::Plain {
            return None;
        }
        let sent = usize::from(arg_send.is_some());
        if sent < facts.required as usize || sent > facts.parameters as usize {
            return None;
        }
        let operand;
        let argument = if let Some((src, take)) = arg_send {
            if !facts.takes_value(0) {
                return None;
            }
            let src_idx = base + src.index();
            operand = self.registers.slot_at(src_idx);
            let Some(Some(val)) = operand.as_deref() else {
                return None;
            };
            if val.is_reference() {
                return None;
            }
            if facts.is_typed(0)
                && !self.code.parameter_masks(function)[0].intersects(crate::types::own_type(val))
            {
                return None;
            }
            Some((src_idx, take, val))
        } else {
            None
        };
        if !GUARDED
            && let Some(leaf) = super::fast_leaf::BinaryLeaf::of(facts)
            && let Some(value) = leaf.evaluate(
                |index| {
                    let (_, _, value) = argument?;
                    (index == 0).then_some(value)
                },
                &state.captures,
            )
        {
            if let Some((src, true, _)) = argument {
                self.registers.take_defined(src);
            }
            drop(native);
            self.registers.put_fast(base + destination.index(), value);
            if self.spend_work() {
                self.publish(after_ip);
                return Some(Step::Yield);
            }
            return Some(Step::Done(after_ip));
        }
        let arg_value = match argument {
            Some((src, true, _)) => self.registers.take_defined(src)?,
            Some((_, false, value)) => crate::fast::duplicate(value),
            None => Value::Null,
        };
        let this = state
            .context
            .as_ref()
            .and_then(|context| context.receiver.clone());
        let start = self.registers.len();
        let first = start + CallKind::Closure.prefix();
        let window = (facts.registers.max(facts.parameters) as usize).max(1);
        self.registers.grow_to(first + window);
        if let Some(this) = this {
            self.registers.put_empty(start + 1, Value::Object(this));
        }
        if arg_send.is_some() {
            self.registers.put_empty(first, arg_value);
        }
        put_captures(self.registers, first + facts.parameters as usize, state);
        drop(native);
        self.registers.put_empty(start, Value::Object(object));
        self.publish(after_ip);
        let mut frame = Frame::of_kind(function, CallKind::Closure, first, Some(destination))
            .with_fast_return(facts.is_fast_return());
        if sent < facts.parameters as usize {
            frame = frame.with_passed(sent);
        }
        self.stack.push(frame);
        if self.spend_work() {
            return Some(Step::Yield);
        }
        Some(Step::Switched(0))
    }

    /// `FetchThis` and `ThisOrNull` in a frame that has `$this`. Without
    /// one, `FetchThis` throws, which the general path does.
    #[inline(never)]
    pub(crate) fn fetch_this(&mut self, position: &Position, destination: Reg) -> Step {
        let position = *position;
        let frame = position.frame;
        if frame.kind() == CallKind::Function {
            return Step::Slow;
        }
        let this = match self.registers.stored_at(frame.base() - 1) {
            Some(Some(Value::Object(object))) => Value::Object(object.clone()),
            _ => return Step::Slow,
        };
        self.registers
            .put_fast(frame.base() + destination.index(), this);
        Step::Done(position.ip)
    }
}
