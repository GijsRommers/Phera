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
            return_mask: facts.return_mask,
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

    #[inline(always)]
    fn operand_vm<'a>(
        self,
        register: Reg,
        (arguments, heap, captures): (
            &[crate::vm_val::VmVal],
            &'a crate::vm_heap::VmHeap,
            &'a [Option<Value>],
        ),
        scratch: &'a mut Value,
    ) -> Option<&'a Value> {
        let index = register.index();
        if index < self.parameters {
            heap.borrow_plain(*arguments.get(index)?, scratch)
        } else {
            captures.get(index - self.parameters)?.as_ref()
        }
    }

    #[inline(never)]
    pub(super) fn evaluate_vm(
        self,
        arguments: &[crate::vm_val::VmVal],
        heap: &crate::vm_heap::VmHeap,
        captures: &[Option<Value>],
    ) -> Option<Value> {
        let (mut left_scratch, mut right_scratch) = (Value::Null, Value::Null);
        let left = self.operand_vm(self.lhs, (arguments, heap, captures), &mut left_scratch)?;
        let right = self.operand_vm(self.rhs, (arguments, heap, captures), &mut right_scratch)?;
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
        arguments: &[crate::vm_val::VmVal],
    ) -> Option<Value> {
        let body = self.code.function(function);
        if arguments.len() != usize::from(facts.parameters)
            || body.returns_reference
            || body.is_generator
        {
            return None;
        }
        let heap = &self.registers.heap;
        let argument = |index: usize| heap.to_value(*arguments.get(index)?);
        let value = match facts.leaf {
            FunctionLeaf::ReturnParam(index) => argument(usize::from(index))?,
            FunctionLeaf::ReturnNonObjectParam => {
                let v = *arguments.first()?;
                if v.is_undef() || v.is_obj_handle() || v.is_ref_handle() {
                    return None;
                }
                heap.to_value_defined(v)
            }
            FunctionLeaf::ReturnBinaryInt(op, literal) => {
                return evaluate_binary(
                    op,
                    facts.return_mask,
                    heap.borrow_plain(*arguments.first()?, &mut Value::Null)?,
                    &Value::Int(i64::from(literal)),
                );
            }
            FunctionLeaf::ReturnBinary(..) => {
                return BinaryLeaf::of(facts)?.evaluate_vm(arguments, heap, &[]);
            }
            FunctionLeaf::ReturnInt(value) => Value::Int(i64::from(value)),
            FunctionLeaf::ReturnExplicitNull => Value::Null,
            FunctionLeaf::ReturnNull => {
                return facts
                    .return_mask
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
            .return_mask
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
        arguments: &[crate::vm_val::VmVal],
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
        let heap = &self.registers.heap;
        let operand = |reg: Reg| {
            if let Some(&val) = arguments.get(reg.index()) {
                return heap.to_value(val);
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
        evaluate_binary(*op, facts.return_mask, &operand(*lhs)?, &operand(*rhs)?)
    }

    /// Finish an unguarded leaf call. A consuming send takes the owned result
    /// directly. A branch can discard its condition if its taken edge clears
    /// the temporary. In both cases an occupied destination keeps the ordinary
    /// store and its release order.
    #[inline(never)]
    pub(super) fn finish_leaf(
        &mut self,
        position: Position,
        destination: Reg,
        value: Value,
        function: FunctionIndex,
    ) -> Step {
        use phera_bytecode::Instruction as I;
        let slot = position.frame.base() + destination.index();
        self.code.record_hot_if_enabled(function);
        if self.spend_work() {
            self.registers.put_fast(slot, value);
            self.publish(position.ip);
            return Step::Yield;
        }
        let code = self.code.instructions(position.frame.function);
        let mut value = value;
        if self.registers.val_at(slot).is_undef() {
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
                        && !matches!(value, Value::Object(_) | Value::Reference(_)) =>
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
                Some(I::Return { src }) if *src == destination => {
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
                        return self.finish_plain_return(frame, caller, dst, value);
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
    pub(super) fn call_static_leaf(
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
                let (value, take) = match *send {
                    Instruction::SendLocal { local: src }
                    | Instruction::SendValue { src, .. }
                    | Instruction::SendTake { src, .. } => {
                        let slot = position.frame.base() + src.index();
                        let val = self.registers.val_at(slot);
                        if val.is_undef() || val.is_obj_handle() || val.is_ref_handle() {
                            return None;
                        }
                        (
                            self.registers.heap.to_value_defined(val),
                            matches!(send, Instruction::SendTake { .. }).then_some(slot),
                        )
                    }
                    Instruction::SendConst { constant } => (
                        self.code
                            .cache(position.frame.function)
                            .constants
                            .get(constant.index())?
                            .clone(),
                        None,
                    ),
                    _ => return None,
                };
                if matches!(value, Value::Object(_) | Value::Reference(_))
                    || !self.accepts_argument(function, 0, &value)
                {
                    return None;
                }
                (value, *dst, position.ip + 2, take)
            }
            _ => return None,
        };
        if let Some(mask) = facts.return_mask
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
        Some(self.finish_leaf(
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
