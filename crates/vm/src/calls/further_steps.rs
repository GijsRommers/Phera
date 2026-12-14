//! The instructions the interpreter loop runs out of line.
//!
//! ```php
//! if ($user->name === 'admin') { ... }   // Fetch $user->name, Binary ===
//! ```
//!
//! `Machine::step` takes the instructions that need only the loop's
//! borrowed state and that are as frequent as calls and returns. The ones
//! here are frequent in framework code but rarer in tight loops: plain
//! value operators (`crate::fast_values`), declared property reads and
//! writes (`fast_properties`), class
//! names (`fast_class_names`), `instanceof` (`fast_instance_of`), `foreach` start and end
//! (`fast_foreach`). They
//! are reached through this one function, kept out of line, because every
//! case added to `step` itself changes how the compiler lays out the
//! whole loop (measured: two to five percent on loops that never run
//! them). Each answers [`Step::Slow`], having changed nothing, when its
//! case is not the plain one, and the VM runs the instruction.

use phera_bytecode::{
    FetchMode, IncDec, Instruction, NameId, PathBase, PathId, Reg, StaticId, SymbolId, Target,
};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::fast::{ScalarStep, store};
use crate::fast_values::value_step;
use crate::unit_caches::GlobalBinding;

impl Machine<'_> {
    /// Runs `instruction` if it is one of the cases above. Marked cold so
    /// that the loop's own code is laid out as if this branch were rare,
    /// which keeps tight loops that never take it as they were.
    #[cold]
    #[inline(never)]
    pub(super) fn further_step<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: Position,
    ) -> Step {
        match *instruction {
            // Large register windows and instrumented callers enter here.
            Instruction::GuardBuiltin { .. } => self.builtin_guard(position),
            Instruction::BindReference { path, src } => {
                let frame = position.frame;
                let Some(path) = self.code.function(frame.function).paths.get(path.index()) else {
                    return Step::Slow;
                };
                let (PathBase::Register(dst), []) = (path.base, path.steps.as_slice()) else {
                    return Step::Slow;
                };
                let Some(Some(value @ Value::Reference(_))) =
                    self.registers.slot_at(frame.base() + src.index())
                else {
                    return Step::Slow;
                };
                let slot = frame.base() + dst.index();
                // Replacing a typed property's last alias may unwrap its slot.
                if let Some(Some(Value::Reference(old))) = self.registers.slot_at(slot)
                    && std::rc::Rc::strong_count(old) == 2
                    && self
                        .property_references
                        .borrow()
                        .sole_object_holder(old)
                        .is_some()
                {
                    return Step::Slow;
                }
                self.registers.put(slot, value.clone());
                Step::Done(position.ip)
            }
            Instruction::DynamicInstanceOfBranch { src, class, target }
            | Instruction::DynamicInstanceOfBranchIf { src, class, target } => {
                // Leave backward edges to the VM's work counter.
                if target.index() < position.ip || (GUARDED && self.ids.has_doomed()) {
                    return Step::Slow;
                }
                let base = position.frame.base();
                let Some(Some(rhs)) = self.registers.slot_at(base + class.index()) else {
                    return Step::Slow;
                };
                let Some(name) = rhs.as_str_bytes().and_then(|b| std::str::from_utf8(b).ok())
                else {
                    return Step::Slow;
                };
                let answer = match self.registers.slot_at(base + src.index()) {
                    Some(Some(Value::Object(obj))) => {
                        self.classes.for_object(obj).is_some_and(|class| {
                            self.classes
                                .get_ref(name)
                                .is_some_and(|target| class.derives_from_index(target.index))
                        })
                    }
                    Some(Some(Value::Reference(_))) | Some(None) | None => return Step::Slow,
                    _ => false,
                };
                Step::Done(
                    if answer
                        == matches!(instruction, Instruction::DynamicInstanceOfBranchIf { .. })
                    {
                        target.index()
                    } else {
                        position.ip
                    },
                )
            }
            Instruction::CheckReturn { source } => {
                let frame = position.frame;
                let Some(Some(value)) = self.registers.slot_at(frame.base() + source.index())
                else {
                    return Step::Slow;
                };
                if value.is_reference() {
                    return Step::Slow;
                }
                if let Some(declared) = self.code.function(frame.function).return_type {
                    let ty = &self.code.unit(frame.function).types[declared.index()];
                    if let Some(float) = crate::types::widen_int_to_float(value, ty.mask) {
                        self.registers.put(frame.base() + source.index(), float);
                    } else if !crate::types::accepts_as_is(value, ty) {
                        return Step::Slow;
                    }
                }
                Step::Done(position.ip)
            }
            Instruction::ReturnChecked { source } => {
                if self
                    .code
                    .function(position.frame.function)
                    .returns_reference
                {
                    return Step::Slow;
                }
                self.leave_plain_general::<GUARDED>(position.frame, Some(source))
            }
            Instruction::Capture { src, kind } => {
                use phera_bytecode::CaptureKind;
                let base = position.frame.base();
                let Some(slot) = self.registers.slot_mut_at(base + src.index()) else {
                    return Step::Slow;
                };
                let value = match kind {
                    CaptureKind::Reference => crate::closures::captured_reference(slot),
                    CaptureKind::Value if slot.is_none() => return Step::Slow,
                    _ => slot.as_ref().map(|v| v.deref().clone()),
                };
                self.captures
                    .push(crate::closures::PendingCapture { base, value });
                Step::Done(position.ip)
            }
            Instruction::MakeClosure {
                dst,
                function,
                binding,
            } => {
                let frame = super::frame_view::FrameView {
                    frame: position.frame,
                    code: self.code,
                    extras: self.stack.current_extras(),
                    registers: self.registers,
                    classes: self.classes,
                };
                let Some(class) = self.classes.closure_class() else {
                    return Step::Slow;
                };
                if dst.index() >= frame.count() {
                    return Step::Slow;
                }
                let Ok(state) =
                    crate::closures::lexical_state(frame, function, binding, self.captures)
                else {
                    return Step::Slow;
                };
                let closure = crate::closures::allocate(self.classes, class, state);
                self.registers
                    .put(position.frame.base() + dst.index(), Value::Object(closure));
                Step::Done(position.ip)
            }
            // An object with ArrayAccess first, then an array.
            Instruction::FetchIndex {
                dst,
                base,
                index,
                mode: FetchMode::Read,
                ..
            } => match self.fetch_native_dimension(position, dst, base, index) {
                Step::Slow => self.value_step::<GUARDED>(instruction, position),
                done => done,
            },
            Instruction::FetchIndex { .. } => self.value_step::<GUARDED>(instruction, position),
            Instruction::InLiteralArray {
                dst,
                needle,
                haystack,
                strict,
            } => self.in_literal_array::<GUARDED>(position, dst, (needle, haystack, strict)),
            Instruction::CallNativeSite { site, dst } => {
                self.call_native_site::<GUARDED>(position, site, dst)
            }
            Instruction::GuardedNativeSite { site, dst, .. } => {
                self.guarded_native_site::<GUARDED>(position, site, dst)
            }
            Instruction::BinaryConstBranch {
                op,
                lhs,
                constant,
                target,
                ..
            } => self.binary_const_branch(position, (op, lhs, constant), target, false),
            Instruction::BinaryConstBranchIf {
                op,
                lhs,
                constant,
                target,
                ..
            } => self.binary_const_branch(position, (op, lhs, constant), target, true),
            Instruction::Fetch {
                dst,
                path,
                mode: FetchMode::Read,
            } => match self.fetch_property::<GUARDED>(position, dst, path) {
                Step::Slow => match self.fetch_local_element::<GUARDED>(
                    position,
                    dst,
                    (path, FetchMode::Read),
                ) {
                    Step::Slow => {
                        self.fetch_static::<GUARDED>(position, dst, (path, FetchMode::Read))
                    }
                    done => done,
                },
                done => done,
            },
            Instruction::Fetch {
                dst,
                path,
                mode: FetchMode::Destructure,
            } => self.fetch_local_element::<GUARDED>(position, dst, (path, FetchMode::Destructure)),
            Instruction::Fetch {
                dst,
                path,
                mode: mode @ (FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty),
            } => match self.quiet_variable(path, position) {
                Some(found) => self.store_quiet::<GUARDED>(position, dst, found),
                None => match self.fetch_property_quietly::<GUARDED>(position, dst, (path, mode)) {
                    Step::Slow => {
                        match self.fetch_local_element::<GUARDED>(position, dst, (path, mode)) {
                            Step::Slow => self.fetch_static::<GUARDED>(position, dst, (path, mode)),
                            done => done,
                        }
                    }
                    done => done,
                },
            },
            // Declared property first (disjoint from `[Index]`/`[Append]` dimensions),
            // then ArrayAccess dimensions, then plain array element writes.
            Instruction::AssignPath { path, src } => {
                self.assign_path_step::<GUARDED>(position, path, src)
            }
            Instruction::AssignPathFromLocal { path, src, dst } => {
                self.assign_path_from_local_step::<GUARDED>(position, (path, src, dst))
            }
            Instruction::AssignOpPath { op, dst, path, src } => {
                self.assign_operation::<GUARDED>(position, (op, dst), path, src)
            }
            Instruction::IncDecPath { mode, dst, path } => {
                self.inc_dec_path_step::<GUARDED>(position, (mode, dst), path)
            }
            Instruction::UnsetPath { path } => self.unset_path_step::<GUARDED>(position, path),
            Instruction::FetchNamedClassConstant { dst, class, name } => {
                self.fetch_named_class_constant::<GUARDED>(position, dst, (class, name))
            }
            Instruction::FetchClassConstant { dst, class, name } => {
                self.fetch_class_constant::<GUARDED>(position, dst, (class, name))
            }
            Instruction::FetchConstant { dst, constant } => {
                self.fetch_known_constant::<GUARDED>(position, dst, constant)
            }
            Instruction::Assign { local, src } => {
                self.assign_through_reference::<GUARDED>(position, local, src)
            }
            Instruction::BindGlobal { local, name } => {
                self.bind_known_global::<GUARDED>(position, local, name)
            }
            Instruction::FetchClassName { dst, class } => {
                self.fetch_class_name::<GUARDED>(position, dst, class)
            }
            Instruction::SendPath { path } => self.send_path_value(position, path),
            Instruction::SendSpread { src } => self.send_array_spread(position, src),
            Instruction::IterStart { iter, src, .. } => {
                self.start_array_iteration::<GUARDED>(position, iter, src)
            }
            Instruction::IterEnd { iter } => self.end_array_iteration::<GUARDED>(position, iter),
            Instruction::InstanceOf { dst, src, class } => {
                self.instance_of::<GUARDED>(position, dst, src, class)
            }
            Instruction::InstanceOfBranch { src, class, target } => {
                self.instance_of_branch::<GUARDED>(position, src, class, target, false)
            }
            Instruction::InstanceOfBranchIf { src, class, target } => {
                self.instance_of_branch::<GUARDED>(position, src, class, target, true)
            }
            _ => Step::Slow,
        }
    }

    /// `AssignPath`: a declared property first (disjoint from `[Index]` and
    /// `[Append]` dimensions), then `ArrayAccess` dimensions, then plain
    /// array element writes.
    #[inline(always)]
    pub(super) fn assign_path_step<const GUARDED: bool>(
        &mut self,
        position: Position,
        path: PathId,
        src: Reg,
    ) -> Step {
        match self.assign_property::<GUARDED>(position, path, (src, None)) {
            Step::Slow => {
                let written = if self.classes.has_dimensions {
                    self.write_dimension_path(position, path, src)
                } else {
                    Step::Slow
                };
                match written {
                    Step::Slow => self.write_static(position, path, src).unwrap_or_else(|| {
                        self.assign_element::<GUARDED>(position, path, (src, None))
                    }),
                    done => done,
                }
            }
            done => done,
        }
    }

    /// `AssignPathFromLocal`: only arrays are written here, so an
    /// `ArrayAccess` object on the path is left to the VM as well.
    #[inline(always)]
    pub(super) fn assign_path_from_local_step<const GUARDED: bool>(
        &mut self,
        position: Position,
        (path, src, dst): (PathId, Reg, Reg),
    ) -> Step {
        match self.assign_property::<GUARDED>(position, path, (src, Some(dst))) {
            Step::Slow => self.assign_element::<GUARDED>(position, path, (src, Some(dst))),
            done => done,
        }
    }

    /// `IncDecPath`: a declared property first, then an array element.
    #[inline(always)]
    pub(super) fn inc_dec_path_step<const GUARDED: bool>(
        &mut self,
        position: Position,
        (mode, dst): (IncDec, Reg),
        path: PathId,
    ) -> Step {
        match self.increment_property::<GUARDED>(position, (mode, dst), path) {
            Step::Slow => self.increment_element::<GUARDED>(position, (mode, dst), path),
            done => done,
        }
    }

    /// `UnsetPath`: an array element first, then a native `ArrayAccess` one.
    #[inline(always)]
    pub(super) fn unset_path_step<const GUARDED: bool>(
        &mut self,
        position: Position,
        path: PathId,
    ) -> Step {
        match self.unset_element::<GUARDED>(position, path) {
            Step::Slow if self.classes.has_dimensions => self.unset_dimension_path(position, path),
            done => done,
        }
    }

    pub(super) fn bind_initialized_static<const GUARDED: bool>(
        &mut self,
        position: Position,
        local: Reg,
        variable: StaticId,
        initialized: Target,
    ) -> Step {
        let Some(value) = self.initialized_static(position, variable) else {
            return Step::Slow;
        };
        self.store_quiet::<GUARDED>(
            Position {
                ip: initialized.index(),
                ..position
            },
            local,
            value,
        )
    }

    /// The value of static variable `variable` of `function` (not a
    /// closure's own statics) once it has one, seen through the reference
    /// cell it lives in: what a direct form reads in place of binding the
    /// local to that cell.
    pub(crate) fn direct_static_value(
        &self,
        function: crate::code_table::FunctionIndex,
        variable: StaticId,
    ) -> Option<Value> {
        let value = self.static_variables.get(&crate::references::StaticKey {
            function,
            variable: variable.0,
        })?;
        Some(match value {
            Value::Reference(cell) => crate::fast::duplicate(&*cell.try_borrow().ok()?),
            value => crate::fast::duplicate(value),
        })
    }

    fn initialized_static(&self, position: Position, variable: StaticId) -> Option<Value> {
        use crate::calls::prepared_call::CallKind;
        use crate::closures::{ClosureOrigin, ClosureState};
        use crate::references::StaticKey;

        if position.frame.kind() == CallKind::Closure {
            let native = self
                .current_context()?
                .closure()?
                .native
                .try_borrow()
                .ok()?;
            let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
            if state.origin == ClosureOrigin::Lexical {
                return state
                    .statics
                    .as_ref()?
                    .try_borrow()
                    .ok()?
                    .get(&variable.0)
                    .cloned();
            }
        }
        self.static_variables
            .get(&StaticKey {
                function: position.frame.function,
                variable: variable.0,
            })
            .cloned()
    }

    /// A quiet read of a plain variable (`$value ?? $default`): its value,
    /// or null without a warning when it is unset. `None` for any other
    /// path, a variable that is a PHP reference, or code whose variables
    /// can also be reached by name (top-level code, `extract`, `$$name`),
    /// where an empty register does not prove the variable unset.
    fn quiet_variable(&self, path: PathId, position: Position) -> Option<Value> {
        let function = self.code.function(position.frame.function);
        let path = function.paths.get(path.index())?;
        let (PathBase::Register(register), []) = (path.base, path.steps.as_slice()) else {
            return None;
        };
        self.quiet_local(position, register, function)
    }

    pub(super) fn quiet_local(
        &self,
        position: Position,
        register: Reg,
        function: &phera_bytecode::Function,
    ) -> Option<Value> {
        if function.dynamic_scope {
            return None;
        }
        match self
            .registers
            .window(position.frame.base() + register.index(), 1)
        {
            [Some(value)] => Some(value.try_deref().ok()?.clone()),
            [None] => Some(Value::Null),
            _ => None,
        }
    }

    /// `FetchConstant` of a scalar constant this site already read, while
    /// no constant has been defined since (see
    /// [`crate::unit_caches::CachedConstant`]).
    pub(super) fn fetch_known_constant<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        constant: SymbolId,
    ) -> Step {
        let Some(value) = self
            .code
            .cache(position.frame.function)
            .known_constant(constant.index(), self.constant_epoch)
        else {
            return Step::Slow;
        };
        self.store_quiet::<GUARDED>(position, destination, value)
    }

    /// `global $name` of a variable this site bound before, while it is
    /// where it was then (the same register of the same file-scope code, or
    /// the same entry of the globals table) and already a PHP reference:
    /// the local becomes another handle on it. The first binding, which
    /// makes the reference, is the VM's.
    pub(super) fn bind_known_global<const GUARDED: bool>(
        &mut self,
        position: Position,
        local: Reg,
        name: NameId,
    ) -> Step {
        let Some(binding) = self
            .code
            .cache(position.frame.function)
            .known_global(name.index())
        else {
            return Step::Slow;
        };
        let cell = match binding {
            GlobalBinding::Register { function, register } => {
                // The innermost of the file-scope frames at the bottom of
                // the stack holds the global variables (`Vm::global_frame`).
                let Some(file_scope) = self
                    .stack
                    .frames()
                    .iter()
                    .take_while(|frame| self.code.local(frame.function).is_none())
                    .last()
                else {
                    return Step::Slow;
                };
                if file_scope.function != function {
                    return Step::Slow;
                }
                let index = file_scope.base() + register.index();
                match self.registers.window(index, 1).first() {
                    Some(Some(Value::Reference(cell))) => cell,
                    _ => return Step::Slow,
                }
            }
            GlobalBinding::Table { index } => {
                let names = &self.code.cache(position.frame.function).names;
                let Some(name) = names.get(name.index()) else {
                    return Step::Slow;
                };
                match self
                    .globals
                    .reference_at(index as usize, name.text.as_bytes())
                {
                    Some(cell) => cell,
                    None => return Step::Slow,
                }
            }
        };
        let value = Value::Reference(cell.clone());
        self.store_quiet::<GUARDED>(position, local, value)
    }

    /// `$global = $scalar` where the local is a PHP reference that holds a
    /// scalar or a string: the value goes into the shared cell, as the
    /// VM's `Assign` writes it. Nothing is released that could run PHP
    /// code, no typed property constrains the reference, and no `foreach`
    /// of the frame can be iterating it (the frame has no side table).
    fn assign_through_reference<const GUARDED: bool>(
        &mut self,
        position: Position,
        local: Reg,
        source: Reg,
    ) -> Step {
        if GUARDED || position.frame.has_extras() {
            return Step::Slow;
        }
        let slots = self.registers.tail_mut(position.frame.base());
        let Some(Some(Value::Reference(cell))) = slots.get(local.index()) else {
            return Step::Slow;
        };
        if !self.property_references.borrow().constraints.is_empty() {
            return Step::Slow;
        }
        let value = match slots.get(source.index()) {
            Some(Some(value)) if is_plain_scalar(value) => value.clone(),
            _ => return Step::Slow,
        };
        let Ok(mut target) = cell.try_borrow_mut() else {
            return Step::Slow;
        };
        if !is_plain_scalar(&target) {
            return Step::Slow;
        }
        *target = value;
        Step::Done(position.ip)
    }

    /// Stores what a quiet read found.
    pub(super) fn store_quiet<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        value: Value,
    ) -> Step {
        let slots = self.registers.tail_mut(position.frame.base());
        match store::<GUARDED, _>(slots, destination, value) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }

    /// A simple instruction on values other than integers, on the running
    /// frame's registers. `Machine::step` calls it directly for the value
    /// operators, so that they pass one dispatch, not three.
    #[inline(never)]
    pub(super) fn value_step<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: Position,
    ) -> Step {
        let slots = self.registers.tail_mut(position.frame.base());
        let mut ip = position.ip;
        match value_step::<GUARDED>(instruction, slots, &mut ip) {
            ScalarStep::Fallback => Step::Slow,
            // A jump back is a loop round, like one in the inner loop.
            ScalarStep::Complete if ip < position.ip && self.spend_work() => {
                self.publish(ip);
                Step::Yield
            }
            ScalarStep::Complete | ScalarStep::Released => Step::Done(ip),
        }
    }

    /// `BinaryConstBranch` (`when` false) and `BinaryConstBranchIf` (`when`
    /// true): the comparison of a register with a literal of the file, which
    /// stays where it is. Whatever the value tier leaves to the VM goes to
    /// its general handler, which loads the literal first.
    #[inline(never)]
    pub(super) fn binary_const_branch(
        &mut self,
        position: Position,
        (op, lhs, constant): (phera_bytecode::BinaryOp, Reg, phera_bytecode::ConstId),
        target: Target,
        when: bool,
    ) -> Step {
        let code = self.code;
        let Some(right) = code
            .cache(position.frame.function)
            .constants
            .get(constant.index())
        else {
            return Step::Slow;
        };
        let Some(Some(left)) = self.registers.slot_at(position.frame.base() + lhs.index()) else {
            return Step::Slow;
        };
        let Some(holds) = crate::fast_values::binary_condition(op, &left.deref(), right) else {
            return Step::Slow;
        };
        if holds != when {
            return Step::Done(position.ip);
        }
        // A jump back is a loop round, like one in the inner loop.
        if target.index() < position.ip && self.spend_work() {
            self.publish(target.index());
            return Step::Yield;
        }
        Step::Done(target.index())
    }
}

/// A value whose release never runs PHP code: no array, object or resource.
fn is_plain_scalar(value: &Value) -> bool {
    matches!(
        value,
        Value::Null
            | Value::Bool(_)
            | Value::Int(_)
            | Value::Float(_)
            | Value::InternedStr(_)
            | Value::String(_)
    )
}
