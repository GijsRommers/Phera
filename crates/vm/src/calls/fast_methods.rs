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

use std::rc::Rc;

use phera_bytecode::{
    ClassBinding, Instruction, MethodSite, MethodSiteId, NameId, Reg, Step as PathStep, SymbolId,
    TypeMask, Visibility,
};
use phera_value::{Object, SlotRead, Value};

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::native_signature::direct_site;
use crate::calls::php_windows::push_php_call;
use crate::calls::prepared_call::CallKind;
use crate::calls::window_context::WindowContext;
use crate::classes::method_table::{MethodExtra, MethodKind, PackedMethod};
use crate::classes::{Class, ClassIndex, ClassTable, Invocation, MethodBody, MethodContext};
use crate::code_table::{FunctionIndex, FunctionShape, NameKey};
use crate::function_facts::FunctionLeaf;
use crate::unit_caches::{
    LeafLiteral, PropSite, SiteOutcome, SiteRecord, StaticCallCache, StaticCallMode, StaticSite,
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
        let [Some(receiver)] = self.registers.window(base + receiver.index(), 1) else {
            return Step::Slow;
        };
        let Ok(receiver) = receiver.try_deref() else {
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
        let [Some(name)] = self.registers.window(base + method.index(), 1) else {
            return Step::Slow;
        };
        let Ok(name_value) = name.try_deref() else {
            return Step::Slow;
        };
        let Some(name) = name_value
            .as_str_bytes()
            .and_then(|bytes| std::str::from_utf8(bytes).ok())
        else {
            return Step::Slow;
        };
        let mut buffer = [0; 64];
        let Some(lower) = crate::class_member_queries::lowercase_method(name, &mut buffer) else {
            return Step::Slow;
        };
        let scope = self.caller_scope(position).map(Rc::as_ref);
        let Some(method) = crate::classes::method_lookup::instance_method(class, lower, scope)
        else {
            let Some(handler) = class.magic.as_ref().and_then(|magic| magic.call.as_ref()) else {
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
        self.prepare_php_method::<GUARDED>(position, function, this, called)
    }

    /// `InitMethodCall` of a public instance method written in PHP: reserve
    /// the method's window with the receiver in its first register.
    #[inline(never)]
    pub(super) fn prepare_method<const GUARDED: bool>(
        &mut self,
        position: Position,
        receiver: Reg,
        name: NameId,
    ) -> Step {
        let slot = position.frame.base() + receiver.index();
        let object = match self.registers.window(slot, 1) {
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
                    || self.shadowed_by_private(scope, key, packed)
                {
                    return Step::Slow;
                }
                let receiver = Some(object.clone());
                self.prepare_php_method::<GUARDED>(position, function, receiver, None)
            }
            // `Closure::__invoke` and the methods of a generator have their
            // own preparation in the VM.
            MethodKind::Native => self.prepare_method_native(position, slot, packed, key),
            _ => Step::Slow,
        }
    }

    #[inline(never)]
    fn prepare_method_native(
        &mut self,
        position: Position,
        slot: usize,
        packed: PackedMethod,
        key: NameKey,
    ) -> Step {
        let object = match self.registers.window(slot, 1) {
            [Some(Value::Object(object))] => object,
            _ => return Step::Slow,
        };
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return Step::Slow;
        };
        if class.name == "Closure" || class.name == "Generator" {
            return Step::Slow;
        }
        let table = self.classes.method_table(class);
        let Some(extra) = table.extra(packed) else {
            return Step::Slow;
        };
        let MethodBody::Native(entry) = extra.method.body else {
            return Step::Slow;
        };
        // A getter with no parameters whose call comes next runs here.
        if entry.direct.is_some()
            && entry.params.is_empty()
            && let Some((destination, value)) =
                self.run_direct_getter(position, object, (packed, extra, key))
        {
            self.registers
                .put(position.frame.base() + destination.index(), value);
            return Step::Done(position.ip + 1);
        }
        let Some((context, method)) =
            self.native_class_method((object, class), (packed, extra), key)
        else {
            return Step::Slow;
        };
        match entry.direct {
            Some(_) => self.prepare_direct_method(position, context, method, entry),
            None => self.prepare_native_method(position, context, method),
        }
    }

    /// `CallMethod`: what method site `site` found for the receiver's class
    /// the last time (its record) or else finds now. Kept out of `Machine::run`
    /// so `Machine::run` stays register-lean while `call_method` uses its own
    /// registers with `Machine`'s 1-entry inline method-site cache and
    /// `SiteOutcome::EnterPlain` (with inline `param0_mask` for 1-arg typed
    /// and untyped methods).
    #[inline(never)]
    pub(crate) fn call_method<const GUARDED: bool>(
        &mut self,
        position: Position,
        site_id: MethodSiteId,
        destination: Reg,
        work: &mut usize,
    ) -> Step {
        let tables = self.method_sites_of(position.frame.function);
        let scope_index = self.caller_scope_index(position);
        let (method_sites, site_arguments, site_records) =
            (tables.sites, tables.arguments, tables.records);
        let Some(site) = method_sites.get(site_id.index()) else {
            return Step::Slow;
        };
        let base = position.frame.base();
        let Some(receiver) = site_receiver(position, site) else {
            return Step::Done(position.ip);
        };
        let Some(Some(Value::Object(object))) = self.registers.slot_at(receiver) else {
            return Step::Done(position.ip);
        };
        let address = SiteRecord::address(&object.class);
        let mut resolved = None;
        if let Some(record) = site_records.get(site_id.index()) {
            let mut cached = record.get();
            if cached.class != 0 && (cached.class != address || cached.scope != scope_index) {
                let (_, cache, facts) = self.code.function_parts(position.frame.function);
                if let Some(other) = cache.alternate_record(facts, site_id) {
                    cached = other;
                }
            }
            if cached.class == address && cached.scope == scope_index {
                resolved = Some(cached.outcome);
                let slow_enter_function = match cached.outcome {
                    SiteOutcome::Vm => return Step::Slow,
                    SiteOutcome::PropGetter {
                        function,
                        slot,
                        return_mask,
                        parameters,
                        flags,
                    } => {
                        if !GUARDED
                            && site.arguments == 0
                            && parameters == 0
                            && self.stack.depth() < self.frame_limit
                            && !(self.classes.has_lazy_objects && object.lazy().is_some())
                        {
                            let untyped = (flags & SiteOutcome::LEAF_UNTYPED_RETURN) != 0;
                            let dst_idx = base + destination.index();
                            if flags & SiteOutcome::LEAF_CONSUMER != 0 {
                                if let Some(value) =
                                    Self::consumed_property(object, slot, untyped, return_mask)
                                {
                                    if site.receiver_taken {
                                        drop(self.registers.take_defined(receiver));
                                    }
                                    self.work = *work;
                                    let step = self.finish_leaf(
                                        Position {
                                            ip: site.after.index(),
                                            ..position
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
                                    SlotRead::Int(integer)
                                        if untyped || return_mask.intersects(TypeMask::INT) =>
                                    {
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
                                        match self.registers.slot_mut_at(dst_idx) {
                                            Some(Some(Value::Float(target))) => *target = float,
                                            Some(slot @ None) => *slot = Some(Value::Float(float)),
                                            _ => self
                                                .registers
                                                .put_fast(dst_idx, Value::Float(float)),
                                        }
                                        true
                                    }
                                    SlotRead::Value(value)
                                        if untyped
                                            || return_mask
                                                .intersects(crate::types::own_type(&value)) =>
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
                        Some(function)
                    }
                    SiteOutcome::BinaryProperties {
                        function,
                        left,
                        right,
                        op,
                    } => {
                        if !GUARDED
                            && self.stack.depth() < self.frame_limit
                            && let Some(value) =
                                self.binary_properties(object, function, left, right, op)
                        {
                            if site.receiver_taken {
                                drop(self.registers.take_defined(receiver));
                            }
                            self.work = *work;
                            let step = self.finish_leaf(
                                Position {
                                    ip: site.after.index(),
                                    ..position
                                },
                                destination,
                                value,
                                function,
                            );
                            *work = self.work;
                            return step;
                        }
                        Some(function)
                    }
                    SiteOutcome::IssetElement {
                        function,
                        slot,
                        key,
                        accepts,
                    } => {
                        if !GUARDED
                            && self.stack.depth() < self.frame_limit
                            && let Some(result) =
                                self.isset_element(position, object, slot, key, accepts)
                        {
                            if site.receiver_taken {
                                drop(self.registers.take_defined(receiver));
                            }
                            self.work = *work;
                            let step = self.finish_leaf(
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
                        Some(function)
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
                            (site_arguments, site),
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
                        if !GUARDED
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
                            *work += 1;
                            if *work >= crate::calls::execution_loop::YIELD_AFTER_STEPS {
                                *work = 0;
                                self.publish(site.after.index());
                                return Step::Yield;
                            }
                            return Step::Done(site.after.index());
                        }
                        Some(function)
                    }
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
                        self.registers.put_fast(base + destination.index(), value);
                        return Step::Done(site.after.index());
                    }
                    SiteOutcome::Direct(handler, masks) => {
                        return self.call_site_direct(
                            position,
                            (site_arguments, site),
                            (handler, &masks),
                            destination,
                        );
                    }
                    SiteOutcome::EnterPlain {
                        function,
                        registers,
                        param0_mask,
                        parameters,
                        required,
                        flags,
                    } => {
                        let count = site.arguments as usize;
                        let fast_return = flags & SiteOutcome::PLAIN_FAST_RETURN != 0;
                        if count >= required as usize
                            && count <= parameters as usize
                            && self.stack.depth() < self.frame_limit
                        {
                            let arg0 = if count == 0 {
                                Some(None)
                            } else if count == 1
                                && (flags & SiteOutcome::PLAIN_VALUES_ONLY) != 0
                                && let Some(&argument) =
                                    site_arguments.get(site.first_argument as usize)
                            {
                                let arg_slot = base + argument.register().index();
                                match self.registers.slot_at(arg_slot) {
                                    Some(Some(Value::Int(integer)))
                                        if (flags & SiteOutcome::PLAIN_UNTYPED) != 0
                                            || param0_mask.intersects(TypeMask::INT) =>
                                    {
                                        Some(Some(Value::Int(*integer)))
                                    }
                                    Some(Some(Value::Float(float)))
                                        if (flags & SiteOutcome::PLAIN_UNTYPED) != 0
                                            || param0_mask.intersects(TypeMask::FLOAT) =>
                                    {
                                        Some(Some(Value::Float(*float)))
                                    }
                                    Some(Some(value))
                                        if !value.is_reference()
                                            && ((flags & SiteOutcome::PLAIN_UNTYPED) != 0
                                                || param0_mask
                                                    .intersects(crate::types::own_type(value))) =>
                                    {
                                        Some(Some(crate::fast::duplicate(value)))
                                    }
                                    _ => None,
                                }
                            } else {
                                None
                            };
                            if let Some(arg0) = arg0 {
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
                                    object.clone()
                                };
                                let start = self.registers.len();
                                let first = start + CallKind::Method.prefix();
                                let window = (registers.max(u16::from(parameters)) as usize).max(1);
                                self.registers.grow_to(first + window);
                                self.registers.put_empty(start, Value::Object(object));
                                if let Some(arg_value) = arg0 {
                                    self.registers.put_empty(first, arg_value);
                                }
                                self.publish(site.after.index());
                                let mut frame = Frame::of_kind(
                                    function,
                                    CallKind::Method,
                                    first,
                                    Some(destination),
                                )
                                .with_fast_return(fast_return);
                                if count < parameters as usize {
                                    frame = frame.with_passed(count);
                                }
                                self.stack.push(frame);
                                *work += 1;
                                if *work >= crate::calls::execution_loop::YIELD_AFTER_STEPS {
                                    *work = 0;
                                    return Step::Yield;
                                }
                                return Step::Switched(Position { frame, ip: 0 });
                            }
                        }
                        Some(function)
                    }
                    _ => None,
                };
                if let Some(function) = slow_enter_function {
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
                    return step;
                }
            }
        }
        self.work = *work;
        let step = self.call_method_slow::<GUARDED>(position, site_id, destination, resolved);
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
        let key = self.array_key_ref(position, key)?;
        let ty = match key {
            super::fast_property_elements::FastKey::Int(_) => TypeMask::INT,
            _ => TypeMask::STRING,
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
        position: Position,
        site: &MethodSite,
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
        let key = self
            .code
            .function(position.frame.function)
            .site_arguments
            .get(site.first_argument as usize)?
            .register();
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
        (site_arguments, site): (&[phera_bytecode::SiteArgument], &MethodSite),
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
        if !GUARDED
            && site.arguments == 1
            && parameters == 1
            && self.stack.depth() < self.frame_limit
            && let Some(Some(Value::Object(object))) = self.registers.slot_at(receiver)
            && !(self.classes.has_lazy_objects && object.lazy().is_some())
            && let Some(&argument) = site_arguments.get(site.first_argument as usize)
        {
            let arg_slot = base + argument.register().index();
            let untyped_p0 = (flags & SiteOutcome::LEAF_UNTYPED_PARAM0) != 0;
            let untyped_ret = (flags & SiteOutcome::LEAF_UNTYPED_RETURN) != 0;
            let leaf_val = match self.registers.slot_at(arg_slot) {
                Some(Some(Value::Int(integer)))
                    if (untyped_p0 || param0_mask.intersects(TypeMask::INT))
                        && (untyped_ret || return_mask.intersects(TypeMask::INT)) =>
                {
                    Some(Value::Int(*integer))
                }
                Some(Some(Value::Float(float)))
                    if (untyped_p0 || param0_mask.intersects(TypeMask::FLOAT))
                        && (untyped_ret || return_mask.intersects(TypeMask::FLOAT)) =>
                {
                    Some(Value::Float(*float))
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
        (site_arguments, site): (&[phera_bytecode::SiteArgument], &MethodSite),
        (receiver, destination): (usize, Reg),
        (function, literal): (FunctionIndex, LeafLiteral),
    ) -> Step {
        if !GUARDED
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

    #[inline(never)]
    fn call_method_slow_enter(
        &mut self,
        position: Position,
        site_arguments: &[phera_bytecode::SiteArgument],
        site: &MethodSite,
        receiver: usize,
        function: FunctionIndex,
        destination: Reg,
    ) -> Step {
        let take = site.receiver_taken && site_arguments.get(site.argument_range()).is_some();
        let object = match take {
            true => match self.registers.take_defined(receiver) {
                Some(Value::Object(object)) => object,
                other => {
                    if let Some(value) = other {
                        self.registers.put(receiver, value);
                    }
                    return Step::Done(position.ip);
                }
            },
            false => match self.registers.window(receiver, 1) {
                [Some(Value::Object(object))] => object.clone(),
                _ => return Step::Done(position.ip),
            },
        };
        self.enter_site_method(
            position,
            (site_arguments, site),
            function,
            object,
            destination,
        )
    }

    /// A site whose record is for another class or scope (resolved again
    /// here), or one the loop above does not take: a
    /// [`SiteOutcome::LeafLiteral`] has no arm there, because one more arm
    /// made `call_method` save more registers on every call it enters.
    #[cold]
    #[inline(never)]
    fn call_method_slow<const GUARDED: bool>(
        &mut self,
        position: Position,
        site_id: MethodSiteId,
        destination: Reg,
        resolved: Option<SiteOutcome>,
    ) -> Step {
        let code = self.code;
        let (body, cache, facts) = code.function_parts(position.frame.function);
        let Some(site) = body.method_sites.get(site_id.index()) else {
            return Step::Slow;
        };
        let Some(receiver) = site_receiver(position, site) else {
            return Step::Done(position.ip);
        };
        let object = match self.registers.window(receiver, 1) {
            [Some(Value::Object(object))] => object,
            _ => return Step::Done(position.ip),
        };
        let outcome = if let Some(outcome) = resolved {
            outcome
        } else {
            let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
                return Step::Done(position.ip);
            };
            let outcome = self.resolve_site(position, site, class);
            if let Some(record) = cache.site_record(facts, body.method_sites.len(), site_id) {
                let previous = record.get();
                if previous.class != 0 {
                    cache.remember_alternate(facts, site_id, previous);
                }
                record.set(SiteRecord {
                    class: SiteRecord::address(&object.class),
                    scope: self.caller_scope_index(position),
                    outcome,
                });
            }
            outcome
        };
        match outcome {
            SiteOutcome::Vm => Step::Slow,
            SiteOutcome::LeafLiteral { function, literal } => self.call_leaf_literal::<GUARDED>(
                position,
                (&body.site_arguments, site),
                (receiver, destination),
                (function, literal),
            ),
            SiteOutcome::EnterPlain { function, .. }
            | SiteOutcome::PropGetter { function, .. }
            | SiteOutcome::BinaryProperties { function, .. }
            | SiteOutcome::IssetElement { function, .. }
            | SiteOutcome::LeafParam { function, .. }
            | SiteOutcome::LeafInt { function, .. }
            | SiteOutcome::Enter(function) => {
                let take =
                    site.receiver_taken && body.site_arguments.get(site.argument_range()).is_some();
                let object = match take {
                    true => match self.registers.take_defined(receiver) {
                        Some(Value::Object(object)) => object,
                        other => {
                            if let Some(value) = other {
                                self.registers.put(receiver, value);
                            }
                            return Step::Done(position.ip);
                        }
                    },
                    false => object.clone(),
                };
                self.enter_site_method(
                    position,
                    (&body.site_arguments, site),
                    function,
                    object,
                    destination,
                )
            }
            SiteOutcome::MagicCall(function) => {
                self.enter_site_magic_call(position, (body, site), function, receiver, destination)
            }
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
                (&body.site_arguments, site),
                (handler, &masks),
                destination,
            ),
            SiteOutcome::Native if !site.receiver_taken => {
                let object = object.clone();
                self.call_site_native(position, (body, site), &object, destination)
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
                let step = self.call_site_native(position, (body, site), &object, destination);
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
        let scope = self.classes.class(self.code.facts(function).class()?);
        let key = self.code.unit_symbol_key(function, class);
        let target = if key == phera_bytecode::name_keys::key_parent() {
            scope.parent.as_deref()?
        } else if key == phera_bytecode::name_keys::key_self() {
            scope.as_ref()
        } else {
            return None;
        };
        let methods = self.classes.method_table(target);
        let packed = methods.get(self.code.unit_symbol_key(function, method))?;
        if packed.visibility() != Visibility::Public || packed.is_static() || packed.is_abstract() {
            return None;
        }
        let MethodBody::Native(entry) = methods.extra(packed)?.method.body else {
            return None;
        };
        if !entry.direct_reads_only || entry.preparation.is_some() {
            return None;
        }
        Some(entry)
    }

    /// Resolve both reads in the declaring scope. A hook, dynamic lookup
    /// or missing slot leaves the entire method to ordinary frame entry.
    #[cold]
    fn binary_property_site(&self, function: FunctionIndex, class: &Class) -> Option<SiteOutcome> {
        use Instruction as I;
        let [
            I::FetchProp {
                dst: a,
                path: first,
                mode: phera_bytecode::FetchMode::Read,
                is_this: true,
                ..
            },
            I::FetchProp {
                dst: b,
                path: second,
                mode: phera_bytecode::FetchMode::Read,
                is_this: true,
                ..
            },
            I::Binary { op, dst, lhs, rhs },
            I::Return { src },
            I::ReturnNull,
        ] = self.code.instructions(function)
        else {
            return None;
        };
        let body = self.code.function(function);
        let table = class.property_table();
        if body.returns_reference
            || table.has_native_props()
            || a == b
            || a != lhs
            || b != rhs
            || dst != src
        {
            return None;
        }
        let scope = self.code.facts(function).class();
        let slot = |path: phera_bytecode::PathId| {
            let path = body.paths.get(path.index())?;
            let [PathStep::Property(name)] = path.steps.as_slice() else {
                return None;
            };
            let property = table.resolve(self.code.unit_prop_key(function, *name), scope)?;
            if !property.visible_to(scope, self.classes) || !property.is_plain_readable() {
                return None;
            }
            u16::try_from(property.slot()).ok()
        };
        Some(SiteOutcome::BinaryProperties {
            function,
            left: slot(*first)?,
            right: slot(*second)?,
            op: *op,
        })
    }

    #[inline(never)]
    fn binary_properties(
        &self,
        object: &Object,
        function: FunctionIndex,
        left: u16,
        right: u16,
        op: phera_bytecode::BinaryOp,
    ) -> Option<Value> {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let read = |slot: u16| match object.read_slot_fast(usize::from(slot)) {
            SlotRead::Int(n) => Some(Value::Int(n)),
            SlotRead::Float(f) => Some(Value::Float(f)),
            _ => None,
        };
        super::fast_leaf::evaluate_binary(
            op,
            self.code.facts(function).return_mask,
            &read(left)?,
            &read(right)?,
        )
    }

    /// What method site `site` does for a receiver of class `class`: the
    /// method found by name, and whether the site's scope may call it. It
    /// depends on nothing else, so the site records it.
    #[cold]
    #[inline(never)]
    fn resolve_site(&self, position: Position, site: &MethodSite, class: &Class) -> SiteOutcome {
        let key = self
            .code
            .unit_name_key(position.frame.function, site.method);
        let table = self.classes.method_table(class);
        let Some(packed) = table.get(key) else {
            return self.resolve_magic_call_site(position, key, class);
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
                    && !self.shadowed_by_private(scope, key, packed)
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
                        if site.arguments == 0
                            && callee_facts.parameters == 0
                            && let Some(outcome) = self.binary_property_site(function, class)
                        {
                            return outcome;
                        }
                        match callee_facts.leaf {
                            FunctionLeaf::ReturnIsset(path) => {
                                if let Some(outcome) =
                                    self.isset_element_site(position, site, function, class, path)
                                {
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
                                if !table.has_native_props()
                                    && let Some(path_body) = callee_body.paths.get(path.index())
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
                        let mut flags = 0u8;
                        if callee_facts.typed_parameters() == 0 {
                            flags |= SiteOutcome::PLAIN_UNTYPED;
                        }
                        if callee_facts.takes_values_only() {
                            flags |= SiteOutcome::PLAIN_VALUES_ONLY;
                        }
                        if callee_facts.is_fast_return() {
                            flags |= SiteOutcome::PLAIN_FAST_RETURN;
                        }
                        let param0_mask = if callee_facts.is_typed(0) {
                            self.code
                                .parameter_masks(function)
                                .first()
                                .copied()
                                .unwrap_or(TypeMask(0))
                        } else {
                            TypeMask::MIXED
                        };
                        SiteOutcome::EnterPlain {
                            function,
                            registers: callee_facts.registers,
                            param0_mask,
                            parameters: callee_facts.parameters as u8,
                            required: callee_facts.required as u8,
                            flags,
                        }
                    } else {
                        SiteOutcome::Enter(function)
                    }
                } else {
                    SiteOutcome::Vm
                }
            }
            // `Closure::__invoke` and the methods of a generator have their
            // own preparation in the VM.
            MethodKind::Native if class.name == "Closure" || class.name == "Generator" => {
                SiteOutcome::Vm
            }
            MethodKind::Native => {
                let Some(extra) = table.extra(packed) else {
                    return SiteOutcome::Vm;
                };
                let MethodBody::Native(entry) = extra.method.body else {
                    return SiteOutcome::Vm;
                };
                // A getter, as `run_direct_getter` takes it for `InitMethodCall`.
                if site.arguments == 0
                    && entry.params.is_empty()
                    && packed.visibility() == Visibility::Public
                    && !self.shadowed_by_private(self.caller_scope(position), key, packed)
                    && let Some(getter) = entry.direct
                {
                    return SiteOutcome::Getter(getter);
                }
                // A direct handler with arguments, as `call_site_direct` runs it.
                if packed.visibility() == Visibility::Public
                    && !self.shadowed_by_private(self.caller_scope(position), key, packed)
                    && let Some((handler, masks)) = direct_site(entry, site.arguments as usize)
                {
                    return SiteOutcome::Direct(handler, masks);
                }
                SiteOutcome::Native
            }
            _ => SiteOutcome::Vm,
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
        (body, site): (&phera_bytecode::Function, &MethodSite),
        object: &Rc<Object>,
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
        let Some(arguments) = body.site_arguments.get(site.argument_range()) else {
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
            let accepted = match self.registers.window(base + argument.register().index(), 1) {
                [Some(value)] => self.other_accepts(call.callee, index, &value.deref()),
                _ => false,
            };
            if !accepted {
                return Step::Done(sends.ip);
            }
        }
        // All passed: each goes where `send` would put it, by value.
        for (index, argument) in arguments.iter().enumerate() {
            let value = match self.registers.window(base + argument.register().index(), 1) {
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
        match self.enter_prepared::<true>(after, destination) {
            Step::Slow => Step::Done(after.ip - 1),
            step => step,
        }
    }

    /// Enter the PHP method `function` of method site `site` with `object`
    /// as `$this`: plain in shape, with arguments that are defined, not
    /// references, passed by value and accepted by their types. Otherwise
    /// the call becomes the prepared call the following `InitMethodCall`
    /// makes, and the sends after it run next.
    #[inline(always)]
    fn enter_site_method(
        &mut self,
        position: Position,
        (site_arguments, site): (&[phera_bytecode::SiteArgument], &MethodSite),
        function: FunctionIndex,
        object: Rc<Object>,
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
        self.registers.put_empty(start, Value::Object(object));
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
            let value = match self.registers.window(base + argument.register().index(), 1) {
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
        Step::Switched(Position { frame, ip: 0 })
    }

    /// Resolves a missing method on `class` to `SiteOutcome::MagicCall` when
    /// `class` has a plain public PHP `__call($name, $arguments)` handler and
    /// no private method in the caller's scope shadows it.
    #[cold]
    #[inline(never)]
    fn resolve_magic_call_site(
        &self,
        position: Position,
        key: NameKey,
        class: &Class,
    ) -> SiteOutcome {
        if class.name == phera_extension_api::serialization::INCOMPLETE_CLASS
            || class
                .hooks
                .as_ref()
                .and_then(|hooks| hooks.forward_method)
                .is_some()
        {
            return SiteOutcome::Vm;
        }
        if let Some(scope) = self.caller_scope(position)
            && self.classes.method_table(scope).private(key).is_some()
        {
            return SiteOutcome::Vm;
        }
        let Some(magic) = class.magic.as_deref().and_then(|magic| magic.call.as_ref()) else {
            return SiteOutcome::Vm;
        };
        if magic.visibility != Visibility::Public {
            return SiteOutcome::Vm;
        }
        let MethodBody::User(function) = magic.body else {
            return SiteOutcome::Vm;
        };
        let facts = self.code.facts(function);
        if facts.shape != FunctionShape::Plain
            || facts.parameters != 2
            || !facts.takes_values_only()
        {
            return SiteOutcome::Vm;
        }
        if facts.is_typed(0)
            && !self
                .code
                .parameter_masks(function)
                .first()
                .is_some_and(|mask| mask.intersects(phera_bytecode::TypeMask::STRING))
        {
            return SiteOutcome::Vm;
        }
        if facts.is_typed(1)
            && !self
                .code
                .parameter_masks(function)
                .get(1)
                .is_some_and(|mask| mask.intersects(phera_bytecode::TypeMask::ARRAY))
        {
            return SiteOutcome::Vm;
        }
        SiteOutcome::MagicCall(function)
    }

    /// Collapse a missing method, its positional sends and Call into the
    /// two arguments PHP supplies to __call or __callStatic. Only read
    /// defined locals or unpack an integer-keyed array with no references.
    /// The VM still builds the trampoline for all other argument forms.
    #[inline(never)]
    fn enter_positional_magic(
        &mut self,
        position: Position,
        handler: &crate::classes::Method,
        receiver: Option<Rc<Object>>,
        called: Option<ClassIndex>,
        written: Value,
    ) -> Step {
        use Instruction as I;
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
        let code = &self.code.instructions(position.frame.function)[position.ip..];
        let base = position.frame.base();
        let (array, dst, length) = match code {
            [I::SendSpread { src }, I::Call { dst, .. }, ..] => {
                let Some(Some(Value::Array(array))) = self.registers.slot_at(base + src.index())
                else {
                    return Step::Slow;
                };
                let Some((_, slots)) = array.list_slots() else {
                    return Step::Slow;
                };
                if slots.iter().flatten().any(Value::is_reference) {
                    return Step::Slow;
                }
                (
                    phera_value::PhpArray::from_values(
                        slots.iter().flatten().cloned(),
                        array.len(),
                    ),
                    *dst,
                    2,
                )
            }
            _ => {
                let mut values = smallvec::SmallVec::<[Value; 6]>::new();
                for op in code.iter().take(6) {
                    let I::SendLocal { local } = op else { break };
                    let Some(Some(value)) = self.registers.slot_at(base + local.index()) else {
                        return Step::Slow;
                    };
                    if value.is_reference() {
                        return Step::Slow;
                    }
                    values.push(value.clone());
                }
                let n = values.len();
                let Some(I::Call { dst, .. }) = code.get(n) else {
                    return Step::Slow;
                };
                (phera_value::PhpArray::from_values(values, n), *dst, n + 1)
            }
        };
        let args = Value::from(array);
        if !self.accepts_argument(function, 1, &args) {
            return Step::Slow;
        }
        let start = self.registers.len();
        let base = start + CallKind::Method.prefix();
        self.registers
            .grow_to(base + super::pending::php_window(self.code, function));
        if let Some(this) = receiver {
            self.registers.put_empty(start, Value::Object(this))
        }
        self.registers.put_empty(base, written);
        self.registers.put_empty(base + 1, args);
        self.publish(position.ip + length);
        let mut frame = Frame::of_kind(function, CallKind::Method, base, Some(dst))
            .with_fast_return(facts.is_fast_return());
        self.stack.push(frame);
        if let Some(called) = called
            && Some(called) != facts.class()
        {
            self.stack.set_called(called);
            frame.mark_called();
        }
        if self.spend_work() {
            Step::Yield
        } else {
            Step::Switched(Position { frame, ip: 0 })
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
        (body, site): (&phera_bytecode::Function, &MethodSite),
        function: FunctionIndex,
        receiver: usize,
        destination: Reg,
    ) -> Step {
        if self.stack.depth() >= self.frame_limit {
            return Step::Done(position.ip);
        }
        let Some(arguments) = body.site_arguments.get(site.argument_range()) else {
            return Step::Done(position.ip);
        };
        let base = position.frame.base();
        // Verify receiver (non-lazy) and every argument before mutating state
        // so any fallback cleanly re-enters the written-out `InitMethodCall`.
        {
            let [Some(Value::Object(object))] = self.registers.window(receiver, 1) else {
                return Step::Done(position.ip);
            };
            if self.classes.has_lazy_objects && object.lazy().is_some() {
                return Step::Done(position.ip);
            }
            for argument in arguments {
                match self.registers.window(base + argument.register().index(), 1) {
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
                let [Some(value)] = self.registers.window(base + argument.register().index(), 1)
                else {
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
            let [Some(Value::Object(object))] = self.registers.window(receiver, 1) else {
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
            .put(first + 1, Value::Array(Rc::new(args_array)));
        self.publish(site.after.index());
        let frame = Frame::of_kind(function, CallKind::Method, first, Some(destination));
        self.stack.push(frame);
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(Position { frame, ip: 0 })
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
        object: &Rc<Object>,
        (class, key, (packed, extra)): (&Class, NameKey, FoundParts),
    ) -> Step {
        self.prepare_found_native(sends, object, (class, key), (packed, &extra))
    }

    /// `InitMethodCall` of a native method, as [`Machine::prepare_method`]
    /// prepares it, for a method site that found the method by `key`: a
    /// getter with no parameters whose `Call` comes next runs at once, any
    /// other public native method is described for its `Call`.
    fn prepare_found_native(
        &mut self,
        position: Position,
        object: &Rc<Object>,
        (class, key): (&Class, NameKey),
        (packed, extra): (PackedMethod, &MethodExtra),
    ) -> Step {
        let MethodBody::Native(entry) = extra.method.body else {
            return Step::Slow;
        };
        if packed.is_abstract()
            || packed.is_static()
            || class.name == "Closure"
            || class.name == "Generator"
        {
            return Step::Slow;
        }
        if entry.direct.is_some()
            && entry.params.is_empty()
            && let Some((destination, value)) =
                self.run_direct_getter(position, object, (packed, extra, key))
        {
            self.registers
                .put(position.frame.base() + destination.index(), value);
            return Step::Done(position.ip + 1);
        }
        let Some((context, method)) =
            self.native_class_method((object, class), (packed, extra), key)
        else {
            return Step::Slow;
        };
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
        let key = self.code.unit_name_key(caller, name);
        let packed = self.classes.method_table(class).get(key)?;
        if packed.is_abstract() || packed.is_static() || !matches!(packed.kind(), MethodKind::User)
        {
            return None;
        }
        let function = packed.user_function()?;
        let scope = self
            .code
            .facts(caller)
            .class()
            .map(|index| self.classes.class(index));
        if !may_call(packed, scope, self.classes) || self.shadowed_by_private(scope, key, packed) {
            return None;
        }
        Some(function)
    }

    /// `$object->getter()` of a public native method with no parameters
    /// and a direct handler (`$method->getName()`), when the instruction
    /// after this `InitMethodCall` is its `Call`: the handler runs now and
    /// its value goes where the `Call` puts its result, with no prepared
    /// call at all, and both instructions are done: the register and the
    /// value. `None` when the call is not that shape or the handler
    /// declines, for the ordinary path.
    #[inline(never)]
    fn run_direct_getter(
        &self,
        position: Position,
        object: &Rc<Object>,
        (packed, extra, key): (PackedMethod, &MethodExtra, NameKey),
    ) -> Option<(Reg, Value)> {
        let MethodBody::Native(entry) = extra.method.body else {
            return None;
        };
        let direct = entry.direct?;
        let Some(Instruction::Call { dst, .. }) = self
            .code
            .instructions(position.frame.function)
            .get(position.ip)
        else {
            return None;
        };
        let destination = *dst;
        if packed.visibility() != Visibility::Public
            || (self.classes.has_lazy_objects && object.lazy().is_some())
            || self.shadowed_by_private(self.caller_scope(position), key, packed)
        {
            return None;
        }
        Some((destination, direct(object, &[])?))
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
        (object, class): (&Rc<Object>, &Class),
        (packed, extra): (PackedMethod, &MethodExtra),
        key: NameKey,
    ) -> Option<(crate::classes::MethodContext, Rc<crate::classes::Method>)> {
        if packed.visibility() != Visibility::Public
            || class.name == "Closure"
            || class.name == "Generator"
            || (self.classes.has_lazy_objects && object.lazy().is_some())
            || self.shadowed_by_private(self.running_scope(), key, packed)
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
        position: Position,
        symbols: (SymbolId, SymbolId),
        binding: ClassBinding,
    ) -> Step {
        if position.frame.kind() != CallKind::Closure
            && let Some(cached) = self.known_static_call(position)
        {
            let (receiver, called) = match cached.mode {
                StaticCallMode::Static => (None, Some(cached.called)),
                StaticCallMode::Forward => {
                    let called = if !position.frame.has_extras()
                        && matches!(
                            position.frame.kind(),
                            CallKind::Method | CallKind::Constructor
                        )
                        && let Some(Some(Value::Object(this))) =
                            self.registers.slot_at(position.frame.base() - 1)
                        && SiteRecord::address(&this.class)
                            == Rc::as_ptr(self.classes.class(cached.called)).cast::<()>() as usize
                    {
                        Some(cached.called)
                    } else {
                        match self.current_context() {
                            Some(context) => context
                                .called_index()
                                .or_else(|| context.called().map(|called| called.index)),
                            None => Some(cached.called),
                        }
                    };
                    (None, called)
                }
                StaticCallMode::Instance => {
                    // Check `$this` exists; if this is a 0-arg leaf constant call,
                    // elide the frame AND skip cloning/dropping `$this`.
                    let Some(Some(Value::Object(_))) =
                        self.registers.slot_at(position.frame.base() - 1)
                    else {
                        return Step::Slow;
                    };
                    if !GUARDED
                        && let Some(step) = self.try_leaf_zero_arg_call(position, cached.function)
                    {
                        return step;
                    }
                    let receiver = match self.registers.slot_at(position.frame.base() - 1) {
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

    /// What the file's record for this call site says to call, if it was
    /// made in the same class scope and, for `static::`, for the same
    /// called class (see [`StaticSite`]).
    #[inline(always)]
    fn known_static_call(&self, position: Position) -> Option<StaticCallCache> {
        let (_, cache, facts) = self.code.function_parts(position.frame.function);
        let at = cache.site_position(facts, position.ip)?;
        let scope = PropSite::scope_bits(self.caller_scope_index(position));
        let (last, before) = cache.static_sites_at(at)?;
        if self.static_site_holds(&last, scope) {
            return Some(last.call);
        }
        let before = before?.get();
        self.static_site_holds(&before, scope)
            .then_some(before.call)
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
            // An explicit call on an unrelated class cannot select an
            // instance __call through the current receiver.
            let written = &self.code.unit(function).symbols[method_symbol.index()].written;
            if relative
                || binding != ClassBinding::Explicit
                || written.eq_ignore_ascii_case("__construct")
                || class_ref.kind != phera_bytecode::ClassKind::Class
                || self
                    .current_context()
                    .and_then(|ctx| ctx.this())
                    .is_some_and(|this| {
                        self.classes
                            .for_object(this)
                            .is_some_and(|class| class.derives_from_index(class_ref.index))
                    })
            {
                return Step::Slow;
            }
            let Some(handler) = class_ref
                .magic
                .as_ref()
                .and_then(|magic| magic.call_static.clone())
            else {
                return Step::Slow;
            };
            return self.enter_positional_magic(
                position,
                &handler,
                None,
                Some(class_ref.index),
                Value::from(written.as_str()),
            );
        };
        if packed.kind() == MethodKind::Native
            && packed.is_static()
            && let Some(extra) = table.extra(packed)
        {
            let Some(context) = self.native_static_context(class_ref, (packed, extra), binding)
            else {
                return Step::Slow;
            };
            return self.prepare_native_method(position, context, extra.method.clone());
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
            let MethodBody::Native(entry) = &extra.method.body else {
                return Step::Slow;
            };
            // The general native window needs the same visibility, receiver
            // and forwarding checks as a direct parent call.
            if self.shadowed_by_private(scope, key, packed) {
                return Step::Slow;
            }
            let Some(context) =
                self.direct_static_context((class_ref, scope), (packed, extra), binding)
            else {
                return Step::Slow;
            };
            return self.prepare_direct_method(position, context, extra.method.clone(), *entry);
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
        if !may_call(packed, scope, self.classes) || self.shadowed_by_private(scope, key, packed) {
            return Step::Slow;
        }
        let class_index = class_ref.index;
        let (_, cache, facts) = self.code.function_parts(function);
        if position.frame.kind() != CallKind::Closure
            // A named instance target may only match some receivers of a site.
            && (relative || receiver.is_none())
            && let Some(at) = cache.site_position(facts, position.ip)
            && let Some(tag) = StaticSite::tag(at)
        {
            let mode = if receiver.is_some() {
                StaticCallMode::Instance
            } else if binding == ClassBinding::Forward {
                StaticCallMode::Forward
            } else {
                StaticCallMode::Static
            };
            let late = if is_late_static { StaticSite::LATE } else { 0 };
            let site = StaticSite {
                at: tag,
                scope: PropSite::scope_bits(scope.map(|scope| scope.index)) | late,
                call: StaticCallCache {
                    function: target_function,
                    called: class_index,
                    mode,
                },
            };
            cache.remember_static_site(at, site);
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
        let MethodBody::Native(entry) = extra.method.body else {
            return None;
        };
        if !packed.is_static()
            || packed.is_abstract()
            || packed.visibility() != Visibility::Public
            || entry.uses_instance_receiver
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
        let method_bytes = match self.registers.window(base + method_reg.index(), 1) {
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
        let class_ref: &Class = match self.registers.window(base + class_reg.index(), 1) {
            [Some(Value::Object(object))] => match object.class.as_any().downcast_ref::<Class>() {
                Some(class) => class,
                None => return Step::Slow,
            },
            [Some(Value::InternedStr(name))] => {
                let Ok(name) = std::str::from_utf8(name.as_bytes()) else {
                    return Step::Slow;
                };
                match self.classes.get_ref(name) {
                    Some(class) => class.as_ref(),
                    None => return Step::Slow,
                }
            }
            [Some(Value::String(name))] => {
                let Ok(name) = std::str::from_utf8(name.as_bytes()) else {
                    return Step::Slow;
                };
                match self.classes.get_ref(name) {
                    Some(class) => class.as_ref(),
                    None => return Step::Slow,
                }
            }
            _ => return Step::Slow,
        };
        let Some(method) = class_ref.methods.get(method_lower) else {
            return Step::Slow;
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
                let [Some(value)] = self.registers.window(base + src.index(), 1) else {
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
        if self.registers.window(base + dst.index(), 1).is_empty() {
            return None;
        }
        if let Some(src) = clear_src {
            drop(self.registers.take_defined(base + src.index()));
        }
        let slots = self.registers.tail_mut(base);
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
    fn try_leaf_zero_arg_call(
        &mut self,
        position: Position,
        function: FunctionIndex,
    ) -> Option<Step> {
        let facts = self.code.facts(function);
        if facts.shape != FunctionShape::Plain
            || facts.required != 0
            || self.stack.depth() >= self.frame_limit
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
        if self.spend_work() {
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
        receiver: Option<Rc<Object>>,
        called: Option<ClassIndex>,
    ) -> Step {
        if !GUARDED && receiver.is_none() {
            let step = match self.code.facts(function).leaf {
                FunctionLeaf::ReturnNonNullPath(_) | FunctionLeaf::ReturnNonObjectParam => {
                    self.call_static_leaf(position, function, called)
                }
                _ => self.try_leaf_zero_arg_call(position, function),
            };
            if let Some(step) = step {
                return step;
            }
        }
        let this = receiver.map(Value::Object);
        let has_this = this.is_some();
        let facts = self.code.facts(function);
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
                frame.mark_called();
            }
            if self.spend_work() {
                return Step::Yield;
            }
            return Step::Switched(Position { frame, ip: 0 });
        }
        let position = if GUARDED {
            position
        } else {
            self.path_operands(position)
        };
        if !GUARDED
            && let Some(step) =
                self.enter_positional(position, function, CallKind::Method, this.as_ref(), called)
        {
            return step;
        }
        self.push_prepared_php_method::<GUARDED>(position, function, this, has_this, called)
    }

    /// Record the call, then run the sends and `Call` that follow it
    /// ([`Machine::continue_call`]).
    #[inline(never)]
    fn push_prepared_php_method<const GUARDED: bool>(
        &mut self,
        position: Position,
        function: FunctionIndex,
        this: Option<Value>,
        has_this: bool,
        called: Option<ClassIndex>,
    ) -> Step {
        let facts = self.code.facts(function);
        let parts = (&mut *self.stack, &mut *self.registers);
        push_php_call(self.code, parts, function, CallKind::Method, [this]);
        if !has_this
            && let Some(call) = self.stack.last_call_mut()
            && called != facts.class()
        {
            call.called = called;
        }
        self.continue_call::<GUARDED>(position, true)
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
    /// name, which a call from inside that class reaches instead.
    #[inline(always)]
    fn shadowed_by_private(
        &self,
        scope: Option<&Rc<Class>>,
        key: NameKey,
        packed: PackedMethod,
    ) -> bool {
        scope.is_some_and(|scope| {
            self.classes
                .method_table(scope)
                .private(key)
                .is_some_and(|private_method| private_method.declaring != packed.declaring)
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

/// Where the written-out sends of method site `site` start: after its
/// `InitMethodCall`, which follows `CallMethod` and, for a site on
/// `$this`, the `FetchThis` that fills the receiver.
#[inline(always)]
fn general_sends(position: Position, site: &MethodSite) -> usize {
    position.ip + 1 + usize::from(site.this)
}
