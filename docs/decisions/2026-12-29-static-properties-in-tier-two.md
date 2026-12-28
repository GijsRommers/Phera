# Tier 2 reads and writes static properties

- Date: 2026-12-29
- Area: speed and method
- Decided by: Measurement

`self::$made++`, `return static::$instance` and `self::$last = $value` run in
Tier 2. A function with one of them no longer keeps itself, and the loops that
call it, in the interpreter.

One op does all of it, out of line. It takes the property's storage slot from
the site that the interpreter filled the first time (see
`2026-12-27-late-static-properties-keep-their-slot.md`), so Tier 2 finds no
property itself and has no table of its own.

The op leaves the instruction to the interpreter when

- the site is empty, or `static::` can name another class's property there;
- the property has no value yet;
- it writes or steps a property that a PHP reference shares, or a value that
  the property's type does not take as it is;
- the old value has a destructor to run.

An element (`self::$cache[$key]`) stays in the interpreter, as elements by key
do in general (`2026-12-27-strings-and-elements-by-key-stay-in-tier-one.md`).

- Rejected: an op for each of reading, writing and stepping. They would share
  all but their last lines, and every op in `run_fast` costs the others.
- Rejected: finding the property in Tier 2 when the site is empty. The
  interpreter does it once per place in the code.
