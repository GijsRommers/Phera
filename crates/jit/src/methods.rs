//! Only complete positional calls with a live integer leaf can stay in a
//! loop. All other method initializers end the region at the VM handoff.
use super::{BinaryOp, CallResult, I, Plan, Reg, bit};

pub(super) fn init(op: &I) -> bool {
    matches!(op, I::InitMethodCall { .. } | I::InitStaticCall { .. })
}

pub(super) fn locals(sends: &[I]) -> u32 {
    let mut mask = 0;
    for op in sends.iter().take(8) {
        match op {
            I::SendLocal { local } => mask |= bit(*local).unwrap_or_default(),
            I::SendConst { .. } => (),
            _ => break,
        }
    }
    mask
}

pub struct ScalarCall {
    pub arg: Option<Reg>,
    pub dst: Reg,
    pub(super) calculation: Option<(BinaryOp, i32)>,
}

impl ScalarCall {
    pub(super) fn width(&self) -> usize {
        2 + usize::from(self.arg.is_some()) + usize::from(self.calculation.is_some())
    }
}

pub fn scalar_call(code: &[I]) -> Option<ScalarCall> {
    let (init_op, sends) = code.split_first()?;
    if !init(init_op) {
        return None;
    }
    // The computed temporary and the call result share one register.
    // The caller can therefore decline at the initializer, even on overflow,
    // without materializing either the argument or a prepared call.
    if let [
        I::BinaryInt {
            dst: tmp,
            lhs,
            op: op @ (BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply),
            rhs,
        },
        I::SendValue {
            src,
            of_call: false,
        }
        | I::SendTake {
            src,
            of_call: false,
        },
        I::Call {
            dst,
            result: CallResult::Used,
        },
        ..,
    ] = sends
        && tmp == src
        && dst == tmp
    {
        return Some(ScalarCall {
            arg: Some(*lhs),
            dst: *dst,
            calculation: Some((*op, *rhs)),
        });
    }
    let (arg, call) = match sends {
        [I::SendLocal { local }, call, ..] => (Some(*local), call),
        [call, ..] => (None, call),
        _ => return None,
    };
    let I::Call {
        dst,
        result: CallResult::Used,
    } = *call
    else {
        return None;
    };
    Some(ScalarCall {
        arg,
        dst,
        calculation: None,
    })
}

/// Only an uninterrupted FetchThis immediately before the initializer
/// can bind the frame receiver without reading an uncommitted register.
pub fn this_call(code: &[I], start: usize, ip: usize) -> bool {
    start == 0
        && ip == 1
        && matches!(code, [I::FetchThis{dst},I::InitMethodCall{receiver,..},..] if dst==receiver)
}

/// Low bit selects multiplication. The signed high bits hold the literal,
/// widened before negation so subtracting i32::MIN is representable.
pub fn method_operand(op: BinaryOp, rhs: i32) -> Option<i64> {
    let n = i64::from(rhs);
    Some(match op {
        BinaryOp::Add => n << 1,
        BinaryOp::Subtract => -n << 1,
        BinaryOp::Multiply => (n << 1) | 1,
        _ => return None,
    })
}

impl Plan<'_> {
    pub(super) fn needs_method_leaf(&self) -> bool {
        self.layout.projection.is_some()
            || self.layout.inputs.iter().any(|&(ip, op)| {
                init(&op)
                    && scalar_call(&self.ops[ip - self.start..]).is_some_and(|c| c.arg.is_some())
            })
    }
}
