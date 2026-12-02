# Runs of `Clear`s become one `ClearSet`

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Claude Opus 5.5 (implementation), for review by Fable

## Decision

A last compiler pass (`crates/compiler/src/passes/clear_sets.rs`) turns a
run of `Clear`s into one `ClearSet { registers: RegisterSet }`. A
`RegisterSet` is a first register and a 32-bit mask of the 32 registers
above it, and lists them in rising order.

The pass merges only `Clear`s that follow each other in rising register
order, on the same source line, with no way into the run but its first
instruction: no jump target, `catch` or `finally` entry, end of a `try`
range or method site return point inside it. A `Clear` that stays alone
stays a `Clear`, so the fusions that look for `Clear` keep working.

`ClearSet` releases its registers one after another, as its `Clear`s did:

- In the plain loop no release can make a destructor due, so the whole set
  goes in one step.
- In the guarded loop, after a release that may have queued a destructor
  (the last handle on an array, object or reference), the step stops at the
  next register that holds an array, object, resource or reference, with
  `ip` back on the `ClearSet`. The loop runs the destructor if one is due,
  and the instruction runs again, finding the registers it cleared already
  empty. Strings and numbers are released straight away: no destructor can
  tell when that happened.
- The general handler (frames wider than the 256-register window, the
  debugger) does the same with `destructors_due()`.
- Tier 2 lowers a `ClearSet` to one `Op::Clear` per register.
- `result_discarded`, the keyed-add loop fusion, constant initializers, the
  analyzer, the AOT codec (opcode 129) and its validator know it.

The instruction is the last variant of `Instruction`. `scalar_step` runs
it only on the interpreter loop's register window (`Slots::RUNS_CLEAR_SETS`),
so it joins that loop's jump table and costs other instructions nothing.
The other loops that run `scalar_step` on a plain slice (generators
resumed in place, constant initializers, the debugger's step) compile as
before and handle it where `scalar_step` falls back.

## Why

On the Laravel test app (`/api/posts`, `/api/posts/2`, `/api/hello`),
`Clear` was 591,000 of 3.42 million counted instructions (17%). 34% of the
`Clear`s are followed by another, and runs in rising order (with gaps of
up to 32 registers) hold 197,000 of them that a set saves. Runs in any
other order hold 5,000, and are left alone.

Measured against main at 244162488 (macOS, release build, `/usr/bin/time
-l`, lowest of several runs, a loaded laptop):

| Script | Counted instructions | Retired instructions | Cycles |
|---|---|---|---|
| Laravel, 60 requests | -5.9% | not resolvable: two runs of one binary differ by 1.5% a request | not resolvable |
| bench-framework-patterns | -8.1% | -0.58% | -2.0% |
| bench-generators | -6.7% | -1.09% | +1.3% |
| bench-calls (bytecode unchanged) | 0 | +0.16% | -0.7% and +1.2% in two sessions |
| the other 17 scripts and Zend/bench.php | unchanged | within ±0.1% (bench-exceptions -0.33%) | within the noise of ±2% |

Every script's output is the same as PHP 8.5's.

A `Clear` dispatch in the windowed loop costs about 8 machine
instructions, so merging saves little per instruction. What it saves is
dispatches and their indirect branches.

## Turned down

- Leaving out the `Clear`s just before a `return`, which the frame teardown
  would release anyway (128,000 of the 591,000). The teardown releases the
  locals first and the temporaries after them, so a temporary's destructor
  would run after a local's instead of before it. Releasing temporaries
  first on return would change the hottest return paths for a small gain.
- Leaving out `Clear`s of strings, as the clear-flow pass already does for
  numbers. A kept copy of a string shared with a variable makes the next
  `.=` copy the whole string. The gain could only be shown for a few
  thousand `Clear`s a request.
- `ClearRange { start, count }`: covers only the consecutive runs, 128,000
  of the 197,000.
- An arm in every copy of `scalar_step`, or the variant placed next to
  `Clear`: both changed how the in-place generator loop compiles, and
  slowed bench-generators by 5 to 6.5% in cycles, also with the merging
  turned off.
- An arm in the loop's fallback `match`, next to `FetchIndex`: one more
  compare for every instruction that falls back, +0.2 to +0.35% retired
  instructions on scripts that run no `ClearSet` (bench-array,
  bench-function-array, bench-spl).
- `clear_set` out of line: the call cost the gain on framework code.
