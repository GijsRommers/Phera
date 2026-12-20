//! Prove that a linked native call can discard private string temporaries.
//! Only unconditional writes end a path. An exception can precede a write.
use super::{operand_regs, optimize};
use phera_bytecode::{Function, Instruction as I, Reg};

/// Can execution resume at `start` with `reg` cleared instead of a string?
/// This analysis runs at snapshot creation, after register allocation and
/// formation of method sites. Unknown operations keep the ordinary bytecode.
pub fn string_scratch_dead(f: &Function, start: usize, reg: Reg) -> bool {
    if reg.index() < f.locals.len() || reg.0 >= f.registers || f.dynamic_scope || f.is_generator {
        return false;
    }
    let mut pending = vec![start];
    let mut visited = vec![0u64; f.instructions.len().div_ceil(64)];
    let mut budget = 1024;
    while let Some(mut pc) = pending.pop() {
        while let Some(&op) = f.instructions.get(pc) {
            let bit = 1u64 << (pc % 64);
            let word = &mut visited[pc / 64];
            if *word & bit != 0 {
                break;
            }
            *word |= bit;
            if budget == 0 {
                return false;
            }
            budget -= 1;
            for h in &f.handlers {
                if (h.start.index()..h.end.index()).contains(&pc) && !h.cleanup.contains(&reg) {
                    pending.extend(
                        [h.catch, h.finally]
                            .into_iter()
                            .flatten()
                            .map(|t| t.index()),
                    );
                }
            }
            if let Some(target) = optimize::target(&op) {
                pending.push(target.index());
            }
            match op {
                I::Jump { .. } | I::IncLocalJump { .. } => {
                    if matches!(op, I::IncLocalJump { local, .. } if local == reg) {
                        return false;
                    }
                    break;
                }
                I::FinallyReturn { .. }
                | I::FinallyCall { .. }
                | I::FinallyDiscard { .. }
                | I::Yield { .. }
                | I::YieldFrom { .. } => return false,
                I::AssignTake { local, src } | I::AssignOpTake { local, src, .. } => {
                    if src == reg || local == reg {
                        return false;
                    }
                }
                I::AssignConst { local, .. } => {
                    if local == reg {
                        return false;
                    }
                }
                I::SendTake { src, .. } => {
                    if src == reg {
                        return false;
                    }
                }
                I::CallMethod { site, .. } => {
                    let Some(site) = f.method_sites.get(site.index()) else {
                        return false;
                    };
                    let Some(args) = f.site_arguments.get(site.argument_range()) else {
                        return false;
                    };
                    if site.receiver == reg || args.iter().any(|a| a.register() == reg) {
                        return false;
                    }
                    // A miss falls through to the ordinary call sequence.
                    pending.push(site.after.index());
                }
                _ => {
                    let mut reads = false;
                    if !operand_regs::visit(f, op, |r| reads |= r == reg, |_| {}) || reads {
                        return false;
                    }
                    // A path's hidden scratch write or a conditional write
                    // (e.g. IterNext) need not happen on all successors.
                    match op {
                        I::Return { .. } | I::ReturnNull | I::Throw { .. } | I::Exit { .. } => {
                            break;
                        }
                        I::LoadConst { dst, .. }
                        | I::LoadNull { dst }
                        | I::LoadInt { dst, .. }
                        | I::LoadBool { dst, .. }
                        | I::FetchThis { dst }
                        | I::Move { dst, .. }
                        | I::FetchIndex { dst, .. }
                        | I::FetchNamedClassConstant { dst, .. }
                        | I::Binary { dst, .. }
                        | I::BinaryInt { dst, .. }
                        | I::Clear { reg: dst }
                            if dst == reg =>
                        {
                            break;
                        }
                        I::Call {
                            dst,
                            result: phera_bytecode::CallResult::Used,
                        }
                        | I::CallNativeDirect {
                            dst,
                            result: phera_bytecode::CallResult::Used,
                            ..
                        } if dst == reg => break,
                        I::ClearSet { registers } if registers.iter().any(|r| r == reg) => break,
                        _ => {}
                    }
                }
            }
            pc += 1;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use phera_bytecode::{Handler, Target};

    #[test]
    fn both_successors_and_loop_reentry_must_not_read_the_old_value() {
        let reg = Reg(2);
        let mut f = Function {
            registers: 3,
            instructions: vec![
                I::JumpIf {
                    condition: Reg(0),
                    target: Target(3),
                },
                I::LoadNull { dst: reg },
                I::Return { src: reg },
                I::Jump { target: Target(0) },
            ]
            .into(),
            ..Default::default()
        };
        assert!(string_scratch_dead(&f, 0, reg));
        f.instructions[3] = I::Move { dst: reg, src: reg };
        assert!(!string_scratch_dead(&f, 0, reg));
        f.instructions[3] = I::GuardBuiltin {
            function: phera_bytecode::SymbolId(0),
            call: Target(2),
        };
        assert!(!string_scratch_dead(&f, 0, reg));
    }

    #[test]
    fn an_exception_can_precede_the_overwrite() {
        let reg = Reg(2);
        let mut f = Function {
            registers: 3,
            instructions: vec![
                I::Binary {
                    op: phera_bytecode::BinaryOp::Add,
                    dst: reg,
                    lhs: Reg(0),
                    rhs: Reg(1),
                },
                I::ReturnNull,
                I::Return { src: reg },
            ]
            .into(),
            handlers: vec![Handler {
                start: Target(0),
                end: Target(1),
                catch: Some(Target(2)),
                finally: None,
                exception: Reg(1),
                cleanup: vec![],
            }],
            ..Default::default()
        };
        assert!(!string_scratch_dead(&f, 0, reg));
        f.handlers[0].cleanup.push(reg);
        assert!(string_scratch_dead(&f, 0, reg));
        f.dynamic_scope = true;
        assert!(!string_scratch_dead(&f, 0, reg));
    }
}
