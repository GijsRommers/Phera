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
//! The compiler marks such a call as [`CallResult::Discarded`], and a return
//! looks at the call it returns to. PHP does store the result of
//! `(void) f();`, and of a call inside a `match` or a `?:` whose value nobody
//! uses. It is freed once the function has been left, as any other
//! temporary. So a cleared register says too little.
//!
//! Only a value that can free an object is worth the look. It need not be
//! the last handle on it: the frame can hold the others (`$b = $a; return
//! $a;`), and they go in the same return, before `$this`.

use phera_bytecode::{CallResult, Instruction};
use phera_value::Value;

/// Whether the call that `caller` made before `ip`, where it goes on, is a
/// statement of its own. An `include` has no mark and counts as used.
#[inline(always)]
pub(crate) fn result_discarded(caller: &[Instruction], ip: usize) -> bool {
    matches!(
        caller.get(ip.wrapping_sub(1)),
        Some(
            Instruction::Call {
                result: CallResult::Discarded,
                ..
            } | Instruction::CallDirect {
                result: CallResult::Discarded,
                ..
            } | Instruction::CallMethod {
                result: CallResult::Discarded,
                ..
            }
        )
    )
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
