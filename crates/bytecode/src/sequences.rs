//! Lower forward regions rooted at a namespaced native call. The original
//! bytecode stays intact: another edge can still enter any interior PC.
//! Only simple value loads can be replaced by borrowed operands. The VM
//! checks the actual binding and the scratch window before every call.
use crate::{
    BinaryOp, BuiltinUnary, CastKind, ConstId, Instruction as I, PathId, Reg, SymbolId, TypeMask,
};

/// A call replaces the argument loads, native call and any jump over
/// an inline namespace fallback. The first operand fits in a byte and
/// the other two in signed words. In `registers`, bits 0..=1 mark extra
/// register operands, 2..=4 mark pool indices and 5..=6 mark extra
/// boolean operands. Untagged extras are signed immediate integers.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Register(Reg),
    Constant(ConstId),
    Integer(i32),
    Boolean(bool),
}

impl Call {
    const CONSTANT: u8 = 1 << 2;
    const BOOLEAN: u8 = 1 << 5;

    /// Decode one of the first `count` arguments.
    #[inline]
    pub fn input(&self, index: usize) -> Input {
        if index == 0 {
            return if self.registers & Self::CONSTANT != 0 {
                Input::Constant(ConstId(u32::from(self.source)))
            } else {
                Input::Register(Reg(u16::from(self.source)))
            };
        }
        let extra = index - 1;
        let value = self.integers[extra];
        if self.registers & (1 << extra) != 0 {
            Input::Register(Reg(value as u16))
        } else if self.registers & (Self::CONSTANT << index) != 0 {
            Input::Constant(ConstId(value as u32))
        } else if self.registers & (Self::BOOLEAN << extra) != 0 {
            Input::Boolean(value != 0)
        } else {
            Input::Integer(value)
        }
    }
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

/// The global arm of a namespace guard. Only the null branch has no
/// destination. Every other result must remain available on either edge.
#[derive(Clone, Copy, Debug)]
pub enum Predicate {
    Null(Reg),
    Type {
        src: Reg,
        mask: TypeMask,
        dst: Reg,
    },
    Key {
        key: Reg,
        array: Reg,
        dst: Reg,
    },
    Contains {
        needle: Reg,
        haystack: ConstId,
        strict: bool,
        dst: Reg,
    },
}

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Predicate {
        test: Predicate,
        yes: u16,
        no: u16,
    },
    Unary {
        op: BuiltinUnary,
        dst: Reg,
        src: Reg,
        next: u16,
    },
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
                Op::Predicate { yes, no, .. } => {
                    reach(yes.into());
                    reach(no.into());
                }
                Op::Unary { next, .. } => reach(next.into()),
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
            let arm = code.get(pc + 1..call.index())?;
            if let Some(op) = guarded_scalar(code, pc, arm) {
                return Some(op);
            }
            let end = arm
                .iter()
                .take(4)
                .position(|op| matches!(op, I::CallNativeDirect { .. }))?;
            let next = guard_resume(code, pc, arm, end + 1)?;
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
                .take_while(|i| {
                    matches!(
                        i,
                        I::Move { .. }
                            | I::LoadInt { .. }
                            | I::LoadConst { .. }
                            | I::LoadBool { .. }
                    )
                })
                .count();
            let end = pc + n + 1;
            Op::Call(lower_call(code.get(pc..end)?, end as u16, false)?)
        }
        I::LoadConst { dst, constant } => {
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

/// A split fallback leaves the hot arm contiguous. For an inline
/// fallback also consume the jump over it, never a backedge.
fn guard_resume(code: &[I], pc: usize, arm: &[I], consumed: usize) -> Option<u16> {
    let fallback = pc + 1 + arm.len();
    match arm.get(consumed..)? {
        [I::Jump { target }] if (fallback..=code.len()).contains(&target.index()) => {
            Some(target.0 as u16)
        }
        [] | [I::Jump { .. }] => None,
        _ => Some((pc + 1 + consumed) as u16),
    }
}

/// Keep the fallback and its continuation bytecode intact. Only the
/// globally bound arm is known to return a boolean at the shared cast.
fn guarded_scalar(code: &[I], pc: usize, arm: &[I]) -> Option<Op> {
    let op = *arm.first()?;
    let next = guard_resume(code, pc, arm, 1)?;
    let (test, dst) = match op {
        I::JumpIfNull { value, target, .. } | I::JumpIfNotNull { value, target, .. } => {
            if target.index() <= pc + 1 || target.index() > code.len() {
                return None;
            }
            let (taken, fallthrough) = (target.0 as u16, next);
            let (yes, no) = if matches!(op, I::JumpIfNull { .. }) {
                (taken, fallthrough)
            } else {
                (fallthrough, taken)
            };
            return Some(Op::Predicate {
                test: Predicate::Null(value),
                yes,
                no,
            });
        }
        I::NamespacedBuiltin {
            op: BuiltinUnary::TypeCheck(mask),
            src,
            dst,
        } => (Predicate::Type { src, mask, dst }, dst),
        I::ArrayKeyExists { key, array, dst } => (Predicate::Key { key, array, dst }, dst),
        I::InLiteralArray {
            needle,
            haystack,
            strict,
            dst,
        } => (
            Predicate::Contains {
                needle,
                haystack,
                strict,
                dst,
            },
            dst,
        ),
        I::NamespacedBuiltin { op, src, dst }
            if matches!(
                op,
                BuiltinUnary::Count
                    | BuiltinUnary::Sizeof
                    | BuiltinUnary::Strlen
                    | BuiltinUnary::StrToLower
            ) =>
        {
            return Some(Op::Unary { op, src, dst, next });
        }
        _ => return None,
    };
    // A cast into a different register has a second observable write.
    let next = usize::from(next);
    let branch = match code.get(next) {
        Some(I::Cast {
            to: CastKind::Bool,
            src,
            dst: out,
        }) if *src == dst && *out == dst => next + 1,
        _ => next,
    };
    let (yes, no) = match code.get(branch) {
        Some(I::JumpIf { condition, target })
            if *condition == dst && target.index() > branch && target.index() <= code.len() =>
        {
            (target.index(), branch + 1)
        }
        Some(I::JumpIfNot { condition, target })
            if *condition == dst && target.index() > branch && target.index() <= code.len() =>
        {
            (branch + 1, target.index())
        }
        _ => (branch, branch),
    };
    Some(Op::Predicate {
        test,
        yes: yes as u16,
        no: no as u16,
    })
}

fn lower_call(path: &[I], next: u16, guarded: bool) -> Option<Call> {
    let [
        loads @ ..,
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
    let scratch = args.index()..args.index() + usize::from(*count);
    if !(1..=3).contains(count) || loads.len() != usize::from(*count) || scratch.end > 256 {
        return None;
    }
    let mut call = Call {
        function: *function,
        integers: [0; 2],
        source: 0,
        registers: 0,
        guarded,
        next,
        base: args.0 as u8,
        dst: dst.0.try_into().ok()?,
        count: *count as u8,
    };
    for (i, load) in loads.iter().enumerate() {
        let (dst, kind, value) = match *load {
            I::Move { dst, src } if src.index() < 256 && !scratch.contains(&src.index()) => {
                (dst, if i == 0 { 0 } else { 1 << (i - 1) }, i32::from(src.0))
            }
            I::LoadConst { dst, constant } => {
                (dst, Call::CONSTANT << i, constant.0.try_into().ok()?)
            }
            I::LoadInt { dst, value } if i != 0 => (dst, 0, value),
            I::LoadBool { dst, value } if i != 0 => {
                (dst, Call::BOOLEAN << (i - 1), i32::from(value))
            }
            _ => return None,
        };
        if dst.index() != args.index() + i {
            return None;
        }
        call.registers |= kind;
        if i == 0 {
            call.source = value.try_into().ok()?;
        } else {
            call.integers[i - 1] = value;
        }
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
        I::LoadConst { dst, constant } if dst == *args => Source::Constant(constant),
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
    fn only_the_bound_arm_skips_the_shared_boolean_cast_and_branch() {
        let mut code = [
            guard(3),
            I::NamespacedBuiltin {
                op: BuiltinUnary::TypeCheck(TypeMask::STRING),
                src: Reg(0),
                dst: Reg(1),
            },
            I::Jump { target: Target(4) },
            I::ReturnNull,
            I::Cast {
                to: CastKind::Bool,
                dst: Reg(1),
                src: Reg(1),
            },
            I::JumpIfNot {
                condition: Reg(1),
                target: Target(7),
            },
            I::Clear { reg: Reg(1) },
            I::ReturnNull,
        ];
        let program = Program::compile(&code);
        assert!(matches!(
            program.at(0),
            Some(Op::Predicate {
                test: Predicate::Type { dst: Reg(1), .. },
                yes: 6,
                no: 7
            })
        ));
        assert!(matches!(program.at(6), Some(Op::Clear(Reg(1)))));
        assert!(program.at(3).is_none());
        assert!(program.at(4).is_none());

        code[4] = I::Cast {
            to: CastKind::Bool,
            dst: Reg(2),
            src: Reg(1),
        };
        assert!(matches!(
            Program::compile(&code).at(0),
            Some(Op::Predicate { yes: 4, no: 4, .. })
        ));
        code[4] = I::JumpIf {
            condition: Reg(1),
            target: Target(0),
        };
        assert!(matches!(
            Program::compile(&code).at(0),
            Some(Op::Predicate { yes: 4, no: 4, .. })
        ));
    }

    #[test]
    fn split_guards_keep_forward_edges_and_exit_before_backedges() {
        let mut code = [
            guard(6),
            I::JumpIfNotNull {
                value: Reg(0),
                target: Target(4),
                quiet: false,
            },
            guard(6),
            I::NamespacedBuiltin {
                op: BuiltinUnary::Count,
                src: Reg(0),
                dst: Reg(1),
            },
            I::Clear { reg: Reg(1) },
            I::ReturnNull,
            I::ReturnNull,
        ];
        let program = Program::compile(&code);
        assert!(matches!(
            program.at(0),
            Some(Op::Predicate {
                test: Predicate::Null(Reg(0)),
                yes: 2,
                no: 4
            })
        ));
        assert!(matches!(program.at(2), Some(Op::Unary { next: 4, .. })));
        assert!(matches!(program.at(4), Some(Op::Clear(Reg(1)))));
        code[1] = I::JumpIfNull {
            value: Reg(0),
            target: Target(1),
            quiet: false,
        };
        assert!(Program::compile(&code).at(0).is_none());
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

    #[test]
    fn guarded_and_nested_calls_preserve_literal_kinds() {
        let code = [
            guard(6),
            I::LoadConst {
                dst: Reg(8),
                constant: ConstId(255),
            },
            I::Move {
                dst: Reg(9),
                src: Reg(1),
            },
            I::LoadInt {
                dst: Reg(10),
                value: i32::MIN,
            },
            call(3),
            I::Jump { target: Target(7) },
            I::ReturnNull,
            I::Move {
                dst: Reg(8),
                src: Reg(2),
            },
            I::LoadConst {
                dst: Reg(9),
                constant: ConstId(i32::MAX as u32),
            },
            I::LoadBool {
                dst: Reg(10),
                value: true,
            },
            call(3),
            I::ReturnNull,
        ];
        let program = Program::compile(&code);
        let Some(Op::Call(first)) = program.at(0) else {
            panic!()
        };
        assert!(first.guarded);
        assert_eq!(first.next, 7);
        assert_eq!(first.input(0), Input::Constant(ConstId(255)));
        assert_eq!(first.input(1), Input::Register(Reg(1)));
        assert_eq!(first.input(2), Input::Integer(i32::MIN));
        let Some(Op::Call(second)) = program.at(7) else {
            panic!()
        };
        assert!(!second.guarded);
        assert_eq!(second.next, 11);
        assert_eq!(second.input(0), Input::Register(Reg(2)));
        assert_eq!(second.input(1), Input::Constant(ConstId(i32::MAX as u32)));
        assert_eq!(second.input(2), Input::Boolean(true));
    }

    #[test]
    fn reject_wide_indices_gaps_and_reads_of_skipped_writes() {
        let load = |dst, index| I::LoadConst {
            dst: Reg(dst),
            constant: ConstId(index),
        };
        let mut path = [load(8, 0), load(9, 1), call(2)];
        assert!(lower_call(&path, 3, true).is_some());
        for invalid in [
            load(10, 0),
            load(9, i32::MAX as u32 + 1),
            I::Move {
                dst: Reg(9),
                src: Reg(8),
            },
            I::Move {
                dst: Reg(9),
                src: Reg(256),
            },
        ] {
            path[1] = invalid;
            assert!(lower_call(&path, 3, true).is_none());
        }
        path[1] = load(9, 1);
        path[0] = load(8, 256);
        assert!(lower_call(&path, 3, true).is_none());
    }
}
