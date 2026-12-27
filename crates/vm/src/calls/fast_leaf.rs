//! A leaf expression can return without a frame if its operands and result
//! need no coercion, diagnostics, or user code.

use super::execution_loop::{Machine, Position, Step};
use crate::classes::ClassIndex;
use crate::code_table::FunctionIndex;
use phera_bytecode::{BinaryOp, Instruction, Reg};
use phera_value::Value;

use crate::function_facts::{FunctionFacts, FunctionLeaf};

#[derive(Clone, Copy)]
pub(super) struct BinaryLeaf {
    op: BinaryOp,
    lhs: Reg,
    rhs: Reg,
    parameters: usize,
    return_mask: Option<phera_bytecode::TypeMask>,
}

impl BinaryLeaf {
    pub(super) fn of(facts: &FunctionFacts) -> Option<Self> {
        let FunctionLeaf::ReturnBinary(op, lhs, rhs) = facts.leaf else {
            return None;
        };
        Some(Self {
            op,
            lhs,
            rhs,
            parameters: usize::from(facts.parameters),
            return_mask: facts.return_mask(),
        })
    }

    #[inline]
    pub(super) fn evaluate<'a>(
        self,
        argument: impl Fn(usize) -> Option<&'a Value>,
        captures: &'a [Option<Value>],
    ) -> Option<Value> {
        let operand = |reg: Reg| {
            let index = reg.index();
            if index < self.parameters {
                argument(index)
            } else {
                captures.get(index - self.parameters)?.as_ref()
            }
        };
        let left = operand(self.lhs)?;
        let right = operand(self.rhs)?;
        evaluate_binary(self.op, self.return_mask, left, right)
    }
}

#[inline]
pub(super) fn evaluate_binary(
    op: BinaryOp,
    return_mask: Option<phera_bytecode::TypeMask>,
    left: &Value,
    right: &Value,
) -> Option<Value> {
    let result = crate::operators::fast_binary(op, left, right)?;
    return_mask
        .is_none_or(|mask| super::fast_calls::return_fits(mask, &result))
        .then_some(result)
}

impl Machine<'_> {
    /// The caller has already checked these positional arguments. Default
    /// expressions and calls returning a reference need their ordinary frame.
    #[inline(never)]
    pub(super) fn direct_leaf_value(
        &self,
        function: FunctionIndex,
        facts: &FunctionFacts,
        arguments: super::registers::Read<'_>,
    ) -> Option<Value> {
        if facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF == 0 {
            return None;
        }
        let arguments = arguments.values();
        self.leaf_value(
            function,
            facts,
            arguments.len(),
            |index| arguments.get(index)?.as_ref(),
            &[],
        )
    }

    /// [`Self::direct_leaf_value`] with the `count` arguments wherever they
    /// are, and the values that a closure captured. The function has
    /// [`FunctionFacts::CALL_DIRECT_LEAF`].
    #[inline(always)]
    pub(super) fn leaf_value<'v>(
        &self,
        function: FunctionIndex,
        facts: &FunctionFacts,
        count: usize,
        argument: impl Fn(usize) -> Option<&'v Value>,
        captures: &'v [Option<Value>],
    ) -> Option<Value> {
        debug_assert!(facts.call_flags.get() & FunctionFacts::CALL_DIRECT_LEAF != 0);
        if count != usize::from(facts.parameters) {
            return None;
        }
        let value = match facts.leaf {
            FunctionLeaf::GuardedReturn(guard) if captures.is_empty() => {
                guard.evaluate(&facts.instructions, argument(usize::from(guard.parameter))?)?
            }
            FunctionLeaf::ReturnParam(index) => argument(usize::from(index))?.clone(),
            FunctionLeaf::ReturnNonObjectParam => {
                let value = argument(0)?;
                if matches!(value, Value::Object(_) | Value::Reference(_)) {
                    return None;
                }
                value.clone()
            }
            FunctionLeaf::ReturnBinaryInt(op, literal) => {
                return evaluate_binary(
                    op,
                    facts.return_mask(),
                    argument(0)?,
                    &Value::Int(i64::from(literal)),
                );
            }
            FunctionLeaf::ReturnBinary(..) => {
                return BinaryLeaf::of(facts)?.evaluate(argument, captures);
            }
            FunctionLeaf::ReturnInt(value) => Value::Int(i64::from(value)),
            FunctionLeaf::ReturnExplicitNull => Value::Null,
            FunctionLeaf::ReturnNull => {
                return facts
                    .return_mask()
                    .is_none_or(|mask| mask.intersects(phera_bytecode::TypeMask::VOID))
                    .then_some(Value::Null);
            }
            FunctionLeaf::ReturnBool(value) => Value::Bool(value),
            FunctionLeaf::ReturnConst(id) => {
                self.code.cache(function).constants.get(id.index())?.clone()
            }
            _ => return None,
        };
        facts
            .return_mask()
            .is_none_or(|mask| super::fast_calls::return_fits(mask, &value))
            .then_some(value)
    }

    /// Optional parameters can prefix a binary leaf with a sequence of
    /// literal loads. Read only the two operands, after verifying that all
    /// omitted defaults are side-effect-free and need no conversion.
    #[inline(never)]
    pub(super) fn default_binary_value(
        &self,
        function: FunctionIndex,
        facts: &FunctionFacts,
        arguments: super::registers::Read<'_>,
    ) -> Option<Value> {
        use Instruction as I;
        let code = self.code.instructions(function);
        let [
            defaults @ ..,
            I::Binary { op, dst, lhs, rhs },
            I::Return { src },
            I::ReturnNull,
        ] = code
        else {
            return None;
        };
        let required = usize::from(facts.required);
        if dst != src
            || defaults.len() != 2 * (usize::from(facts.parameters) - required)
            || self.code.function(function).returns_reference
        {
            return None;
        }
        for (index, pair) in defaults.as_chunks::<2>().0.iter().enumerate() {
            let [
                I::ReceiveDefault { param, passed },
                I::LoadInt { dst, .. }
                | I::LoadNull { dst }
                | I::LoadBool { dst, .. }
                | I::LoadConst { dst, .. },
            ] = pair
            else {
                return None;
            };
            if param != dst
                || param.index() != index + required
                || passed.index() != 2 * (index + 1)
            {
                return None;
            }
        }
        let operand = |reg: Reg| {
            if let Some(value) = arguments.get(reg.index()) {
                return value.into_owned();
            }
            match defaults.get(2 * reg.index().checked_sub(required)? + 1)? {
                I::LoadInt { value, .. } => Some(Value::Int(i64::from(*value))),
                I::LoadBool { value, .. } => Some(Value::Bool(*value)),
                I::LoadNull { .. } => Some(Value::Null),
                I::LoadConst { constant, .. } => self
                    .code
                    .cache(function)
                    .constants
                    .get(constant.index())
                    .cloned(),
                _ => None,
            }
        };
        evaluate_binary(*op, facts.return_mask(), &operand(*lhs)?, &operand(*rhs)?)
    }

    /// Finish a leaf call. A consuming send takes the owned result
    /// directly. A branch can discard its condition if its taken edge clears
    /// the temporary. In both cases an occupied destination keeps the ordinary
    /// store and its release order. A destructor that the release of the
    /// receiver or an argument made due runs first, before what follows.
    #[inline(never)]
    pub(super) fn finish_leaf<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        value: Value,
        function: FunctionIndex,
    ) -> Step {
        use phera_bytecode::Instruction as I;
        let slot = position.frame.base() + destination.index();
        self.code.record_hot_if_enabled(function);
        if !self.no_destructor_waits::<GUARDED>() {
            self.registers.put_fast(slot, value);
            return Step::Done(position.ip);
        }
        if self.spend_work() {
            self.registers.put_fast(slot, value);
            self.publish(position.ip);
            return Step::Yield;
        }
        let code = self.code.instructions(position.frame.function);
        let mut value = value;
        if matches!(self.registers.slot_at(slot).as_deref(), Some(None)) {
            match code.get(position.ip) {
                Some(I::SendTake { src, .. }) if *src == destination && !value.is_reference() => {
                    let after = Position {
                        ip: position.ip + 1,
                        ..position
                    };
                    match self.send_owned(after, value) {
                        Ok(step) => return step,
                        Err(unsent) => value = unsent,
                    }
                }
                Some(I::JumpIf { condition, target } | I::JumpIfNot { condition, target })
                    if *condition == destination
                        && target.index() > position.ip
                        // A NaN float warns when coerced: leave it to the
                        // general branch handler.
                        && !matches!(value, Value::Object(_) | Value::Reference(_))
                        && !matches!(&value, Value::Double(float) if float.get().is_nan()) =>
                {
                    let positive = matches!(code[position.ip], I::JumpIf { .. });
                    let next = if phera_value::to_bool(&value) == positive {
                        target.index()
                    } else {
                        position.ip + 1
                    };
                    if matches!(code.get(next), Some(I::Clear { reg }) if *reg == destination) {
                        return Step::Done(next + 1);
                    }
                    self.registers.put_fast(slot, value);
                    return Step::Done(next);
                }
                Some(I::Return { src })
                    if *src == destination
                        && !(GUARDED && super::discarded_results::frees_on_drop(&value)) =>
                {
                    let frame = position.frame;
                    let start = frame.base() - frame.kind().prefix();
                    if !frame.has_side_state()
                        && frame.is_fast_return()
                        && frame.kind() != super::prepared_call::CallKind::Constructor
                        && self.stack.depth() > self.stop + 1
                        && !self.stack.has_calls_from(start)
                        && let Some(dst) = frame.destination()
                        && let Some(caller) = self.stack.caller().copied()
                    {
                        self.stack.pop_bare();
                        return if self.ids.has_due() {
                            self.finish_plain_return::<true>(frame, caller, dst, value)
                        } else {
                            self.finish_plain_return::<false>(frame, caller, dst, value)
                        };
                    }
                }
                _ => {}
            }
        }
        self.registers.put_fast(slot, value);
        Step::Done(position.ip)
    }
}

impl Machine<'_> {
    /// Resolve only the executed arm. The initialization expression and object
    /// arm can call arbitrary PHP, and always run with their ordinary frame.
    #[inline(never)]
    pub(super) fn call_static_leaf<const GUARDED: bool>(
        &mut self,
        position: Position,
        function: FunctionIndex,
        called: Option<ClassIndex>,
    ) -> Option<Step> {
        let facts = self.code.facts(function);
        let body = self.code.function(function);
        if body.returns_reference || body.is_generator || self.stack.depth() >= self.frame_limit {
            return None;
        }
        let code = self
            .code
            .instructions(position.frame.function)
            .get(position.ip..)?;
        let (value, dst, after, take) = match (facts.leaf, code) {
            (FunctionLeaf::ReturnNonNullPath(path), [Instruction::Call { dst, .. }, ..])
                if facts.parameters == 0 && body.paths.get(path.index())?.steps.is_empty() =>
            {
                let value = self.with_static_property(
                    function,
                    &body.paths[path.index()],
                    facts.class(),
                    || called,
                    |v| Some(v.clone()),
                )?;
                if value.is_null() {
                    return None;
                }
                (value, *dst, position.ip + 1, None)
            }
            (FunctionLeaf::ReturnNonObjectParam, [send, Instruction::Call { dst, .. }, ..])
                if facts.takes_value(0) && facts.required == 1 =>
            {
                let operand;
                let (value, take) = match *send {
                    Instruction::SendLocal { local: src }
                    | Instruction::SendValue { src, .. }
                    | Instruction::SendTake { src, .. } => {
                        let slot = position.frame.base() + src.index();
                        (
                            {
                                operand = self.registers.slot_at(slot);
                                operand.as_deref()?.as_ref()?
                            },
                            matches!(send, Instruction::SendTake { .. }).then_some(slot),
                        )
                    }
                    Instruction::SendConst { constant } => (
                        self.code
                            .cache(position.frame.function)
                            .constants
                            .get(constant.index())?,
                        None,
                    ),
                    _ => return None,
                };
                if matches!(value, Value::Object(_) | Value::Reference(_))
                    || !self.accepts_argument(function, 0, value)
                {
                    return None;
                }
                (value.clone(), *dst, position.ip + 2, take)
            }
            _ => return None,
        };
        if let Some(mask) = facts.return_mask()
            && !super::fast_calls::return_fits(mask, &value)
            && !body.return_type.is_some_and(|ty| {
                crate::class_types::fast_class_type_matches_in(
                    self.code,
                    self.classes,
                    function,
                    ty,
                    &value,
                    called,
                )
            })
        {
            return None;
        }
        if let Some(slot) = take {
            drop(self.registers.take_defined(slot));
        }
        Some(self.finish_leaf::<GUARDED>(
            Position {
                ip: after,
                ..position
            },
            dst,
            value,
            function,
        ))
    }
}
