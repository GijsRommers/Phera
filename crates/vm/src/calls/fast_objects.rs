//! `new` and `$this` in the interpreter loop.
//!
//! ```php
//! $point = new Point(1, 2);   // New: allocate, prepare the constructor
//! return $this;               // FetchThis
//! ```
//!
//! `new` of a class whose property defaults are all literals allocates the
//! object from the class's template and prepares the public constructor
//! written in PHP, if there is one, as a method call with the new object as
//! `$this`. Anything else (an abstract class, defaults that run code, an
//! inaccessible constructor) answers [`Step::Slow`] without having changed
//! anything.

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{ClassKind, Instruction, Reg, SymbolId, Visibility};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::php_windows::push_constructed;
use crate::calls::prepared_call::CallKind;
use crate::classes::class::ClassOrigin;
use crate::classes::{Class, MethodBody};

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
        self.construct::<GUARDED>(position, class)
    }

    /// `NewDynamic`: `new $class(...)` of a class that exists, by its name
    /// or by one of its objects, as [`Self::new_object`] makes one.
    ///
    /// ```php
    /// return new $concrete(...$dependencies);
    /// ```
    #[inline(never)]
    pub(super) fn new_dynamic_object<const GUARDED: bool>(
        &mut self,
        position: Position,
        class: Reg,
    ) -> Step {
        let class = {
            let operand = self
                .registers
                .slot_at(position.frame.base() + class.index());
            let Some(Some(stored)) = operand.as_deref() else {
                return Step::Slow;
            };
            let Ok(value) = stored.try_deref() else {
                return Step::Slow;
            };
            match &*value {
                Value::Object(object) => self.classes.for_object(object),
                name => name
                    .as_str_bytes()
                    .and_then(|name| self.classes.named(name))
                    .cloned(),
            }
        };
        match class {
            Some(class) => self.construct::<GUARDED>(position, class),
            None => Step::Slow,
        }
    }

    /// Makes an object of `class` and runs what follows at `position`: the
    /// arguments of its constructor and the `Call`, as far as they go.
    /// [`Step::Slow`], with nothing changed, for the VM.
    #[inline(always)]
    fn construct<const GUARDED: bool>(&mut self, position: Position, class: Rc<Class>) -> Step {
        if self.classes.template(&class).is_none() {
            return Step::Slow;
        }
        // An object with a destructor makes the plain loop unsafe: the
        // general handler creates it, and the next batch is guarded.
        if class.origin == ClassOrigin::Closure
            || (class.origin == ClassOrigin::Native && class.name == "Generator")
            || class.kind != ClassKind::Class
            || crate::Vm::check_script_construction(&class).is_err()
            || class.is_abstract
            || (!GUARDED
                && class
                    .magic
                    .as_ref()
                    .is_some_and(|magic| magic.destruct.is_some()))
        {
            return Step::Slow;
        }
        if class.is_throwable {
            return self
                .construct_throwable::<GUARDED>(position, class)
                .unwrap_or(Step::Slow);
        }
        let constructor = match &class.constructor {
            None => None,
            Some(method) => match method.body {
                MethodBody::User(function)
                    if method.visibility == Visibility::Public && !method.is_abstract =>
                {
                    if let Some(promoted) = class.promoted_ctor(self.code, self.classes)
                        && let Some(step) =
                            self.construct_promoted::<GUARDED>(position, &class, promoted)
                    {
                        return step;
                    }
                    Some(function)
                }
                MethodBody::Native(entry)
                    if method.visibility == Visibility::Public
                        && !method.is_abstract
                        && !method.is_static =>
                {
                    if entry.quiet.is_some()
                        && self.runs_lean()
                        && let Some(after) = crate::reflection::new_reflector(
                            &class.name,
                            position,
                            self.code,
                            self.classes,
                            self.registers,
                            self.natives.reflection,
                        )
                    {
                        return Step::Done(after);
                    }
                    let Some(template) = self.classes.template(&class).cloned() else {
                        return Step::Slow;
                    };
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
        let Some(template) = self.classes.template(&class).cloned() else {
            return Step::Slow;
        };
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
                return self.enter_with_sends::<GUARDED>(
                    position,
                    function,
                    CallKind::Constructor,
                    this,
                    None,
                );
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
        object: &Shared<phera_value::Object>,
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
                // Both direct signatures require by-value arguments. Read
                // only paths that need neither a diagnostic nor user code.
                &I::SendPath { path } => self.path_value(Position { ip, ..position }, path)?,
                // A scalar index temporary can wait until the constructor
                // commits. Anything with a possible destructor cannot.
                &I::Clear { reg }
                    if matches!(code.get(ip), Some(I::Call { .. }))
                        && !crate::fast::owns_heap_values(
                            self.registers.stored_at(base + reg.index())?,
                        ) =>
                {
                    continue;
                }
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
            if let &(I::SendTake { src, .. } | I::Clear { reg: src }) = instruction {
                drop(self.registers.take_defined(base + src.index()));
            }
        }
        self.registers
            .put(base + destination.index(), Value::Object(object.clone()));
        Some(ip)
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
