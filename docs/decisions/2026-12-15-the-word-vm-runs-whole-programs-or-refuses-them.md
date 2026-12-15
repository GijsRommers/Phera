# The word VM runs whole programs on 8-byte values, or refuses them

- Date: 2026-12-15
- Area: Speed and method
- Decided by: Design

## Decision

A second interpreter lives in `crates/vm/src/word_vm/`. It runs the word
operations (`WordOp`, 8 bytes) that the compiler already makes. Tests run this standalone engine
alongside the general VM. The [hosted mode](#hosted-mode) uses the same
compact instruction format in the general VM's existing request loop.

- **A value is one `Copy` word** (`WordVal`): a number, a short string, or the
  kind and index of something on the heap. The heap is a set of flat tables,
  one per kind, with the reference counts in an array of their own. Nothing is
  freed by Rust's `Drop`; the VM counts, so a forgotten value shows up as a
  table that is not empty at the end. The tests check that after every run.
- **One loop** (`WordVm::run`) has the common path of each operation. Anything
  else, such as a conversion, a warning or a magic method, is in a function
  outside the loop. The loop has to stay under 28 KiB of machine code without
  one call of `drop_in_place`.
- **Arguments are written where the callee wants them.** The registers of all
  functions are one stack. A call puts its arguments behind the caller's
  registers, and they are the first registers of the callee's frame.
- **94 built-ins are called without a frame.** A kernel takes up to three words
  and returns a word. It can decline, before it has done anything. The call
  then goes through the extension's ordinary function, on converted values.
- **A method call remembers two classes** in the linked code, next to the
  operation. A third class is looked up in the class's table.
- **What it does not support, it refuses.** A program with a generator is
  refused before it starts; a rare case met on the way ends the run with
  `Unsupported`, and what it printed is thrown away. The rule is PHP's result
  or none at all; anything else is a defect (see *Measurements* for how many
  are known).
- **The kernels are bound in `crates/runtime/src/word_vm_host.rs`**, because
  the extensions depend on the VM and not the other way around.

Refused: traits and enums, generators and fibers, `eval` and `include`,
property hooks, autoloading, `class_alias`, classes that extend a class of an
extension, objects of the program given to a built-in of an extension, `foreach`
by reference over an object, named arguments for built-ins, `$GLOBALS` as a
whole, deprecated constants, and more of the same size.

## Why

In the general VM a value owns what it points at, so every register that is
overwritten or left behind is code that may free something. That code is most
of its loop. Words that are copied freely leave one place where a value dies.

## Turned down

- *Changing the general VM step by step.* Its registers and its helpers
  assume values that own.
- *Falling back to the general VM in the middle of a run.* Objects, references
  and the open calls would have to be converted both ways, and their
  destructors must still run once and in order.
- *Guessing when something is not supported.* A wrong result is worse than a
  refusal, because nobody sees it.
- *Hosting the native bodies of AOT 2.0 here* (`Aot2Runtime`). `native-gen`
  depends on the VM, so the VM cannot implement its trait without a new crate
  between them.

## Measurements

Apple M-series laptop, release build, the shortest of seven runs. Starting up
is not timed, reading and compiling the file is.

| Benchmark | General VM | Word VM | Speedup |
|---|---:|---:|---:|
| bench-calls | 147.0 ms | 90.9 ms | 1.62x |
| bench-framework-patterns | 191.8 ms | 136.8 ms | 1.40x |
| bench-array | 17.2 ms | 14.2 ms | 1.21x |
| bench-properties | 27.0 ms | 23.6 ms | 1.14x |
| bench-exceptions | 105.9 ms | 96.2 ms | 1.10x |
| bench-objects | 43.2 ms | 41.0 ms | 1.05x |
| bench-value-allocations | 314.5 ms | 306.2 ms | 1.03x |
| bench-function-array | 24.7 ms | 24.9 ms | 0.99x |
| bench-methods | 137.2 ms | 161.9 ms | 0.85x |
| bench-typed-objects | 64.5 ms | 76.8 ms | 0.84x |
| bench-function-objects | 49.7 ms | 61.7 ms | 0.81x |
| bench-object-sort | 182.6 ms | 262.3 ms | 0.70x |
| bench-arithmetic | 25.1 ms | 45.7 ms | 0.55x |
| bench-fib | 35.4 ms | 63.8 ms | 0.55x |
| bench-closures | 63.1 ms | 117.4 ms | 0.54x |
| bench-function-loop | 38.6 ms | 84.3 ms | 0.46x |
| bench-hierarchy | 15.2 ms | 47.7 ms | 0.32x |

**Faster on 7 of the 17, slower on 10.** It wins where a program calls
built-ins and moves values around. It loses on short loops over numbers and on
small functions: the general VM has a second tier with loops made for those
(`fast.rs`), and the word VM has one loop for everything. It should not replace
the general VM before that is solved.

PHP's own tests (`Zend/tests` and `ext/standard/tests`, as plain scripts) ran on
both interpreters and on PHP. The word VM printed what PHP prints for 3,681 and
refused 3,261. On 25 it alone differed from PHP, all in rare places: the text
of a message, the order of two warnings, or an error handler that changes the
variable being written. On 382 the general VM differed from PHP too, many of
them because the output has a random value, a time or a path in it. No run
left a value on the heap.

`WordVm::run` is 23,024 bytes and has no call of `drop_in_place`.

## How it is tested

`crates/runtime/tests/word_vm_parity.rs`:

- programs written for this, whose output was recorded from PHP 8.5, on both
  VMs; they run all 94 kernels;
- every fixture of the repository: the output is the expected one, or the
  program is refused. Files that differ are listed with their reason in
  `known-differences.txt`, and at least 1,450 must be equal;
- the benchmarks give the same output on both VMs;
- nothing is left on the heap after any of them.

The limits on the loop and the table above are ignored tests, for a release
build.

## Hosted mode

To try the compact instructions on a multi-file application, build the CLI
with the experimental `word-vm` feature. Run these commands from the Phera
checkout, substituting the application's public directory.

```sh
cargo build --release -p phera-cli --features word-vm
target/release/phera serve --workers 1 --preload /path/to/app/public
```

The feature also applies to CLI scripts. Use a standard build without
the feature to return to the original dispatch loop.

For coverage, use a separate diagnostic build. The `word-vm-stats` feature
enables `word-vm` and adds per-instruction counters. Set the environment
variable to print them to stderr. The regular `word-vm` build used for
timings removes both the counters and the reporting code.

```sh
cargo build -p phera-cli --features word-vm-stats
PHERA_WORD_VM_STATS=1 target/debug/phera serve --workers 1 --preload /path/to/app/public
```

The compiled file shares a compact view across requests. Each 8-byte
instruction keeps its source position, including jump targets and the
positions where AOT code resumes. The original code stays available for
operations with wide operands and for PHP semantics handled by the host.
This costs additional memory for functions that execute.

The hosted path executes loads, moves, assignments, clears, branches and
numeric operations on the current frame. The arithmetic kernels use
8-byte immediate values. Objects, references, arrays and strings stay in
the request's existing storage. The host owns the stack, autoloader,
extension calls, diagnostics and destructor queue. A declined operation
has made no change, so the host can execute it once at the same position.
The standalone engine's separate heap, fused instructions and file-level
admission rules are independent of this mode.

For each completed request, `windowed` counts instructions entering the
fixed register window loop and `completed` counts those handled directly
by compact dispatch. These exclude compiled bodies, specialized loops,
wide frames and the separate debugger and instruction-counting loops.
The ratio measures coverage. Use end-to-end timings to measure speed.

### Profile-guided builds

The release script accepts `--word-vm` for both compiler passes. To
compare the two interpreters, give each build its own output directory
and train them with the same workloads.

```sh
CARGO_TARGET_DIR=target/standard bash .github/scripts/build-pgo.sh
CARGO_TARGET_DIR=target/compact bash .github/scripts/build-pgo.sh --word-vm
```

By default both commands run the project's CLI and HTTP training suite.
To train on a local application, add `--train-with ./train-app` to each
command. The executable receives the absolute path of the instrumented
interpreter as its only argument and runs from the repository root.
It replaces the built-in training suite. Use a disposable application
database, keep `LLVM_PROFILE_FILE` in the environment, validate responses
and stop workers cleanly before exiting. A nonzero exit stops the build.
Measure separate requests after training and check unrelated routes too.
