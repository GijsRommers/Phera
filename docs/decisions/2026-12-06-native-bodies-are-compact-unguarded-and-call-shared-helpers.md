# Native bodies are compact: one unguarded form, one out-of-line helper per instruction, and a registry fingerprint hashed once

- Date: 2026-12-06
- Area: Speed and method
- Decided by: Design

## Decision

- **Only the unguarded form is compiled by default.**
  `CompiledBodyPair { unguarded, guarded: Option<CompiledBody<true>>,
  defers_to_fast_tier }`. `phera build --native` emits
  `CompiledBodyPair::lowered(f::<false>)`; `--emit-guarded` (which implies
  `--native`) also emits the guarded instance
  (`CompiledBodyPair::lowered_with_guarded`). While the guarded loop runs (a
  live object has a destructor) a function without a guarded body runs in
  the interpreter: `CompiledBodyPair::run::<true>` returns
  `CompiledExit::Interpret` at the resume point, `nested_body` does not run
  it in place, and the batch loop enters compiled code only when
  `CodeTable::has_guarded_bodies` says some body has that form.
- **One out-of-line helper per instruction, no instruction `match` in
  generated code.** `run_scalar_inst_cold` and `run_scalar_or_value_inst_cold`
  (which built an `Instruction` and ran it through `scalar_step` /
  `value_step`, pulling both switches into every caller) are gone. Each
  operation has its own `#[inline(never)]` `NativeAotCtx` method in
  `crates/vm/src/native_aot/values.rs` (registers, arithmetic, comparisons,
  concatenation, casts, arrays, increments) or `native_aot/vm_ops.rs`
  (properties, paths, calls, iteration, classes, `finally`). The value
  arms of `fast_values::value_step` became `#[inline(always)]` functions
  (`binary_value`, `assign_op_value`, `cast_value`, `fetch_index_value`,
  ...) that both the interpreter's arm and the helper call, so the two run
  the same code.
- **Only bool-sized checks stay inline.** `load_int`, `load_bool`,
  `load_null`, `set_reg` and `clear_reg` are `#[inline(always)]` wrappers
  that return a `bool` (true only in the guarded form when a destructor is
  due) around an `#[inline(never)]` writer. Overwriting a slot that holds
  no heap value forgets the old value without running drop glue; anything
  else goes through one cold `release` function.
- **The fallback for an instruction native-gen does not lower is
  `ctx.interpret_at(ip)`**, one cold call that publishes the position and
  leaves for the interpreter. `MakeReference` (`$a = &$b` and by-reference
  arguments) and `BindGlobal` are now lowered.
- **Conditions return `Result<bool, CompiledExit>`**, so a branch is one
  call and a `match` on three arms; jumps take the `Ok(u32)` of the helper.
- **A native registry carries one ABI hash per built-in inventory**
  (`NativeAbi { cli, web }`), and a process checks only the inventory it
  runs with: `run` the CLI one, `serve` the web one, other commands none.
  Each VM takes the registry only when the hash of its own inventory
  matches (`image::native_abi_matches`). Loading an inventory costs about
  1.1 ms and a plain script never loads the web one, so checking one
  combined hash cost a native binary about 3 ms at every start. A stale
  binary is still refused: `main_with_native` fails, and
  `Runtime::try_with_native_registry` checks both inventories. `.phb`
  images keep the combined `runtime_abi_hash`.
- **The registry fingerprint is hashed once.** `registry_fingerprint`
  writes every field into one `Vec<u8>` in registration order (the order
  native ids are handed out in, so a reordering is an ABI change too) and
  hashes it with `xxh3_128` instead of thousands of tiny blake2b updates
  after sorting (0.45 ms, of which blake2b alone was 0.3 ms). The tag is
  now `phera-registry-v2`, so `.phb` images built before this change are
  refused and must be rebuilt.

## Why

The A4 measurement on Laravel's `/api/v1/chirps` found the generated code
too large for the instruction cache: 98 generated bodies with 763,428 bytes
of `__text` for nine benchmark scripts, two copies of every body, and every
unlowered instruction inlining both Tier-1 switches. A native binary also spent about 3 ms more
than `phera` at startup, all of it in `runtime_abi_hash()`, which loaded and
fingerprinted both built-in inventories.

## Measurements

Apple M-series laptop, release builds, `phera build --native --lto fat` of
the nine `benchmarks/bench-*.php` scripts (plus a 50-arm `switch` probe,
left out of the totals).

| Generated code (`nm`, `phera_aot_u*` bodies) | A4 | A5 |
| --- | --- | --- |
| Bodies | 98 (49 functions, two forms) | 49 (one form) |
| `__text` bytes | 763,428 | 38,292 (19.9x smaller) |
| Average per body | 7,790 B | 765 B |
| Largest body (framework-patterns `f12`) | 109,760 + 107,904 B | 8,268 B |
| 50-arm `switch` function | - | 7,628 B |

| Startup, median of 40 | `phera` | native A4 | native A5 |
| --- | --- | --- | --- |
| `--version` | 4.76 ms | 7.67 ms | 4.86 ms |
| empty script | 5.12 ms | 7.95 ms | 6.34 ms |

Wall time, median of five; every run's output equals PHP 8.5's:

| script | phera A5 | native A4 | native A5 | PHP 8.5 `-n` |
| --- | --- | --- | --- | --- |
| framework-patterns | 235 ms | 197 ms | 194 ms | 118 ms |
| calls | 175 ms | 161 ms | 162 ms | 95 ms |
| methods | 144 ms | 147 ms | 145 ms | 234 ms |
| objects | 48 ms | 50 ms | 49 ms | 83 ms |
| properties | 33 ms | 35 ms | 34 ms | 54 ms |
| closures | 151 ms | 149 ms | 154 ms | 82 ms |
| exceptions | 118 ms | 112 ms | 115 ms | 71 ms |
| natives | 56 ms | 56 ms | 54 ms | 59 ms |
| fib | 40 ms | 43 ms | 40 ms | 69 ms |

Speed is level with A4 within 3%: closures and exceptions are 2 to 3% slower
in eleven-run medians (helpers that were inlined are now calls), the rest
equal or faster.

## Not done

- The 50-arm `switch` probe runs slower as native code (149 ms) than in the
  interpreter (134 ms); its by-reference parameters and per-arm helper calls
  are the next thing to look at.
- Instructions that only the VM's asynchronous slow handler runs (`Echo`,
  the `Isset*` family, `BindStatic`, `MakeClosure`, ...) still leave for the
  interpreter through `interpret_at`; they cannot run in place, because that
  handler runs outside `Machine::run`.
