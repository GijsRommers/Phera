//! Runtime-enforced types only. Class identities require sealed names.
//! A method candidate is conditional on a lookup guard; it is never evidence
//! that a receiver passed its visibility or initialization checks.
use super::{CompiledWorldUnit, control::branch_target};
use phera_bytecode::{Instruction as I, facts::SoundType as T, facts::*, *};
const SEALED: Assumptions = Assumptions::SEALED_NAMES.union(Assumptions::SEALED_HIERARCHY);

pub(super) fn populate(
    units: &[CompiledWorldUnit],
    program: &mut ProgramFacts,
    all: &mut [UnitBuildFacts],
) {
    if program.audit.holds.contains(SEALED) {
        layouts(units, program, all);
    }
    for (world, facts) in units.iter().zip(all) {
        let unit = &world.unit;
        let mut owners = vec![None; unit.functions.len() + 1];
        for (decl, &id) in unit.classes.iter().zip(&facts.classes) {
            if decl.kind != ClassKind::Class || !unique(&program.classes[id.0 as usize]) {
                continue;
            }
            for m in &decl.methods {
                if !m.is_static
                    && let Some(slot) = owners.get_mut(m.function.index() + 1)
                {
                    *slot = Some(id);
                }
            }
        }
        for (i, (f, out)) in std::iter::once(&unit.main)
            .chain(&unit.functions)
            .zip(&mut facts.functions)
            .enumerate()
        {
            let ctx = Context {
                units,
                program,
                summaries: None,
                unit,
                f,
                owner: owners[i],
                unit_id: facts.unit,
            };
            ctx.analyze(out);
        }
    }
}

/// Propagate exact return summaries along resolved edges. Only an
/// unconditional CallDirect feeds a register. Method results remain
/// conditional on the usual receiver, scope and target guard. A cycle
/// without an independently proven seed stays unknown.
pub fn refine_returns(world: &mut super::AnalyzedWorld) -> usize {
    let program = &world.program_facts;
    let all = &mut world.unit_facts;
    let mut summaries = Vec::with_capacity(all.len());
    let mut callers = Vec::with_capacity(all.len());
    let mut ready = std::collections::VecDeque::new();
    for unit in all.iter() {
        let mut returns = Vec::with_capacity(unit.functions.len());
        callers.push(vec![Vec::new(); unit.functions.len()]);
        for facts in &unit.functions {
            returns.push(facts.returns);
        }
        summaries.push(returns);
    }
    for (id, unit) in all.iter().enumerate() {
        for (i, facts) in unit.functions.iter().enumerate() {
            let mut changed = false;
            for call in &facts.calls {
                if !call.result.is_unknown() || call.flags.contains(CallFlags::BIMORPHIC) {
                    continue;
                }
                let u = call.target.unit.0 as usize;
                let f = call.target.function as usize;
                if summaries[u][f].is_unknown() {
                    callers[u][f].push((id, i));
                } else {
                    changed = true;
                }
            }
            if changed {
                ready.push_back((id, i));
            }
        }
    }
    let mut refined = 0;
    while let Some((id, i)) = ready.pop_front() {
        let unit = &world.units[id].unit;
        let f = if i == 0 {
            &unit.main
        } else {
            &unit.functions[i - 1]
        };
        let facts = &mut all[id];
        let owner = unit
            .classes
            .iter()
            .zip(&facts.classes)
            .find_map(|(decl, &class)| {
                (decl.kind == ClassKind::Class
                    && unique(&program.classes[class.0 as usize])
                    && decl
                        .methods
                        .iter()
                        .any(|m| !m.is_static && m.function.index() + 1 == i))
                .then_some(class)
            });
        let out = &mut facts.functions[i];
        Context {
            program,
            units: &world.units,
            unit,
            unit_id: facts.unit,
            summaries: Some(&summaries),
            f,
            owner,
        }
        .analyze(out);
        // Keep the assumptions of a sealed callee even when the final
        // scalar type no longer carries an explicit class bound.
        let seal = program.audit.holds;
        out.flags = out.flags.with_type_needs(seal);
        for call in &mut out.calls {
            if !call.result.is_unknown() {
                call.needs = call.needs.union(seal);
            }
        }
        if summaries[id][i].is_unknown() && !out.returns.is_unknown() {
            summaries[id][i] = out.returns;
            refined += 1;
            ready.extend(callers[id][i].drain(..));
        }
    }
    refined
}

fn unique(c: &AotClassLayout) -> bool {
    matches!(c.decl, DeclUniqueness::Unique { .. })
}
fn named(p: &ProgramFacts, name: &str) -> Option<ClassRef> {
    if !p.audit.holds.contains(SEALED) {
        return None;
    }
    let name = name.trim_start_matches('\\').to_ascii_lowercase();
    let i = p
        .classes
        .binary_search_by(|c| c.name.as_ref().cmp(&name))
        .ok()?;
    unique(&p.classes[i]).then_some(ClassRef(i as u32))
}

fn bound(p: &ProgramFacts, c: ClassRef) -> T {
    if !p.audit.holds.contains(SEALED) {
        return T::UNKNOWN;
    }
    let flags = p.classes[c.0 as usize].flags;
    if flags.contains(ClassFlags::FINAL) || flags.contains(ClassFlags::EFFECTIVELY_FINAL) {
        T::exact_class(c)
    } else {
        T::within_class(c)
    }
}

// An exact bound may reflect effective finality in the current image.
fn needs(ty: T) -> Assumptions {
    match ty.class {
        ClassBound::Any => Assumptions::NONE,
        ClassBound::Within(_) => Assumptions::SEALED_NAMES,
        ClassBound::Exact(_) => SEALED,
    }
}

fn declared(p: &ProgramFacts, u: &CompiledUnit, id: Option<TypeId>) -> T {
    let Some(ty) = id.and_then(|id| u.types.get(id.index())) else {
        return T::UNKNOWN;
    };
    if ty.intersection || ty.mask.0 & !255 != 0 {
        return T::UNKNOWN;
    }
    let mut result = T {
        mask: SoundMask(ty.mask.0),
        class: ClassBound::Any,
    };
    for name in &ty.classes {
        let Some(c) = u.names.get(name.index()).and_then(|n| named(p, n)) else {
            return T::UNKNOWN;
        };
        result = result.union(bound(p, c));
    }
    if result.mask == SoundMask::NONE {
        T::UNKNOWN
    } else {
        result
    }
}

// Parent first. Reject an unknown parent, trait composition, hooks or a
// redeclaration rather than guessing how the runtime linker merged keys.
fn layouts(units: &[CompiledWorldUnit], p: &mut ProgramFacts, all: &[UnitBuildFacts]) {
    let mut order = Vec::new();
    for (u, facts) in units.iter().zip(all) {
        for (d, &id) in u.unit.classes.iter().zip(&facts.classes) {
            order.push((id, &*u.unit, d));
        }
    }
    order.sort_by_key(|(id, _, _)| p.classes[id.0 as usize].ancestors.len());
    'class: for (id, u, d) in order {
        let layout = &p.classes[id.0 as usize];
        if !unique(layout)
            || d.kind != ClassKind::Class
            || !d.traits.is_empty()
            || d.parent.is_some() != layout.parent.is_some()
        {
            continue;
        }
        let mut slots = Vec::new();
        if let Some(parent) = layout.parent {
            let parent = &p.classes[parent.0 as usize];
            if !parent.flags.contains(ClassFlags::LAYOUT_EXACT) {
                continue;
            }
            slots.extend_from_slice(&parent.slots);
        }
        for prop in d.properties.iter().filter(|x| !x.is_static) {
            if prop.hooks.is_some() || slots.len() >= u16::MAX as usize {
                continue 'class;
            }
            let Some(name) = u.names.get(prop.name.index()) else {
                continue 'class;
            };
            let (mut flags, key) = match prop.visibility {
                Visibility::Public => (PropFlags::PUBLIC, name.clone()),
                Visibility::Protected => (PropFlags::PROTECTED, format!("\0*\0{name}")),
                Visibility::Private => (PropFlags::PRIVATE, format!("\0{}\0{name}", d.name)),
            };
            if slots
                .iter()
                .any(|s: &AotPropSlot| s.key.rsplit(|&b| b == 0).next() == Some(name.as_bytes()))
            {
                continue 'class;
            }
            if prop.ty.is_some() {
                flags = flags.union(PropFlags::TYPED);
            }
            if prop.is_readonly || d.is_readonly {
                flags = flags.union(PropFlags::READONLY);
            }
            if prop.set_visibility.is_some() {
                flags = flags.union(PropFlags::SET_RESTRICTED);
            }
            slots.push(AotPropSlot {
                key: key.into_bytes().into(),
                declaring: id,
                flags,
                ty: declared(p, u, prop.ty),
            });
        }
        let layout = &mut p.classes[id.0 as usize];
        layout.slots = slots.into();
        layout.flags = layout.flags.union(ClassFlags::LAYOUT_EXACT);
    }
}

struct Context<'a> {
    program: &'a ProgramFacts,
    summaries: Option<&'a [Vec<T>]>,
    units: &'a [CompiledWorldUnit],
    unit: &'a CompiledUnit,
    unit_id: UnitRef,
    f: &'a Function,
    owner: Option<ClassRef>,
}
impl Context<'_> {
    fn this(&self) -> T {
        self.owner.map_or(T::UNKNOWN, |c| bound(self.program, c))
    }
    fn class(&self, id: SymbolId) -> Option<ClassRef> {
        let s = self.unit.symbols.get(id.index())?;
        if s.fallback.is_some() {
            return None;
        }
        named(self.program, &s.name)
    }
    fn result(&self, target: FunctionRef) -> T {
        let u = &self.units[target.unit.0 as usize].unit;
        let Some(f) = u.functions.get(target.function as usize - 1) else {
            return T::UNKNOWN;
        };
        if f.is_generator || f.returns_reference {
            return T::UNKNOWN;
        }
        if f.return_type.is_none()
            && let Some(summaries) = self.summaries
        {
            return summaries[target.unit.0 as usize][target.function as usize];
        }
        declared(self.program, u, f.return_type)
    }
    fn method(&self, mut c: ClassRef, name: &str) -> Option<FunctionRef> {
        loop {
            let layout = &self.program.classes[c.0 as usize];
            // LAYOUT_EXACT also rules out unresolved trait composition.
            if !layout.flags.contains(ClassFlags::LAYOUT_EXACT) {
                return None;
            }
            if let Ok(i) = layout
                .methods
                .binary_search_by(|m| m.name.as_ref().cmp(name))
            {
                let method = &layout.methods[i];
                let flags = method.flags;
                return (flags.contains(MethodFlags::PUBLIC)
                    && !flags.contains(MethodFlags::STATIC)
                    && !flags.contains(MethodFlags::ABSTRACT))
                .then_some(method.function);
            }
            c = layout.parent?;
        }
    }
    fn calls(&self, at: u32, ty: T, name: NameId, records: &mut Vec<ResolvedCall>) {
        if !self.program.audit.holds.contains(SEALED) || ty.mask != SoundMask::OBJECT {
            return;
        }
        let (base, derived) = match ty.class {
            ClassBound::Exact(c) => (c, &[][..]),
            ClassBound::Within(c) => (c, self.program.descendants_of(c)),
            ClassBound::Any => return,
        };
        let Some(name) = self.unit.names.get(name.index()) else {
            return;
        };
        let name = name.to_ascii_lowercase();
        let mut targets = [FunctionRef::default(); 2];
        let mut count = 0;
        for c in std::iter::once(base).chain(derived.iter().copied()) {
            let layout = &self.program.classes[c.0 as usize];
            if layout.kind == ClassKind::Interface || layout.flags.contains(ClassFlags::ABSTRACT) {
                continue;
            }
            let Some(target) = self.method(c, &name) else {
                return;
            };
            if !targets[..count].contains(&target) {
                if count == 2 {
                    return;
                }
                targets[count] = target;
                count += 1;
            }
        }
        let mut flags = CallFlags::METHOD_GUARD;
        if count == 2 {
            flags = flags.union(CallFlags::BIMORPHIC);
        }
        for &target in &targets[..count] {
            records.push(ResolvedCall {
                at,
                target,
                needs: SEALED,
                flags,
                result: self.result(target),
            });
        }
    }
    fn property(&self, at: u32, ty: T, path: PathId) -> Option<ResolvedProp> {
        if ty.mask != SoundMask::OBJECT {
            return None;
        }
        let ClassBound::Exact(class) = ty.class else {
            return None;
        };
        let layout = &self.program.classes[class.0 as usize];
        if !layout.flags.contains(ClassFlags::LAYOUT_EXACT)
            || layout.flags.contains(ClassFlags::MAGIC_GET)
        {
            return None;
        }
        let [Step::Property(id)] = self.f.paths.get(path.index())?.steps.as_slice() else {
            return None;
        };
        let name = self.unit.names.get(id.index())?;
        let (slot, prop) = layout
            .slots
            .iter()
            .enumerate()
            .find(|(_, s)| s.key.rsplit(|&b| b == 0).next() == Some(name.as_bytes()))?;
        if !prop.flags.contains(PropFlags::PUBLIC) && self.owner != Some(prop.declaring) {
            return None;
        }
        Some(ResolvedProp {
            at,
            class,
            slot: slot as u16,
            flags: PropAccess::READ_EXACT,
            needs: SEALED,
            ty: prop.ty,
        })
    }
}

fn literal(value: &Constant) -> T {
    match value {
        Constant::Null => T::NULL,
        Constant::Bool(_) => T::BOOL,
        Constant::Int(_) => T::INT,
        Constant::Float(_) => T::FLOAT,
        Constant::Array(_) => T::ARRAY,
        Constant::String(_) => T::STRING,
    }
}
fn binary(op: BinaryOp, l: T, r: T) -> T {
    use BinaryOp::*;
    match op {
        Equal | NotEqual | Identical | NotIdentical | Less | LessEqual | Greater | GreaterEqual
        | LogicalXor => T::BOOL,
        Spaceship => T::INT,
        Concat => T::STRING,
        Add | Subtract | Multiply if l == T::INT && r == T::INT => T::INT.union(T::FLOAT),
        Modulo | ShiftLeft | ShiftRight | BitwiseAnd | BitwiseOr | BitwiseXor
            if l == T::INT && r == T::INT =>
        {
            T::INT
        }
        _ => T::UNKNOWN,
    }
}
fn builtin(op: BuiltinUnary) -> T {
    use BuiltinUnary::*;
    match op {
        Strlen | Count | Sizeof | ObjectId => T::INT,
        TypeCheck(_) | IsResource | Defined => T::BOOL,
        GetType | GetClass | StrToLower => T::STRING,
    }
}

// Sparse incoming snapshots, indexed by source PC. Unknown is implicit.
// A back edge, exceptional entry or finally continuation widens to top
// immediately. Forward diamonds retain only facts common to every edge.
#[derive(Default)]
enum Incoming {
    #[default]
    None,
    Unknown,
    Known(Box<[(Reg, T)]>),
}
impl Incoming {
    fn merge(&mut self, regs: &[T]) {
        match self {
            Self::Unknown => {}
            Self::None => *self = Self::Known(known(regs).collect()),
            Self::Known(values) => {
                for (r, v) in values {
                    *v = v.union(regs[r.index()]);
                }
            }
        }
    }
}
fn known(regs: &[T]) -> impl Iterator<Item = (Reg, T)> + '_ {
    regs.iter()
        .copied()
        .enumerate()
        .filter(|(_, t)| !t.is_unknown())
        .map(|(i, t)| (Reg(i as u16), t))
}

impl Context<'_> {
    fn analyze(&self, out: &mut FunctionBuildFacts) {
        let f = self.f;
        let code = &f.instructions;
        let mut regs = vec![T::UNKNOWN; f.registers as usize];
        let mut incoming: Vec<_> = (0..=code.len()).map(|_| Incoming::None).collect();
        for (pc, i) in code.iter().enumerate() {
            if let Some(t) = branch_target(i)
                && t.index() <= pc
            {
                incoming[t.index()] = Incoming::Unknown;
            }
            if matches!(i, I::FinallyCall { .. }) {
                incoming[pc + 1] = Incoming::Unknown;
            }
        }
        for h in &f.handlers {
            for t in [h.catch, h.finally].into_iter().flatten() {
                if let Some(slot) = incoming.get_mut(t.index()) {
                    *slot = Incoming::Unknown;
                }
            }
        }
        let stable = |r: Reg| {
            out.locals
                .get(r.index())
                .is_none_or(|flags| flags.is_proven_non_ref())
        };
        for (i, p) in f.parameters.iter().enumerate() {
            if !p.by_reference
                && !p.has_default
                && stable(Reg(i as u16))
                && let Some(slot) = regs.get_mut(i)
            {
                *slot = if p.variadic {
                    T::ARRAY
                } else {
                    declared(self.program, self.unit, p.ty)
                };
            }
        }
        let mut starts = Vec::new();
        let mut types = Vec::new();
        let mut props = Vec::new();
        let mut calls = Vec::new();
        let mut returns = T::NEVER;
        let mut live = true;
        let mut start = true;
        let mut leaf = !code.is_empty()
            && code.len() <= 8
            && f.handlers.is_empty()
            && !f.is_generator
            && !f.returns_reference
            && !out.flags.contains(FunctionFlags::DYNAMIC_SCOPE)
            && f.parameters.iter().all(|p| !p.by_reference && !p.variadic);
        let mut constructor = None;
        for (pc, &i) in code.iter().enumerate() {
            let at = pc as u32;
            match std::mem::take(&mut incoming[pc]) {
                Incoming::None => {}
                Incoming::Unknown => {
                    regs.fill(T::UNKNOWN);
                    start = true;
                    live = true;
                }
                Incoming::Known(values) => {
                    for (r, ty) in &values {
                        let slot = &mut regs[r.index()];
                        *slot = if live { slot.union(*ty) } else { *ty };
                    }
                    // Slots absent on the incoming edge are unknown.
                    let mut keys = values.iter().peekable();
                    for (n, v) in regs.iter_mut().enumerate() {
                        if keys.next_if(|(r, _)| r.index() == n).is_none() {
                            *v = T::UNKNOWN;
                        }
                    }
                    start = true;
                    live = true;
                }
            }
            if !live {
                continue;
            }
            if start {
                constructor = None;
                if let Ok(block) = u16::try_from(starts.len()) {
                    types.extend(known(&regs).map(|(r, t)| (block, r, t)));
                }
                starts.push(at);
                start = false;
            }
            let get = |r: Reg| regs.get(r.index()).copied().unwrap_or(T::UNKNOWN);
            leaf &= matches!(
                i,
                I::LoadInt { .. }
                    | I::LoadConst { .. }
                    | I::LoadNull { .. }
                    | I::LoadBool { .. }
                    | I::Move { .. }
                    | I::Return { .. }
                    | I::ReturnNull
                    | I::ReturnChecked { .. }
                    | I::FetchProp {
                        is_this: true,
                        mode: FetchMode::Read,
                        ..
                    }
                    | I::BuiltinUnary {
                        op: BuiltinUnary::TypeCheck(_),
                        ..
                    }
                    | I::Unary {
                        op: UnaryOp::Not,
                        ..
                    }
                    | I::Binary {
                        op: BinaryOp::Identical | BinaryOp::NotIdentical,
                        ..
                    }
            );
            let write = match i {
                I::LoadInt { dst, .. } => Some((dst, T::INT)),
                I::LoadBool { dst, .. }
                | I::InstanceOf { dst, .. }
                | I::DynamicInstanceOf { dst, .. }
                | I::IssetLocal { dst, .. }
                | I::Unary {
                    op: UnaryOp::Not,
                    dst,
                    ..
                } => Some((dst, T::BOOL)),
                I::LoadNull { dst } => Some((dst, T::NULL)),
                I::LoadConst { dst, constant }
                | I::AssignConst {
                    local: dst,
                    constant,
                } => Some((
                    dst,
                    self.unit
                        .constants
                        .get(constant.index())
                        .map_or(T::UNKNOWN, literal),
                )),
                I::NewArray { dst, .. } => Some((dst, T::ARRAY)),
                I::FetchThis { dst } => Some((dst, self.this())),
                I::Move { dst, src } | I::Assign { local: dst, src } => Some((dst, get(src))),
                I::AssignTake { local, src } => {
                    let ty = get(src);
                    regs[src.index()] = T::UNKNOWN;
                    Some((local, ty))
                }
                I::Clear { reg } => Some((reg, T::UNKNOWN)),
                I::ClearSet { registers } => {
                    for r in registers.iter() {
                        regs[r.index()] = T::UNKNOWN;
                    }
                    None
                }
                I::Binary { op, dst, lhs, rhs } => Some((dst, binary(op, get(lhs), get(rhs)))),
                I::BinaryInt { op, dst, lhs, .. } => Some((dst, binary(op, get(lhs), T::INT))),
                I::BuiltinUnary { dst, op, .. } | I::NamespacedBuiltin { dst, op, .. } => {
                    Some((dst, builtin(op)))
                }
                I::FetchProp {
                    dst,
                    path,
                    object,
                    is_this,
                    mode: FetchMode::Read,
                } => {
                    let ty = if is_this { self.this() } else { get(object) };
                    let found = self.property(at, ty, path);
                    leaf &= found.is_some();
                    let ty = found.map_or(T::UNKNOWN, |p| {
                        props.push(p);
                        p.ty
                    });
                    Some((dst, ty))
                }
                I::New { class } => {
                    constructor = self.class(class);
                    None
                }
                I::SendLocal { .. } | I::SendValue { .. } | I::SendConst { .. } | I::Nop => None,
                I::Call { dst, result } => {
                    let class = constructor.take();
                    regs.fill(T::UNKNOWN);
                    Some((
                        dst,
                        if result == CallResult::Used {
                            class.map_or(T::UNKNOWN, T::exact_class)
                        } else {
                            T::UNKNOWN
                        },
                    ))
                }
                I::CallDirect {
                    dst,
                    function,
                    result,
                    ..
                } => {
                    let target = FunctionRef {
                        unit: self.unit_id,
                        function: function.0 + 1,
                    };
                    let ty = self.result(target);
                    calls.push(ResolvedCall {
                        at,
                        target,
                        needs: needs(ty),
                        flags: CallFlags::NONE,
                        result: ty,
                    });
                    regs.fill(T::UNKNOWN);
                    Some((
                        dst,
                        if result == CallResult::Used {
                            ty
                        } else {
                            T::UNKNOWN
                        },
                    ))
                }
                I::CallMethod { site, .. } => {
                    let site = &f.method_sites[site.index()];
                    self.calls(
                        at,
                        if site.this {
                            self.this()
                        } else {
                            get(site.receiver)
                        },
                        site.method,
                        &mut calls,
                    );
                    if let Some(edge) = incoming.get_mut(site.after.index()) {
                        *edge = Incoming::Unknown;
                    }
                    regs.fill(T::UNKNOWN);
                    start = true;
                    None
                }
                I::InitMethodCall { receiver, method } => {
                    self.calls(at, get(receiver), method, &mut calls);
                    constructor = None;
                    regs.fill(T::UNKNOWN);
                    None
                }
                I::Return { src } | I::ReturnChecked { source: src } => {
                    returns = returns.union(get(src));
                    live = false;
                    None
                }
                I::ReturnNull => {
                    returns = returns.union(T::NULL);
                    live = false;
                    None
                }
                I::ReturnReference { .. } | I::ReturnMissing | I::GeneratorReturn { .. } => {
                    returns = T::UNKNOWN;
                    live = false;
                    None
                }
                I::Throw { .. } | I::Exit { .. } | I::FinallyReturn { .. } => {
                    live = false;
                    None
                }
                I::InstanceOfBranch { .. }
                | I::InstanceOfBranchIf { .. }
                | I::Jump { .. }
                | I::JumpIf { .. }
                | I::JumpIfNot { .. }
                | I::JumpIfNull { .. }
                | I::JumpIfNotNull { .. }
                | I::BinaryBranch { .. }
                | I::BinaryBranchIf { .. }
                | I::BinaryIntBranch { .. }
                | I::BinaryIntBranchIf { .. } => None,
                _ => {
                    constructor = None;
                    regs.fill(T::UNKNOWN);
                    None
                }
            };
            if let Some((r, ty)) = write
                && let Some(slot) = regs.get_mut(r.index())
            {
                *slot = if stable(r) { ty } else { T::UNKNOWN };
            }
            if let Some(target) = branch_target(&i) {
                start = true;
                let refinement = match i {
                    I::InstanceOfBranch { src, class, .. }
                    | I::InstanceOfBranchIf { src, class, .. }
                        if stable(src) =>
                    {
                        self.class(class).map(|c| (src, bound(self.program, c)))
                    }
                    _ => None,
                };
                if let Some(edge) = incoming.get_mut(target.index()) {
                    if let Some((r, t)) = refinement
                        && matches!(i, I::InstanceOfBranchIf { .. })
                    {
                        let old = std::mem::replace(&mut regs[r.index()], t);
                        edge.merge(&regs);
                        regs[r.index()] = old;
                    } else {
                        edge.merge(&regs);
                    }
                }
                if let Some((r, t)) = refinement
                    && matches!(i, I::InstanceOfBranch { .. })
                {
                    regs[r.index()] = t;
                }
                if matches!(i, I::Jump { .. }) {
                    live = false;
                }
            }
        }
        out.block_starts = starts.into();
        out.block_types = types.into();
        out.calls = calls.into();
        out.props = props.into();
        if leaf && returns != T::NEVER {
            out.flags = out.flags.union(FunctionFlags::INLINE_LEAF);
        }
        out.returns = if f.is_generator || f.returns_reference {
            T::UNKNOWN
        } else if f.return_type.is_some() {
            declared(self.program, self.unit, f.return_type)
        } else if returns == T::NEVER {
            T::UNKNOWN
        } else {
            returns
        };
        let mut required = needs(out.returns);
        for &(_, _, ty) in &out.block_types {
            required = required.union(needs(ty));
        }
        if !out.props.is_empty() {
            required = required.union(SEALED);
        }
        out.flags = out.flags.with_type_needs(required);
    }
}
