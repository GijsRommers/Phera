# AOT 2.0: native bodies work on 8-byte `Copy` words, use whole-program types and leave through one shared exit

- Date: 2026-12-15
- Area: Speed and method
- Decided by: Design

## Decision

A second generator lives in `crates/native-gen/src/aot2/`, next to the first
one. It reads the word operations and `ProgramFacts` of a sealed program and
writes safe Rust against a small trait, `Aot2Runtime`. How the virtual
machine hosts it, and which functions get such a body, is
[a decision of its own](2026-12-15-aot-two-bodies-run-in-the-virtual-machine-where-they-gain.md).

- **A value is one `Copy` word** (`Aot2Val(u64)`). A body has no drop glue and
  no unwind path. It counts references explicitly, through `inc_ref`,
  `dec_ref` and one `release_rc_mask` at its exits. Integers and booleans whose
  type is proven are plain `i64` and `bool` variables.
- **A helper does all of its work or none of it.** If it would have to warn,
  coerce, call a magic method or run a destructor, it declines before any
  effect. The body then leaves at that instruction and the interpreter repeats
  it. So PHP's rare behaviour is written in one place, the interpreter.
- **What an exit needs is data, not code.** Each exit is an `Aot2Site` in a
  static table: instruction, line, registers in use, registers that own a
  reference, calls that were being prepared. One shared `leave` function reads
  it, rebuilds the frame or releases the registers.
- **Types come from PHP, never from comments.** A body trusts declared types
  that PHP enforces, facts whose assumptions the audit confirmed, and tests it
  did itself. A profile only decides what is compiled, not what is assumed.
- **Calls.** One possible target is a direct Rust call; two are a test of the
  class number with the general call behind it. A method of at most eight
  operations without effects is inlined. Other bodies are never inlined,
  because the compiler copied them once per branch that led to the call.
- **`catch` is a jump.** A call that can throw tests the classes of the
  handlers around it and continues there.
- **A frame only where someone can look.** A caller announces itself on the
  shadow stack (16 bytes) if the callee can throw, run unknown code or recurse.
- **One budget for bodies and helpers**, 56 KiB by default. A candidate is
  ranked by fetches saved per byte it adds, and pays for the helpers it is the
  first to need. The helpers are counted again in the code as finally written.
  After one link, measured sizes replace the estimates.

Not compiled, and left to the interpreter: generators, closures with `use`
variables, functions that return or take references, functions with variables
reachable by name (`$$name`, `extract`, `include`), `func_get_args`, methods of
traits, and functions with more than 64 registers in use at exits.

## Why

In the first generator's bodies 55 to 75% of the machine code was calls of
`drop_in_place::<Value>`, a body took 2.9 to 23.5 KiB, and one `try`, property
write or regular expression sent the function back to the interpreter. Those
bodies did not fit in the instruction cache together.

## Turned down

- *Improving the first generator step by step.* Its size comes from values
  that own what they point at, and that is in every line it writes.
- *Writing the slow case of each operation into the body.* It is what made
  bodies large, and every copy would have to match PHP on its own.
- *Guessing types from a profile or from doc comments.* A wrong guess would
  change what the program prints.

## Measurements

`rustc -O` on an Apple M-series laptop, sizes from `nm`. The compiled bodies
are linked against stand-in helpers that do nothing, so the helper column is
the estimate of the budget's table, not a measurement.

| Script | Bodies | Bytes | Without `run` | `drop_in_place` calls | Helpers (estimate) |
| --- | --- | --- | --- | --- | --- |
| `bench-calls.php` | 17 | 8,920 | 324 per body | 0 | 5,488 |
| `bench-framework-patterns.php` | 9 | 8,776 | 467 per body | 0 | 5,308 |

`run` is each benchmark's whole main loop (63 and 158 operations): 3,744 and
5,044 bytes.

A body takes about twice what the estimate of `128 + 18 * operations` says, so
the first build of a program selects too much. The second build, with measured
sizes, does not.

There is no speed measurement yet, because nothing runs these bodies but the
tests.

## How it is tested

The tests run the generated code in a small strict machine and compare its
output, destructor order and traces included, with Phera and PHP 8.5. They
repeat each script once per helper call, with that one call declined, so that
every exit a script can reach is taken, and check each time that every
reference count ends at zero.
