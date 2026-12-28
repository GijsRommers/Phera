//! `$object[$offset]` of an object with PHP `ArrayAccess` methods, entered
//! from the interpreter loop.
//!
//! ```php
//! $app['router'];              // FetchIndex: offsetGet('router')
//! $this->items[$key] ?? null;  // Fetch: offsetExists($key), then offsetGet($key)
//! isset($config['app.name']);  // FetchIndex: offsetExists('app.name')
//! $app['env'] = 'local';       // AssignPath: offsetSet('env', 'local')
//! $list[] = $item;             // AppendLocal: offsetSet(null, $item)
//! unset($app['env']);          // UnsetPath: offsetUnset('env')
//! ```
//!
//! The loop pushes the method's frame itself, as it does for a call the
//! program writes. Only the last step of a path is entered here, on an
//! object the steps before it reach by plain reads. A method that is not a
//! plain one (`plain_offset_method`), an argument to convert, an undefined
//! variable and a lazy object are left to the VM (`crate::dimensions`),
//! with nothing changed.

use phera_value::Shared;

use phera_bytecode::{FetchMode, Instruction, PathBase, PathId, Reg, Step as PathStep};
use phera_value::{ArrayKey, Object, Value};

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::fast_magic::MagicFrame;
use crate::calls::frame_extras::IssetEntry;
use crate::classes::Class;
use crate::classes::offsets::plain_offset_method;
use crate::classes::operations::NativeDimension;
use crate::code_table::FunctionIndex;

/// The array key PHP makes of `offset` without a word: `None` for a value it
/// converts (`null`, a bool, a float) or refuses.
#[inline(always)]
fn element_key(offset: &Value) -> Option<ArrayKey> {
    match offset {
        Value::Int(index) => Some(ArrayKey::Int(*index)),
        offset => offset.str_ref().map(|name| name.to_array_key()),
    }
}

impl Machine<'_> {
    /// `$base[$index]` in any mode but destructuring.
    #[cold]
    #[inline(never)]
    pub(super) fn enter_offset_index(
        &mut self,
        position: Position,
        destination: Reg,
        (base, index): (Reg, Reg),
        mode: FetchMode,
    ) -> Step {
        let entered = self.object_in(position, base).and_then(|object| {
            self.enter_offset_read(position, destination, (object, index), mode)
        });
        entered.unwrap_or(Step::Slow)
    }

    /// A `Fetch` whose last step is an index.
    #[cold]
    #[inline(never)]
    pub(super) fn enter_offset_path(
        &mut self,
        position: Position,
        destination: Reg,
        (path, mode): (PathId, FetchMode),
    ) -> Step {
        let entered = match self.offset_receiver(position, path) {
            Some((object, Some(index))) if mode != FetchMode::Destructure => {
                self.enter_offset_read(position, destination, (object, index), mode)
            }
            _ => None,
        };
        entered.unwrap_or(Step::Slow)
    }

    fn enter_offset_read(
        &mut self,
        position: Position,
        destination: Reg,
        (object, index): (Shared<Object>, Reg),
        mode: FetchMode,
    ) -> Option<Step> {
        if !self.may_enter_engine_method() {
            return None;
        }
        let offset = self.engine_argument(position, index)?;
        // What a quiet read of an element asks first.
        let isset = match mode {
            FetchMode::Isset => IssetEntry::Isset,
            FetchMode::Empty => IssetEntry::Empty,
            FetchMode::Quiet => IssetEntry::Coalesce,
            _ => IssetEntry::None,
        };
        let get = match isset {
            IssetEntry::Isset => None,
            _ => {
                let get = self.offset_get_target(&object)?;
                if !self.takes_engine_argument(get, 0, &offset) {
                    return None;
                }
                Some(get)
            }
        };
        let key = element_key(&offset);
        let (callee, kind) = match (isset, get) {
            (IssetEntry::None, Some(get)) => {
                if let Some(value) = key.and_then(|key| self.element_answer(get, &object, &key))
                    && let Some(step) = self.finish_magic_answer(position, get, destination, value)
                {
                    return Some(step);
                }
                (get, MagicFrame::Plain)
            }
            _ => {
                let exists = self.offset_target(&object, NativeDimension::Exists)?;
                if !self.takes_engine_argument(exists, 0, &offset) {
                    return None;
                }
                let answer =
                    key.and_then(
                        |key| match (self.isset_answer(exists, &object, &key)?, get) {
                            (false, _) => Some(Value::Null),
                            (true, None) => Some(Value::Bool(true)),
                            (true, Some(get)) => self.element_answer(get, &object, &key),
                        },
                    );
                if let Some(value) = answer
                    && let Some(step) =
                        self.finish_magic_answer(position, exists, destination, value)
                {
                    return Some(step);
                }
                let then = get.map(|_| offset.clone());
                (exists, MagicFrame::OffsetExists(isset, then))
            }
        };
        let arguments = (object, offset, None);
        Some(self.enter_engine_method(position, callee, arguments, kind, Some(destination)))
    }

    /// `$local[$offset] = $value`, and without an offset `$local[] = $value`.
    #[cold]
    #[inline(never)]
    pub(super) fn enter_offset_set(
        &mut self,
        position: Position,
        local: Reg,
        index: Option<Reg>,
        source: Reg,
    ) -> Option<Step> {
        let object = self.object_in(position, local)?;
        self.enter_offset_write(position, object, index, source)
    }

    fn enter_offset_write(
        &mut self,
        position: Position,
        object: Shared<Object>,
        index: Option<Reg>,
        source: Reg,
    ) -> Option<Step> {
        let offset = match index {
            Some(index) => self.engine_argument(position, index)?,
            None => Value::Null,
        };
        let value = self.engine_argument(position, source)?;
        let callee = self.offset_target(&object, NativeDimension::Set)?;
        if !self.may_enter_engine_method()
            || !self.takes_engine_argument(callee, 0, &offset)
            || !self.takes_engine_argument(callee, 1, &value)
        {
            return None;
        }
        if let Some(key) = element_key(&offset)
            && self.assign_own_element(callee, &object, &key, &value)
        {
            return Some(self.count_answer(position, callee));
        }
        let arguments = (object, offset, Some(value));
        Some(self.enter_engine_method(position, callee, arguments, MagicFrame::Plain, None))
    }

    /// `unset($object[$offset])` at a path's end.
    #[cold]
    #[inline(never)]
    pub(super) fn enter_offset_unset(&mut self, position: Position, path: PathId) -> Option<Step> {
        let (object, index) = self.offset_receiver(position, path)?;
        let offset = self.engine_argument(position, index?)?;
        let callee = self.offset_target(&object, NativeDimension::Unset)?;
        if !self.may_enter_engine_method() || !self.takes_engine_argument(callee, 0, &offset) {
            return None;
        }
        if let Some(key) = element_key(&offset)
            && self.unset_own_element(callee, &object, &key)
        {
            return Some(self.count_answer(position, callee));
        }
        let arguments = (object, offset, None);
        Some(self.enter_engine_method(position, callee, arguments, MagicFrame::Plain, None))
    }

    /// The `offsetGet` the loop may enter on `object`.
    pub(super) fn offset_get_target(&self, object: &Object) -> Option<FunctionIndex> {
        self.offset_target(object, NativeDimension::Get)
    }

    fn offset_target(&self, object: &Object, kind: NativeDimension) -> Option<FunctionIndex> {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let class = object.class.as_any().downcast_ref::<Class>()?;
        plain_offset_method(self.code, class, kind)
    }

    /// The object whose element the last step of `path` names, and the
    /// register of its offset (none for `[]`).
    fn offset_receiver(
        &self,
        position: Position,
        path: PathId,
    ) -> Option<(Shared<Object>, Option<Reg>)> {
        let path = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())?;
        let (last, before) = path.steps.split_last()?;
        let index = match *last {
            PathStep::Index(index) => Some(index),
            PathStep::Append => None,
            _ => return None,
        };
        let object = match (path.base, before) {
            (PathBase::Register(register), []) => self.object_in(position, register)?,
            (base, _) => {
                let scope = self.caller_scope_index(position);
                self.resolve_target_object(position, base, before, scope)?
            }
        };
        Some((object, index))
    }

    /// The object in `register`, seen through a reference.
    pub(super) fn object_in(&self, position: Position, register: Reg) -> Option<Shared<Object>> {
        match self.engine_argument(position, register)? {
            Value::Object(object) => Some(object),
            _ => None,
        }
    }

    /// The value in `register`, seen through a reference, as the argument of
    /// a method PHP itself calls. `None` for an undefined variable, which
    /// the VM warns about.
    fn engine_argument(&self, position: Position, register: Reg) -> Option<Value> {
        let operand = self
            .registers
            .slot_at(position.frame.base() + register.index());
        let value = operand.as_deref()?.as_ref()?.try_deref().ok()?;
        Some(value.clone())
    }

    /// An assignment through a path that no plain write took: `__set` or
    /// `offsetSet`. `result` is the register that gets the assigned value.
    ///
    /// The method may free or replace anything, so the result is stored
    /// before it runs, as the VM does. Where storing it could itself run a
    /// destructor (the guarded loop), only an unused result is taken: the
    /// next instruction clears it.
    #[cold]
    #[inline(never)]
    pub(super) fn assign_through_method<const GUARDED: bool>(
        &mut self,
        position: Position,
        path: PathId,
        (source, result): (Reg, Option<Reg>),
    ) -> Step {
        let used = result.filter(|&result| !self.clears_next(position, result));
        if GUARDED && used.is_some() {
            return Step::Slow;
        }
        let value = match used {
            Some(_) => match self.engine_argument(position, source) {
                Some(value) => Some(value),
                None => return Step::Slow,
            },
            None => None,
        };
        let entered = if self.ends_in_property(position, path) {
            self.enter_magic_set(position, path, source)
        } else {
            self.offset_receiver(position, path)
                .and_then(|(object, index)| {
                    self.enter_offset_write(position, object, index, source)
                })
        };
        let Some(step) = entered else {
            return Step::Slow;
        };
        if let (Some(result), Some(value)) = (used, value) {
            self.registers
                .put(position.frame.base() + result.index(), value);
        }
        step
    }

    /// `unset()` of a path that no plain step took: `__unset` or
    /// `offsetUnset`.
    #[cold]
    #[inline(never)]
    pub(super) fn unset_through_method(&mut self, position: Position, path: PathId) -> Step {
        let entered = if self.ends_in_property(position, path) {
            self.enter_magic_unset(position, path)
        } else {
            self.enter_offset_unset(position, path)
        };
        entered.unwrap_or(Step::Slow)
    }

    /// Whether the last step of `path` names a property, not an element.
    fn ends_in_property(&self, position: Position, path: PathId) -> bool {
        let body = self.code.function(position.frame.function);
        matches!(
            body.paths
                .get(path.index())
                .and_then(|path| path.steps.last()),
            Some(PathStep::Property(_))
        )
    }

    /// Whether the instruction at `position` only empties `register`.
    fn clears_next(&self, position: Position, register: Reg) -> bool {
        matches!(
            self.code.instructions(position.frame.function).get(position.ip),
            Some(Instruction::Clear { reg }) if *reg == register
        )
    }
}
