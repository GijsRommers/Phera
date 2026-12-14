use super::{
    cha::{Body, World},
    post_opt::Value,
    summary::{Summary, specialize},
};
use crate::passes::optimize::{block_boundaries, target_mut};
use phera_bytecode::{
    CallResult, ChaGuardKind, ClassBinding, CompiledUnit, ConstId, Constant, Function,
    Instruction as I, Reg, SiteArgument, SymbolId, Target, TypeMask,
};
use std::collections::HashSet;

pub(super) struct Site {
    start: usize,
    after: usize,
    dst: Reg,
    kind: ChaGuardKind,
    symbol: SymbolId,
    receiver: Option<Reg>,
    pub summary: Summary,
}

fn argument(local: Reg) -> Value {
    Value::Argument(local, TypeMask(TypeMask::MIXED.0 & !TypeMask::OBJECT.0))
}

fn find(
    units: &[CompiledUnit],
    world: &World,
    caller: Body,
    ip: usize,
    entries: &HashSet<usize>,
) -> Option<Site> {
    let u = &units[caller.unit];
    let f = &u.functions[caller.function.index()];
    let code = f.instructions.as_ref();
    let mut receiver = None;
    let (body, kind, symbol, arg, after, dst) = match code[ip] {
        I::CallMethod {
            site,
            dst,
            result: CallResult::Used,
        } => {
            let owner = world.owners[caller.unit][caller.function.index()]?;
            let class = &world.classes[owner];
            if world.names.get(&class.name) != Some(&Some(owner)) {
                return None;
            }
            let ms = f.method_sites[site.index()];
            let method = class
                .methods
                .get(&u.names[ms.method.index()].to_ascii_lowercase())?;
            if method.is_static || !method.monomorphic || !ms.receiver_taken {
                return None;
            }
            let (arg, fetch) = match &f.site_arguments[ms.argument_range()] {
                [] => (None, ip.checked_sub(1)?),
                [SiteArgument::Local(r)] => (Some(argument(*r)), ip.checked_sub(1)?),
                [SiteArgument::Value(r)] => {
                    let val = literal(u, *code.get(ip.checked_sub(1)?)?, *r)?;
                    (Some(val), ip.checked_sub(2)?)
                }
                _ => return None,
            };
            if !matches!(code[fetch],I::FetchThis{dst} if dst==ms.receiver)
                || (fetch + 1..=ip).any(|p| entries.contains(&p))
            {
                return None;
            }
            receiver = Some(ms.receiver);
            (
                method.body,
                ChaGuardKind::WorldOnly,
                SymbolId(0),
                arg,
                ms.after.index(),
                dst,
            )
        }
        init @ (I::InitCall { .. } | I::InitStaticCall { .. }) => {
            let (body, kind, symbol) = match init {
                I::InitCall { function } => {
                    let sym = &u.symbols[function.index()];
                    if sym.fallback.is_some() {
                        return None;
                    }
                    (
                        world
                            .functions
                            .get(&sym.name.to_ascii_lowercase())
                            .copied()
                            .flatten()?,
                        ChaGuardKind::FunctionDeclared,
                        function,
                    )
                }
                I::InitStaticCall {
                    class,
                    method,
                    binding: ClassBinding::Explicit,
                } => {
                    let owner = world
                        .names
                        .get(&u.symbols[class.index()].name.to_ascii_lowercase())
                        .copied()
                        .flatten()?;
                    let target = world.classes[owner]
                        .methods
                        .get(&u.symbols[method.index()].name.to_ascii_lowercase())?;
                    if !target.is_static {
                        return None;
                    }
                    (target.body, ChaGuardKind::ClassDeclared, class)
                }
                _ => return None,
            };
            let (arg, call) = match *code.get(ip + 1)? {
                I::SendLocal { local } => (Some(argument(local)), ip + 2),
                I::SendConst { constant } => (
                    Some(Value::Literal(u.constants[constant.index()].clone())),
                    ip + 2,
                ),
                I::Call { .. } => (None, ip + 1),
                load => {
                    let I::SendTake {
                        src,
                        of_call: false,
                    } = *code.get(ip + 2)?
                    else {
                        return None;
                    };
                    (Some(literal(u, load, src)?), ip + 3)
                }
            };
            let I::Call {
                dst,
                result: CallResult::Used,
            } = *code.get(call)?
            else {
                return None;
            };
            (body, kind, symbol, arg, call + 1, dst)
        }
        _ => return None,
    };
    if body == caller || (ip + 1..after).any(|p| entries.contains(&p)) {
        return None;
    }
    let summary = specialize(units, body, arg)?;
    // The existing method-site and static leaf consumers can already finish
    // literal and identity calls without setting up a PHP frame.
    if summary.folded == 0 && kind != ChaGuardKind::FunctionDeclared {
        return None;
    }
    Some(Site {
        start: ip,
        after,
        dst,
        kind,
        symbol,
        receiver,
        summary,
    })
}

fn literal(u: &CompiledUnit, inst: I, r: Reg) -> Option<Value> {
    Some(Value::Literal(match inst {
        I::LoadBool { dst, value } if dst == r => Constant::Bool(value),
        I::LoadInt { dst, value } if dst == r => Constant::Int(value.into()),
        I::LoadNull { dst } if dst == r => Constant::Null,
        I::LoadConst { dst, constant } if dst == r => u.constants[constant.index()].clone(),
        _ => return None,
    }))
}

pub(super) fn sites(units: &[CompiledUnit], world: &World, caller: Body) -> Vec<Site> {
    let f = &units[caller.unit].functions[caller.function.index()];
    if f.dynamic_scope || f.is_generator || f.instructions.len() > 1024 {
        return Vec::new();
    }
    let mut sites = Vec::new();
    let mut boundaries = None;
    let mut next = 0;
    for (ip, inst) in f.instructions.iter().enumerate() {
        if ip < next
            || !matches!(
                inst,
                I::CallMethod { .. } | I::InitCall { .. } | I::InitStaticCall { .. }
            )
        {
            continue;
        }
        let entries = boundaries.get_or_insert_with(|| {
            let mut entries = block_boundaries(f);
            entries.extend(f.method_sites.iter().map(|s| s.after.index()));
            entries
        });
        if let Some(site) = find(units, world, caller, ip, entries) {
            next = site.after;
            sites.push(site);
            if sites.len() == 4 {
                break;
            }
        }
    }
    sites
}

fn result(constants: &mut Vec<Constant>, dst: Reg, value: Value) -> I {
    match value {
        Value::Argument(src, _) => I::Move { dst, src },
        Value::Literal(Constant::Null) => I::LoadNull { dst },
        Value::Literal(Constant::Bool(value)) => I::LoadBool { dst, value },
        Value::Literal(Constant::Int(n)) if i32::try_from(n).is_ok() => I::LoadInt {
            dst,
            value: n as i32,
        },
        Value::Literal(c) => {
            let constant = ConstId(constants.len() as u32);
            constants.push(c);
            I::LoadConst { dst, constant }
        }
    }
}

/// Each insertion precedes the complete original call, including CallMethod
/// and its written-out fallback. Old targets enter through the new guards.
/// Only the guards themselves target the original call directly.
pub(super) fn apply(f: &mut Function, constants: &mut Vec<Constant>, sites: Vec<Site>) {
    let mut offsets = Vec::with_capacity(f.instructions.len() + 1);
    let mut extra = 0;
    let mut iter = sites.iter().peekable();
    for ip in 0..=f.instructions.len() {
        offsets.push(ip + extra);
        if let Some(site) = iter.next_if(|s| s.start == ip) {
            extra += 3
                + usize::from(site.summary.guard.is_some())
                + usize::from(site.receiver.is_some());
        }
    }
    let map = |t: &mut Target| t.0 = offsets[t.index()] as u32;
    let mut code = Vec::with_capacity(f.instructions.len() + extra);
    let mut lines = Vec::with_capacity(code.capacity());
    let mut iter = sites.into_iter().peekable();
    for (ip, mut inst) in f.instructions.iter().copied().enumerate() {
        if let Some(s) = iter.next_if(|s| s.start == ip) {
            let fallback = Target((offsets[ip + 1] - 1) as u32);
            code.push(I::GuardCha {
                kind: s.kind,
                symbol: s.symbol,
                fallback,
            });
            if let Some((reg, mask)) = s.summary.guard {
                code.push(I::GuardType {
                    reg,
                    mask,
                    fallback,
                })
            }
            code.push(result(constants, s.dst, s.summary.value));
            if let Some(reg) = s.receiver {
                code.push(I::Clear { reg })
            }
            code.push(I::Jump {
                target: Target(offsets[s.after] as u32),
            });
        }
        if let Some(t) = target_mut(&mut inst) {
            map(t)
        }
        code.push(inst);
        lines.resize(code.len(), f.lines.get(ip).copied().unwrap_or(1));
    }
    for h in &mut f.handlers {
        map(&mut h.start);
        map(&mut h.end);
        if let Some(t) = &mut h.catch {
            map(t)
        }
        if let Some(t) = &mut h.finally {
            map(t)
        }
    }
    for site in &mut f.method_sites {
        map(&mut site.after)
    }
    f.instructions = code.into();
    f.lines = lines;
}
