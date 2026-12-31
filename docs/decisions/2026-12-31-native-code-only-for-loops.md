# Native code only for loops

- Date: 2026-12-31
- Area: Speed and method
- Decided by: Measurement

## Decision

The runtime JIT and `phera build` compile a region only when it goes round a
loop by itself, or leads straight into a `foreach` that does. Whether a function
starts with such a region is one bit in its facts, set when it is loaded, so
calling any other function costs nothing extra.

A loop later in a function gets native code once it has run for a while. Tier 2
stops after 64 rounds to offer it. A function whose loops turn out to be shorter
than 24 rounds, or that a package refuses when it is called, is left out for
longer and longer.

When the VM comes back to a function in the middle, after a step that it does
outside its loop, it asks for native code only if that ran one of the function's
loops for long the last time. Otherwise each row of a page like `/fortunes` asks
again: 8.7% more instructions for that page.

`PHERA_JIT=0` turns off all native code, also that of a package.

## Why

Going into native code and out again costs about 400 cycles when that code is
warm in the processor's caches, and 450 to 900 when it is not. An instruction in
native code saves about 10 cycles, and a region has at most 64 instructions. So
without a loop it cannot pay for itself. On the pages of Symfony and Laravel a
region ran 2 instructions per entry on average.

## Measured

Release builds with fat LTO and without a profile, on one x86-64 machine.

Pages, one worker, instructions per request against `phera serve` with
`PHERA_JIT=0` of the same build, median of two rounds. "Before" is main with
#748, and for the package 46787cf8e, of which only the cycles are given.

| Page | `PHERA_JIT=1` before | now | Package before (cycles) | now |
| --- | ---: | ---: | ---: | ---: |
| Symfony, ping | +13.2% | +0.1% | +20% | 0.0% |
| Symfony, products | +12.9% | +0.1% | +20% | +0.2% |
| Laravel, one row | +14.0% | -0.1% | +27% | 0.0% |
| Laravel, list | +7.6% | +0.1% | +22% | -0.1% |

Cycles moved by up to 5% where the instructions were equal, so they do not say
more than this. The gain is only that native code no longer costs anything
there. On these four pages a package never enters its native code.

The four small routes with `PHERA_JIT=1`, instructions against the same main,
median of three rounds: `/plaintext` -1.2%, `/json` +0.4%, `/db` -3.2% and
`/fortunes` -0.5%. With `PHERA_JIT=0`, all eight are between -1.0% and +0.3%.

The 25 command line benchmarks and `Zend/bench.php` take 5.4% fewer cycles than
with the runtime JIT of 46787cf8e (geometric mean). All of that is `bench-methods`
(-78%), whose loop now reaches native code. The others average 0.4% more, and
lie between -4.6% and +2.2%. The two above 2%, `bench-reflection` and
`bench-typed-objects`, run the same number of instructions as before.

As packages these programs took 18.5% more cycles than with the runtime JIT
before. Now they take 1.3% less, and without `bench-methods` 4.5% more. A method
call in a loop of 30 rounds became about 5% slower.

## Rejected

- A threshold on the number of instructions. No region is long enough.
- Leaving a running loop in Tier 2 until its next turn, which is after 65,536
  rounds. A function that fills a list with 1,000 to 10,000 elements then took 2
  to 2.8 times the cycles.
- Native code for each `foreach`. It goes through Rust for each element. With
  fewer than four instructions in the body, or six with a key, Tier 2 is
  faster on a long array: up to 70% for a sum of keys times values.
