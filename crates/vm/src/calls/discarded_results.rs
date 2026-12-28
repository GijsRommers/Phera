//! A call whose result nobody uses frees that result at the `return`.
//!
//! ```php
//! class D { function __construct(public $n) {} function __destruct() { echo "~$this->n\n"; } }
//! function f() { $local = new D('local'); return new D('result'); }
//! f();   // ~result, then ~local
//! ```
//!
//! PHP does not even store the result of a call that is used as a
//! statement: `return` frees the returned temporary at once, before the
//! function's variables are released. A returned variable (`return
//! $local;`) is instead freed with the other variables, in their order.
//!
//! Phera's compiler stores every result and clears it right after the call
//! when it is unused. So a return looks at the caller's next instructions:
//! if they are clears that include the result's register, the result is
//! unused, and a temporary result is dropped before the frame's variables.
//! Only a value that can free an object is worth the look. It need not be
//! the last handle on it: the frame can hold the others (`$b = $a; return
//! $a;`), and they go in the same return, before `$this`.

use phera_bytecode::{Instruction, Reg};
use phera_value::Value;

/// Whether the caller's instructions from `ip` on clear `destination`
/// before doing anything else. Nearly every caller goes on with something
/// else than a clear, which one look tells.
#[inline(always)]
pub(crate) fn result_discarded(caller: &[Instruction], ip: usize, destination: Reg) -> bool {
    matches!(
        caller.get(ip),
        Some(Instruction::Clear { .. } | Instruction::ClearSet { .. })
    ) && clears(caller, ip, destination)
}

#[inline(never)]
fn clears(caller: &[Instruction], ip: usize, destination: Reg) -> bool {
    caller
        .iter()
        .skip(ip)
        .map_while(|instruction| match instruction {
            Instruction::Clear { reg } => Some(*reg == destination),
            Instruction::ClearSet { registers } => Some(registers.contains(destination)),
            _ => None,
        })
        .any(|cleared| cleared)
}

/// Whether an object could be freed (and so run a destructor) when `value`
/// and what else the returning frame holds are dropped.
#[inline]
pub(crate) fn frees_on_drop(value: &Value) -> bool {
    matches!(
        value,
        Value::Array(_) | Value::Object(_) | Value::Reference(_)
    )
}
