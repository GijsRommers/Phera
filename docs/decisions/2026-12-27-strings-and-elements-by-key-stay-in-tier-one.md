# Strings and elements by key stay in Tier 1

- Date: 2026-12-27
- Area: speed and method
- Decided by: Measurement

Tier 2 works on numbers and on arrays with integer keys. A function with a
string `===`, an element with a string key, a concatenation or a call to a
simple built-in runs in the interpreter (Tier 1).

We tried to run these in Tier 2 as well, with the interpreter's own operators
and array lookups on values lent from Tier 2's registers (#521). The output was
that of PHP, and the functions stayed in Tier 2. They became slower. In the
shipped build, for each round of a loop, in instructions:

| Loop | Tier 1 | Tier 2 | PHP 8.5.14 |
|---|---:|---:|---:|
| records, `$row['kind'] === 'a'` | 893 | 1,824 | 434 |
| word count, `$count[$word]` | 930 | 1,550 | 367 |
| string states, `===` only | 516 | 903 | 187 |
| `str_starts_with` and `substr` | 1,051 | 1,971 | 461 |
| array literal with string keys | 2,053 | 3,272 | 616 |

A Tier 2 register holds a number itself, but a string or an array only as the
place of a value elsewhere. Each such op had to leave the loop, look up its
operands, and find a place for its result. Each time the loop was left, that
took about 80 to 550 instructions more than the interpreter needs for the same
work.

So a function moves to Tier 2 only for ops that are faster there. A new kind of
op needs a loop like those above, measured against Tier 1, before functions
qualify because of it.

- Rejected: the new ops inside `run_fast`. Loops that only count and add then
  measured 26 to 38% slower in CI, though not on every type of machine.
- Rejected: a second copy of `run_fast` for these functions (#555). It protects
  the other loops, but the ops themselves cost as much.
