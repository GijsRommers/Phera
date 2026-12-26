//! `$next($request)`: call the closure where it is.
//!
//! PHP reads the callee before the arguments, so `$f($f = null)` calls the
//! closure `$f` held first, and the closure lives until the call ends. The
//! compiler keeps both rules by copying the callee to a temporary. A
//! variable that nothing can change before the call returns already keeps
//! them: the copy, the reference it counts and its release then do nothing.

use phera_bytecode::{Function, Instruction as I, Reg};

use super::{
    direct_destinations::plain_locals_except,
    integer_operands::dead_after,
    operand_regs,
    optimize::{BlockBoundaries, compact_nops, target},
};

/// Let each dynamic call read its callee from the variable, when only the
/// arguments run before the call and none of them can write the variable.
/// `by_reference` names the variables a closure captured with `&`.
pub(super) fn rewrite(function: &mut Function, by_reference: &[Reg]) {
    let copies: Vec<usize> = function
        .instructions
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| {
            matches!(pair, [I::Move { dst, .. }, I::InitDynamicCall { callee }] if dst == callee)
        })
        .map(|(index, _)| index)
        .collect();
    if copies.is_empty() {
        return;
    }
    let Some(plain) = plain_locals_except(function, by_reference.iter().copied()) else {
        return;
    };
    let entries = BlockBoundaries::new(function);
    let locals = function.locals.len();
    let mut changed = false;
    for copy in copies {
        let I::Move { dst, src } = function.instructions[copy] else {
            continue;
        };
        let init = copy + 1;
        // `($a ?: $f)()` reaches the call with either value in `dst`.
        if dst.index() < locals
            || src.index() >= locals
            || !plain.contains(src)
            || entries.contains(init)
            || function.lines.get(copy) != function.lines.get(init)
        {
            continue;
        }
        let Some(call) = untouched_until_call(function, init, src, dst) else {
            continue;
        };
        if !dead_after(function, call, dst) {
            continue;
        }
        function.instructions[copy] = I::Nop;
        function.instructions[init] = I::InitDynamicCall { callee: src };
        changed = true;
    }
    if changed {
        compact_nops(function);
    }
}

/// The instruction that makes the call `init` prepares, if no argument
/// writes `local`, uses `temporary` or leaves the call.
fn untouched_until_call(
    function: &Function,
    init: usize,
    local: Reg,
    temporary: Reg,
) -> Option<usize> {
    let mut depth = 0usize;
    let mut last_target = init;
    for (index, instruction) in function.instructions.iter().enumerate().skip(init + 1) {
        if let Some(target) = target(instruction) {
            if target.index() <= init {
                return None;
            }
            last_target = last_target.max(target.index());
        }
        match instruction {
            I::Call { .. } | I::MakeCallable { .. } if depth == 0 => {
                return (last_target <= index).then_some(index);
            }
            I::Call { .. } | I::MakeCallable { .. } => depth -= 1,
            I::InitCall { .. }
            | I::InitDynamicCall { .. }
            | I::InitUserCallback { .. }
            | I::InitMethodCall { .. }
            | I::InitStaticCall { .. }
            | I::DynamicMethodCall { .. }
            | I::StaticCall { .. }
            | I::New { .. }
            | I::NewDynamic { .. } => depth += 1,
            _ => {}
        }
        let (mut used, mut written) = (false, false);
        let known = operand_regs::visit(
            function,
            *instruction,
            |read| used |= read == temporary,
            |write| written |= write == local,
        );
        if !known || used || written {
            return None;
        }
    }
    None
}
