# AOT 2.0 bodies run inside the virtual machine, and only where they are expected to gain

> Builds with a profile no longer choose by expected gain: see
> [the later decision](2026-12-20-with-a-profile-every-function-that-ran-gets-a-compiled-body.md).

- Date: 2026-12-15
- Area: Speed and method
- Decided by: Measurement

## Decision

`phera build` now adds the bodies of the second generator (see
[the decision about them](2026-12-15-aot-two-bodies-work-on-copy-words-and-leave-through-one-exit.md))
to the executable, and the virtual machine runs them. The earlier plan was to
wait until the interpreter's registers are one-word values. That rewrite made
every array, property and built-in call convert its values and lost 9% on
Laravel, so the host converts only where control enters and leaves a body.

- **The host is `crates/vm/src/aot2/`.** `heap.rs` is a table of cells with
  32-bit numbers; strings the whole process shares have a number of their own
  and take no cell. `frames.rs` turns waiting bodies into ordinary call frames,
  only when somebody can look at them. `world.rs` links the program's numbers
  to what the request has loaded.
- **What has no compiled form does not end a body.** The instruction runs in
  the interpreter, in a frame made for it, and the body goes on
  (`bridge.rs`). Before, one such instruction lost the whole function.
- **A build compiles a function only if it expects a gain**
  (`crates/native-gen/src/aot2/worth.rs`). A saved fetch counts for, and
  entering a body, calling a function without one, and running an instruction
  in the interpreter count against it. Bodies that call each other are judged
  together. With a profile, how often each function ran decides; without one,
  loops count eight rounds. `--aot2-all` compiles everything, to test it.
- **Where Tier 2 has a faster kernel, it keeps the function.** Recursion on
  integers is one: such functions get no native code of either generator.
- **A frame the host cannot take goes to Tier 2.** Native code calling back,
  or a body that had to leave in the middle of a loop, would otherwise end in
  plain interpretation: that made `mandel` in `Zend/bench.php` four times
  slower.
- **Names are checked while the program runs.** If a file declares a function
  or class that changes what a name in the program means, the machine stops
  entering bodies. Calls like `strlen()` in a namespace that ran until then
  keep the global function, as in PHP.

## Why

With every function compiled, Laravel became 28% slower although the
interpreter did half its former work. A request there consists of short
functions that pass objects and strings to library code. Each such step makes
a frame, changes the form of the arguments and counts references twice, and
that costs more than a hundred saved fetches. Loops over numbers, strings and
array elements are the opposite: they stay inside a body and run up to six
times as fast.

## Turned down

- *Compiling the most called functions up to a size budget.* That is the
  version that lost 28%. The selected bodies now take less than the smallest
  budget tried, so the budget no longer decides anything on Laravel.
- *Keeping a body that meets an instruction it cannot run on its own, and
  leaving for the rest of the function.* Rebuilding the frame costs as much as
  the bridge, and nothing after it is compiled.
- *One-word registers in the interpreter first.* See above.

## Measurements

PGO and LTO builds, CPU 0, against the commit before. The decision pays for
itself on computing code only; a Laravel request does not change.

| Workload | Cycles before | Cycles after | |
|---|---:|---:|---:|
| Laravel 13, JSON API, per request | 66.5M | 66.4M | -0.2% (65.90 → 66.03 requests/s) |
| `bench-fib.php` | 227M | 34M | -85% (the Tier 2 kernel) |
| `bench-function-loop.php` | 321M | 48M | -85% |
| `bench-framework-patterns.php` | 994M | 531M | -47% |
| `bench-function-objects.php` | 343M | 238M | -31% |
| `Zend/bench.php` | 360M | 347M | -4% |
| `bench-calls.php` | 908M | 891M | -2% |
| `bench-array.php` | 123M | 122M | -1% |
| `bench-objects.php`, `bench-methods.php` | 308M, 893M | 317M, 920M | +3%, +3% |

The last two get no bodies. Their time is all in Tier 2's `run_fast`, which did
not change but has another share of the training run that the compiler's
profile comes from.

On Laravel 13 functions get a body, and the bodies take about 0.1% of the
cycles. The same build with every function compiled was 28% slower.

## How it is tested

`aot2_host` runs generated code in the real machine and compares it with the
interpreter and PHP 8.5: calls by name, spreads, `clone`, magic methods,
references, autoloading, arithmetic at the limits of each representation, and
declarations the build could not see. Outside the repository, 3,419
scripts from the PHPT tests and fixtures were generated the same way with every
function compiled. 2,635 have functions, 1,715 of those entered a body, and
all printed what the interpreter prints.
