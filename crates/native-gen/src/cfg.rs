//! Basic-block partitioning for bytecode-to-Rust lowering.
//!
//! Block starts define the exact `resume` entry states in each generated
//! function's state machine. Every control-flow target, exception handler
//! entry, `MethodSite::after`, and instruction immediately following a call,
//! fallible VM step, or unhandled fallback instruction starts a block so
//! execution re-enters compiled Rust immediately at every resume boundary.

use phera_bytecode::{Function, Instruction};

/// One contiguous basic block `[start..end)` of bytecode instructions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BasicBlock {
    pub start: u32,
    pub end: u32,
}

/// Partitions `function.instructions` into sorted, non-overlapping basic blocks.
pub fn partition_blocks(function: &Function) -> Vec<BasicBlock> {
    let insts = &function.instructions;
    let len = insts.len();
    if len == 0 {
        return Vec::new();
    }

    // Bitset of block-start flags (1 bit per instruction).
    let words = len.div_ceil(64);
    let mut starts = vec![0u64; words];
    let mark = |bits: &mut [u64], ip: usize| {
        if ip < len {
            bits[ip / 64] |= 1u64 << (ip % 64);
        }
    };

    mark(&mut starts, 0);

    // Exception handlers: catch and finally entries can be jumped to by unwinding.
    for handler in &function.handlers {
        if let Some(catch) = handler.catch {
            mark(&mut starts, catch.index());
        }
        if let Some(finally) = handler.finally {
            mark(&mut starts, finally.index());
        }
    }

    for (ip, &inst) in insts.iter().enumerate() {
        // Explicit branch/jump targets.
        if let Some(target) = branch_target(function, inst) {
            mark(&mut starts, target);
        }

        // Unconditional terminators and leaving/call/unhandled instructions:
        // mark `ip + 1` as a block start so resume immediately re-enters native code.
        if starts_successor_block(inst) {
            mark(&mut starts, ip + 1);
        }

        // `New`, `InitMethodCall`, `InitCall`, `InitStaticCall`, `StaticCall`,
        // and `InitDynamicCall` may skip an immediately following `Call`
        // (`ip + 2`), and 1-arg backed-enum / lexical-closure fast paths may
        // skip `Send* + Call` (`ip + 3`).
        match inst {
            Instruction::New { .. }
            | Instruction::InitMethodCall { .. }
            | Instruction::InitCall { .. } => {
                mark(&mut starts, ip + 2);
                mark(&mut starts, argument_run_end(insts, ip));
            }
            Instruction::InitStaticCall { .. }
            | Instruction::StaticCall { .. }
            | Instruction::InitDynamicCall { .. } => {
                mark(&mut starts, ip + 2);
                mark(&mut starts, ip + 3);
                mark(&mut starts, argument_run_end(insts, ip));
            }
            _ => {}
        }
    }

    let mut block_starts = Vec::new();
    for (word_idx, &word) in starts.iter().enumerate() {
        let mut w = word;
        while w != 0 {
            let bit = w.trailing_zeros() as usize;
            let ip = word_idx * 64 + bit;
            if ip < len {
                block_starts.push(ip as u32);
            }
            w &= w - 1;
        }
    }

    let mut blocks = Vec::with_capacity(block_starts.len());
    for (i, &start) in block_starts.iter().enumerate() {
        let end = block_starts.get(i + 1).copied().unwrap_or(len as u32);
        blocks.push(BasicBlock { start, end });
    }
    blocks
}

/// Where the VM's step for the instruction at `ip`, which finds a callee,
/// usually stops: it also runs the sends that follow and the loads between
/// them (`Machine::enter_with_sends` in `phera-vm`), up to the first instruction
/// that is neither. At a `Call` that is after it, when the callee was a leaf.
pub fn argument_run_end(insts: &[Instruction], ip: usize) -> usize {
    let mut end = ip + 1;
    while matches!(
        insts.get(end),
        Some(
            Instruction::SendLocal { .. }
                | Instruction::SendValue { .. }
                | Instruction::SendTake { .. }
                | Instruction::SendConst { .. }
                | Instruction::SendPath { .. }
                | Instruction::SendSpread { .. }
                | Instruction::LoadInt { .. }
                | Instruction::LoadConst { .. }
                | Instruction::LoadNull { .. }
                | Instruction::LoadBool { .. }
                | Instruction::Move { .. }
                | Instruction::FetchClassName { .. }
                | Instruction::FetchIndex { .. }
        )
    ) {
        end += 1;
    }
    match insts.get(end) {
        Some(Instruction::Call { .. }) => end + 1,
        _ => end,
    }
}

/// Returns the explicit jump/branch target of `inst`, if any.
pub fn branch_target(function: &Function, inst: Instruction) -> Option<usize> {
    match inst {
        Instruction::Jump { target }
        | Instruction::JumpIf { target, .. }
        | Instruction::JumpIfNot { target, .. }
        | Instruction::JumpIfNull { target, .. }
        | Instruction::JumpIfNotNull { target, .. }
        | Instruction::BinaryBranch { target, .. }
        | Instruction::BinaryBranchIf { target, .. }
        | Instruction::BinaryIntBranch { target, .. }
        | Instruction::BinaryIntBranchIf { target, .. }
        | Instruction::IncLocalJump { target, .. }
        | Instruction::InstanceOfBranch { target, .. }
        | Instruction::InstanceOfBranchIf { target, .. }
        | Instruction::DynamicInstanceOfBranch { target, .. }
        | Instruction::DynamicInstanceOfBranchIf { target, .. }
        | Instruction::FinallyCall { target, .. } => Some(target.index()),
        Instruction::GuardBuiltin { call, .. } => Some(call.index()),
        Instruction::ReceiveDefault { passed, .. } => Some(passed.index()),
        Instruction::BindStatic { initialized, .. } => Some(initialized.index()),
        Instruction::IterStart { end, .. }
        | Instruction::IterStartReference { end, .. }
        | Instruction::IterNext { end, .. }
        | Instruction::IterNextKeyed { end, .. } => Some(end.index()),
        Instruction::CallMethod { site, .. } => function
            .method_sites
            .get(site.index())
            .map(|s| s.after.index()),
        _ => None,
    }
}

/// Whether `ip + 1` after `inst` must be a basic-block start (a valid `resume`
/// target in the generated `match state`).
fn starts_successor_block(inst: Instruction) -> bool {
    match inst {
        // Pure straight-line scalar/value instructions keep the basic block
        // flat so LLVM optimizes across consecutive statements.
        Instruction::Nop
        | Instruction::LoadInt { .. }
        | Instruction::LoadBool { .. }
        | Instruction::LoadNull { .. }
        | Instruction::LoadConst { .. }
        | Instruction::AssignConst { .. }
        | Instruction::Move { .. }
        | Instruction::Assign { .. }
        | Instruction::AssignTake { .. }
        | Instruction::Clear { .. }
        | Instruction::UnsetLocal { .. }
        | Instruction::Binary { .. }
        | Instruction::BinaryInt { .. }
        | Instruction::AssignOp { .. }
        | Instruction::AssignOpTake { .. }
        | Instruction::Unary { .. }
        | Instruction::Cast { .. }
        | Instruction::IncDecLocal { .. }
        | Instruction::NewArray { .. }
        | Instruction::ArrayPush { .. }
        | Instruction::ArraySet { .. }
        | Instruction::ArrayFill { .. }
        | Instruction::AppendLocal { .. }
        | Instruction::ArrayKeyExists { .. }
        | Instruction::BuiltinUnary { .. }
        | Instruction::NamespacedBuiltin { .. }
        | Instruction::FetchIndex { .. }
        | Instruction::FetchThis { .. }
        | Instruction::ThisOrNull { .. }
        | Instruction::FetchClassName { .. }
        | Instruction::FetchClassConstant { .. }
        | Instruction::FetchNamedClassConstant { .. }
        | Instruction::FetchConstant { .. }
        | Instruction::InstanceOf { .. }
        | Instruction::InLiteralArray { .. }
        | Instruction::SendValue { .. }
        | Instruction::SendTake { .. }
        | Instruction::SendLocal { .. }
        | Instruction::SendConst { .. }
        | Instruction::SendPath { .. }
        | Instruction::CheckType { .. }
        | Instruction::IterEnd { .. }
        | Instruction::JumpIf { .. }
        | Instruction::JumpIfNot { .. }
        | Instruction::JumpIfNull { .. }
        | Instruction::JumpIfNotNull { .. }
        | Instruction::BinaryBranch { .. }
        | Instruction::BinaryBranchIf { .. }
        | Instruction::BinaryIntBranch { .. }
        | Instruction::BinaryIntBranchIf { .. }
        | Instruction::InstanceOfBranch { .. }
        | Instruction::InstanceOfBranchIf { .. }
        | Instruction::GuardBuiltin { .. }
        | Instruction::ReceiveDefault { .. }
        | Instruction::IterStart { .. }
        | Instruction::IterNext { .. }
        | Instruction::IterNextKeyed { .. } => false,

        // Unconditional terminators, calls, property/path ops (which may invoke
        // magic `__get`/`__set` frames), object construction, and EVERY
        // unhandled fallback instruction mark `ip + 1` as a resume block start.
        _ => true,
    }
}
