//! Writes through overloaded elements preserve PHP's get/set and reference rules.
//!
//! ```php
//! $store[$key] += 1;   // get followed by set
//! $store[$key]['x'] = 3; // only the returned reference or object can change
//! ```

use phera_value::Shared;
use std::cell::RefCell;

use phera_bytecode::{BinaryOp, IncDec, Instruction, Step};
use phera_extension_api::{
    DimensionReferenceMode, NativeError, NativePropertyMutation, NativePropertyRead, NativeResult,
};
use phera_value::Value;

use crate::{
    AccessPath, Vm,
    access_mode::{Creation, Missing, Mutation},
    dimensions::DimensionPath,
    path_update::{PathKey, PropertyWrite, separate_walked},
};

enum Write {
    Assign(Value),
    Bind(Value),
    Unset,
    Compound(BinaryOp, Value),
    Increment(IncDec),
    Reference,
}

impl Vm {
    #[cold]
    pub(crate) fn prepare_dimension_instruction(
        &mut self,
        instruction: Instruction,
    ) -> Result<bool, NativeError> {
        let path = match instruction {
            Instruction::AssignPathFromLocal { path, .. }
            | Instruction::MakeReference { path, .. }
            | Instruction::BindReference { path, .. }
            | Instruction::SendPath { path }
            | Instruction::UnsetPath { path } => self.path(path)?,
            Instruction::AppendLocal { local, .. } => AccessPath::local(local).with_append(),
            _ => return Ok(false),
        };
        self.prepare_dimension(&path)
    }

    /// Finds an object with `ArrayAccess` where a key of `place` meets it,
    /// so that the instruction runs as a dimension of that object.
    ///
    /// Only a path of arrays and keys needs this: the general tier reads and
    /// writes it without calling PHP code. A path with a property step goes
    /// to the asynchronous tier whatever it holds (`dispatch`), whose walk
    /// checks each object it meets at a key itself (`magic_places`,
    /// `magic_mutations`, `magic_references`), so it is not walked here.
    #[cold]
    pub(crate) fn prepare_dimension(&mut self, place: &AccessPath) -> Result<bool, NativeError> {
        if !self.classes.has_dimensions || place.has_properties()? {
            return Ok(false);
        }
        self.prepare_any_dimension(place)
    }

    /// [`Vm::prepare_dimension`] for a path with property steps too. An
    /// increment needs it: the asynchronous tier would write the element
    /// back with `offsetSet`, where PHP gives the indirect modification
    /// notice the dimension path gives.
    #[cold]
    pub(crate) fn prepare_any_dimension(
        &mut self,
        place: &AccessPath,
    ) -> Result<bool, NativeError> {
        if !self.classes.has_dimensions {
            return Ok(false);
        }
        let mut steps = place.steps()?;
        let Some(first) = steps.next() else {
            return Ok(false);
        };
        let second = steps.next();
        if second.is_none()
            && !matches!(
                first,
                phera_bytecode::Step::Index(_) | phera_bytecode::Step::Append
            )
        {
            return Ok(false);
        }
        if second.is_some()
            && !matches!(
                first,
                phera_bytecode::Step::Index(_) | phera_bytecode::Step::Append
            )
            && !matches!(
                second,
                Some(phera_bytecode::Step::Index(_) | phera_bytecode::Step::Append)
            )
            && !steps.any(|step| {
                matches!(
                    step,
                    phera_bytecode::Step::Index(_) | phera_bytecode::Step::Append
                )
            })
        {
            return Ok(false);
        }
        let Some(register) = self.base_register(place, Creation::Existing, Missing::Silent)? else {
            return Ok(false);
        };
        // Fast zero-clone exit for the overwhelmingly common `$arr[$k]` / `$arr[]`
        // single-step access on a plain `Value::Array` (never an `ArrayAccess` object).
        if second.is_none()
            && let Some(frame) = self.current()
            && let Some(Some(slot)) = frame
                .slots(&self.registers)
                .get(register.index())
                .as_deref()
            && matches!(slot, Value::Array(_))
        {
            return Ok(false);
        }
        self.pending_dimension = self.find_dimension(self.get(register), place.steps()?)?;
        Ok(self.pending_dimension.is_some())
    }

    pub(crate) async fn dispatch_dimension(
        &mut self,
        instruction: Instruction,
    ) -> Result<(), NativeError> {
        let path = self
            .pending_dimension
            .take()
            .ok_or_else(|| internal_error!("missing overloaded dimension"))?;
        let (write, destination) = match instruction {
            Instruction::Fetch { dst, mode, .. }
            | Instruction::FetchIndex { dst, mode, .. }
            | Instruction::FetchProp { dst, mode, .. } => {
                let value = self.fetch_dimension(path, mode).await?;
                self.set(dst, value);
                return Ok(());
            }
            Instruction::AssignPath { src, .. } | Instruction::AssignProp { src, .. } => {
                (Write::Assign(self.get(src)), None)
            }
            Instruction::AssignPathFromLocal { src, dst, .. } => {
                let value = self.read_root(src, Missing::Warn);
                self.write_dimension_path(path, Write::Assign(value.clone()))
                    .await?;
                self.set(dst, value);
                return Ok(());
            }
            Instruction::AppendLocal { src, .. } => (Write::Assign(self.read_local(src)), None),
            Instruction::AssignOpPath { op, dst, src, .. } => {
                (Write::Compound(op, self.read_local(src)), Some(dst))
            }
            Instruction::IncDecPath { mode, dst, .. }
            | Instruction::IncDecProp { mode, dst, .. } => (Write::Increment(mode), Some(dst)),
            Instruction::MakeReference { dst, .. } => (Write::Reference, Some(dst)),
            Instruction::BindReference { src, .. } => {
                let value = self
                    .current()
                    .and_then(|frame| frame.slots(&self.registers).get(src.index()))
                    .as_deref()
                    .and_then(Option::as_ref)
                    .cloned()
                    .unwrap_or_default();
                (Write::Bind(value), None)
            }
            Instruction::UnsetPath { .. } => (Write::Unset, None),
            Instruction::SendPath { .. } => {
                self.send_dimension(path).await?;
                return Ok(());
            }
            _ => return Err(internal_error!("overloaded dimension instruction")),
        };
        let value = self.write_dimension_path(path, write).await?;
        if let Some(destination) = destination {
            self.set(destination, value);
        }
        Ok(())
    }

    pub(crate) async fn mutate_property_dimension(
        &mut self,
        path: DimensionPath,
        mutation: crate::magic_mutations::PropertyMutation,
    ) -> NativeResult {
        use crate::access_mode::Binding;
        use crate::magic_mutations::PropertyMutation;
        let write = match mutation {
            PropertyMutation::Write(value, Binding::ByValue) => {
                Write::Assign(value.into_value(self))
            }
            PropertyMutation::Write(value, Binding::ByReference) => {
                Write::Bind(value.into_value(self))
            }
            PropertyMutation::Unset => Write::Unset,
        };
        self.write_dimension_path(path, write).await
    }

    pub(crate) async fn reference_property_dimension(
        &mut self,
        path: DimensionPath,
    ) -> NativeResult {
        self.write_dimension_path(path, Write::Reference).await
    }

    async fn send_dimension(&mut self, path: DimensionPath) -> Result<(), NativeError> {
        let view = crate::calls::call_view::CallView::top(&self.code, &self.call_stack)?;
        let index = view.argument_index()?;
        let parameters = view.parameters();
        let reference = parameters
            .receiving(index)
            .is_some_and(|parameter| parameters.by_reference(parameter))
            || (index == 0 && view.is_extract());
        let value = if reference {
            self.write_dimension_path(path, Write::Reference).await?
        } else {
            self.fetch_dimension(path, phera_bytecode::FetchMode::Read)
                .await?
        };
        self.store_sent_value(index, value)
    }

    async fn write_dimension_path(
        &mut self,
        mut path: DimensionPath,
        write: Write,
    ) -> NativeResult {
        loop {
            if path.suffix.is_empty() {
                return self.write_dimension(path, write).await;
            }
            let mode = match write {
                Write::Unset => DimensionReferenceMode::Unset,
                Write::Compound(..) | Write::Increment(_) => DimensionReferenceMode::ReadWrite,
                _ => DimensionReferenceMode::Write,
            };
            let returned = match self.dimension_reference(&path.object, path.offset.clone(), mode) {
                Some(result) => {
                    let result = result?;
                    if mode == DimensionReferenceMode::Unset && result.is_null() {
                        return Ok(Value::Null);
                    }
                    result
                }
                None => self.dimension_get(path.object.clone(), path.offset).await?,
            };
            if !returned.is_reference() && !returned.is_object() {
                self.indirect_dimension_notice(&path.object);
            }
            if matches!(write, Write::Bind(_)) {
                self.check_bound_element(&returned, path.suffix.iter().copied())?;
            }
            let Some((returned, suffix)) = self
                .write_native_properties(returned, &path.suffix, &write)
                .await?
            else {
                return Ok(Value::Null);
            };
            if let Some(next) =
                self.find_dimension(returned.deref().clone(), suffix.iter().copied())?
            {
                path = next;
                continue;
            }
            if matches!(write, Write::Unset) {
                return self.unset_in_returned_value(returned, suffix);
            }
            return self.mutate_returned_value(returned, suffix, write);
        }
    }

    /// Follow object-valued native getters after an overloaded dimension.
    async fn write_native_properties<'a>(
        &mut self,
        mut receiver: Value,
        mut suffix: &'a [Step],
        write: &Write,
    ) -> Result<Option<(Value, &'a [Step])>, NativeError> {
        while let Some((&Step::Property(name), rest)) = suffix.split_first() {
            let Value::Object(object) = receiver.deref().clone() else {
                break;
            };
            let Some(access) = self
                .classes
                .for_object(&object)
                .and_then(|class| class.property_access)
            else {
                break;
            };
            let name = self.name(name)?.to_owned();
            if rest.is_empty() {
                let converted;
                let mutation = match write {
                    Write::Assign(value) => {
                        converted = self
                            .native_string_assignment(access, &object, &name, value)
                            .await?;
                        NativePropertyMutation::Assign(converted.as_ref().unwrap_or(value))
                    }
                    Write::Unset => NativePropertyMutation::Unset,
                    _ => break,
                };
                if (access.mutate)(self, &object, &name, mutation)? {
                    return Ok(None);
                }
                break;
            }
            let Some(next) = (access.read)(self, &object, &name, NativePropertyRead::Update)?
            else {
                break;
            };
            if !next.is_object() {
                break;
            }
            receiver = next;
            suffix = rest;
        }
        Ok(Some((receiver, suffix)))
    }

    async fn write_dimension(&mut self, path: DimensionPath, write: Write) -> NativeResult {
        let DimensionPath { object, offset, .. } = path;
        match write {
            Write::Assign(value) => {
                self.dimension_set(object, offset, value).await?;
                Ok(Value::Null)
            }
            Write::Unset => {
                self.dimension_unset(object, offset).await?;
                Ok(Value::Null)
            }
            Write::Compound(operator, right) => {
                let left = self.dimension_get(object.clone(), offset.clone()).await?;
                let result = self.dimension_binary(operator, &left, &right)?;
                self.dimension_set(object, offset, result.clone()).await?;
                Ok(result)
            }
            Write::Bind(value) => match self.bind_dimension(&object, offset.clone(), value) {
                Some(result) => result.map(|()| Value::Null),
                None => {
                    let value = self.dimension_get(object.clone(), offset).await?;
                    if !value.is_reference() && !value.is_object() {
                        self.indirect_dimension_notice(&object);
                    }
                    Err(NativeError::error(
                        "Cannot assign by reference to an array dimension of an object",
                    ))
                }
            },
            write => {
                let mode = if matches!(write, Write::Increment(_)) {
                    DimensionReferenceMode::ReadWrite
                } else {
                    DimensionReferenceMode::Write
                };
                let value = match self.dimension_reference(&object, offset.clone(), mode) {
                    Some(result) => result?,
                    None => self.dimension_get(object.clone(), offset).await?,
                };
                if !value.is_reference() && !value.is_object() {
                    self.indirect_dimension_notice(&object);
                }
                match write {
                    Write::Reference => Ok(make_cell(value)),
                    Write::Increment(mode) => {
                        let (updated, result) = self.increment_dimension(&value, mode)?;
                        if let Value::Reference(reference) = value {
                            if matches!(updated, Value::Double(_)) {
                                let old = reference
                                    .try_borrow()
                                    .map_err(|_| internal_error!("borrowed dimension"))?;
                                if let Some(limit) = crate::typed_increment::IntegerLimit::reached(
                                    &old, &updated, mode,
                                ) {
                                    self.check_increment_reference(&reference, limit)?;
                                }
                            }
                            let updated = self.check_reference_assignment(&reference, updated)?;
                            *reference
                                .try_borrow_mut()
                                .map_err(|_| internal_error!("borrowed dimension"))? = updated;
                        }
                        Ok(result)
                    }
                    _ => Err(internal_error!("overloaded dimension write")),
                }
            }
        }
    }

    /// `unset($rows['first']['name'])` where `$rows['first']` came from
    /// `offsetGet()`. A value without a reference is a copy, so this changes
    /// nothing outside it, but PHP checks every level all the same.
    fn unset_in_returned_value(&mut self, mut root: Value, steps: &[Step]) -> NativeResult {
        let mut current = root.clone();
        let mut keys = crate::inline_stack::InlineStack::new();
        for (index, &step) in steps.iter().enumerate() {
            let key = if let Step::Index(register) = step {
                let next = steps.get(index + 1).copied();
                let key = match self.unset_index_key(&current, register, next) {
                    Ok(Some(key)) => key,
                    ended => {
                        drop(current);
                        separate_walked(&mut root, keys.iter());
                        return ended.map(|_| Value::Null);
                    }
                };
                current = crate::place_mutation::stored_element(&current, &key);
                PathKey::Index(Some(key))
            } else {
                let plain = current.deref().clone();
                current = plain;
                self.property_path_key(step, &mut current)?
            };
            keys.push(key);
        }
        let plain = root.deref().clone();
        self.validate_property_mutation(plain, &keys, &mut Value::Null, Mutation::Unset)?;
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        crate::path_update::update(
            &mut root,
            &keys,
            Value::Null,
            Mutation::Unset,
            &mut diagnostics.buffer,
            &diagnostics.vm.property_references,
        )?;
        Ok(Value::Null)
    }

    fn mutate_returned_value(
        &mut self,
        mut root: Value,
        steps: &[phera_bytecode::Step],
        write: Write,
    ) -> NativeResult {
        let mut keys = crate::inline_stack::InlineStack::new();
        let mut current = root.deref().clone();
        for &step in steps {
            match self.property_path_key(step, &mut current) {
                Ok(key) => keys.push(key),
                Err(refused) => {
                    drop(current);
                    separate_walked(&mut root, keys.iter());
                    return Err(refused);
                }
            }
        }
        drop(current);
        if matches!(write, Write::Reference) {
            // The element is taken from the array that gets the reference.
            // In a shared one it can still be a reference that has ended.
            separate_walked(&mut root, keys.iter().take(keys.len().saturating_sub(1)));
        }
        let plain = root.deref().clone();
        let read = |vm: &mut Self, write: PropertyWrite| {
            let mut remaining = steps.len();
            steps
                .iter()
                .zip(keys.iter())
                .try_fold(plain.clone(), |value, (step, key)| {
                    remaining -= 1;
                    if let PathKey::Property(name) = key
                        && !value.is_object()
                    {
                        let write = match remaining {
                            0 => write,
                            _ => PropertyWrite::Modify,
                        };
                        return Err(write.error(name, &value));
                    }
                    vm.ordinary_step(value, *step, Missing::Warn)
                })
        };
        let (mut value, mutation, result) = match write {
            Write::Assign(value) => (value, Mutation::Assign, Value::Null),
            Write::Bind(value) => (value, Mutation::Bind, Value::Null),
            Write::Unset => return Err(internal_error!("unset of a returned value")),
            Write::Compound(operator, rhs) => {
                let old = read(self, PropertyWrite::Assign)?;
                let value = self.dimension_binary(operator, &old, &rhs)?;
                (value.clone(), Mutation::Assign, value)
            }
            Write::Increment(mode) => {
                let old = read(self, PropertyWrite::Increment)?;
                let (value, result) = self.increment_dimension(&old, mode)?;
                if let Some(limit) =
                    crate::typed_increment::IntegerLimit::reached(&old, &value, mode)
                {
                    self.check_increment_target(&root, &keys, limit)?;
                }
                (value, Mutation::Assign, result)
            }
            Write::Reference => {
                let existing = raw_member(&root, &keys);
                if existing.is_reference() {
                    return Ok(existing);
                }
                let value = make_cell(existing);
                (value.clone(), Mutation::Bind, value)
            }
        };
        if mutation == Mutation::Assign {
            value = self.check_path_reference_assignment(&root, &keys, value)?;
        }
        self.validate_property_mutation(plain, &keys, &mut value, mutation)?;
        if mutation == Mutation::Bind
            && matches!(
                keys.iter().last(),
                Some(crate::path_update::PathKey::Index(_))
            )
            && let Value::Reference(reference) = &value
        {
            self.state.track_cycle_reference(reference);
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        crate::path_update::update(
            &mut root,
            &keys,
            value,
            mutation,
            &mut diagnostics.buffer,
            &diagnostics.vm.property_references,
        )?;
        Ok(result)
    }

    fn dimension_binary(
        &mut self,
        operator: BinaryOp,
        left: &Value,
        right: &Value,
    ) -> NativeResult {
        if let Some(value) = self.native_binary(operator, left, right)? {
            return Ok(value);
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        Ok(crate::ops::binary(
            operator,
            &left.deref(),
            &right.deref(),
            &mut diagnostics.buffer,
        )?)
    }

    fn increment_dimension(
        &mut self,
        original: &Value,
        mode: IncDec,
    ) -> Result<(Value, Value), NativeError> {
        let original = original.deref().clone();
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let updated = if matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement) {
            phera_value::increment(&original, &mut diagnostics.buffer)?
        } else {
            phera_value::decrement(&original, &mut diagnostics.buffer)?
        };
        let result = if matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement) {
            original
        } else {
            updated.clone()
        };
        Ok((updated, result))
    }
}

/// A reference to an overloaded array's member must keep any existing cell.
fn raw_member(
    root: &Value,
    keys: &crate::inline_stack::InlineStack<crate::path_update::PathKey>,
) -> Value {
    use crate::path_update::PathKey;
    let mut current = root.clone();
    for key in keys.iter() {
        let member = match (&*current.deref(), key) {
            (Value::Array(array), PathKey::Index(Some(key))) => array.get(key).cloned(),
            (Value::Object(object), PathKey::Property(key)) => {
                crate::property_storage::read(object, key)
            }
            _ => None,
        };
        current = member.unwrap_or_default();
    }
    current
}

fn make_cell(value: Value) -> Value {
    if value.is_reference() {
        value
    } else {
        Value::Reference(Shared::new(RefCell::new(value)))
    }
}
