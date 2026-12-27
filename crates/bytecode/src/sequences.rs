//! Lower forward regions rooted at a namespaced native call. The original
//! bytecode stays intact: another edge can still enter any interior PC.
//! Only simple value loads can be replaced by borrowed operands. The VM
//! checks the actual binding and the scratch window before every call.
use crate::{BinaryOp, ConstId, Instruction as I, PathId, Reg, SymbolId};

/// A call replaces the argument loads, native call and any jump over
/// an inline namespace fallback. The low two bits
/// of `registers` distinguish register indices from signed immediates.
#[derive(Clone, Copy, Debug)]
pub struct Call {
    pub function: SymbolId,
    pub integers: [i32; 2],
    pub next: u16,
    pub source: u8,
    pub base: u8,
    pub dst: u8,
    pub count: u8,
    pub registers: u8,
    pub guarded: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Source {
    Constant(ConstId),
    Register(u8),
}

/// Two borrowed string inputs and a local passed by reference.
#[derive(Clone, Copy, Debug)]
pub struct OutputCall {
    pub first: Source,
    pub second: u8,
    pub path: PathId,
    pub function: SymbolId,
    pub base: u8,
    pub dst: u8,
    pub next: u16,
}

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Call(Call),
    Output(OutputCall),
    /// Load a constant and test identity in one operation. Keep the write
    /// because the other successor may still read the scratch register.
    LiteralBranch {
        dst: Reg,
        lhs: Reg,
        constant: ConstId,
        target: u16,
        same: bool,
    },
    Branch {
        condition: Reg,
        target: u16,
        when: bool,
    },
    Compare {
        lhs: Reg,
        rhs: Reg,
        op: BinaryOp,
        target: u16,
        when: bool,
    },
    CompareInt {
        lhs: Reg,
        rhs: i32,
        op: BinaryOp,
        target: u16,
        when: bool,
    },
    Take {
        local: Reg,
        src: Reg,
    },
    SetInt {
        dst: Reg,
        local: Reg,
        value: i32,
    },
    Clear(Reg),
    Jump(u16),
}

const _: () = assert!(size_of::<Op>() <= 24);

#[derive(Default)]
pub struct Program {
    // Zero denotes a side exit. Index only functions with a matching call.
    entries: Box<[u16]>,
    ops: Box<[Op]>,
}

impl Program {
    #[inline]
    pub fn at(&self, pc: usize) -> Option<&Op> {
        let index = *self.entries.get(pc)?;
        self.ops.get(usize::from(index).wrapping_sub(1))
    }

    pub(crate) fn compile(code: &[I]) -> Self {
        Self::compile_with(code, &[])
    }

    fn compile_with(code: &[I], linked: &[(usize, OutputCall, [Reg; 2])]) -> Self {
        let mut sites = linked.iter().peekable();
        // Leave very large functions to the original 32-bit instruction stream.
        if code.len() >= u16::MAX as usize {
            return Self::default();
        }
        let mut entries = Vec::new();
        let mut ops = Vec::new();
        const REACHED: u16 = u16::MAX;
        for (pc, ins) in code.iter().enumerate() {
            let reached = entries.get(pc) == Some(&REACHED);
            let op = if reached || matches!(ins, I::GuardBuiltin { .. }) {
                if reached {
                    entries[pc] = 0;
                }
                if sites.peek().is_some_and(|s| s.0 == pc) {
                    Some(Op::Output(sites.next().unwrap().1))
                } else {
                    lower(code, pc)
                }
            } else {
                None
            };
            let Some(op) = op else { continue };
            if entries.is_empty() {
                entries.resize(code.len(), 0);
            }
            ops.push(op);
            entries[pc] = ops.len() as u16;
            let mut reach = |next: usize| {
                if let Some(slot) = entries.get_mut(next) {
                    *slot = REACHED;
                }
            };
            match op {
                Op::Call(call) => reach(call.next.into()),
                Op::Output(call) => reach(call.next.into()),
                Op::Jump(target) => reach(target.into()),
                Op::LiteralBranch { target, .. } => {
                    reach(pc + 2);
                    reach(target.into());
                }
                Op::Branch { target, .. }
                | Op::Compare { target, .. }
                | Op::CompareInt { target, .. } => {
                    reach(pc + 1);
                    reach(target.into());
                }
                Op::SetInt { .. } => reach(pc + 2),
                Op::Take { .. } | Op::Clear(_) => reach(pc + 1),
            }
        }
        // The extra PCs are private to the plan. No bytecode edge can
        // enter them. All three steps are infallible in the lean loop,
        // so a side exit can only return an original instruction offset.
        if !linked.is_empty() {
            entries.push(0); // Keep the one-past-end position a side exit.
            for &(pc, call, [a, b]) in linked {
                let Op::Output(site) = &mut ops[usize::from(entries[pc]) - 1] else {
                    unreachable!()
                };
                site.next = entries.len() as u16;
                for op in [Op::Clear(a), Op::Clear(b), Op::Jump(call.next)] {
                    ops.push(op);
                    entries.push(ops.len() as u16);
                }
            }
        }
        Self {
            entries: entries.into(),
            ops: ops.into(),
        }
    }
}

fn lower(code: &[I], pc: usize) -> Option<Op> {
    use BinaryOp::{Identical, NotIdentical};
    // Backedges stay in Machine::run for work accounting and cooperative yields.
    let forward = |target: crate::Target| {
        (target.index() > pc && target.index() <= code.len()).then_some(target.0 as u16)
    };
    let ins = code[pc];
    Some(match ins {
        I::GuardBuiltin { call, .. } => {
            // The namespace fallback may have moved to the end of the
            // function. In that case the hot arm falls through directly
            // after the call. Fold a jump only when it skips an inline arm.
            let arm = code.get(pc + 1..call.index())?;
            let end = arm
                .iter()
                .take(4)
                .position(|op| matches!(op, I::CallNativeDirect { .. }))?;
            let next = match &arm[end + 1..] {
                [I::Jump { target }] if target.index() >= call.index() => forward(*target)?,
                [I::Jump { .. }] | [] => return None,
                _ => (pc + 2 + end) as u16,
            };
            let path = &arm[..=end];
            if let Some(call) = lower_output(path, next) {
                Op::Output(call)
            } else {
                Op::Call(lower_call(path, next, true)?)
            }
        }
        // A nested expression can end in an unguarded direct call after
        // evaluating its last argument in another compiled region.
        I::Move { .. } => {
            let n = code[pc..]
                .iter()
                .take(3)
                .take_while(|i| matches!(i, I::Move { .. } | I::LoadInt { .. }))
                .count();
            let end = pc + n + 1;
            Op::Call(lower_call(code.get(pc..end)?, end as u16, false)?)
        }
        I::LoadConst { dst, constant, .. } => {
            let branch = *code.get(pc + 1)?;
            let (I::BinaryBranch {
                op: op @ (Identical | NotIdentical),
                lhs,
                rhs,
                target,
            }
            | I::BinaryBranchIf {
                op: op @ (Identical | NotIdentical),
                lhs,
                rhs,
                target,
            }) = branch
            else {
                return None;
            };
            if dst != rhs || lhs == dst || target.index() <= pc + 1 {
                return None;
            }
            Op::LiteralBranch {
                dst,
                lhs,
                constant,
                target: forward(target)?,
                same: (op == Identical) == matches!(branch, I::BinaryBranchIf { .. }),
            }
        }
        I::JumpIf { condition, target } | I::JumpIfNot { condition, target } => Op::Branch {
            condition,
            target: forward(target)?,
            when: matches!(ins, I::JumpIf { .. }),
        },
        I::BinaryBranch {
            op,
            lhs,
            rhs,
            target,
        }
        | I::BinaryBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => Op::Compare {
            lhs,
            rhs,
            op,
            target: forward(target)?,
            when: matches!(ins, I::BinaryBranchIf { .. }),
        },
        I::BinaryIntBranch {
            op,
            lhs,
            rhs,
            target,
        }
        | I::BinaryIntBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => Op::CompareInt {
            lhs,
            rhs,
            op,
            target: forward(target)?,
            when: matches!(ins, I::BinaryIntBranchIf { .. }),
        },
        I::AssignTake { local, src } => Op::Take { local, src },
        I::LoadInt { dst, value } => {
            let I::Assign { local, src } = *code.get(pc + 1)? else {
                return None;
            };
            if src != dst || local == dst {
                return None;
            }
            Op::SetInt { dst, local, value }
        }
        I::Clear { reg } => Op::Clear(reg),
        I::Jump { target } => Op::Jump(forward(target)?),
        _ => return None,
    })
}

fn lower_call(path: &[I], next: u16, guarded: bool) -> Option<Call> {
    let [
        I::Move { dst: first, src },
        rest @ ..,
        I::CallNativeDirect {
            function,
            args,
            count,
            dst,
            ..
        },
    ] = path
    else {
        return None;
    };
    if first != args
        || rest.len() > 2
        || rest.len() + 1 != usize::from(*count)
        || args.index() + usize::from(*count) > 256
    {
        return None;
    }
    let mut call = Call {
        function: *function,
        integers: [0; 2],
        next,
        source: src.0.try_into().ok()?,
        base: args.0 as u8,
        dst: dst.0.try_into().ok()?,
        count: *count as u8,
        registers: 0,
        guarded,
    };
    for (i, load) in rest.iter().enumerate() {
        let expected = args.index() + 1 + i;
        call.integers[i] = match *load {
            I::LoadInt { dst, value } if dst.index() == expected => value,
            I::Move { dst, src } if dst.index() == expected && src.index() < 256 => {
                call.registers |= 1 << i;
                i32::from(src.0)
            }
            _ => return None,
        };
    }
    Some(call)
}

fn lower_output(path: &[I], next: u16) -> Option<OutputCall> {
    let [
        first,
        I::Move { dst: second, src },
        I::MakeReference { dst: output, path },
        I::CallNativeDirect {
            function,
            args,
            count: 3,
            dst,
            ..
        },
    ] = path
    else {
        return None;
    };
    let base = args.index();
    if base + 3 > 256 || second.index() != base + 1 || output.index() != base + 2 {
        return None;
    }
    // A later argument must never depend on an earlier skipped write.
    let scratch = base..base + 3;
    if scratch.contains(&src.index()) {
        return None;
    }
    let first = match *first {
        I::LoadConst { dst, constant, .. } if dst == *args => Source::Constant(constant),
        I::Move { dst, src } if dst == *args && !scratch.contains(&src.index()) => {
            Source::Register(src.0.try_into().ok()?)
        }
        _ => return None,
    };
    Some(OutputCall {
        first,
        second: src.0.try_into().ok()?,
        path: *path,
        function: *function,
        base: base as u8,
        dst: dst.0.try_into().ok()?,
        next,
    })
}

/// A constant expression passed to a native call. The resolver must prove
/// that neither temporary is read on a successful return and that the
/// output path is a separate local before publishing the replacement.
pub struct StringArgument {
    pub prefix: ConstId,
    pub class: SymbolId,
    pub name: crate::NameId,
    pub suffix: ConstId,
    pub scratch: [Reg; 2],
    pub call: OutputCall,
}

impl crate::Code {
    /// Specialize only this owner's plan. The original instructions,
    /// including the namespace fallback, remain available on every miss.
    pub fn link_string_arguments(
        &mut self,
        mut resolve: impl FnMut(&StringArgument) -> Option<ConstId>,
    ) {
        if self.len() >= u16::MAX as usize {
            return;
        }
        let mut linked = Vec::new();
        for (pc, ins) in self.iter().enumerate() {
            let I::GuardBuiltin { call, .. } = *ins else {
                continue;
            };
            if self.len() + 1 + (linked.len() + 1) * 3 >= u16::MAX as usize {
                break;
            }
            let Some(arm) = self.get(pc + 1..call.index()) else {
                continue;
            };
            let [path @ .., I::Jump { target }] = arm else {
                continue;
            };
            if path.len() != 9 || target.index() < call.index() || target.index() >= self.len() {
                continue;
            }
            let Some(mut arg) = joined_output(path, target.0 as u16) else {
                continue;
            };
            if let Some(id) = resolve(&arg) {
                arg.call.first = Source::Constant(id);
                linked.push((pc, arg.call, arg.scratch));
            }
        }
        if !linked.is_empty() {
            self.set_sequences(Program::compile_with(self, &linked));
        }
    }
}

fn joined_output(path: &[I], next: u16) -> Option<StringArgument> {
    let [
        I::LoadConst {
            dst,
            constant: prefix,
            ..
        },
        I::FetchNamedClassConstant {
            dst: temporary,
            class,
            name,
        },
        I::Binary {
            op: BinaryOp::Concat,
            dst: d1,
            lhs: a1,
            rhs: b1,
        },
        I::LoadConst {
            dst: tail,
            constant: suffix,
            ..
        },
        I::Binary {
            op: BinaryOp::Concat,
            dst: d2,
            lhs: a2,
            rhs: b2,
        },
        args @ ..,
    ] = path
    else {
        return None;
    };
    if dst == temporary
        || [d1, a1, d2, a2].iter().any(|&r| r != dst)
        || [b1, tail, b2].iter().any(|&r| r != temporary)
        || temporary.index() >= 256
    {
        return None;
    }
    let call = lower_output(args, next)?;
    if !matches!(call.first, Source::Register(r) if usize::from(r) == dst.index()) {
        return None;
    }

    let scratch = [*dst, *temporary];
    if scratch.iter().any(|r| {
        r.index() == usize::from(call.second)
            || r.index() == usize::from(call.dst)
            || (usize::from(call.base)..usize::from(call.base) + 3).contains(&r.index())
    }) {
        return None;
    }
    Some(StringArgument {
        prefix: *prefix,
        class: *class,
        name: *name,
        suffix: *suffix,
        scratch,
        call,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CallResult, Target};

    fn guard(fallback: u32) -> I {
        I::GuardBuiltin {
            function: SymbolId(0),
            call: Target(fallback),
        }
    }

    fn call(count: u16) -> I {
        I::CallNativeDirect {
            function: SymbolId(1),
            args: Reg(8),
            count,
            dst: Reg(2),
            result: CallResult::Used,
        }
    }

    #[test]
    fn both_guard_layouts_resume_at_the_next_live_instruction() {
        let load = I::Move {
            dst: Reg(8),
            src: Reg(1),
        };
        let clear = I::Clear { reg: Reg(2) };
        let split =
            Program::compile(&[guard(5), load, call(1), clear, I::ReturnNull, I::ReturnNull]);
        assert!(matches!(split.at(0), Some(Op::Call(Call { next: 3, .. }))));
        assert!(matches!(split.at(3), Some(Op::Clear(Reg(2)))));
        let inline = Program::compile(&[
            guard(4),
            load,
            call(1),
            I::Jump { target: Target(5) },
            I::ReturnNull,
            clear,
        ]);
        assert!(matches!(inline.at(0), Some(Op::Call(Call { next: 5, .. }))));
        assert!(inline.at(3).is_none());
        assert!(inline.at(4).is_none());
        assert!(matches!(inline.at(5), Some(Op::Clear(Reg(2)))));
    }

    #[test]
    fn output_requires_independent_sources_and_contiguous_temporaries() {
        let mut code = [
            guard(6),
            I::LoadConst {
                dst: Reg(8),
                constant: ConstId(1),
                once: false,
            },
            I::Move {
                dst: Reg(9),
                src: Reg(4),
            },
            I::MakeReference {
                dst: Reg(10),
                path: PathId(7),
            },
            call(3),
            I::ReturnNull,
            I::ReturnNull,
        ];
        assert!(matches!(
            Program::compile(&code).at(0),
            Some(Op::Output(OutputCall {
                first: Source::Constant(ConstId(1)),
                next: 5,
                path: PathId(7),
                ..
            }))
        ));
        code[1] = I::Move {
            dst: Reg(8),
            src: Reg(3),
        };
        assert!(matches!(
            Program::compile(&code).at(0),
            Some(Op::Output(OutputCall {
                first: Source::Register(3),
                ..
            }))
        ));
        for src in [8, 9, 10, 256] {
            code[2] = I::Move {
                dst: Reg(9),
                src: Reg(src),
            };
            assert!(Program::compile(&code).at(0).is_none());
        }
        code[2] = I::Move {
            dst: Reg(9),
            src: Reg(4),
        };
        code[3] = I::MakeReference {
            dst: Reg(11),
            path: PathId(7),
        };
        assert!(Program::compile(&code).at(0).is_none());
    }
}
