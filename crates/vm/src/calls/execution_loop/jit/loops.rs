//! What native loops with calls ask the VM, and storing what they wrote.

use phera_bytecode::{ConstId, Function, Instruction, PathId, Reg, TypeMask};
use phera_jit::loops::{Callee, Caller, Host, Left, Property, Reached, Source};
use phera_value::{Object, Shared, Value};

use super::super::{CallKind, Machine, Position};
use crate::classes::class::Class;
use crate::code_table::FunctionIndex;
use crate::unit_caches::{PropSite, SiteRecord};

/// The VM at the start of a round of the loop at `position`.
pub(super) struct LoopHost<'m, 'v> {
    pub machine: &'m Machine<'v>,
    pub position: Position,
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

    fn target(&self, caller: Caller<'_>, ip: usize, receiver: Option<&Object>) -> Option<Reached> {
        let machine = self.machine;
        let function = FunctionIndex(caller.function);
        let body = machine.code.function(function);
        let (reached, keeps_this) = match *body.instructions.get(ip)? {
            Instruction::CallMethod { site, .. } => {
                let method = body.method_sites.get(site.index())?.method;
                let target = machine.direct_named_method(function, method, receiver?)?;
                (target, false)
            }
            Instruction::InitMethodCall { method, .. } => {
                let target = machine.direct_named_method(function, method, receiver?)?;
                (target, false)
            }
            Instruction::InitStaticCall { .. } => {
                machine.jit_static_target(function, ip, caller.this.is_some(), || {
                    match caller.this {
                        Some(this) => {
                            let class = this.class.as_any().downcast_ref::<Class>()?;
                            Some(class.index)
                        }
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

    fn property(&self, function: u32, path: PathId, object: &Object) -> Option<Property> {
        let machine = self.machine;
        let function = FunctionIndex(function);
        let facts = machine.code.facts(function);
        let known = machine.code.unit_cache(facts).prop_site(facts, path)?.get();
        let scope = facts.class();
        let plain = PropSite::PROP_READABLE | PropSite::PROP_WRITABLE;
        let site = if known.class == SiteRecord::address(&object.class)
            && known.scope_flags & PropSite::SCOPE_MASK == PropSite::scope_bits(scope)
            && known.scope_flags & plain != 0
        {
            known
        } else {
            machine.fill_prop_site(function, path, object, scope)?
        };
        if site.scope_flags & PropSite::PROP_READABLE == 0 {
            return None;
        }
        let takes = match site.scope_flags & PropSite::PROP_UNTYPED {
            0 => site.type_mask,
            _ => TypeMask::MIXED,
        };
        Some(Property {
            slot: site.slot,
            takes: (site.scope_flags & PropSite::PROP_WRITABLE != 0).then_some(takes),
        })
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
        for (register, value) in left.registers {
            let at = position.frame.base() + register.index();
            if let Some(slot) = self.registers.slot_mut_at(at) {
                *slot = value;
            }
        }
    }
}
