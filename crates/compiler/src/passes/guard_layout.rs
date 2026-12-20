//! Keep the global built-in path contiguous in functions with loops.
//!
//! The emitter needs both arms together while it tracks temporaries. Once
//! register allocation, direct destinations and clears are final, move the
//! general call after the last return. The jump over that call becomes its
//! jump back to the continuation. There is still one guard per site, before
//! argument evaluation, and no new instructions or runtime metadata.

use super::optimize::{target, target_mut};
use phera_bytecode::{Function, Instruction as I, Target};
use std::ops::Range;

pub(super) fn split(function: &mut Function) {
    let code = &function.instructions;
    // A cold return edge looks like a backedge to the tiering machinery.
    // Keep straight-line functions free of those edges.
    if function.is_generator
        || !matches!(code.last(), Some(I::ReturnNull | I::Return { .. }))
        || !code
            .iter()
            .enumerate()
            .any(|(pc, op)| target(op).is_some_and(|to| to.index() <= pc))
    {
        return;
    }
    let mut blocks = Vec::new();
    let mut hot_len = code.len();
    for (pc, op) in code.iter().enumerate() {
        let I::GuardBuiltin {
            function: symbol,
            call,
        } = *op
        else {
            continue;
        };
        let start = call.index();
        if start <= pc + 2
            || !matches!(code.get(start), Some(I::InitCall { function }) if *function == symbol)
        {
            continue;
        }
        let I::Jump { target: after } = code[start - 1] else {
            continue;
        };
        let block = start - 1..after.index();
        if after.index() >= code.len()
            || after.index() <= start
            || !simple_call(&code[start + 1..after.index()])
            || function.handlers.iter().any(|h| {
                h.start.index() < block.end && block.start < h.end.index()
                    || [h.catch, h.finally]
                        .into_iter()
                        .flatten()
                        .any(|t| block.contains(&t.index()))
            })
        {
            continue;
        }
        hot_len -= block.len();
        blocks.push(block);
    }
    if !blocks.is_empty() {
        relocate(function, &mut blocks, hot_len);
    }
}

// A nested guard can precede its parent's fallback, so discover blocks in
// bytecode order below. Only move a single call with no control flow or
// implicit return sites. The slow arm can still own the final assignment.
fn simple_call(body: &[I]) -> bool {
    let mut called = false;
    for op in body {
        match op {
            I::SendLocal { .. }
            | I::SendConst { .. }
            | I::SendValue { .. }
            | I::SendTake { .. }
            | I::LoadConst { .. }
            | I::LoadInt { .. }
            | I::LoadNull { .. }
            | I::LoadBool { .. }
            | I::Move { .. }
                if !called => {}
            I::Call { .. } if !called => called = true,
            I::Clear { .. } | I::ClearSet { .. } => {}
            I::AssignTake { .. } if called => {}
            _ => return false,
        }
    }
    called
}

fn relocate(function: &mut Function, blocks: &mut [Range<usize>], hot_len: usize) {
    blocks.sort_unstable_by_key(|b| b.start);
    let len = function.instructions.len();
    let mut offsets = vec![0u32; len + 1];
    let mut code = Vec::with_capacity(len);
    let mut lines = Vec::with_capacity(len);
    let mut append = |pc: usize| {
        offsets[pc] = code.len() as u32;
        code.push(function.instructions[pc]);
        lines.push(function.lines[pc]);
    };
    let mut next = 0;
    for block in blocks.iter() {
        (next..block.start).for_each(&mut append);
        next = block.end;
    }
    (next..len).for_each(&mut append);
    for block in blocks.iter() {
        (block.start + 1..block.end).for_each(&mut append);
        append(block.start);
    }
    // A branch or method return to the old jump must reach the hot
    // continuation directly. A try range ending at the jump ends there too.
    offsets[len] = len as u32;
    for block in blocks.iter().rev() {
        offsets[block.start] = offsets[block.end];
    }
    let remap = |t: &mut Target| t.0 = offsets[t.index()];
    for op in &mut code {
        match op {
            I::IterStart { end, .. } | I::IterStartReference { end, .. } => remap(end),
            _ => {
                if let Some(t) = target_mut(op) {
                    remap(t);
                }
            }
        }
    }
    for h in &mut function.handlers {
        remap(&mut h.start);
        if h.end.index() == len {
            h.end = Target(hot_len as u32);
        } else {
            remap(&mut h.end);
        }
        for t in [&mut h.catch, &mut h.finally].into_iter().flatten() {
            remap(t);
        }
    }
    for site in &mut function.method_sites {
        remap(&mut site.after);
    }
    function.instructions = code.into();
    function.lines = lines;
}
