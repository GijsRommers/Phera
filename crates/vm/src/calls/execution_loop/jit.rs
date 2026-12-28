//! The native tier borrows the same canonical window as NativeAotCtx.
//! Returning from a native prefix resumes at the first unexecuted instruction.

use super::{CallKind, Instruction, Machine, Position, Value, YIELD_AFTER_STEPS};
use crate::code_table::FunctionIndex;
use crate::fast_tier::FastExit;
use crate::unit_caches::{PropSite, SiteOutcome, SiteRecord};
use phera_bytecode::{BinaryOp, CallResult, FunctionId, Reg, SiteArgument, TypeMask};
use phera_jit::{Method, MethodKind};

enum UnaryBody {
    Arithmetic(BinaryOp, i32),
    Forward(FunctionId),
}

impl Machine<'_> {
    #[inline(never)]
    pub(super) fn try_run_jit(&mut self, mut position: Position) -> Option<FastExit> {
        let frame = position.frame;
        let facts = self.code.facts(frame.function);
        let base = frame.base();
        let count = usize::from(facts.registers);
        if base + count > self.registers.len()
            || frame.has_iterators()
            || frame.passed().is_some()
                && !matches!(
                    facts.instructions.first(),
                    Some(Instruction::ReceiveDefault { .. })
                )
        {
            return None;
        }
        let slots = self.registers.values(base, count);
        let request = phera_jit::Request {
            code: &facts.instructions,
            resolve: &|id| self.jit_leaf(position, id),
            ip: position.ip,
            slots: &slots,
            constants: &self.code.unit_cache(facts).constants,
            name: &self.code.function(frame.function).name,
            budget: YIELD_AFTER_STEPS.saturating_sub(self.work),
        };
        let exit = phera_jit::run_guarded(
            request,
            |op, slot| match op {
                Instruction::CallMethod { .. }
                | Instruction::CallDirect { .. }
                | Instruction::InitCall { .. } => {
                    let index = self.jit_integer_target(position, op)?;
                    let operations = phera_jit::fold_operations(
                        self.code.function(frame.function),
                        self.code.function(index),
                    )?;
                    Some((0, Value::Int(operations)))
                }
                _ => self.jit_property(position, op, slot),
            },
            |site, target| self.jit_method(position, site, target),
            |op, target| {
                self.jit_integer_target(position, op).is_some_and(|index| {
                    self.code.facts(index).instructions.as_ptr() == target.as_ptr()
                })
            },
        )?;
        let (ip, work) = (exit.ip, exit.work);
        let store = facts
            .instructions
            .get(ip)
            .copied()
            .filter(|op| matches!(op, Instruction::AssignProp { is_this: true, .. }));
        if ip == position.ip && work == 0 && store.is_none() {
            return None;
        }
        exit.commit(|r, v| *self.registers.slot_mut_at(base + r).unwrap() = v);
        self.work += work;
        let mut next = ip;
        if let Some(op) = store
            && self.work < YIELD_AFTER_STEPS
        {
            if self.jit_store(position, op).is_some() {
                next += 1;
            } else if ip == position.ip && work == 0 {
                return None;
            }
        }
        position.ip = next;
        let spent = self.work >= YIELD_AFTER_STEPS;
        let yield_now = spent || (store.is_some() && self.ids.has_doomed());
        if spent {
            self.work = 0;
        }
        if yield_now {
            self.publish(next);
        }
        Some(FastExit::Deopt {
            position,
            yield_now,
            left_again: None,
            compile_callee: None,
        })
    }

    /// Only pure wrappers and one checked integer operation can omit PHP
    /// frames. On a type miss, overflow or insufficient work/stack budget
    /// the original CallDirect still owns its arguments and its exact IP.
    fn jit_leaf(&self, position: Position, mut id: FunctionId) -> Option<phera_jit::Leaf> {
        if !self.may_skip_frame::<true>() {
            return None;
        }
        let first = self.code.facts(position.frame.function).unit_first;
        for depth in 1..=4 {
            if self.stack.depth() + usize::from(depth) > self.frame_limit {
                return None;
            }
            let (index, facts) = self.code.declared_facts(first, id.index())?;
            if facts.class().is_some() {
                return None;
            }
            match self.jit_unary(index)? {
                UnaryBody::Arithmetic(op, rhs) => return Some(phera_jit::Leaf { op, rhs, depth }),
                UnaryBody::Forward(next) => id = next,
            }
        }
        None
    }

    /// The caller guards the argument and a checked result as integers.
    /// No frame can be omitted if either value would need coercion.
    fn jit_unary(&self, index: FunctionIndex) -> Option<UnaryBody> {
        let facts = self.code.facts(index);
        if facts.parameters != 1
            || !facts.takes_value(0)
            || !self
                .code
                .parameter_masks(index)
                .first()?
                .intersects(TypeMask::INT)
            || facts
                .return_mask
                .is_some_and(|m| !m.intersects(TypeMask::INT))
        {
            return None;
        }
        let body = self.code.function(index);
        if body.is_generator
            || body.returns_reference
            || !body.handlers.is_empty()
            || body.captures != 0
        {
            return None;
        }
        // An implicit null return after a final explicit return is unreachable.
        let code = facts
            .instructions
            .strip_suffix(&[Instruction::ReturnNull])
            .unwrap_or(&facts.instructions);
        match *code {
            [
                Instruction::BinaryInt {
                    op: op @ (BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply),
                    lhs: Reg(0),
                    rhs,
                    dst,
                },
                Instruction::Return { src },
            ] if dst == src => Some(UnaryBody::Arithmetic(op, rhs)),
            [
                Instruction::CallDirect {
                    function,
                    args: Reg(0),
                    count: 1,
                    result: CallResult::Used,
                    dst,
                    ..
                },
                Instruction::Return { src },
            ] if dst == src => Some(UnaryBody::Forward(function)),
            _ => None,
        }
    }

    /// A sealed target can still be undefined in this request (UNIT_LOADED).
    /// Resolve only live declarations. Any diagnostic, coercion or hook must
    /// execute the original call with the original sends and PHP frame.
    fn jit_integer_target(&self, position: Position, op: Instruction) -> Option<FunctionIndex> {
        if self.stack.depth() >= self.frame_limit || !self.may_skip_frame::<true>() {
            return None;
        }
        let caller = position.frame.function;
        let index = match op {
            Instruction::InitCall { function } => {
                let symbol = self.code.unit(caller).symbols.get(function.index())?;
                if symbol.fallback.is_some() {
                    return None;
                }
                // Function symbols are already folded by the compiler.
                self.code.names.get(symbol.name.as_bytes())?
            }
            Instruction::CallDirect { function, .. } => {
                self.code
                    .declared_facts(self.code.facts(caller).unit_first, function.index())?
                    .0
            }
            Instruction::CallMethod { site, .. } => match self.jit_site(position, site)?.0 {
                SiteOutcome::EnterPlain { function, .. }
                | SiteOutcome::Expression { function, .. } => function,
                _ => return None,
            },
            _ => return None,
        };
        let facts = self.code.facts(index);
        let masks = self.code.parameter_masks(index);
        (facts.takes_values_only()
            && masks
                .get(..usize::from(facts.parameters))?
                .iter()
                .all(|m| m.intersects(TypeMask::INT))
            && facts
                .return_mask
                .is_none_or(|m| m.intersects(TypeMask::INT)))
        .then_some(index)
    }

    fn jit_site(
        &self,
        position: Position,
        id: phera_bytecode::MethodSiteId,
    ) -> Option<(
        SiteOutcome,
        &phera_value::Object,
        &phera_bytecode::MethodSite,
    )> {
        if self.stack.depth() >= self.frame_limit || !self.may_skip_frame::<true>() {
            return None;
        }
        let frame = position.frame;
        let facts = self.code.facts(frame.function);
        let cache = self.code.unit_cache(facts);
        let at = facts.first_site as usize + id.index();
        let site = cache.method_sites.get(at)?;
        if site.receiver_taken {
            return None;
        }
        let receiver = super::super::fast_methods::site_receiver(position, site)?;
        let Value::Object(object) = self.registers.stored_at(receiver)?.as_ref()? else {
            return None;
        };
        let record = cache.made_site_records().get(at)?.get();
        let scope = if frame.kind() == CallKind::Function {
            None
        } else {
            facts.class()
        };
        if !record.holds_for(object, scope)
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return None;
        }
        Some((record.outcome, object, site))
    }

    /// Revalidate the live class, scope and exact method semantics. Neither
    /// code cache stores a receiver, a class address or a getter result.
    fn jit_method(
        &self,
        position: Position,
        id: phera_bytecode::MethodSiteId,
        target: Option<&phera_bytecode::Code>,
    ) -> Option<(Method, Option<Value>)> {
        let (outcome, object, site) = self.jit_site(position, id)?;
        let cache = self
            .code
            .unit_cache(self.code.facts(position.frame.function));
        let mut shape = Method {
            receiver: (!site.this).then_some(site.receiver),
            after: site.after.index(),
            kind: MethodKind::Getter,
        };
        match outcome {
            SiteOutcome::PropGetter {
                function,
                slot,
                parameters: 0,
                return_mask,
                flags,
                ..
            } if site.arguments == 0
                && target.is_none_or(|t| {
                    self.code.facts(function).instructions.as_ptr() == t.as_ptr()
                }) =>
            {
                let value = Self::jit_slot(object, slot)?;
                if flags & SiteOutcome::LEAF_UNTYPED_RETURN == 0
                    && !return_mask.intersects(crate::types::own_type(&value))
                {
                    return None;
                }
                Some((shape, Some(value)))
            }
            SiteOutcome::EnterPlain { function, .. } | SiteOutcome::Expression { function, .. } => {
                let [SiteArgument::Local(arg)] =
                    *cache.site_arguments.get(site.argument_range())?
                else {
                    return None;
                };
                if target
                    .is_some_and(|t| self.code.facts(function).instructions.as_ptr() != t.as_ptr())
                {
                    return None;
                }
                let UnaryBody::Arithmetic(op, rhs) = self.jit_unary(function)? else {
                    return None;
                };
                shape.kind = MethodKind::Arithmetic { arg, op, rhs };
                Some((shape, None))
            }
            _ => None,
        }
    }

    /// Terminal effect only. All earlier writes are already committed.
    /// No instruction may run past a release before the VM checks for
    /// pending destructors. A declined write leaves the original IP live.
    fn jit_store(&self, position: Position, op: Instruction) -> Option<()> {
        let Instruction::AssignProp {
            is_this: true,
            path,
            src,
            ..
        } = op
        else {
            return None;
        };
        let frame = position.frame;
        if frame.kind() == CallKind::Function {
            return None;
        }
        let Value::Object(object) = self
            .registers
            .stored_at(frame.base().checked_sub(1)?)?
            .as_ref()?
        else {
            return None;
        };
        let (body, cache, facts) = self.code.function_parts(frame.function);
        let site = cache
            .prop_sites_slice(facts, body.paths.len())
            .get(path.index())?
            .get();
        let mask = PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE;
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & mask) != (self.fast_frame_scope(frame) | PropSite::PROP_WRITABLE)
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return None;
        }
        let source = self
            .registers
            .stored_at(frame.base() + src.index())?
            .as_ref()?;
        if site.scope_flags & PropSite::PROP_UNTYPED == 0
            && !site.type_mask.intersects(crate::types::own_type(source))
        {
            return None;
        }
        let value = phera_jit::duplicate_for_return(source)?;
        let old = object
            .write_slot_plain_fast(
                site.slot.into(),
                value,
                site.scope_flags & PropSite::PROP_FILLS_MISSING != 0,
            )
            .ok()?;
        drop(old);
        Some(())
    }

    /// Only a single dimension on a register can use this entry input.
    /// KeyRef applies PHP's numeric string rules and handles packed bounds.
    fn jit_dimension(&self, position: Position, op: Instruction) -> Option<Value> {
        use phera_bytecode::{PathBase, Step};
        let frame = position.frame;
        let (base, key) = match op {
            Instruction::Fetch { path, .. } | Instruction::IssetPath { path, .. } => {
                let path = self.code.function(frame.function).paths.get(path.index())?;
                let (PathBase::Register(base), [Step::Index(index)]) =
                    (path.base, path.steps.as_slice())
                else {
                    return None;
                };
                (base, *index)
            }
            _ => return None,
        };
        let read = |reg: Reg| {
            self.registers
                .stored_at(frame.base() + reg.index())?
                .as_ref()
        };
        let Value::Array(array) = read(base)? else {
            return None;
        };
        let value = phera_value::KeyRef::of(read(key)?)?.get(array)?;
        if value.is_reference() {
            return None;
        }
        if matches!(op, Instruction::IssetPath { .. }) {
            return Some(Value::Bool(!matches!(value, Value::Null)));
        }
        phera_jit::duplicate_for_return(value)
    }

    /// The same site guards as fetch_prop_fast. A region writes no objects
    /// and never calls PHP, so a plain slot is invariant until exit.
    fn jit_property(
        &self,
        position: Position,
        op: Instruction,
        planned: Option<u16>,
    ) -> Option<(u16, Value)> {
        let Instruction::FetchProp {
            path,
            object,
            is_this,
            ..
        } = op
        else {
            return self.jit_dimension(position, op).map(|value| (0, value));
        };
        let frame = position.frame;
        let receiver = if is_this {
            if frame.kind() == CallKind::Function {
                return None;
            }
            frame.base().checked_sub(1)?
        } else {
            frame.base() + object.index()
        };
        let Value::Object(object) = self.registers.stored_at(receiver)?.as_ref()? else {
            return None;
        };
        let (body, cache, facts) = self.code.function_parts(frame.function);
        let site = cache
            .prop_sites_slice(facts, body.paths.len())
            .get(path.index())?
            .get();
        let expected = self.fast_frame_scope(frame) | PropSite::PROP_READABLE;
        if site.class != SiteRecord::address(&object.class)
            || site.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE) != expected
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return None;
        }
        let slot = planned.unwrap_or(site.slot);
        if site.slot != slot {
            return None;
        }
        Some((slot, Self::jit_slot(object, slot)?))
    }

    fn jit_slot(object: &phera_value::Object, slot: u16) -> Option<Value> {
        object.with_properties(|properties| {
            let value = properties.slot_entry_fast(slot as usize)?.as_ref()?;
            phera_jit::duplicate_for_return(value)
        })?
    }
}

#[cfg(test)]
mod tests {
    use crate::Vm;
    use phera_extension_api::Registry;
    use std::sync::Arc;

    #[tokio::test]
    async fn warm_leaf_calls_recheck_the_frame_limit() {
        for expression in ["$o->get()", "$o->add($x)", "add($x)"] {
            let php = format!(
                r#"<?php
                class Boxed {{
                    public int $n = 9;
                    function get() {{ return $this->n; }}
                    function add($x) {{ return $x + 1; }}
                }}
                function add($x) {{ return $x + 1; }}
                function readValue($o, $x) {{ return {expression}; }}
                function deeper($o) {{ return readValue($o, 3); }}
                $o = new Boxed;
                for ($i = 0; $i < 40; ++$i) {{ $v = readValue($o, $i); }}
                echo 'warm';
                echo deeper($o);
            "#
            );
            let unit = Arc::new(phera_compiler::compile(&php, "jit-limit.php").unwrap());
            let mut vm = Vm::new(Arc::new(Registry::new()));
            vm.frame_limit = 3;
            assert_ne!(vm.run(unit).await, 0, "{expression}");
            let output = String::from_utf8_lossy(&vm.output);
            assert!(
                output.starts_with("warm")
                    && output.contains("Maximum call stack depth of 3 exceeded"),
                "{expression}: {output}"
            );
        }
    }
}
