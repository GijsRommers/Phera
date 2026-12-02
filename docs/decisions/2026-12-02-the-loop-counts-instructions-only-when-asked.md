# The interpreter loop counts instructions only when asked; the trip out of the scalar loop still stays

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **The plain loop keeps no instruction counter.** `Machine::run` takes a
  second parameter, `COUNT`. The counted copies (`run::<_, true>`) run out of
  line through `run_counted` only while `Vm::count_instructions` is set, which
  `PHERA_INSTRUCTION_COUNT` turns on (`phera_vm::instruction_count_requested`,
  read once per process). `phera run` prints the same counts as before:
  11,013 on a small loop script, 5,028,789 on `Zend/bench.php`.
- `Vm::executed_instructions` is exact only while counting is on. Without
  it, Tier 2 and the generator fast path still add their own counts, but the
  Tier-1 loop adds nothing.
- **The trip from the scalar loop to `step` stays as it is**, as
  `2026-11-22-the-trip-out-of-the-scalar-loop-stays.md` decided. Two more ways
  of making it cheaper were built and measured, and both were reverted (below).
- **The instruction fetch keeps its bounds check.** In safe Rust, indexing
  `instructions[ip]` checks the bounds just as `get(ip)` does, and on arm64 the
  check is one compare and one predicted branch (`cmp x23, x22; b.hs`). An
  end-of-code sentinel saves nothing unless the check can be removed, and that
  needs `unsafe` or a code layout the compiler can prove in bounds. The scalar
  loop's register window does this for registers (a fixed array indexed by a
  `u8`), but code of every length cannot be laid out that way.

## Why

Measured on an M-series Mac, release build with fat LTO, against main
`15f01c401`:

| | `/api/hello` | `/api/posts?page=2` | 20 scripts + `Zend/bench.php` (instructions) |
|---|---|---|---|
| Counter only under `COUNT` (kept) | -0.78% | -0.83% | -0.56% in total; none up by more than +0.03% |
| `FetchIndex` as an arm of the first match, so that nothing stands between the two jump tables | -0.15% | -0.17% | +0.03% in total; `bench-exceptions` +0.37% |
| `Step::Done` goes back into the frame without reloading the function's code and register count | -0.26% | -0.46% | -0.13% in total; `bench-closures` +1.70%, `bench-generators` +1.59%, `bench-exceptions` +1.18% |

The routes are instructions per request (`cpu-per-request.py`: 200 forked
requests, one worker, 4 to 8 alternating pairs). The scripts are the lowest of
three whole runs. The last two rows are against the first row's build.

On arm64 the counter was not on the stack, as it was in the x86 profile that
asked for this work, but it still cost two instructions per instruction (an
`add` and a `mov` in the dispatch head). The loop's head is now 11
instructions: the code address, `ip + 1`, the tag load, the range check, and
the jump table. `run::<false, false>` is 22,272 bytes, down from 23,104.

The second jump table is about 12 instructions away from the first: the
`FetchIndex` test, the reload of four spilled frame values, the tag reload,
and the range check. LLVM merges two switches on the same value only when the
second one comes first in its block. Moving `FetchIndex` into the first match
did not make that happen. It put a compare in front of every scalar
instruction instead, and `array_index_step` became a call. Skipping the
reload of the function's facts helped the routes but made the call-heavy
scripts worse: the loop nesting changed how the frame switch compiled.

## Turned down

- `FetchIndex` handled before the scalar step (row two): mixed results, and a
  compare on every scalar instruction.
- A frame loop inside the frames loop for `Step::Done` (row three): call-heavy
  scripts rose by up to 1.7%.
- An end-of-code sentinel in place of `get(ip)`: it removes nothing in safe
  Rust, and it would need a compiler change for a gain of at most one
  predicted branch.
