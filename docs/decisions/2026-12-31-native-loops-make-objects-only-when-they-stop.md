# Native loops make objects only when they stop

- Date: 2026-12-31
- Area: Speed and method
- Decided by: Design

## Decision

In a loop that is one native body with its calls, `new` makes no object. The
body has a word for each declared property and one for the id. The VM makes the
objects that are alive when the loop stops.

PHP code can see the id of an object, and PHP gives the id of one that has gone
to the next new one. So the body also has the ids that come next, and gives them
out and takes them back in PHP's order: a new object gets its id before the old
one in the same variable goes, the variables of a function go in their order, and
its `$this` after them.

An object that lives from one round to the next is taken over when the loop is
entered. Only registers may hold it, it may be nothing but its declared
properties, and its class must be one that `new` in native code could make: a
class with `__set` hears about a property that was `unset()`. When the loop
stops, the object gets its values back and stays the same one.

What the body relies on is proved at every entry, as for calls: the class that
`new` finds, its properties with their first values, and the code of the
constructor.

## Why

Loops that make a small object in each round spent most of their time on the
object: memory, reference counts and the id. Nothing outside the loop ever saw
it.

## Measured

Against the commit before it, both built with fat LTO and without a profile, in
millions of cycles with the JIT on:

| Benchmark | Before | After |
|---|---|---|
| `bench-objects` | 231.0 | 34.6 |
| `bench-typed-objects` | 363.0 | 39.3 |
| `bench-function-objects` | 274.8 | 35.8 |

No other benchmark runs more than 0.2% more instructions, with the JIT on or
off.

## Rejected

- Objects in memory of their own, handed out by the native code. Every read and
  write would still go through memory, and the VM would have to know them.
- New ids for the objects that are left. `spl_object_id()` and `var_dump()` show
  them.
- Taking over an object that something else holds as well. A write to it would
  have to be visible there.
