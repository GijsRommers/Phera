//! Method calls that the interpreter loop prepares without the VM.
//!
//! ```php
//! $point->add(1, 2);       // InitMethodCall: method of the receiver's class
//! self::helper();          // InitStaticCall: method of the class scope
//! parent::__toString();    // InitStaticCall: method of the parent class
//! Point::origin();         // InitStaticCall: method of a named class
//! ```
//!
//! The method is found in the class's [`MethodTable`] by the interned name
//! the compiler wrote. Only the plain cases are taken here: a public method
//! (or a private one called from its own class, or a protected one from a
//! related class), written in PHP, where
//! nothing else could shadow it. The call is one record and a window whose
//! first register holds `$this`. Everything else answers [`Step::Slow`]
//! without having changed anything, and `Vm::execute` applies every rule.

use phera_value::Shared;
use std::cell::Cell;
use std::rc::Rc;

use phera_bytecode::{
    ClassBinding, Instruction, MethodSite, MethodSiteId, NameId, Reg, SiteArgument,
    Step as PathStep, SymbolId, TypeMask, Visibility,
};
use phera_value::{KeyRef, Object, SlotRead, Value};

use crate::calls::closure_sites::ClosureSite;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::native_signature::{direct_site, site_outcome};
use crate::calls::prepared_call::CallKind;
use crate::calls::window_context::WindowContext;
use crate::classes::method_table::{MethodExtra, MethodKind, PackedMethod};
use crate::classes::{Class, ClassIndex, ClassTable, Invocation, MethodBody, MethodContext};
use crate::code_table::{FunctionIndex, FunctionShape, NameKey};
use crate::function_facts::{FunctionFacts, FunctionLeaf};
use crate::unit_caches::{
    LeafLiteral, PropSite, SiteOutcome, SiteRecord, StaticCallCache, StaticCallMode, StaticSite,
    UnitCache,
};

impl Machine<'_> {
    /// Resolve a computed name before sending arguments, just as a literal
    /// method call does. The class's string table accepts a borrowed name.
    #[inline(never)]
    pub(super) fn prepare_dynamic_method<const GUARDED: bool>(
        &mut self,
        position: Position,
        receiver: Reg,
        method: Reg,
    ) -> Step {
        let base = position.frame.base();
        let operand = |reg: Reg| {
            super::registers::borrow_operand(self.registers.value_at(base + reg.index())?)
        };
        let Some(receiver) = operand(receiver) else {
            return Step::Slow;
        };
        let Value::Object(object) = &*receiver else {
            return Step::Slow;
        };
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return Step::Slow;
        };
        if class.origin != crate::classes::class::ClassOrigin::User
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return Step::Slow;
        }
        let Some(name_value) = operand(method) else {
            return Step::Slow;
        };
        let Some(bytes) = name_value.as_str_bytes() else {
            return Step::Slow;
        };
        let scope = self.caller_scope(position).map(Rc::as_ref);
        // A different lexical class may have a private method of its own.
        let method = if scope.is_none_or(|owner| std::ptr::eq(owner, class))
            && let Some(method) = class.methods.short_lookup(bytes)
        {
            Some(method)
        } else {
            let mut buffer = [0; 64];
            let Some(lower) =
                crate::class_member_queries::lowercase_method_bytes(bytes, &mut buffer)
            else {
                return Step::Slow;
            };
            crate::classes::method_lookup::instance_method(class, lower, scope)
        };
        let Some(method) = method else {
            let Some(handler) = class.magic.as_ref().and_then(|magic| magic.call.as_ref()) else {
                return Step::Slow;
            };
            // __call receives the spelling PHP was given.
            let Ok(name) = std::str::from_utf8(bytes) else {
                return Step::Slow;
            };
            if class
                .hooks
                .as_ref()
                .is_some_and(|hooks| hooks.forward_method.is_some())
                || name.contains('\0')
            {
                return Step::Slow;
            }
            let handler = handler.clone();
            let this = object.clone();
            let written = Value::from(name);
            drop(name_value);
            drop(receiver);
            return self.enter_positional_magic(position, &handler, Some(this), None, written);
        };
        let MethodBody::User(function) = method.body else {
            return Step::Slow;
        };
        if method.is_abstract
            || !match method.visibility {
                Visibility::Public => true,
                Visibility::Private => scope.is_some_and(|scope| scope.name == method.declaring),
                Visibility::Protected => scope.is_some_and(|scope| {
                    scope.is_a(&method.declaring)
                        || self
                            .classes
                            .get_ref(&method.declaring)
                            .is_some_and(|owner| owner.is_a(&scope.name))
                }),
            }
        {
            return Step::Slow;
        }
        let (this, called) = if method.is_static {
            (None, Some(class.index))
        } else {
            (Some(object.clone()), None)
        };
        drop(name_value);
        drop(receiver);
        if !GUARDED
            && self.runs_lean()
            && let Some(step) = self.dynamic_leaf(position, function)
        {
            return step;
        }
        self.prepare_php_method::<GUARDED>(position, function, this, called)
    }

    /// Once the method is resolved, a plain leaf can borrow its argument
    /// without preparing an argument window. Only commit the index loads
    /// and clears after both the send and the return have succeeded.
    fn dynamic_leaf(&mut self, at: Position, function: FunctionIndex) -> Option<Step> {
        use Instruction as I;
        let facts = self.code.facts(function);
        if facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF == 0
            || facts.parameters != 1
            || facts.shape != FunctionShape::Plain
            || self.stack.depth() >= self.frame_limit
        {
            return None;
        }
        let code = self.code.instructions(at.frame.function);
        let base = at.frame.base();
        let mut send = at.ip;
        let literal = if let I::LoadInt { dst, value } = *code.get(send)? {
            send += 1;
            Some((dst, i64::from(value)))
        } else {
            None
        };
        let moved = if let I::Move { dst, src } = *code.get(send)? {
            send += 1;
            Some((dst, src))
        } else {
            None
        };
        let mut next = send + 1;
        let clear = match *code.get(next)? {
            I::Clear { reg } => Some(phera_bytecode::RegisterSet::new(reg)),
            I::ClearSet { registers } => Some(registers),
            _ => None,
        };
        next += usize::from(clear.is_some());
        let I::Call { dst, .. } = *code.get(next)? else {
            return None;
        };
        let argument = if send != at.ip {
            let I::SendPath { path } = *code.get(send)? else {
                return None;
            };
            // A move into a temporary that dies at the send can read its
            // source in place. Otherwise retain the ordinary move.
            if let Some((temp, _)) = moved
                && !clear?.contains(temp)
            {
                return None;
            }
            self.indexed_argument(at, path, literal, moved)?
        } else {
            match *code.get(send)? {
                I::SendPath { path } => self.path_value(Position { ip: send + 1, ..at }, path)?,
                I::SendLocal { local } | I::SendValue { src: local, .. } => self
                    .registers
                    .value_at(base + local.index())?
                    .try_deref()
                    .ok()?
                    .duplicate(),
                I::SendConst { constant } => self
                    .code
                    .cache(at.frame.function)
                    .constants
                    .get(constant.index())?
                    .clone(),
                _ => return None,
            }
        };
        if !self.accepts_argument(function, 0, &argument) {
            return None;
        }
        let value = self.leaf_value(function, facts, 1, |_| Some(&argument), &[])?;
        if let Some((reg, integer)) = literal {
            self.registers.put(base + reg.index(), Value::Int(integer));
        }
        if let Some(clear) = clear {
            let slots = &mut self.registers.tail_mut(base);
            for register in clear.iter() {
                slots.clear::<false>(register);
            }
        }
        Some(self.finish_leaf::<false>(Position { ip: next + 1, ..at }, dst, value, function))
    }

    /// Walk array indexes using the operands of the pending loads. A
    /// missing key, reference conflict, or non-array leaves every register
    /// untouched for the general path (including any PHP diagnostic).
    #[inline(always)]
    fn indexed_argument(
        &self,
        at: Position,
        path: phera_bytecode::PathId,
        literal: Option<(Reg, i64)>,
        moved: Option<(Reg, Reg)>,
    ) -> Option<Value> {
        use phera_bytecode::PathBase;
        let function = at.frame.function;
        let caller = self.code.function(function);
        let body = caller.paths.get(path.index())?;
        let key = |reg| match literal {
            Some((temp, integer)) if reg == temp => Some(KeyRef::Int(integer)),
            _ => self.array_key_ref(at, reg),
        };
        // Check the move even if its destination is never read. An
        // undefined variable must issue its warning before the lookup.
        let moved = match moved {
            Some((dst, src)) => Some((dst, key(src)?)),
            None => None,
        };
        let read = |root: &Value| {
            let mut element = root;
            for step in &body.steps {
                let (PathStep::Index(reg), Value::Array(array)) = (*step, element) else {
                    return None;
                };
                let index = match moved {
                    Some((temp, index)) if temp == reg => index,
                    _ => key(reg)?,
                };
                element = index.get(array)?;
            }
            Some(super::registers::borrow_operand(element)?.duplicate())
        };
        match body.base {
            PathBase::Register(reg)
                if !caller.dynamic_scope
                    && literal.is_none_or(|(dst, _)| dst != reg)
                    && moved.is_none_or(|(dst, _)| dst != reg) =>
            {
                let root = self.registers.value_at(at.frame.base() + reg.index())?;
                let root = super::registers::borrow_operand(root)?;
                read(&root)
            }
            PathBase::NamedStaticProperty { .. } => self.with_static_property(
                function,
                body,
                self.caller_scope_index(at),
                || self.current_context()?.called_index(),
                read,
            ),
            _ => None,
        }
    }

    /// `InitMethodCall` of a public instance method written in PHP: reserve
    /// the method's window with the receiver in its first register.
    #[inline(never)]
    pub(super) fn prepare_method<const GUARDED: bool>(
        &mut self,
        position: &Position,
        receiver: Reg,
        name: NameId,
    ) -> Step {
        let position = *position;
        let slot = position.frame.base() + receiver.index();
        let operand = self.registers.one(slot);
        let object = match operand.as_slice() {
            [Some(Value::Object(object))] => object,
            _ => return Step::Slow,
        };
        // The receiver owns its class through this lookup.
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return Step::Slow;
        };
        let key = self.code.unit_name_key(position.frame.function, name);
        let table = self.classes.method_table(class);
        let Some(packed) = table.get(key) else {
            return Step::Slow;
        };
        if packed.is_abstract() || packed.is_static() {
            return Step::Slow;
        }
        match packed.kind() {
            MethodKind::User => {
                let Some(function) = packed.user_function() else {
                    return Step::Slow;
                };
                let scope = self.caller_scope(position);
                if !may_call(packed, scope, self.classes)
                    || Self::shadowed_by_private(self.classes, scope, class, key, packed)
                {
                    return Step::Slow;
                }
                let object = object.clone();
                if let Some(&Instruction::MakeCallable { dst }) = self
                    .code
                    .instructions(position.frame.function)
                    .get(position.ip)
                {
                    return self.make_method_callable(position, dst, function, object);
                }
                self.prepare_php_method::<GUARDED>(position, function, Some(object), None)
            }
            // The methods of a generator have their own preparation in the VM.
            MethodKind::Native => {
                if class.name == "Closure" || class.name == "Generator" {
                    return Step::Slow;
                }
                let Some(extra) = table.extra(packed) else {
                    return Step::Slow;
                };
                if let Some((after, destination, value)) =
                    self.run_direct_method(position, object, (packed, extra, key))
                {
                    self.registers
                        .put(position.frame.base() + destination.index(), value);
                    return Step::Done(after);
                }
                let Some((context, method)) =
                    self.native_class_method((object, class), (packed, extra), key)
                else {
                    return Step::Slow;
                };
                self.prepare_resolved_native(position, context, method)
            }
            MethodKind::Closure => {
                let object = object.clone();
                let extra = table.extra(packed).cloned();
                self.prepare_closure_method(position, object, extra.as_ref())
            }
            MethodKind::Enum => Step::Slow,
        }
    }

    /// `CallMethod`: goes where the record of site `site_id` says for the
    /// class of the receiver, or finds that out. `facts`, those of the
    /// running function, lead straight to the site and its record.
    #[inline(always)]
    pub(crate) fn call_method<const GUARDED: bool>(
        &mut self,
        position: &Position,
        facts: &FunctionFacts,
        site_id: MethodSiteId,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        if position.frame.kind() == CallKind::Closure {
            self.call_in_closure::<GUARDED>(position, facts, site_id, destination, work)
        } else {
            self.call_in_function::<GUARDED>(position, facts, site_id, destination, work)
        }
    }

    /// [`Self::call_method`] for compiled code: inlined, because the
    /// function it is in does nothing else.
    #[inline(always)]
    pub(crate) fn call_compiled_method<const GUARDED: bool>(
        &mut self,
        position: &Position,
        facts: &FunctionFacts,
        site_id: MethodSiteId,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        if position.frame.kind() == CallKind::Closure {
            return self.call_in_closure::<GUARDED>(position, facts, site_id, destination, work);
        }
        let scope = code_scope(position.frame, facts);
        self.call_in_scope::<GUARDED>(position, facts, (site_id, scope), destination, work)
    }

    /// [`Self::call_method`] in a function or method, whose class scope is
    /// that of its code.
    ///
    /// Only the way to the record, and each way on from it in a function of
    /// its own: the ways most calls take do not pay for what the others need.
    #[inline(never)]
    fn call_in_function<const GUARDED: bool>(
        &mut self,
        position: &Position,
        facts: &FunctionFacts,
        site_id: MethodSiteId,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        let scope = code_scope(position.frame, facts);
        self.call_in_scope::<GUARDED>(position, facts, (site_id, scope), destination, work)
    }

    /// [`Self::call_method`] in a closure, which has a class scope of its own.
    #[inline(never)]
    fn call_in_closure<const GUARDED: bool>(
        &mut self,
        position: &Position,
        facts: &FunctionFacts,
        site_id: MethodSiteId,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        let scope = self.closure_scope(position.frame);
        self.call_in_scope::<GUARDED>(position, facts, (site_id, scope), destination, work)
    }

    #[inline(always)]
    fn call_in_scope<const GUARDED: bool>(
        &mut self,
        position: &Position,
        facts: &FunctionFacts,
        (site_id, scope): (MethodSiteId, Option<ClassIndex>),
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        let cache = self.code.unit_cache(facts);
        let at = facts.first_site as usize + site_id.index();
        if let Some(site) = cache.method_sites.get(at)
            && let Some(record) = cache.made_site_records().get(at)
            && let Some(receiver) = site_receiver(*position, site)
            && let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver)
            && record.get().holds_for(object, scope)
        {
            return self.follow_record::<GUARDED>(
                position,
                cache,
                (site, receiver),
                record,
                destination,
                work,
            );
        }
        self.call_other_site::<GUARDED>(position, facts, (site_id, scope), destination, work)
    }

    /// [`Self::call_method`] for the class before the last one, and for a
    /// class the site has no record of.
    #[inline(never)]
    fn call_other_site<const GUARDED: bool>(
        &mut self,
        position: &Position,
        facts: &FunctionFacts,
        (site_id, scope): (MethodSiteId, Option<ClassIndex>),
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        let cache = self.code.unit_cache(facts);
        let at = facts.first_site as usize + site_id.index();
        let (Some(site), Some(record)) = (cache.method_sites.get(at), cache.site_records().get(at))
        else {
            return Step::Slow;
        };
        let Some(receiver) = site_receiver(*position, site) else {
            return Step::Done(position.ip);
        };
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) else {
            return Step::Done(position.ip);
        };
        // The copy is of a record that a snapshot may share, which stays as
        // it is.
        let other;
        let record = if record.get().holds_for(object, scope) {
            record
        } else if record.get().class != 0
            && let Some(before) = cache
                .alternate_record(facts, site_id)
                .filter(|before| before.get().holds_for(object, scope))
        {
            other = before.clone();
            &other
        } else {
            self.work = *work;
            let step =
                self.resolve_and_call::<GUARDED>(*position, (facts, site_id), scope, destination);
            *work = self.work;
            return step;
        };
        self.follow_record::<GUARDED>(position, cache, (site, receiver), record, destination, work)
    }

    /// Does what `record` has for the object in register slot `receiver`.
    #[inline(always)]
    fn follow_record<const GUARDED: bool>(
        &mut self,
        position: &Position,
        cache: &UnitCache,
        (site, receiver): (&MethodSite, usize),
        record: &Cell<SiteRecord>,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        match record.get().outcome {
            SiteOutcome::EnterPlain { .. } => self.enter_site::<GUARDED>(
                position,
                cache,
                (site, receiver),
                record,
                destination,
                work,
            ),
            SiteOutcome::PropGetter { .. } => self.answer_with_property::<GUARDED>(
                position,
                cache,
                (site, receiver),
                record,
                destination,
                work,
            ),
            SiteOutcome::Getter(getter) => {
                self.answer_with_getter(position, site, receiver, getter, destination)
            }
            SiteOutcome::Expression { .. } => self.answer_with_expression::<GUARDED>(
                position,
                cache,
                (site, receiver),
                record,
                destination,
                work,
            ),
            SiteOutcome::Direct(..) | SiteOutcome::Quiet(..) => {
                self.answer_with_native(position, cache, (site, receiver), record, destination)
            }
            _ => self.answer_site::<GUARDED>(
                position,
                cache,
                (site, receiver),
                record,
                destination,
                work,
            ),
        }
    }

    /// Enters the plain PHP method ([`SiteOutcome::EnterPlain`]) that
    /// `record` has for the receiver of `site`.
    #[inline(always)]
    fn enter_site<const GUARDED: bool>(
        &mut self,
        position: &Position,
        cache: &UnitCache,
        (site, receiver): (&MethodSite, usize),
        record: &Cell<SiteRecord>,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        if let SiteOutcome::EnterPlain {
            function,
            registers: window,
            param0_mask,
            parameters,
            required,
            flags,
        } = record.get().outcome
            && let count = site.arguments as usize
            && count >= required as usize
            && count <= parameters as usize
            && self.stack.depth() < self.frame_limit
        {
            let start = self.registers.len();
            let first = start + CallKind::Method.prefix();
            self.registers.grow_to(first + window as usize);
            // The window is filled before the receiver is given up. On a
            // miss only copies are in it: they go, and the ordinary sends
            // bind or coerce.
            if count == 0
                || (flags & SiteOutcome::PLAIN_VALUES_ONLY != 0
                    && self.copy_site_arguments(
                        position.frame.base(),
                        cache,
                        site,
                        first,
                        function,
                        (flags & SiteOutcome::PLAIN_UNTYPED == 0).then_some(param0_mask),
                    ))
            {
                self.registers
                    .place_receiver(receiver, start, site.receiver_taken);
                self.publish(site.after.index());
                let mut frame =
                    Frame::of_kind(function, CallKind::Method, first, Some(destination))
                        .with_fast_return(flags & SiteOutcome::PLAIN_FAST_RETURN != 0);
                if count < parameters as usize {
                    frame = frame.with_passed(count);
                }
                self.stack.push(frame);
                *work += 1;
                if *work >= crate::calls::execution_loop::YIELD_AFTER_STEPS {
                    *work = 0;
                    return Step::Yield;
                }
                return Step::Switched(0);
            }
            self.registers.truncate(start);
        }
        self.answer_site::<GUARDED>(position, cache, (site, receiver), record, destination, work)
    }

    /// Answers a call of a native method that only reads its object
    /// ([`SiteOutcome::Getter`]).
    #[inline(never)]
    fn answer_with_getter(
        &mut self,
        position: &Position,
        site: &MethodSite,
        receiver: usize,
        getter: crate::unit_caches::Getter,
        destination: Reg,
    ) -> Step {
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) else {
            return Step::Done(position.ip);
        };
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return Step::Done(position.ip);
        }
        let Some(value) = getter(object, &[]) else {
            return Step::Done(position.ip);
        };
        if site.receiver_taken {
            drop(self.registers.take_defined(receiver));
        }
        self.registers
            .put_fast(position.frame.base() + destination.index(), value);
        Step::Done(site.after.index())
    }

    /// Answers a call of a PHP method that only returns a property
    /// ([`SiteOutcome::PropGetter`]), without a frame where that is possible.
    #[inline(never)]
    fn answer_with_property<const GUARDED: bool>(
        &mut self,
        position: &Position,
        cache: &UnitCache,
        (site, receiver): (&MethodSite, usize),
        record: &Cell<SiteRecord>,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        if let SiteOutcome::PropGetter {
            function,
            slot,
            return_mask,
            parameters,
            flags,
        } = record.get().outcome
            && let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver)
            && self.may_skip_frame::<GUARDED>()
            && site.arguments == 0
            && parameters == 0
            && self.stack.depth() < self.frame_limit
            && !(self.classes.has_lazy_objects && object.lazy().is_some())
        {
            let untyped = (flags & SiteOutcome::LEAF_UNTYPED_RETURN) != 0;
            let dst_idx = position.frame.base() + destination.index();
            if flags & SiteOutcome::LEAF_CONSUMER != 0 {
                if let Some(value) = Self::consumed_property(object, slot, untyped, return_mask) {
                    if site.receiver_taken {
                        drop(self.registers.take_defined(receiver));
                    }
                    self.work = *work;
                    let step = self.finish_leaf::<GUARDED>(
                        Position {
                            ip: site.after.index(),
                            ..*position
                        },
                        destination,
                        value,
                        function,
                    );
                    *work = self.work;
                    return step;
                }
            } else {
                let hit = match object.read_slot_fast(slot as usize) {
                    SlotRead::Int(integer) if untyped || return_mask.intersects(TypeMask::INT) => {
                        if site.receiver_taken {
                            drop(self.registers.take_defined(receiver));
                        }
                        self.registers.put_fast(dst_idx, Value::Int(integer));
                        true
                    }
                    SlotRead::Float(float)
                        if untyped || return_mask.intersects(TypeMask::FLOAT) =>
                    {
                        if site.receiver_taken {
                            drop(self.registers.take_defined(receiver));
                        }
                        self.registers.put_fast(dst_idx, Value::Float(float));
                        true
                    }
                    SlotRead::Value(value)
                        if untyped || return_mask.intersects(crate::types::own_type(&value)) =>
                    {
                        if site.receiver_taken {
                            drop(self.registers.take_defined(receiver));
                        }
                        self.registers.put_fast(dst_idx, value);
                        true
                    }
                    _ => false,
                };
                if hit {
                    self.code.record_hot_if_enabled(function);
                    if !self.no_destructor_waits::<GUARDED>() {
                        return Step::Done(site.after.index());
                    }
                    *work += 1;
                    if *work >= crate::calls::execution_loop::YIELD_AFTER_STEPS {
                        *work = 0;
                        self.publish(site.after.index());
                        return Step::Yield;
                    }
                    return Step::Done(site.after.index());
                }
            }
        }
        self.answer_site::<GUARDED>(position, cache, (site, receiver), record, destination, work)
    }

    /// Answers a call of a PHP method that is one expression
    /// ([`SiteOutcome::Expression`]), without a frame where that is possible.
    #[inline(never)]
    fn answer_with_expression<const GUARDED: bool>(
        &mut self,
        position: &Position,
        cache: &UnitCache,
        (site, receiver): (&MethodSite, usize),
        record: &Cell<SiteRecord>,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        if let SiteOutcome::Expression {
            function,
            expression,
        } = record.get().outcome
            && let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver)
        {
            let extra = usize::from(matches!(
                expression,
                crate::unit_caches::MethodExpression::Forward { .. }
            ));
            // A temporary depth or work limit must not disable the
            // site after the scheduler resumes the ordinary call.
            if self.may_skip_frame::<GUARDED>()
                && self.stack.depth() + extra < self.frame_limit
                && *work + extra < super::execution_loop::YIELD_AFTER_STEPS
            {
                if let Some(value) = self.method_expression(
                    object,
                    function,
                    expression,
                    position.frame.base(),
                    site,
                    &cache.site_arguments,
                ) {
                    if site.receiver_taken {
                        drop(self.registers.take_defined(receiver));
                    }
                    self.work = *work + extra;
                    let step = self.finish_leaf::<GUARDED>(
                        Position {
                            ip: site.after.index(),
                            ..*position
                        },
                        destination,
                        value,
                        function,
                    );
                    *work = self.work;
                    return step;
                }
                SiteRecord::use_frame(self.code, record, function);
            }
        }
        self.answer_site::<GUARDED>(position, cache, (site, receiver), record, destination, work)
    }

    /// Calls the native method of [`SiteOutcome::Direct`] or
    /// [`SiteOutcome::Quiet`].
    #[inline(never)]
    fn answer_with_native(
        &mut self,
        position: &Position,
        cache: &UnitCache,
        (site, receiver): (&MethodSite, usize),
        record: &Cell<SiteRecord>,
        destination: Reg,
    ) -> Step {
        let site = (&*cache.site_arguments, site);
        match record.get().outcome {
            SiteOutcome::Direct(handler, masks) => {
                self.call_site_direct(*position, site, (handler, &masks), destination)
            }
            SiteOutcome::Quiet(handler, indexed)
                if let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) =>
            {
                let object = object.clone();
                self.call_site_quiet(*position, site, &object, (handler, indexed), destination)
            }
            _ => Step::Done(position.ip),
        }
    }

    /// Does what `record` has for the receiver of `site`, without a frame
    /// where that is possible.
    #[inline(never)]
    fn answer_site<const GUARDED: bool>(
        &mut self,
        position: &Position,
        cache: &UnitCache,
        (site, receiver): (&MethodSite, usize),
        record: &Cell<SiteRecord>,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        let position = *position;
        let outcome = record.get().outcome;
        let base = position.frame.base();
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) else {
            return Step::Done(position.ip);
        };
        let function = match outcome {
            SiteOutcome::Vm => return Step::Slow,
            SiteOutcome::IssetElement {
                function,
                slot,
                key,
                accepts,
            } => {
                if self.may_skip_frame::<GUARDED>()
                    && self.stack.depth() < self.frame_limit
                    && let Some(result) = self.isset_element(position, object, slot, key, accepts)
                {
                    if site.receiver_taken {
                        drop(self.registers.take_defined(receiver));
                    }
                    self.work = *work;
                    let step = self.finish_leaf::<GUARDED>(
                        Position {
                            ip: site.after.index(),
                            ..position
                        },
                        destination,
                        Value::Bool(result),
                        function,
                    );
                    *work = self.work;
                    return step;
                }
                function
            }
            SiteOutcome::LeafParam {
                function,
                param0_mask,
                return_mask,
                parameters,
                flags,
            } => {
                return self.call_method_leaf_param::<GUARDED>(
                    position,
                    (&cache.site_arguments, site),
                    (receiver, destination),
                    (function, param0_mask, return_mask, parameters, flags),
                    work,
                );
            }
            SiteOutcome::LeafInt {
                function,
                value,
                return_mask,
                parameters,
                flags,
            } => {
                if self.may_skip_frame::<GUARDED>()
                    && site.arguments == 0
                    && parameters == 0
                    && self.stack.depth() < self.frame_limit
                    && !(self.classes.has_lazy_objects && object.lazy().is_some())
                    && ((flags & SiteOutcome::LEAF_UNTYPED_RETURN) != 0
                        || return_mask.intersects(TypeMask::INT))
                {
                    if site.receiver_taken {
                        drop(self.registers.take_defined(receiver));
                    }
                    self.registers
                        .put_fast(base + destination.index(), Value::Int(i64::from(value)));
                    self.code.record_hot_if_enabled(function);
                    if !self.no_destructor_waits::<GUARDED>() {
                        return Step::Done(site.after.index());
                    }
                    *work += 1;
                    if *work >= crate::calls::execution_loop::YIELD_AFTER_STEPS {
                        *work = 0;
                        self.publish(site.after.index());
                        return Step::Yield;
                    }
                    return Step::Done(site.after.index());
                }
                function
            }
            // Neither could their own ways: the ordinary sends.
            SiteOutcome::EnterPlain { function, .. }
            | SiteOutcome::PropGetter { function, .. }
            | SiteOutcome::Expression { function, .. } => function,
            _ => {
                self.work = *work;
                let step = self.site_outcome::<GUARDED>(
                    position,
                    (&cache.site_arguments, site),
                    receiver,
                    (outcome, destination),
                );
                *work = self.work;
                return step;
            }
        };
        self.work = *work;
        let step = self.call_method_slow_enter(
            position,
            &cache.site_arguments,
            site,
            receiver,
            function,
            destination,
        );
        *work = self.work;
        step
    }

    #[inline(never)]
    fn isset_element(
        &self,
        position: Position,
        object: &Object,
        slot: u16,
        key: Reg,
        accepts: TypeMask,
    ) -> Option<bool> {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        // The parameter's type decides, so a bool is not yet the key 0 or 1.
        let argument = self
            .registers
            .value_at(position.frame.base() + key.index())?;
        let (key, ty) = match argument {
            Value::Int(integer) => (KeyRef::Int(*integer), TypeMask::INT),
            Value::InternedStr(string) => (KeyRef::Interned(string), TypeMask::STRING),
            Value::String(string) => (KeyRef::Str(string), TypeMask::STRING),
            _ => return None,
        };
        if !accepts.intersects(ty) {
            return None;
        }
        object.with_properties(|props| {
            let Value::Array(array) = props.slot_entry_fast(usize::from(slot))?.as_ref()? else {
                return None;
            };
            match key.get(array) {
                Some(Value::Reference(_)) => None,
                Some(value) => Some(!value.is_null()),
                None => Some(false),
            }
        })?
    }

    #[cold]
    #[inline(never)]
    fn isset_element_site(
        &self,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        function: FunctionIndex,
        class: &Class,
        path: phera_bytecode::PathId,
    ) -> Option<SiteOutcome> {
        let facts = self.code.facts(function);
        let body = self.code.function(function);
        if site.arguments != 1
            || facts.required != 1
            || facts.parameters != 1
            || !facts.takes_value(0)
            || body.returns_reference
            || body.is_generator
            || class.property_table().has_native_props()
            || facts.return_mask.is_some_and(|mask| {
                !mask.intersects(TypeMask::TRUE) || !mask.intersects(TypeMask::FALSE)
            })
        {
            return None;
        }
        let path = body.paths.get(path.index())?;
        let (
            phera_bytecode::PathBase::This { .. },
            [PathStep::Property(property), PathStep::Index(index)],
        ) = (path.base, path.steps.as_slice())
        else {
            return None;
        };
        if index.index() != 0 {
            return None;
        }
        let prop = class
            .property_table()
            .resolve(self.code.unit_prop_key(function, *property), facts.class())?;
        if !prop.visible_to(facts.class(), self.classes) || !prop.is_plain_readable() {
            return None;
        }
        let key = site_arguments.get(site.first_argument as usize)?.register();
        let accepts = if facts.is_typed(0) {
            *self.code.parameter_masks(function).first()?
        } else {
            TypeMask::MIXED
        };
        Some(SiteOutcome::IssetElement {
            function,
            slot: u16::try_from(prop.slot()).ok()?,
            key,
            accepts,
        })
    }

    #[inline(never)]
    fn consumed_property(
        object: &Object,
        slot: u16,
        untyped: bool,
        mask: TypeMask,
    ) -> Option<Value> {
        let value = match object.read_slot_fast(usize::from(slot)) {
            SlotRead::Int(i) => Value::Int(i),
            SlotRead::Float(f) => Value::Float(f),
            SlotRead::Value(v) => v,
            SlotRead::Slow | SlotRead::Missing => return None,
        };
        (untyped || mask.intersects(crate::types::own_type(&value))).then_some(value)
    }

    /// Out-of-line handler for [`SiteOutcome::LeafParam`] so [`Self::call_method`]
    /// stays compact in the L1I cache.
    #[inline(never)]
    fn call_method_leaf_param<const GUARDED: bool>(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        (receiver, destination): (usize, Reg),
        (function, param0_mask, return_mask, parameters, flags): (
            FunctionIndex,
            TypeMask,
            TypeMask,
            u8,
            u8,
        ),
        work: &mut usize,
    ) -> Step {
        let base = position.frame.base();
        if self.may_skip_frame::<GUARDED>()
            && site.arguments == 1
            && parameters == 1
            && self.stack.depth() < self.frame_limit
            && let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver)
            && !(self.classes.has_lazy_objects && object.lazy().is_some())
            && let Some(&argument) = site_arguments.get(site.first_argument as usize)
        {
            let arg_slot = base + argument.register().index();
            let untyped_p0 = (flags & SiteOutcome::LEAF_UNTYPED_PARAM0) != 0;
            let untyped_ret = (flags & SiteOutcome::LEAF_UNTYPED_RETURN) != 0;
            let leaf_val = match self.registers.slot_at(arg_slot).as_deref() {
                Some(Some(Value::Int(integer)))
                    if (untyped_p0 || param0_mask.intersects(TypeMask::INT))
                        && (untyped_ret || return_mask.intersects(TypeMask::INT)) =>
                {
                    Some(Value::Int(*integer))
                }
                Some(Some(Value::Double(float)))
                    if (untyped_p0 || param0_mask.intersects(TypeMask::FLOAT))
                        && (untyped_ret || return_mask.intersects(TypeMask::FLOAT)) =>
                {
                    Some(Value::Float(float.get()))
                }
                Some(Some(value)) if !value.is_reference() => {
                    let own = crate::types::own_type(value);
                    let p0_ok = untyped_p0 || param0_mask.intersects(own);
                    let ret_ok = untyped_ret || return_mask.intersects(own);
                    if (p0_ok && ret_ok)
                        || (matches!(value, Value::Object(_))
                            && self.leaf_param_class_matches(function, value, p0_ok, ret_ok))
                    {
                        Some(crate::fast::duplicate(value))
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(value) = leaf_val {
                if site.receiver_taken {
                    drop(self.registers.take_defined(receiver));
                }
                self.registers.put_fast(base + destination.index(), value);
                self.code.record_hot_if_enabled(function);
                if !self.no_destructor_waits::<GUARDED>() {
                    return Step::Done(site.after.index());
                }
                *work += 1;
                if *work >= crate::calls::execution_loop::YIELD_AFTER_STEPS {
                    *work = 0;
                    self.publish(site.after.index());
                    return Step::Yield;
                }
                return Step::Done(site.after.index());
            }
        }
        self.work = *work;
        let step = self.call_method_slow_enter(
            position,
            site_arguments,
            site,
            receiver,
            function,
            destination,
        );
        *work = self.work;
        step
    }

    /// A [`SiteOutcome::LeafLiteral`] site: the method's literal goes where
    /// the call's result goes, with no frame, when the call passes no
    /// arguments; otherwise the method is entered as usual.
    fn call_leaf_literal<const GUARDED: bool>(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        (receiver, destination): (usize, Reg),
        (function, literal): (FunctionIndex, LeafLiteral),
    ) -> Step {
        if self.may_skip_frame::<GUARDED>()
            && site.arguments == 0
            && self.stack.depth() < self.frame_limit
            && let Some(value) = literal.value(&self.code.cache(function).constants)
        {
            if site.receiver_taken {
                drop(self.registers.take_defined(receiver));
            }
            self.registers
                .put_fast(position.frame.base() + destination.index(), value);
            self.code.record_hot_if_enabled(function);
            if !self.no_destructor_waits::<GUARDED>() {
                return Step::Done(site.after.index());
            }
            if self.spend_work() {
                self.publish(site.after.index());
                return Step::Yield;
            }
            return Step::Done(site.after.index());
        }
        self.call_method_slow_enter(
            position,
            site_arguments,
            site,
            receiver,
            function,
            destination,
        )
    }

    /// Check class-typed parameter 0 and/or return type for a `LeafParam`
    /// identity method (`function next(Link $value): Link { return $value; }`).
    #[inline]
    fn leaf_param_class_matches(
        &self,
        function: FunctionIndex,
        value: &Value,
        p0_ok: bool,
        ret_ok: bool,
    ) -> bool {
        let body = self.code.function(function);
        let p0_ty = body.parameters.first().and_then(|p| p.ty);
        let ret_ty = body.return_type;
        if !p0_ok
            && !p0_ty.is_some_and(|ty| {
                crate::class_types::fast_class_type_matches(
                    self.code,
                    self.classes,
                    function,
                    ty,
                    value,
                )
            })
        {
            return false;
        }
        if !ret_ok {
            if !p0_ok && ret_ty == p0_ty {
                return true;
            }
            return ret_ty.is_some_and(|ty| {
                crate::class_types::fast_class_type_matches(
                    self.code,
                    self.classes,
                    function,
                    ty,
                    value,
                )
            });
        }
        true
    }

    /// Copies the arguments of `site`, in `caller`, to the window at `first`.
    /// The site supplies parameter zero's type. Only a typed call with
    /// further arguments needs to consult the function's mask table.
    #[inline(never)]
    fn copy_site_arguments(
        &mut self,
        caller: usize,
        cache: &UnitCache,
        site: &MethodSite,
        first: usize,
        function: FunctionIndex,
        first_mask: Option<TypeMask>,
    ) -> bool {
        let code = self.code;
        let Some(args) = cache.site_arguments.get(site.argument_range()) else {
            return false;
        };
        let masks = if first_mask.is_some() && args.len() > 1 {
            code.parameter_masks(function)
        } else {
            &[]
        };
        self.registers
            .copy_site_window(caller, first, args, first_mask, masks)
            || self.copy_checked_arguments(args, caller, first, function)
    }

    /// Continue a site's window at its first empty slot, for an argument
    /// whose own type is not in its parameter's mask: an object whose class
    /// the declared type allows, an integer for a `float`, or a callable
    /// that is known to be one. `false` for a value only the ordinary sends
    /// may bind, coerce or refuse. The arguments that were copied stay in
    /// the window either way.
    #[inline(never)]
    pub(super) fn copy_checked_arguments(
        &mut self,
        args: &[SiteArgument],
        caller: usize,
        first: usize,
        function: FunctionIndex,
    ) -> bool {
        let code = self.code;
        let masks = code.parameter_masks(function);
        let parameters = &code.function(function).parameters;
        for (index, argument) in args.iter().enumerate() {
            if self.registers.value_at(first + index).is_some() {
                continue;
            }
            let Some(value) = self
                .registers
                .value_at(caller + argument.register().index())
            else {
                return false;
            };
            let Some(parameter) = parameters.get(index) else {
                return false;
            };
            let value = match (parameter.ty, value) {
                (_, Value::Reference(_)) => return false,
                (None, value) => crate::fast::duplicate(value),
                (Some(_), value) if masks[index].intersects(crate::types::own_type(value)) => {
                    crate::fast::duplicate(value)
                }
                (Some(declared), Value::Object(_))
                    if self.accepts_declared_object(function, declared, value) =>
                {
                    crate::fast::duplicate(value)
                }
                (Some(_), Value::Int(integer)) if masks[index].intersects(TypeMask::FLOAT) => {
                    Value::Float(*integer as f64)
                }
                (Some(_), value) if self.accepts_callable(masks[index], value) => {
                    crate::fast::duplicate(value)
                }
                _ => return false,
            };
            self.registers.put_empty(first + index, value);
        }
        true
    }

    #[inline(never)]
    fn call_method_slow_enter(
        &mut self,
        position: Position,
        site_arguments: &[SiteArgument],
        site: &MethodSite,
        receiver: usize,
        function: FunctionIndex,
        destination: Reg,
    ) -> Step {
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) else {
            return Step::Done(position.ip);
        };
        let keep = (!site.receiver_taken).then(|| object.clone());
        self.enter_site_method(
            position,
            (site_arguments, site),
            function,
            (receiver, keep),
            destination,
        )
    }

    /// Finds what site `site_id` calls for the class of its receiver,
    /// remembers it, and does it.
    #[cold]
    #[inline(never)]
    fn resolve_and_call<const GUARDED: bool>(
        &mut self,
        position: Position,
        (facts, site_id): (&FunctionFacts, MethodSiteId),
        scope: Option<ClassIndex>,
        destination: Reg,
    ) -> Step {
        let cache = self.code.unit_cache(facts);
        let at = facts.first_site as usize + site_id.index();
        let Some(site) = cache.method_sites.get(at) else {
            return Step::Slow;
        };
        let Some(receiver) = site_receiver(position, site) else {
            return Step::Done(position.ip);
        };
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) else {
            return Step::Done(position.ip);
        };
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return Step::Done(position.ip);
        };
        let outcome =
            self.resolve_site(position, (&cache.site_arguments, site), class, destination);
        if let Some(record) = cache.site_record(facts, site_id) {
            let previous = record.get();
            if previous.class != 0 {
                cache.remember_alternate(facts, site_id, previous);
            }
            record.set(SiteRecord {
                class: SiteRecord::address(&object.class),
                scope,
                outcome,
            });
            cache.note_receiver(self.classes, std::iter::once(class.index).chain(scope));
        }
        self.site_outcome::<GUARDED>(
            position,
            (&cache.site_arguments, site),
            receiver,
            (outcome, destination),
        )
    }

    /// Does what `site` found for the object in register slot `receiver`,
    /// with a frame for any PHP method but a literal's.
    #[inline(never)]
    fn site_outcome<const GUARDED: bool>(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        receiver: usize,
        (outcome, destination): (SiteOutcome, Reg),
    ) -> Step {
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) else {
            return Step::Done(position.ip);
        };
        match outcome {
            SiteOutcome::Vm => Step::Slow,
            SiteOutcome::LeafLiteral { function, literal } => self.call_leaf_literal::<GUARDED>(
                position,
                (site_arguments, site),
                (receiver, destination),
                (function, literal),
            ),
            SiteOutcome::EnterPlain { function, .. }
            | SiteOutcome::PropGetter { function, .. }
            | SiteOutcome::Expression { function, .. }
            | SiteOutcome::IssetElement { function, .. }
            | SiteOutcome::LeafParam { function, .. }
            | SiteOutcome::LeafInt { function, .. }
            | SiteOutcome::Enter(function) => {
                let keep = (!site.receiver_taken).then(|| object.clone());
                self.enter_site_method(
                    position,
                    (site_arguments, site),
                    function,
                    (receiver, keep),
                    destination,
                )
            }
            SiteOutcome::MagicCall(function) => self.enter_site_magic_call(
                position,
                (site_arguments, site),
                function,
                receiver,
                destination,
            ),
            SiteOutcome::Getter(getter) => {
                if self.classes.has_lazy_objects && object.lazy().is_some() {
                    return Step::Done(position.ip);
                }
                let Some(value) = getter(object, &[]) else {
                    return Step::Done(position.ip);
                };
                if site.receiver_taken {
                    drop(self.registers.take_defined(receiver));
                }
                self.registers
                    .put(position.frame.base() + destination.index(), value);
                Step::Done(site.after.index())
            }
            SiteOutcome::Direct(handler, masks) => self.call_site_direct(
                position,
                (site_arguments, site),
                (handler, &masks),
                destination,
            ),
            SiteOutcome::Quiet(handler, indexed) => {
                let object = object.clone();
                self.call_site_quiet(
                    position,
                    (site_arguments, site),
                    &object,
                    (handler, indexed),
                    destination,
                )
            }
            SiteOutcome::Sync => {
                let object = object.clone();
                self.call_site_sync(position, (site_arguments, site), object, destination)
            }
            SiteOutcome::Generator(call) => self
                .call_generator::<GUARDED>(
                    position,
                    (site_arguments, site),
                    call,
                    receiver,
                    destination,
                )
                .unwrap_or(Step::Slow),
            SiteOutcome::Closure(method) => self.call_closure_site(
                position,
                (site_arguments, site),
                (receiver, method),
                destination,
            ),
            SiteOutcome::Native if !site.receiver_taken => {
                let object = object.clone();
                self.call_site_native(position, (site_arguments, site), &object, destination)
            }
            SiteOutcome::Native => {
                let object = match self.registers.take_defined(receiver) {
                    Some(Value::Object(object)) => object,
                    other => {
                        if let Some(value) = other {
                            self.registers.put(receiver, value);
                        }
                        return Step::Done(position.ip);
                    }
                };
                let step =
                    self.call_site_native(position, (site_arguments, site), &object, destination);
                if matches!(step, Step::Slow) || matches!(step, Step::Done(ip) if ip == position.ip)
                {
                    self.registers.put(receiver, Value::Object(object));
                }
                step
            }
        }
    }

    #[inline(never)]
    pub(super) fn parent_reader(
        &self,
        function: FunctionIndex,
    ) -> Option<(phera_extension_api::DirectMethod, TypeMask)> {
        let callee = self.code.function(function);
        if callee.returns_reference || callee.is_generator {
            return None;
        }
        let Instruction::InitStaticCall { class, method, .. } = *callee.instructions.first()?
        else {
            return None;
        };
        let entry = self.relative_native_reader(function, class, method)?;
        let (handler, masks) = direct_site(entry, 1)?;
        let mut accepts = masks[0];
        if self.code.facts(function).is_typed(0) {
            accepts.0 &= self.code.parameter_masks(function).first()?.0;
        }
        Some((handler, accepts))
    }

    pub(crate) fn relative_native_reader(
        &self,
        function: FunctionIndex,
        class: SymbolId,
        method: SymbolId,
    ) -> Option<phera_extension_api::MethodEntry> {
        super::native_signature::relative_reader(self.code, self.classes, function, class, method)
    }

    /// What method site `site` does for a receiver of class `class`: the
    /// method found by name, and whether the site's scope may call it. It
    /// depends on nothing else, so the site records it.
    #[cold]
    #[inline(never)]
    fn resolve_site(
        &self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        class: &Class,
        destination: Reg,
    ) -> SiteOutcome {
        let key = self
            .code
            .unit_name_key(position.frame.function, site.method);
        let table = self.classes.method_table(class);
        let Some(packed) = table.get(key) else {
            return crate::classes::magic::missing_method_site(
                self.code,
                self.classes,
                class,
                self.caller_scope(position),
                key,
            );
        };
        if packed.is_abstract() || packed.is_static() {
            return SiteOutcome::Vm;
        }
        match packed.kind() {
            MethodKind::User => {
                let Some(function) = packed.user_function() else {
                    return SiteOutcome::Vm;
                };
                let scope = self.caller_scope(position);
                if may_call(packed, scope, self.classes)
                    && !Self::shadowed_by_private(self.classes, scope, class, key, packed)
                {
                    let callee_facts = self.code.facts(function);
                    if callee_facts.shape == FunctionShape::Plain
                        && callee_facts.parameters <= u16::from(u8::MAX)
                        && callee_facts.required <= u16::from(u8::MAX)
                    {
                        let untyped_ret = callee_facts.return_mask.is_none();
                        let return_mask = callee_facts.return_mask.unwrap_or(TypeMask(0));
                        let leaf_ret_flag = if untyped_ret {
                            SiteOutcome::LEAF_UNTYPED_RETURN
                        } else {
                            0
                        };
                        if let Some(expression) = crate::unit_caches::MethodExpression::resolve(
                            self.code,
                            self.classes,
                            function,
                            site,
                            class,
                        ) {
                            return SiteOutcome::Expression {
                                function,
                                expression,
                            };
                        }
                        match callee_facts.leaf {
                            FunctionLeaf::ReturnIsset(path) => {
                                if let Some(outcome) = self.isset_element_site(
                                    (site_arguments, site),
                                    function,
                                    class,
                                    path,
                                ) {
                                    return outcome;
                                }
                            }
                            FunctionLeaf::ReturnThisProp(path)
                                if callee_facts.parameters == 0
                                    && callee_facts.required == 0
                                    && callee_facts.takes_values_only() =>
                            {
                                let callee_body = self.code.function(function);
                                let table = class.property_table();
                                if let Some(path_body) = callee_body.paths.get(path.index())
                                    && let [PathStep::Property(prop_name)] =
                                        path_body.steps.as_slice()
                                    && let Some(packed) = table.resolve(
                                        self.code.unit_prop_key(function, *prop_name),
                                        callee_facts.class(),
                                    )
                                    && packed.visible_to(callee_facts.class(), self.classes)
                                    && packed.is_plain_readable()
                                    && packed.slot() <= u16::MAX as usize
                                {
                                    let consumer = matches!(
                                        self.code
                                            .instructions(position.frame.function)
                                            .get(site.after.index()),
                                        Some(
                                            Instruction::JumpIf { .. }
                                                | Instruction::JumpIfNot { .. }
                                                | Instruction::Return { .. }
                                                | Instruction::SendTake { .. }
                                        )
                                    );
                                    return SiteOutcome::PropGetter {
                                        function,
                                        slot: packed.slot() as u16,
                                        return_mask,
                                        parameters: 0,
                                        flags: leaf_ret_flag
                                            | if consumer {
                                                SiteOutcome::LEAF_CONSUMER
                                            } else {
                                                0
                                            },
                                    };
                                }
                            }
                            FunctionLeaf::ReturnParam(param)
                                if param == 0
                                    && callee_facts.parameters == 1
                                    && callee_facts.required == 1
                                    && callee_facts.takes_values_only() =>
                            {
                                let untyped_p0 = !callee_facts.is_typed(0);
                                let param0_mask = if untyped_p0 {
                                    TypeMask::MIXED
                                } else {
                                    self.code
                                        .parameter_masks(function)
                                        .first()
                                        .copied()
                                        .unwrap_or(TypeMask(0))
                                };
                                let mut flags = leaf_ret_flag;
                                if untyped_p0 {
                                    flags |= SiteOutcome::LEAF_UNTYPED_PARAM0;
                                }
                                return SiteOutcome::LeafParam {
                                    function,
                                    param0_mask,
                                    return_mask,
                                    parameters: 1,
                                    flags,
                                };
                            }
                            FunctionLeaf::ReturnInt(value)
                                if callee_facts.parameters == 0 && callee_facts.required == 0 =>
                            {
                                return SiteOutcome::LeafInt {
                                    function,
                                    value,
                                    return_mask,
                                    parameters: 0,
                                    flags: leaf_ret_flag,
                                };
                            }
                            _ => {
                                if let Some(literal) = LeafLiteral::of(
                                    callee_facts,
                                    &self.code.cache(function).constants,
                                ) {
                                    return SiteOutcome::LeafLiteral { function, literal };
                                }
                            }
                        }
                        SiteOutcome::plain(self.code, function)
                    } else {
                        SiteOutcome::Enter(function)
                    }
                } else {
                    SiteOutcome::Vm
                }
            }
            // The methods of a generator have their own preparation in the
            // VM.
            MethodKind::Native if class.name == "Generator" => {
                crate::generators::MethodCall::site_outcome(table.extra(packed), site)
            }
            MethodKind::Native => {
                let Some(extra) = table.extra(packed) else {
                    return SiteOutcome::Vm;
                };
                let MethodBody::Native(entry) = extra.method.body else {
                    return SiteOutcome::Vm;
                };
                let scope = self.caller_scope(position);
                if packed.visibility() == Visibility::Public
                    && !Self::shadowed_by_private(self.classes, scope, class, key, packed)
                    && let Some(mut outcome) =
                        site_outcome(&extra.method, entry, site.arguments as usize)
                {
                    if let SiteOutcome::Quiet(_, indexed) = &mut outcome {
                        *indexed = crate::reflection::Indexed::resolve(
                            &extra.method.declaring,
                            entry.name,
                            site,
                            destination,
                            self.code.instructions(position.frame.function),
                        );
                    }
                    return outcome;
                }
                SiteOutcome::Native
            }
            MethodKind::Closure => ClosureSite::outcome(table.extra(packed)),
            MethodKind::Enum => SiteOutcome::Vm,
        }
    }

    /// A method site whose method is native: found again by its key (the
    /// record says only that it is native), prepared as the following
    /// `InitMethodCall` prepares it, given its arguments as the sends give
    /// them, and called as `Call` calls it; the written-out sequence from
    /// whichever of these needs more than the loop does.
    #[cold]
    #[inline(never)]
    fn call_site_native(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        object: &Shared<Object>,
        destination: Reg,
    ) -> Step {
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return Step::Done(position.ip);
        };
        let key = self
            .code
            .unit_name_key(position.frame.function, site.method);
        let table = self.classes.method_table(class);
        let Some(packed) = table.get(key) else {
            return Step::Done(position.ip);
        };
        let Some(extra) = table.extra(packed) else {
            return Step::Done(position.ip);
        };
        // Owned, so that the preparation may change the machine.
        let found = (packed, extra.clone());
        let sends = Position {
            frame: position.frame,
            ip: general_sends(position, site),
        };
        match self.prepare_native_site(sends, object, (class, key, found)) {
            Step::Done(next) if next == sends.ip => {}
            Step::Slow => return Step::Done(position.ip),
            step => return step,
        }
        // The sends, as the loop makes them; if any is refused, none is
        // made and the written-out sends make them all.
        let Some(arguments) = site_arguments.get(site.argument_range()) else {
            return Step::Done(sends.ip);
        };
        // Every argument is tested before any is sent: `send` writes at the
        // next position, so the written-out sends, which start from the
        // first argument, must find none sent yet.
        let Some(call) = self.stack.last_call().copied() else {
            return Step::Done(sends.ip);
        };
        let base = position.frame.base();
        for (index, argument) in arguments.iter().enumerate() {
            let accepted = match self
                .registers
                .one(base + argument.register().index())
                .as_slice()
            {
                [Some(value)] => self.other_accepts(call.callee, index, &value.deref()),
                _ => false,
            };
            if !accepted {
                return Step::Done(sends.ip);
            }
        }
        // All passed: each goes where `send` would put it, by value.
        for (index, argument) in arguments.iter().enumerate() {
            let value = match self
                .registers
                .one(base + argument.register().index())
                .as_slice()
            {
                [Some(value)] => value.deref().clone(),
                _ => return Step::Done(sends.ip),
            };
            self.registers.put(call.base() + index, value);
            if let Some(call) = self.stack.last_call_mut() {
                call.mark_sent(index, true);
            }
        }
        // The call, as the loop makes it (a direct native), going on after
        // the written-out `Call`; one that needs the VM goes there through
        // that `Call`.
        let after = Position {
            frame: position.frame,
            ip: site.after.index(),
        };
        let direct = self.stack.last_call().is_some_and(|call| {
            call.flags
                .contains(crate::calls::prepared_call::CallFlags::DIRECT_NATIVE)
        });
        if !direct {
            return Step::Done(after.ip - 1);
        }
        match self.enter_prepared::<true>(&after, destination) {
            Step::Slow => Step::Done(after.ip - 1),
            step => step,
        }
    }

    /// Enter a method with a shared or consumed receiver as `$this`.
    /// The method must be plain in shape, with arguments that are defined, not
    /// references, passed by value and accepted by their types. Otherwise
    /// the call becomes the prepared call the following `InitMethodCall`
    /// makes, and the sends after it run next.
    #[inline(always)]
    fn enter_site_method(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        function: FunctionIndex,
        (receiver, keep): (usize, Option<Shared<Object>>),
        destination: Reg,
    ) -> Step {
        // The sends, after the `InitMethodCall` that follows `CallMethod`.
        let sends = general_sends(position, site);
        let Some(arguments) = site_arguments.get(site.argument_range()) else {
            return Step::Slow;
        };
        let count = arguments.len();
        let facts = self.code.facts(function);
        let base = position.frame.base();
        // The window, as `InitMethodCall` reserves it, with `$this`.
        let start = self.registers.len();
        let first = start + CallKind::Method.prefix();
        let window = (facts.registers.max(facts.parameters) as usize).max(1);
        self.registers.grow_to(first + window);
        if let Some(object) = keep {
            self.registers.put_empty(start, Value::Object(object));
        } else {
            self.registers.move_slot(receiver, start);
        }
        if facts.shape != FunctionShape::Plain
            || count < facts.required as usize
            || count > facts.parameters as usize
            || self.stack.depth() >= self.frame_limit
        {
            return self.record_site_call(function, start, sends);
        }
        for (index, argument) in arguments.iter().enumerate() {
            // A by-reference parameter binds to the variable itself, which
            // only the written-out `SendLocal` does.
            if !facts.takes_value(index) {
                return self.record_site_call(function, start, sends);
            }
            let operand = self.registers.one(base + argument.register().index());
            let value = match operand.as_slice() {
                [Some(value)] if !value.is_reference() => value,
                _ => return self.record_site_call(function, start, sends),
            };
            let plain = !facts.is_typed(index)
                || self.code.parameter_masks(function)[index]
                    .intersects(crate::types::own_type(value));
            let mut value = crate::fast::duplicate(value);
            if !plain && !self.accepts_on_second_look(function, index, &mut value) {
                return self.record_site_call(function, start, sends);
            }
            self.registers.put_empty(first + index, value);
        }
        // The caller goes on after the call's `Call`.
        self.publish(site.after.index());
        let mut frame = Frame::of_kind(function, CallKind::Method, first, Some(destination))
            .with_fast_return(facts.is_fast_return());
        if count < facts.parameters as usize {
            frame = frame.with_passed(count);
        }
        self.stack.push(frame);
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(0)
    }

    /// The `__callStatic` that answers a static call of `name`, which `class`
    /// does not have. A `$this` of that class selects `__call` instead, and
    /// a trait's own is deprecated.
    fn static_magic(&self, class: &Class, name: &str) -> Option<Rc<crate::classes::Method>> {
        let of_this = || {
            self.current_context()
                .and_then(|context| context.this())
                .and_then(|this| self.classes.for_object(this))
                .is_some_and(|own| own.derives_from_index(class.index))
        };
        if class.kind != phera_bytecode::ClassKind::Class
            || name.eq_ignore_ascii_case("__construct")
            || of_this()
        {
            return None;
        }
        class.magic.as_ref()?.call_static.clone()
    }

    /// Collapse a missing method, its positional sends and Call into the
    /// two arguments PHP supplies to __call or __callStatic, when nothing
    /// has to run for an argument (`calls::magic_arguments`). The VM still
    /// builds the trampoline for all other argument forms.
    #[inline(never)]
    fn enter_positional_magic(
        &mut self,
        position: Position,
        handler: &crate::classes::Method,
        receiver: Option<Shared<Object>>,
        called: Option<ClassIndex>,
        written: Value,
    ) -> Step {
        let MethodBody::User(function) = handler.body else {
            return Step::Slow;
        };
        let facts = self.code.facts(function);
        if handler.visibility != Visibility::Public
            || handler.is_abstract
            || handler.is_static != receiver.is_none()
            || facts.shape != FunctionShape::Plain
            || facts.parameters != 2
            || !facts.takes_values_only()
            || self.stack.depth() >= self.frame_limit
            || !self.accepts_argument(function, 0, &written)
        {
            return Step::Slow;
        }
        let Some(collected) = self.collect_arguments(position) else {
            return Step::Slow;
        };
        if !self.accepts_argument(function, 1, &collected.list) {
            return Step::Slow;
        }
        let (dst, after) = (collected.destination, collected.after);
        let args = self.take_collected(position.frame.base(), collected);
        let start = self.registers.len();
        let base = start + CallKind::Method.prefix();
        self.registers
            .grow_to(base + super::pending::php_window(self.code, function));
        if let Some(this) = receiver {
            self.registers.put_empty(start, Value::Object(this))
        }
        self.registers.put_empty(base, written);
        self.registers.put_empty(base + 1, args);
        self.publish(after);
        let frame = Frame::of_kind(function, CallKind::Method, base, Some(dst))
            .with_fast_return(facts.is_fast_return());
        self.stack.push(frame);
        if let Some(called) = called
            && Some(called) != facts.class()
        {
            self.stack.set_called(called);
        }
        if self.spend_work() {
            Step::Yield
        } else {
            Step::Switched(0)
        }
    }

    /// Direct in-loop entry into a PHP `__call(string $name, array $arguments)`
    /// method without leaving `Machine::run`, allocating a `MagicCall`
    /// trampoline, or preparing the call twice.
    #[cold]
    #[inline(never)]
    fn enter_site_magic_call(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        function: FunctionIndex,
        receiver: usize,
        destination: Reg,
    ) -> Step {
        if self.stack.depth() >= self.frame_limit {
            return Step::Done(position.ip);
        }
        let Some(arguments) = site_arguments.get(site.argument_range()) else {
            return Step::Done(position.ip);
        };
        let base = position.frame.base();
        // Verify receiver (non-lazy) and every argument before mutating state
        // so any fallback cleanly re-enters the written-out `InitMethodCall`.
        {
            let operand = self.registers.one(receiver);
            let [Some(Value::Object(object))] = operand.as_slice() else {
                return Step::Done(position.ip);
            };
            if self.classes.has_lazy_objects && object.lazy().is_some() {
                return Step::Done(position.ip);
            }
            for argument in arguments {
                match self
                    .registers
                    .one(base + argument.register().index())
                    .as_slice()
                {
                    [Some(value)] if !value.is_reference() => {}
                    _ => return Step::Done(position.ip),
                }
            }
        }
        let Some(method_name) = self
            .code
            .cache(position.frame.function)
            .names
            .get(site.method.index())
            .map(|name| name.text.clone())
        else {
            return Step::Done(position.ip);
        };
        let args_array = if arguments.is_empty() {
            phera_value::PhpArray::new()
        } else {
            let mut values = Vec::with_capacity(arguments.len());
            for argument in arguments {
                let operand = self.registers.one(base + argument.register().index());
                let [Some(value)] = operand.as_slice() else {
                    return Step::Done(position.ip);
                };
                values.push(crate::fast::duplicate(value));
            }
            phera_value::PhpArray::from_values(values, arguments.len())
        };
        let object = if site.receiver_taken {
            match self.registers.take_defined(receiver) {
                Some(Value::Object(object)) => object,
                other => {
                    if let Some(value) = other {
                        self.registers.put(receiver, value);
                    }
                    return Step::Done(position.ip);
                }
            }
        } else {
            let operand = self.registers.one(receiver);
            let [Some(Value::Object(object))] = operand.as_slice() else {
                return Step::Done(position.ip);
            };
            object.clone()
        };
        let facts = self.code.facts(function);
        let start = self.registers.len();
        let first = start + CallKind::Method.prefix();
        let window = (facts.registers.max(facts.parameters) as usize).max(1);
        self.registers.grow_to(first + window);
        self.registers.put(start, Value::Object(object));
        self.registers.put(first, Value::String(method_name));
        self.registers
            .put(first + 1, Value::Array(Shared::new(args_array)));
        self.publish(site.after.index());
        let frame = Frame::of_kind(function, CallKind::Method, first, Some(destination));
        self.stack.push(frame);
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(0)
    }

    /// A method site whose PHP method cannot be entered here: its window
    /// (with `$this`, and any arguments already copied, which the sends
    /// write again) becomes the prepared call `InitMethodCall` makes, and
    /// the sends at `sends` run next.
    #[cold]
    #[inline(never)]
    fn record_site_call(&mut self, function: FunctionIndex, start: usize, sends: usize) -> Step {
        let call = crate::calls::prepared_call::PreparedCall::of_kind(
            crate::calls::prepared_call::PreparedCallee::Php(function),
            CallKind::Method,
            start,
        );
        self.stack.push_call(call, None);
        Step::Done(sends)
    }

    /// A method site whose method is native: prepared as `InitMethodCall`
    /// prepares it, with `sends` as the position after it (a getter with no
    /// arguments runs at once there, its `Call` being next). `Step::Slow`
    /// for whatever that preparation leaves to the VM.
    #[cold]
    #[inline(never)]
    fn prepare_native_site(
        &mut self,
        sends: Position,
        object: &Shared<Object>,
        (class, key, (packed, extra)): (&Class, NameKey, FoundParts),
    ) -> Step {
        self.prepare_found_native(sends, object, (class, key), (packed, &extra))
    }

    /// `InitMethodCall` of a native method, as [`Machine::prepare_method`]
    /// prepares it, for a method site that found the method by `key`.
    /// Try a direct handler before describing the call for its `Call`.
    fn prepare_found_native(
        &mut self,
        position: Position,
        object: &Shared<Object>,
        (class, key): (&Class, NameKey),
        (packed, extra): (PackedMethod, &MethodExtra),
    ) -> Step {
        if packed.is_abstract()
            || packed.is_static()
            || class.name == "Closure"
            || class.name == "Generator"
        {
            return Step::Slow;
        }
        if let Some((after, destination, value)) =
            self.run_direct_method(position, object, (packed, extra, key))
        {
            self.registers
                .put(position.frame.base() + destination.index(), value);
            return Step::Done(after);
        }
        let Some((context, method)) =
            self.native_class_method((object, class), (packed, extra), key)
        else {
            return Step::Slow;
        };
        self.prepare_resolved_native(position, context, method)
    }

    #[inline(never)]
    fn prepare_resolved_native(
        &mut self,
        position: Position,
        context: MethodContext,
        method: Rc<crate::classes::Method>,
    ) -> Step {
        let MethodBody::Native(entry) = &method.body else {
            return Step::Slow;
        };
        if entry.quiet.is_some()
            && entry.name == "newInstanceArgs"
            && context.scope.name == "ReflectionClass"
            && self.runs_lean()
            && let Some(after) = crate::reflection::new_instance_args(
                position,
                self.code,
                self.classes,
                self.registers,
                &context,
            )
        {
            return Step::Done(after);
        }
        let entry = *entry;
        match entry.direct {
            Some(_) => self.prepare_direct_method(position, context, method, entry),
            None => self.prepare_native_method(position, context, method),
        }
    }

    /// The class scope of the code at `position`: for a method, the class
    /// that declares it, read from the function's facts; a closure's takes
    /// the general way.
    #[inline(always)]
    pub(super) fn caller_scope(&self, position: Position) -> Option<&Rc<Class>> {
        match position.frame.kind() {
            CallKind::Function => None,
            CallKind::Method | CallKind::Constructor => {
                match self.code.facts(position.frame.function).class() {
                    Some(index) => Some(self.classes.class(index)),
                    None => None,
                }
            }
            CallKind::Closure => self.running_scope(),
        }
    }

    /// The PHP method `InitMethodCall` of `name` in `caller` (not a
    /// closure) would prepare on `object`, by the same lookup and
    /// visibility checks as [`Self::prepare_method`]: a public method, or
    /// one the caller's class may call, not shadowed by a private one of
    /// that class, neither abstract nor static. Anything else is `None`.
    pub(crate) fn direct_named_method(
        &self,
        caller: crate::code_table::FunctionIndex,
        name: NameId,
        object: &phera_value::Object,
    ) -> Option<crate::code_table::FunctionIndex> {
        let class = object.class.as_any().downcast_ref::<Class>()?;
        Self::named_method_on(self.code, self.classes, caller, name, class)
    }

    pub(super) fn named_method_on(
        code: &crate::code_table::CodeTable,
        classes: &ClassTable,
        caller: FunctionIndex,
        name: NameId,
        class: &Class,
    ) -> Option<FunctionIndex> {
        let key = code.unit_name_key(caller, name);
        let packed = classes.method_table(class).get(key)?;
        if packed.is_abstract() || packed.is_static() || !matches!(packed.kind(), MethodKind::User)
        {
            return None;
        }
        let function = packed.user_function()?;
        let scope = code.facts(caller).class().map(|index| classes.class(index));
        if !may_call(packed, scope, classes)
            || Self::shadowed_by_private(classes, scope, class, key, packed)
        {
            return None;
        }
        Some(function)
    }

    /// Complete a direct native getter or a call with one borrowed
    /// argument. In particular `$map->offsetGet($this)` needs neither a
    /// prepared call nor a copy of the object in a new argument window.
    #[inline(always)]
    fn run_direct_method(
        &self,
        position: Position,
        object: &Shared<Object>,
        (packed, extra, key): (PackedMethod, &MethodExtra, NameKey),
    ) -> Option<(usize, Reg, Value)> {
        let MethodBody::Native(entry) = &extra.method.body else {
            return None;
        };
        let handler = entry.direct?;
        let code = self
            .code
            .instructions(position.frame.function)
            .get(position.ip..)?;
        if packed.visibility() != Visibility::Public
            || (self.classes.has_lazy_objects && object.lazy().is_some())
            || object
                .class
                .as_any()
                .downcast_ref::<Class>()
                .is_none_or(|class| {
                    Self::shadowed_by_private(
                        self.classes,
                        self.caller_scope(position),
                        class,
                        key,
                        packed,
                    )
                })
        {
            return None;
        }
        let (after, destination, argument) = match *code {
            [Instruction::Call { dst, .. }, ..] if entry.params.is_empty() => {
                (position.ip + 1, dst, None)
            }
            [
                Instruction::SendPath { path },
                Instruction::Call { dst, .. },
                ..,
            ] if packed.direct_argument.intersects(TypeMask::OBJECT)
                && self.echo.is_some()
                && !self.ids.has_doomed() =>
            {
                (
                    position.ip + 2,
                    dst,
                    Some(self.this_argument(position, path)?),
                )
            }
            [
                Instruction::SendLocal { local },
                Instruction::Call { dst, .. },
                ..,
            ] if packed.direct_argument.intersects(TypeMask::OBJECT)
                && self.echo.is_some()
                && !self.ids.has_doomed() =>
            {
                // A by-value object local can be lent just like $this.
                // References and conversions still need the prepared call.
                let slot = self
                    .registers
                    .stored_at(position.frame.base() + local.index())?;
                if !matches!(slot, Some(Value::Object(_))) {
                    return None;
                }
                (position.ip + 2, dst, Some(slot))
            }
            [
                Instruction::SendLocal { .. },
                Instruction::BinaryInt { .. },
                ..,
            ] if extra.method.declaring == "ReflectionProperty" && self.runs_lean() => {
                return crate::reflection::write_computed(
                    position,
                    self.code,
                    self.registers,
                    object,
                    entry,
                );
            }
            _ => return None,
        };
        let arguments = argument.map_or(&[][..], std::slice::from_ref);
        let value = handler(object, arguments)?;
        Some((after, destination, value))
    }

    /// The context and method for a call of the public method of a native
    /// class on `object`, as the VM prepares it. Out of line and cold, so
    /// that the PHP method path above compiles as it did before native
    /// methods were prepared here. `Closure::__invoke` and the methods of a
    /// generator have their own preparation in the VM.
    #[cold]
    #[inline(never)]
    fn native_class_method(
        &self,
        (object, class): (&Shared<Object>, &Class),
        (packed, extra): (PackedMethod, &MethodExtra),
        key: NameKey,
    ) -> Option<(crate::classes::MethodContext, Rc<crate::classes::Method>)> {
        if packed.visibility() != Visibility::Public
            || class.name == "Closure"
            || class.name == "Generator"
            || (self.classes.has_lazy_objects && object.lazy().is_some())
            || Self::shadowed_by_private(self.classes, self.running_scope(), class, key, packed)
        {
            return None;
        }
        let context = crate::classes::MethodContext {
            receiver: Some(object.clone()),
            scope: extra.scope.upgrade()?,
            called: class.identity.upgrade()?,
            invocation: crate::classes::Invocation::Method,
        };
        Some((context, extra.method.clone()))
    }

    /// `InitStaticCall` of `self::`, `parent::`, `static::` or a named class,
    /// to a static method, or to an instance method of a compatible `$this`.
    #[inline(never)]
    pub(super) fn prepare_static<const GUARDED: bool>(
        &mut self,
        position: &Position,
        symbols: (SymbolId, SymbolId),
        binding: ClassBinding,
    ) -> Step {
        let position = *position;
        if position.frame.kind() == CallKind::Closure {
            return self.prepare_closure_static::<GUARDED>(position, symbols, binding);
        }
        if let Some(cached) = self.known_static_call(position) {
            let (receiver, called) = match cached.mode {
                StaticCallMode::Static => (None, Some(cached.called)),
                StaticCallMode::Forward => {
                    let Some(called) = self.method_called_index(position.frame) else {
                        return self.resolve_static_call::<GUARDED>(position, symbols, binding);
                    };
                    (None, Some(called))
                }
                StaticCallMode::Instance => {
                    // Check `$this` exists; if this is a 0-arg leaf constant call,
                    // elide the frame AND skip cloning/dropping `$this`.
                    let Some(Some(Value::Object(_))) =
                        self.registers.stored_at(position.frame.base() - 1)
                    else {
                        return Step::Slow;
                    };
                    if let Some(step) =
                        self.try_leaf_zero_arg_call::<GUARDED>(position, cached.function)
                    {
                        return step;
                    }
                    let receiver = match self.registers.stored_at(position.frame.base() - 1) {
                        Some(Some(Value::Object(this))) => Some(this.clone()),
                        _ => return Step::Slow,
                    };
                    (receiver, None)
                }
            };
            return self.prepare_php_method::<GUARDED>(position, cached.function, receiver, called);
        }
        self.resolve_static_call::<GUARDED>(position, symbols, binding)
    }

    /// [`Self::prepare_static`] in a closure. Out of line, so that the calls
    /// in functions and methods do not pay for it. The record it takes is
    /// one a closure made, which never takes `$this` along.
    #[inline(never)]
    fn prepare_closure_static<const GUARDED: bool>(
        &mut self,
        position: Position,
        symbols: (SymbolId, SymbolId),
        binding: ClassBinding,
    ) -> Step {
        let (_, cache, facts) = self.code.function_parts(position.frame.function);
        let scope = self.static_site_scope(position.frame, facts);
        let known = cache
            .site_position(facts, position.ip)
            .and_then(|at| cache.static_sites_at(at))
            .and_then(|(last, before)| {
                [Some(last), before.map(Cell::get)]
                    .into_iter()
                    .flatten()
                    .find(|site| self.static_site_holds(site, scope))
            });
        let Some(StaticSite { call, .. }) = known else {
            return self.resolve_static_call::<GUARDED>(position, symbols, binding);
        };
        let called = match call.mode {
            StaticCallMode::Static => Some(call.called),
            StaticCallMode::Forward => match self.current_context() {
                Some(context) => context
                    .called_index()
                    .or_else(|| context.called().map(|called| called.index)),
                None => Some(call.called),
            },
            StaticCallMode::Instance => {
                return self.resolve_static_call::<GUARDED>(position, symbols, binding);
            }
        };
        self.enter_with_sends::<GUARDED>(position, call.function, CallKind::Method, None, called)
    }

    /// What the file's record for this call site says to call, if it was
    /// made in the same class scope and, for `static::`, for the same
    /// called class (see [`StaticSite`]).
    #[inline(always)]
    fn known_static_call(&self, position: Position) -> Option<StaticCallCache> {
        let facts = self.code.facts(position.frame.function);
        let cache = self.code.unit_cache(facts);
        let at = cache.site_position(facts, position.ip)?;
        let scope = self.static_site_scope(position.frame, facts);
        let (last, before) = cache.static_sites_at(at)?;
        if last.scope == scope {
            return Some(last.call);
        }
        // Both records describe the same instruction. Only a late-bound
        // call depends on the receiver, even when two classes alternate.
        let late = last.scope & StaticSite::LATE;
        let called = if late != 0 {
            Some(self.method_called_index(position.frame)?)
        } else {
            None
        };
        let holds = |site: StaticSite| {
            site.scope == (scope | late) && called.is_none_or(|class| class == site.call.called)
        };
        if holds(last) {
            return Some(last.call);
        }
        let other = before?.get();
        holds(other).then_some(other.call)
    }

    /// The called class of a non-closure method, without assembling a
    /// context or looking up the class by name. A foreign object leaves
    /// resolution to the ordinary path.
    #[inline(always)]
    fn method_called_index(&self, frame: Frame) -> Option<ClassIndex> {
        if !matches!(frame.kind(), CallKind::Method | CallKind::Constructor) {
            return None;
        }
        if let Some(Some(Value::Object(this))) = self.registers.stored_at(frame.base() - 1) {
            return Some(this.class.as_any().downcast_ref::<Class>()?.index);
        }
        self.stack
            .called(self.stack.depth() - 1)
            .or_else(|| self.code.facts(frame.function).class())
    }

    /// The class scope of `frame`, the running one, as a [`StaticSite`] has
    /// it. `facts` are those of its function.
    #[inline(always)]
    fn static_site_scope(&self, frame: Frame, facts: &FunctionFacts) -> u32 {
        match frame.kind() {
            CallKind::Function => PropSite::NO_SCOPE,
            CallKind::Method | CallKind::Constructor => PropSite::scope_bits(facts.class()),
            CallKind::Closure => {
                PropSite::scope_bits(self.closure_scope(frame)) | StaticSite::IN_CLOSURE
            }
        }
    }

    /// Whether a record of a static call holds here: made in the class
    /// scope `scope` and, for `static::`, for the called class.
    #[inline(always)]
    fn static_site_holds(&self, site: &StaticSite, scope: u32) -> bool {
        site.scope & !StaticSite::LATE == scope
            && (site.scope & StaticSite::LATE == 0
                || self
                    .current_context()
                    .and_then(|context| context.called_index())
                    == Some(site.call.called))
    }

    #[cold]
    #[inline(never)]
    fn resolve_static_call<const GUARDED: bool>(
        &mut self,
        position: Position,
        symbols: (SymbolId, SymbolId),
        binding: ClassBinding,
    ) -> Step {
        use phera_bytecode::name_keys::{key_parent, key_self, key_static};

        let (class_symbol, method_symbol) = symbols;
        let function = position.frame.function;
        let class_key = self.code.unit_symbol_key(function, class_symbol);
        let owned_called: Option<Rc<Class>>;
        let scope = self.caller_scope(position);
        let is_late_static = class_key == key_static();
        let (class_ref, relative): (&Class, bool) = if class_key == key_self() {
            match scope {
                Some(scope) => (scope.as_ref(), true),
                None => return Step::Slow,
            }
        } else if is_late_static {
            let Some(context) = self.current_context() else {
                return Step::Slow;
            };
            owned_called = context.called();
            let Some(called) = owned_called.as_deref() else {
                return Step::Slow;
            };
            (called, true)
        } else if class_key == key_parent() {
            match scope.and_then(|scope| scope.parent.as_ref()) {
                Some(parent) => (parent.as_ref(), true),
                None => return Step::Slow,
            }
        } else if let Some(named) =
            self.code
                .unit_symbol_class(function, class_symbol, self.classes)
        {
            (named.as_ref(), false)
        } else {
            return Step::Slow;
        };
        // Direct calls on a trait emit a deprecation in general lookup.
        if class_ref.kind == phera_bytecode::ClassKind::Trait {
            return Step::Slow;
        }
        let key = self.code.unit_symbol_key(function, method_symbol);
        let table = self.classes.method_table(class_ref);
        let Some(packed) = table.get(key) else {
            let written = &self.code.unit(function).symbols[method_symbol.index()].written;
            if relative || binding != ClassBinding::Explicit {
                return Step::Slow;
            }
            let Some(handler) = self.static_magic(class_ref, written) else {
                return Step::Slow;
            };
            let names = &self.code.cache(function).class_names;
            let Some(written) = names.get(method_symbol.index()).cloned() else {
                return Step::Slow;
            };
            return self.enter_positional_magic(
                position,
                &handler,
                None,
                Some(class_ref.index),
                written,
            );
        };
        if matches!(packed.kind(), MethodKind::Native | MethodKind::Closure)
            && packed.is_static()
            && let Some(extra) = table.extra(packed)
        {
            let Some(context) = self.native_static_context(class_ref, (packed, extra), binding)
            else {
                return Step::Slow;
            };
            return self.prepare_static_native::<GUARDED>(position, context, extra.method.clone());
        }
        if packed.kind() == MethodKind::Enum
            && let Some(extra) = table.extra(packed)
            && let MethodBody::Enum(
                operation @ (crate::classes::enums::EnumMethod::From
                | crate::classes::enums::EnumMethod::TryFrom),
            ) = extra.method.body
        {
            let ready = class_ref
                .enum_info
                .as_ref()
                .and_then(|info| info.backing)
                .filter(|_| !self.enum_cases.needs_backing(class_ref))
                .map(|backing| (class_ref.index, backing));
            return match ready {
                Some((class_index, backing)) => self
                    .try_inline_enum_from::<GUARDED>(position, class_index, backing, operation)
                    .unwrap_or(Step::Slow),
                None => Step::Slow,
            };
        }
        if packed.kind() == MethodKind::Native {
            let Some(extra) = table.extra(packed) else {
                return Step::Slow;
            };
            // The general native window needs the same visibility, receiver
            // and forwarding checks as a direct parent call.
            if Self::shadowed_by_private(self.classes, scope, class_ref, key, packed) {
                return Step::Slow;
            }
            let Some(context) =
                self.direct_static_context((class_ref, scope), (packed, extra), binding)
            else {
                return Step::Slow;
            };
            return self.prepare_static_native::<GUARDED>(position, context, extra.method.clone());
        }
        let Some(target_function) = packed.user_function() else {
            return Step::Slow;
        };
        if packed.is_abstract() {
            return Step::Slow;
        }
        let receiver = if packed.is_static() {
            None
        } else {
            let Some(this) = self.current_context().and_then(|context| context.this()) else {
                return Step::Slow;
            };
            // A named target or a rebound closure can have a different
            // class hierarchy from `$this`.
            if (!relative || position.frame.kind() == CallKind::Closure)
                && !self
                    .classes
                    .for_object(this)
                    .is_some_and(|class| class.derives_from_index(class_ref.index))
            {
                return Step::Slow;
            }
            Some(this.clone())
        };
        if !may_call(packed, scope, self.classes)
            || Self::shadowed_by_private(self.classes, scope, class_ref, key, packed)
        {
            return Step::Slow;
        }
        let class_index = class_ref.index;
        let (_, cache, facts) = self.code.function_parts(function);
        // With `$this`, a named target or a closure bound to another class may
        // only match some receivers of a site.
        if (receiver.is_none() || (relative && position.frame.kind() != CallKind::Closure))
            && let Some(at) = cache.site_position(facts, position.ip)
            && let Some(tag) = StaticSite::tag(at)
        {
            let mode = if receiver.is_some() {
                StaticCallMode::Instance
            } else if !is_late_static && binding == ClassBinding::Forward {
                // A static:: hit already requires the identical called class.
                // Only self:: and parent:: need to forward a different one.
                StaticCallMode::Forward
            } else {
                StaticCallMode::Static
            };
            let late = if is_late_static { StaticSite::LATE } else { 0 };
            let site = StaticSite {
                at: tag,
                scope: self.static_site_scope(position.frame, facts) | late,
                call: StaticCallCache {
                    function: target_function,
                    called: class_index,
                    mode,
                },
            };
            cache.remember_static_site(at, site);
            cache.note_classes(
                self.classes,
                std::iter::once(class_index).chain(scope.map(|scope| scope.index)),
            );
        }
        // A call with `$this` takes its called class from `$this`; only a
        // static call needs it worked out here.
        let called = match (receiver.is_some(), binding) {
            (true, _) => None,
            (false, ClassBinding::Forward) => match self.current_context() {
                Some(context) => context
                    .called_index()
                    .or_else(|| context.called().map(|called| called.index)),
                None => Some(class_index),
            },
            (false, _) => Some(class_index),
        };
        self.prepare_php_method::<GUARDED>(position, target_function, receiver, called)
    }

    /// Public native static methods use the ordinary native call window.
    /// Keep the class used for lookup distinct from the forwarded called class.
    #[inline(never)]
    fn native_static_context(
        &self,
        class: &Class,
        (packed, extra): (PackedMethod, &MethodExtra),
        binding: ClassBinding,
    ) -> Option<crate::classes::MethodContext> {
        let uses_receiver = match extra.method.body {
            MethodBody::Native(entry) => entry.uses_instance_receiver,
            MethodBody::Closure(_) => false,
            _ => return None,
        };
        if !packed.is_static()
            || packed.is_abstract()
            || packed.visibility() != Visibility::Public
            || uses_receiver
        {
            return None;
        }
        let scope = extra.scope.upgrade()?;
        let forwarded = if binding == ClassBinding::Forward {
            self.current_context().and_then(|context| context.called())
        } else {
            None
        };
        Some(crate::classes::MethodContext {
            receiver: None,
            scope,
            called: forwarded.unwrap_or_else(|| self.classes.class(class.index).clone()),
            invocation: crate::classes::Invocation::Method,
        })
    }

    /// Static syntax selects the named method but may borrow the caller's `$this`.
    #[inline(never)]
    fn direct_static_context(
        &self,
        (class, caller_scope): (&Class, Option<&Rc<Class>>),
        (packed, extra): (PackedMethod, &MethodExtra),
        binding: ClassBinding,
    ) -> Option<MethodContext> {
        if packed.is_static()
            || packed.is_abstract()
            || !may_call(packed, caller_scope, self.classes)
        {
            return None;
        }
        let caller = self.current_context()?;
        let receiver = caller.this()?;
        let receiver_class = receiver.class.as_any().downcast_ref::<Class>()?;
        if !receiver_class.derives_from_index(class.index)
            || (self.classes.has_lazy_objects && receiver.lazy().is_some())
        {
            return None;
        }
        Some(MethodContext {
            receiver: Some(receiver.clone()),
            scope: extra.scope.upgrade()?,
            called: match binding {
                ClassBinding::Forward => receiver_class.identity.upgrade()?,
                ClassBinding::Explicit => class.identity.upgrade()?,
            },
            invocation: Invocation::Method,
        })
    }

    /// `StaticCall` (`$class::$method(...)`): handles public static PHP methods
    /// without leaving the interpreter loop or allocating class/method strings.
    #[inline(never)]
    pub(super) fn prepare_dynamic_static<const GUARDED: bool>(
        &mut self,
        position: Position,
        class_reg: Reg,
        method_reg: Reg,
        binding: ClassBinding,
    ) -> Step {
        let base = position.frame.base();
        let operand = self.registers.one(base + method_reg.index());
        let method_bytes = match operand.as_slice() {
            [Some(Value::InternedStr(string))] => string.as_bytes(),
            [Some(Value::String(string))] => string.as_bytes(),
            _ => return Step::Slow,
        };
        let Ok(method_str) = std::str::from_utf8(method_bytes) else {
            return Step::Slow;
        };
        let mut lower_buf = [0u8; 64];
        let method_lower = if !method_str.bytes().any(|b| b.is_ascii_uppercase()) {
            method_str
        } else if let Some(buf) = lower_buf.get_mut(..method_str.len()) {
            buf.copy_from_slice(method_str.as_bytes());
            buf.make_ascii_lowercase();
            let Ok(lower) = std::str::from_utf8(buf) else {
                return Step::Slow;
            };
            lower
        } else {
            return Step::Slow;
        };
        let operand = self.registers.one(base + class_reg.index());
        let class_ref: &Class = match operand.as_slice() {
            [Some(Value::Object(object))] => match object.class.as_any().downcast_ref::<Class>() {
                Some(class) => class,
                None => return Step::Slow,
            },
            [Some(Value::InternedStr(name))] => match self.classes.named(name.as_bytes()) {
                Some(class) => class.as_ref(),
                None => return Step::Slow,
            },
            [Some(Value::String(name))] => match self.classes.named(name.as_bytes()) {
                Some(class) => class.as_ref(),
                None => return Step::Slow,
            },
            _ => return Step::Slow,
        };
        let Some(method) = class_ref.methods.get(method_lower) else {
            if binding != ClassBinding::Explicit || method_str.contains('\0') {
                return Step::Slow;
            }
            let Some(handler) = self.static_magic(class_ref, method_str) else {
                return Step::Slow;
            };
            let called = Some(class_ref.index);
            let operand = self.registers.stored_at(base + method_reg.index());
            let Some(Some(written)) = operand.cloned() else {
                return Step::Slow;
            };
            return self.enter_positional_magic(position, &handler, None, called, written);
        };
        if let MethodBody::Enum(
            operation @ (crate::classes::enums::EnumMethod::From
            | crate::classes::enums::EnumMethod::TryFrom),
        ) = method.body
        {
            let ready = class_ref
                .enum_info
                .as_ref()
                .and_then(|info| info.backing)
                .filter(|_| !self.enum_cases.needs_backing(class_ref))
                .map(|backing| (class_ref.index, backing));
            return match ready {
                Some((class_index, backing)) => self
                    .try_inline_enum_from::<GUARDED>(position, class_index, backing, operation)
                    .unwrap_or(Step::Slow),
                None => Step::Slow,
            };
        }
        if !method.is_static
            || method.is_abstract
            || (method.visibility != Visibility::Public
                && !(method.visibility == Visibility::Private
                    && self.caller_scope(position).is_some_and(|scope| {
                        scope.name == method.declaring && class_ref.derives_from_index(scope.index)
                    })))
        {
            return Step::Slow;
        }
        let MethodBody::User(callee) = method.body else {
            return Step::Slow;
        };
        let scope = self.caller_scope(position);
        if scope.is_some_and(|scope| {
            scope
                .methods
                .get(method_lower)
                .is_some_and(|m| m.visibility == Visibility::Private && !Rc::ptr_eq(m, method))
        }) {
            return Step::Slow;
        }
        let called = match (binding, self.current_context()) {
            (ClassBinding::Forward, Some(context)) => context
                .called_index()
                .or_else(|| context.called().map(|called| called.index)),
            _ => Some(class_ref.index),
        };
        self.prepare_php_method::<GUARDED>(position, callee, None, called)
    }

    /// Execute `Enum::from($x)` / `Enum::tryFrom($x)` directly inside the loop
    /// when the backed enum is already validated, the next instruction sends a
    /// single plain backing argument, and the instruction after is `Call`.
    fn try_inline_enum_from<const GUARDED: bool>(
        &mut self,
        position: Position,
        class_index: ClassIndex,
        backing: phera_bytecode::EnumBacking,
        operation: crate::classes::enums::EnumMethod,
    ) -> Option<Step> {
        use phera_bytecode::EnumBacking;
        use phera_value::ArrayKey;
        let instructions = self.code.instructions(position.frame.function);
        let send = *instructions.get(position.ip)?;
        let Instruction::Call { dst, .. } = *instructions.get(position.ip + 1)? else {
            return None;
        };
        let base = position.frame.base();
        let (key, clear_src) = match send {
            Instruction::SendValue { src, .. }
            | Instruction::SendLocal { local: src }
            | Instruction::SendTake { src, .. } => {
                let take = matches!(send, Instruction::SendTake { .. });
                let operand = self.registers.one(base + src.index());
                let [Some(value)] = operand.as_slice() else {
                    return None;
                };
                if value.is_reference() {
                    return None;
                }
                let key = match (backing, value) {
                    (EnumBacking::Int, Value::Int(number)) => ArrayKey::Int(*number),
                    (EnumBacking::String, Value::InternedStr(string)) => ArrayKey::Interned(string),
                    (EnumBacking::String, Value::String(string)) => {
                        ArrayKey::String(string.clone())
                    }
                    _ => return None,
                };
                (key, take.then_some(src))
            }
            Instruction::SendConst { constant } => {
                let literal = self
                    .code
                    .cache(position.frame.function)
                    .constants
                    .get(constant.index())?;
                let key = match (backing, literal) {
                    (EnumBacking::Int, Value::Int(number)) => ArrayKey::Int(*number),
                    (EnumBacking::String, Value::InternedStr(string)) => ArrayKey::Interned(string),
                    (EnumBacking::String, Value::String(string)) => {
                        ArrayKey::String(string.clone())
                    }
                    _ => return None,
                };
                (key, None)
            }
            _ => return None,
        };
        let result = match self.enum_cases.backed_case(class_index, &key) {
            Some(case) => case,
            None if matches!(operation, crate::classes::enums::EnumMethod::TryFrom) => Value::Null,
            None => return None,
        };
        if self.registers.one(base + dst.index()).as_slice().is_empty() {
            return None;
        }
        if let Some(src) = clear_src {
            drop(self.registers.take_defined(base + src.index()));
        }
        let slots = &mut self.registers.tail_mut(base);
        match crate::fast::store::<GUARDED, _>(slots, dst, result) {
            crate::fast::ScalarStep::Complete | crate::fast::ScalarStep::Released => {
                Some(Step::Done(position.ip + 2))
            }
            crate::fast::ScalarStep::Fallback => None,
        }
    }

    /// Fast-path a 0-arg leaf constant/null call (`return 1;`, `return;`)
    /// directly after `InitStaticCall`/`InitMethodCall` when followed by `Call`.
    #[inline(always)]
    fn try_leaf_zero_arg_call<const GUARDED: bool>(
        &mut self,
        position: Position,
        function: FunctionIndex,
    ) -> Option<Step> {
        let facts = self.code.facts(function);
        if facts.shape != FunctionShape::Plain
            || facts.required != 0
            || self.stack.depth() >= self.frame_limit
            || !self.may_skip_frame::<GUARDED>()
        {
            return None;
        }
        let value = match facts.leaf {
            FunctionLeaf::ReturnInt(value)
                if facts
                    .return_mask
                    .is_none_or(|mask| mask.intersects(TypeMask::INT)) =>
            {
                Value::Int(i64::from(value))
            }
            FunctionLeaf::ReturnNull
            | FunctionLeaf::ReturnExplicitNull
            | FunctionLeaf::ReturnBool(_)
            | FunctionLeaf::ReturnConst(_) => {
                let constants = &self.code.cache(function).constants;
                LeafLiteral::of(facts, constants)?.value(constants)?
            }
            _ => return None,
        };
        let Some(Instruction::Call { dst, .. }) = self
            .code
            .instructions(position.frame.function)
            .get(position.ip)
        else {
            return None;
        };
        self.registers
            .put_fast(position.frame.base() + dst.index(), value);
        self.code.record_hot_if_enabled(function);
        if self.no_destructor_waits::<GUARDED>() && self.spend_work() {
            self.publish(position.ip + 1);
            return Some(Step::Yield);
        }
        Some(Step::Done(position.ip + 1))
    }

    /// Record a PHP method call with `$this` in the window's first register,
    /// or enter immediately when the next instruction is a 0-argument `Call`.
    /// Static calls supply `called` for late static binding.
    #[inline(always)]
    pub(super) fn prepare_php_method<const GUARDED: bool>(
        &mut self,
        position: Position,
        function: FunctionIndex,
        receiver: Option<Shared<Object>>,
        called: Option<ClassIndex>,
    ) -> Step {
        let code = self.code;
        let facts = code.facts(function);
        if receiver.is_none() && self.may_skip_frame::<GUARDED>() {
            let step = match facts.leaf {
                FunctionLeaf::ReturnNonNullPath(_) | FunctionLeaf::ReturnNonObjectParam => {
                    self.call_static_leaf::<GUARDED>(position, function, called)
                }
                _ if facts.required == 0 => {
                    self.try_leaf_zero_arg_call::<GUARDED>(position, function)
                }
                _ => None,
            };
            if let Some(step) = step {
                return step;
            }
        }
        let this = receiver.map(Value::Object);
        let has_this = this.is_some();
        if facts.shape == FunctionShape::Plain
            && facts.required == 0
            && self.stack.depth() < self.frame_limit
            && let Some(Instruction::Call { dst, .. }) = self
                .code
                .instructions(position.frame.function)
                .get(position.ip)
        {
            let destination = *dst;
            let start = self.registers.len();
            let first = start + CallKind::Method.prefix();
            let window = (facts.registers.max(facts.parameters) as usize).max(1);
            self.registers.grow_to(first + window);
            if let Some(value) = this {
                self.registers.put_empty(start, value);
            }
            self.publish(position.ip + 1);
            let mut frame = Frame::of_kind(function, CallKind::Method, first, Some(destination))
                .with_fast_return(facts.is_fast_return());
            if facts.parameters > 0 {
                frame = frame.with_passed(0);
            }
            self.stack.push(frame);
            if !has_this
                && let Some(called) = called
                && Some(called) != facts.class()
            {
                self.stack.set_called(called);
            }
            if self.spend_work() {
                return Step::Yield;
            }
            return Step::Switched(0);
        }
        self.enter_with_sends::<GUARDED>(position, function, CallKind::Method, this, called)
    }

    /// The class scope of the running frame (`self::`), if it has one.
    pub(super) fn running_scope(&self) -> Option<&Rc<Class>> {
        self.current_context().and_then(|context| context.scope())
    }

    /// The window of the running frame, if it is a method or closure.
    pub(super) fn current_context(&self) -> Option<WindowContext<'_>> {
        let frame = self.stack.current()?;
        if frame.kind() == CallKind::Function {
            return None;
        }
        Some(WindowContext {
            kind: frame.kind(),
            function: frame.function,
            base: frame.base(),
            called: self.stack.called(self.stack.depth() - 1),
            code: self.code,
            registers: self.registers,
            classes: self.classes,
        })
    }

    /// Whether the class scope has a different, private method of this
    /// name, which a call from inside that class reaches instead of the
    /// method `packed` found in `class`. Only an object of a class that
    /// extends the scope has that private method at all:
    ///
    /// ```php
    /// class Localized {
    ///     private function find($id) { return $this->catalogue->find($id); }
    /// }   // calls the catalogue's own find(), whatever it is
    /// ```
    #[inline(always)]
    fn shadowed_by_private(
        classes: &ClassTable,
        scope: Option<&Rc<Class>>,
        class: &Class,
        key: NameKey,
        packed: PackedMethod,
    ) -> bool {
        scope.is_some_and(|scope| {
            classes
                .method_table(scope)
                .private(key)
                .is_some_and(|private_method| private_method.declaring != packed.declaring)
                && class.derives_from_index(scope.index)
        })
    }
}

/// Whether a frame with this class scope may call the method without the
/// general visibility check: it is public; or private and called from
/// inside the class that declares it; or protected and called from the
/// declaring class, one of its parents or one of its descendants. PHP
/// allows a protected call in a few more cases (through the method's
/// prototype); those take the general path, which applies every rule.
#[inline(always)]
fn may_call(packed: PackedMethod, scope: Option<&Rc<Class>>, classes: &ClassTable) -> bool {
    match packed.visibility() {
        Visibility::Public => true,
        Visibility::Private => {
            packed.declaring.is_valid()
                && scope.is_some_and(|scope| scope.index == packed.declaring)
        }
        Visibility::Protected => {
            packed.declaring.is_valid()
                && scope.is_some_and(|scope| scope.is_related_to(classes.class(packed.declaring)))
        }
    }
}

/// A found non-PHP method held by value: its packed descriptor and side metadata.
type FoundParts = (PackedMethod, MethodExtra);

/// The register slot of method site `site`'s receiver: its register, or
/// for a site on `$this` the frame's `$this` (none in a function's frame).
/// Computed branchlessly on `site.this` so alternating `$obj->m()` and
/// `$this->m()` calls at `CallMethod` do not mispredict.
#[inline(always)]
pub(super) fn site_receiver(position: Position, site: &MethodSite) -> Option<usize> {
    let base = position.frame.base();
    let invalid = site.this & (matches!(position.frame.kind(), CallKind::Function) | (base == 0));
    if invalid {
        return None;
    }
    let offset = if site.this {
        usize::MAX
    } else {
        site.receiver.index()
    };
    Some(base.wrapping_add(offset))
}

/// The class scope of `frame`, which is no closure's.
#[inline(always)]
fn code_scope(frame: Frame, facts: &FunctionFacts) -> Option<ClassIndex> {
    match frame.kind() {
        CallKind::Function => None,
        _ => facts.class(),
    }
}

/// Where the written-out sends of method site `site` start: after its
/// `InitMethodCall`, which follows `CallMethod` and, for a site on
/// `$this`, the `FetchThis` that fills the receiver.
#[inline(always)]
fn general_sends(position: Position, site: &MethodSite) -> usize {
    position.ip + 1 + usize::from(site.this)
}
