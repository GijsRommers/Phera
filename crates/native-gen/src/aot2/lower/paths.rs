//! Places inside values: `$this->items[$key]`, `$row['id']`, `$this->n++`.
//!
//! A read walks its path with borrowed values and takes one reference at the
//! end, so `$this->a->b['k']` touches one reference count, not three. A write
//! walks the same way to the last place and hands the rest to one helper.

use phera_bytecode::facts::{ClassBound, PropFlags, SoundMask, SoundType};
use phera_bytecode::{
    BinaryOp, FetchMode, IncDec, Instruction as I, PathBase, PathId, Reg, Step, Target,
};

use super::super::flow::Kind;
use super::super::resolve;
use super::ops::{delta, is_quiet, mode_number, slot_value};
use super::{Body, LOADED, Mode, Next, Operand, Rep, Slot, State};

/// The key of `$a[] = ...`.
const APPEND: &str = "Aot2Val::UNDEF";

/// A value on the way along a path.
enum At {
    /// The receiver itself, known by its handle.
    This,
    Value(Found),
}

/// A value reached by a path.
struct Found {
    text: String,
    value: Slot,
    /// Whether the text already comes with a reference of its own.
    owned: bool,
}

/// Steps that the runtime takes as one: `rt.peek_path(base, steps, mode)`.
struct Run {
    base: String,
    steps: String,
}

/// Where a write goes.
enum Place {
    /// A declared property: the object's handle and the slot.
    Property(String, resolve::Slot),
    /// A property found by name: the object and the name's number.
    Named(String, u32),
    /// An element of a variable.
    Elements(usize, Vec<String>),
    /// An element of a variable that is a reference, by the reference's slot.
    Shared(usize, Vec<String>),
    /// An element of a declared property.
    PropertyElements(String, resolve::Slot, Vec<String>),
    /// A static property: a class operand and the name's number.
    Static(String, u32),
    /// An element of a static property's array: the class operand, the
    /// name's number and the keys.
    StaticElements(String, u32, Vec<String>),
}

impl Body<'_> {
    pub(super) fn path_op(&mut self, state: &mut State, index: usize, op: I) -> Next {
        let done = match op {
            I::FetchProp {
                dst, path, mode, ..
            }
            | I::FetchIndex {
                dst, path, mode, ..
            }
            | I::Fetch { dst, path, mode } => {
                if let Some(next) = self.attempt_fetch(state, dst.index(), path, mode) {
                    return next;
                }
                if let Some(next) = self.fetch_and_test(state, index, dst, path, mode) {
                    return next;
                }
                if let Some(next) = self.fetch_and_compare(state, index, dst, path, mode) {
                    return next;
                }
                self.fetch(state, dst.index(), path, mode)
            }
            I::IssetPath { dst, path } => self.isset(state, dst, path),
            I::AppendLocal { local, src } => {
                self.defined(state, src.index());
                self.append_local(state, local.index(), src.index())
            }
            I::AssignProp { src, path, .. } | I::AssignPath { path, src } => {
                if let Some(next) = self.attempt_assign(state, path, src) {
                    return next;
                }
                self.assign_path(state, path, src, None)
            }
            I::AssignPathFromLocal { path, src, dst } => {
                // The value is worth a copy only where something reads it.
                let dst = self.is_used_after(index, dst).then_some(dst);
                if dst.is_none()
                    && let Some(next) = self.attempt_assign(state, path, src)
                {
                    return next;
                }
                self.assign_path(state, path, src, dst)
            }
            I::AssignOpPath { op, dst, path, src } => {
                self.defined(state, src.index());
                let unused = !self.is_used_after(index, dst);
                if op == BinaryOp::Concat {
                    self.append_path(state, dst.index(), path, src.index(), unused)
                } else {
                    self.modify(state, dst.index(), path, Change::Op(op, src), unused)
                }
            }
            I::IncDecProp {
                dst, path, mode, ..
            }
            | I::IncDecPath { mode, dst, path } => {
                let unused = !self.is_used_after(index, dst);
                self.modify(state, dst.index(), path, Change::IncDec(mode), unused)
            }
            I::UnsetPath { path } => {
                if self.is_unusual(state, path)
                    && let Some(next) =
                        self.attempt_into(state, None, |body, state| body.unset(state, path))
                {
                    return next;
                }
                self.unset(state, path)
            }
            _ => None,
        };
        match done {
            Some(()) => Next::Continue,
            None => self.side_exit(state),
        }
    }

    fn is_used_after(&self, index: usize, reg: Reg) -> bool {
        self.flow
            .live
            .contains(self.flow.steps[index].next, reg.index())
    }

    // Reads.

    /// `dst = <path>`.
    pub(super) fn fetch(
        &mut self,
        state: &mut State,
        dst: usize,
        path: PathId,
        mode: FetchMode,
    ) -> Option<()> {
        if self.is_temp(dst) && !self.path_reads(path, dst) {
            self.release(state, dst);
        }
        let place = self.f.paths.get(path.index())?;
        if let (PathBase::Register(base), []) = (place.base, place.steps.as_slice()) {
            return self.fetch_variable(state, dst, base.index(), mode);
        }
        let found = self.read(state, path, mode, true)?;
        self.keep(state, dst, found);
        Some(())
    }

    /// `$x ?? ...`, where an unassigned variable is null.
    fn fetch_variable(
        &mut self,
        state: &mut State,
        dst: usize,
        base: usize,
        mode: FetchMode,
    ) -> Option<()> {
        self.load_text(state, base);
        let mut value = state[base];
        if !is_quiet(mode) || !value.may_be(SoundMask::UNDEF) || value.rep() != Rep::Boxed {
            self.defined(state, base);
            self.copy(state, dst, base);
            return Some(());
        }
        value.mask = SoundMask(value.mask.0 & !SoundMask::UNDEF.0 | SoundMask::NULL.0);
        let found = Found {
            text: format!("{}.or_null()", self.bare(state, base)),
            value,
            owned: false,
        };
        self.keep(state, dst, found);
        Some(())
    }

    /// Stores a found value in a register, with a reference of its own.
    fn keep(&mut self, state: &mut State, dst: usize, found: Found) {
        let mut value = found.value;
        value.owned = value.counted;
        let text = match value.rep() {
            Rep::Boxed if found.owned || !value.counted => found.text,
            Rep::Boxed => format!("own(rt, {})", found.text),
            Rep::Int if !found.owned => format!("as_int(rt, {})", found.text),
            _ => Self::unbox(value, &found.text),
        };
        let text = if state[dst].holds() {
            let temp = self.temp();
            self.line(&format!("let {temp} = {text};"));
            temp
        } else {
            text
        };
        self.replace(state, dst, value, &text);
    }

    /// A fetch whose only reader is the branch behind it needs no reference.
    fn fetch_and_test(
        &mut self,
        state: &mut State,
        index: usize,
        dst: Reg,
        path: PathId,
        mode: FetchMode,
    ) -> Option<Next> {
        let next = self.flow.steps[index].next;
        let Kind::Op(op) = self.flow.steps.get(next)?.kind else {
            return None;
        };
        let (reg, target, on_null, when): (Reg, Target, bool, bool) = match op {
            I::JumpIf { condition, target } => (condition, target, false, true),
            I::JumpIfNot { condition, target } => (condition, target, false, false),
            I::JumpIfNull { value, target, .. } => (value, target, true, true),
            I::JumpIfNotNull { value, target, .. } => (value, target, true, false),
            _ => return None,
        };
        let jump = self.flow.step_at(target)?;
        let dead = reg == dst
            && !self.flow.is_start(next)
            && !self.is_used_after(next, dst)
            && !self.flow.live.contains(jump, dst.index())
            && !state[dst.index()].holds();
        let place = self.f.paths.get(path.index())?;
        if !dead || place.steps.is_empty() {
            return None;
        }
        if let Some(run) = self.last_run(state, path, mode)? {
            let method = if on_null {
                "is_null_path"
            } else {
                "truthy_path"
            };
            let answer = self.test(state, method, &run, mode, "");
            state[dst.index()] = Slot::EMPTY;
            return Some(self.branch(state, next, &format!("{answer} != 0"), when, target));
        }
        let found = self.read(state, path, mode, false)?;
        // A borrowed read can be replayed. Leave at the fetch while its
        // input is still live so the VM warns at the following branch.
        if !on_null && found.value.may_be(SoundMask::FLOAT) {
            self.decline_if(state, &format!("{}.is_nan()", found.text));
        }
        state[dst.index()] = Slot::EMPTY;
        let text = &found.text;
        let condition = match (on_null, found.value.rep()) {
            (true, _) if !found.value.may_be(SoundMask::NULL) => "false".to_owned(),
            (true, _) => format!("{text}.is_null()"),
            (false, Rep::Bool) => format!("{text}.is_true()"),
            (false, Rep::Int) => format!("as_int(rt, {text}) != 0"),
            (false, Rep::Float) => format!("{text}.as_float() != 0.0"),
            (false, _) => format!("truthy(rt, {text})"),
        };
        Some(self.branch(state, next, &condition, when, target))
    }

    fn isset(&mut self, state: &mut State, dst: Reg, path: PathId) -> Option<()> {
        if let Some(run) = self.last_run(state, path, FetchMode::Isset)? {
            let null = self.test(state, "is_null_path", &run, FetchMode::Isset, "");
            let set = format!("{null} == 0");
            self.put(state, dst, Slot::BOOL, &set, &[dst.index()]);
            return Some(());
        }
        let found = self.read(state, path, FetchMode::Isset, false)?;
        let temp = self.temp();
        self.line(&format!("let {temp} = !{}.is_null();", found.text));
        if found.owned {
            // The property it came from still holds it.
            self.line(&format!("drop_ref(rt, {});", found.text));
        }
        self.put(state, dst, Slot::BOOL, &temp, &[dst.index()]);
        Some(())
    }

    /// `if ($route['method'] === $method)`: an element that is only compared
    /// stays where it is.
    fn fetch_and_compare(
        &mut self,
        state: &mut State,
        index: usize,
        dst: Reg,
        path: PathId,
        mode: FetchMode,
    ) -> Option<Next> {
        let next = self.flow.steps[index].next;
        let Kind::Op(op) = self.flow.steps.get(next)?.kind else {
            return None;
        };
        let (op, lhs, rhs) = match op {
            I::Binary { op, lhs, rhs, .. }
            | I::BinaryBranch { op, lhs, rhs, .. }
            | I::BinaryBranchIf { op, lhs, rhs, .. } => (op, lhs, rhs),
            _ => return None,
        };
        if !matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical) || lhs == rhs {
            return None;
        }
        let other = if lhs == dst { rhs } else { lhs };
        let dead = (lhs == dst || rhs == dst)
            && !self.flow.is_start(next)
            && !self.is_used_after(next, dst)
            && !state[dst.index()].holds();
        let used = state[other.index()];
        if !dead || used.may_be(SoundMask::UNDEF) || used.rep() == Rep::Empty {
            return None;
        }
        if let Kind::Op(I::BinaryBranch { target, .. } | I::BinaryBranchIf { target, .. }) =
            self.flow.steps[next].kind
        {
            let jump = self.flow.step_at(target)?;
            if self.flow.live.contains(jump, dst.index()) {
                return None;
            }
        }
        let run = self.last_run(state, path, mode)??;
        let answer = if used.literal != LOADED {
            let literal = format!(", {}", used.literal);
            self.test(state, "is_literal_path", &run, mode, &literal)
        } else {
            let (text, made) = self.boxed(state, Operand::Reg(other.index()));
            let temp = self.temp();
            self.line(&format!(
                "let {temp} = rt.same_path({}, {}, {}, {text});",
                run.base,
                run.steps,
                mode_number(mode)
            ));
            self.drop_boxes(&[made]);
            self.decline_if(state, &format!("{temp} == COMPARE_DECLINED"));
            temp
        };
        state[dst.index()] = Slot::EMPTY;
        let same = u32::from(op == BinaryOp::Identical);
        let condition = format!("{answer} == {same}");
        match self.flow.steps[next].kind {
            Kind::Op(I::BinaryBranch { target, .. }) => {
                Some(self.branch(state, next, &condition, false, target))
            }
            Kind::Op(I::BinaryBranchIf { target, .. }) => {
                Some(self.branch(state, next, &condition, true, target))
            }
            Kind::Op(I::Binary { dst: to, .. }) => {
                self.put(state, to, Slot::BOOL, &condition, &[]);
                self.absorbed = Some(next);
                Some(Next::Continue)
            }
            _ => None,
        }
    }

    /// A test of the value at the end of a run, as a number that is 0 or 1.
    fn test(
        &mut self,
        state: &State,
        method: &str,
        run: &Run,
        mode: FetchMode,
        rest: &str,
    ) -> String {
        let temp = self.temp();
        self.line(&format!(
            "let {temp} = rt.{method}({}, {}, {}{rest});",
            run.base,
            run.steps,
            mode_number(mode)
        ));
        self.decline_if(state, &format!("{temp} == COMPARE_DECLINED"));
        temp
    }

    /// How many of `steps` the runtime can take at once from a value of type
    /// `ty`, and what is there. A number or a boolean is better read on its
    /// own, as what it is.
    fn run_length(
        &self,
        state: &State,
        mut ty: SoundType,
        steps: &[Step],
        mode: FetchMode,
    ) -> (usize, Slot) {
        let mut value = Slot::VALUE;
        for (count, step) in steps.iter().enumerate() {
            value = match *step {
                Step::Property(name) => {
                    let slot = self
                        .unit
                        .names
                        .get(name.index())
                        .and_then(|name| self.world.property(ty, name, self.scope))
                        .filter(|slot| !is_quiet(mode) || slot.has_default);
                    let Some(slot) = slot else {
                        return (count, value);
                    };
                    slot_value(slot.ty)
                }
                Step::Index(key) if state[key.index()].may_be(SoundMask::UNDEF) => {
                    return (count, value);
                }
                Step::Index(_) => Slot::VALUE,
                _ => return (count, value),
            };
            ty = value.ty();
        }
        (steps.len(), value)
    }

    /// The text of steps [`Body::run_length`] accepted.
    fn run_steps(&mut self, state: &mut State, ty: SoundType, steps: &[Step]) -> Option<String> {
        let mut texts = Vec::new();
        let mut ty = ty;
        for step in steps {
            let (text, value) = match *step {
                Step::Property(name) => {
                    let name = self.unit.names.get(name.index())?;
                    let slot = self.world.property(ty, name, self.scope)?;
                    (format!("Slot({})", slot.index), slot_value(slot.ty))
                }
                Step::Index(key) => {
                    let slot = key.index();
                    let text = match (state[slot].literal, state[slot].rep()) {
                        (LOADED, Rep::Int) => format!("At({})", self.bare(state, slot)),
                        (LOADED, _) => format!("Key({})", self.key(state, key)?),
                        (literal, _) => format!("Lit({literal})"),
                    };
                    (text, Slot::VALUE)
                }
                _ => return None,
            };
            texts.push(text);
            ty = value.ty();
        }
        let mut text = "()".to_owned();
        for step in texts.iter().rev() {
            text = format!("({step}, {text})");
        }
        Some(text)
    }

    /// The type steps from `at` start with, and the base of a run.
    fn run_base(&mut self, at: &At) -> (SoundType, String) {
        let ty = self.type_at(at);
        (ty, self.object_value(at))
    }

    fn type_at(&self, at: &At) -> SoundType {
        match at {
            At::This => self.world.this_type(self.scope),
            At::Value(found) => found.value.ty(),
        }
    }

    /// Walks a path up to steps the runtime can take as one with a test at
    /// the end. `Some(None)`, with nothing done: there are none.
    #[allow(clippy::option_option)]
    fn last_run(
        &mut self,
        state: &mut State,
        path: PathId,
        mode: FetchMode,
    ) -> Option<Option<Run>> {
        let path = self.f.paths.get(path.index())?;
        let steps = path.steps.as_slice();
        // Which steps are left is known from the types alone.
        let ty = match path.base {
            PathBase::This { .. } if self.scope.is_some() && !self.is_static => {
                self.world.this_type(self.scope)
            }
            PathBase::Register(reg) => {
                if state[reg.index()].rep() != Rep::Boxed {
                    return Some(None);
                }
                state[reg.index()].ty()
            }
            _ => return Some(None),
        };
        let (count, value) = self.run_length(state, ty, steps, mode);
        if count != steps.len() || steps.is_empty() || value.rep() != Rep::Boxed {
            return Some(None);
        }
        let at = self.walk(state, path.base, &[], mode, false)?;
        let (ty, base) = self.run_base(&at);
        let steps = self.run_steps(state, ty, steps)?;
        Some(Some(Run { base, steps }))
    }

    /// The value at the end of a path, with everything that would warn,
    /// throw or run PHP code left to the interpreter. `own` asks for a
    /// reference where that is cheaper than taking one afterwards.
    fn read(
        &mut self,
        state: &mut State,
        path: PathId,
        mode: FetchMode,
        own: bool,
    ) -> Option<Found> {
        let path = self.f.paths.get(path.index())?;
        if let PathBase::NamedStaticProperty { class, name, .. } = path.base {
            let class = self.class_operand(state, class)?;
            let owned = own && path.steps.is_empty();
            let method = if owned {
                "static_prop"
            } else {
                "peek_static_prop"
            };
            let call = format!(
                "rt.{method}({class}, {}, {})",
                self.name_id(name),
                self.func()
            );
            let found = Found {
                text: self.answer(state, &call),
                value: Slot::VALUE,
                owned,
            };
            return match self.along(state, At::Value(found), &path.steps, mode, own)? {
                At::This => None,
                At::Value(found) => Some(found),
            };
        }
        match self.walk(state, path.base, &path.steps, mode, own)? {
            At::This => {
                // `get_class($this)`
                let temp = self.temp();
                self.line(&format!("let {temp} = rt.this_value(this);"));
                Some(Found {
                    text: temp,
                    value: Slot::typed(self.world.this_type(self.scope)),
                    owned: false,
                })
            }
            At::Value(found) => Some(found),
        }
    }

    fn walk(
        &mut self,
        state: &mut State,
        base: PathBase,
        steps: &[Step],
        mode: FetchMode,
        own: bool,
    ) -> Option<At> {
        let at = match base {
            PathBase::This { .. } if self.scope.is_some() && !self.is_static => At::This,
            PathBase::Register(reg) => {
                let slot = reg.index();
                self.look(state, slot);
                self.load_text(state, slot);
                let may_miss = state[slot].may_be(SoundMask::UNDEF);
                if may_miss && !is_quiet(mode) {
                    self.defined(state, slot);
                }
                let (text, None) = self.boxed(state, Operand::Reg(slot)) else {
                    // An integer has no properties and no elements.
                    return None;
                };
                let quiet = may_miss && is_quiet(mode);
                At::Value(Found {
                    text: if quiet {
                        format!("{text}.or_null()")
                    } else {
                        text
                    },
                    value: if quiet { Slot::VALUE } else { state[slot] },
                    owned: false,
                })
            }
            _ => return None,
        };
        self.along(state, at, steps, mode, own)
    }

    fn along(
        &mut self,
        state: &mut State,
        mut at: At,
        steps: &[Step],
        mode: FetchMode,
        own: bool,
    ) -> Option<At> {
        let mut position = 0;
        while let Some(step) = steps.get(position) {
            let ty = self.type_at(&at);
            let (count, value) = self.run_length(state, ty, &steps[position..], mode);
            let is_literal = |step: &Step| matches!(step, Step::Index(key) if state[key.index()].literal != LOADED);
            if (count > 1 || count == 1 && is_literal(step)) && value.rep() == Rep::Boxed {
                let base = self.object_value(&at);
                let run = self.run_steps(state, ty, &steps[position..position + count])?;
                position += count;
                let own = own && position == steps.len();
                let method = if own { "read_path" } else { "peek_path" };
                let call = format!("rt.{method}({base}, {run}, {})", mode_number(mode));
                at = At::Value(Found {
                    text: self.answer(state, &call),
                    value,
                    owned: own,
                });
                continue;
            }
            position += 1;
            let own = own && position == steps.len();
            at = At::Value(match *step {
                Step::Property(name) => self.read_property(state, &at, name, mode, own)?,
                Step::Index(key) => {
                    let At::Value(base) = &at else { return None };
                    let is_text = base.value.mask == SoundMask::STRING;
                    let base = base.text.clone();
                    if is_text
                        && state[key.index()].rep() == Rep::Int
                        && mode != FetchMode::Destructure
                    {
                        let call = format!(
                            "rt.byte_at({base}, {}, {})",
                            self.bare(state, key.index()),
                            mode_number(mode)
                        );
                        let mut value = Slot::BYTE;
                        if is_quiet(mode) {
                            value.mask = value.mask.union(SoundMask::NULL);
                        }
                        at = At::Value(Found {
                            text: self.answer(state, &call),
                            value,
                            owned: true,
                        });
                        continue;
                    }
                    let key = self.key(state, key)?;
                    let method = if own { "dim" } else { "peek_dim" };
                    let call = format!("rt.{method}({base}, {key}, {})", mode_number(mode));
                    Found {
                        text: self.answer(state, &call),
                        value: Slot::VALUE,
                        owned: own,
                    }
                }
                Step::DynamicProperty(name) => {
                    self.load_text(state, name.index());
                    self.defined(state, name.index());
                    let object = self.object_value(&at);
                    let name = self.boxed(state, Operand::Reg(name.index())).0;
                    let call = format!(
                        "rt.peek_prop_of({object}, {name}, {}, {})",
                        mode_number(mode),
                        self.func()
                    );
                    Found {
                        text: self.answer(state, &call),
                        value: Slot::VALUE,
                        owned: false,
                    }
                }
                Step::Append => return None,
            });
        }
        Some(at)
    }

    fn read_property(
        &mut self,
        state: &State,
        object: &At,
        name: phera_bytecode::NameId,
        mode: FetchMode,
        own: bool,
    ) -> Option<Found> {
        match self.property(object, name)? {
            // Where a missing value is no error, it must also be rare.
            Place::Property(handle, slot) if !is_quiet(mode) || slot.has_default => {
                let value = slot_value(slot.ty);
                let own = own && value.rep() == Rep::Boxed;
                let method = if own { "read" } else { "peek" };
                let call = format!("rt.{method}_prop_slot({handle}, {})", slot.index);
                Some(Found {
                    text: self.answer(state, &call),
                    value,
                    owned: own,
                })
            }
            _ => {
                let object = self.object_value(object);
                let call = format!(
                    "rt.peek_prop({object}, {}, {}, {})",
                    self.name_id(name),
                    mode_number(mode),
                    self.func()
                );
                Some(Found {
                    text: self.answer(state, &call),
                    value: Slot::VALUE,
                    owned: false,
                })
            }
        }
    }

    /// Where `object->name` is.
    fn property(&self, object: &At, name: phera_bytecode::NameId) -> Option<Place> {
        let text = self.unit.names.get(name.index())?;
        let (handle, ty) = match object {
            At::This => ("this".to_owned(), self.world.this_type(self.scope)),
            At::Value(found) => (format!("{}.handle()", found.text), found.value.ty()),
        };
        Some(match self.world.property(ty, text, self.scope) {
            Some(slot) => Place::Property(handle, slot),
            None => Place::Named(String::new(), self.name_id(name)),
        })
    }

    fn object_value(&mut self, object: &At) -> String {
        match object {
            At::This => {
                let temp = self.temp();
                self.line(&format!("let {temp} = rt.this_value(this);"));
                temp
            }
            At::Value(found) => found.text.clone(),
        }
    }

    /// Calls a helper and leaves when it declines.
    fn answer(&mut self, state: &State, call: &str) -> String {
        let temp = self.temp();
        self.line(&format!("let {temp} = {call};"));
        self.decline_if(state, &format!("{temp}.declined()"));
        format!("{temp}.val()")
    }

    /// A key that is a string constant. The one in the constants comes with
    /// its hash, the one in a word has to be looked up first.
    pub(super) fn literal_key(&mut self, state: &State, slot: usize) -> Option<String> {
        let literal = state[slot].literal;
        if literal == super::LOADED {
            return None;
        }
        let temp = self.temp();
        self.line(&format!("let {temp} = rt.constant({literal});"));
        Some(temp)
    }

    /// An array key. An integer past 48 bits leaves, so that no key needs a
    /// box the rest of the instruction would have to drop.
    fn key(&mut self, state: &mut State, key: Reg) -> Option<String> {
        let slot = key.index();
        if let Some(key) = self.literal_key(state, slot) {
            return Some(key);
        }
        self.defined(state, slot);
        if state[slot].rep() != Rep::Int {
            return Some(self.boxed(state, Operand::Reg(slot)).0);
        }
        let bare = self.bare(state, slot);
        let temp = self.temp();
        self.line(&format!(
            "let Some({temp}) = Aot2Val::int48({bare}) else {{"
        ));
        self.nested_decline(state);
        self.line("};");
        Some(temp)
    }

    pub(super) fn path_reads(&self, path: PathId, reg: usize) -> bool {
        let Some(path) = self.f.paths.get(path.index()) else {
            return true;
        };
        matches!(path.base, PathBase::Register(base) if base.index() == reg)
            || path
                .steps
                .iter()
                .any(|step| matches!(step, Step::Index(key) | Step::DynamicProperty(key) if key.index() == reg))
    }

    // Writes.

    /// Walks to the place a path names. Nothing has been written yet.
    fn place(&mut self, state: &mut State, path: PathId) -> Option<Place> {
        if self.mode == Mode::Leaf {
            return None;
        }
        let path = self.f.paths.get(path.index())?;
        if let PathBase::NamedStaticProperty { class, name, .. } = path.base {
            if path.steps.is_empty() {
                let class = self.class_operand(state, class)?;
                return Some(Place::Static(class, self.name_id(name)));
            }
            // `static::$cache[$key] = $value`: the dims are written into a
            // copy of the array read with a reference of its own, which is
            // then stored back.
            if !path
                .steps
                .iter()
                .all(|step| matches!(step, Step::Index(_) | Step::Append))
            {
                return None;
            }
            let class = self.class_operand(state, class)?;
            let keys = self.keys(state, &path.steps)?;
            return Some(Place::StaticElements(class, self.name_id(name), keys));
        }
        let elements = path
            .steps
            .iter()
            .rev()
            .take_while(|step| matches!(step, Step::Index(_) | Step::Append))
            .count();
        let (way, elements) = path.steps.split_at(path.steps.len() - elements);
        let Some((last, way)) = way.split_last() else {
            let PathBase::Register(base) = path.base else {
                return None;
            };
            if elements.is_empty() {
                return None;
            }
            if self.bound(state, base.index()).is_some() {
                let cell = self.bind(state, base.index())?;
                let keys = self.keys(state, elements)?;
                return Some(Place::Shared(cell, keys));
            }
            let keys = self.keys(state, elements)?;
            let boxed = matches!(state[base.index()].rep(), Rep::Boxed | Rep::Empty);
            return boxed.then(|| Place::Elements(base.index(), keys));
        };
        let Step::Property(name) = *last else {
            return None;
        };
        let object = self.walk(state, path.base, way, FetchMode::Read, false)?;
        let place = self.property(&object, name)?;
        if elements.is_empty() {
            return Some(match place {
                Place::Property(handle, slot) if is_plain(slot.flags) => {
                    Place::Property(handle, slot)
                }
                _ => Place::Named(self.object_value(&object), self.name_id(name)),
            });
        }
        let keys = self.keys(state, elements)?;
        match place {
            Place::Property(handle, slot) if is_plain(slot.flags) => {
                Some(Place::PropertyElements(handle, slot, keys))
            }
            _ => None,
        }
    }

    fn keys(&mut self, state: &mut State, steps: &[Step]) -> Option<Vec<String>> {
        steps
            .iter()
            .map(|step| match *step {
                Step::Index(key) => self.key(state, key),
                _ => Some(APPEND.to_owned()),
            })
            .collect()
    }

    /// Writes a borrowed value of type `value` to a place. `boxes` are
    /// dropped in any case, and the body leaves when the write declines.
    fn store(
        &mut self,
        state: &mut State,
        place: &Place,
        text: &str,
        value: Slot,
        boxes: &[Option<String>],
    ) {
        let func = self.func();
        let call = match place {
            Place::Property(handle, slot) => {
                format!("rt.write_prop_slot({handle}, {}, {text})", slot.index)
            }
            Place::Named(object, name) => {
                format!("rt.write_prop({object}, {name}, {text}, {func})")
            }
            Place::PropertyElements(handle, slot, keys) => format!(
                "rt.write_prop_path({handle}, {}, &[{}], {text})",
                slot.index,
                keys.join(", ")
            ),
            Place::Shared(cell, keys) => {
                format!("rt.write_cell(r{cell}, &[{}], {text})", keys.join(", "))
            }
            Place::Static(class, name) => {
                format!("rt.write_static_prop({class}, {name}, {text}, {func})")
            }
            Place::StaticElements(class, name, keys) => {
                return self.store_static_elements(state, class, *name, keys, text, boxes);
            }
            Place::Elements(base, keys) => {
                let old = self.boxed(state, Operand::Reg(*base)).0;
                let call = format!("rt.write_dims({old}, &[{}], {text})", keys.join(", "));
                return self.consume(state, *base, Slot::ARRAY, &call, boxes);
            }
        };
        debug_assert!(value.rep() != Rep::Empty);
        let temp = self.temp();
        self.line(&format!("let {temp} = {call};"));
        self.drop_boxes(boxes);
        self.decline_if(state, &format!("!{temp}"));
    }

    /// `static::$prop[$key] = $value`: the array is read with a reference of
    /// its own, the dims are written into it, and it is stored back. Every
    /// step declines before its own effect, so a leave repeats the whole
    /// assignment in the interpreter.
    fn store_static_elements(
        &mut self,
        state: &mut State,
        class: &str,
        name: u32,
        keys: &[String],
        text: &str,
        boxes: &[Option<String>],
    ) {
        let func = self.func();
        let read = self.temp();
        self.line(&format!(
            "let {read} = rt.static_prop({class}, {name}, {func});"
        ));
        self.line(&format!("if {read}.declined() {{"));
        self.depth += 1;
        self.drop_boxes(boxes);
        self.decline(state);
        self.depth -= 1;
        self.line("}");
        let written = self.temp();
        self.line(&format!(
            "let {written} = rt.write_dims({read}.val(), &[{}], {text});",
            keys.join(", ")
        ));
        self.drop_boxes(boxes);
        self.line(&format!("if {written}.declined() {{"));
        self.depth += 1;
        // A declined write kept its base: give the read reference back.
        self.line(&format!("drop_ref(rt, {read}.val());"));
        self.decline(state);
        self.depth -= 1;
        self.line("}");
        let stored = self.temp();
        self.line(&format!(
            "let {stored} = rt.write_static_prop({class}, {name}, {written}.val(), {func});"
        ));
        self.line(&format!("drop_ref(rt, {written}.val());"));
        self.decline_if(state, &format!("!{stored}"));
    }

    /// The value at a place that is about to be written again.
    fn load(&mut self, state: &State, place: &Place) -> Option<Found> {
        let read = mode_number(FetchMode::Read);
        let func = self.func();
        let (call, value, owned) = match place {
            Place::Property(handle, slot) => (
                format!("rt.peek_prop_slot({handle}, {})", slot.index),
                slot_value(slot.ty),
                false,
            ),
            Place::Named(object, name) => (
                format!("rt.peek_prop({object}, {name}, {read}, {func})"),
                Slot::VALUE,
                false,
            ),
            Place::Static(class, name) => (
                format!("rt.static_prop({class}, {name}, {func})"),
                Slot::VALUE,
                true,
            ),
            // A read-modify-write of a static property's element stays with
            // the interpreter: the read copy would need dropping on every
            // way out.
            Place::StaticElements(..) => return None,
            // Its value would have to be given up on every way out.
            Place::Shared(..) => return None,
            Place::Elements(_, keys) | Place::PropertyElements(_, _, keys) => {
                let mut base = match place {
                    Place::PropertyElements(handle, slot, _) => {
                        let call = format!("rt.peek_prop_slot({handle}, {})", slot.index);
                        self.answer(state, &call)
                    }
                    Place::Elements(base, _) => {
                        let text = self.boxed(state, Operand::Reg(*base)).0;
                        self.decline_if(state, &format!("{text}.is_undef()"));
                        text
                    }
                    _ => return None,
                };
                for key in keys {
                    if key == APPEND {
                        return None;
                    }
                    base = self.answer(state, &format!("rt.peek_dim({base}, {key}, {read})"));
                }
                return Some(Found {
                    text: base,
                    value: Slot::VALUE,
                    owned: false,
                });
            }
        };
        Some(Found {
            text: self.answer(state, &call),
            value,
            owned,
        })
    }

    /// The place to use for a value of this type: by number when the declared
    /// type takes it as it is, else by name, where the runtime checks.
    fn typed_place(&mut self, place: Place, path: PathId, value: Slot) -> Option<Place> {
        let Place::Property(handle, slot) = &place else {
            return Some(place);
        };
        if self.accepts(slot, value) {
            return Some(place);
        }
        let Some(&Step::Property(name)) = self.f.paths[path.index()].steps.last() else {
            return None;
        };
        let object = match handle.strip_suffix(".handle()") {
            Some(object) => object.to_owned(),
            None => self.object_value(&At::This),
        };
        Some(Place::Named(object, self.name_id(name)))
    }

    /// Whether a property's declared type takes every such value unchanged.
    fn accepts(&self, slot: &resolve::Slot, value: Slot) -> bool {
        if !slot.flags.contains(PropFlags::TYPED) {
            return true;
        }
        let SoundType { mask, class } = slot.ty;
        // A type the facts cannot express looks like every value.
        if mask.is_unknown() || !mask.contains(value.mask) {
            return false;
        }
        if !value.may_be(SoundMask::OBJECT) {
            return true;
        }
        match (class, value.class) {
            (
                ClassBound::Exact(base) | ClassBound::Within(base),
                ClassBound::Exact(class) | ClassBound::Within(class),
            ) => self.world.derives(class, base),
            _ => false,
        }
    }

    /// Whether a path may lead to a property with a hook, without a slot or
    /// of a class with `__set`, or to an element behind a reference. Then the
    /// interpreter writes where the fast way declines.
    fn is_unusual(&self, state: &State, path: PathId) -> bool {
        let Some(steps) = self.f.paths.get(path.index()).map(|path| &path.steps) else {
            return false;
        };
        let is_element = |step: &&Step| matches!(step, Step::Index(_) | Step::Append);
        let elements = steps.iter().rev().take_while(is_element).count();
        // A slot the build knows is written in place.
        elements > 1 && elements < steps.len() || self.may_run_getter(state, path)
    }

    fn attempt_assign(&mut self, state: &mut State, path: PathId, src: Reg) -> Option<Next> {
        if !self.is_unusual(state, path) {
            return None;
        }
        self.defined(state, src.index());
        self.attempt_into(state, None, |body, state| {
            body.assign_path(state, path, src, None)
        })
    }

    fn assign_path(
        &mut self,
        state: &mut State,
        path: PathId,
        src: Reg,
        dst: Option<Reg>,
    ) -> Option<()> {
        let src = src.index();
        self.defined(state, src);
        if let Some(dst) = dst {
            if dst.index() == src || self.path_reads(path, dst.index()) {
                return None;
            }
            self.release(state, dst.index());
        }
        let place = self.place(state, path)?;
        let mut value = state[src];
        let widens = matches!(&place, Place::Property(_, slot)
            if slot.ty.mask == SoundMask::FLOAT && value.rep() == Rep::Int && dst.is_none());
        let (text, boxes) = if widens {
            value = Slot::FLOAT;
            let bare = self.bare(state, src);
            (format!("Aot2Val::float({bare} as f64)"), None)
        } else {
            (String::new(), None)
        };
        let place = self.typed_place(place, path, value)?;
        let (text, boxes) = if widens {
            (text, boxes)
        } else {
            self.boxed(state, Operand::Reg(src))
        };
        self.store(state, &place, &text, value, &[boxes]);
        if let Some(dst) = dst {
            self.copy(state, dst.index(), src);
        }
        Some(())
    }

    /// `$local[] = $src`.
    fn append_local(&mut self, state: &mut State, local: usize, src: usize) -> Option<()> {
        if self.mode == Mode::Leaf {
            return None;
        }
        if self.bound(state, local).is_some() {
            let cell = self.bind(state, local)?;
            let (value, boxes) = self.boxed(state, Operand::Reg(src));
            let place = Place::Shared(cell, vec![APPEND.to_owned()]);
            self.store(state, &place, &value, state[src], &[boxes]);
            return Some(());
        }
        if !matches!(state[local].rep(), Rep::Boxed) {
            return None;
        }
        let (value, boxes) = self.boxed(state, Operand::Reg(src));
        let base = self.bare(state, local);
        let call = if state[local].mask == SoundMask::ARRAY {
            format!("rt.array_push({base}, {value})")
        } else {
            format!("rt.write_dims({base}, &[Aot2Val::UNDEF], {value})")
        };
        self.consume(state, local, Slot::ARRAY, &call, &[boxes]);
        Some(())
    }

    /// The object and the slot of a declared property an array can be in.
    pub(super) fn plain_slot(&mut self, state: &mut State, path: PathId) -> Option<(String, u32)> {
        let Place::Property(handle, slot) = self.place(state, path)? else {
            return None;
        };
        self.accepts(&slot, Slot::ARRAY)
            .then_some((handle, slot.index))
    }

    /// `<path> .= $src`.
    fn append_path(
        &mut self,
        state: &mut State,
        dst: usize,
        path: PathId,
        src: usize,
        unused: bool,
    ) -> Option<()> {
        if dst == src || self.path_reads(path, dst) {
            return None;
        }
        self.release(state, dst);
        // Appending to an element by reading and writing it would copy the
        // string every time, so those stay with the interpreter.
        let Place::Property(handle, slot) = self.place(state, path)? else {
            return None;
        };
        if !self.accepts(&slot, Slot::STRING) {
            return None;
        }
        let (value, boxes) = self.boxed(state, Operand::Reg(src));
        let temp = self.temp();
        self.line(&format!(
            "let {temp} = rt.append_prop_slot({handle}, {}, {value});",
            slot.index
        ));
        self.drop_boxes(&[boxes]);
        self.decline_if(state, &format!("!{temp}"));
        if !unused {
            let call = format!("rt.read_prop_slot({handle}, {}).val()", slot.index);
            self.set(state, dst, Slot::STRING, &call);
        }
        Some(())
    }

    /// `<path> += $src`, `<path>++`: the old value goes to `dst`, which the
    /// instruction replaces anyway, and is computed on there.
    fn modify(
        &mut self,
        state: &mut State,
        dst: usize,
        path: PathId,
        change: Change,
        unused: bool,
    ) -> Option<()> {
        let source = match change {
            Change::Op(BinaryOp::Coalesce, _) => return None,
            Change::Op(_, src) => Some(src.index()),
            Change::IncDec(_) => None,
        };
        let clean = self.is_temp(dst) && source != Some(dst) && !self.path_reads(path, dst);
        if !clean {
            return None;
        }
        self.release(state, dst);
        let place = self.place(state, path)?;
        let found = self.load(state, &place)?;
        self.keep(state, dst, found);
        let before = matches!(
            change,
            Change::IncDec(IncDec::PostIncrement | IncDec::PostDecrement)
        );
        let keep = before && !unused;
        let (text, value, boxes) = match change {
            Change::IncDec(mode) if keep => {
                let delta = delta(mode);
                if state[dst].rep() == Rep::Int {
                    let bare = self.bare(state, dst);
                    let temp = self.temp();
                    self.line(&format!(
                        "let Some({temp}) = {bare}.checked_add({delta}) else {{"
                    ));
                    self.nested_decline(state);
                    self.line("};");
                    let boxed = self.temp();
                    self.line(&format!("let {boxed} = box_int(rt, {temp});"));
                    (boxed.clone(), Slot::INT, Some(boxed))
                } else {
                    let (old, _) = self.boxed(state, Operand::Reg(dst));
                    let number = self.temp();
                    let call = format!("rt.inc_dec({old}, {delta})");
                    self.line(&format!("let {number} = {call};"));
                    self.decline_if(state, &format!("{number}.declined()"));
                    self.line(&format!("let {number} = {number}.val();"));
                    let value = Slot::of(SoundMask(SoundMask::INT.0 | SoundMask::FLOAT.0));
                    (number.clone(), value, Some(number))
                }
            }
            _ => {
                match change {
                    Change::IncDec(mode) => self.increment(state, dst, delta(mode)),
                    Change::Op(op, src) => {
                        self.binary(state, op, dst, Operand::Reg(dst), Operand::Reg(src.index()))
                    }
                }
                let value = state[dst];
                let (text, boxes) = self.boxed(state, Operand::Reg(dst));
                (text, value, boxes)
            }
        };
        let place = self.typed_place(place, path, value)?;
        self.store(state, &place, &text, value, &[boxes]);
        if unused && !state[dst].can_destruct() {
            self.release(state, dst);
        }
        Some(())
    }

    fn unset(&mut self, state: &mut State, path: PathId) -> Option<()> {
        match self.place(state, path)? {
            Place::Elements(base, keys) => {
                let value = state[base];
                // A variable known to have no value may have no local to
                // name. The interpreter warns of it.
                if value.rep() != Rep::Boxed || value == Slot::UNDEF {
                    return None;
                }
                let call = format!("rt.unset_dims(r{base}, &[{}])", keys.join(", "));
                self.consume(state, base, value, &call, &[]);
            }
            Place::Shared(cell, keys) => {
                let call = format!("!rt.unset_cell(r{cell}, &[{}])", keys.join(", "));
                self.decline_if(state, &call);
            }
            Place::PropertyElements(handle, slot, keys) => {
                let call = format!(
                    "!rt.unset_prop_path({handle}, {}, &[{}])",
                    slot.index,
                    keys.join(", ")
                );
                self.decline_if(state, &call);
            }
            _ => return None,
        }
        Some(())
    }
}

#[derive(Clone, Copy)]
enum Change {
    Op(BinaryOp, Reg),
    IncDec(IncDec),
}

/// A property any code that sees it may write, as often as it likes.
fn is_plain(flags: PropFlags) -> bool {
    !flags.contains(PropFlags::READONLY) && !flags.contains(PropFlags::SET_RESTRICTED)
}
