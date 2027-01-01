# Tier 2 offers long loops over numbers to native code

- Date: 2027-01-01
- Area: Speed and method
- Decided by: Design

## Decision

The runtime JIT also compiles innermost loops that call nothing and only
calculate with local variables. Tier 2 finds such a loop when it compiles the
function and enters it with an instruction of its own. That runs the first 64
rounds, and then stops at the start of a round to let native code go on. Tier 2
takes over again where native code stops.

Native code has to run at least 96 rounds to be worth it. When it does not, the
loop is offered less often: after 8 more visits, then 16, up to 1,024.

The compiler also takes loops without calls that use declared properties. Tier 2
does not run those, so they are not offered: the VM finds them when they have run
for a while, as it finds loops with calls. One that would leave work in the loop
to the VM is refused.

With the JIT off the instruction is never used.

## Why

These loops stayed in Tier 2, which needs 28 to 32 cycles for a round of
`mandel` or `mandel2` in `Zend/bench.php`. Native code that knows the kinds of
the values needs 14, and PHP's tracing JIT 13 to 14.

Going in and out costs about 2,650 cycles, so a short loop has to stay where it
is.

## Measured

Release builds with fat LTO and without a profile, on one x86-64 machine, in
million cycles with the JIT on, before this change and with it. The first three
are the mean of four builds with the functions in another order.

| | before | now |
| --- | ---: | ---: |
| `Zend/bench.php` | 386 | 302 |
| `bench-arithmetic` | 58 | 43 |
| `bench-function-loop` | 69 | 54 |
| 50,000 visits to a loop of 100 rounds | 262 | 269 |
| 50,000 visits to a loop of 200 rounds | 489 | 426 |
| `$p->low += $i & 7`, 300 times 10,000 rounds | 444 | 28 |

## Known limits

- A loop leaves native code where two ways through it meet with something else in
  a temporary, as after some `if`s on a property.
- A value that starts as an integer and becomes a float keeps its loop out of
  the number loops of Tier 2, so that is not offered.
- A function that is called often enters an older kind of native code at its
  start, which then runs the loop too.
