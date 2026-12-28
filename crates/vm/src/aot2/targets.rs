//! What the calls of compiled code reach, remembered.
//!
//! ```php
//! $this->format('Y');            // by class, name and scope
//! parent::setTimezone($zone);    // by class, caller and instruction
//! class_uses($model);            // no call at all
//! ```
//!
//! A lookup is made once per request and place in a small table, for methods
//! written in PHP and built-in ones alike. A built-in method then runs on
//! its arguments from here, without the record of a prepared call. Only one
//! that can look at its callers makes frames of them.

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{ClassBinding, NameKey, SymbolId, Visibility};
use phera_extension_api::{NativeError, NativeMethod};
use phera_value::{InternedStr, Object, PhpArray, Value};

use super::abi::{Aot2Exit, Aot2Val, ShadowFrame};
use super::calls::{PhpCall, This};
use super::frames::{begun_at, call_at};
use super::program::Kind;
use crate::Vm;
use crate::calls::execution_loop::BatchExit;
use crate::calls::native_frames::NativeFrame;
use crate::calls::native_signature::{accepts, accepts_direct, accepts_ready};
use crate::calls::prepared_call::CallKind;
use crate::classes::method_table::MethodKind;
use crate::classes::{Class, ClassIndex, Method, MethodBody};
use crate::code_table::FunctionIndex;

/// The arguments a built-in method is called with from here.
const ARGUMENTS: usize = 4;

/// What a lookup found: a function plus one or the place of a built-in
/// method plus one, and how it is called. Zero: nothing.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct Found(u32);

impl Found {
    /// The number is a place in [`Targets::natives`].
    const NATIVE: u32 = 1 << 31;
    /// `parent::boot()`: an instance method, called on `$this`.
    const ON_THIS: u32 = 1 << 30;
    /// `self::` and `parent::` keep the class the caller was called with.
    const FORWARDS: u32 = 1 << 29;
    /// The function is a `__call()` or `__callStatic()`.
    const MAGIC: u32 = 1 << 28;
    const FLAGS: u32 = Self::NATIVE | Self::ON_THIS | Self::FORWARDS | Self::MAGIC;

    /// `None` for a number the flags leave no room for.
    fn new(number: u32, flags: u32) -> Option<Self> {
        let number = number.checked_add(1)?;
        (number & Self::FLAGS == 0).then_some(Self(number | flags))
    }

    fn php(function: FunctionIndex) -> Option<Self> {
        Self::new(function.0, 0)
    }

    #[inline(always)]
    fn has(self, flag: u32) -> bool {
        self.0 & flag != 0
    }

    #[inline(always)]
    fn number(self) -> u32 {
        (self.0 & !Self::FLAGS).wrapping_sub(1)
    }

    #[inline(always)]
    pub(super) fn function(self) -> Option<FunctionIndex> {
        (!self.has(Self::NATIVE | Self::MAGIC)).then(|| FunctionIndex(self.number()))
    }

    /// The method that answers for one the class does not have.
    #[inline(always)]
    pub(super) fn magic(self) -> Option<FunctionIndex> {
        self.has(Self::MAGIC).then(|| FunctionIndex(self.number()))
    }

    #[inline(always)]
    pub(super) fn native(self) -> Option<u32> {
        self.has(Self::NATIVE).then(|| self.number())
    }
}

#[derive(Clone, Copy, Default)]
struct Place {
    class: u32,
    name: u32,
    scope: u32,
    found: Found,
}

/// Places in each table. A power of two. A lookup has two, the newer one
/// first, so that two calls of one loop do not push each other out.
const PLACES: usize = 1024;

/// The lookups of one request. A table has no places until something is put
/// into it: a request declares many classes, each of which clears them all.
#[derive(Clone, Default)]
pub(super) struct Targets {
    /// `$object->name()`, by class, name and scope.
    methods: Vec<Place>,
    /// `Name::method()`, by class operand, caller, and instruction or
    /// [`ASKED`] name.
    statics: Vec<Place>,
    /// `Name::$property` read, by class operand, name and reading function:
    /// the slot of its value plus one.
    props: Vec<Place>,
    natives: Vec<Rc<Method>>,
}

/// Marks a name among instructions.
const ASKED: u32 = 1 << 31;

/// Marks the class of a `__get()` answer, apart from the methods.
const GETTER: u32 = 1 << 31;

impl Targets {
    /// Forgets everything: a class with a known number may be another one.
    pub(super) fn clear(&mut self) {
        self.methods.clear();
        self.statics.clear();
        self.props.clear();
        self.natives.clear();
    }

    #[inline(always)]
    fn at(class: u32, name: u32, scope: u32) -> usize {
        let mixed =
            class ^ name.wrapping_mul(0x9E37_79B1) >> 7 ^ scope.wrapping_mul(0x85EB_CA6B) >> 9;
        (mixed as usize % PLACES) & !1
    }

    #[inline(always)]
    fn get(table: &[Place], (class, name, scope): (u32, u32, u32)) -> Option<Found> {
        let at = Self::at(class, name, scope);
        let [first, second] = table.get(at..at + 2)? else {
            return None;
        };
        let is = |place: &Place| {
            (place.class, place.name, place.scope) == (class, name, scope)
                && place.found != Found::default()
        };
        if is(first) {
            return Some(first.found);
        }
        is(second).then_some(second.found)
    }

    fn put(table: &mut Vec<Place>, (class, name, scope): (u32, u32, u32), found: Found) {
        if table.is_empty() {
            table.resize(PLACES, Place::default());
        }
        let at = Self::at(class, name, scope);
        if let Some([first, second]) = table.get_mut(at..at + 2) {
            *second = std::mem::replace(
                first,
                Place {
                    class,
                    name,
                    scope,
                    found,
                },
            );
        }
    }

    fn add_native(&mut self, method: &Rc<Method>, flags: u32) -> Option<Found> {
        let known = self
            .natives
            .iter()
            .position(|known| Rc::ptr_eq(known, method));
        let place = known.unwrap_or_else(|| {
            self.natives.push(method.clone());
            self.natives.len() - 1
        });
        Found::new(place as u32, flags | Found::NATIVE)
    }
}

impl Vm {
    // Static properties.

    /// The value slot of static property `name` of a class operand, as
    /// function `func` sees it, once per request and place. The answer only
    /// changes with the classes declared, which clears the table.
    #[inline]
    pub(super) fn static_value_slot(
        &mut self,
        (class, name, func): (u32, u32, u32),
        find: impl FnOnce(&Self) -> Option<u32>,
    ) -> Option<crate::classes::class_state::StaticSlot> {
        let key = (class, name, func);
        if let Some(found) = Targets::get(&self.aot2.targets.props, key) {
            return Some(crate::classes::class_state::StaticSlot(found.number()));
        }
        let slot = find(self)?;
        if let Some(found) = Found::new(slot, 0) {
            Targets::put(&mut self.aot2.targets.props, key, found);
        }
        Some(crate::classes::class_state::StaticSlot(slot))
    }

    // Instance methods.

    /// What a call of `name` on an object reaches from inside function
    /// `func`, when a plain call is all it takes.
    #[inline]
    pub(super) fn found_method(
        &mut self,
        receiver: Aot2Val,
        name: u32,
        func: u32,
    ) -> Option<Found> {
        self.remembered_method(receiver, (name, func), |vm| {
            vm.find_aot2_method(receiver, name, func)
        })
    }

    /// `find`'s answer for this class, `name` (any number that stands for
    /// it) and the class of function `func`.
    #[inline(always)]
    pub(super) fn remembered_method(
        &mut self,
        receiver: Aot2Val,
        (name, func): (u32, u32),
        find: impl FnOnce(&mut Self) -> Option<Found>,
    ) -> Option<Found> {
        let object = self.request_heap().object(receiver.handle())?;
        let class = object.class.class_index();
        let scope = self.aot2_scope(func).map_or(0, |scope| scope.number() + 1);
        let key = (class, name, scope);
        if let Some(found) = Targets::get(&self.aot2.targets.methods, key) {
            return Some(found);
        }
        let found = find(self)?;
        Targets::put(&mut self.aot2.targets.methods, key, found);
        Some(found)
    }

    /// The `__get()` that `find` says answers for a property of a class,
    /// by the interned name and the reading function.
    #[inline(always)]
    pub(super) fn remembered_getter(
        &mut self,
        (class, name, func): (u32, u32, u32),
        find: impl FnOnce(&Self) -> Option<FunctionIndex>,
    ) -> Option<FunctionIndex> {
        let key = (class | GETTER, name, func);
        if let Some(found) = Targets::get(&self.aot2.targets.methods, key) {
            return found.function();
        }
        let function = find(self)?;
        Targets::put(&mut self.aot2.targets.methods, key, Found::php(function)?);
        Some(function)
    }

    #[inline(never)]
    fn find_aot2_method(&mut self, receiver: Aot2Val, name: u32, func: u32) -> Option<Found> {
        let (first, name) = self.aot2_name(name)?;
        self.method_with_key(receiver, self.code.unit_name_key(first, name), func)
    }

    pub(super) fn method_with_key(
        &mut self,
        receiver: Aot2Val,
        key: NameKey,
        func: u32,
    ) -> Option<Found> {
        let object = self.request_heap().object(receiver.handle())?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        if let Some(function) = self.visible_method(class, key, func, false) {
            return Found::php(function);
        }
        if self.classes.method_table(class).get(key).is_none() {
            let shadowed = self.aot2_scope(func).is_some_and(|scope| {
                let table = self.classes.method_table(self.classes.class(scope));
                table.private(key).is_some()
            });
            return (!shadowed).then(|| self.magic_method(class)).flatten();
        }
        let method = self.plain_native(class, key, func)?;
        if method.is_static {
            return None;
        }
        self.aot2.targets.add_native(&method, 0)
    }

    /// `__call()` of a class, for a method it does not have.
    pub(super) fn magic_method(&self, class: &Class) -> Option<Found> {
        let forwards = class.hooks.as_ref().and_then(|it| it.forward_method);
        if class.name == phera_extension_api::serialization::INCOMPLETE_CLASS || forwards.is_some()
        {
            return None;
        }
        let handler = class.magic.as_deref()?.call.as_ref()?;
        let function = crate::classes::magic::plain_handler(&self.code, handler)?;
        Found::new(function.0, Found::MAGIC)
    }

    /// `__callStatic()` of a class, for a method it does not have. Inside
    /// the class `__call()` can come first.
    fn magic_static(&self, class: &Class, func: u32) -> Option<Found> {
        let related = self
            .aot2_scope(func)
            .is_some_and(|scope| self.classes.class(scope).is_related_to(class));
        if related || class.kind != phera_bytecode::ClassKind::Class {
            return None;
        }
        let handler = class.magic.as_deref()?.call_static.as_ref()?;
        let function = crate::classes::magic::plain_handler(&self.code, handler)?;
        Found::new(function.0, Found::MAGIC)
    }

    /// Calls a magic method with the name that was asked for and a list of
    /// the arguments. `None` leaves everything as it was.
    pub(super) fn call_magic(
        &mut self,
        (function, this): (FunctionIndex, This),
        name: Aot2Val,
        args: &[Aot2Val],
        take: u32,
    ) -> Option<Aot2Exit> {
        let depth = self
            .call_stack
            .depth()
            .saturating_add(self.aot2.shadows.len());
        let lazy = match this {
            This::Object(handle) if self.classes.has_lazy_objects => {
                self.request_heap().object(handle)?.lazy().is_some()
            }
            _ => false,
        };
        if lazy
            || depth >= self.frame_limit
            || args
                .iter()
                .any(|arg| arg.is_undef() || arg.is_ref() || arg.is_iterator())
        {
            return None;
        }
        // The argument list of a magic method is a PHP array. Build it from a
        // stack array for the handful of arguments a magic call takes, so the
        // common case needs no Vec allocation; more arguments use a Vec.
        let count = args.len();
        let list = if count <= ARGUMENTS {
            let mut small = [const { Value::Null }; ARGUMENTS];
            for (index, (slot, &arg)) in small.iter_mut().zip(args.iter()).enumerate() {
                *slot = self.take_argument(arg, take >> index & 1 != 0);
            }
            match count {
                0 => PhpArray::new(),
                _ => PhpArray::from_values(small[..count].iter().cloned(), count),
            }
        } else {
            let list: Vec<Value> = args
                .iter()
                .enumerate()
                .map(|(index, &arg)| self.take_argument(arg, take >> index & 1 != 0))
                .collect();
            PhpArray::from_values(list, count)
        };
        let list = self.request_heap_mut().import(Value::from(list));
        // A trace shows the two arguments of the magic method.
        self.aot2.spread = true;
        let call = PhpCall {
            function,
            this,
            kind: CallKind::Method,
        };
        Some(self.call_php(call, &[name, list], 0b10))
    }

    /// A public built-in method that takes its arguments by value.
    fn plain_native(&self, class: &Class, key: NameKey, func: u32) -> Option<Rc<Method>> {
        let table = self.classes.method_table(class);
        let packed = table.get(key)?;
        let shadowed = self.aot2_scope(func).is_some_and(|scope| {
            let table = self.classes.method_table(self.classes.class(scope));
            table.private(key).is_some()
        });
        if !matches!(packed.kind(), MethodKind::Native)
            || packed.is_abstract()
            || packed.visibility() != Visibility::Public
            || shadowed
            || class.name == "Generator"
        {
            return None;
        }
        let method = &table.extra(packed)?.method;
        let MethodBody::Native(entry) = &method.body else {
            return None;
        };
        (!entry.params.iter().any(|it| it.by_ref)).then(|| method.clone())
    }

    // Static syntax.

    /// Whether `class::method()` in function `func` reaches a method that
    /// takes its arguments by value.
    #[inline]
    pub(super) fn finds_static(&mut self, class: u32, method: u32, func: u32) -> bool {
        let key = (class, method | ASKED, func);
        if Targets::get(&self.aot2.targets.statics, key).is_some() {
            return true;
        }
        let Some(found) = self.find_static(class, method, func, 0) else {
            return false;
        };
        if let Some(function) = found.function()
            && !self.takes_values(function)
        {
            return false;
        }
        Targets::put(&mut self.aot2.targets.statics, key, found);
        true
    }

    #[inline(never)]
    fn find_static(
        &mut self,
        operand: u32,
        method: u32,
        func: u32,
        forwards: u32,
    ) -> Option<Found> {
        let index = self.aot2_class(operand)?;
        let class = self.classes.class(index).clone();
        let (first, method) = self.aot2_place(Kind::Symbol, method)?;
        let key = self.code.unit_symbol_key(first, SymbolId(method));
        if let Some(function) = self.visible_method(&class, key, func, true) {
            return Found::new(function.0, forwards);
        }
        if let Some(function) = self.visible_method(&class, key, func, false) {
            return Found::new(function.0, Found::ON_THIS);
        }
        if self.classes.method_table(&class).get(key).is_none() {
            return self.magic_static(&class, func);
        }
        let method = self.plain_native(&class, key, func)?;
        if method.is_static {
            return self.aot2.targets.add_native(&method, forwards);
        }
        // `parent::setTimezone($zone)` in an instance method below the class.
        let caller = self.aot2_function(func)?;
        let scope = self.classes.class(self.code.facts(caller).class()?);
        (!self.is_static_method(caller) && scope.derives_from_index(index))
            .then(|| {
                self.aot2
                    .targets
                    .add_native(&method, forwards | Found::ON_THIS)
            })
            .flatten()
    }

    /// `class::method()` from the waiting frame.
    pub(super) fn slow_static(
        &mut self,
        class: u32,
        method: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let Some((caller, frame)) = self.calling() else {
            return Aot2Exit::DECLINED;
        };
        let key = (class, frame.resume_pc, frame.func_id);
        let found = match Targets::get(&self.aot2.targets.statics, key) {
            Some(found) => Some(found),
            None => {
                let found = self.find_static_at(class, method, caller, frame);
                if let Some(found) = found {
                    Targets::put(&mut self.aot2.targets.statics, key, found);
                }
                found
            }
        };
        if let Some(found) = found
            && let Some((this, called)) = self.static_receiver(class, found, frame)
        {
            if let Some(function) = found.function() {
                let this = this.map_or(This::Class(called), This::Object);
                let call = PhpCall {
                    function,
                    this,
                    kind: CallKind::Method,
                };
                return self.call_php(call, args, take);
            }
            if let Some(function) = found.magic()
                && let Some((_, member, _)) = self.static_call_at(caller, frame)
            {
                let written = &self.code.unit(caller).symbols[member.index()].name;
                let name = InternedStr::try_intern(written.as_bytes()).map(Value::InternedStr);
                if let Some(name) = name
                    && let name = self.request_heap_mut().import(name)
                    && let Some(exit) =
                        self.call_magic((function, This::Class(called)), name, args, take)
                {
                    return exit;
                }
            }
            if let Some(native) = found.native()
                && let Some(exit) = self.call_native_method(native, this, called, args, take)
            {
                return exit;
            }
        }
        let Some((named, member, binding)) = self.static_call_at(caller, frame) else {
            return Aot2Exit::DECLINED;
        };
        self.call_prepared(args, take, |vm| {
            vm.prepare_known_static_call(named, member, binding)
        })
    }

    fn static_call_at(
        &self,
        caller: FunctionIndex,
        frame: ShadowFrame,
    ) -> Option<(SymbolId, SymbolId, ClassBinding)> {
        let (begun, _) = begun_at(&self.code, caller, frame.resume_pc as usize)?;
        match *self.code.instructions(caller).get(begun)? {
            phera_bytecode::Instruction::InitStaticCall {
                class,
                method,
                binding,
            } => Some((class, method, binding)),
            _ => None,
        }
    }

    #[inline(never)]
    fn find_static_at(
        &mut self,
        class: u32,
        method: u32,
        caller: FunctionIndex,
        frame: ShadowFrame,
    ) -> Option<Found> {
        use phera_bytecode::name_keys::{key_parent, key_self};
        let (named, _, _) = self.static_call_at(caller, frame)?;
        let word = self.code.unit_symbol_key(caller, named);
        let forwards = match word == key_self() || word == key_parent() {
            true => Found::FORWARDS,
            false => 0,
        };
        self.find_static(class, method, frame.func_id, forwards)
    }

    /// The object of a call that reaches an instance method, and the called
    /// class; `None` when `$this` is not of the class.
    #[inline(always)]
    fn static_receiver(
        &self,
        class: u32,
        found: Found,
        frame: ShadowFrame,
    ) -> Option<(Option<u32>, ClassIndex)> {
        let target = self.aot2_class(class)?;
        if !found.has(Found::ON_THIS) {
            let called = match found.has(Found::FORWARDS) {
                true => self.called_by(frame).unwrap_or(target),
                false => target,
            };
            return Some((None, called));
        }
        if frame.flags & ShadowFrame::STATIC_CLASS != 0 {
            return None;
        }
        let object = self.request_heap().object(frame.this_handle)?;
        let own = object.class.as_any().downcast_ref::<Class>()?;
        let called = match found.native().is_none() || found.has(Found::FORWARDS) {
            true => own.index,
            false => target,
        };
        own.derives_from_index(target)
            .then_some((Some(frame.this_handle), called))
    }

    // Built-in methods.

    /// A built-in method of the receiver's own class.
    pub(super) fn call_native_on(
        &mut self,
        native: u32,
        receiver: Aot2Val,
        args: &[Aot2Val],
        take: u32,
    ) -> Option<Aot2Exit> {
        let object = self.request_heap().object(receiver.handle())?;
        let called = object.class.as_any().downcast_ref::<Class>()?.index;
        self.call_native_method(native, Some(receiver.handle()), called, args, take)
    }

    /// Runs a built-in method on arguments its parameters take as they are.
    /// `None` leaves everything as it was, for a prepared call.
    pub(super) fn call_native_method(
        &mut self,
        native: u32,
        receiver: Option<u32>,
        called: ClassIndex,
        args: &[Aot2Val],
        take: u32,
    ) -> Option<Aot2Exit> {
        let depth = self
            .call_stack
            .depth()
            .saturating_add(self.aot2.shadows.len());
        if self.aot2.spread || depth >= self.frame_limit || args.len() > ARGUMENTS {
            return None;
        }
        let method = self.aot2.targets.natives.get(native as usize)?;
        let MethodBody::Native(entry) = &method.body else {
            return None;
        };
        let params = entry.params;
        if entry.preparation.is_some()
            || args.len() > params.len()
            || params.iter().any(|param| param.variadic)
            || params[args.len()..].iter().any(|param| !param.optional)
        {
            return None;
        }
        let heap = self.request_heap();
        let object = receiver.and_then(|receiver| heap.object(receiver));
        if self.classes.has_lazy_objects && object.is_some_and(|object| object.lazy().is_some()) {
            return None;
        }
        if args
            .iter()
            .any(|arg| arg.is_undef() || arg.is_ref() || arg.is_iterator())
        {
            return None;
        }
        if entry.quiet.is_none()
            && let (Some(direct), Some(object)) = (entry.direct, object)
        {
            // One argument is lent from its cell.
            let (mut scalar, mut window);
            let values = match args {
                &[word] => {
                    scalar = None;
                    std::slice::from_ref(heap.view_slot(word, &mut scalar))
                }
                _ => {
                    window = [const { None }; ARGUMENTS];
                    for (slot, &word) in window.iter_mut().zip(args) {
                        *slot = Some(heap.export(word));
                    }
                    &window[..args.len()]
                }
            };
            if accepts_direct(params, values)
                && let Some(answer) = direct(object, values)
            {
                return Some(self.answered(answer, args, take));
            }
        }
        let mut window = [const { None }; ARGUMENTS];
        for (slot, &word) in window.iter_mut().zip(args) {
            *slot = Some(heap.export(word));
        }
        let values = &window[..args.len()];
        if let Some(quiet) = entry.quiet {
            let object = object.cloned();
            let called = self.classes.class(called).clone();
            let caller = self.calling()?.0;
            let answer = self
                .quiet_env_in(caller)
                .and_then(|mut env| quiet(&mut env, object.as_ref(), &called.name, values));
            if let Some(answer) = answer {
                drop(window);
                return Some(self.answered(answer, args, take));
            }
        }
        let method = self.aot2.targets.natives.get(native as usize)?.clone();
        self.call_sync_method(&method, receiver, called, window, args, take)
    }

    fn answered(&mut self, answer: Value, args: &[Aot2Val], take: u32) -> Aot2Exit {
        self.release_taken(args, take);
        self.finish_callee(answer)
    }

    /// A synchronous method can look at its callers and raise errors, so
    /// the waiting bodies get frames.
    fn call_sync_method(
        &mut self,
        method: &Rc<Method>,
        receiver: Option<u32>,
        called: ClassIndex,
        window: [Option<Value>; ARGUMENTS],
        args: &[Aot2Val],
        take: u32,
    ) -> Option<Aot2Exit> {
        let MethodBody::Native(entry) = &method.body else {
            return None;
        };
        let count = args.len();
        let sync = match entry.handler {
            NativeMethod::Sync(handler) if entry.ready.is_none() => Some(handler),
            _ => None,
        };
        let fits = match (entry.ready, sync) {
            (Some(_), _) => receiver.is_some() && accepts_ready(entry.params, &window[..count]),
            (None, Some(_)) => {
                !matches!(method.declaring.as_str(), "Exception" | "Error")
                    && accepts(entry.params, &window[..count])
            }
            (None, None) => false,
        };
        if !fits {
            return None;
        }
        let object: Option<Shared<Object>> =
            receiver.and_then(|receiver| self.request_heap().object(receiver).cloned());
        let (caller, frame) = self.calling()?;
        let destination = call_at(&self.code, caller, frame.resume_pc as usize)?.dst;
        self.flush_shadows();
        let place = (self.call_stack.depth(), self.registers.len());
        let arguments = window.map(Option::unwrap_or_default);
        let arguments = &arguments[..count];
        let previous = self.native_called_class.take();
        if method.is_static {
            self.native_called_class = Some(self.classes.class(called).clone());
        }
        let pending = self.error_handlers.pending.len();
        let result = match (entry.ready, sync) {
            (Some(ready), _) => object
                .as_ref()
                .and_then(|object| ready(self, object, arguments)),
            (None, Some(handler)) => Some(handler(self, object.as_ref(), arguments)),
            _ => None,
        };
        self.native_called_class = previous;
        let result = result?;
        if pending != self.error_handlers.pending.len() {
            let operator = if method.is_static { "::" } else { "->" };
            let name = format!("{}{operator}{}", method.declaring, method.name);
            self.attach_native_diagnostics(pending, &name, arguments);
        }
        let result = match result {
            Ok(value) if self.error_handlers.pending.is_empty() => {
                return Some(self.answered(value, args, take));
            }
            Ok(value) => {
                self.store_result(destination, value);
                Ok(None)
            }
            // Nothing happened yet: the prepared call misses it again, and
            // can be repeated by the interpreter.
            Err(error) if crate::autoload::ClassMiss::is(&error) => return None,
            Err(error) if is_hook(&error) => Ok(Some(BatchExit::NativeMethodHook(
                destination,
                Box::new((error, method.clone())),
            ))),
            Err(error) => {
                self.record_native_failure(&error, NativeFrame::Method(method), arguments);
                Err(error)
            }
        };
        self.release_taken(args, take);
        Some(self.after_native(place, result, destination))
    }
}

/// A reflected property hook or initializer has to run first.
fn is_hook(error: &NativeError) -> bool {
    Vm::is_reflected_hook(error) || crate::lazy_continuation::ReflectInitialize::is_pending(error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_found_target_keeps_its_number_beside_the_flags() {
        let php = Found::php(FunctionIndex(7)).unwrap();
        assert_eq!(php.function(), Some(FunctionIndex(7)));
        assert_eq!(php.native(), None);
        let native = Found::new(3, Found::NATIVE | Found::ON_THIS).unwrap();
        assert_eq!((native.native(), native.function()), (Some(3), None));
        assert!(native.has(Found::ON_THIS) && !native.has(Found::FORWARDS));
        assert!(Found::new(Found::FORWARDS, 0).is_none());
        assert!(Found::new(u32::MAX, 0).is_none());
    }

    #[test]
    fn places_answer_only_for_their_whole_key() {
        let mut table = vec![Place::default(); PLACES];
        let found = Found::php(FunctionIndex(1)).unwrap();
        Targets::put(&mut table, (1, 2, 3), found);
        assert_eq!(Targets::get(&table, (1, 2, 3)), Some(found));
        // Another key of the same place moves it aside, a third one out.
        let rest = (0u32..)
            .map(|class| (class, 2, 3))
            .filter(|&(class, name, scope)| {
                class != 1 && Targets::at(class, name, scope) == Targets::at(1, 2, 3)
            });
        let others: Vec<_> = rest.take(2).collect();
        Targets::put(&mut table, others[0], found);
        assert_eq!(Targets::get(&table, (1, 2, 3)), Some(found));
        Targets::put(&mut table, others[1], found);
        assert_eq!(Targets::get(&table, (1, 2, 3)), None);
        Targets::put(&mut table, (1, 2, 3), found);
        for other in [(1, 2, 4), (0, 2, 3), (1, 0, 3), (0, 0, 0)] {
            assert_eq!(Targets::get(&table, other), None);
        }
    }
}
