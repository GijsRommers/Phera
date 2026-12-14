//! Elide temporary cleanup when no reachable value owns a heap allocation.
//!
//! In `try { (int) $value; } finally { finish(); }`, dropping the cast's
//! result does no work. Dropping a temporary array still matters for copy on
//! write, and a temporary object can run a destructor.

use std::{collections::VecDeque, ops::Range};

use phera_bytecode::{
    BinaryOp, BuiltinFrame, BuiltinUnary, CallResult, CastKind, Constant, Function, Handler,
    Instruction as I, Reg, Symbol, SymbolId, Type, TypeMask, UnaryOp,
};

use super::{
    direct_operands::{self, PathCopies},
    integer_operands::{dead_after, dead_after_jump},
    operand_regs,
    optimize::{compact_nops, target},
};

/// The value in the register itself. Even a reference to a scalar owns memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Fact {
    Empty,
    /// Null, bool or int. A truthiness test cannot hide a NaN diagnostic.
    NonFloatScalar,
    Scalar,
    NonObject,
    Value,
    Unknown,
}

impl Fact {
    fn owns_nothing(self) -> bool {
        self <= Self::Scalar
    }
}

struct Edge {
    block: usize,
    taken: bool,
}

struct Block {
    instructions: Range<usize>,
    successors: Vec<Edge>,
    handlers: Vec<usize>,
}

/// Fold adjacent copies and remove redundant releases using slot ownership.
/// Method-site formation runs after this pass.
pub(super) fn elide(
    function: &mut Function,
    constants: &[Constant],
    types: &[Type],
    symbols: &[Symbol],
) {
    let natives = scalar_natives(function, symbols);
    let constants = &Pool {
        constants,
        natives: &natives,
    };
    fold_adjacent(function, constants, types);
    let copies = unread_copies(function);
    let (clears, cleanups) = candidates(function, constants, types, &copies);
    let compact = !clears.is_empty();
    for offset in clears {
        function.instructions[offset] = I::Nop;
    }
    for (handler, removed) in function.handlers.iter_mut().zip(cleanups) {
        handler
            .cleanup
            .retain(|register| !removed.contains(register));
    }
    if compact {
        compact_nops(function);
    }
}

/// `$result .= $char;` as a statement: the value of the assignment, copied
/// into a temporary that nothing reads before it is released. The variable
/// was just written, so reading it again warns about nothing and runs
/// nothing. These copies, in order; [`candidates`] removes each whose
/// temporary holds nothing to release before it, and the release of the
/// temporary then goes with the other redundant releases.
fn unread_copies(function: &Function) -> Vec<usize> {
    let locals = function.locals.len();
    let mut entries = vec![false; function.instructions.len() + 1];
    for target in function.instructions.iter().filter_map(target) {
        if let Some(entry) = entries.get_mut(target.index()) {
            *entry = true;
        }
    }
    for handler in &function.handlers {
        for edge in [
            Some(handler.start),
            Some(handler.end),
            handler.catch,
            handler.finally,
        ]
        .into_iter()
        .flatten()
        {
            if let Some(entry) = entries.get_mut(edge.index()) {
                *entry = true;
            }
        }
    }
    let mut copies = Vec::new();
    for (ip, pair) in function.instructions.windows(2).enumerate() {
        let ip = ip + 1;
        let I::Move { dst, src } = pair[1] else {
            continue;
        };
        let written = match pair[0] {
            I::AssignOp { local, .. }
            | I::Assign { local, .. }
            | I::AssignTake { local, .. }
            | I::AssignConst { local, .. } => local == src,
            _ => false,
        };
        if written
            && src.index() < locals
            && dst.index() >= locals
            && !entries[ip]
            && dead_after(function, ip, dst)
        {
            copies.push(ip);
        }
    }
    copies
}

/// The literals of the file, and the built-ins this function calls directly
/// whose result PHP fixes to a scalar (see `native_results`).
struct Pool<'a> {
    constants: &'a [Constant],
    natives: &'a [(SymbolId, Fact)],
}

/// The fact each scalar-returning built-in called by `function` leaves in
/// its destination.
fn scalar_natives(function: &Function, symbols: &[Symbol]) -> Vec<(SymbolId, Fact)> {
    let mut natives: Vec<(SymbolId, Fact)> = Vec::new();
    for instruction in function.instructions.iter() {
        let I::CallNativeDirect { function, .. } = *instruction else {
            continue;
        };
        if natives.iter().any(|(symbol, _)| *symbol == function) {
            continue;
        }
        let fact = symbols
            .get(function.index())
            .filter(|symbol| symbol.fallback.is_none())
            .and_then(|symbol| super::native_results::scalar_result(&symbol.name));
        if let Some(float) = fact {
            natives.push((
                function,
                if float {
                    Fact::Scalar
                } else {
                    Fact::NonFloatScalar
                },
            ));
        }
    }
    natives
}

fn fold_adjacent(function: &mut Function, constants: &Pool<'_>, types: &[Type]) {
    let locals = function.locals.len();
    let mut has_path_copies = false;
    let mut has_result_copies = false;
    let mut has_bool_branches = false;
    for pair in function.instructions.windows(2) {
        has_path_copies |= matches!(pair[0], I::Move { dst, src }
            if dst.index() >= locals && src.index() < locals)
            && direct_operands::index_path(pair[1]).is_some();
        has_result_copies |= matches!(pair[1], I::Move { src, .. } if src.index() >= locals);
        has_bool_branches |= matches!(
            pair[0],
            I::Cast {
                to: CastKind::Bool,
                ..
            }
        ) && matches!(pair[1], I::JumpIf { .. } | I::JumpIfNot { .. });
    }
    if !has_result_copies && !has_bool_branches && (!has_path_copies || function.dynamic_scope) {
        return;
    }
    let (blocks, at) = blocks(function);
    let (incoming, _) = ownership(function, constants, types, &blocks, &at);
    let copies = has_path_copies
        .then(|| PathCopies::analyze(function))
        .flatten();
    let mut changed = false;
    for (block, incoming) in blocks.into_iter().zip(incoming) {
        let Some(mut facts) = incoming else {
            continue;
        };
        let mut run_start = block.instructions.start;
        for ip in block.instructions.clone() {
            let instruction = function.instructions[ip];
            if let Some(copies) = &copies
                && !matches!(instruction, I::Move { dst, src }
                    if dst.index() >= locals && src.index() < locals && facts[dst.index()].owns_nothing())
            {
                changed |= copies.fold(function, run_start..ip);
                run_start = ip + 1;
            }
            if ip + 1 < block.instructions.end
                && let I::Move { dst, src } = function.instructions[ip + 1]
                && src.index() >= locals
                && facts[src.index()].owns_nothing()
                && (facts[dst.index()].owns_nothing()
                    || function.lines[ip] == function.lines[ip + 1])
            {
                // Fallible or callback-capable producers only write scratch
                // destinations that cannot already own an observable value.
                let scalar_copy = matches!(instruction, I::Move { src, .. }
                    if src.index() >= locals && facts[src.index()].owns_nothing());
                let safe_destination = dst.index() >= locals && facts[dst.index()].owns_nothing();
                let allow_value_producer =
                    safe_destination && (scalar_copy || function.handlers.is_empty());
                if direct_operands::retarget(function, ip, src, dst, allow_value_producer) {
                    changed = true;
                    run_start = ip + 1;
                }
            }
            if ip + 1 < block.instructions.end
                && let I::Cast {
                    to: CastKind::Bool,
                    dst,
                    src,
                } = instruction
                && dst.index() >= locals
                && src.index() >= locals
                && facts[src.index()] <= Fact::NonFloatScalar
                && facts[dst.index()].owns_nothing()
                && fold_bool_branch(function, ip, dst, src)
            {
                changed = true;
            }
            transfer(function, constants, &mut facts, function.instructions[ip]);
        }
    }
    if changed {
        compact_nops(function);
    }
}

/// Absorb a cast only when it cannot emit a NaN warning, warn about an
/// undefined local through the replacement jump, or release a heap value.
fn fold_bool_branch(function: &mut Function, ip: usize, dst: Reg, src: Reg) -> bool {
    let (condition, target, when) = match function.instructions[ip + 1] {
        I::JumpIf { condition, target } => (condition, target, true),
        I::JumpIfNot { condition, target } => (condition, target, false),
        _ => return false,
    };
    if condition != dst || !dead_after_jump(function, ip + 1, dst, target) {
        return false;
    }
    function.instructions[ip] = I::Nop;
    function.instructions[ip + 1] = if when {
        I::JumpIf {
            condition: src,
            target,
        }
    } else {
        I::JumpIfNot {
            condition: src,
            target,
        }
    };
    true
}

fn candidates(
    function: &Function,
    constants: &Pool<'_>,
    types: &[Type],
    copies: &[usize],
) -> (Vec<usize>, Vec<Vec<Reg>>) {
    let cleanup = vec![Vec::new(); function.handlers.len()];
    if !function
        .instructions
        .iter()
        .any(|i| matches!(i, I::Clear { .. }))
        && function
            .handlers
            .iter()
            .all(|handler| handler.cleanup.is_empty())
    {
        return (Vec::new(), cleanup);
    }
    let (blocks, at) = blocks(function);
    if blocks.is_empty() {
        return (Vec::new(), cleanup);
    }
    let live = live_at_entries(function, &blocks, &at);
    let (incoming, unwound) = ownership(function, constants, types, &blocks, &at);
    let locals = function.locals.len();
    let mut clears = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        let Some(mut facts) = incoming[index].clone() else {
            continue;
        };
        let mut releases = vec![Fact::Unknown; block.instructions.len()];
        for ip in block.instructions.clone() {
            if let I::Clear { reg } = function.instructions[ip]
                && reg.index() >= locals
            {
                releases[ip - block.instructions.start] = facts[reg.index()];
            }
            // An unread copy over a temporary that holds nothing to release
            // goes, and the temporary keeps what it held.
            if let I::Move { dst, .. } = function.instructions[ip]
                && copies.binary_search(&ip).is_ok()
                && facts[dst.index()].owns_nothing()
            {
                clears.push(ip);
                continue;
            }
            transfer(function, constants, &mut facts, function.instructions[ip]);
        }
        let mut live_after = successor_reads(function, block, &at, &live);
        // The register a `return` right after a run of `Clear`s returns:
        // leaving the frame releases the others, and one that holds no
        // object releases nothing a program can see first.
        let mut returning: Option<Option<Reg>> = None;
        for ip in block.instructions.clone().rev() {
            let instruction = function.instructions[ip];
            if let I::Clear { reg } = instruction {
                let release = releases[ip - block.instructions.start];
                let at_return = returning.is_some_and(|returned| returned != Some(reg))
                    && release <= Fact::NonObject;
                if at_return || redundant(release, live_after[reg.index()]) {
                    clears.push(ip);
                }
            }
            returning = match instruction {
                _ if function.is_generator => None,
                I::Return { src } => Some(Some(src)),
                I::ReturnNull => Some(None),
                I::Clear { .. } => returning,
                _ => None,
            };
            read_before_write(function, instruction, &mut live_after);
            add_handler_reads(function, block, &at, &live, &mut live_after);
        }
    }
    let cleanup = function
        .handlers
        .iter()
        .zip(unwound)
        .map(|(handler, facts)| {
            let Some(facts) = facts else {
                return Vec::new();
            };
            handler
                .cleanup
                .iter()
                .copied()
                .filter(|reg| {
                    reg.index() >= locals
                        && redundant(
                            facts[reg.index()],
                            entries(handler).any(|ip| live[at[ip]][reg.index()]),
                        )
                })
                .collect()
        })
        .collect();
    (clears, cleanup)
}

// An empty slot can remain empty even when it has a reader. A scalar can
// remain in its slot only when the old value is dead.
fn redundant(fact: Fact, live: bool) -> bool {
    fact == Fact::Empty || (fact.owns_nothing() && !live)
}

/// A block ends at a branch or at the boundary of an exception range.
fn blocks(function: &Function) -> (Vec<Block>, Vec<usize>) {
    let instructions = &function.instructions;
    let mut starts = vec![false; instructions.len() + 1];
    starts[0] = true;
    for (ip, instruction) in instructions.iter().enumerate() {
        if let Some(target) = target(instruction) {
            starts[target.index()] = true;
            starts[ip + 1] = true;
        }
        if stops(*instruction) {
            starts[ip + 1] = true;
        }
    }
    for handler in &function.handlers {
        starts[handler.start.index()] = true;
        starts[handler.end.index()] = true;
        for target in entries(handler) {
            starts[target] = true;
        }
    }
    let offsets: Vec<_> = starts[..instructions.len()]
        .iter()
        .enumerate()
        .filter_map(|(ip, &start)| start.then_some(ip))
        .collect();
    let mut at = vec![offsets.len(); instructions.len() + 1];
    for (index, &start) in offsets.iter().enumerate() {
        let end = offsets
            .get(index + 1)
            .copied()
            .unwrap_or(instructions.len());
        at[start..end].fill(index);
    }
    let blocks = offsets
        .iter()
        .enumerate()
        .map(|(index, &start)| {
            let end = offsets
                .get(index + 1)
                .copied()
                .unwrap_or(instructions.len());
            let last = instructions[end - 1];
            let mut successors = Vec::new();
            if !stops(last) && end < instructions.len() {
                successors.push(Edge {
                    block: at[end],
                    taken: false,
                });
            }
            if let Some(target) = target(&last)
                && target.index() < instructions.len()
            {
                successors.push(Edge {
                    block: at[target.index()],
                    taken: true,
                });
            }
            if let I::FinallyReturn { state } = last {
                // One body resumes any saved call with the same continuation slot.
                for (ip, instruction) in instructions.iter().enumerate() {
                    if matches!(instruction, I::FinallyCall { state: saved, .. } if *saved == state)
                        && ip + 1 < instructions.len()
                    {
                        successors.push(Edge {
                            block: at[ip + 1],
                            taken: false,
                        });
                    }
                }
            }
            let handlers = function
                .handlers
                .iter()
                .enumerate()
                .filter_map(|(i, handler)| {
                    (handler.start.index() <= start && start < handler.end.index()).then_some(i)
                })
                .collect();
            Block {
                instructions: start..end,
                successors,
                handlers,
            }
        })
        .collect();
    (blocks, at)
}

fn stops(instruction: I) -> bool {
    matches!(
        instruction,
        I::Jump { .. }
            | I::FinallyCall { .. }
            | I::FinallyReturn { .. }
            | I::Return { .. }
            | I::ReturnChecked { .. }
            | I::ReturnReference { .. }
            | I::ReturnMissing
            | I::ReturnNull
            | I::GeneratorReturn { .. }
            | I::Throw { .. }
            | I::Exit { .. }
    )
}

fn entries(handler: &Handler) -> impl Iterator<Item = usize> {
    handler
        .catch
        .into_iter()
        .chain(handler.finally)
        .map(|target| target.index())
}

fn successor_reads(
    function: &Function,
    block: &Block,
    at: &[usize],
    live: &[Vec<bool>],
) -> Vec<bool> {
    let mut reads = vec![false; function.registers as usize];
    for successor in &block.successors {
        union_reads(&mut reads, &live[successor.block]);
    }
    add_handler_reads(function, block, at, live, &mut reads);
    reads
}

fn add_handler_reads(
    function: &Function,
    block: &Block,
    at: &[usize],
    live: &[Vec<bool>],
    reads: &mut [bool],
) {
    for &index in &block.handlers {
        for ip in entries(&function.handlers[index]) {
            union_reads(reads, &live[at[ip]]);
        }
    }
}

fn union_reads(reads: &mut [bool], other: &[bool]) {
    for (read, &also_read) in reads.iter_mut().zip(other) {
        *read |= also_read;
    }
}

/// Treat every clear and handler cleanup as transparent. This proves that
/// omitting two successive clears cannot expose a stale scalar to a reader.
fn live_at_entries(function: &Function, blocks: &[Block], at: &[usize]) -> Vec<Vec<bool>> {
    let mut live = vec![vec![false; function.registers as usize]; blocks.len()];
    loop {
        let mut changed = false;
        for (index, block) in blocks.iter().enumerate().rev() {
            let mut reads = successor_reads(function, block, at, &live);
            for ip in block.instructions.clone().rev() {
                read_before_write(function, function.instructions[ip], &mut reads);
                // A handler can be reached before an instruction writes its result.
                add_handler_reads(function, block, at, &live, &mut reads);
            }
            if reads != live[index] {
                live[index] = reads;
                changed = true;
            }
        }
        if !changed {
            return live;
        }
    }
}

fn read_before_write(function: &Function, instruction: I, reads: &mut [bool]) {
    // These instructions replace the destination on every normal exit.
    match instruction {
        I::LoadConst { dst, .. }
        | I::LoadInt { dst, .. }
        | I::LoadBool { dst, .. }
        | I::LoadNull { dst }
        | I::Move { dst, .. }
        | I::Unary { dst, .. }
        | I::Cast { dst, .. }
        | I::Binary { dst, .. }
        | I::BinaryInt { dst, .. }
        | I::InstanceOf { dst, .. }
        | I::IssetLocal { dst, .. }
        | I::NewArray { dst, .. }
        | I::FetchThis { dst }
        | I::BuiltinUnary { dst, .. }
        | I::IncDecLocal { dst, .. }
        | I::FetchIndex { dst, .. }
        | I::FetchProp { dst, .. }
        | I::FetchConstant { dst, .. }
        | I::FetchClassName { dst, .. }
        | I::FetchClassConstant { dst, .. }
        | I::FetchNamedClassConstant { dst, .. }
        | I::CallNativeDirect {
            dst,
            result: CallResult::Used,
            ..
        }
        | I::CallDirect {
            dst,
            result: CallResult::Used,
            ..
        }
        | I::Call {
            dst,
            result: CallResult::Used,
        } => reads[dst.index()] = false,
        _ => {}
    }
    if !operand_regs::visit(
        function,
        instruction,
        |reg| reads[reg.index()] = true,
        |_| {},
    ) {
        reads.fill(true);
    }
}

type Facts = Vec<Option<Vec<Fact>>>;

/// Join all normal predecessors and each protected instruction's possible
/// unwind state. Catch inputs lose the exception register and gain empty slots
/// for the cleanup the VM performs before entering the handler.
fn ownership(
    function: &Function,
    constants: &Pool<'_>,
    types: &[Type],
    blocks: &[Block],
    at: &[usize],
) -> (Facts, Facts) {
    let locals = function.locals.len();
    let mut entry = vec![Fact::Empty; function.registers as usize];
    if function.dynamic_scope {
        entry[..locals].fill(Fact::Unknown);
    } else {
        for (index, parameter) in function.parameters.iter().enumerate() {
            entry[index] = if !parameter.by_reference
                && !parameter.variadic
                && parameter
                    .ty
                    .and_then(|ty| types.get(ty.index()))
                    .is_some_and(|ty| {
                        let scalars = TypeMask::NULL
                            .union(TypeMask::BOOL)
                            .union(TypeMask::INT)
                            .union(TypeMask::FLOAT);
                        ty.classes.is_empty() && ty.mask.0 != 0 && scalars.contains(ty.mask)
                    }) {
                Fact::Scalar
            } else {
                Fact::Unknown
            };
        }
        let first = function.parameters.len();
        entry[first..first + usize::from(function.captures)].fill(Fact::Unknown);
    }
    let mut incoming = vec![None; blocks.len()];
    incoming[0] = Some(entry);
    let mut unwound = vec![None; function.handlers.len()];
    let mut queue = VecDeque::from([0]);
    let mut queued = vec![false; blocks.len()];
    queued[0] = true;
    while let Some(index) = queue.pop_front() {
        queued[index] = false;
        let block = &blocks[index];
        let mut facts = incoming[index].clone().unwrap_or_default();
        let mut on_throw = (!block.handlers.is_empty()).then(|| facts.clone());
        let end_instruction = function.instructions[block.instructions.end - 1];
        let mut iterator_exit = None;
        for ip in block.instructions.clone() {
            let instruction = function.instructions[ip];
            match instruction {
                I::IterNext { value, .. } => {
                    iterator_exit = Some((None, (value, facts[value.index()])));
                }
                I::IterNextKeyed { key, value, .. } => {
                    iterator_exit = Some((
                        Some((key, facts[key.index()])),
                        (value, facts[value.index()]),
                    ));
                }
                _ => {}
            }
            transfer(function, constants, &mut facts, instruction);
            if let Some(on_throw) = &mut on_throw {
                for (old, &new) in on_throw.iter_mut().zip(&facts) {
                    *old = (*old).max(new);
                }
            }
        }
        let mut propagate = |successor: usize, facts: &[Fact]| {
            if join(&mut incoming[successor], facts) && !queued[successor] {
                queued[successor] = true;
                queue.push_back(successor);
            }
        };
        for edge in &block.successors {
            let mut edge_facts;
            let null = match end_instruction {
                I::JumpIfNull { value, .. } if edge.taken => Some(value),
                I::JumpIfNotNull { value, .. } if !edge.taken => Some(value),
                _ => None,
            };
            if let Some(reg) = null
                && reg.index() >= locals
                && facts[reg.index()] < Fact::Unknown
            {
                // A raw value that tested null can hold only null or nothing.
                edge_facts = facts.clone();
                edge_facts[reg.index()] = facts[reg.index()].min(Fact::NonFloatScalar);
                propagate(edge.block, &edge_facts);
            } else if let Some((key, value)) = iterator_exit
                && edge.taken
            {
                // An exhausted iterator never writes its key or value.
                edge_facts = facts.clone();
                for (reg, fact) in key.into_iter().chain([value]) {
                    if reg.index() >= locals {
                        edge_facts[reg.index()] = fact;
                    }
                }
                propagate(edge.block, &edge_facts);
            } else {
                propagate(edge.block, &facts);
            }
        }
        if let Some(on_throw) = on_throw {
            for &index in &block.handlers {
                if join(&mut unwound[index], &on_throw) {
                    let handler = &function.handlers[index];
                    let mut received = unwound[index].clone().unwrap_or_default();
                    for reg in &handler.cleanup {
                        received[reg.index()] = Fact::Empty;
                    }
                    received[handler.exception.index()] = Fact::Unknown;
                    for ip in entries(handler) {
                        propagate(at[ip], &received);
                    }
                }
            }
        }
    }
    (incoming, unwound)
}

fn join(slot: &mut Option<Vec<Fact>>, facts: &[Fact]) -> bool {
    let Some(previous) = slot else {
        *slot = Some(facts.to_vec());
        return true;
    };
    let mut changed = false;
    for (old, &new) in previous.iter_mut().zip(facts) {
        if new > *old {
            *old = new;
            changed = true;
        }
    }
    changed
}

fn transfer(function: &Function, constants: &Pool<'_>, facts: &mut [Fact], instruction: I) {
    use Fact::{Empty, NonFloatScalar, NonObject, Scalar, Unknown, Value};
    let get = |reg: Reg| facts[reg.index()];
    let binary = |op, left: Fact, right: Fact| {
        use BinaryOp::*;
        match op {
            Identical | NotIdentical | LogicalXor | Equal | NotEqual | Less | LessEqual
            | Greater | GreaterEqual | Spaceship | Modulo | ShiftLeft | ShiftRight => {
                NonFloatScalar
            }
            Subtract | Multiply | Divide => Scalar,
            Concat => NonObject,
            Coalesce => Unknown,
            _ if left > NonObject || right > NonObject => Unknown,
            Add | BitwiseAnd | BitwiseOr | BitwiseXor if left > Scalar && right > Scalar => {
                NonObject
            }
            _ => Scalar,
        }
    };
    let incremented_scalar = match instruction {
        I::IncDecLocal { local, .. } | I::IncLocalJump { local, .. }
            if get(local).owns_nothing() =>
        {
            Some(local)
        }
        _ => None,
    };
    let result = match instruction {
        I::Clear { reg } | I::UnsetLocal { local: reg } => Some((reg, Empty)),
        I::LoadConst { dst, constant } => Some((
            dst,
            match constants.constants.get(constant.index()) {
                Some(Constant::Null | Constant::Bool(_) | Constant::Int(_)) => NonFloatScalar,
                Some(Constant::Float(_)) => Scalar,
                Some(Constant::String(_) | Constant::Array(_)) => NonObject,
                None => Unknown,
            },
        )),
        I::LoadInt { dst, .. }
        | I::LoadBool { dst, .. }
        | I::LoadNull { dst }
        | I::InstanceOf { dst, .. }
        | I::DynamicInstanceOf { dst, .. }
        | I::IssetLocal { dst, .. }
        | I::IssetPath { dst, .. }
        | I::ArrayKeyExists { dst, .. }
        | I::InLiteralArray { dst, .. }
        | I::BuiltinFrame {
            dst,
            op: BuiltinFrame::ArgumentCount | BuiltinFrame::AssertionsDisabled,
        } => Some((dst, NonFloatScalar)),
        I::BuiltinUnary { dst, op, .. } | I::NamespacedBuiltin { dst, op, .. } => Some((
            dst,
            match op {
                BuiltinUnary::GetType | BuiltinUnary::GetClass | BuiltinUnary::StrToLower => {
                    NonObject
                }
                BuiltinUnary::TypeCheck(_)
                | BuiltinUnary::IsResource
                | BuiltinUnary::Defined
                | BuiltinUnary::ObjectId
                | BuiltinUnary::Strlen
                | BuiltinUnary::Count
                | BuiltinUnary::Sizeof => NonFloatScalar,
            },
        )),
        I::NewArray { dst, .. } | I::FetchClassName { dst, .. } => Some((dst, NonObject)),
        I::CallNativeDirect { dst, function, .. } => constants
            .natives
            .iter()
            .find(|(symbol, _)| *symbol == function)
            .map(|&(_, fact)| (dst, fact)),
        I::Move { dst, src } => Some((dst, get(src).clamp(NonFloatScalar, Value))),
        I::Assign { local, src } if get(local) != Unknown => {
            Some((local, get(src).max(NonFloatScalar)))
        }
        I::AssignOp { op, local, src } if get(local).owns_nothing() && get(src).owns_nothing() => {
            Some((local, binary(op, Scalar, Scalar)))
        }
        I::IncDecLocal { dst, .. } if incremented_scalar.is_some() => Some((dst, Scalar)),
        I::Binary { dst, op, lhs, rhs } => Some((dst, binary(op, get(lhs), get(rhs)))),
        I::BinaryInt { dst, op, lhs, .. } => Some((dst, binary(op, get(lhs), Scalar))),
        I::Unary {
            dst,
            op: UnaryOp::Not,
            ..
        } => Some((dst, NonFloatScalar)),
        I::Unary { dst, src, .. } if get(src).owns_nothing() => Some((dst, Scalar)),
        I::Cast { dst, to, .. } => Some((
            dst,
            match to {
                CastKind::Bool | CastKind::Int | CastKind::Void => NonFloatScalar,
                CastKind::Float => Scalar,
                CastKind::String | CastKind::Array => NonObject,
                CastKind::Object => Unknown,
            },
        )),
        _ => None,
    };
    let locals = function.locals.len();
    if !operand_regs::visit(
        function,
        instruction,
        |_| {},
        |reg| facts[reg.index()] = Unknown,
    ) {
        facts.fill(Unknown);
    }
    // Both entries move direct arguments out of their caller slots. A throw
    // during binding can still see the earlier owners in the unwind state.
    if let I::CallDirect {
        args, count, dst, ..
    }
    | I::CallNativeDirect {
        args, count, dst, ..
    } = instruction
    {
        for (index, fact) in facts
            .iter_mut()
            .enumerate()
            .skip(args.index())
            .take(count.into())
        {
            if index >= locals && index != dst.index() {
                *fact = Empty;
            }
        }
    }
    if let Some((reg, fact)) = result {
        facts[reg.index()] = fact;
    }
    if let Some(local) = incremented_scalar {
        facts[local.index()] = Scalar;
    }
    if function.dynamic_scope {
        facts[..locals].fill(Unknown);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phera_bytecode::{ConstId, Target};

    fn function(instructions: Vec<I>, registers: u16) -> Function {
        Function {
            lines: (1..=instructions.len() as u32).collect(),
            instructions: instructions.into(),
            registers,
            ..Function::default()
        }
    }

    #[test]
    fn literals_echoed_on_both_ways_of_a_branch_need_no_release() {
        let unit = crate::compile(
            "<?php function f($s) { if ($s) { echo 1; } else { echo 2; } echo 'x'; }",
            "clears.php",
        )
        .expect("compiles");
        let function = unit
            .functions
            .iter()
            .find(|function| function.name == "f")
            .expect("f");
        assert!(
            !function
                .instructions
                .iter()
                .any(|i| matches!(i, I::Clear { .. } | I::ClearSet { .. })),
            "{function:?}"
        );
    }

    #[test]
    fn a_dead_intermediate_copy_can_fold_through_its_clear() {
        let (source, copy, result, error) = (Reg(0), Reg(1), Reg(2), Reg(3));
        let mut code = function(
            vec![
                I::LoadInt {
                    dst: source,
                    value: 7,
                },
                I::Move {
                    dst: copy,
                    src: source,
                },
                I::Move {
                    dst: result,
                    src: copy,
                },
                I::Clear { reg: copy },
                I::Return { src: result },
                I::ReturnNull,
            ],
            4,
        );
        code.handlers.push(Handler {
            start: Target(1),
            end: Target(5),
            catch: Some(Target(5)),
            finally: None,
            exception: error,
            cleanup: vec![copy],
        });
        elide(&mut code, &[], &[], &[]);
        assert_eq!(
            code.instructions[1],
            I::Move {
                dst: result,
                src: source
            }
        );
        assert_eq!(code.instructions[2], I::Return { src: result });
        assert!(code.handlers[0].cleanup.is_empty());
    }

    #[test]
    fn only_a_dead_bool_cast_of_a_proven_scalar_can_feed_a_branch_directly() {
        let (source, result) = (Reg(0), Reg(1));
        let mut code = function(
            vec![
                I::LoadConst {
                    dst: source,
                    constant: ConstId(0),
                },
                I::Cast {
                    to: CastKind::Bool,
                    dst: result,
                    src: source,
                },
                I::JumpIf {
                    condition: result,
                    target: Target(4),
                },
                I::ReturnNull,
                I::ReturnNull,
            ],
            2,
        );
        let mut nan = code.clone();
        elide(&mut nan, &[Constant::Float(f64::NAN)], &[], &[]);
        assert!(matches!(nan.instructions[1], I::Cast { .. }));

        let mut live = code.clone();
        live.instructions[4] = I::Return { src: result };
        elide(&mut live, &[Constant::Bool(true)], &[], &[]);
        assert!(matches!(live.instructions[1], I::Cast { .. }));

        elide(&mut code, &[Constant::Bool(true)], &[], &[]);
        assert_eq!(
            code.instructions[1],
            I::JumpIf {
                condition: source,
                target: Target(3)
            }
        );
    }

    #[test]
    fn a_join_requires_both_paths_to_hold_no_owner() {
        let condition = Reg(0);
        let result = Reg(1);
        let mut code = function(
            vec![
                I::JumpIfNot {
                    condition,
                    target: Target(3),
                },
                I::LoadInt {
                    dst: result,
                    value: 1,
                },
                I::Jump { target: Target(4) },
                I::LoadConst {
                    dst: result,
                    constant: ConstId(0),
                },
                I::Clear { reg: result },
                I::Echo { src: condition },
                I::ReturnNull,
            ],
            2,
        );
        let mut with_string = code.clone();
        elide(
            &mut with_string,
            &[Constant::String(b"owned".to_vec())],
            &[],
            &[],
        );
        assert_eq!(with_string.instructions.len(), 7);
        elide(&mut code, &[Constant::Null], &[], &[]);
        assert_eq!(code.instructions.len(), 6);
        assert_eq!(code.instructions[2], I::Jump { target: Target(4) });
        assert_eq!(code.lines, [1, 2, 3, 4, 6, 7]);
    }

    #[test]
    fn a_release_just_before_return_that_frees_no_object_is_left_to_the_return() {
        let (first, second) = (Reg(0), Reg(1));
        let strings = [Constant::String(b"owned".to_vec())];
        let mut code = function(
            vec![
                I::LoadConst {
                    dst: first,
                    constant: ConstId(0),
                },
                I::LoadConst {
                    dst: second,
                    constant: ConstId(0),
                },
                I::Clear { reg: first },
                I::Return { src: second },
            ],
            2,
        );
        elide(&mut code, &strings, &[], &[]);
        assert_eq!(code.instructions.len(), 3);
        // The returned register, and a value that may be an object, stay.
        let mut returned = function(
            vec![
                I::LoadConst {
                    dst: first,
                    constant: ConstId(0),
                },
                I::Clear { reg: first },
                I::Return { src: first },
            ],
            1,
        );
        elide(&mut returned, &strings, &[], &[]);
        assert_eq!(returned.instructions.len(), 3);
        let mut object = function(
            vec![
                I::Call {
                    dst: first,
                    result: CallResult::Used,
                },
                I::Clear { reg: first },
                I::ReturnNull,
            ],
            1,
        );
        elide(&mut object, &strings, &[], &[]);
        assert_eq!(object.instructions.len(), 3);
    }

    #[test]
    fn a_reader_keeps_the_first_release_that_makes_its_slot_empty() {
        let register = Reg(0);
        let mut code = function(
            vec![
                I::LoadInt {
                    dst: register,
                    value: 1,
                },
                I::Clear { reg: register },
                I::Clear { reg: register },
                I::Return { src: register },
            ],
            1,
        );
        elide(&mut code, &[], &[], &[]);
        assert_eq!(code.instructions.len(), 3);
    }

    #[test]
    fn protected_scalars_can_be_elided_on_both_exits() {
        let scalar = Reg(0);
        let heap = Reg(1);
        let caught = Reg(2);
        let mut code = function(
            vec![
                I::LoadInt {
                    dst: scalar,
                    value: 1,
                },
                I::LoadConst {
                    dst: heap,
                    constant: ConstId(0),
                },
                I::Clear { reg: scalar },
                I::Jump { target: Target(5) },
                I::Clear { reg: scalar },
                I::Clear { reg: heap },
                I::Echo { src: caught },
                I::ReturnNull,
            ],
            3,
        );
        code.handlers.push(Handler {
            start: Target(0),
            end: Target(4),
            catch: Some(Target(4)),
            finally: None,
            exception: caught,
            cleanup: vec![scalar, heap],
        });
        elide(&mut code, &[Constant::Array(vec![])], &[], &[]);
        assert_eq!(code.instructions.len(), 6);
        assert_eq!(code.handlers[0].cleanup, [heap]);
        assert_eq!(code.handlers[0].end, Target(3));
        assert_eq!(code.handlers[0].catch, Some(Target(3)));
        assert_eq!(code.instructions[2], I::Jump { target: Target(3) });
        assert_eq!(code.lines, [1, 2, 4, 6, 7, 8]);
    }
    #[test]
    fn a_finally_body_can_change_what_the_saved_continuation_releases() {
        let state = Reg(0);
        let value = Reg(1);
        let mut code = function(
            vec![
                I::LoadInt {
                    dst: value,
                    value: 1,
                },
                I::FinallyCall {
                    state,
                    target: Target(5),
                    reason: phera_bytecode::FinallyEntry::Fallthrough,
                },
                I::Clear { reg: value },
                I::Echo { src: state },
                I::ReturnNull,
                I::LoadConst {
                    dst: value,
                    constant: ConstId(0),
                },
                I::FinallyReturn { state },
            ],
            2,
        );
        elide(&mut code, &[Constant::Array(vec![])], &[], &[]);
        assert_eq!(code.instructions.len(), 7);
        assert_eq!(code.instructions[2], I::Clear { reg: value });
    }
    #[test]
    fn an_exhausted_iterator_leaves_its_value_slot_empty() {
        let value = Reg(0);
        let mut code = function(
            vec![
                I::IterNext {
                    iter: phera_bytecode::IterId(0),
                    value,
                    end: Target(3),
                },
                I::Clear { reg: value },
                I::ReturnNull,
                I::Clear { reg: value },
                I::ReturnNull,
            ],
            1,
        );
        elide(&mut code, &[], &[], &[]);
        assert_eq!(code.instructions.len(), 4);
        assert_eq!(code.instructions[1], I::Clear { reg: value });
    }

    #[test]
    fn testing_a_copied_value_for_null_proves_ownership_on_one_edge() {
        let local = Reg(0);
        let value = Reg(1);
        let mut code = function(
            vec![
                I::Move {
                    dst: value,
                    src: local,
                },
                I::JumpIfNotNull {
                    value,
                    target: Target(4),
                },
                I::Clear { reg: value },
                I::ReturnNull,
                I::Clear { reg: value },
                I::ReturnNull,
            ],
            2,
        );
        code.locals = vec![phera_bytecode::NameId(0)];
        code.dynamic_scope = true;
        elide(&mut code, &[], &[], &[]);
        assert_eq!(code.instructions.len(), 5);
        assert_eq!(code.instructions[3], I::Clear { reg: value });
    }
}
