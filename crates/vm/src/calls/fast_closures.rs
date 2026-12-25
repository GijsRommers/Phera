//! Closures that are not written as one: `strlen(...)`, `$this->run(...)`,
//! `Closure::fromCallable()` and `Closure::bind()`.
//!
//! ```php
//! $names = array_map($this->nameOf(...), $users);   // InitMethodCall, MakeCallable
//! $macro = Closure::bind($macro, $this, static::class);
//! ```
//!
//! `f(...)` starts as the call `f()` would, so what it names has been found
//! when `MakeCallable` comes: the loop reads it back from the prepared call.
//! Binding a closure copies its state with another `$this` and scope. The
//! VM does what warns or fails, and what `__call` answers.

use std::rc::Rc;

use phera_bytecode::Reg;
use phera_value::{Object, Value};

use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::fast_callables::Found;
use crate::calls::prepared_call::{CallFlags, CallKind, PreparedCall, PreparedCallee};
use crate::classes::class::ClassOrigin;
use crate::classes::{Class, ClassIndex, Invocation, MethodContext};
use crate::closure_methods::{ClosureMethod, callable_state};
use crate::closures::ClosureState;
use crate::code_table::FunctionIndex;

impl Machine<'_> {
    /// `MakeCallable`: the closure of the innermost prepared call.
    #[inline(never)]
    pub(super) fn make_callable(&mut self, position: Position, destination: Reg) -> Step {
        let Some(call) = self.stack.last_call().copied() else {
            return Step::Slow;
        };
        if call.flags != CallFlags::default() {
            return Step::Slow;
        }
        let below = |offset: usize| match self.registers.stored_at(call.base() - offset) {
            Some(Some(Value::Object(object))) => Some(object.clone()),
            _ => None,
        };
        let found = match (call.callee, call.kind) {
            (PreparedCallee::Native(id), _) => Some(Found::Native(id)),
            (PreparedCallee::Php(function), CallKind::Function) => Some(Found::Function(function)),
            (PreparedCallee::Php(function), CallKind::Method) => Some(Found::Method {
                function,
                this: below(1),
                called: call.called,
            }),
            (PreparedCallee::Php(_), CallKind::Closure) => below(2).map(Found::Closure),
            _ => None,
        };
        let Some(closure) = found.and_then(|found| self.closure_of(found)) else {
            return Step::Slow;
        };
        self.finish_closure(position, destination, (call, closure))
    }

    /// The prepared call goes, and `closure` is its result.
    fn finish_closure(
        &mut self,
        position: Position,
        destination: Reg,
        (call, closure): (PreparedCall, Rc<Object>),
    ) -> Step {
        let _ = self.stack.pop_plain();
        self.registers.truncate(call.start());
        self.registers.put(
            position.frame.base() + destination.index(),
            Value::Object(closure),
        );
        Step::Done(position.ip)
    }

    /// The closure PHP makes of a callable, as `Vm::closure_from_callee`
    /// does.
    pub(super) fn closure_of(&mut self, found: Found) -> Option<Rc<Object>> {
        let callee = match found {
            Found::Closure(object) => return Some(object),
            Found::General(_) => return None,
            Found::Native(id) => {
                let entry = *self.registry.function_at(id)?;
                let mut callee = self.code.native_callee(entry);
                callee.argument_binding = ArgumentBinding::Dynamic;
                Rc::new(callee)
            }
            Found::Function(function) => {
                let local = self.code.local(function)?;
                self.code.cache(function).closure_signature(local, || {
                    Rc::new(crate::closures::closure_callee(self.code, function))
                })
            }
            Found::Method {
                function,
                this,
                called,
            } => Rc::new(self.method_callee(function, this, called)?),
        };
        let class = self.classes.closure_class()?;
        let state = Box::new(callable_state(callee));
        Some(crate::closures::allocate(self.classes, class, state))
    }

    fn method_callee(
        &self,
        function: FunctionIndex,
        this: Option<Rc<Object>>,
        called: Option<ClassIndex>,
    ) -> Option<Callee> {
        let scope = self.classes.class(self.code.facts(function).class()?);
        let method = scope.method_running(self.code, function)?;
        let called = match (&this, called) {
            (Some(this), _) => self.classes.for_object(this)?,
            (None, Some(called)) => self.classes.class(called).clone(),
            (None, None) => scope.clone(),
        };
        let signature = method.signature(self.code);
        Some(Callee {
            argument_binding: ArgumentBinding::Dynamic,
            name: signature.name.clone(),
            parameters: signature.parameters.clone(),
            target: CallTarget::Method {
                method: method.clone(),
                context: MethodContext {
                    receiver: this,
                    scope: scope.clone(),
                    called,
                    invocation: Invocation::Method,
                },
            },
        })
    }

    /// `Call` of `Closure::bind()`, `$closure->bindTo()` or
    /// `Closure::fromCallable()`, prepared as `call`. [`Step::Slow`], with
    /// nothing changed, for what the VM has to say something about.
    #[inline(never)]
    pub(super) fn call_closure_method(
        &mut self,
        position: Position,
        destination: Reg,
        call: PreparedCall,
        operation: ClosureMethod,
    ) -> Step {
        if !call.is_plain() || call.flags.contains(CallFlags::NAMED_ENTRY) {
            return Step::Slow;
        }
        let made = match operation {
            ClosureMethod::FromCallable => {
                let found = {
                    let window = self.registers.values(call.base(), call.sent as usize);
                    let [Some(value)] = &window[..] else {
                        return Step::Slow;
                    };
                    self.find_callable(position, value)
                };
                found.and_then(|found| self.closure_of(found))
            }
            ClosureMethod::Bind | ClosureMethod::BindTo => self
                .bound_closure(call, operation)
                .zip(self.classes.closure_class())
                .map(|(state, class)| {
                    crate::closures::allocate(self.classes, class, Box::new(state))
                }),
            ClosureMethod::Construct | ClosureMethod::Call => None,
        };
        match made {
            Some(closure) => self.finish_closure(position, destination, (call, closure)),
            None => Step::Slow,
        }
    }

    fn bound_closure(&self, call: PreparedCall, operation: ClosureMethod) -> Option<ClosureState> {
        let window = self.registers.values(call.base(), call.sent as usize);
        let (closure, arguments) = match (operation, &window[..]) {
            (ClosureMethod::Bind, [Some(Value::Object(closure)), rest @ ..]) => (closure, rest),
            (ClosureMethod::BindTo, arguments) => {
                let CallTarget::Method { context, .. } = &self.stack.top_callee()?.target else {
                    return None;
                };
                (context.receiver.as_ref()?, arguments)
            }
            _ => return None,
        };
        let (this, scope) = match arguments {
            [this] => (this, None),
            [this, Some(scope)] => (this, Some(scope)),
            _ => return None,
        };
        let this = match this.as_ref()? {
            Value::Null => None,
            Value::Object(object) => Some(object),
            _ => return None,
        };
        let class = closure.class.as_any().downcast_ref::<Class>()?;
        if class.origin != ClassOrigin::Closure {
            return None;
        }
        let native = closure.native.try_borrow().ok()?;
        let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
        let own_scope = || state.context.as_ref().map(|context| context.scope.clone());
        let scope = match scope {
            None => own_scope(),
            Some(Value::Null) => None,
            Some(Value::Object(object)) => Some(self.classes.for_object(object)?),
            Some(name @ (Value::InternedStr(_) | Value::String(_))) => match name.as_str_bytes()? {
                b"static" => own_scope(),
                name => Some(self.classes.get(std::str::from_utf8(name).ok()?)?),
            },
            Some(_) => return None,
        };
        crate::closure_binding::bound_state(self.code, self.classes, state, (this.cloned(), scope))
            .ok()
    }
}
