//! Compound and increment instructions perform a read followed by a write
//! when a property is overloaded, for example `$object->counter++`.

use phera_bytecode::{BinaryOp, IncDec, Reg, Step};
use phera_extension_api::NativeError;
use phera_value::Value;

use crate::access_mode::{Binding, Mutation};
use crate::magic_mutations::{PropertyMutation, WriteValue};
use crate::magic_places::{ReadPlace, UpdateTarget};
use crate::magic_property_write::SelectedWrite;
use crate::path_update::property_name;
use crate::property_hook_continuation::{HookContinuation, WriteCompletion};
use crate::typed_references::path_reference;
use crate::types::{converted, own_type};
use crate::{AccessPath, Vm};

impl Vm {
    /// How many diagnostics finding the place raised that do not keep the
    /// update from being stored. PHP creates a missing property before it
    /// warns about it, and goes on when the handler throws; it gives up
    /// on a missing element.
    fn raised_by_place(&self, place: &AccessPath) -> Result<usize, NativeError> {
        Ok(match place.steps()?.last() {
            Some(Step::Property(_) | Step::DynamicProperty(_)) => self.error_handlers.pending.len(),
            _ => 0,
        })
    }

    /// `source` is `None` for a variable without a value that was reported.
    pub(crate) async fn finish_magic_assign_op(
        &mut self,
        place: &AccessPath,
        left: ReadPlace,
        operator: BinaryOp,
        destination: Reg,
        source: Option<Reg>,
    ) -> Result<(), NativeError> {
        if self.raised_by_place(place)? == 0 {
            self.settle_diagnostics().await?;
        }
        // A handler that throws for the operand does not end the operator.
        let right = source.map_or(Value::Null, |source| self.read_local(source));
        let raised = self.error_handlers.pending.len();
        let calculated = self.binary_with_strings(operator, left.value, right).await;
        let value = match calculated {
            Ok(value) => value,
            Err(error) => {
                return Err(self
                    .failed_place_update(place, left.target, operator, error)
                    .await);
            }
        };
        if self.error_handlers.pending.len() > raised {
            self.drain_error_handlers().await?;
        }
        self.finish_path_update(
            place,
            left.target,
            value.clone(),
            WriteCompletion::Stored(destination, value),
        )
        .await
    }

    pub(crate) async fn finish_magic_inc_dec(
        &mut self,
        place: &AccessPath,
        target: ReadPlace,
        mode: IncDec,
        destination: Reg,
    ) -> Result<(), NativeError> {
        let old = target.value;
        let raised = self.raised_by_place(place)?;
        let counted = {
            let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
            match mode {
                IncDec::PreIncrement | IncDec::PostIncrement => {
                    phera_value::increment(&old, &mut diagnostics.buffer)
                }
                IncDec::PreDecrement | IncDec::PostDecrement => {
                    phera_value::decrement(&old, &mut diagnostics.buffer)
                }
            }
        };
        let value = match counted {
            Ok(value) => value,
            Err(error) => {
                return Err(self.failed_increment(target.target.as_ref(), error.into()));
            }
        };
        if self.error_handlers.pending.len() > raised {
            self.drain_error_handlers().await?;
        }
        if let Some(limit) = crate::typed_increment::IntegerLimit::reached(&old, &value, mode) {
            match &target.target {
                Some(UpdateTarget::Resolved { register, keys }) => {
                    self.check_increment_place(place, *register, keys, limit)?;
                }
                Some(UpdateTarget::Property { object, key }) => {
                    self.check_increment_property(object, key, limit)?;
                }
                Some(UpdateTarget::Indirect { root, keys }) => {
                    self.check_increment_target(root, keys, limit)?;
                }
                _ => {}
            }
        }
        let completion = match mode {
            IncDec::PostIncrement | IncDec::PostDecrement => {
                WriteCompletion::Update(destination, old)
            }
            IncDec::PreIncrement | IncDec::PreDecrement => {
                WriteCompletion::Stored(destination, value.clone())
            }
        };
        self.finish_path_update(place, target.target, value, completion)
            .await
    }

    /// Whether the read of `$object->name += 1` has told the program that
    /// `name` is a static property. `__get` reads a property that is not
    /// there without that notice.
    fn read_gave_static_notice(
        &self,
        object: &phera_value::Object,
        key: &phera_value::ArrayKey,
    ) -> bool {
        self.classes.for_object(object).is_some_and(|class| {
            !class.static_properties.is_empty()
                && (class.magic.as_ref().is_none_or(|magic| magic.get.is_none()) || object.has(key))
        })
    }

    /// An indirect update writes through the original __get result, including
    /// its reference identity. Rewalking the PHP path would run __get again.
    async fn finish_path_update(
        &mut self,
        place: &AccessPath,
        target: Option<UpdateTarget>,
        value: Value,
        completion: WriteCompletion,
    ) -> Result<(), NativeError> {
        match target {
            Some(UpdateTarget::Resolved { register, keys }) => {
                if keys.is_empty() {
                    let converted =
                        self.finish_indexed_update(place, Some(register), *keys, value)?;
                    self.finish_converted().await?;
                    completion.finish(self, converted);
                    return Ok(());
                }
                let current = self.read_root(register, crate::access_mode::Missing::Silent);
                let mut value = value;
                let given = own_type(&value);
                let raised = self.error_handlers.pending.len();
                if self.has_typed_references()
                    && let Some(held) = path_reference(&current, &keys)
                {
                    self.convert_for_reference(&held, &mut value);
                }
                if !self.validate_property_mutation(current, &keys, &mut value, Mutation::Assign)? {
                    let checked = converted(given, &value);
                    let held = self
                        .run_handlers_first(raised, &checked, (register, &keys))
                        .await?;
                    let written = match held {
                        Some(held) => self.write_held(held.of_update(), value)?,
                        None => self.write_resolved_place(
                            place,
                            register,
                            *keys,
                            value,
                            Binding::ByValue,
                        )?,
                    };
                    self.finish_converted().await?;
                    completion.finish(self, written.or(checked));
                    return Ok(());
                }
            }
            Some(UpdateTarget::Indirect { root, keys }) => {
                let converted = self.update_detached_place(root, &keys, value).await?;
                completion.finish(self, converted);
                return Ok(());
            }
            Some(UpdateTarget::Dimension(object, offset)) => {
                self.dimension_set(object, offset, value).await?;
            }
            Some(UpdateTarget::Property { object, key }) => {
                let noticed = self.read_gave_static_notice(&object, &key);
                let updating_at = noticed.then(|| self.call_stack.depth());
                let outer =
                    std::mem::replace(&mut self.diagnostic_reporter.updating_at, updating_at);
                let held = self
                    .has_typed_references()
                    .then(|| self.property_slot(&object, &property_name(&key)).0)
                    .flatten()
                    .and_then(|stored| self.held_by_type(&stored))
                    .map(|held| (held, value.clone()));
                let raised = self.error_handlers.pending.len();
                let given = own_type(&value);
                let mut value = value;
                if let Some((held, _)) = &held {
                    self.convert_for_reference(held, &mut value);
                }
                let checked = converted(given, &value);
                if self.reports_first(raised, &checked)
                    && let Err(error) = self.drain_error_handlers().await
                {
                    self.diagnostic_reporter.updating_at = outer;
                    return Err(error);
                }
                let setter = self.plan_selected_property_write(object, key, value).await;
                self.diagnostic_reporter.updating_at = outer;
                let setter = match (setter, held) {
                    (Err(error), Some((held, value))) => {
                        return Err(self.refused_update(&held, value, error));
                    }
                    (setter, _) => setter?,
                };
                let setter = match setter {
                    SelectedWrite::Setter(setter) => setter,
                    SelectedWrite::Written(converted) => {
                        completion.finish(self, converted.or(checked));
                        return Ok(());
                    }
                };
                return self
                    .suspend_for_hook(
                        setter.function,
                        setter.object,
                        Some(setter.argument),
                        HookContinuation::Written {
                            local: None,
                            completion,
                        },
                    )
                    .await;
            }
            None => {
                return self
                    .mutate_property_path(
                        place.clone(),
                        PropertyMutation::Write(WriteValue::evaluated(value), Binding::ByValue),
                        completion,
                    )
                    .await;
            }
        }
        completion.finish(self, None);
        Ok(())
    }
}
