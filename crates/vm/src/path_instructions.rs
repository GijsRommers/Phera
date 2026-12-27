//! PHP path instructions instruction handlers, separate from dispatch.

use crate::calls::execution_loop::BatchExit;
use crate::types::{converted, own_type};
use phera_bytecode::{BinaryOp, FetchMode, IncDec, Instruction, PathId, Reg, Step};
use phera_extension_api::NativeError;
use phera_value::Shared;

use crate::{
    AccessPath, Vm,
    access_mode::{Binding, Creation, Missing},
    deferred_stores::IndexedStore,
    inline_stack::InlineStack,
    ops,
    path_update::{PathKey, PropertyWrite},
};
use phera_value::{Flag, Value};

impl Vm {
    /// Append through aliases using the ordinary PHP write semantics.
    pub(crate) fn append_local(&mut self, local: Reg, source: Reg) -> Result<(), NativeError> {
        let place = crate::AccessPath::local(local).with_append();
        if self.is_read_after_the_target(source, phera_bytecode::PathBase::Register(local)) {
            return self.assign_late(&place, source);
        }
        let value = self.read_local(source);
        self.write_place(&place, value, crate::access_mode::Binding::ByValue)?;
        Ok(())
    }

    /// Whether it shows that PHP reads the assigned variable after it has
    /// prepared the element it goes to: the variable is undefined, or it is
    /// another name of what the assignment changes. `$a[] = $a` assigns a
    /// copy that is made before.
    fn is_read_after_the_target(&self, source: Reg, target: phera_bytecode::PathBase) -> bool {
        target != phera_bytecode::PathBase::Register(source)
            && (self.is_missing_operand(source) || self.raw_local(source).is_reference())
    }

    /// Whether [`Vm::assign_late`] is for this assignment. Only of an array
    /// element: other places have their own order.
    pub(crate) fn is_assigned_late(
        &mut self,
        place: &AccessPath,
        source: Reg,
    ) -> Result<bool, NativeError> {
        Ok(self.is_read_after_the_target(source, place.base()?)
            && place.steps()?.next().is_some()
            && place
                .steps()?
                .all(|step| !matches!(step, Step::Property(_) | Step::DynamicProperty(_)))
            && !(self.classes.has_dimensions && self.prepare_dimension(place)?)
            && !self.may_cast_typed_reference(&self.operand(source).clone()))
    }

    /// `$a[$k] = $v`, in PHP's order: make `$a` an array, convert the key,
    /// and only then read `$v`.
    pub(crate) fn assign_late(
        &mut self,
        place: &AccessPath,
        source: Reg,
    ) -> Result<(), NativeError> {
        let register = self
            .base_register(place, Creation::Create, Missing::Silent)?
            .ok_or_else(|| internal_error!("missing place"))?;
        let keys = self.write_keys_of(place, register, Some(source))?;
        let mut value = self.read_local(source);
        let mut binding = Binding::ByValue;
        // `$b = &$a; $a[] = $b;` puts the array in itself.
        if let Value::Reference(cell) = self.raw_local(source)
            && matches!(
                value,
                Value::Null | Value::Boolean(Flag::False) | Value::Array(_)
            )
            && self.passes_through(register, &keys, &cell)
        {
            value = Value::Reference(cell);
            binding = Binding::ByReference;
        }
        self.write_resolved_place(place, register, keys, value, binding)?;
        Ok(())
    }

    /// Whether an array that a write at `keys` changes is the one in `cell`.
    fn passes_through(
        &self,
        register: Reg,
        keys: &InlineStack<PathKey>,
        cell: &Shared<std::cell::RefCell<Value>>,
    ) -> bool {
        let mut container = self.raw_local(register);
        for key in keys.iter() {
            if matches!(&container, Value::Reference(held) if Shared::ptr_eq(held, cell)) {
                return true;
            }
            let PathKey::Index(Some(key)) = key else {
                return false;
            };
            container = crate::place_mutation::stored_element(&container, key);
        }
        false
    }

    /// Implements PHP Fetch semantics outside the dispatch loop.
    pub(crate) fn fetch_path(
        &mut self,
        destination: Reg,
        path: PathId,
        mode: FetchMode,
    ) -> Result<Option<BatchExit>, NativeError> {
        let place = self.path(path)?;
        if mode == FetchMode::Read && self.fetch_property_site(&place, destination)? {
            return Ok(None);
        }
        if self.classes.has_dimensions && self.prepare_dimension(&place)? {
            return Ok(Some(BatchExit::Instruction(Instruction::Fetch {
                dst: destination,
                path,
                mode,
            })));
        }
        if place.has_properties()? && mode != FetchMode::Destructure {
            if mode != FetchMode::Read
                && (!matches!(place.base()?, phera_bytecode::PathBase::This { .. })
                    || self.current().is_some_and(|frame| frame.this().is_some()))
                && self.start_cached_getter(&place, destination)?
            {
                return Ok(None);
            }
            if self.fetch_plain_property(&place, destination, mode)? {
                return Ok(None);
            }
            return Ok(Some(BatchExit::Instruction(Instruction::Fetch {
                dst: destination,
                path,
                mode,
            })));
        }
        if mode == FetchMode::Destructure {
            let root = self.read_place(
                &crate::AccessPath::local(match place.base()? {
                    phera_bytecode::PathBase::Register(register) => register,
                    _ => return Err(internal_error!("destructure root")),
                }),
                crate::access_mode::Missing::Silent,
            )?;
            if let Value::Object(object) = &root {
                return Err(NativeError::error(format!(
                    "Cannot use object of type {} as array",
                    object.class.display_name()
                )));
            }
            if !root.is_array() {
                if !root.is_null() {
                    self.warn(format!("Cannot use {} as array", root.type_name()));
                }
                self.store_result(destination, phera_value::Value::Null);
                return Ok(None);
            }
        }
        let value = self.read_place(
            &place,
            match mode {
                FetchMode::Read | FetchMode::Destructure => crate::access_mode::Missing::Warn,
                FetchMode::Quiet => crate::access_mode::Missing::Silent,
                FetchMode::Isset | FetchMode::Empty => crate::access_mode::Missing::Isset,
            },
        )?;
        self.store_result(destination, value);
        Ok(None)
    }

    /// Implements PHP AssignOpPath semantics outside the dispatch loop.
    pub(crate) fn assign_op_path(
        &mut self,
        operator: BinaryOp,
        destination: Reg,
        path: PathId,
        source: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let place = self.path(path)?;
        // An object on the right may convert through PHP code. That is known
        // before the place is read, which warns about a missing key.
        if (self.classes.has_dimensions && self.prepare_dimension(&place)?)
            || place.has_properties()?
            || (operator == BinaryOp::Concat && self.operand(source).is_object())
        {
            return Ok(Some(BatchExit::Instruction(Instruction::AssignOpPath {
                op: operator,
                dst: destination,
                path,
                src: source,
            })));
        }
        let (register, keys, left) =
            self.read_indexed_update(&place, PropertyWrite::Assign, Some(source))?;
        let found_in = self.update_found_in(register);
        let right = self.operand(source).clone();
        if (left.is_object() || right.is_object())
            && let Some(value) = self.native_binary(operator, &left, &right)?
        {
            let converted = self.finish_indexed_update(&place, register, keys, value.clone())?;
            self.set(destination, converted.unwrap_or(value));
            return Ok(None);
        }
        // An object that converts through PHP code (`__toString`) needs
        // the async handler, as a `Binary` of it does.
        if crate::object_operators::has_binary(&left, &right)
            || (operator == BinaryOp::Concat && (left.is_object() || right.is_object()))
        {
            return Ok(Some(BatchExit::Instruction(Instruction::AssignOpPath {
                op: operator,
                dst: destination,
                path,
                src: source,
            })));
        }
        if self.is_missing_operand(source) {
            // Reports the variable, after the element.
            self.read_local(source);
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let value = ops::binary(
            operator,
            &left,
            &diagnostics.vm.operand(source),
            &mut diagnostics.buffer,
        );
        drop(diagnostics);
        let value = match value {
            Ok(value) => value,
            Err(error) => {
                let error = error.into();
                return Err(self.failed_indexed_update(&place, register, keys, operator, error));
            }
        };
        self.store_indexed(IndexedStore {
            place,
            register,
            keys,
            found_in,
            value: value.clone(),
            destination,
            result: value,
            gives_stored: true,
        })?;
        Ok(None)
    }

    /// Implements PHP IncDecPath semantics outside the dispatch loop.
    pub(crate) fn inc_dec_path(
        &mut self,
        mode: IncDec,
        destination: Reg,
        path: PathId,
    ) -> Result<Option<BatchExit>, NativeError> {
        let place = self.path(path)?;
        if let Some(value) = self.increment_property_site(&place, mode)? {
            self.set(destination, value);
            return Ok(None);
        }
        if (self.classes.has_dimensions && self.prepare_any_dimension(&place)?)
            || place.has_properties()?
        {
            return Ok(Some(BatchExit::Instruction(Instruction::IncDecPath {
                mode,
                dst: destination,
                path,
            })));
        }
        let (register, keys, old) =
            self.read_indexed_update(&place, PropertyWrite::Increment, None)?;
        let found_in = self.update_found_in(register);
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        let value = if matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement) {
            phera_value::increment(&old, &mut diagnostics.buffer)
        } else {
            phera_value::decrement(&old, &mut diagnostics.buffer)
        };
        drop(diagnostics);
        let value = value?;
        if let Some(limit) = crate::typed_increment::IntegerLimit::reached(&old, &value, mode)
            && let Some(register) = register
        {
            self.check_increment_place(&place, register, &keys, limit)?;
        }
        let result = if matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement) {
            old
        } else {
            value.clone()
        };
        self.store_indexed(IndexedStore {
            place,
            register,
            keys,
            found_in,
            value,
            destination,
            result,
            gives_stored: matches!(mode, IncDec::PreIncrement | IncDec::PreDecrement),
        })?;
        Ok(None)
    }

    /// Resolve a writable index once for both halves of a compound update.
    fn read_indexed_update(
        &mut self,
        place: &AccessPath,
        write: PropertyWrite,
        source: Option<Reg>,
    ) -> Result<(Option<Reg>, InlineStack<PathKey>, Value), NativeError> {
        let register = self.base_register(place, Creation::Existing, Missing::Warn)?;
        if let Some((class, name)) = crate::static_places::static_base(place.base()?) {
            self.validate_static_mutation(
                class,
                name,
                &mut Value::Null,
                crate::property_set_visibility::PropertyChange::Indirect,
            )?;
        }
        let mut value = register.map_or(Value::Null, |register| {
            self.read_root(register, Missing::Warn)
        });
        let mut keys = InlineStack::new();
        let mut steps = place.steps()?.peekable();
        while let Some(step) = steps.next() {
            // An object refuses the operand only when it gets it.
            if value.is_object()
                && steps.peek().is_none()
                && let Some(source) = source
            {
                self.read_local(source);
            }
            let phera_bytecode::Step::Index(index) = step else {
                self.check_append_update(&value)?;
                value = Value::Null;
                keys.push(PathKey::Index(None));
                continue;
            };
            let key = self.write_index_key(&value, index)?;
            value = self.read_writable_index(value, &key, steps.peek().copied(), write)?;
            keys.push(PathKey::Index(Some(key)));
        }
        Ok((register, keys, value))
    }

    /// Writes what a compound update made. The answer is as that of
    /// [`Self::write_place`].
    pub(crate) fn finish_indexed_update(
        &mut self,
        place: &AccessPath,
        register: Option<Reg>,
        keys: InlineStack<PathKey>,
        value: Value,
    ) -> Result<Option<Value>, NativeError> {
        let queued = self.error_handlers.stores.len();
        let written = self.write_updated(place, register, keys, value);
        self.waits_for_update(queued);
        written
    }

    fn write_updated(
        &mut self,
        place: &AccessPath,
        register: Option<Reg>,
        keys: InlineStack<PathKey>,
        value: Value,
    ) -> Result<Option<Value>, NativeError> {
        if keys.iter().next().is_none() {
            let held = register.and_then(|register| self.held_by_type(&self.raw_local(register)));
            let Some(held) = held else {
                return self.write_place(place, value, Binding::ByValue);
            };
            let raised = self.error_handlers.pending.len();
            let given = own_type(&value);
            let mut value = value;
            self.convert_for_reference(&held, &mut value);
            let converted = converted(given, &value);
            if let Some(register) = register
                && self.reports_first(raised, &converted)
            {
                let root = self.raw_local(register);
                self.write_converted(place, (&root, register), keys, value);
                return Ok(converted);
            }
            self.write_place(place, value.clone(), Binding::ByValue)
                .map(|written| written.or(converted))
                .map_err(|error| self.refused_update(&held, value, error))
        } else {
            let register = match register {
                Some(register) => register,
                None => self
                    .base_register(place, Creation::Create, Missing::Silent)?
                    .ok_or_else(|| internal_error!("missing indexed update"))?,
            };
            self.write_resolved_place(place, register, keys, value, Binding::ByValue)
        }
    }

    /// Implements PHP AssignPath semantics outside the dispatch loop.
    pub(crate) fn assign_path(
        &mut self,
        path: PathId,
        source: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let place = self.path(path)?;
        if self.is_assigned_late(&place, source)? {
            self.assign_late(&place, source)?;
            return Ok(None);
        }
        let value = self.read_local(source);
        if self.assign_property_site(&place, &value, (source, None))? {
            return Ok(None);
        }
        if place.has_properties()?
            && !(self.classes.has_dimensions && self.prepare_dimension(&place)?)
            && let Some(stored) = self.assign_plain_property(&place, &value)?
        {
            if let Some(converted) = converted(own_type(&value), &stored) {
                self.set_cast_assignment_result(source, converted);
            }
            return Ok(None);
        }
        if (self.classes.has_dimensions && self.prepare_dimension(&place)?)
            || place.has_properties()?
            || (self.may_cast_typed_reference(&value) && place.steps()?.next().is_some())
            || (matches!(value, phera_value::Value::Object(_))
                && crate::static_places::static_base(place.base()?).is_some()
                && place.steps()?.next().is_none()
                && Self::has_string_conversion(&value))
        {
            return Ok(Some(BatchExit::Instruction(Instruction::AssignPath {
                path,
                src: source,
            })));
        }
        let converted = self.write_place(&place, value, crate::access_mode::Binding::ByValue)?;
        if let Some(converted) = converted {
            self.set_cast_assignment_result(source, converted);
        }
        Ok(None)
    }

    /// Implements PHP MakeReference semantics outside the dispatch loop.
    pub(crate) fn make_reference(
        &mut self,
        destination: Reg,
        path: PathId,
    ) -> Result<(), NativeError> {
        let value = self.reference(&self.path(path)?)?;
        self.set(destination, value);
        Ok(())
    }

    /// Implements PHP BindReference semantics outside the dispatch loop.
    pub(crate) fn bind_reference(&mut self, path: PathId, source: Reg) -> Result<(), NativeError> {
        let value = self.raw_local(source);
        self.write_place(
            &self.path(path)?,
            value,
            crate::access_mode::Binding::ByReference,
        )?;
        Ok(())
    }
    /// Reference-binding instructions need the slot itself, before dereferencing.
    pub(crate) fn raw_local(&self, source: Reg) -> phera_value::Value {
        self.current()
            .and_then(|frame| frame.slots(&self.registers).get(source.index()))
            .as_deref()
            .and_then(Option::as_ref)
            .cloned()
            .unwrap_or_default()
    }
}
