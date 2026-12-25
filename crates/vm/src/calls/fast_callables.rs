//! Calls of a value: `$handler($event)` and `call_user_func($handler, $event)`.
//!
//! ```php
//! $handler = [$this, 'handle'];   // or 'App\Handler::handle', 'trim',
//! $handler($event);               // trim(...), $this->handle(...)
//! call_user_func_array($handler, $arguments);
//! ```
//!
//! What such a value calls is found here from the class table and the names
//! that were resolved before, without building a [`Callee`]. The call is
//! then prepared as the same call written out would be: `$this->handle(...)`
//! as a method call, `trim($event)` as a native one.
//!
//! Only what every caller may call, in the same way, is answered: public
//! methods, no `parent::` names, no abstract, magic or missing ones. The VM
//! resolves the rest, with PHP's errors and its autoloading
//! (`crate::callables`). A closure written in PHP has its own, shorter way
//! ([`Machine::prepare_closure`]).

use std::rc::Rc;

use phera_bytecode::{CallbackArguments, ClassKind, Instruction, Reg, Visibility};
use phera_extension_api::{NativeFn, NativeId};
use phera_value::{Object, PhpArray, Value};

use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::pending::prepare_general;
use crate::calls::php_windows::{push_closure_call, push_php_call};
use crate::calls::prepared_call::{CallKind, PreparedCall, PreparedCallee};
use crate::classes::class::ClassOrigin;
use crate::classes::method_lookup::instance_method;
use crate::classes::{Class, ClassIndex, Invocation, Method, MethodBody};
use crate::closures::{ClosureOrigin, ClosureState};
use crate::code_table::FunctionIndex;

/// What a callable value calls.
pub(super) enum Found {
    Function(FunctionIndex),
    Method {
        function: FunctionIndex,
        this: Option<Rc<Object>>,
        /// The called class of a static method.
        called: Option<ClassIndex>,
    },
    /// A closure whose window keeps the closure object.
    Closure(Rc<Object>),
    Native(NativeId),
    General(Callee),
}

impl Machine<'_> {
    /// `InitDynamicCall`: a closure or an invokable object, most often, else
    /// any other callable value.
    pub(super) fn init_dynamic_call<const GUARDED: bool>(
        &mut self,
        position: Position,
        callee: Reg,
    ) -> Step {
        match self.prepare_closure::<GUARDED>(position, callee) {
            Step::Slow => self.prepare_callable::<GUARDED>(position, callee),
            step => step,
        }
    }

    /// `InitDynamicCall` and `InitUserCallback` of a value that is not a
    /// closure written in PHP: prepares its call and runs the sends after
    /// it. [`Step::Slow`], with nothing changed, for the VM.
    #[inline(never)]
    pub(super) fn prepare_callable<const GUARDED: bool>(
        &mut self,
        position: Position,
        callable: Reg,
    ) -> Step {
        let makes_callable = matches!(
            self.code
                .instructions(position.frame.function)
                .get(position.ip),
            Some(Instruction::MakeCallable { .. })
        );
        let found = {
            let operand = self
                .registers
                .slot_at(position.frame.base() + callable.index());
            let Some(Some(stored)) = operand.as_deref() else {
                return Step::Slow;
            };
            let Ok(value) = stored.try_deref() else {
                return Step::Slow;
            };
            match self.find_callable(position, &value) {
                // `$closure(...)` is `$closure`, also when that was made of
                // a method: `MakeCallable` finds the object in the window.
                Some(found) if makes_callable && !matches!(found, Found::Closure(_)) => {
                    match &*value {
                        Value::Object(object) if is_closure(object) => return Step::Slow,
                        _ => found,
                    }
                }
                Some(found) => found,
                None => return Step::Slow,
            }
        };
        let parts = (&mut *self.stack, &mut *self.registers);
        match found {
            Found::Function(function) => {
                if !GUARDED {
                    return self.enter_with_sends(
                        position,
                        function,
                        CallKind::Function,
                        None,
                        None,
                    );
                }
                push_php_call(self.code, parts, function, CallKind::Function, []);
            }
            Found::Method {
                function,
                this,
                called,
            } => return self.prepare_php_method::<GUARDED>(position, function, this, called),
            Found::Closure(object) => {
                if !push_closure_call(self.code, parts, &object) {
                    return Step::Slow;
                }
            }
            Found::Native(id) => {
                let slots = self
                    .registry
                    .function_at(id)
                    .map_or(1, |entry| entry.params.len().max(1));
                let (stack, registers) = parts;
                let base = registers.len();
                registers.grow_to(base + slots);
                stack.push_call(PreparedCall::new(PreparedCallee::Native(id), base), None);
                return self.continue_call::<GUARDED>(position, self.runs_lean());
            }
            Found::General(callee) => {
                let (stack, registers) = parts;
                prepare_general(stack, registers, callee);
                return self.continue_call::<GUARDED>(position, self.runs_lean());
            }
        }
        self.continue_call::<GUARDED>(position, true)
    }

    /// `SendUserCallback`: the arguments of `call_user_func`, one by one, or
    /// the array of `call_user_func_array`. `position` is after it.
    #[inline(never)]
    pub(super) fn send_user_callback<const GUARDED: bool>(
        &mut self,
        position: Position,
        (source, arguments): (Reg, CallbackArguments),
    ) -> Step {
        if let Some(call) = self.stack.last_call()
            && matches!(call.callee, PreparedCallee::Php(_))
        {
            let first = Position {
                ip: position.ip - 1,
                ..position
            };
            return self.continue_wide::<GUARDED>(first, self.runs_lean());
        }
        match arguments {
            CallbackArguments::Positional => self.send(position, source),
            CallbackArguments::Array => self.send_array_spread(position, source),
        }
    }

    pub(super) fn find_callable(&self, position: Position, value: &Value) -> Option<Found> {
        match value {
            Value::Object(object) => self.find_callable_object(object),
            Value::Array(array) => self.find_callable_pair(position, array),
            Value::String(_) | Value::InternedStr(_) => {
                let name = value.as_str_bytes()?;
                if let Some(found) = self
                    .functions
                    .with_resolved(name, |callee| self.found_callee(callee))
                {
                    return found;
                }
                let (class, method) = std::str::from_utf8(name).ok()?.split_once("::")?;
                self.find_static_method(position, class, method)
            }
            _ => None,
        }
    }

    fn find_callable_object(&self, object: &Rc<Object>) -> Option<Found> {
        let class = object.class.as_any().downcast_ref::<Class>()?;
        if class.origin == ClassOrigin::Closure {
            let native = object.native.try_borrow().ok()?;
            let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
            // A function's closure runs as that function unless it was bound.
            return match (&state.callee.target, &state.context) {
                (CallTarget::User(_), Some(_)) => Some(Found::Closure(object.clone())),
                _ if state.origin == ClosureOrigin::Lexical => Some(Found::Closure(object.clone())),
                _ => self.found_callee(&state.callee),
            };
        }
        if class.origin != ClassOrigin::User
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return None;
        }
        let invoke = class.magic.as_ref()?.invoke.as_ref()?;
        public_method(class, invoke, Some(object))
    }

    /// What a resolved callable runs: its record alone, for PHP code.
    fn found_callee(&self, callee: &Callee) -> Option<Found> {
        if matches!(callee.argument_binding, ArgumentBinding::Internal) {
            return None;
        }
        match &callee.target {
            CallTarget::User(function) => Some(Found::Function(*function)),
            CallTarget::Method { method, context } => match method.body {
                MethodBody::User(function) if context.invocation == Invocation::Method => {
                    let this = context.receiver.clone();
                    let called = this.is_none().then_some(context.called.index);
                    Some(Found::Method {
                        function,
                        this,
                        called,
                    })
                }
                _ => None,
            },
            CallTarget::Native(id) => {
                let entry = self.registry.function_at(*id)?;
                matches!(entry.handler, NativeFn::Sync(_) | NativeFn::Lean(_))
                    .then_some(Found::Native(*id))
            }
            CallTarget::Intrinsic(_) => Some(Found::General(callee.clone())),
            CallTarget::Closure(_) | CallTarget::Magic(_) => None,
        }
    }

    /// `[$object, 'method']` or `['Class', 'method']`.
    fn find_callable_pair(&self, position: Position, array: &PhpArray) -> Option<Found> {
        if array.len() != 2 {
            return None;
        }
        let name = std::str::from_utf8(array.get_int(1)?.as_str_bytes()?).ok()?;
        match array.get_int(0)? {
            Value::Object(object) => {
                let class = self.classes.borrow_for_object(object)?;
                if self.classes.has_lazy_objects && object.lazy().is_some() {
                    return None;
                }
                self.find_public_method(position, class, name, Some(object))
            }
            other => {
                let class = std::str::from_utf8(other.as_str_bytes()?).ok()?;
                self.find_static_method(position, class, name)
            }
        }
    }

    fn find_static_method(&self, position: Position, class: &str, name: &str) -> Option<Found> {
        if crate::callable_classes::relative_scope(class).is_some() {
            return None;
        }
        let class = self.classes.get_ref(class)?;
        if self.has_other_receiver(position, class) {
            return None;
        }
        self.find_public_method(position, class, name, None)
    }

    /// Whether `$this` is of another class than `class`, which a callback
    /// from here that names `class` may be called on
    /// (`Vm::prepare_callable_class`).
    fn has_other_receiver(&self, position: Position, class: &Class) -> bool {
        let frame = position.frame;
        frame.kind() != CallKind::Function
            && matches!(
                self.registers.value_at(frame.base() - 1),
                Some(Value::Object(object)) if self
                    .classes
                    .borrow_for_object(object)
                    .is_none_or(|own| own.index != class.index)
            )
            && self
                .caller_scope(position)
                .is_some_and(|scope| scope.derives_from_index(class.index))
    }

    fn find_public_method(
        &self,
        position: Position,
        class: &Class,
        name: &str,
        object: Option<&Rc<Object>>,
    ) -> Option<Found> {
        if class.kind == ClassKind::Trait || name.contains(':') {
            return None;
        }
        let mut buffer = [0; 64];
        let lower = crate::class_member_queries::lowercase_method(name, &mut buffer)?;
        let caller = self.caller_scope(position).map(Rc::as_ref);
        public_method(class, instance_method(class, lower, caller)?, object)
    }
}

fn is_closure(object: &Object) -> bool {
    object
        .class
        .as_any()
        .downcast_ref::<Class>()
        .is_some_and(|class| class.origin == ClassOrigin::Closure)
}

/// `method` of `class`, called on `object` or without one, when any caller
/// may call it so and it is written in PHP.
fn public_method(class: &Class, method: &Method, object: Option<&Rc<Object>>) -> Option<Found> {
    let MethodBody::User(function) = method.body else {
        return None;
    };
    if method.visibility != Visibility::Public
        || method.is_abstract
        || (!method.is_static && object.is_none())
    {
        return None;
    }
    Some(Found::Method {
        function,
        this: object.filter(|_| !method.is_static).cloned(),
        called: method.is_static.then_some(class.index),
    })
}
