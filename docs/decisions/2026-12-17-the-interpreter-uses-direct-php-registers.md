# The interpreter uses direct PHP registers

- Date: 2026-12-17
- Area: Speed and method
- Decided by: Measurement

## Decision

Phera uses one general PHP interpreter. A register holds a 16-byte
`Option<Value>`, so native handlers can borrow an argument window as a
contiguous slice. CLI scripts, web workers and applications built by
`phera build` use the same interpreter for PHP execution and AOT fallback.

We removed the standalone Word VM, hosted compact dispatch, packed
register storage and the associated statistics. Remove `word-vm`,
`word-vm-stats` and `packed-registers` from build commands and generated
project manifests. The PGO script no longer accepts `--word-vm` or
`--packed-registers`. The `neon` feature still selects the call optimizations
and AOT class queries. It uses the same interpreter.

The existing Tier 2 accelerators still specialize hot loops and recursion.
AOT still uses eight-byte words internally. It lowers bytecode through
`WordOp` and moves PHP values between the compiled heap and interpreter
registers when a call crosses that boundary.

### Rebuild existing applications

Regenerate both the bytecode image and the native code with the same
compiler. Discarded compound assignments can now use fewer temporary slots,
constant `xor` expressions can fold during compilation, and typed reference
returns can read a local before binding it. Falling off the end of a typed
function can emit `ReturnMissing`.
Generated bodies depend on both register numbers and instruction offsets.
The image and native registry hashes now include bytecode revision 6 for
inline guarded calls or 7 for split fallbacks. An older image must be rebuilt
even when the PHP sources have not changed.

## Why

Eight bytes described only the slot. The packed interpreter also needed
a pool of addressable PHP values for strings, arrays, objects, resources,
references and some numbers. A native call with several arguments could
require a temporary array of decoded PHP values. The extra ownership and
conversion work outweighed the smaller slots on the workloads below.

## Measurements

These historical measurements used the original dispatch loop for the
packed variants to isolate the cost of storage.

On Hades, one worker ran Laravel 13.42.0 with SQLite on CPU 0. nginx handled
gzip on CPU 1. Eight connections requested `/api/v1/chirps` for three warm-up
seconds and five measured seconds per trial. Each of seven rounds rotated the
order. The table gives medians. Instructions and cycles come from `perf stat`
on the server process, divided by completed requests.

| Configuration | Requests/s | Million instructions/request | Million cycles/request |
|---|---:|---:|---:|
| Previous VM with shared words | 63.29 | 132.78 | 69.19 |
| Direct VM | 63.04 | 135.50 | 69.53 |
| Packed VM | 49.92 | 182.39 | 88.22 |
| Previous AOT with shared words | 65.95 | 128.03 | 66.30 |
| Direct AOT | 66.30 | 130.20 | 66.11 |
| Packed AOT | 52.12 | 175.47 | 84.33 |
| FrankenPHP with Octane | 133.94 | 67.96 | 32.66 |

The two VM builds used the same profile training workloads, excluding the
timed URL. The AOT builds trained on the timed URL. Compare each layout with
its counterpart within the same mode. Both direct results are within 1% of
the corresponding previous build. The packed versions lose about 21% of
throughput against their direct counterparts. Closing the gap with Octane
requires reducing work per request even in the direct interpreter.

### Instruction and register choices on 2026-12-17

The follow-up on Hades compared complete PGO builds. The direct and packed
controls used the same source revision. The compact instruction build with
direct registers also included changes to argument handling. These figures
measure the builds together with their optimizations. They cannot isolate
the cost of an individual instruction or register.

| Build | CLI elapsed time relative to direct | CLI instructions relative to direct | HTTP throughput relative to direct | Laravel VM requests/s | Laravel AOT requests/s |
|---|---:|---:|---:|---:|---:|
| Standard instructions, direct registers | 1.00× | 1.00× | 1.00× | 60.42 | 59.94 |
| Compact instructions, direct registers | 1.08× | 1.10× | 1.00× | 53.67 | 55.65 |
| Compact instructions, packed registers | 1.16× | 1.18× | 0.98× | 49.68 | 49.94 |

Relative numbers are geometric means of per-case median ratios. The CLI
set included 37 interpreter cases and seven runs with a generated registry,
including Zend's benchmark. Some scripts appear in both modes. The HTTP
set covered `/plaintext`, `/json`, `/db` and `/fortunes`. The two Laravel
columns use the list route above with three paired rounds of four measured
seconds each. PGO training included the measured routes. Octane served
132.92 requests/s in this run.

### Follow-up on direct registers

A second comparison on the same host used the earlier direct build as
the control. Both builds had their own training profiles and matching
generated code. The revised build borrows native inputs, resumes nested
argument sends in the same loop and avoids loading the native-call context
before every scalar operation. It also shares eligible dense arrays in
`array_values()` and copies live aliases when renumbering a map.

| List route | Requests/s | Million instructions/request |
|---|---:|---:|
| Earlier direct VM | 62.41 | 132.67 |
| Revised direct VM | 62.90 | 132.49 |
| Earlier direct AOT | 62.44 | 131.41 |
| Revised direct AOT | 61.39 | 131.10 |
| FrankenPHP with Octane | 133.41 | 68.40 |

These are medians of three trials. The VM group was rerun after background
tests finished. Across the 44 CLI cases the geometric mean elapsed time
fell 0.06%. Throughput on the four HTTP controls fell 0.69%. Ten additional
paired interpreter runs showed 16.4% less time on value allocations and
5.8% more on Mandelbrot. Both Phera modes still execute nearly twice as
many instructions per list request as Octane.

### After removing compact dispatch

The final comparison used the preceding direct build as the control,
with the same training workloads, routes and trial lengths. Both builds
ran the direct interpreter. The candidate also corrected warnings for NaN
conditions and typed returns. LLVM discarded profile counts for two
compiler functions that changed after training. CLI timings include source
compilation.

| List route | Requests/s | Million instructions/request |
|---|---:|---:|
| Before removal, VM | 62.91 | 132.78 |
| After removal, VM | 62.37 | 132.12 |
| Before removal, AOT | 61.65 | 131.13 |
| After removal, AOT | 61.66 | 130.68 |
| FrankenPHP with Octane | 134.19 | 68.02 |

Across 44 CLI cases the geometric mean elapsed time fell 0.01%. The
four HTTP controls gained 0.45% in throughput. Some cases regressed.
In 14 additional rounds a method accepting two strings, an array and
an object took 5.2% longer, with 0.2% more instructions. The results
support maintaining one interpreter. They show no overall speedup
from removing the experimental code.

### Where short method calls spend instructions

On the retained direct VM, Intel Processor Trace showed a repeating
960-instruction loop for `$sum += $r->plus($x, $v)` and 164 instructions
for `$sum += $x + $v`. The method took two typed integers and returned
their sum as an integer. A `try/finally` around both loops kept them in
the main interpreter. PHP 8.5 CLI used OPcache with JIT and Xdebug off.
Four consecutive repetitions of each instruction stream matched. Separate
`perf stat` runs at 2,000 and 202,000 iterations confirmed the differences.

| Additional work per method call | Phera VM | PHP 8.5 CLI |
|---|---:|---:|
| Instructions | 796 | 229 |
| Retired loads | 239 | 94 |
| Retired stores | 125 | 28 |
| Retired branches | 143 | 44 |

Of Phera's 796 additional instructions, 360 ran in `call_method`, 428
in `Machine::run` and eight in the value drop routine. The trace contained
100 additional writes through the native stack pointer, including pushes
and machine calls. Of those, 60 occurred in the main loop and 40 in method
entry. The same 24 store instructions ran on both the switch to the callee
and the switch back. These writes are distinct from PHP register storage.
The count applies to this compiled loop on x86-64. It cannot be extrapolated
to every Laravel call.

An experiment bound the frame flags, window size and up to two source
registers when a method site resolved. It reduced this probe to 761 extra
instructions, but the main loop still executed all 428. The Laravel list
used 0.4% fewer instructions in the VM and 0.5% fewer in AOT. Across 20
additional paired trials, median reflection attribute time rose 4.5% and
Mandelbrot time rose 1.7%. We reverted the experiment and kept the
`resolved_method_window` fixture.

### Why fewer stack writes can still cost more cycles

We tried passing the frame by reference and opening the scalar register
window only when the first instruction could use it. The two-argument
probe fell from 100 to 76 extra stack writes per call. Reusing the regular
register writer for returns also eliminated the call to drop an integer.
Together the changes reduced the probe to 752 extra instructions. Laravel
list throughput rose 3.6% in the VM and 5.7% in AOT.

The [method argument probe](../../benchmarks/probe-method-arguments.php)
exposed a regression. It alternates three and four arguments to the same
method. Across ten additional paired runs, median time rose from 82.28 to
97.91 ms. We reverted both changes. The `method_switch_reentry` and
`returned_value_lifetime` fixtures preserve the PHP 8.5 checks.

The instruction trace showed that copying an argument wrote its tag and
payload separately to the native stack and then loaded all 16 bytes at
once. The CPU can stall on this load because neither store covers it.
We tested assigning the duplicated value directly to the empty parameter
slot, leaving the reference check, type check and rollback in place. The
two-argument trace lost both temporary reloads. Additional instructions
rose from 796 to 799, while additional cycles fell from 201 to 185.

On the three- and four-argument probe, blocked loads per call fell from
8.31 to 4.63 after subtracting the inline control. Median time fell 7.7%
over 20 paired runs. The Laravel list gained 1.7% in the VM and 1.2% in
AOT. Mandelbrot took 1.6% longer. It never entered the method handler.
Rebuilding the control with the same profile data reproduced the
Mandelbrot slowdown in 18 of 20 pairs. The two main scalar routines had
the same instructions after normalizing addresses. The cause remains
uncertain. We reverted the argument change and kept the probe. Compare
cycles and `ld_blocks.store_forward` where available when changing the
copy again.

## Executing a short method without building a frame

The existing method site can describe a side-effect-free path through a
method. The main interpreter and Tier 2 share the checks for straight-line
integer arithmetic. Resolution proves that every operand has a value,
including any omitted parameters with literal integer defaults. Both tiers
read actual integers from their own registers and keep intermediate results
in a fixed array. Both tiers also handle a single addition, subtraction
or multiplication of a plain integer property by an integer literal.
A reference, coercion, overflow, invalid shift or zero
divisor sends the original call to ordinary frame entry before anything
has been consumed. This preserves the frame for warnings and exceptions.

The main interpreter can also read a ready late-bound class constant or
finish a property iteration when the declared slot contains an empty
array. It checks the current value on every call. A failed specialization
can switch that target back to ordinary frame entry, so repeated visits to
a populated array pay for the speculative check once. The receiver class
and calling scope stay on the existing site record.

In the main interpreter, a two-integer method added 464 instructions over
the equivalent inline loop, down from 796. Intel Processor Trace counted
69 stack writes and 57 stack reads per call, down from 100 and 77. A
late-bound constant getter fell from 1,189 to 454 instructions. An empty
iteration fell from 1,654 to 421. A one-element iteration took 2,806
instructions, up from 2,802. These measurements subtract a matching loop
and use a caller with a `finally` block to exercise the main interpreter.
The [method probes](../../benchmarks/README.md) also exercise Tier 2 and
the transition from empty to populated arrays.

## Measuring the method and generator changes

The scalar interpreter now compares a float directly with an integer
literal for ordered branches. Every signed 32-bit literal has an exact
double representation. Strict equality continues to distinguish the two
types. A generator that immediately clears the result of a yield can
skip copying the sent value. It still advances the original instruction
pointer, counts the clear, and checks for pending releases before publishing
the next item.

On the same host, the PGO build with these changes and the preceding
method changes ran the 35 VM workloads excluding `probe-*.php` in 2.3%
less time by geometric mean. Seven CLI runs with the compiled registry
enabled averaged 0.2% less time. These comparisons use medians of three
and five rounds respectively and include process startup. In 20 further
alternating pairs, objects took 38.6% less time and Mandelbrot took 12.1%
less. The reflection attribute probe took 3.8% longer, value allocation
1.7% longer, the Carbon parent-format probe 1.4% longer and the queue
worker 0.8% longer. The generator change reduced instructions by 2.6%
and took fewer cycles in 17 of 18 paired runs against the build immediately
before it. Its median L1 instruction cache misses rose from 0.31 million
to 13.60 million. Investigate these regressions before release.

For the Laravel list request, three rotated rounds with a single worker,
eight connections, the same SQLite database and byte-checked responses
gave the following medians. CPU counts are retired user instructions per
request. PGO training included the measured routes.

| Engine | Requests/s | Millions of instructions |
|---|---:|---:|
| VM before | 61.39 | 132.07 |
| VM after | 61.67 | 131.12 |
| AOT before | 61.39 | 130.32 |
| AOT after | 61.94 | 129.58 |
| FrankenPHP Octane | 133.95 | 68.02 |

Most of the request still runs through the interpreter in both modes.
The AOT image contained 13 whole-function bodies. A separate diagnostic
run reached nine of them. The method probes exercise a narrow slice of
the call mix, so their gains do not predict the request rate.

## Computed string arguments

We tested joining two literals around a ready public class constant in
one allocation, then borrowing the string for a native call. The first
version reopened the register window on each sequence entry. The second
kept the window open and borrowed the constant from its owner. Both
preserved the scratch registers so a declined call could resume after
the join. Neither version shipped.

In 32 additional rounds the second version reduced the median time for
the loop with a handler from 90.30 to 75.07 ms and cut instructions by
16.4%. On the same Laravel list setup as above the VM went from 61.92
to 62.93 requests/s. AOT went from 62.19 to 62.14 and Octane reached
133.18. On 20 further paired runs, `b_hooks` took 4.2% longer,
`function-objects` took 2.3% longer and `json-crypto-regex` took 2.4%
longer. The instruction counts on those workloads changed by less than
0.4%. We reverted the change and kept `probe-native-string.php` and the
`guarded_join_*` PHP tests.

## Where calls still cost instructions

Before optimizing forwarding methods, `benchmarks/profile-calls.py` measured the following
median additional user instructions per operation across five paired
rounds. PHP 8.5.13 ran with CLI OPcache enabled and the JIT disabled.

| Expression | Control | Phera VM | PHP 8.5 |
|---|---|---:|---:|
| Declared property | Local | 197 | 32 |
| Two-argument function | Inline sum | 492 | 179 |
| Two-argument method | Inline sum | 464 | 229 |
| Forwarding method | Direct method | 952 | 206 |

Intel Processor Trace on the same operation showed that the forwarding
method added 487 instructions in `call_method`, 427 in `Machine::run`,
30 in `finish_leaf` and eight in value cleanup. Both calls used the
unguarded loop. These counts include inlined work. They describe the
cost of one extra level of forwarding and do not measure how frequently
that pattern occurs on an HTTP request.

## Forwarding methods

The VM can evaluate one level of `return $this->method($a, $b)` using
the caller's registers. The call site still names the wrapper. Resolution
checks the inner method against the receiver's runtime class in the
wrapper's declaring scope. Each parameter must be forwarded exactly once,
in its original position. A simple declared property read, a unary builtin
or a checked integer expression can finish this way. Direct calls to
single-builtin methods also borrow their input. Tier 2 shares the integer
plan. The AOT compiler and its calling convention are unchanged.

A method that sets an integer property or updates it with `+=`, `-=` or
`*=` can also run directly or through one wrapper. Both methods must
accept the exact integer and have a void or undeclared return type.
The VM resolves a plain writable property in the writer's scope and
checks that the slot still holds an integer. A reference, hook, missing
slot, readonly property or overflow requires normal PHP execution.
All checks precede the store so the VM cannot apply a write twice.

An arithmetic chain reads its operands directly only when data flow proves
that every parameter is consumed once and no write replaces an unread
operand. The operations run in PHP order, including subtraction and modulo.
Other supported integer expressions keep their temporary registers. A
reference, coercion, overflow, uninitialized property or observable call
can require both PHP frames. In that case the VM enters the wrapper with
the original inputs. A scheduler yield or a temporary frame limit leaves
the resolved plan available for later calls.

In the two-argument addition probe the direct method went from 464 to
392 instructions over the inline sum. Its wrapper added 15 instructions,
down from 952. Intel Processor Trace counted three additional stack writes
for the wrapper, down from 106. The combined cost was 407 instructions
against 435 for PHP 8.5.13. The full loop iteration still took 571
instructions in Phera and 533 in PHP, including 164 and 98 respectively
for the inline loop.

The following rows isolate the wrapper by subtracting a call to the
same inner method in each of five rounds of `profile-calls.py`. Counts
are median additional user instructions, rounded to the nearest integer.

| Forwarded operation | VM before | VM after | PHP 8.5.13 |
|---|---:|---:|---:|
| Integer addition | 952 | 15 | 206 |
| Property getter | 864 | 158 | 140 |
| String length | 840 | 90 | 174 |
| Integer property update | 843 | 19 | 142 |

## Laravel after the call changes

The following measurements compare the direct builds before and after the
forwarding, iteration and callback changes. The list route ran behind
nginx with gzip, one application worker pinned to CPU 0 and eight
connections. Each row gives the median of three rotated trials with
three seconds of warmup and four seconds of measurement. Both Phera
builds used ThinLTO, profile-guided optimization and the same generated
Laravel bodies. Training included the measured routes. The control used
its earlier profile. Every trial checked the HTTP status and decompressed
response against the 13,685-byte PHP output before and after timing.

| GET `/api/v1/chirps` | Requests/s | M instructions/request | M loads | M stores | M branches |
|---|---:|---:|---:|---:|---:|
| VM before | 61.16 | 131.04 | 39.39 | 18.05 | 25.14 |
| VM after | 62.41 | 129.86 | 39.04 | 17.82 | 24.93 |
| AOT before | 62.18 | 129.39 | 39.18 | 17.49 | 24.81 |
| AOT after | 62.38 | 129.22 | 39.15 | 17.41 | 24.78 |
| FrankenPHP Octane | 133.92 | 68.04 | 21.66 | 10.38 | 12.52 |

These are user-mode hardware counters per request. Some events overlap.
Both Phera modes still execute nearly twice as many branches as Octane.
The AOT build reached nine of its thirteen whole-function bodies during
a separate diagnostic request. Of 575 entries, 128 left early. The small
throughput change in AOT falls within run-to-run variation.

In partial Intel Processor Trace snapshots, 124 of 4,223 calls from
the interpreter loop to `call_method` reached the expression evaluator.
The AOT loop had 164 such calls out of 4,232. These totals include
other expression types and failed attempts. Most method calls still
require different handling. In a separate VM profile, the dispatch loop
including inlined operations accounted for 27.5% of instruction samples,
native sequences for 5.3%, `call_method` for 4.8% and argument window
filling for 3.8%.

### How much work must change

The VM used 70.13 million user cycles per request and AOT used 70.05
million. At the same sustained clock rate on the same core, matching
Octane would take roughly 32.7 million cycles. A 200% increase over
the current throughput would take about 23.4 million.

Separate five-second user-cycle profiles attributed 25.9% of VM cycles
and 25.1% of AOT cycles to the main loop, including its inlined code.
Even eliminating that entire cost would leave over 50 million cycles
in both modes. Generated application symbols accounted for about 1%
of the AOT samples. Both observations favor compiling more of the PHP
call graph together with its common native operations. They say little
about the speed of a particular compiler design.

For a region occupying fraction `p` of the cycles, a fourfold speedup
leaves `1 - p + p/4` of the cost if everything else stays constant.
That requires the region to cover about 71% of current cycles to match
Octane and 89% to triple throughput. Measure the region's actual cost,
including entry, exits and calls to the interpreter. Bytecode counts
alone cannot tell us whether it reaches either threshold.

### Compiling more of the call graph

We tested `--aot2-all --aot2-budget 256000` against selective compilation
with the same interpreter. This increased whole-function bodies from
13 to 319 and changed direct entries from 252 to 129. Reusing the
selective build's profile produced LLVM control-flow mismatch warnings
and 46.65 requests/s for the broader build. Retraining removed those
warnings. The following medians use the respective training profiles,
five alternating trials per build and the same list route as above.

| Selection | Requests/s | M instructions/request | M cycles | M machine calls | M L1 instruction cache misses |
|---|---:|---:|---:|---:|---:|
| Selective | 63.13 | 128.97 | 69.63 | 0.90 | 5.38 |
| Broader | 54.94 | 134.85 | 80.26 | 1.20 | 7.74 |

Both builds produced the expected PHP response. A separate diagnostic
run including warmup reached 260 of the 319 bodies. Of 78,801 entries,
2,941 exited early. The VM disabled 31 bodies. For example, `isoFormat`
exited early only once in 604 entries, but `setTimezone`, `toISOString`
and `toJSON` each exited on all 64 entries before being disabled.

Using `benchmarks/profile-regions.py` on separate user-cycle samples,
the estimated cost of the main loop fell from 17.46 to 8.50 million
cycles per request. AOT calls, frames and helpers rose from 0.24 to
22.96 million. The allocator also rose from 4.00 to 6.04 million.
Keep the selective setting. To justify another expansion, show that
the compiled region can handle common operations directly and pass
arguments between functions without repeatedly translating their values.
Measure cycles per request including all helper and interpreter work.

### Broader results

Across 41 CLI workloads, the geometric mean of the candidate's time
relative to the control fell 1.46%. Excluding the six probes it rose
0.05%. The four HTTP controls gained 0.4% to 0.7% in throughput.
Twenty alternating rounds measured 38.5% less time for the forwarding
chain, 13.0% less for the method argument loop and 11.0% less for
`bench-natives.php`.

Two sets of twenty paired rounds also showed slower cases. The
`non-aot-wave1` workload took 2.4% and 2.7% longer, the reflection
attribute probe took 2.3% and 3.3% longer, and `function-objects`
took 2.4% and 1.9% longer. Their instruction counts changed by at
most 0.3%. The reason for the extra cycles remains unresolved.

## Keyed iteration

The spectral norm benchmark exposed a separate cost in keyed `foreach`.
The VM checked every element for a loop that adds values into an array
by key. Both the interpreter and compiled code now look up the iterator
once and check the loop body only at entry or when resuming a bulk add
after a scheduler yield. If an element requires ordinary PHP evaluation,
iteration continues from that element without retrying the bulk operation.

## Native callbacks

The function table accepts borrowed name bytes. A repeated single-array
`array_map` can use the native function number from the existing callable
resolution. The first call still goes through the PHP resolver. The VM
borrows exact scalar inputs for supported pure builtins and preserves
keys. If any element needs coercion or can produce a diagnostic, it drops
the partial result and runs the original call with its arguments intact.
This keeps error handlers and callbacks on the ordinary PHP stack.

## String ownership across execution modes

The interpreter can append strings and integer digits to a plain string
register. The AOT generator uses the same ownership rule when the result
replaces its left operand. A successful append consumes that operand.
A refusal leaves it intact for the interpreter. If two registers share
one handle, the runtime builds a separate result. Two distinct handles
can also share a PHP string, so the string still separates on write.
Short AOT strings stay in their words when their combined length fits
in five bytes. Casts and native argument checks borrow existing cells.

The wider Laravel build generated 88 append sites, up from six. Five
alternating trials on the same list route gave the following medians.
Both builds selected 319 bodies and used separate training profiles.

| Wider AOT | Requests/s | M instructions/request | M cycles | M machine calls |
|---|---:|---:|---:|---:|
| Before | 54.69 | 135.09 | 80.31 | 1.195 |
| With accumulator reuse and borrowed operands | 56.44 | 131.51 | 77.70 | 1.123 |

This experiment predates the warning fix below. The same 2,941 of
78,801 entries left compiled code early in the diagnostic run. The
improvement in the wider build still leaves it behind selective AOT.

An array operand can raise a warning. The VM snapshots both operands,
converts them in order and runs the PHP error handler before storing
the result. This prevents a second conversion after a failed attempt
to append in place. If the handler throws, its own changes survive.
`append_warning_order.phpt` checks the handler's view of the target
and the final value against PHP 8.5. The generated `aot2_host` boundary
fixture covers shared strings, embedded zeros, wide integers and a
throwing `__toString`. Run `benchmarks/probe-string-accumulator.php`
to measure repeated appends to both short and shared prefixes.

## Rechecking the historical Laravel results on 18 December

The earlier five-round medians for the list route reached 65.13 requests/s
in the VM and [68.47 in AOT](2026-12-16-post-link-optimization-stays-opt-in.md).
We reran the archived `output-hot-vm` and `shrink0-hot-aot` binaries on
Hades. The latter had previously measured 68.42. Each of five rounds
rotated nine configurations through the same SQLite application, one
worker on CPU 0, nginx gzip on CPU 1 and eight connections. Each trial
warmed for three seconds and measured four. All 90 before and after probes
matched the 13,685-byte PHP 8.5.13 response for `/api/v1/chirps`. The
13,094 timed requests had no reported errors.

| Median | Requests/s | M instructions/request | M cycles/request | M L1 instruction misses/request |
|---|---:|---:|---:|---:|
| Archived VM with BOLT | 64.92 | 131.88 | 67.48 | 4.71 |
| Current VM, ThinLTO | 62.92 | 130.33 | 69.66 | 4.99 |
| Current VM, full LTO | 62.94 | 129.46 | 69.80 | 5.53 |
| Current VM, full LTO and BOLT | 67.16 | 128.60 | 65.40 | 4.54 |
| Archived AOT with BOLT | 68.18 | 127.07 | 64.10 | 4.70 |
| Current AOT, ThinLTO | 62.91 | 128.91 | 69.72 | 5.34 |
| Current AOT, full LTO | 63.61 | 128.12 | 68.94 | 5.78 |
| Current AOT, full LTO and BOLT | 66.71 | 127.30 | 65.83 | 4.76 |
| FrankenPHP Octane | 134.45 | 67.98 | 32.53 | 2.04 |

Both current modes share a benchmark executable and training profile.
Rewriting the same full-LTO binary with BOLT improved VM throughput by
6.7% and AOT by 4.9%. These are build effects. The archived binaries had
separate registries and different training profiles. The current AOT build
retired 899,000 near calls per request against 751,000 in the archived
build. These hardware counts include calls inside libraries.

Separate instruction samples attributed about 27% of VM instructions and
25% of AOT instructions to the main execution loop, including inlined
work. Method calls and argument setup in `call_method` and `fill_window`
together accounted for another 9% in each mode. Selective AOT still
executes most of this workload through the interpreter.

We excluded rebuilds with the historical LLVM profiles because
`tools/check-vm-profile.py` found no matching active loop. The refreshed
profile matched the hot loop. LLVM discarded counts for
`execute_assign_op` after the warning fix. BOLT warned about sample
volume, split SQLite functions and assembly metadata in ring. The
optimization remains opt-in.

### Wider checks

The previous ThinLTO build and the current ThinLTO build were nearly
level on Chirper (61.93 and 61.92 VM requests/s, 62.43 and 61.96 AOT
requests/s in a separate three-round comparison). The geometric mean
time over 42 interpreter scripts fell 0.5%, but rose 0.6% with the seven
probes excluded. Repeated ThinLTO checks found a 3.5% slowdown on
Mandelbrot and throughput losses of 2.8% on plaintext and 2.9% on JSON.

Against that same previous ThinLTO baseline, the full-LTO build with
BOLT took 5.0% less time across the 42 scripts and 3.9% less with probes
excluded. Zend took 8.2% less time. Four rounds measured throughput
gains of 4.1% on `/plaintext`, 3.4% on `/json`, 9.9% on `/db` and 8.8%
on `/fortunes`. The two current builds each passed 7,096 PHPT cases with
17 skips and seven expected failures.

Twelve rotating rounds isolated the build effects on selected scripts.
These are median milliseconds per process, including startup.

| Workload | Previous ThinLTO | Current ThinLTO | Full LTO | Full LTO and BOLT |
|---|---:|---:|---:|---:|
| VM string accumulator | 72.54 | 45.03 | 43.29 | 42.62 |
| VM arithmetic | 41.85 | 42.05 | 45.04 | 44.77 |
| VM object sort | 324.63 | 325.70 | 325.19 | 327.03 |
| CLI methods | 440.61 | 442.79 | 456.11 | 464.07 |
| CLI framework patterns | 123.73 | 126.45 | 123.58 | 123.22 |

Most of the gain on the string probe survived with identical build
settings. Most of the arithmetic and method regressions appeared when
switching to full LTO, before the BOLT rewrite.

## Native predicate experiment on 18 December

We tried recording both continuations of a conditional jump and marking
which edges immediately cleared the test register. A native call could
then branch on a boolean, integer or null result without storing a
temporary on those edges. We also skipped writing a literal comparison
operand when the next instruction overwrote it. The test
`native_predicate_edges.phpt` covers the alias, short-circuit and
warning behavior that these changes must preserve.

With the same training procedure on both builds, the median time for
`benchmarks/probe-native-predicates.php` fell from 26.49 to 25.28 ms
over 12 rounds. The Carbon probe was nearly unchanged at 144.87 and
144.70 ms. Five rotated rounds on the list route gave 67.11 to 67.66
requests/s for the VM and 66.90 to 66.92 for AOT. Octane served 133.90.
The 50 response probes matched PHP and the 8,091 timed requests reported
no errors.

We dropped the change after repeated regressions. With the profile
correction below, the experimental build reached 68.09 VM and 68.18 AOT
requests/s against 134.24 for Octane. Geometric mean time fell 1.46%
across 42 interpreter scripts and 2.33% across seven CLI workloads
relative to the previous build. But ten rounds of the exceptions test
took 158.23 ms against 147.54 ms, a 7.2% slowdown. Before BOLT the same
comparison was 154.32 ms against 154.71 ms. Training BOLT on a broader
set of scripts with denser sampling removed that slowdown, but throughput
on `/db` and `/fortunes` remained 2.0% and 1.8% lower in four rounds.

## Why a trained loop can still make extra calls

The local benchmark trainer set `LLVM_PROFILE_FILE` to `%m.profraw`.
Several processes merged into one file. LLVM preserved loop counts
but could name targets for only 2.71% of the recorded indirect calls
in VM functions that matched the executable. At the two class checks
in `prepare_method` the generated code made indirect calls. The archived
binary checked for the common targets and inlined their work.

Writing a separate file per process and merging after exit restored
target names for 100% of those recorded calls. Disassembly confirmed
that LLVM again specialized method setup, substring extraction and
regular expression matching. The release script already uses
`phera-%p-%m.profraw`. Use `python3 tools/check-vm-profile.py BINARY PROFILE`
before comparing unstripped builds. The tool now reports how many
recorded indirect calls have named targets alongside loop coverage.

### Retained interpreter and AOT

After dropping the predicate experiment we rebuilt the previous source
with separate training files. Five rotating rounds compared these builds
with the previous full-LTO and BOLT binaries under the same conditions.
All 50 probes matched PHP and the 8,083 timed requests reported no errors.
The hardware counters below are per request.

| Median | Requests/s | M instructions | K near calls | M L1 instruction misses |
|---|---:|---:|---:|---:|
| VM, shared training file | 67.15 | 128.60 | 887 | 4.52 |
| VM, separate training files | 67.89 | 127.41 | 736 | 4.78 |
| AOT, shared training file | 66.69 | 127.42 | 901 | 4.74 |
| AOT, separate training files | 66.89 | 126.35 | 753 | 5.01 |
| FrankenPHP Octane | 133.91 | 68.06 | 756 | 2.05 |

Both Phera builds now execute about as many machine calls as Octane.
The remaining difference is 58–59 million instructions per request.
These counts include library calls. They do not measure PHP calls alone.
Each build had its own BOLT run, so code placement also varied.
LLVM discarded up to 810 counts in `execute_assign_op` after the earlier
control flow change. Both builds passed 7,097 PHPT cases with 17 skips
and seven expected failures. All 17 benchmark programs agreed with PHP
8.5.13 in both modes.

On the retained source the rebuild reduced geometric mean time by
1.38% over 43 interpreter scripts and 1.11% over seven CLI workloads.
`Zend/bench.php` fell from 153.97 to 151.90 ms. Exceptions took 5.8%
longer and native calls took 3.4% longer. In four rounds throughput
fell 0.9% on `/plaintext`, 2.2% on `/json`, 2.9% on `/db` and 2.0% on
`/fortunes`. The two builds used the same interpreter source, so these
losses cannot be attributed to the predicate change alone. The local
training correction leaves the release settings unchanged.

## Keeping value operations in the register window

We tested skipping the fixed window for instructions that cannot use it
and reusing an open window for default arguments and value operations.
Two instrumented runs of one warm Chirper list request matched PHP.
The experimental loop handled 9,020 default argument checks and 32,806
value operations in place. Calls to the general instruction handler
fell from 203,480 to 161,654. That handler is part of the interpreter.
Its invocation count is separate from the number of PHP function calls.

Five rotating rounds used uninstrumented full-LTO builds with separate
PGO and BOLT training. All 50 probes matched PHP and the 7,976 timed
requests reported no errors. The last round overlapped a filesystem
search. Dropping that round leaves the same ordering in both modes.
The counters are medians per request.

| Build | Requests/s | M instructions | M cycles | K branch misses |
|---|---:|---:|---:|---:|
| VM, retained | 66.93 | 127.42 | 65.26 | 412 |
| VM, experimental | 65.40 | 124.82 | 66.99 | 468 |
| AOT, retained | 66.67 | 126.11 | 65.55 | 435 |
| AOT, experimental | 65.68 | 124.00 | 66.61 | 450 |
| FrankenPHP Octane | 133.22 | 67.99 | 32.72 | 195 |

In one additional VM trial, mispredicted indirect branches rose from
303,000 to 359,000 per request. Conditional misses rose from 112,000 to
116,000. [Precise branch samples](../../benchmarks/README.md#measuring-the-cost-of-compiled-regions)
put roughly 207,000 misses in the main loop and its inlined code before
the change and 254,000 after it. In AOT the estimates were 211,000 and
231,000. The three most sampled sites in the experimental loop in each
mode were indirect jumps. These samples locate the extra misses but
cannot separate the effect of code placement from the change in dispatch.

We reverted the change. Both modes retired fewer instructions but took
more cycles in every pair. Both builds passed 7,098 PHPT cases with
17 skips and seven expected failures. The `nested_value_window` fixture
checks omitted and explicit null arguments, error handler reentry,
exception unwinding, string conversion and destructor order.

The experimental build reduced geometric mean time by 1.12% over 43
interpreter scripts and 1.23% over seven CLI programs. `Zend/bench.php`
fell from 152.59 to 151.15 ms. Reflection took 6.7% longer and typed
objects took 7.0% longer. In four HTTP rounds throughput changed by
−0.1% on `/plaintext`, +0.02% on `/json`, −1.1% on `/db` and −0.5% on
`/fortunes`.

The [incremental call probes](../../benchmarks/profile-calls.py) separate
the cost of a forwarding method from the operation it wraps. On the
retained build, forwarding a two-integer method added 12 instructions
compared with 206 on PHP 8.5. Reading a property instead of a local added
196 instructions compared with 32 on PHP. An ordinary two-integer
function call added 491 compared with 179. These figures apply to the
tested shapes. They cannot establish a route-wide saving.

### When an argument is itself a call

The outer call has to preserve the receiver and any arguments already
evaluated while the inner call runs. We measured five rounds on CPU 0.
Each control keeps the inner call at the same point in the expression.
The first four controls add the operands inline. The last calls `strlen`
directly on the returned string. Counts are extra instructions per
iteration, after subtracting the control in each round.

| Outer call | Phera VM | PHP 8.5 CLI |
|---|---:|---:|
| Function, first argument computed | 466 | 177 |
| Function, last argument computed | 439 | 177 |
| Method, first argument computed | 1,073 | 226 |
| Method, last argument computed | 1,058 | 226 |
| Method taking the returned string | 1,207 | 172 |

With two local integer arguments the same method added 404 instructions
on Phera and 229 on PHP. The compiler can emit `CallMethod` for the
local arguments. The nested form goes through `InitMethodCall` and
resumes argument binding after the inner call. Optimizations here must
still resolve the method before evaluating arguments and preserve the
receiver if the argument changes its source variable.

### Preparing nested calls and unpacking lists (experiment, reverted)

We tested recording the outer call immediately when an inner call is the
first instruction after setup. The receiver stays live in the reserved
window. A positional unpack can borrow a list from the caller while it
fills the disjoint parameter slots. It validates every value before
copying any of them. A reference, a named key or a conversion sends the
unmodified unpack to the existing binder. A separate change evaluates
single-builtin return expressions on checked arguments. It declines
before coercion or user code and still checks the declared return type.

An Intel Processor Trace recording of the first-argument method probe
showed 493 of the 1,073 extra instructions in `fill_window`. After the
change those counts were 396 of 930. The returned-string case fell from
1,207 to 863. When the inner result supplied the last argument, the first
argument was already bound and the shortcut did not apply. This trace
went from 1,048 to 1,077 instructions. These individual traces subtract
the corresponding inline control and can differ from the counter medians.

An instrumented warm list request recorded 1,961 calls that skipped the
first binding attempt and 1,617 unpacks completed inside the binding
loop. No builtin wrapper used the new return path on this route. Five
rotating rounds on the uninstrumented builds yielded these medians.
The 50 response probes matched PHP and the 8,089 timed requests reported
no errors. Both builds passed 7,099 PHPT cases, with 17 skips and seven
expected failures.

| Build | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| VM before | 67.58 | 127.77 | 64.87 |
| VM after | 68.10 | 127.20 | 64.37 |
| AOT before | 67.17 | 126.20 | 65.35 |
| AOT after | 67.91 | 125.59 | 64.47 |
| FrankenPHP Octane | 133.42 | 68.02 | 32.89 |

The first version cut geometric mean elapsed time by 0.44% across 43
scripts. Twelve alternating pairs confirmed two regressions. The calls
benchmark took 214.09 ms compared with 211.31 ms before, and the array
case took 160.65 ms compared with 158.98 ms. The latter retired almost
exactly the same number of instructions.

We moved the decision into the argument loop. When an expression needs
the interpreter, the binder records how many parameters it has filled
and leaves the program counter at that expression. This also handles a
nested call after earlier arguments. When binding resumes, only the
argument counts in an existing record need updating. A rejected send
still goes through the ordinary reference and conversion rules.

The revised loop reduced the extra instructions in the same processor
traces to 991 for a nested first argument, 962 for a nested last argument
and 930 for the returned string. For the first two cases, the outer
method added six machine calls compared with eight before the experiment.

Five new rotated rounds compared this revision with the original build.
All 50 response probes matched PHP and the 8,109 timed requests had no
reported errors. The two Phera modes saved about 610,000 instructions
per request each. Their cycle counts and throughput barely changed.

| Build | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| VM before | 67.70 | 127.56 | 64.71 |
| VM with revised loop | 67.70 | 126.96 | 64.70 |
| AOT before | 67.40 | 125.86 | 65.01 |
| AOT with revised loop | 67.35 | 125.25 | 65.11 |
| FrankenPHP Octane | 134.63 | 68.03 | 32.59 |

Across five runs of the call probes, the revised loop reduced the
incremental cost of the outer method from 277 to 247 cycles for a
nested first argument and from 274 to 238 for a nested last argument.
The returned string case fell from 324 to 247 cycles. Yet the gap on
the list request was about 32 million cycles in both modes.

The revised build reduced geometric mean time by 1.08% over the 43
scripts and by 1.42% over the seven CLI workloads. Zend took 152.51 ms
against 152.33 ms. The two regressions that motivated the revision
disappeared in twelve alternating pairs. However, reflection took
longer in all twelve pairs and all four HTTP controls lost throughput
in all five follow-up pairs.

To check the effect of code placement, we also ran the same comparison
on the full-LTO executables that went into BOLT. Each column compares
the revised loop with the original at the same build stage.

| Workload and metric | Before BOLT | After BOLT |
|---|---:|---:|
| Reflection, time | −0.91% | +4.87% |
| SPL, time | +0.39% | +0.95% |
| /plaintext, requests/s | −0.87% | −2.22% |
| /json, requests/s | −0.80% | −2.42% |
| /db, requests/s | +0.50% | −2.15% |
| /fortunes, requests/s | +0.31% | −0.94% |

After BOLT, the revised executable had 5–9% more L1 instruction cache
misses per request on those HTTP controls and 13% more in reflection.
This comparison covers one independently trained layout for each build.
It cannot establish how often another training run would repeat the loss.
We dropped both runtime variants and kept the PHP regression fixture.

### Borrowing native arguments from compiled functions

The compiler can lend up to three arguments to a frameless native when
the preceding instructions only copy registers or load constants into
consecutive temporaries. The reads and call must share a basic block.
The source registers must be defined and outside the window. An existing
owner in the window rules out the transformation. If the handler declines,
the interpreter resumes at the first read. After success, a destructor
that interrupts the result store resumes at the call with the result ready.
The compiler also preserves the bytecode flag for a discarded result.

The compiled host now uses the interpreter's registered string handlers.
It checks the signature when linking, borrows the string and passes the
remaining integers directly. The handler checks request settings on every
call. The boundary fixture switches between UTF-8 and ISO-8859-1, changes
back, and checks aliases, discarded results, wide offsets and a type error
against PHP 8.5.

We generated the same application before and after the change, once
with the default selection and once with `--aot2-all --aot2-budget 256000`.
All four builds produced the same PHP image. The default selection kept
13 bodies and removed five calls to `own` in the generated source. The
broader selection kept 319 bodies, reduced calls to `own` from 1,094 to
979 and replaced 26 calls to `slow_function` with frameless calls. These
are counts in generated Rust. Only two of the 13 default bodies lost
any calls to `own`, and the runtime disabled one of those during training.

We linked all four sets of generated functions and the interpreter into
one executable, trained each mode and applied full LTO and BOLT. This
lets the old and new generated code run on the same host. The separately
trained retained binary provides a check on the effect of rebuilding.
Five rotating rounds used the same SQLite list route, one worker, eight
connections, three seconds of warmup and four seconds of measurement.
All 80 response probes matched PHP and the 12,068 timed requests reported
no errors.

| Median | Requests/s | M instructions/request | M cycles/request | M L1 instruction misses/request |
|---|---:|---:|---:|---:|
| Retained VM | 67.65 | 127.72 | 64.70 | 4.77 |
| Retained AOT | 66.94 | 125.90 | 65.26 | 4.99 |
| VM in combined build | 67.91 | 126.83 | 64.59 | 4.72 |
| Selective AOT before | 67.66 | 125.42 | 64.86 | 4.91 |
| Selective AOT after | 67.17 | 125.54 | 65.14 | 4.90 |
| Broader AOT before | 64.14 | 127.66 | 68.41 | 6.65 |
| Broader AOT after | 65.46 | 124.21 | 66.70 | 6.55 |
| FrankenPHP Octane | 133.91 | 68.02 | 32.77 | 2.04 |

The broader build saved 3.45 million instructions and gained throughput
in all five rounds. It still spent more cycles per request than selective
AOT, so the default selection stays unchanged. The VM uses the same
interpreter code in both executables.

Six more alternating pairs of five seconds each put selective AOT at
66.90 requests/s before and 67.13 after, with 125.10 and 125.13 million
instructions per request. All 24 probes matched and the 4,025 timed
requests reported no errors. The small throughput difference reversed
direction between experiments. There is no clear selective AOT speedup.

#### Rebuilding the standard selection

The combined test executable reused an older set of CLI bodies, including
an earlier string concatenation path. We excluded its CLI timings. We
regenerated the CLI and web bodies, linked only the standard Laravel
selection and repeated profile training, full LTO and BOLT. The VM and
AOT share this executable. Five rotating rounds under the conditions
above produced 50 correct response probes and 8,107 timed requests
without reported errors.

| Median | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| Retained VM | 67.90 | 127.62 | 64.63 |
| Rebuilt VM | 67.12 | 127.75 | 65.40 |
| Retained AOT | 66.93 | 126.32 | 65.41 |
| Rebuilt AOT | 68.21 | 126.15 | 64.26 |
| FrankenPHP Octane | 134.49 | 67.98 | 32.60 |

Across three rounds on 43 scripts, geometric mean time fell 0.71%.
Across five rounds on the seven CLI workloads it fell 1.83%, with
`Zend/bench.php` at 151.08 ms against 152.27 ms. Four rounds on the HTTP
controls gave throughput changes of +2.2% on `/plaintext`, +3.3% on
`/json`, −0.4% on `/db` and +1.1% on `/fortunes`. The PHP 8.5 output
checks passed. The PHPT results were unchanged at 7,099 passes, 17 skips
and seven expected failures.

We retested the interpreter before and after BOLT. The Laravel row uses
four rotations of both build stages. The scripts use twelve alternating
pairs per stage. Each cell compares the rebuilt executable with the
retained executable at the same stage.

| Interpreter workload | Before BOLT | After BOLT |
|---|---:|---:|
| Laravel list, requests/s | 64.92 → 64.89 | 68.04 → 67.18 |
| Calls, elapsed time | −0.39% | +1.88% |
| Generators, elapsed time | +1.34% | +1.35% |
| Natives, elapsed time | −0.32% | −8.68% |
| Reflection, elapsed time | −1.17% | +4.73% |

Reflection slowed in all twelve post-BOLT pairs, with 0.05% more
instructions and 6.85% more branch misses. Generators slowed in ten
pairs at each stage. The interpreter never runs the new compiled call
path. Its measurements show how the rest of the executable can affect
its speed. Keep the retained interpreter as the performance baseline.
The rebuilt binary has regressions and neither mode approaches Octane.

#### Checking instruction samples

The kernel on this host capped sampling at 1,000 events per second.
Recording user instructions every 200,003 events with branch stacks
accounted for only 3.1% of the expected event count on the VM. Even with
zero lost samples the SQLite threads received 778 of 7,908 samples.
Separate `perf stat --per-thread` counts put those threads below 0.5%
of instructions. This invalidates an estimate of mutex cost based on
the initial sample shares.

We repeated the recording without branch stacks for 24 seconds with a
period of 90,000,011 instructions. Running `benchmarks/profile-regions.py`
with `--event instructions:u` and `--recorded-requests` for each run
showed 94.3% coverage for the VM and 94.0% for broader AOT. The VM loop
and other `Machine` methods together accounted for roughly 90 million
instructions per request in the VM and 38 million in broader AOT. In
the broader build, AOT calls, frames and helpers accounted for about
42 million, versus 6 million in generated application code. These are
estimates from about 2,000 samples per mode. We collected these profiles
while a separate build ran and excluded their throughput from the tables.

#### Selecting native handlers at link time and writing fresh outputs

We tested storing the exact string handler in the 32-byte native link
shared by the interpreter and AOT. On a signature mismatch the VM could
still look up the general handler. We also let a quiet native call write
a fresh output local through a temporary cell, publishing the reference
only on success. A pre-existing reference kept its identity and property
type checks. The experiment combined these changes, so the results do
not isolate their individual contributions.

Five rotating rounds on the same Chirper list route used fresh PGO,
full LTO and BOLT. All 50 response probes matched the 13,685-byte PHP
response. The 8,131 timed requests reported no errors.

| Median | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| Retained VM | 67.13 | 127.66 | 65.21 |
| Experimental VM | 67.88 | 126.93 | 64.54 |
| Retained AOT | 67.62 | 126.38 | 64.86 |
| Experimental AOT | 67.87 | 125.32 | 64.60 |
| FrankenPHP Octane | 134.69 | 67.98 | 32.52 |

Across 44 interpreter scripts the geometric mean elapsed time fell 0.81%.
Across seven CLI programs it rose 0.58%, with `Zend/bench.php` moving
from 150.71 to 151.77 ms. Throughput changed by less than 0.1% on
`/plaintext`, +0.3% on `/json`, +0.4% on `/db` and −0.6% on `/fortunes`.
The linker and BOLT emitted the same warnings about discarded sections,
split functions, assembly metadata and sample volume as in the prior build.

We repeated selected cases in twelve alternating pairs at both stages.
The entries below are changes in median elapsed time. Negative is faster.

| Workload | Before BOLT | After BOLT |
|---|---:|---:|
| Fresh capture variable | −14.94% | −15.14% |
| Reused capture variable | −2.30% | −1.66% |
| Native functions | −7.07% | +2.48% |
| Class hierarchy | +0.38% | +5.24% |
| Spectral norm | +2.76% | +2.99% |
| Captures | +1.22% | +1.65% |
| Chain | +0.76% | +1.95% |

The fresh-output probe retired 17.02% fewer instructions, but spectral
norm slowed in 11 of 12 pairs at each stage. We reverted the runtime
changes. The [probe](../../benchmarks/probe-native-output.php) and
[PHP fixture](../../tests/fixtures/execution/fresh_native_output.phpt)
remain to distinguish first use from reuse and check overlapping inputs,
aliases and diagnostic fallback.

#### Reading local operands directly (experiment, reverted)

We removed snapshots of defined, unaliased locals before casts, unary
operations, `instanceof` and conditional branches when no later operation
needed the copy. A warm Chirper list request executed 1,417 fewer
`Move` and 1,401 fewer `Clear` instructions. Of those, 1,400 pairs came
from `isoFormat`.

We served each application image with **the same VM executable** for
five alternating rounds to isolate the bytecode effect. User instructions
fell from 127.876 to 127.651 million per request (0.18%). Median throughput
was unchanged within run variation, 67.16 against 67.13 requests/s.
All 20 response probes matched PHP and 2,697 timed requests had no errors.

Separate trained builds gave these five-round medians on the same route.
All 50 probes matched the 13,685-byte PHP response. There were no reported
errors in 8,099 timed requests.

| Build | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| Retained VM | 67.19 | 127.34 | 65.34 |
| Experimental VM | 66.96 | 127.57 | 65.45 |
| Retained AOT | 68.14 | 126.51 | 64.41 |
| Experimental AOT | 67.41 | 126.23 | 65.02 |
| FrankenPHP Octane | 134.71 | 67.99 | 32.53 |

The 44 VM workloads had identical bytecode dumps. Generated CLI and
HTTP code and the HTTP image also matched byte for byte. Across builds,
geometric mean time fell 1.47% for the VM workloads and rose 0.36% for the
seven CLI workloads. Zend took 150.80 ms before and 152.31 ms after.
Throughput fell 1.6% on `/plaintext`, 2.7% on `/json`, 1.6% on `/db`
and 1.7% on `/fortunes`. The timing differences on these controls cannot
be credited to the bytecode transformation.

Array serialization slowed in 11 of 12 alternating pairs after BOLT
and 10 of 12 before BOLT. With no measurable throughput gain on the
workload that actually changed, we removed the transformation and kept
the [PHP lifetime test](../../tests/fixtures/execution/local_operand_lifetime.phpt).

#### Borrowing arguments for native methods in compiled PHP

The interpreter and compiled host now share the checks for public,
read-only native instance methods. Compiled code can call a qualifying
handler with zero arguments or borrow a single argument directly from
the compiled heap. An immediate uses a temporary slot. A forwarded
`parent::` or `self::` call resolves in the declaring scope. Calls that
need argument conversion, reference binding, lazy initialization or
diagnostics keep their original arguments for the general call path.

On one traced warm Chirper list request, the broader AOT selection
handled 1,400 calls this way, including 800 date formatting calls and
600 WeakMap reads. Calls through the general preparation path fell from
2,574 to 1,174 and the number of waiting frames materialized fell from
8,864 to 6,664. The standard selection had no qualifying calls in this
trace. Of 17,303 PHP calls from the broader selection, 16,125 already
went directly to compiled bodies both before and after the change.

We rotated nine configurations for five rounds on Hades with tracing
disabled. All 90 probes matched the 13,685-byte PHP response, and the
13,457 timed requests reported no errors. The before and after builds
used the same generated programs and separate profile training. The
retained executable contains only the VM and standard AOT selection.

| Median | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| Retained VM | 67.14 | 127.79 | 65.29 |
| Retained AOT | 67.62 | 126.23 | 64.70 |
| Combined VM before | 67.67 | 127.30 | 64.75 |
| Combined VM after | 66.92 | 127.27 | 65.57 |
| Selective AOT before | 67.39 | 125.63 | 65.07 |
| Selective AOT after | 67.67 | 125.79 | 64.82 |
| Broader AOT before | 65.70 | 124.44 | 66.87 |
| Broader AOT after | 66.65 | 121.44 | 65.60 |
| FrankenPHP Octane | 134.45 | 67.98 | 32.59 |

The broader selection retired three million fewer instructions per
request. It still took more cycles than selective AOT. We kept the
standard selection. Neither the VM nor selective AOT showed a clear
throughput improvement.

The optimized binary passed 7,101 PHPT cases with 17 skips and seven
expected failures. Both modes matched PHP 8.5.13 on all 17 benchmark
scripts. The compiled boundary fixture exercises overrides, parent
calls, a wrong argument type, copy-on-write and a missing WeakMap key
whose exception exposes the calling frame.

Across three rounds on 44 VM workloads, geometric mean time fell 0.16%.
Five rounds on the seven CLI workloads gave a 0.85% reduction, with
`Zend/bench.php` at 151.05 ms before and 151.31 ms after. These combined
executables include an older set of CLI bodies on both sides, so these
timings only compare the host builds. In four rounds, throughput changed
by −0.9% on `/plaintext`, −0.1% on `/json`, −0.6% on `/db` and +0.8% on
`/fortunes`.

Two VM workloads slowed by more than 7% in twelve alternating pairs.
We repeated the comparison before BOLT and with a second independent
branch profile for each of the same two input executables. Each column
shows the change in median elapsed time across twelve pairs.

| Workload | Before BOLT | First profiles | Second profiles |
|---|---:|---:|---:|
| Ecosystem patterns | +0.21% | +7.24% | −3.04% |
| Value allocations | +1.78% | +7.57% | +0.61% |
| Exceptions | −0.06% | +2.31% | −8.44% |
| Native string probe | +0.73% | +1.87% | −0.38% |
| Calls | +1.14% | −1.56% | +2.05% |
| Chain | +1.75% | +0.72% | −2.65% |
| Reflection | +0.69% | −0.88% | +1.25% |

Instruction counts changed by less than 0.4% on each of these tests.
The large slowdowns depended on the branch profile. Value allocations
remained slower in all three comparisons. Neither set of combined
binaries establishes a regression-free release.

With the second profiles, broader AOT improved in five of six alternating
Chirper pairs. Median throughput rose from 65.26 to 67.78 requests/s.
Instructions fell from 124.73 to 121.07 million per request and cycles
from 67.12 to 64.69 million. We kept all trials, including a 61.91 run
before and a 62.38 run after. All 24 response probes matched PHP and
3,163 timed requests reported no errors. This second comparison only
tested broader AOT against its own baseline.

Separate instruction samples covered 93–94% of expected events on the
first profiles. The VM loop and other `Machine` methods together accounted
for about 87 million instructions per request. After the change, broader
AOT spent roughly 39 million there and another 45 million in compiled
call handling, frame management and runtime helpers. With the combined
builds, the linker warned about discarded sections and BOLT reported
split functions and conflicting unwind metadata. Generated Rust also
produced six unused-label warnings.

## Separating model conversion and date handling

`benchmarks/profile-eloquent.py` measures repeated operations on models
in memory. A pair has a parent and one loaded relation, each with two
timestamp fields in the dated case. The plain case omits those fields.
These are median millions of user instructions per batch over three
rounds, with PHP 8.5.13 CLI OPcache enabled and JIT disabled. We used the
preceding combined build in VM mode without a server snapshot.

| Work per batch | PHP | Phera VM | Extra instructions (M) |
|---|---:|---:|---:|
| 50 pairs, plain | 6.63 | 19.11 | 12.49 |
| 50 pairs, dated | 45.41 | 82.92 | 37.51 |
| 100 single models, plain | 2.41 | 8.47 | 6.06 |
| 100 single models, dated | 41.14 | 72.60 | 31.46 |
| 200 date parses | 4.75 | 11.07 | 6.32 |
| 200 date serializations | 34.01 | 53.64 | 19.63 |
| 200 Carbon toJSON calls | 33.45 | 52.16 | 18.72 |
| 200 Carbon isoFormat calls | 27.50 | 37.40 | 9.90 |

Adding dates increased the gap by 25.03 million instructions for pairs
and 25.41 million for single models. The operations overlap. Serialization
already includes JSON conversion, which in turn uses formatting. Summing
those rows would count some work several times. The probe excludes
database access, application boot and HTTP handling, so these differences
only estimate which parts of a request warrant closer inspection.

## Linking constant string arguments at snapshot creation (experiment, reverted)

We tested resolving a literal prefix, a named class constant and a literal
suffix when they form the first input of a guarded native call with two
strings and an output variable. All three pieces must be nonempty strings.
The constant must already be public, evaluated and free of deprecation
diagnostics. Linking never autoloads a class. A snapshot can retain up to
64 KiB of joined bytes. It owns a private copy of the instruction plan for
each specialized function. Other snapshots can bind different values.

The original bytecode and instruction offsets stay valid. The VM first
checks the function binding for this request. It writes the two scratch
registers and borrows the string inputs only in the unguarded loop, where
no user destructor can run. When the handler declines, execution resumes
at the first argument move. A previous scratch string can be reused only
when its bytes match and it has a single owner.

In separate diagnostic builds we traced one warm list request per mode.
In both the VM and selective AOT, 2,400 joins avoided 4,800 concatenations,
2,400 class constant reads and 2,400 calls to set up a local reference.
Of the joins, 1,000 reused the scratch string and 1,400 built it from the
linked bytes. Entries to the sequence runner fell by 2,200 in each mode.
The broader AOT selection compiles this function into its own body.

We rebuilt the combined binary with fresh LLVM and BOLT profiles. The
five rotated trials used one worker on CPU 0 and eight connections through
nginx. Each trial had three seconds of warmup and four seconds of timing.
Training included this route. Medians for `GET /api/v1/chirps` follow.

| Mode | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| VM before | 66.91 | 127.00 | 65.57 |
| VM after | 68.91 | 124.05 | 63.57 |
| Selective AOT before | 67.39 | 125.41 | 64.94 |
| Selective AOT after | 69.17 | 122.31 | 63.30 |
| Broader AOT before | 67.14 | 121.14 | 65.34 |
| Broader AOT after | 66.66 | 121.38 | 65.72 |
| Retained standard VM | 67.15 | 127.84 | 65.25 |
| Retained standard AOT | 67.66 | 126.15 | 64.73 |
| FrankenPHP Octane | 134.41 | 68.03 | 32.58 |

VM and selective AOT improved in all five pairs. Their median throughput
rose 2.99% and 2.64% respectively. Broader AOT lost 0.71% and was slower
in four pairs. The standard rows come from the earlier binary without
the additional compiled bodies. All 90 probes matched the 13,685-byte
PHP response and 13,549 timed requests reported no errors. The combined
builds still produced linker warnings about discarded sections and BOLT
warnings about split functions, padding and unwind metadata.

On `GET /api/v1/chirps/1`, five rounds gave 350.54 to 351.57 requests/s
for the VM and 346.49 to 349.19 for selective AOT. Octane reached 919.53.
All 50 probes matched the 250-byte response and 34,796 timed requests
reported no errors.

The fixture run had 7,101 passes, 17 skips and seven expected failures,
unchanged from the control. Both modes matched PHP on all 17 benchmark
programs. Across 44 interpreter scripts geometric mean time fell 1.10%.
Across seven CLI workloads it fell 0.56%, with `Zend/bench.php` going from
151.46 to 151.11 ms. Throughput rose 1.4% on `/plaintext`, 1.9% on `/json`,
1.2% on `/db` and 0.4% on `/fortunes`.

Individual slowdowns persisted. We ran 12 alternating pairs for each
comparison below. Positive numbers mean the candidate took longer.

| VM script | Before BOLT | First BOLT profiles | Second BOLT profiles |
|---|---:|---:|---:|
| Calls | −2.02% | +1.97% | +1.11% |
| Native string probe | −1.60% | +1.44% | +1.39% |
| Spectral norm | +2.45% | +3.59% | +5.47% |
| Reflection | +0.78% | +1.01% | −1.49% |

With the second profiles, five more list-route rounds measured 67.64 to
68.87 requests/s for the VM and 68.14 to 68.84 for selective AOT. All 40
response probes matched PHP and 5,455 timed requests reported no errors.

Spectral norm was slower in all 36 pairs even though instruction counts
changed by at most 0.23%. Calls was slower in all 24 pairs after BOLT.
These CLI scripts run without a snapshot. Retraining alone did not remove
the regressions. We reverted the runtime and bytecode changes and kept
the PHP parity test and the Eloquent profiler.

## Preparing string arguments without changing the dispatch loop (opt-in)

The follow-up experiment reuses the existing output call in the
interpreter's forward execution plan. The snapshot can prepare the first
argument when it joins a literal prefix, a ready public class constant
and a literal suffix. Each part must be a nonempty string. The snapshot
has a 64 KiB budget for the joined bytes. The original bytecode stays
available for namespace overrides, diagnostics and ordinary execution.

The compiler checks both scratch registers for reads on each path from
the end of the call, including exception edges. An uncertain result
keeps the original expression. On success two clears and a jump in the
private plan return execution to the original continuation. Methods
already imported from traits share their source's plan. Relative class
names such as `static` still resolve in the calling class.

A separate instrumented build counted 2,400 successful uses per warm
list request in both the VM and selective AOT. Sharing the plan with
imported methods reduced visits to the ready class constant reader
from 3,378 to 978 in the VM and from 3,330 to 930 in selective AOT.
Both produced the same response bytes as PHP. These counts describe the
interpreter path. Broader AOT can execute the same code in a compiled
body without visiting this plan.

Five rotated rounds on Hades used the same list route, worker count,
CPU pinning and training workloads as the preceding experiment. Both
combined executables had fresh profiles. The standard rows came from
the earlier executable with just the VM and selective bodies.

| Median | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| VM before | 67.18 | 127.29 | 65.30 |
| VM after | 69.15 | 124.32 | 63.29 |
| Selective AOT before | 67.65 | 125.56 | 64.74 |
| Selective AOT after | 69.37 | 122.60 | 63.16 |
| Broader AOT before | 66.45 | 121.57 | 65.87 |
| Broader AOT after | 66.88 | 121.43 | 65.50 |
| Standard VM | 67.15 | 127.52 | 65.31 |
| Standard AOT | 68.42 | 126.01 | 64.11 |
| FrankenPHP Octane | 134.15 | 68.46 | 32.72 |

VM and selective AOT improved in all five pairs. All 90 probes matched
the 13,685-byte PHP response. There were no reported errors in 13,559
timed requests. Training included this route. The linker warned about
discarded sections. BOLT warned about sample volume, SQLite function
splitting, padding and unwind information in ring.

All 17 benchmark programs agreed with PHP 8.5 in both modes. The fixture
results were unchanged at 7,101 passes, 17 skips and seven expected
failures. The geometric mean time fell 0.47% across 44 interpreter
workloads and 0.97% across seven CLI workloads. `Zend/bench.php` went
from 151.22 to 150.37 ms. Throughput changed by −0.84% on `/plaintext`,
+0.26% on `/json`, −1.39% on `/db` and −0.36% on `/fortunes`.

We ran 12 alternating pairs for each of the following scripts, then
retrained BOLT on both executables and repeated the comparisons. Positive
numbers mean the candidate took longer.

| VM script | Before BOLT | First BOLT profiles | Second BOLT profiles |
|---|---:|---:|---:|
| Calls | −1.15% | −0.14% | +0.21% |
| Native calls | −7.85% | +5.47% | +8.71% |
| Object serialization (`b_objects`) | −0.07% | +2.43% | +2.03% |
| Object sort | −4.04% | −0.02% | +1.37% |
| Spectral norm | −1.00% | +1.25% | −0.02% |

With the second profiles, five more list-route rounds measured 67.19 to
69.43 requests/s for the VM and 67.40 to 69.22 for selective AOT. All 40
probes matched PHP and 5,477 timed requests reported no errors.

On the single-record route `GET /api/v1/chirps/1`, five rounds with the
first profiles measured 348.40 to 353.39 requests/s for the VM, 345.49
to 348.59 for selective AOT and 921.35 for Octane. All 50 probes matched
the 250-byte Octane response. The 34,782 timed requests reported no errors.

The CLI scripts use no snapshot. Native calls were slower in 23 of 24
pairs after BOLT and `b_objects` in all 24, despite changes of at most
0.11% in their instruction counts. The reversal before BOLT points to
machine-code layout sensitivity. These results apply to the combined
test executables. We kept snapshot linking behind the existing
`borrowed-output-calls` feature, disabled by default. The performance
runs preceded the addition of that build-time switch.

### Where generated code still copies values

We counted heap operations in a separate debug build. Each column covers
one warm, byte-checked list request after startup and warmup. We recorded
the generated source location of each counted `own` call and each waiting
activation that needed a real PHP frame. The operations overlap. An import
can fill a heap cell and a generated copy increments a reference count.

| Per request | Selective AOT (13 bodies) | Broader AOT (319 bodies) |
|---|---:|---:|
| Generated copies of counted words | 253 | 31,134 |
| Reference increments, including those copies | 253 | 33,889 |
| Reference decrements | 1,027 | 69,219 |
| PHP value imports | 1,416 | 85,231 |
| PHP value exports | 231 | 31,834 |
| Heap cell fills, including reused cells | 805 | 41,828 |
| Waiting activations materialized | 30 | 6,664 |

Two calls with a third argument passed by reference accounted for 7,200
of the broader build's copies. They copied the subject twice and a
computed pattern once per pair of calls. The output handler already
borrows its inputs, but the generated caller first takes ownership of
them. A change here would have to preserve the original source registers
and restart at the first move on refusal. On a throw the call has already
run and its output must be written back exactly once.

In the broader build 11,111 of 13,299 host strict comparisons received
two interned string words. The selective build made just 12 such
comparisons. The trace measures frequency only.

## Borrowing inputs to compiled calls with a local output

The generator can lend one to three inputs directly to a native call
whose last argument binds a local by reference. It checks that the
argument setup is straight-line code, that the temporary slots own
nothing, and that no input aliases the output or result register.
An undefined input, a repeated output variable or an intervening branch
keeps the original instructions. A refusal resumes at the first input
read. Once the call runs, the real call site governs write-back, exception
handling and resumption.

With `borrowed-string-calls`, the AOT host compares two interned string
IDs or two inline string words directly for strict equality. For other
string pairs it borrows
their bytes. This keeps embedded zero bytes and numeric-looking strings
distinct without constructing two PHP values.

For one warm list request, we counted generated calls to `own` on
reference-counted words in separate diagnostic builds. In broader AOT
the count fell from 31,134 to 23,734. Of 5,200 calls with a third
argument passed by reference, 200 originally borrowed both inputs.
All 5,200 did so after the change. The same request compared 12,705
string pairs in the host. Selective AOT made 253 ownership increments
in both versions and compared just 12 string pairs.

We first tested both changes with the optional snapshot optimization
disabled. The binaries used fresh LLVM and BOLT profiles
with this route in training. Each trial used one worker on CPU 0, eight
connections, three seconds of warmup and four seconds of timing.

| Median | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| VM before | 67.11 | 127.19 | 65.33 |
| VM after | 67.38 | 127.06 | 65.00 |
| Selective AOT before | 67.67 | 125.28 | 64.90 |
| Selective AOT after | 68.62 | 125.39 | 63.93 |
| Broader AOT before | 66.86 | 121.59 | 65.53 |
| Broader AOT with the new host and previous generated code | 67.44 | 119.77 | 64.96 |
| Broader AOT with both changes | 67.65 | 119.74 | 64.68 |
| FrankenPHP Octane | 133.94 | 68.05 | 32.68 |

The two broader AOT variants in the new binary isolate the effect of
borrowing. It won two of five throughput pairs. The instruction reduction
was already present with the previous generated code. The VM dispatch
loop and selective AOT generated code were unchanged. Profile and layout
differences can move their timings. All 80 probes matched the 13,685-byte
PHP response and 12,149 timed requests reported no errors.

After retraining BOLT on both executables, five more pairs measured
67.19 to 67.38 requests/s for the VM, 68.13 to 67.65 for selective AOT
and 67.41 to 67.43 for broader AOT. The last result came with a drop
from 121.45 to 119.54 million instructions per request. All 60 probes
matched and 8,091 timed requests reported no errors.

All 17 benchmark programs agreed with PHP 8.5 in both modes. The fixture
suite recorded 7,101 passes, 17 skips and seven expected failures. Mean
elapsed time using the geometric mean of ratios fell 0.90% across 44 VM
scripts and 0.73% across seven CLI scripts. Throughput rose 2.23% on
`/plaintext`, 0.53% on `/json`, 0.79% on `/db` and 0.36% on `/fortunes`.

We checked slower scripts in 12 alternating pairs per layout. Positive
numbers mean the candidate took longer.

| Script | Before BOLT | First BOLT profiles | Second BOLT profiles |
|---|---:|---:|---:|
| Object serialization | +0.63% | +2.28% | +0.80% |
| Reflection attributes | −0.14% | +2.79% | −1.51% |
| Array | +0.28% | −0.91% | −0.63% |
| Object sort | −5.89% | −0.83% | −2.30% |
| Spectral norm | +0.70% | −3.13% | +3.61% |

Object serialization slowed in 34 of 36 pairs. These VM scripts do
not execute the compiled comparison. The measurements show a regression
in the combined build without establishing a cause. The comparison
remains opt-in.

### Input borrowing with the default host

We rebuilt with the default host, retrained LLVM and BOLT and ran five
more rounds under the same conditions. The previous generated bodies
and their replacements used the same host in the new executable.

| Median | Requests/s | M instructions/request | M cycles/request |
|---|---:|---:|---:|
| VM before | 66.64 | 126.99 | 65.56 |
| VM after | 67.64 | 127.05 | 64.80 |
| Selective AOT before | 68.11 | 125.50 | 64.41 |
| Selective AOT after | 68.18 | 125.58 | 64.23 |
| Broader AOT before | 66.90 | 121.67 | 65.39 |
| Broader AOT with previous bodies in the new binary | 67.15 | 121.38 | 65.37 |
| Broader AOT borrowing inputs | 67.15 | 120.97 | 65.23 |
| FrankenPHP Octane | 134.42 | 68.01 | 32.57 |

Borrowing cut median instructions by 0.34% in the same binary and
reduced instructions in four of five pairs. Median throughput was
unchanged. Neither the VM nor the selective build ran the optimized
calls. All 80 probes matched the 13,685-byte response and 12,106 timed
requests reported no errors. The 17 benchmark programs agreed with
PHP 8.5 in both modes. All fixture outcomes stayed the same.

We repeated the slower scripts in 12 alternating pairs before BOLT, with
the first BOLT profiles and after retraining both executables. Positive
numbers mean the candidate took longer.

| VM script | Before BOLT | First BOLT profiles | Second BOLT profiles |
|---|---:|---:|---:|
| Spectral norm | +0.30% | +3.33% | +1.86% |
| Fannkuch | +1.80% | +0.92% | +0.72% |
| Native calls | −1.44% | −5.26% | +3.67% |
| Calls | −0.73% | +0.50% | −2.23% |
| Object serialization (`b_objects`) | +0.32% | −0.22% | −1.00% |

Instruction counts differed by at most 0.16%. Spectral norm was slower in
23 of 24 pairs after BOLT but in 7 of 12 before it. Fannkuch was slower in
30 of 36 pairs, by less than 2% in each layout. Native calls changed sign
between two profiles of the same executables. The pre-BOLT runs of
`properties` and `object-sort` varied too much to use.

With the second profiles the list route measured 68.14 to 67.39 requests/s
for the VM and 67.56 to 68.13 for selective AOT. Broader AOT measured 66.66
with the previous bodies and 67.16 with borrowed inputs. On the
single-record route the VM went from 349.96 to 352.39, selective AOT from
348.77 to 348.56 and broader AOT from 330.88 to 333.08. Octane reached
922.33 there. All differences between paired Phera builds stayed within
the variation we see between layouts.

## How it is tested

Run `cargo test -p phera-vm` and `cargo test -p phera-runtime --test vm_parity`.
The latter compares the PHP programs from the retired experiment with
their recorded outputs and a live PHP 8.5 oracle when available. Run
`cargo test -p phera-cli --test phpt` for the full fixture suite. The
`regfile8_*` cases still cover recursive and suspended windows, wide
integers, destructor reentry, references, dynamic keys and copy-on-write.
The native generator’s `aot2_host` and `generated_parity` tests exercise
compiled code and interpreter fallback.
The `aot2_codegen` string test counts nine calls that borrow both inputs
on the normal path. It separately forces refusals and suspension and
checks the output and remaining heap ownership. The `aot2_host` chain
fixture covers an aliased subject and output, a throwing warning handler
and a destructor that calls back into the regular expression engine.
The runtime snapshot test `snapshot_string_arguments` checks namespace
shadowing, late class declarations, output aliases, trait imports, late
static binding, destructor timing and warning reentry against PHP 8.5.
Run `cargo test -p phera-runtime --test snapshots --features phera-vm/borrowed-output-calls`
to check the same cases with snapshot linking enabled.
The `nested_method_arguments` fixture checks overrides, private scope,
reference aliases, coercions, arithmetic failures and reentry through
`Countable`. A VM unit test checks that the forwarding plan survives
70,000 loop iterations and retains the wrapper as its fallback.
The `nested_property_writes` and `nested_native_map` fixtures check
property hooks, write failures, array keys and error-handler reentry.
The `nested_calls_unpack` fixture checks receiver replacement during
argument evaluation, exceptions in later arguments, sparse lists,
named arguments, reference binding and builtin return checks.
Run `cargo test -p phera-runtime --test breakthrough_16 bulk_keyed_adds`
to check scheduler yields and fallback during keyed iteration.
