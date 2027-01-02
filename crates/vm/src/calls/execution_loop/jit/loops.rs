//! What native loops with calls ask the VM, and storing what they wrote.

use phera_bytecode::{
    ClassKind, ConstId, Function, Instruction, NameId, PathId, Reg, Step, TypeMask, Visibility,
};
use phera_jit::loops::{
    Callee, Caller, ClassOf, Host, Left, New, Property, Reached, Source, Survivor,
};
use phera_value::{Object, PhpArray, Shared, Value};
use std::rc::Rc;

use super::super::{CallKind, Machine, Position};
use crate::builtin_guards::Resolution;
use crate::classes::MethodBody;
use crate::classes::class::{Class, ClassOrigin};
use crate::code_table::FunctionIndex;
use crate::unit_caches::{PropSite, SiteRecord};

/// The VM at the start of a round of the loop at `position`.
pub(super) struct LoopHost<'m, 'v> {
    pub machine: Access<'m, 'v>,
    pub position: Position,
}

/// Region selection borrows the register window. Once it is released the
/// same guards can run with exclusive access to the local array registers.
pub(super) enum Access<'m, 'v> {
    Shared(&'m Machine<'v>),
    Exclusive(&'m mut Machine<'v>),
}

impl<'v> std::ops::Deref for Access<'_, 'v> {
    type Target = Machine<'v>;
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Shared(m) => m,
            Self::Exclusive(m) => m,
        }
    }
}

impl LoopHost<'_, '_> {
    /// The register that holds an object of the loop.
    fn place(position: Position, source: Source) -> Option<usize> {
        let frame = position.frame;
        match source {
            Source::Register(register) => Some(frame.base() + register.index()),
            Source::This if frame.kind() == CallKind::Method => frame.base().checked_sub(1),
            Source::This => None,
        }
    }

    /// The class that `new` names at `ip` of `caller`.
    fn new_class<'m>(
        machine: &'m Machine<'_>,
        caller: Caller<'_>,
        ip: usize,
    ) -> Option<&'m Rc<Class>> {
        use phera_bytecode::name_keys::{key_self, key_static};
        let function = FunctionIndex(caller.function);
        let Instruction::New { class: symbol } = *machine.code.instructions(function).get(ip)?
        else {
            return None;
        };
        if let Some(class) = machine
            .code
            .unit_symbol_class(function, symbol, machine.classes)
        {
            return Some(class);
        }
        let key = machine.code.unit_symbol_key(function, symbol);
        let index = if key == key_static() {
            match caller.this {
                Some(this) => class_of(this)?.index,
                None if caller.running => machine.current_context()?.called_index()?,
                None => return None,
            }
        } else if key == key_self() {
            machine.code.facts(function).class()?
        } else {
            return None;
        };
        Some(machine.classes.class(index))
    }
}

fn class_of(class: ClassOf<'_>) -> Option<&Class> {
    class.as_any().downcast_ref()
}

/// As in [`Host::is_plain`].
fn is_plain(class: &Class) -> bool {
    class.origin == ClassOrigin::User
        && class.kind == ClassKind::Class
        && !class.is_throwable
        && !class.has_native_layout
        && class.magic.is_none()
        && class.hooks.is_none()
        && class
            .defaults
            .iter()
            .all(|property| property.hooks.is_none())
}

impl Host for LoopHost<'_, '_> {
    fn running(&self) -> (u32, &Function) {
        let function = self.position.frame.function;
        (function.0, self.machine.code.function(function))
    }

    fn may_call(&self, depth: usize) -> bool {
        self.machine.stack.depth() + depth <= self.machine.frame_limit
            && self.machine.may_skip_frame::<true>()
    }

    fn register(&self, register: Reg) -> Option<&Value> {
        let at = self.position.frame.base() + register.index();
        self.machine.registers.stored_at(at)?.as_ref()
    }

    fn constant(&self, function: u32, constant: ConstId) -> Option<&Value> {
        let facts = self.machine.code.facts(FunctionIndex(function));
        let cache = self.machine.code.unit_cache(facts);
        cache.constants.get(constant.index())
    }

    fn object(&self, source: Source) -> Option<&Shared<Object>> {
        let at = Self::place(self.position, source)?;
        let Value::Object(object) = self.machine.registers.stored_at(at)?.as_ref()? else {
            return None;
        };
        let lazy = self.machine.classes.has_lazy_objects && object.lazy().is_some();
        (!lazy && Shared::strong_count(object) < u32::MAX as usize / 2).then_some(object)
    }

    fn target(
        &self,
        caller: Caller<'_>,
        ip: usize,
        receiver: Option<ClassOf<'_>>,
    ) -> Option<Reached> {
        let machine = &*self.machine;
        let named = |function, method| {
            let class = class_of(receiver?)?;
            Machine::named_method_on(machine.code, machine.classes, function, method, class)
        };
        let function = FunctionIndex(caller.function);
        let body = machine.code.function(function);
        let (reached, keeps_this) = match *body.instructions.get(ip)? {
            Instruction::CallMethod { site, .. } => {
                let method = body.method_sites.get(site.index())?.method;
                (named(function, method)?, false)
            }
            Instruction::InitMethodCall { method, .. } => (named(function, method)?, false),
            Instruction::InitStaticCall { .. } => {
                machine.jit_static_target(function, ip, caller.this.is_some(), || {
                    match caller.this {
                        Some(this) => Some(class_of(this)?.index),
                        // A callee without a frame does not say on which
                        // class it was called.
                        None if caller.running => machine.current_context()?.called_index(),
                        None => None,
                    }
                })?
            }
            Instruction::CallDirect { function: id, .. } => {
                let first = machine.code.facts(function).unit_first;
                let (target, facts) = machine.code.declared_facts(first, id.index())?;
                if facts.class().is_some() {
                    return None;
                }
                (target, false)
            }
            _ => return None,
        };
        Some(Reached {
            function: reached.0,
            keeps_this,
        })
    }

    fn made_by(&self, caller: Caller<'_>, ip: usize) -> Option<New<'_>> {
        let class = Self::new_class(&self.machine, caller, ip)?;
        if !is_plain(class) || class.is_abstract {
            return None;
        }
        let constructor = match &class.constructor {
            None => None,
            Some(method) => {
                let MethodBody::User(function) = method.body else {
                    return None;
                };
                let scope = |function| self.machine.code.facts(function).class();
                let own = scope(function);
                let visible = method.visibility == Visibility::Public
                    || own.is_some() && own == scope(FunctionIndex(caller.function));
                if !visible || method.is_abstract || method.is_static {
                    return None;
                }
                Some(function.0)
            }
        };
        Some(New {
            class: class.clone(),
            properties: self.machine.classes.template(class)?,
            constructor,
        })
    }

    fn is_plain(&self, class: ClassOf<'_>) -> bool {
        class_of(class).is_some_and(is_plain)
    }

    fn next_ids(&self, ids: &mut [u64]) -> bool {
        self.machine.classes.next_ids(ids)
    }

    fn means_builtin(&self, function: u32, ip: usize) -> bool {
        let code = self.machine.code;
        let function = FunctionIndex(function);
        // A site is known by the instruction after it.
        code.facts(function).builtin_bound(ip + 1)
            || matches!(
                code.builtin_resolution(function, ip + 1),
                Some(Resolution::Builtin)
            )
    }

    fn has_loop_kernel(&self, ip: usize) -> bool {
        let function = self.position.frame.function;
        self.machine.code.has_loop_kernel(function, ip)
    }

    fn takes(
        &self,
        function: u32,
        parameter: Option<usize>,
        class: ClassOf<'_>,
        called: Option<ClassOf<'_>>,
    ) -> bool {
        let machine = &*self.machine;
        let function = FunctionIndex(function);
        let body = machine.code.function(function);
        let declared = match parameter {
            Some(at) => body.parameters.get(at).and_then(|parameter| parameter.ty),
            None => body.return_type,
        };
        let (Some(declared), Some(class)) = (declared, class_of(class)) else {
            return false;
        };
        crate::class_types::fast_class_type_matches_class(
            machine.code,
            machine.classes,
            function,
            declared,
            class,
            called.and_then(class_of).map(|called| called.index),
        )
    }

    fn callee(&self, function: u32) -> Option<Callee<'_>> {
        let function = FunctionIndex(function);
        let code = self.machine.code;
        // Attributes such as `#[Deprecated]` give a warning at the call.
        self.machine.jit_plain_target(function)?;
        let (body, _, facts) = code.function_parts(function);
        let plain = !body.is_generator
            && !body.returns_reference
            && !body.observes_arguments
            && !body.dynamic_scope
            && body.captures == 0
            && body.iterators == 0
            && body.handlers.is_empty()
            && body.statics.is_empty()
            && facts.takes_values_only();
        plain.then(|| Callee {
            body,
            required: facts.required.into(),
            returns: facts.return_mask,
        })
    }

    fn parameter(&self, function: u32, index: usize) -> Option<TypeMask> {
        let function = FunctionIndex(function);
        let facts = self.machine.code.facts(function);
        if !facts.takes_value(index) {
            return None;
        }
        match facts.is_typed(index) {
            true => self
                .machine
                .code
                .parameter_masks(function)
                .get(index)
                .copied(),
            false => Some(TypeMask::MIXED),
        }
    }

    fn property(&self, function: u32, path: PathId, class: ClassOf<'_>) -> Option<Property> {
        let machine = &*self.machine;
        let function = FunctionIndex(function);
        let facts = machine.code.facts(function);
        let scope = facts.class();
        let known = machine.code.unit_cache(facts).prop_site(facts, path)?.get();
        let plain = PropSite::PROP_READABLE | PropSite::PROP_WRITABLE;
        // What the VM found when it ran the instruction.
        if known.class == SiteRecord::address(class)
            && known.scope_flags & PropSite::SCOPE_MASK == PropSite::scope_bits(scope)
            && known.scope_flags & plain == plain
        {
            let takes = match known.scope_flags & PropSite::PROP_UNTYPED {
                0 => known.type_mask,
                _ => TypeMask::MIXED,
            };
            return Some(Property {
                slot: known.slot,
                takes: Some(takes),
                first: None,
            });
        }
        let body = machine.code.function(function);
        let [Step::Property(name), ..] = body.paths.get(path.index())?.steps.as_slice() else {
            return None;
        };
        self.property_named(function.0, *name, class)
    }

    fn can_mutate_arrays(&self) -> bool {
        matches!(self.machine, Access::Exclusive(_))
    }

    fn take_array(&mut self, register: Reg) -> Option<Shared<PhpArray>> {
        let Access::Exclusive(machine) = &mut self.machine else {
            return None;
        };
        let at = self.position.frame.base() + register.index();
        let Value::Array(array) = machine.registers.slot_mut_at(at)?.as_mut()? else {
            return None;
        };
        Some(std::mem::replace(array, PhpArray::empty_rc()))
    }

    fn property_named(&self, function: u32, name: NameId, class: ClassOf<'_>) -> Option<Property> {
        let machine = &*self.machine;
        let function = FunctionIndex(function);
        let scope = machine.code.facts(function).class();
        let table = class_of(class)?.property_table();
        let property = table.resolve(machine.code.unit_prop_key(function, name), scope)?;
        if !property.visible_to(scope, machine.classes) || !property.is_plain_readable() {
            return None;
        }
        let takes = match property.is_untyped() {
            true => TypeMask::MIXED,
            false => property.type_mask(),
        };
        let first = property.is_direct_assignable()
            && property.is_readonly()
            && property.set_visible_to(scope, machine.classes);
        Some(Property {
            slot: u16::try_from(property.slot()).ok()?,
            takes: property.is_plain_writable().then_some(takes),
            first: first.then_some(takes),
        })
    }

    fn has_lazy_objects(&self) -> bool {
        self.machine.classes.has_lazy_objects
    }
}

impl Machine<'_> {
    /// Stores what a loop wrote. Nothing that goes has a destructor, and no
    /// property holds a reference: both were checked at the entry.
    pub(super) fn store_loop(&mut self, position: Position, left: Left) {
        for (source, slot, value) in left.properties {
            let object = LoopHost::place(position, source)
                .and_then(|at| self.registers.stored_at(at)?.as_ref());
            let Some(Value::Object(object)) = object else {
                unreachable!("the loop does not change where its objects are");
            };
            // The entry looked at each property that the loop writes, also at
            // one that it does not read: it has a slot of its own, a value and
            // no reference. No PHP code has run since, so that is still so and
            // nobody has borrowed the object.
            if object
                .write_slot_plain_fast(slot.into(), value, false)
                .is_err()
            {
                unreachable!("the entry has found a value in this property");
            }
        }
        let made = left.made.map(|made| {
            self.ids.take_many(made.taken);
            let objects: Vec<_> = made
                .objects
                .into_iter()
                .map(|survivor| self.survivor(position, survivor))
                .collect();
            for (register, object) in made.handles {
                let at = position.frame.base() + register.index();
                if let Some(slot) = self.registers.slot_mut_at(at) {
                    *slot = Some(Value::Object(objects[object].clone()));
                }
            }
            (made.gone, made.free)
        });
        for (register, value) in left.registers {
            let at = position.frame.base() + register.index();
            if let Some(slot) = self.registers.slot_mut_at(at) {
                *slot = value;
            }
        }
        if let Some((gone, free)) = made {
            self.ids.settle(gone, &free);
        }
    }

    /// An object that a loop has left alive. One that the VM made before is
    /// the same one still, so that a `WeakReference` finds it.
    #[inline(never)]
    fn survivor(&mut self, position: Position, survivor: Survivor) -> Shared<Object> {
        let kept = survivor.kept.map(|register| {
            let at = position.frame.base() + register.index();
            let object = self.registers.stored_at(at);
            let Some(Some(Value::Object(object))) = object else {
                unreachable!("the loop has found the object there");
            };
            object.clone()
        });
        if let Some(object) = kept {
            object.set_slots(survivor.members);
            return object;
        }
        let mut properties = class_of(&survivor.class)
            .and_then(|class| self.classes.template(class))
            .cloned()
            .unwrap_or_default();
        properties.set_slots(survivor.members);
        self.classes
            .materialize(survivor.class, survivor.id, properties)
    }
}
