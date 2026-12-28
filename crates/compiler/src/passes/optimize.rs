//! Remove scalar temporary clears and dead statement results within basic blocks.
//!
//! Heap values must still be cleared promptly for copy-on-write. Facts are reset
//! at every control-flow boundary, so no branch-dependent type is assumed.
//!
//! Input is emitted bytecode with valid register and target indices. Output
//! retains evaluation order and remaps all targets after removed instructions.
//! For example, LoadInt followed by Binary can become BinaryInt when the
//! literal temporary is proven dead; scalar-only Clear instructions disappear.

use phera_bytecode::{BinaryOp, Function, Instruction, PathBase, Reg, Target};

use crate::passes::integer_operands::fuse_integer_operands;

/// Offsets where a rewrite cannot assume the previous instruction ran.
/// Keep the first 64 positions inline. The extra position at the end of
/// the instruction stream can be the exclusive end of a handler.
pub(super) struct BlockBoundaries {
    first: u64,
    rest: Vec<u64>,
}

impl BlockBoundaries {
    /// Only explicit instruction targets, before introducing method sites.
    pub(super) fn jumps(function: &Function) -> Self {
        let mut boundaries = Self {
            first: 0,
            rest: vec![0; function.instructions.len() / 64],
        };
        for edge in function.instructions.iter().filter_map(target) {
            boundaries.insert(edge);
        }
        boundaries
    }

    /// The takes pass considers jumps and exception entries. A method
    /// return is allowed to land on the receiver cleanup it absorbs.
    pub(super) fn entries(function: &Function) -> Self {
        let mut boundaries = Self::jumps(function);
        for handler in &function.handlers {
            for edge in [handler.catch, handler.finally].into_iter().flatten() {
                boundaries.insert(edge);
            }
        }
        boundaries
    }

    pub(super) fn new(function: &Function) -> Self {
        let mut boundaries = Self::entries(function);
        for handler in &function.handlers {
            boundaries.insert(handler.start);
            boundaries.insert(handler.end);
        }
        for site in &function.method_sites {
            boundaries.insert(site.after);
        }
        boundaries
    }

    fn insert(&mut self, edge: Target) {
        let index = edge.index();
        let mask = 1u64 << (index % 64);
        if index < 64 {
            self.first |= mask;
        } else {
            self.rest[index / 64 - 1] |= mask;
        }
    }

    pub(super) fn contains(&self, index: usize) -> bool {
        let word = if index < 64 {
            self.first
        } else {
            self.rest[index / 64 - 1]
        };
        word & (1u64 << (index % 64)) != 0
    }
}

/// Optimize operands in place while retaining source locations and valid branch targets.
pub(crate) fn optimize(function: &mut Function) {
    let has_handlers = !function.handlers.is_empty();
    let mut boundaries = BlockBoundaries::new(function);
    let mut facts = vec![Fact::Unknown; function.registers as usize];
    let mut removed = false;
    for index in 0..function.instructions.len() {
        let instruction = function.instructions[index];
        if boundaries.contains(index) {
            facts.fill(Fact::Unknown);
        }
        let remove = match instruction {
            Instruction::Nop => true,
            // A private boolean is unchanged even when a later instruction
            // reads it. At a join a namespace fallback can return any type.
            Instruction::Cast { to: phera_bytecode::CastKind::Bool, dst, src } => {
                dst == src
                    && dst.index() >= function.locals.len()
                    && index > 0
                    && !boundaries.contains(index)
                    && boolean_result(function.instructions[index - 1]) == Some(src)
            }
            // A named local is never a temporary to drop early. In functions
            // with exception handlers, only drop clears of proven scalar
            // temporaries so handler cleanups never see stale heap refs.
            Instruction::Clear { reg } => {
                reg.index() >= function.locals.len()
                    && if has_handlers {
                        fact(&facts, reg) == Fact::Scalar
                    } else {
                        fact(&facts, reg) != Fact::Unknown
                    }
            }
            // The read of a variable may report that it does not exist.
            Instruction::Move { dst, src } => {
                !has_handlers
                    && src.index() >= function.locals.len()
                    && function
                        .instructions
                        .iter()
                        .skip(index + 1)
                        .take_while(|instruction| matches!(instruction, Instruction::Clear { .. }))
                        .any(|instruction| {
                            matches!(instruction, Instruction::Clear { reg } if *reg == dst)
                        })
            }
            _ => false,
        };
        update_facts(function, &mut facts, instruction);
        if remove {
            function.instructions[index] = Instruction::Nop;
            removed = true;
        }
    }
    // Only compaction moves targets. The operand passes leave Nops and
    // preserve the destination of every branch they fuse.
    if removed {
        compact_nops(function);
        boundaries = BlockBoundaries::new(function);
    }
    fuse_integer_operands(function, &boundaries);
    crate::passes::direct_operands::optimize(function, &boundaries);
    crate::passes::direct_operands::fold_operand_copies(function, &boundaries);
    crate::passes::integer_operands::fuse_integer_branches(function, &boundaries);
    crate::passes::direct_operands::specialize_appends(function);
    crate::passes::direct_operands::specialize_indexes(function);
    crate::passes::direct_operands::specialize_properties(function);
    crate::passes::integer_operands::fuse_inc_local_jump(function, &boundaries);
    compact_nops(function);
}

fn boolean_result(instruction: Instruction) -> Option<Reg> {
    use phera_bytecode::BuiltinUnary as B;
    match instruction {
        Instruction::BuiltinUnary {
            op: B::TypeCheck(_) | B::IsResource | B::Defined,
            dst,
            ..
        }
        | Instruction::ArrayKeyExists { dst, .. }
        | Instruction::InLiteralArray { dst, .. }
        | Instruction::IssetLocal { dst, .. }
        | Instruction::IssetPath { dst, .. } => Some(dst),
        _ => None,
    }
}

/// Read the target of a control-flow instruction when it has one.
pub(crate) fn target(instruction: &Instruction) -> Option<Target> {
    let mut instruction = *instruction;
    target_mut(&mut instruction).copied()
}

/// Expose the target operand for offset remapping after instruction removal.
pub(crate) fn target_mut(instruction: &mut Instruction) -> Option<&mut Target> {
    match instruction {
        Instruction::BinaryIntBranch { target, .. }
        | Instruction::BinaryIntBranchIf { target, .. }
        | Instruction::BinaryBranch { target, .. }
        | Instruction::BinaryBranchIf { target, .. }
        | Instruction::InstanceOfBranch { target, .. }
        | Instruction::InstanceOfBranchIf { target, .. }
        | Instruction::DynamicInstanceOfBranch { target, .. }
        | Instruction::DynamicInstanceOfBranchIf { target, .. }
        | Instruction::Jump { target }
        | Instruction::JumpIf { target, .. }
        | Instruction::JumpIfNot { target, .. }
        | Instruction::JumpIfNull { target, .. }
        | Instruction::JumpIfNotNull { target, .. }
        | Instruction::IncLocalJump { target, .. }
        | Instruction::GuardBuiltin { call: target, .. } => Some(target),
        Instruction::ReceiveDefault { passed, .. } => Some(passed),
        Instruction::BindStatic { initialized, .. } => Some(initialized),
        Instruction::FinallyCall { target, .. } => Some(target),
        Instruction::IterNext { end, .. } | Instruction::IterNextKeyed { end, .. } => Some(end),
        _ => None,
    }
}

/// Remap jumps, handlers and method returns together, using the same map
/// from original instruction offsets to their positions after compaction.
pub(crate) fn compact_nops(function: &mut Function) {
    let code = &function.instructions;
    let Some(first) = code.iter().position(|op| matches!(op, Instruction::Nop)) else {
        return;
    };
    // Targets up to and including the first Nop retain their offset.
    let mut offsets = Vec::with_capacity(code.len() - first);
    let mut count = first as u32;
    for instruction in &code[first..] {
        count += u32::from(!matches!(instruction, Instruction::Nop));
        offsets.push(count);
    }
    let remap = |edge: &mut Target| {
        if edge.index() > first && edge.index() <= code.len() {
            edge.0 = offsets[edge.index() - first - 1];
        }
    };
    for site in &mut function.method_sites {
        remap(&mut site.after);
    }
    for handler in &mut function.handlers {
        remap(&mut handler.start);
        remap(&mut handler.end);
        if let Some(edge) = &mut handler.catch {
            remap(edge);
        }
        if let Some(edge) = &mut handler.finally {
            remap(edge);
        }
    }
    let mut instructions = Vec::with_capacity(count as usize);
    let mut lines = Vec::with_capacity(count as usize);
    for (index, mut instruction) in code.iter().copied().enumerate() {
        if matches!(instruction, Instruction::Nop) {
            continue;
        }
        if let Some(edge) = target_mut(&mut instruction) {
            remap(edge);
        }
        instructions.push(instruction);
        lines.push(function.lines.get(index).copied().unwrap_or(1));
    }
    function.instructions = instructions.into();
    function.lines = lines;
}

/// What the pass knows a register holds at a point of a basic block: what
/// makes a `Clear` of it unnecessary, since dropping the value early frees
/// nothing and makes no array or string unique.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fact {
    Unknown,
    /// Nothing, or a value that owns no heap value: null, a boolean, an
    /// integer, a float. (Never an array, so `+` on it is arithmetic.)
    Scalar,
    /// A value the unit's constant table also owns (`LoadConst`): dropping
    /// this copy early leaves an owner, so it changes nothing. It may be an
    /// array.
    Shared,
}

/// The facts after `instruction`.
fn update_facts(function: &Function, facts: &mut [Fact], instruction: Instruction) {
    use Fact::{Scalar, Shared, Unknown};
    match instruction {
        Instruction::LoadInt { dst, .. }
        | Instruction::LoadBool { dst, .. }
        | Instruction::LoadNull { dst } => set_fact(facts, dst, Scalar),
        Instruction::LoadConst { dst, .. } => set_fact(facts, dst, Shared),
        Instruction::BuiltinUnary { op, dst, .. }
        | Instruction::NamespacedBuiltin { op, dst, .. } => {
            facts.fill(Unknown);
            let scalar = !matches!(
                op,
                phera_bytecode::BuiltinUnary::GetType
                    | phera_bytecode::BuiltinUnary::GetClass
                    | phera_bytecode::BuiltinUnary::StrToLower
            );
            set_fact(facts, dst, if scalar { Scalar } else { Unknown });
        }
        Instruction::BuiltinFrame {
            op: phera_bytecode::BuiltinFrame::ArgumentCount,
            dst,
        }
        | Instruction::ArrayKeyExists { dst, .. }
        | Instruction::InLiteralArray { dst, .. } => {
            facts.fill(Unknown);
            set_fact(facts, dst, Scalar);
        }
        Instruction::Move { dst, src } | Instruction::Assign { local: dst, src } => {
            set_fact(facts, dst, fact(facts, src))
        }
        Instruction::Binary { op, dst, lhs, rhs } => {
            let value = arithmetic(op, fact(facts, lhs), fact(facts, rhs));
            set_fact(facts, dst, value)
        }
        Instruction::AssignOp { op, local, src } | Instruction::AssignOpTake { op, local, src } => {
            let value = arithmetic(op, fact(facts, local), fact(facts, src));
            set_fact(facts, local, value);
            if matches!(instruction, Instruction::AssignOpTake { .. }) {
                set_fact(facts, src, Scalar);
            }
        }
        // Cleared, the register holds nothing.
        Instruction::Clear { reg } => set_fact(facts, reg, Scalar),
        // `++` and `--` give a number, null, or for a string a string;
        // never an array or object, which throw instead.
        Instruction::IncDecLocal { dst, local, .. } => {
            forget_written(function, facts, instruction);
            set_fact(facts, local, Unknown);
            set_fact(facts, dst, Scalar);
        }
        Instruction::IncLocalJump { local, .. } => {
            forget_written(function, facts, instruction);
            set_fact(facts, local, Unknown);
        }
        Instruction::IncDecPath { dst, .. } | Instruction::IncDecProp { dst, .. } => {
            forget_written(function, facts, instruction);
            set_fact(facts, dst, Scalar);
        }
        _ => forget_written(function, facts, instruction),
    }
}

/// What a binary operator gives: a scalar, unless it is `.` (a new
/// string) or `+` of two operands that may both be arrays (a union).
fn arithmetic(operator: BinaryOp, left: Fact, right: Fact) -> Fact {
    if operator != BinaryOp::Concat
        && (operator != BinaryOp::Add || left == Fact::Scalar || right == Fact::Scalar)
    {
        Fact::Scalar
    } else {
        Fact::Unknown
    }
}

/// Forgets what an instruction the pass does not model may have changed:
/// every named local (references, callbacks and dynamic scope reach
/// them), and every temporary the instruction may write. For an
/// instruction that walks a path, those are its destination, the path's
/// root (written in place) and scratch register (which the VM fills while
/// it walks the path), and the source a reference is bound to; the keys
/// are only read. For any other, every temporary that
/// `object_liveness::effect` does not call unrelated.
fn forget_written(function: &Function, facts: &mut [Fact], instruction: Instruction) {
    use crate::passes::object_liveness::{RegisterEffect, effect};
    let locals = function.locals.len();
    let path_writes = path_writes(function, instruction);
    for (index, slot) in facts.iter_mut().enumerate() {
        if *slot == Fact::Unknown {
            continue;
        }
        let kept = index >= locals
            && u16::try_from(index).is_ok_and(|index| {
                let register = phera_bytecode::Reg(index);
                match &path_writes {
                    Some(written) => !written.contains(&Some(register)),
                    None => matches!(
                        effect(function, instruction, register),
                        RegisterEffect::Unrelated
                    ),
                }
            });
        if !kept {
            *slot = Fact::Unknown;
        }
    }
}

/// The registers an instruction that walks a path may write (see
/// [`forget_written`]); `None` for any other instruction.
fn path_writes(function: &Function, instruction: Instruction) -> Option<[Option<Reg>; 4]> {
    let (path, destination, bound) = match instruction {
        Instruction::Fetch { dst, path, .. }
        | Instruction::FetchIndex { dst, path, .. }
        | Instruction::FetchProp { dst, path, .. }
        | Instruction::MakeReference { dst, path }
        | Instruction::AssignOpPath { dst, path, .. }
        | Instruction::AssignPathFromLocal { dst, path, .. }
        | Instruction::IncDecPath { dst, path, .. }
        | Instruction::IncDecProp { dst, path, .. } => (path, Some(dst), None),
        Instruction::AssignPath { path, .. }
        | Instruction::AssignProp { path, .. }
        | Instruction::UnsetPath { path } => (path, None, None),
        Instruction::BindReference { path, src } => (path, None, Some(src)),
        _ => return None,
    };
    let base = function.paths.get(path.index())?.base;
    let (root, scratch) = match base {
        PathBase::Register(root) | PathBase::Named(root) => (Some(root), None),
        PathBase::This { scratch }
        | PathBase::StaticProperty { scratch, .. }
        | PathBase::NamedStaticProperty { scratch, .. }
        | PathBase::GlobalNamed { scratch, .. } => (None, Some(scratch)),
        PathBase::Globals => (None, None),
    };
    Some([destination, root, scratch, bound])
}

/// Missing facts are unknown, so they can never justify removing a clear.
fn fact(facts: &[Fact], register: phera_bytecode::Reg) -> Fact {
    facts
        .get(register.index())
        .copied()
        .unwrap_or(Fact::Unknown)
}

/// Record a fact without unchecked indexing.
fn set_fact(facts: &mut [Fact], register: phera_bytecode::Reg, value: Fact) {
    if let Some(slot) = facts.get_mut(register.index()) {
        *slot = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phera_bytecode::{Handler, MethodSite, NameId};

    #[test]
    fn only_an_uninterrupted_boolean_result_loses_its_in_place_cast() {
        use phera_bytecode::{BuiltinUnary, CastKind, Instruction as I, TypeMask};
        let test = I::BuiltinUnary {
            op: BuiltinUnary::TypeCheck(TypeMask::INT),
            dst: Reg(1),
            src: Reg(0),
        };
        let cast = I::Cast {
            to: CastKind::Bool,
            dst: Reg(1),
            src: Reg(1),
        };
        let mut code = Function {
            instructions: vec![I::Nop, test, cast, I::Return { src: Reg(1) }].into(),
            registers: 2,
            lines: vec![1; 4],
            ..Function::default()
        };
        let mut join = code.clone();
        join.instructions[0] = I::JumpIf {
            condition: Reg(0),
            target: Target(2),
        };
        optimize(&mut join);
        assert!(join.instructions.contains(&cast));

        let mut count = code.clone();
        count.instructions[1] = I::BuiltinUnary {
            op: BuiltinUnary::Count,
            dst: Reg(1),
            src: Reg(0),
        };
        optimize(&mut count);
        assert!(count.instructions.contains(&cast));

        optimize(&mut code);
        assert_eq!(&*code.instructions, &[test, I::Return { src: Reg(1) }]);
    }

    #[test]
    fn a_jump_past_a_literal_still_blocks_fusion_after_compaction() {
        let binary = Instruction::Binary {
            op: BinaryOp::Add,
            dst: Reg(0),
            lhs: Reg(0),
            rhs: Reg(1),
        };
        let mut function = Function {
            registers: 2,
            instructions: vec![
                Instruction::LoadInt {
                    dst: Reg(1),
                    value: 5,
                },
                Instruction::Jump { target: Target(4) },
                Instruction::Nop,
                Instruction::LoadInt {
                    dst: Reg(1),
                    value: 6,
                },
                binary,
                Instruction::Return { src: Reg(0) },
            ]
            .into(),
            lines: vec![1, 2, 3, 4, 5, 6],
            ..Function::default()
        };
        optimize(&mut function);
        assert_eq!(
            function.instructions[1],
            Instruction::Jump { target: Target(3) }
        );
        assert_eq!(function.instructions[3], binary);
        assert_eq!(function.lines, [1, 2, 4, 5, 6]);
    }

    #[test]
    fn one_map_preserves_branches_handler_ranges_and_method_returns() {
        let mut function = Function {
            instructions: vec![
                Instruction::Jump { target: Target(2) },
                Instruction::Jump { target: Target(5) },
                Instruction::Nop,
                Instruction::Nop,
                Instruction::Jump { target: Target(1) },
                Instruction::ReturnNull,
                Instruction::Nop,
            ]
            .into(),
            lines: vec![10, 11, 12, 13, 14, 15, 16],
            handlers: vec![Handler {
                start: Target(1),
                end: Target(7),
                catch: Some(Target(3)),
                finally: Some(Target(5)),
                exception: Reg(0),
                cleanup: Vec::new(),
            }],
            method_sites: vec![MethodSite {
                receiver: Reg(0),
                method: NameId(0),
                first_argument: 0,
                arguments: 0,
                after: Target(4),
                receiver_taken: false,
                this: false,
            }],
            ..Function::default()
        };
        compact_nops(&mut function);
        assert_eq!(function.lines, [10, 11, 14, 15]);
        assert_eq!(
            function
                .instructions
                .iter()
                .filter_map(target)
                .collect::<Vec<_>>(),
            [Target(2), Target(3), Target(1)]
        );
        assert_eq!(function.method_sites[0].after, Target(2));
        let handler = &function.handlers[0];
        assert_eq!((handler.start, handler.end), (Target(1), Target(4)));
        assert_eq!(
            (handler.catch, handler.finally),
            (Some(Target(2)), Some(Target(3)))
        );
    }

    #[test]
    fn boundaries_span_words_and_include_the_exclusive_end() {
        let mut instructions = vec![Instruction::Nop; 192];
        instructions[0] = Instruction::Jump { target: Target(63) };
        let function = Function {
            instructions: instructions.into(),
            handlers: vec![Handler {
                start: Target(64),
                end: Target(192),
                catch: Some(Target(127)),
                finally: Some(Target(128)),
                exception: Reg(0),
                cleanup: Vec::new(),
            }],
            method_sites: vec![MethodSite {
                receiver: Reg(0),
                method: NameId(0),
                first_argument: 0,
                arguments: 0,
                after: Target(130),
                receiver_taken: false,
                this: false,
            }],
            ..Function::default()
        };
        let jumps = BlockBoundaries::jumps(&function);
        let entries = BlockBoundaries::entries(&function);
        let boundaries = BlockBoundaries::new(&function);
        for index in 0..=192 {
            assert_eq!(jumps.contains(index), index == 63);
            assert_eq!(entries.contains(index), matches!(index, 63 | 127 | 128));
            assert_eq!(
                boundaries.contains(index),
                matches!(index, 63 | 64 | 127 | 128 | 130 | 192)
            );
        }
    }
}
