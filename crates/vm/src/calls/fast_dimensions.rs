//! Single native dimensions can read an offset directly out of a register.
//!
//! ```php
//! $rows[$index] = $row;
//! echo $rows[$index];
//! ```

use phera_bytecode::{PathBase, PathId, Reg, Step as PathStep};
use phera_value::Value;

use super::execution_loop::{Machine, Position, Step};
use crate::{classes::operations::NativeDimension, dimensions};

impl Machine<'_> {
    /// `FetchIndex` of an array element by a string literal key, in any
    /// mode: `$route['method']`, `$row['id'] ?? null`. An integer key was
    /// tried by the inner loop already (`fast::array_index_step`); anything
    /// else (an object base, another key, a missing key outside a quiet
    /// mode) goes to `further_step`.
    #[inline(never)]
    pub(super) fn fetch_index<const GUARDED: bool>(
        &mut self,
        instruction: phera_bytecode::Instruction,
        position: Position,
        (destination, base, index, mode): (Reg, Reg, Reg, phera_bytecode::FetchMode),
    ) -> Step {
        let frame = position.frame.base();
        let slots = self.registers.tail_mut(frame);
        let found = match (
            slots.get(base.index()).and_then(Option::as_ref),
            slots.get(index.index()).and_then(Option::as_ref),
        ) {
            (Some(Value::Array(array)), Some(Value::InternedStr(key))) => {
                match array.get_interned(key) {
                    Some(Value::Reference(cell)) => Some(cell.borrow().clone()),
                    Some(value) => Some(crate::fast::duplicate(value)),
                    None if mode != phera_bytecode::FetchMode::Read
                        && mode != phera_bytecode::FetchMode::Destructure =>
                    {
                        Some(Value::Null)
                    }
                    None => None,
                }
            }
            // An `ArrayAccess` object goes straight to its native read, as
            // `further_step` would send it.
            (Some(Value::Object(_)), _) if mode == phera_bytecode::FetchMode::Read => {
                return match self.fetch_native_dimension(position, destination, base, index) {
                    Step::Slow => self.further_step::<GUARDED>(instruction, position),
                    done => done,
                };
            }
            // `isset($map[$key])`, `$map[$key] ?? $default`, `empty(...)`.
            (Some(Value::Object(_)), _) if mode != phera_bytecode::FetchMode::Destructure => {
                return match self.fetch_native_dimension_quietly(
                    position,
                    destination,
                    (base, index),
                    mode,
                ) {
                    Step::Slow => self.further_step::<GUARDED>(instruction, position),
                    done => done,
                };
            }
            _ => None,
        };
        if let Some(value) = found {
            return match crate::fast::store::<GUARDED, _>(slots, destination, value) {
                crate::fast::ScalarStep::Complete | crate::fast::ScalarStep::Released => {
                    Step::Done(position.ip)
                }
                crate::fast::ScalarStep::Fallback => Step::Slow,
            };
        }
        self.further_step::<GUARDED>(instruction, position)
    }

    pub(super) fn fetch_native_dimension(
        &mut self,
        position: Position,
        destination: Reg,
        base: Reg,
        index: Reg,
    ) -> Step {
        let frame = position.frame.base();
        let slots = self.registers.tail_mut(frame);
        let result = (|| {
            let Value::Object(object) = slots.get(base.index())?.as_ref()? else {
                return None;
            };
            let offset = slots.get(index.index())?.as_ref()?;
            let native = dimensions::native(object, NativeDimension::Get)?.direct?;
            (native.read)(object, offset)
        })();
        if let Some(value) = result
            && let Some(slot) = slots.get_mut(destination.index())
        {
            *slot = Some(value);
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
        let slots = self.registers.tail_mut(frame);
        let result = (|| {
            let Value::Object(object) = slots.get(base.index())?.as_ref()? else {
                return None;
            };
            let offset = slots.get(index.index())?.as_ref()?;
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
            && let Some(slot) = slots.get_mut(destination.index())
        {
            *slot = Some(value);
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
        let (PathBase::Register(base), [PathStep::Index(index)]) =
            (path.base, path.steps.as_slice())
        else {
            return Step::Slow;
        };
        let index = *index;
        let slots = self.registers.tail_mut(position.frame.base());
        let (Some(Value::Object(object)), Some(offset)) = (
            slots.get(base.index()).and_then(Option::as_ref),
            slots.get(index.index()).and_then(Option::as_ref),
        ) else {
            return Step::Slow;
        };
        let Some(unset) = dimensions::native(object, NativeDimension::Unset)
            .and_then(|native| native.direct)
            .and_then(|direct| direct.unset)
        else {
            return Step::Slow;
        };
        if unset(object, offset) {
            Step::Done(position.ip)
        } else {
            Step::Slow
        }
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
        self.write_native_dimension(position, base, offset, source)
    }

    pub(super) fn write_native_dimension(
        &mut self,
        position: Position,
        base: Reg,
        index: Option<Reg>,
        source: Reg,
    ) -> Step {
        let slots = self.registers.tail_mut(position.frame.base());
        let Some(Value::Object(object)) = slots.get(base.index()).and_then(Option::as_ref) else {
            return Step::Slow;
        };
        let Some(value) = slots.get(source.index()).and_then(Option::as_ref) else {
            return Step::Slow;
        };
        let offset = match index {
            Some(index) => {
                let Some(offset) = slots.get(index.index()).and_then(Option::as_ref) else {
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
