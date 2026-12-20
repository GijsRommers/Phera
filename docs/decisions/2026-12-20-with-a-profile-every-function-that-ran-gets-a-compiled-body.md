# With a profile, every function that ran gets a compiled body

- Date: 2026-12-20
- Area: Speed and method
- Decided by: Measurement

## Decision

`phera build --hot profile.json` gives an AOT 2.0 body to every function the
profile saw, the most called first, within 256 KiB of estimated machine code.
A build without a profile still judges each function by its expected gain, in
56 KiB. `--aot2-budget` changes either limit.

This reverses one part of
[the first decision about these bodies](2026-12-15-aot-two-bodies-run-in-the-virtual-machine-where-they-gain.md).
Compiling the most called functions was turned down there because each step
out of compiled code cost more than it saved. Most of those steps now stay in
compiled code or no longer need a frame:

- **The host remembers what a call reaches** (`vm/src/aot2/targets.rs`), by
  class, name and scope, for methods written in PHP and built-in ones. A
  built-in method runs on its arguments without a prepared call.
- **`__call()`, `__callStatic()` and `__get()` are called from the body.** The
  list of arguments is made there. Traces show the two arguments PHP shows.
- **A call goes directly to up to three bodies.** When the build knows every
  class the receiver can have, the last of them needs one test: is this a class
  the build knew? `static::method()` is a direct call when every subclass
  reaches the same method.
- **Functions with static variables have bodies.** Compiled code works on a
  copy while it only reads. The interpreter always gets the variable itself.
- **Built-ins answer without a frame where they cannot run PHP**:
  `class_uses()`, `function_exists()`, `is_callable()`, `get_defined_vars()`,
  `filter_var()`, `str_replace()` with lists, and reflection of parameters.
  The interpreter uses the same handlers.
- **Strings of one to five bytes reach PCRE and array lookups from the word**
  that holds them, without an allocation.

## Why

A request calls a few hundred short functions that call each other. If half
of them have bodies, every call to the other half leaves compiled code. Laravel
was slower with 92 bodies (128 KiB, 85% of the calls weighted by size) than with
none, and 40% faster with 284 (98%).

## Turned down

- *Tuning the cost model.* Five settings of its constants chose 120 to 578
  bodies. Each was slower than taking every function that ran. The model has to
  guess how often a loop goes round, and leaves out small functions whose
  callers then have to leave.
- *Compiled values in the interpreter's registers* instead of in a table of
  cells. Moving values into it takes about 3% of the instructions. Frames and
  calls take a quarter, and those remain with either layout. We estimated a gain of 2
  to 5% for a rewrite of the generator and the host, and did not do it. Bodies
  still move values in and out of that table.
- *One shared function that releases a value.* Generated Rust contains no drop
  of a PHP value, but the compiler copies the table's release code into bodies.
  A shared function made the bodies a quarter smaller (1.57 to 1.15 MB), did not
  change instruction cache misses, and made Laravel 3% slower.
- *Strings handed to PCRE only as allocated ones*, to keep two variants in
  `StrRef`. Laravel ran 4% more instructions, and the interpreter did not get
  faster.

## Measurements

Both executables were built the same way: the commit before and this change,
each with its own profile training, fat LTO and BOLT. Medians of six rotated
rounds on CPU 0, one worker, eight connections, SQLite. Laravel answered with
the expected bytes in every round. "Before, compiled" is `--aot2-all
--aot2-budget 256000` (319 bodies), the broadest selection measured then.

| `/api/v1/chirps` | Requests/s | Instructions | Cycles | L1I misses | Branch misses | IPC |
|---|---:|---:|---:|---:|---:|---:|
| Before, interpreter | 68.63 | 125.09M | 63.85M | 4.78M | 429k | 1.96 |
| Before, compiled | 67.87 | 119.81M | 64.56M | 6.23M | 310k | 1.86 |
| After, interpreter | 68.42 | 125.64M | 64.01M | 4.67M | 431k | 1.96 |
| **After, compiled** | **98.81** | **84.11M** | **43.99M** | 3.92M | 187k | 1.91 |
| FrankenPHP Octane | 134.51 | 67.89M | 32.54M | 2.04M | 195k | 2.09 |

| `/api/v1/chirps/1` | Requests/s | Instructions | Cycles |
|---|---:|---:|---:|
| Before, interpreter | 354.37 | 15.37M | 11.76M |
| Before, compiled | 331.36 | 14.76M | 12.59M |
| After, interpreter | 359.52 | 15.18M | 11.56M |
| **After, compiled** | **366.22** | 13.11M | 11.33M |
| FrankenPHP Octane | 926.19 | 6.22M | 4.59M |

The second route runs little PHP per request and was not the target. Octane
keeps the application between requests; Phera starts each from a snapshot.

Where the 84.1M instructions of the list route go: calls and frames of
compiled code 19.1M, other operations of the host 18.0M, the bodies 15.2M, the
rest of the VM 9.4M, the interpreter 8.8M, extensions and libc 6.4M, the
allocator 5.4M, other 2.0M. Values still move into and out of the host's table:
108,000 times in and 40,000 times out per request, against 91,000 and 31,000
before, because more of the request is compiled.

Scripts built with the default selection, without a compiler profile, in
cycles: `framework-patterns` −19.5%, `calls` −7.3%, `function-objects` −2.6%.
`fib`, `function-loop`, `objects`, `methods`, `array`, `function-array` and
`Zend/bench.php` changed by −1.8% to +1.6%. `spectral-norm` (+2.3%) and
`fannkuch-redux` (+3.5%) execute the same number of instructions as before, so
only their placement changed.

The interpreter alone, in the first pair of executables: 13 scripts between
−2.7% and +4.2% in cycles, +0.5% on average, and `/plaintext`, `/json`, `/db` and
`/fortunes` between −0.2% and +0.9% in requests/s. Which script moves depends
on the build: `function-array` was 1.7% faster and `Zend/bench.php` 6.2% slower
in another build of nearly the same source. `calls`, `closures` and
`framework-patterns` execute about 1% more instructions in all of them.
