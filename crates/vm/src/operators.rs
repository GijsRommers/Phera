//! Borrowed arithmetic operands and amortised in-place string assignment.

use crate::calls::execution_loop::BatchExit;
use phera_bytecode::{BinaryOp, CastKind, IncDec, Instruction, Reg, UnaryOp};
use phera_extension_api::{Context, NativeError, NativeResult, PropertyPurpose};
use phera_value::Shared;
use phera_value::{StringComparisonStep, Value, to_string_value};

use crate::integer_arithmetic::{OverflowOperation, overflow_value};
use crate::string_comparison::{
    PendingComparison, begin_comparison, comparison_value, needs_comparison_step,
};
use crate::{Vm, ops};

impl Vm {
    /// Read a local before applying the literal, retaining undefined-variable warnings.
    /// An object can bring its own operators or run `__toString()`: the caller
    /// then leaves for `binary_with_strings`, as `Binary` does.
    pub(crate) fn execute_binary_int(
        &mut self,
        operator: BinaryOp,
        destination: Reg,
        left: Reg,
        right: i32,
    ) -> Result<Option<BatchExit>, NativeError> {
        let lhs = left;
        let left = self.read_local(lhs);
        if left.is_object() {
            return Ok(Some(BatchExit::Instruction(Instruction::BinaryInt {
                dst: destination,
                op: operator,
                lhs,
                rhs: right,
            })));
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let result = ops::binary(
            operator,
            &left,
            &Value::Int(right as i64),
            &mut diagnostics.buffer,
        );
        drop(diagnostics);
        self.store_result(destination, result?);
        Ok(None)
    }

    /// Borrow operands so arithmetic does not add array or string owners.
    pub(crate) fn execute_binary(
        &mut self,
        operator: BinaryOp,
        destination: Reg,
        lhs: Reg,
        rhs: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let frame = self
            .current()
            .ok_or_else(|| internal_error!("operator frame"))?;
        let lhs_slot = frame.slots(&self.registers).get(lhs.index());
        let left = lhs_slot.as_deref().and_then(Option::as_ref);
        let rhs_slot = frame.slots(&self.registers).get(rhs.index());
        let right = rhs_slot.as_deref().and_then(Option::as_ref);
        let (Some(left), Some(right)) = (left, right) else {
            return Ok(Some(BatchExit::UndefinedBinary {
                dst: destination,
                op: operator,
                lhs,
                rhs,
            }));
        };
        let left = left.deref();
        let right = right.deref();
        let result = match fast_numeric_binary(operator, &left, &right) {
            None if crate::object_operators::has_binary(&left, &right) => {
                return Ok(Some(BatchExit::Instruction(Instruction::Binary {
                    dst: destination,
                    op: operator,
                    lhs,
                    rhs,
                })));
            }
            Some(value) => Ok(value),
            None if needs_comparison_step(operator, &left, &right) => {
                if self.classes.has_property_views()
                    && matches!(
                        (&*left, &*right),
                        (Value::Array(_), Value::Array(_)) | (Value::Object(_), Value::Object(_))
                    )
                {
                    let (a, b) = ((*left).clone(), (*right).clone());
                    drop(left);
                    drop(right);
                    let step = self.step_comparison(|diagnostics, objects| {
                        begin_comparison(operator, &a, &b, diagnostics, objects)
                    })?;
                    return Ok(self.store_comparison(step, operator, destination));
                }
                let step = begin_comparison(
                    operator,
                    &left,
                    &right,
                    self.diagnostic_reporter.operator(),
                    &mut crate::object_comparison::compare_objects_without_context,
                );
                match step {
                    Ok(StringComparisonStep::Complete(order)) => {
                        Ok(comparison_value(operator, order))
                    }
                    Ok(
                        step
                        @ (StringComparisonStep::Cast(_) | StringComparisonStep::Initialize(_)),
                    ) => {
                        drop(left);
                        drop(right);
                        if self.diagnostic_reporter.has_pending() {
                            self.flush_operator_diagnostics();
                        }
                        return Ok(self.store_comparison(step, operator, destination));
                    }
                    Err(error) => Err(error),
                }
            }
            None => {
                if operator == BinaryOp::Concat && (left.is_object() || right.is_object()) {
                    return Ok(Some(BatchExit::Instruction(Instruction::Binary {
                        dst: destination,
                        op: operator,
                        lhs,
                        rhs,
                    })));
                }
                ops::binary(operator, &left, &right, self.diagnostic_reporter.operator())
            }
        };
        drop(left);
        drop(right);
        if self.diagnostic_reporter.has_pending() {
            self.flush_operator_diagnostics();
            self.store_result(destination, result?);
            return Ok(None);
        }
        self.set(destination, result?);
        Ok(None)
    }

    pub(crate) async fn binary_with_undefined_operand(
        &mut self,
        op: BinaryOp,
        destination: Reg,
        lhs: Reg,
        rhs: Reg,
    ) -> Result<(), NativeError> {
        let value = self.binary_of_undefined_operand(op, lhs, rhs).await?;
        self.set(destination, value);
        Ok(())
    }

    /// Warns about each operand that was never assigned, and goes on with null.
    pub(crate) async fn binary_of_undefined_operand(
        &mut self,
        op: BinaryOp,
        lhs: Reg,
        rhs: Reg,
    ) -> NativeResult {
        let (left, right) = match self.warn_missing_operands(op, lhs, rhs).await {
            Ok((left_missing, right_missing)) => (
                if left_missing {
                    Value::Null
                } else {
                    self.get(lhs)
                },
                if right_missing {
                    Value::Null
                } else {
                    self.get(rhs)
                },
            ),
            Err(thrown) => {
                let (left, right) = (self.get(lhs), self.get(rhs));
                return Err(self.failed_after_warning(op, &left, &right, thrown));
            }
        };
        self.settled_binary(op, left, right).await
    }

    async fn warn_missing_operands(
        &mut self,
        op: BinaryOp,
        lhs: Reg,
        rhs: Reg,
    ) -> Result<(bool, bool), NativeError> {
        // Zend emits `right < left` for `left > right` after compiling both
        // operand expressions in source order.
        if matches!(op, BinaryOp::Greater | BinaryOp::GreaterEqual) {
            let right = self.warn_missing_operand(rhs).await?;
            return Ok((self.warn_missing_operand(lhs).await?, right));
        }
        let left = self.warn_missing_operand(lhs).await?;
        Ok((left, self.warn_missing_operand(rhs).await?))
    }

    /// The error of an instruction whose warning's handler threw first. PHP
    /// does not name unsupported operands, nor a value that a property's type
    /// refuses, while an exception is on its way: `$o->count = $undefined`
    /// only throws what the handler threw.
    #[cold]
    pub(crate) fn chain_after_handler(
        &mut self,
        thrown: NativeError,
        error: NativeError,
    ) -> NativeError {
        match &error {
            NativeError::Throw { message, .. }
                if message.starts_with("Unsupported operand types")
                    || (message.starts_with("Cannot assign ")
                        && message.contains(" to property ")) =>
            {
                thrown
            }
            _ => self.chain_exceptions(thrown, error),
        }
    }

    /// The handler of an "Undefined variable" warning threw `thrown`. PHP goes
    /// on with null, so `$undefined % 0` still is a `DivisionByZeroError`, with
    /// `thrown` as its previous exception.
    #[cold]
    pub(crate) fn failed_after_warning(
        &mut self,
        op: BinaryOp,
        left: &Value,
        right: &Value,
        thrown: NativeError,
    ) -> NativeError {
        if left.is_object() || right.is_object() {
            return thrown;
        }
        // An operand that is not converted without a report, as the 1.5 of
        // `1.5 % $undefined`, ends the operator while an exception is on its way.
        let mut reports = phera_value::CollectDiagnostics::default();
        match ops::binary(op, left, right, &mut reports) {
            Err(error) if reports.entries.is_empty() => {
                self.chain_after_handler(thrown, error.into())
            }
            _ => thrown,
        }
    }

    /// Append directly to strings, including referenced strings, to retain amortized growth.
    pub(crate) fn assign_concat(&mut self, local: Reg, source: Reg) -> Result<bool, NativeError> {
        use crate::fast_values::{append_operand, assign_concat_plain};

        if let Some(frame) = self.current()
            && assign_concat_plain(&mut self.registers.tail_mut(frame.base()), local, source)
                == crate::fast::ScalarStep::Complete
        {
            return Ok(true);
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let source = to_string_value(&diagnostics.vm.operand(source), &mut diagnostics.buffer)?;
        let target = diagnostics
            .vm
            .current_slot_mut(local)
            .and_then(Option::as_mut);
        let changed = match target {
            Some(Value::Reference(reference)) => {
                let mut target = reference
                    .try_borrow_mut()
                    .map_err(|_| internal_error!("borrowed string"))?;
                append_operand(&mut target, &source)
            }
            Some(target) => append_operand(target, &source),
            None => false,
        };
        drop(diagnostics);
        if !changed && self.call_stack.memory.is_exceeded() {
            return Err(self.memory_error());
        }
        Ok(changed)
    }
}

/// Extended numeric fast path for floats, mixed int/float, and safe division,
/// called outside `scalar_step` (`value_step`, compound assignments, VM) so
/// `run_simple` stays a compact leaf loop.
#[inline]
pub(crate) fn fast_numeric_binary(
    operator: BinaryOp,
    left: &Value,
    right: &Value,
) -> Option<Value> {
    use BinaryOp::{
        Add, Divide, Equal, Greater, GreaterEqual, Identical, Less, LessEqual, Modulo, Multiply,
        NotEqual, NotIdentical, Subtract,
    };
    match (left, right) {
        (Value::Int(left), Value::Int(right)) => Some(match operator {
            Add => left
                .checked_add(*right)
                .map(Value::Int)
                .unwrap_or_else(|| overflow_value(OverflowOperation::Add, *left, *right)),
            Subtract => left
                .checked_sub(*right)
                .map(Value::Int)
                .unwrap_or_else(|| overflow_value(OverflowOperation::Subtract, *left, *right)),
            Multiply => left
                .checked_mul(*right)
                .map(Value::Int)
                .unwrap_or_else(|| overflow_value(OverflowOperation::Multiply, *left, *right)),
            Divide if *right != 0 => {
                if *left == i64::MIN && *right == -1 {
                    Value::Float(-(*left as f64))
                } else if *left % *right == 0 {
                    Value::Int(*left / *right)
                } else {
                    Value::Float(*left as f64 / *right as f64)
                }
            }
            Modulo if *right != 0 => Value::Int(if *right == -1 { 0 } else { left % right }),
            Less => Value::Bool(left < right),
            LessEqual => Value::Bool(left <= right),
            Greater => Value::Bool(left > right),
            GreaterEqual => Value::Bool(left >= right),
            Equal | Identical => Value::Bool(left == right),
            NotEqual | NotIdentical => Value::Bool(left != right),
            _ => return None,
        }),
        (Value::Double(left), Value::Double(right)) => Some(match operator {
            Add => Value::Float(left.get() + right.get()),
            Subtract => Value::Float(left.get() - right.get()),
            Multiply => Value::Float(left.get() * right.get()),
            Divide if right.get() != 0.0 => Value::Float(left.get() / right.get()),
            Less => Value::Bool(left.get() < right.get()),
            LessEqual => Value::Bool(left.get() <= right.get()),
            Greater => Value::Bool(left.get() > right.get()),
            GreaterEqual => Value::Bool(left.get() >= right.get()),
            Equal | Identical => Value::Bool(left.get() == right.get()),
            NotEqual | NotIdentical => Value::Bool(left.get() != right.get()),
            _ => return None,
        }),
        (Value::Double(left), Value::Int(right)) => {
            let right = *right as f64;
            Some(match operator {
                Add => Value::Float(left.get() + right),
                Subtract => Value::Float(left.get() - right),
                Multiply => Value::Float(left.get() * right),
                Divide if right != 0.0 => Value::Float(left.get() / right),
                Less => Value::Bool(left.get() < right),
                LessEqual => Value::Bool(left.get() <= right),
                Greater => Value::Bool(left.get() > right),
                GreaterEqual => Value::Bool(left.get() >= right),
                Equal => Value::Bool(left.get() == right),
                NotEqual => Value::Bool(left.get() != right),
                Identical => Value::Bool(false),
                NotIdentical => Value::Bool(true),
                _ => return None,
            })
        }
        (Value::Int(left), Value::Double(right)) => {
            let left = *left as f64;
            Some(match operator {
                Add => Value::Float(left + right.get()),
                Subtract => Value::Float(left - right.get()),
                Multiply => Value::Float(left * right.get()),
                Divide if right.get() != 0.0 => Value::Float(left / right.get()),
                Less => Value::Bool(left < right.get()),
                LessEqual => Value::Bool(left <= right.get()),
                Greater => Value::Bool(left > right.get()),
                GreaterEqual => Value::Bool(left >= right.get()),
                Equal => Value::Bool(left == right.get()),
                NotEqual => Value::Bool(left != right.get()),
                Identical => Value::Bool(false),
                NotIdentical => Value::Bool(true),
                _ => return None,
            })
        }
        (Value::Boolean(_) | Value::Int(_), Value::Boolean(_) | Value::Int(_)) => {
            boolean_arithmetic(operator, left, right)
        }
        _ => None,
    }
}

/// `$found += in_array($key, $keys)`: a boolean counts as 0 or 1, without a
/// diagnostic. Comparisons with a boolean compare truth instead.
#[inline(never)]
fn boolean_arithmetic(operator: BinaryOp, left: &Value, right: &Value) -> Option<Value> {
    let number = |value: &Value| match value {
        Value::Boolean(flag) => i64::from(flag.get()),
        Value::Int(number) => *number,
        _ => 0,
    };
    let (left, right) = (number(left), number(right));
    match operator {
        BinaryOp::Add => left.checked_add(right),
        BinaryOp::Subtract => left.checked_sub(right),
        BinaryOp::Multiply => left.checked_mul(right),
        _ => None,
    }
    .map(Value::Int)
}

/// The common scalar cases do not need PHP's general coercion machinery.
#[inline(always)]
pub(crate) fn fast_binary(operator: BinaryOp, left: &Value, right: &Value) -> Option<Value> {
    use BinaryOp::{
        Add, Equal, Greater, GreaterEqual, Identical, Less, LessEqual, Modulo, Multiply, NotEqual,
        NotIdentical, Subtract,
    };
    match (left, right) {
        (Value::Int(left), Value::Int(right)) => Some(match operator {
            Add => left
                .checked_add(*right)
                .map(Value::Int)
                .unwrap_or_else(|| overflow_value(OverflowOperation::Add, *left, *right)),
            Subtract => left
                .checked_sub(*right)
                .map(Value::Int)
                .unwrap_or_else(|| overflow_value(OverflowOperation::Subtract, *left, *right)),
            Multiply => left
                .checked_mul(*right)
                .map(Value::Int)
                .unwrap_or_else(|| overflow_value(OverflowOperation::Multiply, *left, *right)),
            Modulo if *right != 0 => Value::Int(if *right == -1 { 0 } else { left % right }),
            Less => Value::Bool(left < right),
            LessEqual => Value::Bool(left <= right),
            Greater => Value::Bool(left > right),
            GreaterEqual => Value::Bool(left >= right),
            Equal | Identical => Value::Bool(left == right),
            NotEqual | NotIdentical => Value::Bool(left != right),
            _ => return None,
        }),
        (Value::Double(left), Value::Double(right)) => Some(match operator {
            Add => Value::Float(left.get() + right.get()),
            Subtract => Value::Float(left.get() - right.get()),
            Multiply => Value::Float(left.get() * right.get()),
            Less => Value::Bool(left.get() < right.get()),
            LessEqual => Value::Bool(left.get() <= right.get()),
            Greater => Value::Bool(left.get() > right.get()),
            GreaterEqual => Value::Bool(left.get() >= right.get()),
            _ => return None,
        }),
        _ => None,
    }
}

impl Vm {
    /// Apply PHP conversions and emit their diagnostics before publishing the result.
    fn store_comparison(
        &mut self,
        step: StringComparisonStep,
        operator: BinaryOp,
        destination: Reg,
    ) -> Option<BatchExit> {
        match step {
            StringComparisonStep::Complete(order) => {
                self.store_result(destination, comparison_value(operator, order));
                None
            }
            work => Some(BatchExit::Compare(PendingComparison {
                work,
                operator,
                destination,
            })),
        }
    }

    /// `(array) $object` for an object of a class whose properties are all
    /// in its slots and its undeclared table: no hook, no native property
    /// view, no lazy state, nothing to run and nothing to report. The array
    /// is built from the slots at its final size. `None` for any other
    /// operand, which takes the general way.
    #[inline]
    fn plain_object_array(&self, source: Reg) -> Option<phera_value::PhpArray> {
        let operand = self.operand(source);
        let Value::Object(object) = &*operand else {
            return None;
        };
        self.plain_array_of(object)
    }

    pub(crate) fn plain_array_of(
        &self,
        object: &phera_value::Object,
    ) -> Option<phera_value::PhpArray> {
        let class = object
            .class
            .as_any()
            .downcast_ref::<crate::classes::Class>()?;
        // A closure has no properties to show; the general way makes its array.
        if class.name == "Closure"
            || class
                .property_facts()
                .has(crate::classes::property_facts::PropertyFacts::HOOKS)
            || (self.classes.has_lazy_objects && object.lazy_instance().is_some())
        {
            return None;
        }
        Some(object.to_cast_array())
    }

    pub(crate) fn execute_cast(
        &mut self,
        to: phera_bytecode::CastKind,
        destination: Reg,
        source: Reg,
    ) -> Result<(), NativeError> {
        if to == CastKind::Array
            && let Some(array) = self.plain_object_array(source)
        {
            self.set(destination, Value::from(array));
            return Ok(());
        }
        let value = self.get(source);
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let result = match to {
            CastKind::Bool => {
                Value::Bool(phera_value::cast_to_bool(&value, &mut diagnostics.buffer))
            }
            CastKind::Int => Value::Int(phera_value::to_int(&value, &mut diagnostics.buffer)?),
            CastKind::Float => {
                Value::Float(phera_value::to_float(&value, &mut diagnostics.buffer)?)
            }
            CastKind::String => phera_value::to_string_value(&value, &mut diagnostics.buffer)?,
            CastKind::Array => Value::from(match &value {
                // A closure has no properties to show: the array holds it.
                Value::Object(object) if object.class.name() == "Closure" => {
                    phera_value::PhpArray::from_values([value.clone()], 1)
                }
                Value::Object(object) => diagnostics
                    .vm
                    .object_properties(object, PropertyPurpose::ArrayCast)?,
                _ => phera_value::to_array(&value, &mut diagnostics.buffer),
            }),
            CastKind::Void => Value::Null,
            CastKind::Object => diagnostics.vm.cast_to_object(value)?,
        };
        drop(diagnostics);
        self.store_result(destination, result);

        Ok(())
    }
}

impl Vm {
    /// Preserve pre/post expression values while assigning through local references.
    pub(crate) fn execute_inc_dec(
        &mut self,
        mode: phera_bytecode::IncDec,
        destination: Reg,
        local: Reg,
    ) -> Result<(), NativeError> {
        let old = self.read_local(local);
        let increment = matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement);
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let native = if old.is_object() {
            let operator = if increment {
                BinaryOp::Add
            } else {
                BinaryOp::Subtract
            };
            diagnostics
                .vm
                .native_binary(operator, &old, &Value::Int(1))?
        } else {
            None
        };
        let value = if let Some(value) = native {
            Ok(value)
        } else if let Value::Int(integer) = old {
            let step = if increment { 1 } else { -1 };
            Ok(integer
                .checked_add(step)
                .map(Value::Int)
                .unwrap_or(Value::Float(integer as f64 + step as f64)))
        } else if increment {
            phera_value::increment(&old, &mut diagnostics.buffer)
        } else {
            phera_value::decrement(&old, &mut diagnostics.buffer)
        };
        drop(diagnostics);
        let value = value?;
        if let Some(limit) = crate::typed_increment::IntegerLimit::reached(&old, &value, mode)
            && let Value::Reference(cell) = self.raw_local(local)
        {
            self.check_increment_reference(&cell, limit)?;
        }
        let result = matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement).then_some(old);
        self.store_local(local, value, Some((destination, result)))
    }

    /// Increment or decrement a local variable whose expression result is dead
    /// (`IncLocalJump` slow path).
    pub(crate) fn execute_inc_dec_discard(
        &mut self,
        mode: phera_bytecode::IncDec,
        local: Reg,
    ) -> Result<(), NativeError> {
        let old = self.read_local(local);
        let increment = matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement);
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let native = if old.is_object() {
            let operator = if increment {
                BinaryOp::Add
            } else {
                BinaryOp::Subtract
            };
            diagnostics
                .vm
                .native_binary(operator, &old, &Value::Int(1))?
        } else {
            None
        };
        let value = if let Some(value) = native {
            Ok(value)
        } else if let Value::Int(integer) = old {
            let step = if increment { 1 } else { -1 };
            Ok(integer
                .checked_add(step)
                .map(Value::Int)
                .unwrap_or(Value::Float(integer as f64 + step as f64)))
        } else if increment {
            phera_value::increment(&old, &mut diagnostics.buffer)
        } else {
            phera_value::decrement(&old, &mut diagnostics.buffer)
        };
        drop(diagnostics);
        let value = value?;
        if let Some(limit) = crate::typed_increment::IntegerLimit::reached(&old, &value, mode)
            && let Value::Reference(cell) = self.raw_local(local)
        {
            self.check_increment_reference(&cell, limit)?;
        }
        self.store_local(local, value, None)
    }
}

impl Vm {
    /// Implements PHP AssignOp semantics outside the dispatch loop.
    pub(crate) fn execute_assign_op(
        &mut self,
        operator: BinaryOp,
        local: Reg,
        source: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let unassigned = |vm: &Self, register: Reg| {
            vm.current()
                .and_then(|frame| frame.slots(&vm.registers).get(register.index()))
                .is_some_and(|x| x.is_none())
        };
        // `$missing += $nowhere` reads variables that were never assigned.
        // The slow path warns once for each and lets an error handler run
        // before the result is stored, as PHP does.
        // A conversion warning can run PHP. Snapshot both operands and let
        // the handler run before committing the assignment. In particular,
        // do not convert the RHS speculatively and again on fallback.
        if unassigned(self, local)
            || unassigned(self, source)
            || (operator == BinaryOp::Concat
                && (self.operand(local).is_array()
                    || self.operand(source).is_array()
                    || self.concat_uses_object(local, source)))
        {
            return Ok(Some(BatchExit::Instruction(Instruction::AssignOp {
                op: operator,
                local,
                src: source,
            })));
        }
        let reference = self
            .current()
            .and_then(|frame| frame.slots(&self.registers).get(local.index()))
            .as_deref()
            .and_then(Option::as_ref)
            .is_some_and(Value::is_reference);
        if operator != phera_bytecode::BinaryOp::Concat && !reference {
            if operator == BinaryOp::Add
                && let Some(frame) = self.current()
                && assign_array_union(&mut self.registers.tail_mut(frame.base()), local, source)
            {
                return Ok(None);
            }
            return self.execute_binary(operator, local, local, source);
        }
        if operator == BinaryOp::Concat && self.assign_concat(local, source)? {
            return Ok(None);
        }
        // Only an object operand can overload the operator; the common case
        // keeps borrowing its operands.
        if self.operand(local).is_object() || self.operand(source).is_object() {
            let left = (*self.operand(local)).clone();
            let right = (*self.operand(source)).clone();
            if let Some(value) = self.native_binary(operator, &left, &right)? {
                self.store_local(local, value, None)?;
                return Ok(None);
            }
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let value = ops::binary(
            operator,
            &diagnostics.vm.operand(local),
            &diagnostics.vm.operand(source),
            &mut diagnostics.buffer,
        );
        drop(diagnostics);
        match value {
            Ok(value) => self.store_local(local, value, None)?,
            Err(error) => {
                let stored = self.raw_local(local);
                return Err(self.failed_element_update(&stored, operator, error.into()));
            }
        }
        Ok(None)
    }

    /// `(object) ['a' => 1]` has a property for each key, `(object) 5` has
    /// the property `scalar`.
    pub(crate) fn cast_to_object(&mut self, value: Value) -> NativeResult {
        if value.is_object() {
            return Ok(value);
        }
        let class = self
            .classes
            .get("stdClass")
            .ok_or_else(|| internal_error!("stdClass"))?;
        let object = self.classes.allocate(class);
        match value {
            Value::Null => {}
            Value::Array(array) => {
                for (key, value) in array.iter() {
                    let key = match key {
                        phera_value::ArrayKey::Int(index) => {
                            phera_value::ArrayKey::str(index.to_string())
                        }
                        key => key,
                    };
                    object.set(key, array.copy_element(value));
                }
            }
            value => {
                object.set(phera_value::ArrayKey::str("scalar"), value);
            }
        }
        Ok(Value::Object(object))
    }

    /// Implements PHP Unary semantics outside the dispatch loop.
    pub(crate) fn execute_unary(
        &mut self,
        destination: Reg,
        operator: UnaryOp,
        source: Reg,
    ) -> Result<(), NativeError> {
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let source_value = diagnostics.vm.get(source);
        if let Some(value) = diagnostics.vm.native_unary(operator, &source_value)? {
            drop(diagnostics);
            self.set(destination, value);
            return Ok(());
        }
        let value = ops::unary(
            operator,
            &diagnostics.vm.operand(source),
            &mut diagnostics.buffer,
        );
        drop(diagnostics);
        self.store_result(destination, value?);
        Ok(())
    }
}

/// Array `+=` extends the left array in place when it has a single owner.
/// A shared left side separates before the merge, just as on an element write.
#[inline(never)]
pub(crate) fn assign_array_union(
    slots: &mut crate::calls::registers::Tail<'_>,
    local: Reg,
    source: Reg,
) -> bool {
    if local == source {
        return matches!(
            slots.get(local.index()).as_deref(),
            Some(Some(Value::Array(_)))
        );
    }
    let Some((Value::Array(left), operand)) = slots.target_source(local, source) else {
        return false;
    };
    let Some(right) = operand.as_ref() else {
        return false;
    };
    let right = right.deref();
    let Value::Array(right) = &*right else {
        return false;
    };
    if !Shared::ptr_eq(left, right) {
        Shared::make_mut(left).merge_missing(right);
    }
    true
}
