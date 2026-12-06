# Native bodies come in a guarded and an unguarded form, call each other directly, and leave Tier 2's functions to Tier 2

- Date: 2026-12-06
- Area: Speed and method
- Decided by: Design

## Decision

- **Two instances of every body.** A generated body is generic over
  `const G: bool` (`CompiledBody<G>`), and the registry holds both as a
  `CompiledBodyPair { unguarded, guarded, defers_to_fast_tier }`.
  `Machine::run::<GUARDED, ..>` picks one by its own parameter, so a body
  never tests at run time whether a live object has a destructor.
- **No `vm_step` in generated code.** Each lowered instruction calls its own
  `NativeAotCtx` helper (`init_static_call`, `fetch_path`, `iter_next`,
  `finally_call`, ...), which calls the same `Machine` handler as the
  interpreter's arm for that instruction (`calls/aot_steps.rs`). No
  `Instruction` value is built and no `match` over instructions runs. The
  arms `AssignPath`, `AssignPathFromLocal`, `IncDecPath`, `UnsetPath` and the
  three `finally` instructions became methods so that both callers share
  them.
- **Compiled-to-compiled calls run on the Rust stack, up to 32 deep.** When
  a call pushes a frame whose function has a body, the caller's body runs the
  callee's body directly (`call_direct_compiled` names it statically for
  `CallDirect` inside a unit; other calls look it up). On a plain return the
  callee's frame is popped and the caller goes on without leaving Rust. At
  `MAX_AOT_DEPTH` (32) the call exits with `CompiledExit::Call`, and
  `Machine::run` runs the deeper frames without Rust recursion. Every exit
  is taken for the frame on top of the stack, so an exit from any depth is
  correct.
- **Labelled blocks, not a state machine.** Forward jumps are
  `break 'bN`; only a backward jump (a loop) goes round
  `'dispatch: loop { match state { ... } }`. A function without loops has no
  loop and no state variable. `FinallyReturn` jumps to the instruction after
  one of the `FinallyCall`s with its state register, so a `try`/`finally`
  in a loop stays in compiled code.
- **Tier 2 is kept.** A lowered body (`CompiledBodyPair::lowered`) defers to
  Tier 2: outside the guarded loop, a function Tier 2 runs
  (`FastCandidate != None` and not disabled) runs as the interpreter runs it,
  and Tier 2 compiles it as before. Phase 1 marked every function with a
  body as ineligible for Tier 2. A hand-written body
  (`CompiledBodyPair::new`) still always runs.
- **`dynamic_scope` and `observes_arguments` no longer stop a function from
  being compiled.** A body keeps its locals and its argument window in the
  VM's registers, and `extract()`, `compact()`, `$$name`,
  `func_get_args()` run as VM calls on that frame, so they see what they see
  under the interpreter. Functions with more than 1,024 basic blocks are
  skipped (`TooManyBlocks`), so the generated `match` stays a size rustc
  compiles quickly.
- **`--lto fat` is the default** for `phera build --native` (with
  `codegen-units = 1`); `--lto` is accepted as a short form of
  `--native-lto`.
- **Tests run generated code.** `crates/native-gen/tests/generated_parity.rs`
  compiles the committed output for two fixture scripts and checks it against
  the interpreter and PHP 8.5: nested compiled calls, recursion past the
  depth bound (200 calls), exceptions with their lines, `debug_backtrace()`,
  `finally` with `return`, `break` and `continue`, dynamic scope, and the
  guarded loop's destructor order. `PHERA_BLESS=1` regenerates the fixtures.

## Why

Release builds on an M-series Mac, median of 5 runs, wall clock, same
machine and session. Interpreted Phera is `phera` from this branch (the base
branch's numbers were the same within 2 ms). "Before" is the base branch's
native binary (Phase 1). PHP is 8.5.12 with `-n`. Every native run (9 scripts, 5 runs each)
printed exactly PHP's output.

| script | interpreted | native before | native after (fat) | PHP 8.5 |
|---|---|---|---|---|
| bench-framework-patterns | 242 ms | 230 ms | 201 ms | 125 ms |
| bench-calls | 181 ms | 195 ms | 165 ms | 99 ms |
| bench-methods | 150 ms | 281 ms | 151 ms | 240 ms |
| bench-objects | 51 ms | 97 ms | 53 ms | 87 ms |
| bench-properties | 36 ms | 55 ms | 37 ms | 58 ms |
| bench-closures | 156 ms | 159 ms | 155 ms | 86 ms |
| bench-exceptions | 123 ms | 140 ms | 115 ms | 75 ms |
| bench-natives | 58 ms | 62 ms | 59 ms | 63 ms |
| bench-fib | 43 ms | 67 ms | 45 ms | 73 ms |

Phase 1's native binary lost to the interpreter on methods, objects,
properties and fib by up to 1.9x, because it had switched Tier 2 off for
every function with a body: the interpreter runs those four scripts almost
entirely in `run_fast` (95% of samples on bench-methods), the native binary
ran them as compiled bodies calling one helper per instruction. With Tier 2
kept, those scripts run as they do interpreted. The scripts Tier 2 does not
take are where the native code wins: framework-patterns -17%, calls -9%,
exceptions -7% against the interpreter.

Thin against fat LTO, in a second run of the same binaries (median of 5;
the interpreter column is that run's):

| script | interpreted | native fat | native thin |
|---|---|---|---|
| bench-framework-patterns | 235 ms | 199 ms | 207 ms |
| bench-calls | 176 ms | 165 ms | 171 ms |
| bench-methods | 145 ms | 150 ms | 154 ms |
| bench-objects | 49 ms | 53 ms | 55 ms |
| bench-properties | 34 ms | 37 ms | 39 ms |
| bench-closures | 150 ms | 152 ms | 154 ms |
| bench-exceptions | 119 ms | 111 ms | 119 ms |
| bench-natives | 56 ms | 57 ms | 61 ms |
| bench-fib | 40 ms | 42 ms | 48 ms |

Fat is faster on every script (by 1% to 14%), and a full build of the nine
scripts' binary took 5 min 12 s with fat against 4 min 49 s with thin, so
fat stays the default.

The 1-2 ms the native binary still loses on the short Tier-2 scripts is
start-up: an empty script takes 10.2 ms against 7.0 ms for `phera`, and 79%
of the native binary's start-up samples are in `runtime_abi_hash()`, which
builds the web and CLI extension registries and hashes them to check the
generated code against the runtime. That check is Phase 1's; making it cheap
is the next step for short scripts.

## Turned down

- Running every lowered body in place of Tier 2 (Phase 1's choice): up to
  1.9x slower than the interpreter, above.
- Not tried here: generated code that keeps PHP values in Rust locals. A
  body would then need its own handling of references, copy-on-write and
  destructor order, which the shared registers give it now.
