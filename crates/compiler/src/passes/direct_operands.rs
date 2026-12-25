//! Use a local directly when an adjacent consuming instruction cannot change it.
//!
//! Input and output are lowered bytecode; removed snapshots become Nops for the
//! subsequent target remapping pass. No read crosses another PHP expression.
//!
//! Input bytecode retains stable offsets during this pass. Replacements leave
//! Nops for later compaction. For example, Move(r1, r0); Return(r1) becomes
//! Nop; Return(r0) when r0 is a local and r1 a temporary.

use std::{
    collections::{HashSet, VecDeque},
    ops::Range,
};

use phera_bytecode::{CaptureKind, FetchMode, Function, Instruction, PathBase, PathId, Reg, Step};

use crate::passes::{
    integer_operands::dead_after,
    operand_regs,
    optimize::{block_boundaries, target},
};

/// Remove adjacent local snapshots whose temporary has no later reader, and
/// fold temporary-to-temporary moves immediately before `Return`.
pub(crate) fn optimize(function: &mut Function) {
    let boundaries = block_boundaries(function);
    let locals = function.locals.len();
    let defined = definitely_defined_locals(function);
    let mut path_uses = vec![0u32; function.paths.len()];
    for instruction in &function.instructions {
        if let Some(path) = crate::passes::operand_regs::path_operand(*instruction)
            && let Some(count) = path_uses.get_mut(path.index())
        {
            *count += 1;
        }
    }
    drop_unread_results(function, &boundaries, &defined);
    for index in 1..function.instructions.len() {
        if boundaries.contains(&index) {
            continue;
        }
        let Instruction::Move { dst, src } = function.instructions[index - 1] else {
            continue;
        };
        if dst.index() < locals {
            continue;
        }
        if matches!(function.instructions[index], Instruction::Return { src: value } if value == dst)
        {
            function.instructions[index - 1] = Instruction::Nop;
            function.instructions[index] = Instruction::Return { src };
            continue;
        }
        if src.index() >= locals || !dead_after(function, index, dst) {
            continue;
        }
        match function.instructions[index] {
            Instruction::AssignOp {
                op,
                local,
                src: operand,
            } if operand == dst => {
                function.instructions[index - 1] = Instruction::Nop;
                function.instructions[index] = Instruction::AssignOp { op, local, src };
            }
            Instruction::AssignPath { path, src: operand } if operand == dst => {
                function.instructions[index - 1] = Instruction::Nop;
                function.instructions[index] = Instruction::AssignPath { path, src };
            }
            // The operator reports the variable after the element, as PHP does.
            Instruction::AssignOpPath {
                op,
                dst: out,
                path,
                src: operand,
            } if operand == dst => {
                function.instructions[index - 1] = Instruction::Nop;
                function.instructions[index] = Instruction::AssignOpPath {
                    op,
                    dst: out,
                    path,
                    src,
                };
            }
            Instruction::FetchIndex {
                dst: out,
                base,
                index: key_reg,
                path,
                mode,
            } if key_reg == dst
                && local_is_defined(defined[index - 1], src)
                && path_uses.get(path.index()).copied() == Some(1) =>
            {
                if let Some(definition) = function.paths.get_mut(path.index())
                    && let [phera_bytecode::Step::Index(step_reg)] = definition.steps.as_mut_slice()
                    && *step_reg == dst
                {
                    *step_reg = src;
                    function.instructions[index - 1] = Instruction::Nop;
                    function.instructions[index] = Instruction::FetchIndex {
                        dst: out,
                        base,
                        index: src,
                        path,
                        mode,
                    };
                }
            }
            // `$a[$i]->name`: no PHP code runs before the first offset.
            Instruction::Fetch { path, .. }
                if local_is_defined(defined[index - 1], src)
                    && path_uses.get(path.index()).copied() == Some(1)
                    && index_only(function, index, path, dst, None) =>
            {
                if let Some(definition) = function.paths.get_mut(path.index())
                    && matches!(definition.base, PathBase::Register(_))
                    && let [Step::Index(reg), rest @ ..] = definition.steps.as_mut_slice()
                    && *reg == dst
                    && !rest.contains(&Step::Index(dst))
                {
                    *reg = src;
                    function.instructions[index - 1] = Instruction::Nop;
                }
            }
            Instruction::AssignPath { path, .. }
            | Instruction::AssignOpPath { path, .. }
            | Instruction::IncDecPath { path, .. }
            | Instruction::UnsetPath { path }
                if local_is_defined(defined[index - 1], src)
                    && path_uses.get(path.index()).copied() == Some(1) =>
            {
                if let Some(definition) = function.paths.get_mut(path.index())
                    && let [Step::Index(reg)] = definition.steps.as_mut_slice()
                    && *reg == dst
                {
                    *reg = src;
                    function.instructions[index - 1] = Instruction::Nop;
                }
            }
            _ => {}
        }
    }
}

/// `$this->id = $id;` as a statement: the value of the assignment, which
/// goes to a temporary that is released right after, is not needed.
///
/// `AssignPathFromLocal` reads the variable once everything before the last
/// step has been read, `AssignPath` before that. Only PHP code that runs in
/// between (`__get`, `offsetGet`) could tell, so with more than one step the
/// variable must be one that has a value and that no other code can reach.
fn drop_unread_results(function: &mut Function, boundaries: &HashSet<usize>, defined: &[u64]) {
    let mut aliases = None;
    for index in 1..function.instructions.len() {
        let Instruction::AssignPathFromLocal { path, src, dst } = function.instructions[index - 1]
        else {
            continue;
        };
        // Other temporaries of the statement may be released before it.
        let released = (index..function.instructions.len())
            .take_while(|at| {
                !boundaries.contains(at)
                    && matches!(function.instructions[*at], Instruction::Clear { .. })
            })
            .find(
                |at| matches!(function.instructions[*at], Instruction::Clear { reg } if reg == dst),
            );
        let Some(released) = released else {
            continue;
        };
        let steps = function
            .paths
            .get(path.index())
            .map_or(usize::MAX, |path| path.steps.len());
        if steps > 1 {
            let reachable = *aliases.get_or_insert_with(|| aliased_locals(function));
            if function.dynamic_scope || !local_is_defined(defined[index - 1] & !reachable, src) {
                continue;
            }
        }
        function.instructions[index - 1] = Instruction::AssignPath { path, src };
        function.instructions[released] = Instruction::Nop;
    }
}

/// Facts that let a path read a named local in place of its snapshot.
pub(super) struct PathCopies {
    available: Vec<u64>,
    uses: Vec<u32>,
}

pub(super) fn index_path(instruction: Instruction) -> Option<(PathId, Option<Reg>)> {
    match instruction {
        Instruction::FetchIndex { path, index, .. } => Some((path, Some(index))),
        Instruction::Fetch { path, .. }
        | Instruction::AssignPath { path, .. }
        | Instruction::AssignPathFromLocal { path, .. }
        | Instruction::AssignOpPath { path, .. }
        | Instruction::IncDecPath { path, .. }
        | Instruction::UnsetPath { path } => Some((path, None)),
        _ => None,
    }
}

impl PathCopies {
    pub(super) fn analyze(function: &Function) -> Option<Self> {
        // Callbacks can reach every named local of a dynamic scope. In an
        // ordinary function they can reach only the locals that escaped.
        if function.dynamic_scope || function.paths.is_empty() || function.locals.is_empty() {
            return None;
        }
        let aliases = aliased_locals(function);
        let mut uses = vec![0; function.paths.len()];
        for &instruction in function.instructions.iter() {
            if let Some(path) = operand_regs::path_operand(instruction) {
                uses[path.index()] += 1;
            }
        }
        let mut available = definitely_defined_locals(function);
        for mask in &mut available {
            *mask &= !aliases;
        }
        Some(Self { available, uses })
    }

    pub(super) fn fold(&self, function: &mut Function, run: Range<usize>) -> bool {
        if run.is_empty() {
            return false;
        }
        let index = run.end;
        let Some((path, explicit_index)) = index_path(function.instructions[index]) else {
            return false;
        };
        if self.uses[path.index()] != 1 {
            return false;
        }
        let mut changed = false;
        for position in run.rev() {
            let Instruction::Move { dst, src } = function.instructions[position] else {
                break;
            };
            if dst.index() < function.locals.len()
                || !local_is_defined(self.available[position], src)
                || !index_only(function, index, path, dst, explicit_index)
                || function.handlers.iter().any(|handler| {
                    handler.start.index() <= index
                        && index < handler.end.index()
                        && !handler.cleanup.contains(&dst)
                })
                || !dead_after(function, index, dst)
            {
                continue;
            }
            for step in &mut function.paths[path.index()].steps {
                if *step == Step::Index(dst) {
                    *step = Step::Index(src);
                }
            }
            if let Instruction::FetchIndex { index: key, .. } = &mut function.instructions[index]
                && *key == dst
            {
                *key = src;
            }
            function.instructions[position] = Instruction::Nop;
            changed = true;
        }
        changed
    }
}

fn index_only(
    function: &Function,
    ip: usize,
    path: PathId,
    register: Reg,
    explicit_index: Option<Reg>,
) -> bool {
    let indexes = function.paths[path.index()]
        .steps
        .iter()
        .filter(|&&step| step == Step::Index(register))
        .count();
    if indexes == 0 {
        return false;
    }
    let (mut reads, mut writes) = (0, false);
    operand_regs::visit(
        function,
        function.instructions[ip],
        |src| reads += usize::from(src == register),
        |dst| writes |= dst == register,
    ) && !writes
        && reads == indexes + usize::from(explicit_index == Some(register))
}

fn aliased_locals(function: &Function) -> u64 {
    let locals = function.locals.len().min(64);
    let mut aliases = 0;
    for (index, param) in function.parameters.iter().take(locals).enumerate() {
        if param.by_reference {
            aliases |= 1 << index;
        }
    }
    for index in function.parameters.len()
        ..locals.min(function.parameters.len() + usize::from(function.captures))
    {
        aliases |= 1 << index;
    }
    let by_ref_iter = function
        .instructions
        .iter()
        .any(|i| matches!(i, Instruction::IterStartReference { .. }));
    for &instruction in function.instructions.iter() {
        let local = match instruction {
            Instruction::BindGlobal { local, .. }
            | Instruction::BindStatic { local, .. }
            | Instruction::InitStatic { local, .. }
            | Instruction::SendLocal { local }
            | Instruction::Capture {
                src: local,
                kind: CaptureKind::Reference,
            } => local,
            Instruction::MakeReference { path, .. }
            | Instruction::BindReference { path, .. }
            | Instruction::SendPath { path }
            | Instruction::IterStartReference { path, .. } => {
                let PathBase::Register(local) = function.paths[path.index()].base else {
                    continue;
                };
                local
            }
            Instruction::IterNext { value, .. } | Instruction::IterNextKeyed { value, .. }
                if by_ref_iter =>
            {
                value
            }
            _ => continue,
        };
        aliases |= local_bit(local, locals);
    }
    aliases
}

/// Retarget producers whose result is a value. Reference-returning calls
/// cannot be retargeted because the following Move reads through the cell.
pub(super) fn retarget(
    function: &mut Function,
    ip: usize,
    from: Reg,
    to: Reg,
    can_throw: bool,
) -> bool {
    use Instruction as I;

    let instruction = function.instructions[ip];
    let new = match instruction {
        I::LoadInt { dst, value } if dst == from => I::LoadInt { dst: to, value },
        I::LoadConst { dst, constant } if dst == from => I::LoadConst { dst: to, constant },
        I::LoadNull { dst } if dst == from => I::LoadNull { dst: to },
        I::LoadBool { dst, value } if dst == from => I::LoadBool { dst: to, value },
        I::NewArray { dst, capacity } if dst == from => I::NewArray { dst: to, capacity },
        I::Move { dst, src } if can_throw && dst == from => I::Move { dst: to, src },
        I::Binary { dst, op, lhs, rhs } if can_throw && dst == from => I::Binary {
            dst: to,
            op,
            lhs,
            rhs,
        },
        I::BinaryInt { dst, op, lhs, rhs } if can_throw && dst == from => I::BinaryInt {
            dst: to,
            op,
            lhs,
            rhs,
        },
        I::Cast { dst, to: kind, src }
            if can_throw
                && dst == from
                && !matches!(
                    kind,
                    phera_bytecode::CastKind::Array | phera_bytecode::CastKind::Object
                ) =>
        {
            I::Cast {
                dst: to,
                to: kind,
                src,
            }
        }
        I::Unary { dst, op, src } if can_throw && dst == from => I::Unary { dst: to, op, src },
        I::IssetLocal { dst, local } if can_throw && dst == from => {
            I::IssetLocal { dst: to, local }
        }
        I::Fetch { dst, path, mode }
            if can_throw
                && dst == from
                && !function.paths[path.index()]
                    .steps
                    .iter()
                    .any(|step| matches!(step, Step::Property(_) | Step::DynamicProperty(_))) =>
        {
            I::Fetch {
                dst: to,
                path,
                mode,
            }
        }
        I::FetchIndex {
            dst,
            base,
            index,
            path,
            mode,
        } if can_throw && dst == from => I::FetchIndex {
            dst: to,
            base,
            index,
            path,
            mode,
        },
        I::FetchProp {
            dst,
            object,
            path,
            mode: FetchMode::Isset,
            is_this,
        } if can_throw && dst == from => I::FetchProp {
            dst: to,
            object,
            path,
            mode: FetchMode::Isset,
            is_this,
        },
        I::BuiltinUnary { dst, op, src } if can_throw && dst == from => {
            I::BuiltinUnary { dst: to, op, src }
        }
        _ => return false,
    };
    let mut aliases = false;
    if from == to
        || !operand_regs::visit(
            function,
            instruction,
            |reg| aliases |= reg == from || reg == to,
            |_| {},
        )
        || aliases
    {
        return false;
    }
    let dead = if super::takes::string_result(instruction) == Some(from) {
        super::integer_operands::string_dead_after(function, ip + 1, from)
    } else {
        dead_after(function, ip + 1, from)
    };
    if !dead {
        return false;
    }
    function.instructions[ip] = new;
    function.instructions[ip + 1] = I::Nop;
    true
}

#[inline]
fn local_bit(reg: Reg, tracked: usize) -> u64 {
    let idx = reg.index();
    if idx < tracked { 1u64 << idx } else { 0 }
}

#[inline]
fn local_is_defined(mask: u64, reg: Reg) -> bool {
    let idx = reg.index();
    idx < 64 && (mask & (1u64 << idx)) != 0
}

/// Forward must-defined analysis over the first 64 named locals.
///
/// A bit is set at `ip` only if the corresponding local is guaranteed to hold
/// a defined slot on every control-flow path reaching `ip`, so folding a
/// `Move` of that local into a `Step::Index` cannot suppress an
/// `"Undefined variable"` warning or reorder error handlers.
fn definitely_defined_locals(function: &Function) -> Vec<u64> {
    let len = function.instructions.len();
    let tracked = function.locals.len().min(64);
    if len == 0 || tracked == 0 {
        return vec![0; len];
    }

    let mut init_mask = 0u64;
    for (idx, param) in function.parameters.iter().enumerate() {
        if idx < tracked && !param.has_default {
            init_mask |= 1u64 << idx;
        }
    }

    let mut entry: Vec<Option<u64>> = vec![None; len];
    let mut worklist = VecDeque::new();
    let push_edge =
        |dst: usize, mask: u64, entry: &mut [Option<u64>], worklist: &mut VecDeque<usize>| {
            if dst >= entry.len() {
                return;
            }
            match entry[dst] {
                None => {
                    entry[dst] = Some(mask);
                    worklist.push_back(dst);
                }
                Some(old) => {
                    let merged = old & mask;
                    if merged != old {
                        entry[dst] = Some(merged);
                        worklist.push_back(dst);
                    }
                }
            }
        };

    push_edge(0, init_mask, &mut entry, &mut worklist);
    for handler in &function.handlers {
        if let Some(catch) = handler.catch {
            push_edge(catch.index(), 0, &mut entry, &mut worklist);
        }
        if let Some(finally) = handler.finally {
            push_edge(finally.index(), 0, &mut entry, &mut worklist);
        }
    }

    while let Some(ip) = worklist.pop_front() {
        let mask = entry[ip].unwrap_or(0);
        let instruction = function.instructions[ip];

        let mut fallthrough_mask = mask;
        let mut taken_mask = mask;
        let mut falls_through = true;

        match instruction {
            Instruction::Assign { local, .. }
            | Instruction::AssignConst { local, .. }
            | Instruction::AssignTake { local, .. }
            | Instruction::AssignOp { local, .. }
            | Instruction::AssignOpTake { local, .. }
            | Instruction::IncDecLocal { local, .. }
            | Instruction::BindGlobal { local, .. }
            | Instruction::BindStatic { local, .. } => {
                fallthrough_mask |= local_bit(local, tracked);
            }
            Instruction::IncLocalJump { local, .. } => {
                taken_mask |= local_bit(local, tracked);
                falls_through = false;
            }
            Instruction::UnsetLocal { local } => {
                fallthrough_mask &= !local_bit(local, tracked);
            }
            Instruction::ReceiveDefault { param, .. } => {
                taken_mask |= local_bit(param, tracked);
            }
            Instruction::IterNext { value, .. } => {
                fallthrough_mask |= local_bit(value, tracked);
            }
            Instruction::IterNextKeyed { key, value, .. } => {
                fallthrough_mask |= local_bit(key, tracked) | local_bit(value, tracked);
            }
            Instruction::AssignPath { path, .. }
            | Instruction::AssignPathFromLocal { path, .. }
            | Instruction::AssignOpPath { path, .. }
            | Instruction::IncDecPath { path, .. }
            | Instruction::BindReference { path, .. }
            | Instruction::MakeReference { path, .. } => {
                if let Some(def) = function.paths.get(path.index())
                    && def.steps.is_empty()
                    && let PathBase::Register(local) = def.base
                {
                    fallthrough_mask |= local_bit(local, tracked);
                }
            }
            Instruction::UnsetPath { path } => {
                if let Some(def) = function.paths.get(path.index()) {
                    if def.steps.is_empty()
                        && let PathBase::Register(local) = def.base
                    {
                        fallthrough_mask &= !local_bit(local, tracked);
                    } else if function.dynamic_scope && !matches!(def.base, PathBase::Register(_)) {
                        fallthrough_mask = 0;
                    }
                }
            }
            Instruction::Jump { .. }
            | Instruction::Return { .. }
            | Instruction::ReturnNull
            | Instruction::ReturnChecked { .. }
            | Instruction::GeneratorReturn { .. }
            | Instruction::Throw { .. }
            | Instruction::FinallyReturn { .. } => {
                falls_through = false;
            }
            Instruction::Call { .. }
            | Instruction::CallDirect { .. }
            | Instruction::CallMethod { .. }
            | Instruction::CallNativeDirect { .. }
            | Instruction::Eval { .. }
            | Instruction::Include { .. }
            | Instruction::BindDynamicGlobal { .. }
                if function.dynamic_scope =>
            {
                fallthrough_mask = 0;
                taken_mask = 0;
            }
            _ => {}
        }

        if falls_through {
            push_edge(ip + 1, fallthrough_mask, &mut entry, &mut worklist);
        }
        if let Some(dst) = target(&instruction) {
            push_edge(dst.index(), taken_mask, &mut entry, &mut worklist);
        }
    }

    entry.into_iter().map(|mask| mask.unwrap_or(0)).collect()
}

/// Let a binary operator read variables directly instead of the copies
/// made just before it.
///
/// `$i < $n` is compiled as `Move t1, $i; Move t2, $n; Binary t1 < t2`:
/// each operand is copied when it is evaluated, so that a later operand
/// that assigns the variable (`$a + ($a = 5)`) cannot change an earlier
/// one. When the copies are the instructions right before the operator,
/// with no jump target between, nothing can run in between, and the
/// operator reads the variables (`Binary t1, $i < $n`). The VM's operator
/// warns about an unset variable as the copy did, left operand first.
pub(crate) fn fold_operand_copies(function: &mut Function) {
    let boundaries = block_boundaries(function);
    let locals = function.locals.len();
    for index in 1..function.instructions.len() {
        let Instruction::Binary { op, dst, lhs, rhs } = function.instructions[index] else {
            continue;
        };
        let (mut left, mut right) = (lhs, rhs);
        // At most the two copies of the two operands, nearest first.
        for position in (index.saturating_sub(2)..index).rev() {
            if boundaries.contains(&(position + 1)) {
                break;
            }
            let Instruction::Move { dst: copy, src } = function.instructions[position] else {
                break;
            };
            if copy.index() < locals
                || src.index() >= locals
                || (copy != left && copy != right)
                || (copy != dst && !dead_after(function, index, copy))
            {
                break;
            }
            if left == copy {
                left = src;
            }
            if right == copy {
                right = src;
            }
            function.instructions[position] = Instruction::Nop;
        }
        function.instructions[index] = Instruction::Binary {
            op,
            dst,
            lhs: left,
            rhs: right,
        };
    }
}

/// A single append step needs no runtime bytecode-path lookup.
pub(crate) fn specialize_appends(function: &mut Function) {
    for instruction in &mut function.instructions {
        let Instruction::AssignPath { path, src } = *instruction else {
            continue;
        };
        let Some(path) = function.paths.get(path.index()) else {
            continue;
        };
        let phera_bytecode::PathBase::Register(local) = path.base else {
            continue;
        };
        if path.steps.as_slice() == [phera_bytecode::Step::Append] {
            *instruction = Instruction::AppendLocal { local, src };
        }
    }
}

/// Preserve a compiled fallback while exposing one register-based array index to the scalar loop.
pub(crate) fn specialize_indexes(function: &mut Function) {
    for instruction in &mut function.instructions {
        let Instruction::Fetch { dst, path, mode } = *instruction else {
            continue;
        };
        if mode == phera_bytecode::FetchMode::Destructure {
            continue;
        }
        let Some(definition) = function.paths.get(path.index()) else {
            continue;
        };
        let phera_bytecode::PathBase::Register(base) = definition.base else {
            continue;
        };
        let [phera_bytecode::Step::Index(index)] = definition.steps.as_slice() else {
            continue;
        };
        *instruction = Instruction::FetchIndex {
            dst,
            base,
            index: *index,
            path,
            mode,
        };
    }
}

/// Expose single-property reads, writes and increments (`$obj->p`, `$this->p`,
/// `$obj->p = $v`, `$this->p++`) to the interpreter loop's inline property site
/// cache while retaining `path` for exact slow-path fallback.
pub(crate) fn specialize_properties(function: &mut Function) {
    for instruction in &mut function.instructions {
        match *instruction {
            Instruction::Fetch { dst, path, mode }
                if mode != phera_bytecode::FetchMode::Destructure =>
            {
                let Some(def) = function.paths.get(path.index()) else {
                    continue;
                };
                if !matches!(def.steps.as_slice(), [phera_bytecode::Step::Property(_)]) {
                    continue;
                }
                let (object, is_this) = match def.base {
                    PathBase::Register(object) => (object, false),
                    PathBase::This { .. } => (Reg(0), true),
                    _ => continue,
                };
                *instruction = Instruction::FetchProp {
                    dst,
                    object,
                    path,
                    mode,
                    is_this,
                };
            }
            Instruction::AssignPath { path, src } => {
                let Some(def) = function.paths.get(path.index()) else {
                    continue;
                };
                if !matches!(def.steps.as_slice(), [phera_bytecode::Step::Property(_)]) {
                    continue;
                }
                let (object, is_this) = match def.base {
                    PathBase::Register(object) => (object, false),
                    PathBase::This { .. } => (Reg(0), true),
                    _ => continue,
                };
                *instruction = Instruction::AssignProp {
                    object,
                    src,
                    path,
                    is_this,
                };
            }
            Instruction::IncDecPath { dst, path, mode } => {
                let Some(def) = function.paths.get(path.index()) else {
                    continue;
                };
                if !matches!(def.steps.as_slice(), [phera_bytecode::Step::Property(_)]) {
                    continue;
                }
                let (object, is_this) = match def.base {
                    PathBase::Register(object) => (object, false),
                    PathBase::This { .. } => (Reg(0), true),
                    _ => continue,
                };
                *instruction = Instruction::IncDecProp {
                    dst,
                    object,
                    path,
                    mode,
                    is_this,
                };
            }
            _ => {}
        }
    }
}
