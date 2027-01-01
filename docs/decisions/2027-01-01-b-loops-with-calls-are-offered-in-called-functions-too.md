# Loops with calls are offered in called functions too

- Date: 2027-01-01
- Area: Speed and method
- Decided by: Design

## Decision

Native code runs innermost loops with calls and properties as a whole. Tier 2
now offers each of them by itself, as it does for loops over numbers, also in a
function that it called itself.

One instruction stands in front of the loop, outside its rounds. It makes the
time slice of Tier 2 end early, so that Tier 2 stops at the next start of a
round in the way that it always does, and the VM asks native code to go on. The
work that was really done is put right at one place, directly after Tier 2 stops.
After the loop, Tier 2 goes on with it and with each function that waited for it.

When to offer:

- After 64 rounds and calls.
- In the first round, when the last times that native code ran this loop were
  long. One short time, under 32 rounds, and it waits for 64 rounds again.
- A loop that counts up or down by one to a limit says how many rounds are left.
  With 32 or fewer it is never offered. It is trusted from the start, once it has
  come by with 1,024 rounds in all: compiling costs as much as some thousands of
  rounds.
- A loop that was too short five times in a row is not looked at for some of its
  next visits, 15 at most.
- When native code does not take it, the loop is offered less often, up to once
  in 1,024 visits.

A loop is a candidate when it has a way round with only instructions that native
code knows. The other ways, such as a `return` or an error, end in the VM.

With the JIT off the instruction is never used.

## Why

A function with a loop is mostly called by another function that Tier 2 runs as
well. Its loop was never offered: native code came in only when a time slice of
16,384 rounds happened to end inside it. Our benchmarks have their loops in the
function that the script calls, so they did not show this.

Going in and out costs about 2,650 cycles and a round in Tier 2 with a call
about 110 cycles more than in native code.

## Measured

PGO builds, nanoseconds per call of a function with one loop, JIT on. The loop
calls a method that changes a property.

| Rounds | Before | After |
| --- | ---: | ---: |
| 3 | 266 | 264 |
| 30 | 1,521 | 1,353 |
| 100 | 4,063 | 1,004 |
| 1,000 | 37,959 | 2,049 |
| 10,000 | 325,005 | 14,428 |
| 10,000 once, then always 3 | 221 | 221 |
| 3 and 1,000 in turn | 18,469 | 1,130 |
| 100, length not known before | 3,829 | 862 |
| 3 and 1,000 in turn, not known before | 18,086 | 1,648 |

A call with 3 rounds runs between 0.7% fewer and 0.1% more instructions, with
the JIT on and off. `bench-loops-in-functions.php` takes 5% fewer cycles with
the JIT on and 4% fewer with it off. The mean of the other benchmarks does not
change. With the JIT off, `bench-function-loop.php` runs 2.1% more instructions.
Its 5 million rounds are in one call, outside of which the offer stands, so that
is how the compiler lays out the loop of Tier 2 and no work of the offer.

## Known limits

- Closures, constructors and calls with arguments left out are not offered. The
  VM cannot go back into Tier 2 in the middle of those.
- A function that Tier 2 does not run has no offers. The VM looks for native code
  there every 64 rounds, as before.
- `foreach` is not a loop that native code runs as a whole yet.
