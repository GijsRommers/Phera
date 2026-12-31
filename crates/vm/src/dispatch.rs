//! Cold instruction dispatch delegates PHP behavior to concern-specific handlers.

use phera_bytecode::Instruction;
use phera_extension_api::{LocalFuture, NativeError};
use phera_value::{Value, to_bool};

use crate::Vm;

/// Returning can finish a native callback boundary or the main script.
pub(crate) enum DispatchResult {
    Continue,
    Returned(Value),
}

impl DispatchResult {
    pub(crate) fn from_return(value: Option<Value>) -> Self {
        value.map_or(Self::Continue, Self::Returned)
    }
}

impl Vm {
    /// Only operations that can suspend leave the synchronous interpreter loop.
    pub(crate) async fn dispatch(
        &mut self,
        instruction: Instruction,
        stop: usize,
    ) -> Result<DispatchResult, NativeError> {
        use crate::magic_mutations::{PropertyMutation, WriteValue};
        use crate::property_hook_continuation::{
            ReadCompletion, ReferenceCompletion, WriteCompletion,
        };

        if self.pending_dimension.is_some() {
            return self.dispatch_object_operation(instruction).await;
        }

        match instruction {
            Instruction::InitUserCallback {
                callback,
                arguments,
            } => {
                Box::pin(self.autoload_user_callback(callback, arguments)).await?;
            }
            Instruction::GeneratorReturn { src } => {
                return self
                    .dispatched_return(
                        crate::calls::returns::DispatchedReturn::Generator(src),
                        stop,
                    )
                    .await;
            }
            Instruction::ReturnChecked { source } => {
                return self
                    .dispatched_return(
                        crate::calls::returns::DispatchedReturn::Checked(source),
                        stop,
                    )
                    .await;
            }
            Instruction::ReturnReference { src: source } => {
                return self
                    .dispatched_return(
                        crate::calls::returns::DispatchedReturn::Reference(source),
                        stop,
                    )
                    .await;
            }
            Instruction::Return { src: source } => {
                return self
                    .dispatched_return(crate::calls::returns::DispatchedReturn::Value(source), stop)
                    .await;
            }

            Instruction::Echo { src } => self.echo_converted(src).await?,
            Instruction::Cast { dst, src, .. } => {
                let value = self.get(src);
                let string = self.stringify_value(&value).await?;
                self.settle_diagnostics().await?;
                self.set(dst, Value::String(string));
            }
            Instruction::Binary { dst, op, lhs, rhs } => {
                let value = self
                    .settled_binary(op, self.get(lhs), self.get(rhs))
                    .await?;
                self.set(dst, value);
            }
            // An object on the left (see `execute_binary_int`).
            Instruction::BinaryInt { dst, op, lhs, rhs } => {
                let value = self
                    .settled_binary(op, self.get(lhs), Value::Int(rhs.into()))
                    .await?;
                self.set(dst, value);
            }
            Instruction::BinaryIntBranch {
                op,
                lhs,
                rhs,
                target,
            }
            | Instruction::BinaryIntBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                let when = matches!(instruction, Instruction::BinaryIntBranchIf { .. });
                let value = self
                    .settled_binary(op, self.get(lhs), Value::Int(rhs.into()))
                    .await?;
                if to_bool(&value) == when {
                    self.jump(target)?;
                }
            }
            Instruction::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            } => {
                // Reached through the general handler, which found both
                // operands set; read them the same way there.
                let left = self.read_local(lhs);
                let right = self.read_local(rhs);
                let value = self.settled_binary(op, left, right).await?;
                if !to_bool(&value) {
                    self.jump(target)?;
                }
            }
            Instruction::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                let left = self.read_local(lhs);
                let right = self.read_local(rhs);
                let value = self.settled_binary(op, left, right).await?;
                if to_bool(&value) {
                    self.jump(target)?;
                }
            }
            Instruction::ArrayFill {
                array,
                src,
                position,
            } => {
                let missing = self.warn_missing_operand(src).await?;
                self.array_fill(array, position, (!missing).then_some(src))?;
            }
            Instruction::ArraySet { array, key, src }
            | Instruction::ArraySetReference { array, key, src } => {
                let mode = if matches!(instruction, Instruction::ArraySetReference { .. }) {
                    crate::arrays::ArrayWrite::Reference
                } else {
                    crate::arrays::ArrayWrite::Element
                };
                self.array_write_with_warning(array, key, src, mode).await?;
            }
            Instruction::AssignOp { op, local, src }
            | Instruction::AssignOpTake { op, local, src } => {
                // PHP reads the right side first, so when both are
                // undefined its warning comes first.
                let right = self.read_local(src);
                let missing = self.is_missing_operand(local);
                let mut left = self.read_local(local);
                let same = self.is_same_variable(local, src);
                // An "Undefined variable" warning reaches the script's error
                // handler before the result is stored. The handler may unset
                // or assign the variable; the result still replaces it.
                if !self.error_handlers.pending.is_empty()
                    && let Err(thrown) = self.drain_error_handlers().await
                {
                    if missing {
                        self.set(local, Value::Null);
                    }
                    // Only the variable was read: PHP goes on with null.
                    let quiet = &mut phera_value::NoDiagnostics;
                    return Err(match crate::ops::binary(op, &left, &right, quiet) {
                        Ok(value) => {
                            self.assign_local(local, value)?;
                            thrown
                        }
                        Err(_) => self.failed_after_warning(op, &left, &right, thrown),
                    });
                }
                // The read made the variable null, which is what it stays
                // when the operator throws.
                if missing {
                    self.set(local, Value::Null);
                }
                // `$a .= $a` converts the array or object once.
                let right = if same && op == phera_bytecode::BinaryOp::Concat {
                    left = Value::String(self.stringify_value(&left).await?);
                    self.settle_diagnostics().await?;
                    left.clone()
                } else {
                    right
                };
                let value = match self.settled_binary(op, left, right).await {
                    Ok(value) => value,
                    Err(error) => {
                        let stored = self.raw_local(local);
                        return Err(self.failed_element_update(&stored, op, error));
                    }
                };
                self.assign_local(local, value)?;
                if matches!(instruction, Instruction::AssignOpTake { .. }) {
                    self.clear_local(src)?;
                }
            }
            Instruction::Move { dst, .. } => self.read_offsets_of_undefined(dst).await?,
            Instruction::Assign { local, src } => {
                let value = self.coerce_stringable(self.get(src)).await?;
                self.assign_local(local, value.clone())?;
                self.set_cast_assignment_result(src, value);
            }
            Instruction::CheckReturn { source } => {
                let value = self.checked_return(self.raw_local(source)).await?;
                self.set(source, value);
            }
            Instruction::Fetch { dst, path, mode }
            | Instruction::FetchIndex {
                dst, path, mode, ..
            }
            | Instruction::FetchProp {
                dst, path, mode, ..
            } => {
                self.read_property_path(self.path(path)?, mode, ReadCompletion::Fetch(dst))
                    .await?;
            }
            Instruction::SendPath { path } => self.send_magic_place(&self.path(path)?).await?,
            Instruction::AssignPath { path, src } | Instruction::AssignProp { path, src, .. } => {
                let place = self.path(path)?;
                let value = self.get(src).deref().clone();
                if self.may_cast_typed_reference(&value)
                    && place.steps()?.next().is_some()
                    && !place.has_properties()?
                {
                    if let Some(value) = self.assign_indexed_stringable(&place, value).await? {
                        self.set_cast_assignment_result(src, value);
                    }
                    return Ok(DispatchResult::Continue);
                }
                let static_cast = self.cast_static_property_value(&place, &value).await?;
                self.mutate_property_path(
                    place,
                    PropertyMutation::Write(
                        WriteValue::evaluated(static_cast.clone().unwrap_or(value)),
                        crate::access_mode::Binding::ByValue,
                    ),
                    WriteCompletion::Cast(src, static_cast),
                )
                .await?;
            }
            Instruction::AssignPathFromLocal { path, src, dst } => {
                self.mutate_property_path(
                    self.path(path)?,
                    PropertyMutation::Write(
                        WriteValue::local(src, dst),
                        crate::access_mode::Binding::ByValue,
                    ),
                    WriteCompletion::Local(dst),
                )
                .await?;
            }
            Instruction::AssignOpPath { op, dst, path, src } => {
                self.read_property_path(
                    self.path(path)?,
                    phera_bytecode::FetchMode::Read,
                    ReadCompletion::AssignOp(op, dst, src),
                )
                .await?
            }
            Instruction::IncDecPath { mode, dst, path }
            | Instruction::IncDecProp {
                mode, dst, path, ..
            } => {
                self.read_property_path(
                    self.path(path)?,
                    phera_bytecode::FetchMode::Read,
                    ReadCompletion::IncDec(mode, dst),
                )
                .await?
            }
            Instruction::MakeReference { dst, path } => {
                self.reference_property_path(self.path(path)?, ReferenceCompletion::Fetch(dst))
                    .await?;
            }
            Instruction::BindReference { path, src } => {
                let value = self.raw_local(src);
                self.mutate_property_path(
                    self.path(path)?,
                    PropertyMutation::Write(
                        WriteValue::evaluated(value),
                        crate::access_mode::Binding::ByReference,
                    ),
                    WriteCompletion::Discard,
                )
                .await?;
            }
            Instruction::UnsetPath { path } => {
                self.mutate_property_path(
                    self.path(path)?,
                    PropertyMutation::Unset,
                    WriteCompletion::Discard,
                )
                .await?;
            }
            Instruction::Clone { dst, src, with } => self.clone_instruction(dst, src, with).await?,
            Instruction::Exit { src: source } => {
                return self.exit_value(source).await.map(DispatchResult::Returned);
            }
            Instruction::Eval { dst, source } => self.eval(dst, source).await?,
            Instruction::YieldFrom { dst, src } => {
                self.refuse_missing_operand(src, crate::generators::not_delegable)
                    .await?;
                if self.runs_looped_generator() {
                    Box::pin(self.delegate_from_looped(dst, src)).await?;
                }
            }
            Instruction::Include {
                dst: destination,
                path,
                kind,
            } => self.include(destination, path, kind).await?,
            _ => return self.dispatch_object_operation(instruction).await,
        }
        Ok(DispatchResult::Continue)
    }

    /// The PHP interpreter's common suspension state need not hold the futures for object hooks.
    #[cold]
    fn dispatch_object_operation(
        &mut self,
        instruction: Instruction,
    ) -> LocalFuture<'_, Result<DispatchResult, NativeError>> {
        Box::pin(async move {
            if self.pending_dimension.is_some() {
                self.dispatch_dimension(instruction).await?;
                return Ok(DispatchResult::Continue);
            }
            match instruction {
                // `function f(string $name = new Name)` with `__toString()`.
                Instruction::CheckType { local, ty } => {
                    let value = self.get(local);
                    if value.is_object() {
                        let text = self.coerce_stringable(value).await?;
                        self.assign_local(local, text)?;
                    } else {
                        self.autoload_callable(&value).await?;
                        self.check_local_type(local, ty)?;
                    }
                }
                Instruction::ArraySpread { array, src } => {
                    self.spread_traversable(
                        src,
                        crate::traversable_unpack::SpreadTarget::Array(array),
                    )
                    .await?;
                }
                Instruction::SendSpread { src } => {
                    self.spread_traversable(
                        src,
                        crate::traversable_unpack::SpreadTarget::Arguments,
                    )
                    .await?;
                }
                Instruction::IterStart { iter, src, .. } => {
                    let subject = self.get(src);
                    if let Value::Object(object) = &subject
                        && object.lazy().is_some()
                    {
                        self.lazy_iterator(iter, None, object.clone()).await?;
                        return Ok(DispatchResult::Continue);
                    }
                    if matches!(&subject, Value::Object(object) if crate::generators::generator_object(object)
                        || crate::iterator_objects::is_aggregate(object))
                    {
                        self.discard_generator_temporary(src);
                    }
                    self.start_traversable(iter, subject, false).await?;
                }
                Instruction::IterStartReference {
                    iter,
                    subject,
                    path,
                    copied,
                    ..
                } => {
                    let place = self.path(path)?;
                    if place.has_properties()? {
                        self.reference_property_path(
                            place,
                            crate::property_hook_continuation::ReferenceCompletion::Foreach(
                                iter, subject,
                            ),
                        )
                        .await?;
                        if copied {
                            self.expect_copies(iter);
                        }
                    } else {
                        let value = self.get(subject);
                        if let Value::Object(object) = &value
                            && object.lazy().is_some()
                        {
                            self.lazy_iterator(iter, Some(subject), object.clone())
                                .await?;
                            return Ok(DispatchResult::Continue);
                        }
                        self.set(subject, Value::Null);
                        self.start_traversable(iter, value, true).await?;
                    }
                }
                Instruction::IterNext { iter, value, end } => {
                    self.next_traversable(iter, None, value, end).await?;
                }
                Instruction::IterNextKeyed {
                    iter,
                    key,
                    value,
                    end,
                } => {
                    self.next_traversable(iter, Some(key), value, end).await?;
                }
                _ => return Err(internal_error!("unimplemented instruction")),
            }
            Ok(DispatchResult::Continue)
        })
    }
}
