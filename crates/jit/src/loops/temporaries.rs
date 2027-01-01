//! Which temporaries nothing reads any more.

use phera_bytecode::{
    CallResult, Function, Instruction as I, Reg,
    operands::{overwrites, stops, target, visit},
};

/// How many instructions are looked at before a temporary counts as read.
const REACH: usize = 512;

/// Whether an instruction that can follow `from` reads `register` before
/// something else is put there.
///
/// ```php
/// if ($i % 3 === 0) { $sum += f($i); }
/// ```
///
/// The remainder stays in its temporary when the call is skipped, and the sum
/// leaves the same one empty. After the `if`, neither matters.
pub(super) fn read_later(body: &Function, register: Reg, from: usize) -> bool {
    let code = &body.instructions;
    let mut seen = vec![0_u64; code.len().div_ceil(64)];
    let mut ahead = vec![from];
    let mut looked = 0;
    while let Some(ip) = ahead.pop() {
        let Some(&op) = code.get(ip) else { return true };
        let (word, bit) = (&mut seen[ip / 64], 1 << (ip % 64));
        if *word & bit != 0 {
            continue;
        }
        *word |= bit;
        looked += 1;
        if looked > REACH {
            return true;
        }
        // It can throw before it writes.
        for handler in &body.handlers {
            if (handler.start.index()..handler.end.index()).contains(&ip) {
                let entries = handler.catch.into_iter().chain(handler.finally);
                ahead.extend(entries.map(|entry| entry.index()));
            }
        }
        match op {
            // Where they go depends on more than the instruction.
            I::FinallyCall { .. } | I::FinallyReturn { .. } => return true,
            I::CallMethod { site, dst, result } => {
                // The same call follows, one instruction at a time. It reads
                // what this one does.
                ahead.push(ip + 1);
                if result != CallResult::Used || dst != register {
                    ahead.push(body.method_sites[site.index()].after.index());
                }
                continue;
            }
            // `visit` does not know the next ones.
            I::AssignTake { src, .. } | I::SendTake { src, .. } => {
                if src == register {
                    return true;
                }
                ahead.push(ip + 1);
                continue;
            }
            I::AssignConst { .. } | I::SendConst { .. } => {
                ahead.push(ip + 1);
                continue;
            }
            I::Clear { reg } | I::UnsetLocal { local: reg } if reg == register => continue,
            I::ClearSet { registers } if registers.iter().any(|reg| reg == register) => continue,
            _ => {}
        }
        let mut read = false;
        if !visit(body, op, |reg| read |= reg == register, |_| {}) || read {
            return true;
        }
        if overwrites(op) == Some(register) {
            continue;
        }
        ahead.extend(target(&op).map(|target| target.index()));
        if !stops(op) {
            ahead.push(ip + 1);
        }
    }
    false
}
