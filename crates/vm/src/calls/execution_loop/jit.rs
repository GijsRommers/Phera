//! The native tier borrows the same canonical window as NativeAotCtx.
//! Returning from a native prefix resumes at the first unexecuted instruction.

use super::{CallKind, Instruction, Machine, Position, Value, YIELD_AFTER_STEPS};
use crate::fast_tier::FastExit;
use crate::unit_caches::{PropSite, SiteOutcome, SiteRecord};
use phera_bytecode::{BinaryOp, CallResult, FunctionId, Reg, TypeMask};

impl Machine<'_> {
    #[inline(never)]
    pub(super) fn try_run_jit(&mut self, mut position: Position) -> Option<FastExit> {
        let frame = position.frame;
        let facts = self.code.facts(frame.function);
        let base = frame.base();
        let count = usize::from(facts.registers);
        if base + count > self.registers.len() || frame.has_iterators() {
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
            |op, slot| self.jit_property(position, op, slot),
            |site, target| self.jit_method(position, site, target).is_some(),
        )?;
        let (ip, work) = (exit.ip, exit.work);
        if ip == position.ip && work == 0 {
            return None;
        }
        exit.commit(|r, v| *self.registers.slot_mut_at(base + r).unwrap() = v);
        self.work += work;
        position.ip = ip;
        let yield_now = self.work >= YIELD_AFTER_STEPS;
        if yield_now {
            self.work = 0;
            self.publish(ip);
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
                || facts.class().is_some()
            {
                return None;
            }
            let body = self.code.function(index);
            if body.is_generator || body.returns_reference || !body.handlers.is_empty() {
                return None;
            }
            // The PHP compiler appends an implicit null return after a final
            // explicit return. It is unreachable in both straight-line shapes.
            let code = facts
                .instructions
                .strip_suffix(&[Instruction::ReturnNull])
                .unwrap_or(&facts.instructions);
            match code {
                [
                    Instruction::BinaryInt {
                        op: op @ (BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply),
                        lhs: Reg(0),
                        rhs,
                        dst,
                    },
                    Instruction::Return { src },
                ] if dst == src => {
                    return Some(phera_jit::Leaf {
                        op: *op,
                        rhs: *rhs,
                        depth,
                    });
                }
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
                ] if dst == src => id = *function,
                _ => return None,
            }
        }
        None
    }

    /// Reuse a resolved plain site only for the exact body in the image.
    /// No name lookup, lazy initialization or missing-method behavior is
    /// allowed here. The native caller still guards its argument as an int.
    fn jit_method(
        &self,
        position: Position,
        id: phera_bytecode::MethodSiteId,
        target: &phera_bytecode::Code,
    ) -> Option<()> {
        if self.stack.depth() >= self.frame_limit || !self.may_skip_frame::<true>() {
            return None;
        }
        let frame = position.frame;
        let facts = self.code.facts(frame.function);
        let cache = self.code.unit_cache(facts);
        let at = facts.first_site as usize + id.index();
        let site = cache.method_sites.get(at)?;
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
        let (SiteOutcome::EnterPlain { function, .. } | SiteOutcome::Expression { function, .. }) =
            record.outcome
        else {
            return None;
        };
        let callee = self.code.facts(function);
        (callee.instructions.as_ptr() == target.as_ptr()
            && callee.parameters == 1
            && callee.takes_value(0)
            && self
                .code
                .parameter_masks(function)
                .first()?
                .intersects(TypeMask::INT)
            && callee
                .return_mask
                .is_none_or(|m| m.intersects(TypeMask::INT)))
        .then_some(())
    }

    /// The same site guards as fetch_prop_fast. A region writes no objects
    /// and never calls PHP, so a plain scalar slot is invariant until exit.
    fn jit_property(
        &self,
        position: Position,
        op: Instruction,
        planned: Option<u16>,
    ) -> Option<Value> {
        let Instruction::FetchProp {
            path,
            object,
            is_this,
            ..
        } = op
        else {
            return None;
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
        match object.read_slot_copy_fast(slot as usize) {
            (1, _) => Some(Value::Null),
            (2, b) => Some(Value::Bool(b != 0)),
            (3, n) => Some(Value::Int(n as i64)),
            (4, b) => Some(Value::Float(f64::from_bits(b))),
            _ => None,
        }
    }
}
