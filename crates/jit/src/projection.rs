//! Complete positional wrappers. The VM resolves both receivers before
//! entry. Only the last operand crosses the native boundary. No owner or
//! method binding survives the call.
use super::{CallResult, Code, I, Layout, Plan, REGS, Reg, Value, Window, bit};

#[derive(Clone, Copy, Debug)]
pub struct Projection {
    /// Instruction of the second site if the first call supplies its receiver.
    pub second: Option<u8>,
    pub dst: Reg,
}

pub enum Projected {
    Return(Value),
    Isset(Value),
    Arithmetic { lhs: i64, encoded: i64 },
}

pub(super) const ISSET: i64 = 1;
pub(super) const ARITHMETIC: i64 = 2;

impl Projection {
    pub(super) fn plan(code: &Code) -> Option<Plan<'_>> {
        let [ops @ .., I::Return { src }] = code.strip_suffix(&[I::ReturnNull]).unwrap_or(code)
        else {
            return None;
        };
        // Require the complete slow sequence too. It supplies the original
        // continuation on a miss, including the release of a taken receiver.
        let parse = |at: usize, previous: Option<Reg>| {
            let (init, tail) = ops.get(at..)?.split_first()?;
            let (dst, sends) = match *init {
                I::InitStaticCall { .. } if previous.is_none() => (None, tail),
                I::CallMethod {
                    dst,
                    result: CallResult::Used,
                    ..
                } => {
                    let tail = match tail {
                        [
                            I::FetchThis { dst: r },
                            I::InitMethodCall { receiver, .. },
                            rest @ ..,
                        ] if previous.is_none() && r == receiver => rest,
                        [I::InitMethodCall { receiver, .. }, rest @ ..]
                            if previous.is_none_or(|p| p == *receiver) =>
                        {
                            rest
                        }
                        _ => return None,
                    };
                    (Some(dst), tail)
                }
                _ => return None,
            };
            let sends = match sends {
                [I::SendLocal { local }, tail @ ..] if Some(*local) != previous => tail,
                _ => sends,
            };
            let sends = match sends {
                [I::Clear { reg }, tail @ ..]
                    if matches!(ops.get(at+1), Some(I::FetchThis { dst }) if dst == reg)
                        || Some(*reg) == previous =>
                {
                    tail
                }
                _ => sends,
            };
            let [
                I::Call {
                    dst: out,
                    result: CallResult::Used,
                },
                rest @ ..,
            ] = sends
            else {
                return None;
            };
            if dst.is_some_and(|dst| dst != *out) {
                return None;
            }
            Some((ops.len() - rest.len(), *out))
        };
        let (after, first) = parse(0, None)?;
        let second = if after == ops.len() {
            if first != *src {
                return None;
            }
            None
        } else {
            let (end, dst) = parse(after, Some(first))?;
            if end != ops.len() || dst != *src {
                return None;
            }
            Some(u8::try_from(after).ok()?)
        };
        let projection = Self { second, dst: *src };
        Some(Plan {
            start: 0,
            ops,
            skipped: (1 << ops.len()) - 2,
            input_mask: 1,
            loops: false,
            layout: Layout {
                projection: Some(projection),
                writes: bit(*src)?,
                ..Layout::default()
            },
        })
    }

    pub(super) fn cost(self) -> i64 {
        1 + i64::from(self.second.is_some())
    }
}

impl Window {
    pub(super) fn bind(&mut self, input: Projected) -> Option<()> {
        // The second pair carries only the operation and its immediate.
        // A new receiver may change both the operation and the value tag.
        let (source, operation, operand) = match input {
            Projected::Return(value) => (value, 0, 0),
            Projected::Isset(value) => (value, ISSET, 0),
            Projected::Arithmetic { lhs, encoded } => (Value::Int(lhs), ARITHMETIC, encoded),
        };
        self.stage(0, source)?;
        self.tags[REGS + 1] = operation as u64;
        self.bits[REGS + 1] = operand as u64;
        Some(())
    }
}
