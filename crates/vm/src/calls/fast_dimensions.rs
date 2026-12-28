//! Single native dimensions can read an offset directly out of a register,
//! or out of a property.
//!
//! ```php
//! $rows[$index] = $row;
//! echo $rows[$index];
//! $this->values[$object][$hash] = $value;   // a WeakMap property
//! ```

use phera_bytecode::{NameId, PathBase, PathId, Reg, Step as PathStep};
use phera_value::Shared;
use phera_value::{Object, Value};

use super::execution_loop::{Machine, Position, Step};
use crate::element_writes::NO_KEYS;
use crate::fast::{ScalarStep, quiet_index_step};
use crate::{classes::operations::NativeDimension, dimensions};

impl Machine<'_> {
    /// Handle the remaining single-index reads after the inner loop's integer
    /// case. Dispatch on the base once. String offsets and array keys use the
    /// same lookup as the scalar value instructions.
    #[inline(never)]
    pub(super) fn fetch_index<const GUARDED: bool>(
        &mut self,
        position: &Position,
        (destination, base, index, mode): (Reg, Reg, Reg, phera_bytecode::FetchMode),
    ) -> Step {
        let position = *position;
        let slots = &mut self.registers.tail_mut(position.frame.base());
        if matches!(
            slots.get(base.index()).as_deref(),
            Some(Some(Value::Object(_)))
        ) {
            let step = match mode {
                phera_bytecode::FetchMode::Read => {
                    self.fetch_native_dimension(position, destination, base, index)
                }
                phera_bytecode::FetchMode::Destructure => return Step::Slow,
                _ => {
                    self.fetch_native_dimension_quietly(position, destination, (base, index), mode)
                }
            };
            return match step {
                Step::Slow => self.enter_offset_index(position, destination, (base, index), mode),
                done => done,
            };
        }
        if !mode.warns() {
            let code = self.code.instructions(position.frame.function);
            let slots = self.registers.tail_mut(position.frame.base());
            let operands = (destination, base, index);
            return match quiet_index_step::<GUARDED, _>(operands, code, slots, position.ip) {
                (ScalarStep::Fallback, _) => Step::Slow,
                (_, next) => Step::Done(next),
            };
        }
        let Some(value) = crate::fast_values::array_element(slots, base, index, mode) else {
            return Step::Slow;
        };
        self.store_path_read::<GUARDED>(position, destination, mode, value)
    }

    pub(super) fn fetch_native_dimension(
        &mut self,
        position: Position,
        destination: Reg,
        base: Reg,
        index: Reg,
    ) -> Step {
        let frame = position.frame.base();
        let slots = &mut self.registers.tail_mut(frame);
        let result = (|| {
            let operand = slots.get(base.index());
            let Value::Object(object) = operand.as_deref()?.as_ref()? else {
                return None;
            };
            let operand = slots.get(index.index());
            let offset = operand.as_deref()?.as_ref()?;
            let native = dimensions::native(object, NativeDimension::Get)?.direct?;
            (native.read)(object, offset)
        })();
        if let Some(value) = result
            && slots.store::<false>(destination, value) != crate::fast::ScalarStep::Fallback
        {
            Step::Done(position.ip)
        } else {
            Step::Slow
        }
    }

    /// A quiet read of a native dimension, as `Vm::read_dimension_mode`
    /// does it: no element (or a null one) is null, `isset` of one is
    /// `true`, and the other modes read it.
    fn fetch_native_dimension_quietly(
        &mut self,
        position: Position,
        destination: Reg,
        (base, index): (Reg, Reg),
        mode: phera_bytecode::FetchMode,
    ) -> Step {
        let frame = position.frame.base();
        let slots = &mut self.registers.tail_mut(frame);
        let result = (|| {
            let operand = slots.get(base.index());
            let Value::Object(object) = operand.as_deref()?.as_ref()? else {
                return None;
            };
            let operand = slots.get(index.index());
            let offset = operand.as_deref()?.as_ref()?;
            let exists = dimensions::native(object, NativeDimension::Exists)?
                .direct?
                .exists?;
            if !exists(object, offset)? {
                return Some(Value::Null);
            }
            if mode == phera_bytecode::FetchMode::Isset {
                return Some(Value::Bool(true));
            }
            let native = dimensions::native(object, NativeDimension::Get)?.direct?;
            (native.read)(object, offset)
        })();
        if let Some(value) = result
            && slots.store::<false>(destination, value) != crate::fast::ScalarStep::Fallback
        {
            Step::Done(position.ip)
        } else {
            Step::Slow
        }
    }

    /// `unset($object[$offset])` of a native dimension on a register.
    pub(super) fn unset_dimension_path(&mut self, position: Position, path: PathId) -> Step {
        let Some(path) = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())
        else {
            return Step::Slow;
        };
        let (base, index) = match (path.base, path.steps.as_slice()) {
            (PathBase::Register(base), [PathStep::Index(index)]) => (base, *index),
            (base, [PathStep::Property(name), PathStep::Index(index)]) => {
                return self.unset_native_element(position, base, *name, *index);
            }
            _ => return Step::Slow,
        };
        let slots = &mut self.registers.tail_mut(position.frame.base());
        let other_operand = slots.get(base.index());
        let operand = slots.get(index.index());
        let (Some(Value::Object(object)), Some(offset)) = (
            other_operand.as_deref().and_then(Option::as_ref),
            operand.as_deref().and_then(Option::as_ref),
        ) else {
            return Step::Slow;
        };
        let unset = dimensions::native(object, NativeDimension::Unset)
            .and_then(|native| native.direct)
            .and_then(|direct| direct.unset);
        if unset.is_some_and(|unset| unset(object, offset)) {
            return Step::Done(position.ip);
        }
        Step::Slow
    }

    pub(super) fn write_dimension_path(
        &mut self,
        position: Position,
        path: PathId,
        source: Reg,
    ) -> Step {
        let Some(path) = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())
        else {
            return Step::Slow;
        };
        let PathBase::Register(base) = path.base else {
            return Step::Slow;
        };
        let offset = match path.steps.as_slice() {
            [PathStep::Index(register)] => Some(*register),
            [PathStep::Append] => None,
            _ => return Step::Slow,
        };
        match self.write_native_dimension(position, base, offset, source) {
            Step::Slow => self
                .enter_offset_set(position, base, offset, source)
                .unwrap_or(Step::Slow),
            done => done,
        }
    }

    pub(super) fn write_native_dimension(
        &mut self,
        position: Position,
        base: Reg,
        index: Option<Reg>,
        source: Reg,
    ) -> Step {
        let slots = &mut self.registers.tail_mut(position.frame.base());
        let operand = slots.get(base.index());
        let Some(Value::Object(object)) = operand.as_deref().and_then(Option::as_ref) else {
            return Step::Slow;
        };
        let operand = slots.get(source.index());
        let Some(value) = operand.as_deref().and_then(Option::as_ref) else {
            return Step::Slow;
        };
        let index_operand;
        let offset = match index {
            Some(index) => {
                index_operand = slots.get(index.index());
                let Some(offset) = index_operand.as_deref().and_then(Option::as_ref) else {
                    return Step::Slow;
                };
                offset
            }
            None => &Value::Null,
        };
        let Some(native) =
            dimensions::native(object, NativeDimension::Set).and_then(|native| native.direct)
        else {
            return Step::Slow;
        };
        if (native.write)(object, offset, value) {
            Step::Done(position.ip)
        } else {
            Step::Slow
        }
    }
}

/// A property that holds an object whose native dimensions the loop uses
/// directly, as Laravel's `Once` keeps its `WeakMap`:
///
/// ```php
/// if (! isset($this->values[$object])) {     // Fetch, isset mode
///     $this->values[$object] = [];           // AssignPath
/// }
/// $this->values[$object][$hash] = $value;    // AssignPath, written in place
/// return $this->values[$object][$hash];      // Fetch
/// unset($this->values[$object]);            // UnsetPath
/// ```
///
/// The property is read as `$this->values` would be (declared and visible,
/// or a dynamic property), then the native handlers do the rest. Anything
/// they decline (a key that is not an object, a key not in the map for a
/// read, an element that is not an array below it) is left to the VM.
impl Machine<'_> {
    /// The value in `register` of the running frame.
    fn register_value(
        &self,
        position: Position,
        register: Reg,
    ) -> Option<crate::calls::registers::Operand<'_>> {
        self.registers
            .slot_at(position.frame.base() + register.index())
    }

    /// The object in property `name` of `holder`, read plainly.
    fn native_dimension_property(
        &self,
        position: Position,
        holder: &Object,
        name: NameId,
    ) -> Option<Shared<Object>> {
        let scope = self.caller_scope_index(position);
        match self.read_prop_value(position, holder, name, scope, false)? {
            Value::Object(object) => Some(object),
            _ => None,
        }
    }

    /// A `Fetch` of `$holder->name[$offset]..` that the plain read
    /// declined, stored into `destination` when the property holds an
    /// object with native dimensions.
    #[cold]
    #[inline(never)]
    pub(super) fn fetch_native_elements<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        (path, quiet): (PathId, bool),
    ) -> Option<Step> {
        let path = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())?;
        let [PathStep::Property(name), steps @ ..] = path.steps.as_slice() else {
            return None;
        };
        let holder = self.property_object(position, path.base)?;
        let object = self.native_dimension_property(position, holder, *name)?;
        let value = self.read_native_elements(position, &object, steps, quiet)?;
        let slots = &mut self.registers.tail_mut(position.frame.base());
        match crate::fast::store::<GUARDED, _>(slots, destination, value) {
            crate::fast::ScalarStep::Fallback => None,
            _ => Some(Step::Done(position.ip)),
        }
    }

    /// The rest of a read path from `object`, whose first step is an index:
    /// `[$object]` of `$this->values[$object][$hash]`. A quiet read (`isset`,
    /// `empty`, `??`) asks whether the element exists first, so that one that
    /// does not is null; a plain read of one declines, for the VM's error.
    #[cold]
    #[inline(never)]
    pub(super) fn read_native_elements(
        &self,
        position: Position,
        object: &Object,
        steps: &[PathStep],
        quiet: bool,
    ) -> Option<Value> {
        let (PathStep::Index(register), rest) = steps.split_first()? else {
            return None;
        };
        let operand = self.register_value(position, *register)?;
        let offset = operand.as_ref().as_ref()?;
        if quiet {
            let exists = dimensions::native(object, NativeDimension::Exists)?
                .direct?
                .exists?;
            if !exists(object, offset)? {
                return Some(Value::Null);
            }
        }
        let read = dimensions::native(object, NativeDimension::Get)?
            .direct?
            .read;
        let element = read(object, offset)?;
        if rest.is_empty() {
            return Some(element);
        }
        self.walk_array_indices(position, &element, rest, quiet)
    }

    /// `$holder->name[$offset] = $value`, or with more `steps`
    /// `$holder->name[$offset][$key] = $value`, when the property holds an
    /// object with native dimensions. `Some` of the replaced value once
    /// written (null for a new element); `None` with nothing changed.
    #[cold]
    #[inline(never)]
    pub(super) fn write_native_elements(
        &self,
        position: Position,
        holder: &Object,
        name: NameId,
        steps: &[PathStep],
        value: Value,
    ) -> Option<Value> {
        let (PathStep::Index(register), rest) = steps.split_first()? else {
            return None;
        };
        let object = self.native_dimension_property(position, holder, name)?;
        let operand = self.register_value(position, *register)?;
        let offset = operand.as_ref().as_ref()?;
        if rest.is_empty() {
            let write = dimensions::native(&object, NativeDimension::Set)?
                .direct?
                .write;
            return write(&object, offset, &value).then_some(Value::Null);
        }
        let mut room = NO_KEYS;
        let keys = self.write_keys(position, rest, &mut room)?;
        let update = dimensions::native(&object, NativeDimension::Get)?
            .direct?
            .update?;
        let mut value = Some(value);
        update(&object, offset, &mut |element| {
            keys.write(element, &mut value)
        })
    }

    /// `unset($holder->name[$offset])` when the property holds an object with
    /// native dimensions.
    #[cold]
    #[inline(never)]
    fn unset_native_element(
        &self,
        position: Position,
        base: PathBase,
        name: NameId,
        index: Reg,
    ) -> Step {
        let unset = || {
            let holder = self.property_object(position, base)?;
            let object = self.native_dimension_property(position, holder, name)?;
            let operand = self.register_value(position, index)?;
            let offset = operand.as_ref().as_ref()?;
            let unset = dimensions::native(&object, NativeDimension::Unset)?
                .direct?
                .unset?;
            unset(&object, offset).then_some(())
        };
        match unset() {
            Some(()) => Step::Done(position.ip),
            None => Step::Slow,
        }
    }
}
