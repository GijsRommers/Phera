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
//! (`crate::callables`). A closure has its own, shorter way
//! (`calls::closure_calls`).

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{CallbackArguments, ClassKind, Instruction, Reg, Visibility};
use phera_extension_api::{NativeFn, NativeId};
use phera_value::names::NameHash;
use phera_value::{Object, PhpArray, Value};

use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::closure_calls::method_context;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::pending::prepare_general;
use crate::calls::prepared_call::{CallKind, PreparedCall, PreparedCallee};
use crate::classes::class::ClassOrigin;
use crate::classes::method_lookup::instance_method;
use crate::classes::{Class, ClassIndex, ClassTable, Invocation, Method, MethodBody};
use crate::closures::{ClosureEntry, ClosureState};
use crate::code_table::FunctionIndex;
use crate::fast::{duplicate, holds_plain};

/// What a callable value calls.
pub(crate) enum Found {
    Function(FunctionIndex),
    Method {
        function: FunctionIndex,
        this: Option<Shared<Object>>,
        /// The called class of a static method.
        called: Option<ClassIndex>,
    },
    /// A closure whose window keeps the closure object.
    Closure(Shared<Object>),
    Native(NativeId),
    General(Callee),
}

impl Machine<'_> {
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
        self.prepare_found::<GUARDED>((position, callable), found)
    }

    /// Prepares the call of what the value in register `callable` calls.
    #[inline(always)]
    fn prepare_found<const GUARDED: bool>(
        &mut self,
        (position, callable): (Position, Reg),
        found: Found,
    ) -> Step {
        match found {
            Found::Function(function) => {
                self.enter_with_sends::<GUARDED>(position, function, CallKind::Function, None, None)
            }
            Found::Method {
                function,
                this,
                called,
            } => self.prepare_php_method::<GUARDED>(position, function, this, called),
            Found::Closure(object) => self.call_object::<GUARDED>(position, callable, object),
            Found::Native(id) => self.prepare_native::<GUARDED>(position, id),
            Found::General(callee) => {
                prepare_general(self.stack, self.registers, callee);
                self.continue_call::<GUARDED>(position, self.runs_lean())
            }
        }
    }

    /// [`Self::prepare_callable`] of the string in register `callable`,
    /// which most often is the name of a function.
    #[inline(never)]
    pub(super) fn call_named<const GUARDED: bool>(
        &mut self,
        position: Position,
        callable: Reg,
    ) -> Step {
        let slot = position.frame.base() + callable.index();
        let Some(name) = self.registers.value_at(slot).and_then(Value::as_str_bytes) else {
            return Step::Slow;
        };
        let hash = NameHash::of(name);
        if let Some(function) = self.natives.functions.get_hashed(hash, name) {
            return self.enter_with_sends::<GUARDED>(
                position,
                function,
                CallKind::Function,
                None,
                None,
            );
        }
        if let Some(id) = self.registry.function_named(hash, name) {
            return self.prepare_native::<GUARDED>(position, id);
        }
        match self.find_unusual_name(position, name) {
            Some(found) => self.prepare_found::<GUARDED>((position, callable), found),
            None => Step::Slow,
        }
    }

    /// Prepares a call of the built-in function `id` and runs the sends after
    /// it. [`Step::Slow`], with nothing changed, for one that runs PHP code.
    pub(super) fn prepare_native<const GUARDED: bool>(
        &mut self,
        position: Position,
        id: NativeId,
    ) -> Step {
        let Some(entry) = self.registry.function_at(id) else {
            return Step::Slow;
        };
        if !matches!(entry.handler, NativeFn::Sync(_) | NativeFn::Lean(_)) {
            return Step::Slow;
        }
        let slots = entry.params.len().max(1);
        let base = self.registers.len();
        self.registers.grow_to(base + slots);
        let call = PreparedCall::new(PreparedCallee::Native(id), base);
        self.stack.push_call(call, None);
        self.continue_call::<GUARDED>(position, self.runs_lean())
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
                let hash = NameHash::of(name);
                if let Some(function) = self.natives.functions.get_hashed(hash, name) {
                    return Some(Found::Function(function));
                }
                match self.registry.function_named(hash, name) {
                    Some(id) => self.found_native(id),
                    None => self.find_unusual_name(position, name),
                }
            }
            _ => None,
        }
    }

    /// What a string calls that is not the plain name of a function:
    /// `'Class::method'`, `'\\trim'`, or a function that the VM runs itself.
    fn find_unusual_name(&self, position: Position, name: &[u8]) -> Option<Found> {
        if let Some((class, method)) = std::str::from_utf8(name).ok()?.split_once("::") {
            return self.find_static_method(position, class, method);
        }
        self.natives
            .functions
            .with_resolved(name, |callee| self.found_callee(callee))?
    }

    fn found_native(&self, id: NativeId) -> Option<Found> {
        let entry = self.registry.function_at(id)?;
        matches!(entry.handler, NativeFn::Sync(_) | NativeFn::Lean(_)).then_some(Found::Native(id))
    }

    fn find_callable_object(&self, object: &Shared<Object>) -> Option<Found> {
        let class = object.class.as_any().downcast_ref::<Class>()?;
        if class.origin == ClassOrigin::Closure {
            let native = object.native.try_borrow().ok()?;
            let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
            return match state.entry {
                ClosureEntry::Closure(_) => Some(Found::Closure(object.clone())),
                ClosureEntry::Function(function) => Some(Found::Function(function)),
                ClosureEntry::Method(function) => {
                    let (this, called) = method_context(state)?;
                    Some(Found::Method {
                        function,
                        this,
                        called,
                    })
                }
                ClosureEntry::Native(_) | ClosureEntry::Other => {
                    self.found_callee(state.described.as_ref()?)
                }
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
            CallTarget::Native(id) => self.found_native(*id),
            CallTarget::Intrinsic(_) => Some(Found::General(callee.clone())),
            CallTarget::Closure(_) | CallTarget::Magic(_) => None,
        }
    }

    /// `[$object, 'method']` or `['Class', 'method']`.
    fn find_callable_pair(&self, position: Position, array: &PhpArray) -> Option<Found> {
        match array.get_int(0)? {
            Value::Object(_) => {
                let caller = self.caller_scope(position).map(Rc::as_ref);
                find_object_method(self.classes, array, caller)
            }
            other => {
                if array.len() != 2 {
                    return None;
                }
                let name = std::str::from_utf8(array.get_int(1)?.as_str_bytes()?).ok()?;
                let class = std::str::from_utf8(other.as_str_bytes()?).ok()?;
                self.find_static_method(position, class, name)
            }
        }
    }

    /// `call_user_func([$this, 'handle'], $event)` from the `NewArray` before
    /// `position` on: calls the method without the array, which nothing but
    /// the call would read. `None`, with nothing changed, when `pair` is
    /// another array, or its method is for the VM to find.
    #[inline(always)]
    pub(super) fn call_written_pair<const GUARDED: bool>(
        &mut self,
        position: Position,
        (code, pair): (&[Instruction], Reg),
    ) -> Option<Step> {
        // `[$this, 'handle']` is four instructions, and the call is next.
        match code.get(position.ip + 4)? {
            Instruction::InitUserCallback { callback: read, .. }
            | Instruction::InitDynamicCall { callee: read }
                if *read == pair =>
            {
                self.call_pair::<GUARDED>(position, pair)
            }
            _ => None,
        }
    }

    #[inline(never)]
    fn call_pair<const GUARDED: bool>(&mut self, position: Position, pair: Reg) -> Option<Step> {
        use Instruction as I;
        let frame = position.frame;
        let code = self.code.instructions(frame.function);
        let &[
            receiver,
            I::ArrayPush {
                array: first,
                src: sent,
            },
            name,
            I::ArrayPush {
                array: second,
                src: named,
            },
            _,
            I::Clear { reg },
            next,
            ..,
        ] = code.get(position.ip..)?
        else {
            return None;
        };
        let constants = &self.code.cache(frame.function).constants;
        let value_of = |load: Instruction, loaded: Reg| {
            let slot = match load {
                I::LoadConst { dst, constant } if dst == loaded => {
                    return constants.get(constant.index());
                }
                I::Move { dst, src } if dst == loaded && src != pair => frame.base() + src.index(),
                I::FetchThis { dst } if dst == loaded && frame.kind() != CallKind::Function => {
                    frame.base() - 1
                }
                _ => return None,
            };
            self.registers.value_at(slot)
        };
        // The array goes before the arguments are read. What the two registers
        // held has to be no more than a text: its release shows nowhere.
        let releases_nothing = |register: Reg| {
            let slot = self.registers.stored_at(frame.base() + register.index());
            slot.is_some_and(|held| holds_plain(held) || matches!(held, Some(Value::String(_))))
        };
        if (first, second, reg) != (pair, pair, pair)
            || sent != named
            || matches!(next, I::MakeCallable { .. })
            || !releases_nothing(sent)
            || !releases_nothing(pair)
        {
            return None;
        }
        let Value::Object(object) = value_of(receiver, sent)? else {
            return None;
        };
        let name = value_of(name, named)?;
        let method = std::str::from_utf8(name.as_str_bytes()?).ok()?;
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let class = self.classes.borrow_for_object(object)?;
        let Some(Found::Method {
            function,
            this,
            called,
        }) = self.find_public_method(position, class, method, Some(object))
        else {
            return None;
        };
        // What the two registers would hold now.
        let name = duplicate(name);
        self.registers.put(frame.base() + sent.index(), name);
        self.registers.take_defined(frame.base() + pair.index());
        let after = Position {
            ip: position.ip + 6,
            ..position
        };
        Some(self.prepare_php_method::<GUARDED>(after, function, this, called))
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
        object: Option<&Shared<Object>>,
    ) -> Option<Found> {
        let caller = self.caller_scope(position).map(Rc::as_ref);
        find_public_method(class, name, object, caller)
    }
}

/// What `[$object, 'method']` calls in code of the class `caller`.
pub(crate) fn find_object_method(
    classes: &ClassTable,
    pair: &PhpArray,
    caller: Option<&Class>,
) -> Option<Found> {
    let (2, Value::Object(object)) = (pair.len(), pair.get_int(0)?) else {
        return None;
    };
    let name = std::str::from_utf8(pair.get_int(1)?.as_str_bytes()?).ok()?;
    let class = classes.borrow_for_object(object)?;
    if classes.has_lazy_objects && object.lazy().is_some() {
        return None;
    }
    find_public_method(class, name, Some(object), caller)
}

fn find_public_method(
    class: &Class,
    name: &str,
    object: Option<&Shared<Object>>,
    caller: Option<&Class>,
) -> Option<Found> {
    if class.kind == ClassKind::Trait || name.contains(':') {
        return None;
    }
    let mut buffer = [0; 64];
    let lower = crate::class_member_queries::lowercase_method(name, &mut buffer)?;
    public_method(class, instance_method(class, lower, caller)?, object)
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
fn public_method(class: &Class, method: &Method, object: Option<&Shared<Object>>) -> Option<Found> {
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
