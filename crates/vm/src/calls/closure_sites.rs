//! Calls of a closure's own methods: `$f->__invoke($x)`, `$f->bindTo($user)`
//! and `$f->call($user, $x)`.
//!
//! ```php
//! $name = function (string $end) { return $this->name . $end; };
//! $name->bindTo($user, User::class);   // a copy of the closure
//! $name->call($user, '!');             // one call of such a copy
//! $trim->__invoke($text);              // $trim($text)
//! ```
//!
//! They are built-in methods, and `call` and `__invoke` are in traces as
//! such. PHP code sees nothing else of the built-in's frame, so there is
//! none: the closure's frame keeps in its side table what a trace shows
//! ([`Invoked`]) and is entered from the call site.
//!
//! Whatever PHP converts, warns about or refuses is left to the instructions
//! after the site, which make the call the general way.

use phera_value::Shared;

use phera_bytecode::{MethodSite, Reg, SiteArgument};
use phera_value::{Object, PhpArray, Value};

use crate::calls::closure_calls::{MethodCall, method_context};
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::frame_extras::Invoked;
use crate::calls::native_loop_callbacks::put_captures;
use crate::calls::prepared_call::CallKind;
use crate::classes::method_table::MethodExtra;
use crate::classes::{Class, MethodBody};
use crate::closure_methods::ClosureMethod;
use crate::closures::{ClosureEntry, ClosureState};
use crate::code_table::{FunctionIndex, FunctionShape};
use crate::unit_caches::SiteOutcome;

/// The method of a closure that a site calls.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClosureSite {
    Invoke,
    BindTo,
    Call,
}

impl ClosureSite {
    /// How a site calls `method`, one that `Closure` declares.
    pub(crate) fn outcome(method: Option<&MethodExtra>) -> SiteOutcome {
        match method.map(|extra| &extra.method.body) {
            Some(MethodBody::Closure(ClosureMethod::BindTo)) => SiteOutcome::Closure(Self::BindTo),
            Some(MethodBody::Closure(ClosureMethod::Call)) => SiteOutcome::Closure(Self::Call),
            _ => SiteOutcome::Vm,
        }
    }
}

/// A frame to enter: its function, and what its window holds beside the
/// arguments.
struct Entry<'a> {
    function: FunctionIndex,
    kind: CallKind,
    /// The closure that a closure's window keeps.
    closure: Option<&'a Shared<Object>>,
    this: Option<Shared<Object>>,
    called: Option<crate::classes::ClassIndex>,
    captures: Option<&'a ClosureState>,
    /// Whether this is `$f->call()`, whose first argument is the object.
    bound: bool,
}

impl Machine<'_> {
    /// `CallMethod` on a closure, the value of register slot `receiver`.
    #[inline(never)]
    pub(super) fn call_closure_site(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        (receiver, method): (usize, ClosureSite),
        destination: Reg,
    ) -> Step {
        let Some(Some(Value::Object(closure))) = self.registers.stored_at(receiver) else {
            return Step::Done(position.ip);
        };
        let closure = closure.clone();
        let made = match method {
            ClosureSite::Invoke => {
                self.invoke_closure(position, (site_arguments, site), &closure, destination)
            }
            ClosureSite::BindTo => {
                self.bind_closure(position, (site_arguments, site), &closure, destination)
            }
            ClosureSite::Call => {
                self.call_bound_closure(position, (site_arguments, site), &closure, destination)
            }
        };
        let Some(step) = made else {
            return Step::Done(position.ip);
        };
        if site.receiver_taken {
            drop(self.registers.take_defined(receiver));
        }
        step
    }

    /// `$f->bindTo($user, User::class)`. `None`, with nothing changed, where
    /// PHP warns.
    fn bind_closure(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        closure: &Shared<Object>,
        destination: Reg,
    ) -> Option<Step> {
        let base = position.frame.base();
        let value = |index: usize| {
            let argument = site_arguments.get(site.argument_range())?.get(index)?;
            self.registers.value_at(base + argument.register().index())
        };
        let this = value(0)?.try_deref().ok()?;
        let scope = match site.arguments {
            1 => None,
            2 => Some(value(1)?.try_deref().ok()?),
            _ => return None,
        };
        let state = self.bound_state_of(closure, &this, scope.as_deref())?;
        drop((this, scope));
        let class = self.classes.closure_class()?;
        let bound = crate::closures::allocate(self.classes, class, Box::new(state));
        self.registers
            .put(base + destination.index(), Value::Object(bound));
        Some(Step::Done(site.after.index()))
    }

    /// `$f->__invoke($x)`: enters the function, whose own trace entry comes
    /// before the one of `Closure->__invoke($x)`.
    fn invoke_closure(
        &mut self,
        position: Position,
        site: (&[SiteArgument], &MethodSite),
        closure: &Shared<Object>,
        destination: Reg,
    ) -> Option<Step> {
        let native = closure.native.try_borrow().ok()?;
        let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
        let entry = match state.entry {
            ClosureEntry::Closure(function) => Entry {
                function,
                kind: CallKind::Closure,
                closure: Some(closure),
                this: state
                    .context
                    .as_ref()
                    .and_then(|context| context.receiver.clone()),
                called: None,
                captures: Some(state),
                bound: false,
            },
            ClosureEntry::Function(function) => Entry {
                function,
                kind: CallKind::Function,
                closure: None,
                this: None,
                called: None,
                captures: None,
                bound: false,
            },
            ClosureEntry::Method(function) => {
                let (this, called): MethodCall = method_context(state)?;
                Entry {
                    function,
                    kind: CallKind::Method,
                    closure: None,
                    this,
                    called,
                    captures: None,
                    bound: false,
                }
            }
            ClosureEntry::Native(_) | ClosureEntry::Other => return None,
        };
        self.enter_invoked(position, site, (entry, closure), destination)
    }

    /// `$f->call($user, $x)`: one call of a copy of the closure bound to the
    /// object, with the static variables of the original. Nothing but its
    /// frame ever sees the copy, so it is an object without an id, which PHP
    /// does not make one for either.
    fn call_bound_closure(
        &mut self,
        position: Position,
        site: (&[SiteArgument], &MethodSite),
        closure: &Shared<Object>,
        destination: Reg,
    ) -> Option<Step> {
        let base = position.frame.base();
        let first = site.0.get(site.1.argument_range())?.first()?;
        let object = match &*self
            .registers
            .value_at(base + first.register().index())?
            .try_deref()
            .ok()?
        {
            Value::Object(object) => object.clone(),
            _ => return None,
        };
        let bound = {
            let native = closure.native.try_borrow().ok()?;
            let original = native.as_ref()?.downcast_ref::<ClosureState>()?;
            // A generator keeps its closure, so that is a real one.
            if !matches!(original.entry, ClosureEntry::Closure(function)
                if !self.code.function(function).is_generator)
            {
                return None;
            }
            let scope = self.classes.for_object(&object)?;
            let mut bound = crate::closure_binding::bound_state(
                (self.code, self.classes, self.class_states),
                original,
                (Some(object.clone()), Some(scope)),
            )
            .ok()?;
            bound.statics.clone_from(&original.statics);
            bound
        };
        let function = bound.user_function()?;
        let copy = crate::closures::unnumbered(self.classes, bound)?;
        let native = copy.native.try_borrow().ok()?;
        let entry = Entry {
            function,
            kind: CallKind::Closure,
            closure: Some(&copy),
            this: Some(object),
            called: None,
            captures: native.as_ref()?.downcast_ref::<ClosureState>(),
            bound: true,
        };
        self.enter_invoked(position, site, (entry, closure), destination)
    }

    /// Enters `entry` for a method of `called` with the arguments of the
    /// site, all but the first for `$f->call()`. `None`, with nothing
    /// changed, if one is not what the function takes as it is.
    fn enter_invoked(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        (entry, called): (Entry<'_>, &Shared<Object>),
        destination: Reg,
    ) -> Option<Step> {
        let all = site_arguments.get(site.argument_range())?;
        let arguments = &all[usize::from(entry.bound)..];
        let count = arguments.len();
        let function = entry.function;
        let facts = self.code.facts(function);
        if facts.shape != FunctionShape::Plain
            || !facts.takes_values_only()
            || count < usize::from(facts.required)
            || count > usize::from(facts.parameters)
            || self.stack.depth() >= self.frame_limit
        {
            return None;
        }
        let caller = position.frame.base();
        let start = self.registers.len();
        let base = start + entry.kind.prefix();
        self.registers
            .grow_to(base + super::pending::window_of(facts));
        if !self.copy_checked_arguments(arguments, caller, base, function) {
            self.registers.truncate(start);
            return None;
        }
        // The function can change its parameters, and a trace shows what
        // the built-in method was given.
        let given = PhpArray::from_values(
            all.iter().filter_map(|argument| {
                let value = self
                    .registers
                    .value_at(caller + argument.register().index())?;
                Some(value.deref().clone())
            }),
            all.len(),
        );
        if let Some(closure) = entry.closure {
            self.registers
                .put_empty(start, Value::Object(closure.clone()));
        }
        let has_this = entry.this.is_some();
        if let Some(this) = entry.this {
            self.registers.put_empty(base - 1, Value::Object(this));
        }
        if let Some(state) = entry.captures {
            put_captures(self.registers, base + usize::from(facts.parameters), state);
        }
        self.publish(site.after.index());
        let mut frame = Frame::of_kind(function, entry.kind, base, Some(destination));
        if count < usize::from(facts.parameters) {
            frame = frame.with_passed(count);
        }
        self.stack.push(frame);
        if let Some(called) = entry.called
            && !has_this
            && Some(called) != facts.class()
        {
            self.stack.set_called(called);
        }
        self.stack.current_extras_mut().invoked = Some(Box::new(Invoked {
            arguments: Shared::new(given),
            bound: entry.bound,
            closure: match entry.closure {
                Some(_) if !entry.bound => None,
                _ => Some(called.clone()),
            },
        }));
        Some(match self.spend_work() {
            true => Step::Yield,
            false => Step::Switched(0),
        })
    }

    /// The state of `closure` bound to `this` and, if given, to `scope`.
    /// `None` for what the VM has to look up, warn about or refuse.
    pub(super) fn bound_state_of(
        &self,
        closure: &Object,
        this: &Value,
        scope: Option<&Value>,
    ) -> Option<ClosureState> {
        let this = match this {
            Value::Null => None,
            Value::Object(object) => Some(object),
            _ => return None,
        };
        let native = closure.native.try_borrow().ok()?;
        let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
        let own_scope = || state.context.as_ref().map(|context| context.scope.clone());
        let scope = match scope {
            None => own_scope(),
            Some(Value::Null) => None,
            Some(Value::Object(object)) => Some(self.classes.for_object(object)?),
            Some(name @ (Value::InternedStr(_) | Value::String(_))) => match name.as_str_bytes()? {
                b"static" => own_scope(),
                name => Some(self.classes.named(name)?.clone()),
            },
            Some(_) => return None,
        };
        crate::closure_binding::bound_state(
            (self.code, self.classes, self.class_states),
            state,
            (this.cloned(), scope),
        )
        .ok()
    }

    /// `InitMethodCall` of a method that `Closure` declares, on the closure
    /// `object`: described for its `Call`.
    #[inline(never)]
    pub(super) fn prepare_closure_method(
        &mut self,
        position: Position,
        object: Shared<Object>,
        extra: Option<&MethodExtra>,
    ) -> Step {
        let class = object.class.as_any().downcast_ref::<Class>();
        let parts = extra.and_then(|extra| Some((extra.scope.upgrade()?, extra.method.clone())));
        let (Some((scope, method)), Some(called)) =
            (parts, class.and_then(|class| class.identity.upgrade()))
        else {
            return Step::Slow;
        };
        let context = crate::classes::MethodContext {
            receiver: Some(object),
            scope,
            called,
            invocation: crate::classes::Invocation::Method,
        };
        self.prepare_native_method(position, context, method)
    }
}
