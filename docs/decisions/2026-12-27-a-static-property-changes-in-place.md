# A static property changes in place

- Date: 2026-12-27
- Area: Speed
- Decided by: Measurement

## Decision

`static::$made++` and `self::$total += $n` change the value of the static
property where it is, in the interpreter loop. Before, only an element below a
static property (`self::$counts[$key]++`) did; the whole property took the
general path, which looks up the class and the property by name and writes
through the place that a path names.

The write keeps the conditions of a plain assignment (`self::$total = $n`): the
property has a value, no PHP reference shares it, and its type and the scope
allow the write directly. Everything else still takes the general path: the
first value, a reference, an overflow, `private(set)` from outside, a wrong
type.

`$name ?? 'none'` of a plain variable is now read by the step that already
reads `$row['name'] ?? 'none'`, together with the test that follows.

## Measured

`new static(...)` whose parent constructor counts its objects in a static
property: 4,571 to 1,913 cycles. `bench-calls`: 3.9% fewer instructions,
`bench-framework-patterns`: 1.2% fewer.
