//! Fuse straight-line regions. The compact forms retain scratch identities
//! for exact slow paths, including warnings and exceptional exits. No
//! instruction is moved across another, even when both share a source line.
use super::{integer_operands::dead_after_jump, optimize::target};
use phera_bytecode::{
    Instruction as I, WordOpcode as W,
    word_op::{TAKE_B, TAKE_C, WordUnit},
    *,
};

pub fn lower_to_word_ops(f: &Function) -> WordFunction<'_> {
    lower(f, &[], &[])
}

/// Link against a pinned namespace. `builtins` must contain only symbols
/// proven to resolve to their builtin fallback at every site in the epoch.
/// `natives` is the runtime's dense frameless-safe native table, in ID order.
/// Without those proofs use empty slices. A changed epoch requires relinking.
pub fn lower_word_unit<'a>(
    unit: &'a CompiledUnit,
    namespace_epoch: u64,
    natives: &[SymbolId],
    builtins: &[SymbolId],
) -> WordUnit<'a> {
    let mut ids = vec![None; unit.symbols.len()];
    for (id, symbol) in natives.iter().enumerate() {
        ids[symbol.index()] = Some(id as i32);
    }
    let mut sealed = vec![0u64; unit.symbols.len().div_ceil(64)];
    for symbol in builtins {
        mark(&mut sealed, symbol.index());
    }
    WordUnit {
        consts: &unit.constants,
        namespace_epoch,
        natives: natives.into(),
        functions: std::iter::once(&unit.main)
            .chain(&unit.functions)
            .map(|f| lower(f, &ids, &sealed))
            .collect(),
    }
}
fn mark(bits: &mut [u64], i: usize) {
    if let Some(word) = bits.get_mut(i / 64) {
        *word |= 1 << (i % 64);
    }
}
fn marked(bits: &[u64], i: usize) -> bool {
    bits.get(i / 64)
        .is_some_and(|word| word & (1 << (i % 64)) != 0)
}

fn lower<'a>(f: &'a Function, ids: &[Option<i32>], sealed: &[u64]) -> WordFunction<'a> {
    let code = &f.instructions;
    let mut entries = vec![0u64; code.len().div_ceil(64)];
    let mut outgoing = 0;
    // Only a contiguous positional send sequence immediately before Call
    // can use the outgoing window without preserving a nested call frame.
    let mut sends = 0u16;
    for ins in code.iter() {
        match ins {
            I::SendLocal { .. }
            | I::SendValue { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendPath { .. } => sends = sends.saturating_add(1),
            I::Call { .. } => {
                outgoing = outgoing.max(sends);
                sends = 0;
            }
            _ => sends = 0,
        }
        match *ins {
            I::IterStart { end, .. } | I::IterStartReference { end, .. } => {
                mark(&mut entries, end.index())
            }
            I::CallDirect { count, .. } | I::CallNativeDirect { count, .. } => {
                outgoing = outgoing.max(count)
            }
            _ => {
                if let Some(t) = target(ins) {
                    mark(&mut entries, t.index())
                }
            }
        }
    }
    for h in &f.handlers {
        for t in [Some(h.start), Some(h.end), h.catch, h.finally]
            .into_iter()
            .flatten()
        {
            mark(&mut entries, t.index());
        }
    }
    for site in &f.method_sites {
        mark(&mut entries, site.after.index());
        outgoing = outgoing.max(site.arguments);
    }
    let mut aux = Vec::new();
    let mut guards = Vec::new();
    let mut ops = Vec::with_capacity(code.len());
    let mut pcs = Vec::with_capacity(code.len() + 1);
    let mut pc = 0;
    while pc < code.len() {
        pcs.push(pc as u32);
        if let I::GuardBuiltin { function, call } = code[pc]
            && marked(sealed, function.index())
            && pc + 1 < code.len()
            && !marked(&entries, pc + 1)
        {
            guards.push((pc as u32, function, call));
            pc += 1;
        }
        let end = (pc + 1..(pc + 9).min(code.len()))
            .find(|&at| marked(&entries, at))
            .unwrap_or((pc + 9).min(code.len()));
        let window = &code[pc..end];
        let (op, len) =
            fuse(f, window, pc, ids).unwrap_or_else(|| (WordOp::encode(code[pc], &mut aux), 1));
        ops.push(op);
        pc += len;
    }
    pcs.push(pc as u32);
    WordFunction {
        ops: ops.into(),
        aux: aux.into(),
        guards: guards.into(),
        pc_map: pcs.into(),
        lines: &f.lines,
        handlers: &f.handlers,
        sites: &f.method_sites,
        arguments: &f.site_arguments,
        paths: &f.paths,
        max_regs: f.registers,
        frame_size: f.registers,
        outgoing_arg_slots: outgoing,
    }
}

fn byte(r: Reg) -> Option<u8> {
    r.0.try_into().ok()
}
fn pair(lo: u32, hi: u32) -> Option<i32> {
    (lo <= 65535 && hi <= 65535).then_some((lo | (hi << 16)) as i32)
}

fn fuse(f: &Function, code: &[I], pc: usize, ids: &[Option<i32>]) -> Option<(WordOp, usize)> {
    let temp = |r: Reg| r.index() >= f.locals.len();
    let word = WordOp::new;
    let first = code[0];
    let next = code.get(1).copied();
    let op = match (first, next) {
        (I::CallMethod { site, dst, result }, _) => {
            let info = f.method_sites.get(site.index())?;
            let tag = match (info.this, info.arguments) {
                (true, 0) => W::CallThisMethod0,
                (true, 1) => W::CallThisMethod1,
                (true, 2) => W::CallThisMethod2,
                (false, 0) => W::CallMethod0,
                (false, 1) => W::CallMethod1,
                (false, 2) => W::CallMethod2,
                (false, 3) => W::CallMethod3,
                _ => return None,
            };
            let len = info.after.index().checked_sub(pc)?;
            let sequence = code.get(..len)?;
            let clear = matches!(sequence.iter().rev().nth(1), Some(I::Clear { .. }));
            let op = word(tag, byte(dst)?, result as u8, clear as u8, site.0 as i32);
            // Accept only the canonical slow path. Site metadata alone
            // cannot prove there isn't an extra send, take or cleanup.
            let mut original = sequence.iter();
            let mut same = true;
            op.expand(&f.method_sites, &f.site_arguments, &[], |i| {
                same &= original.next() == Some(&i)
            })?;
            return (same && original.next().is_none()).then_some((op, len));
        }
        (
            I::CallNativeDirect {
                function,
                args,
                count,
                dst,
                result,
            },
            _,
        ) => {
            let tag = *[
                W::CallFramelessNative0,
                W::CallFramelessNative1,
                W::CallFramelessNative2,
                W::CallFramelessNative3,
            ]
            .get(count as usize)?;
            return Some((
                word(
                    tag,
                    byte(dst)?,
                    byte(args)?,
                    result as u8,
                    ids.get(function.index()).copied().flatten()?,
                ),
                1,
            ));
        }
        (I::Return { src }, _) if !temp(src) => {
            return Some((word(W::ReturnLocal, byte(src)?, 0, 0, 0), 1));
        }
        (load, Some(I::Return { src })) if temp(src) => {
            let r = byte(src)?;
            match load {
                I::Move { dst, src: local } if dst == src && !temp(local) => {
                    word(W::ReturnLocal, byte(local)?, r, 1, 0)
                }
                I::LoadBool { dst, value } if dst == src => {
                    word(W::ReturnBool, value as u8, r, 0, 0)
                }
                I::LoadNull { dst } if dst == src => word(W::ReturnNull, 0, r, 1, 0),
                I::LoadInt { dst, value } if dst == src => word(W::ReturnInt, 0, r, 0, value),
                I::LoadConst {
                    dst,
                    constant,
                    once: true,
                } if dst == src => word(W::ReturnConst, 0, r, 0, constant.0 as i32),
                _ => return property(code, temp),
            }
        }
        (
            I::LoadConst {
                dst,
                constant,
                once: true,
            },
            Some(I::FetchIndex {
                dst: out,
                base,
                index,
                path,
                mode,
            }),
        ) if dst == index && temp(dst) && path.0 < 8192 && constant.0 <= 65535 => word(
            W::FetchDimConst,
            byte(out)?,
            byte(base)?,
            byte(dst)?,
            (constant.0 | (mode as u32) << 16 | path.0 << 19) as i32,
        ),
        (
            I::LoadConst {
                dst,
                constant,
                once: true,
            },
            Some(I::Binary {
                op: BinaryOp::Concat,
                dst: out,
                lhs,
                rhs,
            }),
        ) if temp(dst) && (dst == lhs || dst == rhs) => {
            let (tag, other) = if dst == rhs {
                (W::ConcatConst, lhs)
            } else {
                (W::ConcatConstLeft, rhs)
            };
            word(tag, byte(out)?, byte(other)?, byte(dst)?, constant.0 as i32)
        }
        (
            I::LoadConst {
                dst,
                constant,
                once: true,
            },
            Some(I::AssignOp {
                op: BinaryOp::Concat,
                local,
                src,
            }),
        ) if dst == src && temp(dst) => word(
            W::AssignConcatConst,
            byte(local)?,
            0,
            byte(src)?,
            constant.0 as i32,
        ),
        (I::LoadInt { dst, value }, Some(I::Assign { local, src })) if dst == src && temp(dst) => {
            word(W::AssignInt, byte(local)?, byte(src)?, 0, value)
        }
        (
            I::LoadConst {
                dst,
                constant,
                once: true,
            },
            Some(I::Move { dst: out, src }),
        ) if dst == src && temp(dst) => {
            word(W::MoveConst, byte(out)?, byte(src)?, 0, constant.0 as i32)
        }
        (I::Echo { src }, Some(I::Clear { reg })) if src == reg && temp(src) => {
            word(W::EchoTake, byte(src)?, 0, 0, 0)
        }
        (I::Binary { op, dst, lhs, rhs }, Some(clear)) => {
            let flags = match clear {
                I::Clear { reg } if reg == lhs && temp(lhs) && dst != lhs => TAKE_B,
                I::Clear { reg } if reg == rhs && temp(rhs) && dst != rhs => TAKE_C,
                I::ClearSet { registers }
                    if registers.others.count_ones() == 1
                        && lhs != rhs
                        && dst != lhs
                        && dst != rhs
                        && temp(lhs)
                        && temp(rhs)
                        && registers.contains(lhs)
                        && registers.contains(rhs) =>
                {
                    TAKE_B | TAKE_C
                }
                _ => return None,
            };
            word(
                W::BinaryTake,
                byte(dst)?,
                byte(lhs)?,
                byte(rhs)?,
                op as i32 | flags,
            )
        }
        (
            I::SendValue { src, of_call } | I::SendTake { src, of_call },
            Some(I::Call { dst, result }),
        ) => {
            let flags = of_call as u8
                | (matches!(first, I::SendTake { .. }) as u8) << 1
                | (result as u8) << 2;
            word(W::SendCall, byte(dst)?, byte(src)?, flags, 0)
        }
        (
            I::Fetch { dst, path, mode },
            Some(jump @ (I::JumpIfNull { value, target } | I::JumpIfNotNull { value, target })),
        ) if value == dst => {
            let tag = if matches!(jump, I::JumpIfNull { .. }) {
                W::FetchBranchNull
            } else {
                W::FetchBranchNotNull
            };
            word(tag, byte(dst)?, mode as u8, 0, pair(path.0, target.0)?)
        }
        _ => return property(code, temp).or_else(|| comparison(f, pc, code, temp)),
    };
    Some((op, 2))
}

fn property(code: &[I], temp: impl Fn(Reg) -> bool) -> Option<(WordOp, usize)> {
    let fetch = matches!(code[0], I::FetchThis { .. });
    let (tag, a, b, path, mode, this) = match *code.get(fetch as usize)? {
        I::FetchProp {
            dst,
            object,
            path,
            mode,
            is_this,
        } => (W::FetchPropThis, dst, object, path, mode as u8, is_this),
        I::AssignProp {
            object,
            src,
            path,
            is_this,
        } => (W::AssignPropThis, src, object, path, 0, is_this),
        _ => return None,
    };
    if fetch {
        if code[0] != (I::FetchThis { dst: b }) || !temp(b) {
            return None;
        }
    } else if !this {
        return None;
    }
    let n = 1 + fetch as usize;
    let clear = temp(b) && a != b && code.get(n) == Some(&I::Clear { reg: b });
    let flags = mode | (this as u8) << 3 | (fetch as u8) << 4 | (clear as u8) << 5;
    Some((
        WordOp::new(tag, byte(a)?, byte(b)?, flags, path.0 as i32),
        n + clear as usize,
    ))
}

fn comparison(
    f: &Function,
    pc: usize,
    code: &[I],
    temp: impl Fn(Reg) -> bool,
) -> Option<(WordOp, usize)> {
    let small = |v: i32| i16::try_from(v).ok().map(|n| n as u16 as u32);
    if let I::BinaryIntBranch {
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
    } = code[0]
    {
        let yes = matches!(code[0], I::BinaryIntBranchIf { .. });
        return Some((
            WordOp::new(
                W::CmpIntBranch,
                byte(lhs)?,
                0,
                op as u8 | 64 | (yes as u8) << 5,
                pair(small(rhs)?, target.0)?,
            ),
            1,
        ));
    }
    let (r, literal, int) = match code[0] {
        I::LoadInt { dst, value } => (dst, small(value)?, true),
        I::LoadConst {
            dst,
            constant,
            once: true,
        } => (dst, constant.0, false),
        _ => return None,
    };
    if !temp(r) {
        return None;
    }
    let (op, lhs, rhs, target, yes, condition) = match *code.get(1)? {
        I::BinaryBranch {
            op,
            lhs,
            rhs,
            target,
        } => (op, lhs, rhs, target, false, None),
        I::BinaryBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => (op, lhs, rhs, target, true, None),
        I::Binary { op, dst, lhs, rhs } if temp(dst) => match *code.get(2)? {
            I::JumpIf { condition, target } if condition == dst => {
                (op, lhs, rhs, target, true, Some(dst))
            }
            I::JumpIfNot { condition, target } if condition == dst => {
                (op, lhs, rhs, target, false, Some(dst))
            }
            _ => return None,
        },
        _ => return None,
    };
    if rhs != r || lhs == r {
        return None;
    }
    let tag = match op {
        _ if int => W::CmpIntBranch,
        BinaryOp::Identical => W::IdentConstBranch,
        BinaryOp::NotIdentical => W::NotIdentConstBranch,
        _ => return None,
    };
    // A boolean used on either successor (e.g. short-circuit value
    // context) must survive. Never treat it as a branch-only temporary.
    let flags = op as u8 | (yes as u8) << 5;
    let (imm, flags, n) = if let Some(dst) = condition {
        if !dead_after_jump(f, pc + 2, dst, target)
            || (dst != r && !dead_after_jump(f, pc + 2, r, target))
        {
            return None;
        }
        // Three source operations need one more register. Use a short
        // target for this form and preserve the full 16-bit literal.
        let jump = u8::try_from(target.0).ok()?;
        (
            pair(literal, u32::from(jump) | (u32::from(byte(dst)?) << 8))?,
            flags | 128,
            3,
        )
    } else {
        if !dead_after_jump(f, pc + 1, r, target) {
            return None;
        }
        (pair(literal, target.0)?, flags, 2)
    };
    Some((WordOp::new(tag, byte(lhs)?, byte(r)?, flags, imm), n))
}
