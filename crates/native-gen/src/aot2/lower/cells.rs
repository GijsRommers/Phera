//! Locals that are PHP references.
//!
//! ```php
//! function parse(string $text, int &$i) { while ($text[$i] === ' ') { $i++; } }
//! ```
//!
//! Someone else can read and write such a variable: the caller's `$i` is the
//! same one. So its value stays in the cell both share. The local gets a slot
//! of its own for the reference, and its register only has a copy of the
//! value for as long as one step reads it:
//!
//! ```text
//! r1 = rt.load_cell(r9);              // before the step that reads `$i`
//! r1 = <r1 + 1>;
//! rt.store_cell(r9, r1);              // behind the one that writes it
//! r1 = UNDEF;
//! ```
//!
//! A variable that is captured or passed by reference becomes one where that
//! happens, and is a plain register before. Where both ways meet, the slot
//! says which it is. The interpreter gets the reference as the register's
//! value, wherever the body leaves.

use std::collections::BTreeSet;

use phera_bytecode::facts::{FunctionRef, SoundMask, SoundType};
use phera_bytecode::{
    BinaryOp, CaptureKind, Function, Instruction as I, PathBase, PathId, Reg, SiteArgument,
    SymbolId, Target,
};

use super::super::abi::CELL;
use super::super::flow::Kind;
use super::super::resolve::{Callee, World};
use super::{Body, Next, Rep, Slot, State, VALUE};

/// The register may have a copy of the value in the cell. A bit of the
/// reference slot's type that means nothing else there.
const VIEWED: SoundMask = SoundMask::STRING;
/// What is no PHP value but a reference to one. The analysis never has this
/// bit, so a value of a narrowed type is not taken for a reference.
pub(super) const SHARED: SoundMask = SoundMask(1 << 10);
const _: () = assert!(!SoundMask::UNKNOWN.intersects(SHARED));
/// What a register holds that is a reference.
pub(super) const REFERENCE: Slot = Slot::of(SHARED);
/// What the slot of a reference holds while it can be one.
const MAYBE: Slot = Slot::of(SoundMask(SHARED.0 | SoundMask::UNDEF.0));
const ANY: Slot = Slot::of(SoundMask(VALUE.0 | SoundMask::UNDEF.0));

/// What a step does with a local that is a reference.
#[derive(Clone, Copy, Default)]
struct Use {
    reads: bool,
    writes: bool,
    /// Its variable ends here.
    drops: bool,
    /// It is written in place, and read for something else as well.
    conflict: bool,
}

/// The locals something in `f` makes a reference of. For a call whose callee
/// is not certain, any method of that name counts: what is listed here for
/// nothing has a slot that stays empty.
pub(super) fn cells_of(
    world: &World<'_>,
    (home, target, f): (usize, FunctionRef, &Function),
) -> BTreeSet<usize> {
    let unit = &world.program.units[home].unit;
    let references = world.references(target, f);
    let mut cells: BTreeSet<usize> = (0..super::arity(f).min(64))
        .filter(|&index| references >> index & 1 != 0)
        .collect();
    let taken = |function: FunctionRef| {
        world
            .function(function)
            .map_or(0, |(_, f)| world.references(function, f))
    };
    let named = |name: &str| world.references_named(&name.to_ascii_lowercase());
    let scope = world.owner(target).map(|(class, _)| class);
    let of_class = |class: SymbolId, method: &str| {
        let class = unit.symbols.get(class.index());
        let class = class.and_then(|class| match &*class.name.to_ascii_lowercase() {
            "self" => scope,
            "parent" => world.class(scope?).parent,
            _ => world.named_class(&class.name),
        });
        let method = method.to_ascii_lowercase();
        match class.and_then(|class| world.method(class, &method, scope)) {
            Some((function, _)) => taken(function),
            None => world.references_named(&method),
        }
    };
    // What the callee of each open call takes, and how much was sent.
    let mut open: Vec<(u64, u32)> = Vec::new();
    for &op in &f.instructions {
        match op {
            I::InitCall { function } => open.push(match world.callee(home, function) {
                Callee::Php { function, .. } => (taken(function), 0),
                _ => (0, 0),
            }),
            I::InitMethodCall { method, .. } => {
                let name = unit.names.get(method.index());
                open.push((name.map_or(0, |name| named(name)), 0));
            }
            I::InitStaticCall { class, method, .. } => {
                let name = unit.symbols.get(method.index());
                open.push((name.map_or(0, |name| of_class(class, &name.name)), 0));
            }
            I::New { class } => open.push((of_class(class, "__construct"), 0)),
            I::StaticCall { .. }
            | I::InitDynamicCall { .. }
            | I::NewDynamic { .. }
            | I::DynamicMethodCall { .. }
            | I::InitUserCallback { .. } => open.push((0, 0)),
            I::SendValue { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendPath { .. }
            | I::SendLocal { .. } => {
                if let Some((taken, sent)) = open.last_mut() {
                    if let I::SendLocal { local } = op
                        && taken.checked_shr(*sent).unwrap_or(0) & 1 != 0
                    {
                        cells.insert(local.index());
                    }
                    *sent += 1;
                }
            }
            I::Call { .. } | I::MakeCallable { .. } => _ = open.pop(),
            I::CallMethod { site, .. } => {
                let site = &f.method_sites[site.index()];
                let taken = unit.names.get(site.method.index());
                let taken = taken.map_or(0, |name| named(name));
                let arguments = &f.site_arguments[site.argument_range()];
                for (index, argument) in arguments.iter().enumerate().take(64) {
                    if let SiteArgument::Local(local) = argument
                        && taken >> index & 1 != 0
                    {
                        cells.insert(local.index());
                    }
                }
            }
            I::Capture {
                src,
                kind: CaptureKind::Reference,
            } => _ = cells.insert(src.index()),
            I::BindReference { path, .. } => {
                if let Some(local) = whole(f, path) {
                    cells.insert(local);
                }
            }
            _ => {}
        }
    }
    // Their references are made another way.
    for op in &f.instructions {
        if let I::BindStatic { local, .. } | I::BindGlobal { local, .. } = op {
            cells.remove(&local.index());
        }
    }
    cells
}

/// The variable a path is, without a step behind it.
fn whole(f: &Function, path: PathId) -> Option<usize> {
    let path = f.paths.get(path.index())?;
    match path.base {
        PathBase::Register(local) if path.steps.is_empty() => Some(local.index()),
        _ => None,
    }
}

impl Body<'_> {
    /// The slot with the reference of a local that can be one.
    pub(super) fn cell(&self, local: usize) -> Option<usize> {
        let place = self.flow.cells.binary_search(&local).ok()?;
        Some(self.flow.first_cell + place)
    }

    /// The slot of a local's reference, where it can be one by now.
    pub(super) fn bound(&self, state: &State, local: usize) -> Option<usize> {
        let cell = self.cell(local)?;
        state[cell].may_be(SHARED).then_some(cell)
    }

    /// Whether this function has parameter or captured variable `index` by
    /// reference.
    pub(super) fn takes_reference(&self, index: usize) -> bool {
        let references = self.world.references(self.target, self.f);
        index < 64 && references >> index & 1 != 0
    }

    /// The type of a value that is passed on.
    pub(super) fn shown_type(&self, state: &State, slot: usize) -> SoundType {
        match self.is_reference(state, slot) {
            true => Slot::VALUE.ty(),
            false => state[slot].ty(),
        }
    }

    pub(super) fn is_certain(state: &State, cell: usize) -> bool {
        !state[cell].may_be(SoundMask::UNDEF)
    }

    /// Whether an argument is a reference, not a value.
    pub(super) fn is_reference(&self, state: &State, slot: usize) -> bool {
        state[slot].mask == SHARED
    }

    /// What a body starts with, for its parameters and what it captured.
    pub(super) fn enter_cells(&mut self, state: &mut State) {
        for (place, &local) in self.flow.cells.iter().enumerate() {
            let cell = self.flow.first_cell + place;
            self.reps[local] |= 1 << Rep::Boxed as u8;
            self.reps[cell] |= 1 << Rep::Boxed as u8;
            let is_given = local < super::arity(self.f) && self.takes_reference(local);
            state[cell] = Slot::UNDEF;
            if is_given {
                state[cell] = std::mem::replace(&mut state[local], Slot::EMPTY);
                if state[cell].may_be(SoundMask::UNDEF) {
                    state[local] = ANY;
                }
            }
        }
    }

    /// The same for a body that starts at a loop, `known` being the state
    /// there when the function ran from its start.
    pub(super) fn resume_cells(&mut self, state: &mut State, known: Option<&State>) {
        for (place, &local) in self.flow.cells.iter().enumerate() {
            let cell = self.flow.first_cell + place;
            self.reps[local] |= 1 << Rep::Boxed as u8;
            self.reps[cell] |= 1 << Rep::Boxed as u8;
            let (refers, is_plain) = known.map_or((true, true), |known| {
                let bound = known[cell].may_be(SHARED);
                (bound, !bound || !Self::is_certain(known, cell))
            });
            (state[cell], state[local]) = match (refers, is_plain) {
                (true, true) => (MAYBE, ANY),
                (true, false) => (REFERENCE, Slot::EMPTY),
                (false, _) => (Slot::UNDEF, state[local]),
            };
        }
    }

    /// The number of a slot for the runtime.
    pub(super) fn register(&self, slot: usize) -> usize {
        let place = slot.checked_sub(self.flow.first_cell);
        match place.and_then(|place| self.flow.cells.get(place)) {
            Some(&local) => local | usize::from(CELL),
            None => slot,
        }
    }

    /// Both ways a local can be at a block several states meet in.
    pub(super) fn join_cells(&self, joined: &mut State) {
        for (place, &local) in self.flow.cells.iter().enumerate() {
            let cell = self.flow.first_cell + place;
            if !joined[cell].may_be(SHARED) {
                continue;
            }
            if !Self::is_certain(joined, cell) || joined[local].rep() != Rep::Empty {
                joined[local] = ANY;
            }
        }
    }

    /// Turns the register into a boxed one of its own, whatever it is.
    fn box_local(&mut self, state: &mut State, local: usize) {
        self.load_text(state, local);
        if !state[local].holds() {
            let text = match state[local].rep() {
                Rep::Empty => "Aot2Val::UNDEF".to_owned(),
                _ => self.owned_copy(state, local),
            };
            if text != format!("r{local}") {
                self.line(&format!("r{local} = {text};"));
            }
        }
        state[local] = ANY;
    }

    /// Gives the register a new copy of a reference's value.
    pub(super) fn view(&mut self, state: &mut State, local: usize) {
        let Some(cell) = self.bound(state, local) else {
            return;
        };
        self.unview(state, local);
        if Self::is_certain(state, cell) {
            let text = format!("rt.load_cell(r{cell})");
            self.set(state, local, Slot::VALUE, &text);
        } else {
            self.box_local(state, local);
            self.line(&format!("view_cell(rt, r{cell}, &mut r{local});"));
        }
        state[cell].mask = state[cell].mask.union(VIEWED);
    }

    /// [`Self::view`], unless this step did that already.
    pub(super) fn look(&mut self, state: &mut State, local: usize) {
        if self
            .bound(state, local)
            .is_some_and(|cell| !state[cell].may_be(VIEWED))
        {
            self.view(state, local);
        }
    }

    /// Gives that copy up again.
    pub(super) fn unview(&mut self, state: &mut State, local: usize) {
        let Some(cell) = self.bound(state, local) else {
            return;
        };
        if !state[cell].may_be(VIEWED) {
            return;
        }
        if Self::is_certain(state, cell) {
            if state[local].holds() {
                self.line(&format!("unview_cell(rt, r{cell}, &mut r{local});"));
            }
            state[local] = Slot::EMPTY;
        } else {
            self.box_local(state, local);
            self.line(&format!("unview_cell(rt, r{cell}, &mut r{local});"));
        }
        state[cell].mask = SoundMask(state[cell].mask.0 & !VIEWED.0);
    }

    /// Moves what a step left in the register into the cell.
    pub(super) fn store_cell(&mut self, state: &mut State, local: usize) {
        let Some(cell) = self.bound(state, local) else {
            return;
        };
        self.box_local(state, local);
        self.line(&format!("store_cell(rt, r{cell}, &mut r{local});"));
        if Self::is_certain(state, cell) {
            state[local] = Slot::EMPTY;
        }
        state[cell].mask = SoundMask(state[cell].mask.0 & !VIEWED.0);
    }

    /// Makes a variable a reference, if it is not one yet. No PHP code could
    /// tell while nobody else has it.
    pub(super) fn bind(&mut self, state: &mut State, local: usize) -> Option<usize> {
        let cell = self.cell(local)?;
        self.unview(state, local);
        if state[cell].may_be(SoundMask::UNDEF) {
            self.box_local(state, local);
            self.line(&format!("bind_cell(rt, &mut r{cell}, &mut r{local});"));
            self.set(state, cell, REFERENCE, &format!("r{cell}"));
        }
        state[local] = Slot::EMPTY;
        Some(cell)
    }

    /// Puts the reference itself in the register, for the interpreter.
    pub(super) fn merge_cell(&mut self, state: &mut State, local: usize) {
        let Some(cell) = self.bound(state, local) else {
            return;
        };
        self.unview(state, local);
        self.box_local(state, local);
        self.line(&format!("merge_cell(&mut r{cell}, &mut r{local});"));
        state[cell] = Slot::UNDEF;
    }

    /// Finds out whether the interpreter left a value or a reference.
    pub(super) fn split_cell(&mut self, local: usize) {
        if let Some(cell) = self.cell(local) {
            self.line(&format!("split_cell(&mut r{cell}, &mut r{local});"));
        }
    }

    /// The states of a local the interpreter may have made a reference.
    pub(super) fn after_split(&self, state: &mut State, local: usize) {
        if let Some(cell) = self.cell(local) {
            state[cell] = MAYBE;
            state[local] = ANY;
        }
    }

    /// The variable is no longer what it was a reference to.
    fn drop_cell(&mut self, state: &mut State, local: usize) {
        if let Some(cell) = self.bound(state, local) {
            self.unview(state, local);
            self.release(state, cell);
            self.line(&format!("r{cell} = Aot2Val::UNDEF;"));
            state[cell] = Slot::UNDEF;
        }
    }

    /// What a step does with the value of `local`. What a step sees to
    /// itself, which is everything about binding, is not in here.
    fn use_of(&self, index: usize, local: usize, is_certain: bool) -> Use {
        let step = &self.flow.steps[index];
        let reg = Reg(local as u16);
        let mut row = vec![0; self.flow.slots.div_ceil(64)];
        self.flow.operands_of(self.f, index, &mut row);
        let reads = row[local / 64] >> (local % 64) & 1 != 0;
        let mut found = Use {
            reads,
            ..Use::default()
        };
        let op = match step.kind {
            Kind::Op(op) => op,
            Kind::Method { site, .. } => {
                let site = &self.f.method_sites[site.index()];
                found.reads = !site.this && site.receiver == reg;
                return found;
            }
            Kind::Frameless { .. } => return found,
            Kind::Bridge { .. } | Kind::Opaque => return Use::default(),
        };
        let rooted = |path: PathId| {
            let path = self.f.paths.get(path.index());
            path.is_some_and(|path| path.base == PathBase::Register(reg))
        };
        match op {
            I::Assign { local, .. } | I::AssignConst { local, .. } => found.writes = local == reg,
            I::AssignTake { local, .. }
            | I::IncDecLocal { local, .. }
            | I::IncLocalJump { local, .. } => found.writes = local == reg,
            I::IterNext { value, .. } => found.writes = value == reg,
            I::IterNextKeyed { key, value, .. } => found.writes = value == reg || key == reg,
            I::Clear { reg: cleared } | I::UnsetLocal { local: cleared } => {
                found.drops = cleared == reg;
            }
            I::ClearSet { registers } => {
                found.drops = registers.iter().any(|cleared| cleared == reg);
            }
            I::AssignPath { path, src } | I::AssignPathFromLocal { path, src, .. }
                if rooted(path) =>
            {
                found.reads = false;
                found.conflict = src == reg || self.is_key(path, reg);
            }
            I::AssignOpPath { path, src, .. } if rooted(path) => {
                found.reads = false;
                found.conflict = src == reg || self.is_key(path, reg);
            }
            I::IncDecPath { path, .. } | I::UnsetPath { path } if rooted(path) => {
                found.reads = false;
                found.conflict = self.is_key(path, reg);
            }
            I::AppendLocal { local, src } if local == reg => {
                found.reads = false;
                found.conflict = src == reg;
            }
            I::AssignOp {
                op: BinaryOp::Concat,
                local,
                src,
            }
            | I::AssignOpTake {
                op: BinaryOp::Concat,
                local,
                src,
            } if local == reg && is_certain => {
                found.reads = false;
                found.conflict = src == reg;
            }
            I::AssignOp { local, .. } | I::AssignOpTake { local, .. } => {
                found.writes = local == reg;
            }
            I::MakeReference { path, .. } | I::BindReference { path, .. } if rooted(path) => {
                found.reads = false;
            }
            I::Capture { .. }
            | I::SendLocal { .. }
            | I::ReceiveDefault { .. }
            | I::CheckType { .. } => return Use::default(),
            _ => {}
        }
        found
    }

    fn is_key(&self, path: PathId, reg: Reg) -> bool {
        use phera_bytecode::Step;
        self.f.paths[path.index()].steps.iter().any(
            |step| matches!(step, Step::Index(key) | Step::DynamicProperty(key) if *key == reg),
        )
    }

    /// Whether a step stores its result in the register `local`. The compiler
    /// does not do that with a variable that may be a reference.
    fn fills(&self, index: usize, local: usize) -> bool {
        let dst = match self.flow.steps[index].kind {
            Kind::Method { dst, .. } | Kind::Frameless { dst, .. } => dst,
            Kind::Op(
                I::Move { dst, .. }
                | I::LoadInt { dst, .. }
                | I::LoadConst { dst, .. }
                | I::LoadNull { dst }
                | I::LoadBool { dst, .. }
                | I::Binary { dst, .. }
                | I::BinaryInt { dst, .. }
                | I::Unary { dst, .. }
                | I::Cast { dst, .. }
                | I::Fetch { dst, .. }
                | I::FetchProp { dst, .. }
                | I::FetchIndex { dst, .. }
                | I::NewArray { dst, .. }
                | I::BuiltinUnary { dst, .. }
                | I::NamespacedBuiltin { dst, .. }
                | I::IssetLocal { dst, .. }
                | I::IssetPath { dst, .. }
                | I::FetchThis { dst }
                | I::InstanceOf { dst, .. }
                | I::DynamicInstanceOf { dst, .. }
                | I::ArrayKeyExists { dst, .. }
                | I::InLiteralArray { dst, .. }
                | I::FetchClassConstant { dst, .. }
                | I::FetchConstant { dst, .. }
                | I::FetchNamedClassConstant { dst, .. }
                | I::FetchClassName { dst, .. }
                | I::Clone { dst, .. }
                | I::MakeClosure { dst, .. }
                | I::Call { dst, .. }
                | I::CallDirect { dst, .. }
                | I::CallNativeDirect { dst, .. }
                | I::AssignOpPath { dst, .. }
                | I::IncDecPath { dst, .. }
                | I::IncDecProp { dst, .. }
                | I::AssignPathFromLocal { dst, .. }
                | I::IncDecLocal { dst, .. },
            ) => dst,
            _ => return false,
        };
        dst.index() == local
    }

    /// Whether a step reads a register with a reference in it that it takes
    /// for a value.
    fn misreads(&self, state: &State, index: usize) -> bool {
        let temporaries = self.f.locals.len()..self.flow.first_iterator;
        if !temporaries.clone().any(|slot| state[slot].may_be(SHARED)) {
            return false;
        }
        if let Kind::Op(
            I::CallNativeDirect { .. }
            | I::BindReference { .. }
            | I::Clear { .. }
            | I::ClearSet { .. },
        ) = self.flow.steps[index].kind
        {
            return false;
        }
        let mut row = vec![0; self.flow.slots.div_ceil(64)];
        self.flow.operands_of(self.f, index, &mut row);
        temporaries
            .filter(|&slot| state[slot].may_be(SHARED))
            .any(|slot| row[slot / 64] >> (slot % 64) & 1 != 0)
    }

    /// What has to happen to references before step `index`: `Some` when
    /// nothing of this body comes after it.
    pub(super) fn cells_before(&mut self, state: &mut State, index: usize) -> Option<Next> {
        if self.flow.cells.is_empty() {
            return None;
        }
        if self.misreads(state, index) {
            return Some(self.abandon(state));
        }
        for place in 0..self.flow.cells.len() {
            let local = self.flow.cells[place];
            let Some(cell) = self.bound(state, local) else {
                continue;
            };
            let is_certain = Self::is_certain(state, cell);
            let step = self.use_of(index, local, is_certain);
            if step.conflict || !step.writes && !step.drops && self.fills(index, local) {
                return Some(self.abandon(state));
            }
            if step.drops {
                self.drop_cell(state, local);
                continue;
            }
            match step.reads {
                true => self.view(state, local),
                false => self.unview(state, local),
            }
            if step.writes {
                // One a typed property shares can refuse a value.
                self.decline_if(state, &format!("rt.guards_cell(r{cell})"));
                if matches!(
                    self.flow.steps[index].kind,
                    Kind::Op(I::IterNext { .. } | I::IterNextKeyed { .. })
                ) {
                    return Some(self.abandon(state));
                }
            }
        }
        None
    }

    /// What has to happen to them behind it.
    pub(super) fn cells_after(&mut self, state: &mut State, index: usize) {
        for place in 0..self.flow.cells.len() {
            let local = self.flow.cells[place];
            let Some(cell) = self.bound(state, local) else {
                continue;
            };
            if self
                .use_of(index, local, Self::is_certain(state, cell))
                .writes
            {
                self.store_cell(state, local);
            }
            self.unview(state, local);
        }
    }

    /// Whether a parameter by reference was passed at all.
    pub(super) fn default_cell(
        &mut self,
        state: &mut State,
        index: usize,
        local: usize,
        passed: Target,
    ) -> Option<Next> {
        let cell = self.cell(local)?;
        let jump = self.flow.step_at(passed)?;
        if !state[cell].may_be(SoundMask::UNDEF) {
            self.goto(state, jump);
            return Some(Next::Ends);
        }
        if state[cell].may_be(SHARED) {
            let mut given = state.clone();
            self.line(&format!("if !r{cell}.is_undef() {{"));
            self.depth += 1;
            given[cell] = REFERENCE;
            given[local] = Slot::EMPTY;
            self.goto(&given, jump);
            self.depth -= 1;
            self.line("}");
        }
        state[cell] = Slot::UNDEF;
        state[local] = Slot::UNDEF;
        self.goto(state, self.flow.steps[index].next);
        Some(Next::Ends)
    }

    /// `$a = &$b;` in two steps.
    pub(super) fn make_reference(
        &mut self,
        state: &mut State,
        dst: Reg,
        path: PathId,
    ) -> Option<()> {
        let local = whole(self.f, path)?;
        let cell = self.bind(state, local)?;
        self.release(state, dst.index());
        self.set(state, dst.index(), REFERENCE, &format!("own(rt, r{cell})"));
        Some(())
    }

    pub(super) fn bind_reference(
        &mut self,
        state: &mut State,
        src: Reg,
        path: PathId,
    ) -> Option<()> {
        let local = whole(self.f, path)?;
        let cell = self.cell(local)?;
        if !self.is_reference(state, src.index()) {
            return None;
        }
        self.drop_cell(state, local);
        self.release(state, local);
        self.set(
            state,
            cell,
            REFERENCE,
            &format!("own(rt, r{})", src.index()),
        );
        self.line(&format!("r{local} = Aot2Val::UNDEF;"));
        state[local] = Slot::EMPTY;
        Some(())
    }
}
