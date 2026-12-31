//! A complete forwarding call to a leaf like (($a - $b) + $c) * $d.
//! Map actual sends once. Revalidate the live declaration and each checked
//! operation before omitting the callee. Nothing is consumed on a miss.
use super::{BinaryOp, CallResult, Code, I, Layout, Plan, Reg, bit};
use phera_bytecode::{FetchMode, Function, PathBase, SiteArgument};

#[derive(Clone, Copy)]
pub enum Argument {
    Local(Reg),
    This,
}

#[derive(Clone, Copy)]
pub(super) struct Fold {
    pub args: [Reg; 4],
    pub count: usize,
    pub dst: Reg,
    pub moved: u32,
}

fn body(code: &Code) -> &[I] {
    code.strip_suffix(&[I::ReturnNull]).unwrap_or(code)
}

impl Fold {
    fn parse(code: &Code) -> Option<Self> {
        let [call @ .., I::Return { src: dst }] = body(code) else {
            return None;
        };
        let mut args = [Reg(0); 4];
        let mut moved = 0;
        let count = match call {
            [
                moves @ ..,
                I::CallDirect {
                    args: first,
                    count: count @ 2..=4,
                    by_copy: false,
                    dst: out,
                    result: CallResult::Used,
                    ..
                },
            ] if dst == out && moves.len() == usize::from(*count) => {
                // The compiler copies local sends into consecutive scratch
                // registers and consumes them. No observer sees those temps.
                for (i, &operation) in moves.iter().enumerate() {
                    // A plain $this fetch is checked against the caller's
                    // path table before use. Its own temporary identifies
                    // it unambiguously because locals precede this range.
                    let (tmp, src) = match operation {
                        I::Move { dst, src } if src.index() < first.index() => (dst, src),
                        I::Fetch {
                            dst,
                            mode: FetchMode::Read,
                            ..
                        } => (dst, dst),
                        _ => return None,
                    };
                    if tmp.index() != first.index() + i || tmp == *dst {
                        return None;
                    }
                    args[i] = src;
                    moved |= bit(tmp)?;
                }
                moves.len()
            }
            [
                I::CallDirect {
                    args: first,
                    count: count @ 2..=4,
                    by_copy: true,
                    dst: out,
                    result: CallResult::Used,
                    ..
                },
            ] if dst == out => {
                for i in 0..*count {
                    args[usize::from(i)] = Reg(first.0.checked_add(i)?);
                }
                usize::from(*count)
            }
            [
                init,
                rest @ ..,
                I::Call {
                    dst: out,
                    result: CallResult::Used,
                },
            ] if dst == out => {
                let sends = match (init, rest) {
                    (I::InitCall { .. }, sends) => sends,
                    (
                        I::CallMethod {
                            dst: out,
                            result: CallResult::Used,
                            ..
                        },
                        [I::InitMethodCall { .. }, sends @ ..],
                    ) if dst == out => sends,
                    (
                        I::CallMethod {
                            dst: out,
                            result: CallResult::Used,
                            ..
                        },
                        [
                            I::FetchThis { dst: r },
                            I::InitMethodCall { receiver, .. },
                            sends @ ..,
                            I::Clear { reg },
                        ],
                    ) if dst == out && r == receiver && reg == r => sends,
                    _ => return None,
                };
                if !(2..=4).contains(&sends.len()) {
                    return None;
                }
                for (arg, send) in args.iter_mut().zip(sends) {
                    let I::SendLocal { local } = send else {
                        return None;
                    };
                    *arg = *local;
                }
                sends.len()
            }
            _ => return None,
        };
        Some(Self {
            args,
            count,
            dst: *dst,
            moved,
        })
    }

    pub(super) fn valid_paths(&self, caller: &Function) -> bool {
        self.moved == 0
            || caller.instructions[..self.count].iter().all(|op| match op {
                I::Fetch { path, .. } => caller
                    .paths
                    .get(path.index())
                    .is_some_and(|p| matches!(p.base, PathBase::This { .. }) && p.steps.is_empty()),
                _ => true,
            })
    }

    fn argument(&self, reg: Reg) -> Argument {
        if self.moved & bit(reg).unwrap_or_default() != 0 {
            Argument::This
        } else {
            Argument::Local(reg)
        }
    }

    pub(super) fn plan(code: &Code, materialize: bool) -> Option<Plan<'_>> {
        let fold = Self::parse(code)?;
        let reads = fold.args[..fold.count]
            .iter()
            .try_fold(0, |mask, &arg| Some(mask | bit(arg)?))?;
        let ops = &code[..body(code).len() - 1];
        let mut layout = Layout {
            fold: Some(fold),
            reads,
            writes: bit(fold.dst)? | fold.moved,
            ..Layout::default()
        };
        if materialize {
            layout.inputs.push((
                0,
                if fold.moved == 0 {
                    code[0]
                } else {
                    *ops.last()?
                },
            ));
        }
        Some(Plan {
            start: 0,
            ops,
            skipped: (1 << ops.len()) - 2,
            input_mask: 1,
            loops: false,
            layout,
        })
    }
}

/// The VM supplies the live callee after checking scope, declaration,
/// arity policy, accepted types and frame limits.
fn verified(caller: &Function, callee: &Function) -> Option<Fold> {
    let fold = Fold::parse(&caller.instructions)?;
    if !fold.valid_paths(caller)
        || callee.parameters.len() != fold.count
        || callee.returns_reference
        || callee.is_generator
        || callee.captures != 0
        || !callee.handlers.is_empty()
        || callee.dynamic_scope
        || callee.observes_arguments
    {
        return None;
    }
    if let I::CallMethod { site, .. } = caller.instructions[0] {
        let site = caller.method_sites.get(site.index())?;
        let args = caller.site_arguments.get(site.argument_range())?;
        if site.receiver_taken
            || site.after.index() != body(&caller.instructions).len() - 1
            || args.len() != fold.count
            || !args
                .iter()
                .zip(fold.args)
                .all(|(a, r)| *a == SiteArgument::Local(r))
        {
            return None;
        }
    }
    Some(fold)
}

/// Resolve a complete projection of a parameter, preserving argument
/// permutations. The VM checks *all* arguments, including unused ones.
pub fn forwarded_argument(
    caller: &Function,
    callee: &Function,
    accepts: impl Fn(usize, Argument) -> bool,
) -> Option<Argument> {
    let fold = verified(caller, callee)?;
    let parameter = match body(&callee.instructions) {
        [I::Return { src }] => *src,
        [I::Move { dst, src }, I::Return { src: out }] if dst == out => *src,
        _ => return None,
    };
    let args = &fold.args[..fold.count];
    if !args
        .iter()
        .enumerate()
        .all(|(i, &r)| accepts(i, fold.argument(r)))
    {
        return None;
    }
    Some(fold.argument(*args.get(parameter.index())?))
}

/// Return two bits per checked operation, starting at the low pair.
pub fn fold_operations(caller: &Function, callee: &Function) -> Option<i64> {
    let fold = verified(caller, callee)?;
    let [ops @ .., I::Return { src }] = body(&callee.instructions) else {
        return None;
    };
    if ops.len() + 1 != fold.count
        || fold.args[..fold.count]
            .iter()
            .any(|&r| matches!(fold.argument(r), Argument::This))
    {
        return None;
    }
    let mut previous = Reg(0);
    let mut encoded = 0;
    for (i, &operation) in ops.iter().enumerate() {
        let I::Binary { op, dst, lhs, rhs } = operation else {
            return None;
        };
        if lhs != previous || rhs.index() != i + 1 || dst.index() < fold.count {
            return None;
        }
        let opcode = match op {
            BinaryOp::Add => 0,
            BinaryOp::Subtract => 1,
            BinaryOp::Multiply => 2,
            _ => return None,
        };
        encoded |= opcode << (2 * i);
        previous = dst;
    }
    (*src == previous).then_some(encoded)
}
