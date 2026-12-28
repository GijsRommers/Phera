# The check before a release costs less than the release

- Date: 2026-12-27
- Area: speed
- Decided by: Design

While a destructor is due, Tier 2 asks before each release whether it would run
PHP code (2026-12-23). In the CLI benchmarks the answer was always no, no op
left Tier 2 because of it, and asking still took up to 80% extra cycles: a
program paid that for one logger with a `__destruct`.

- A call or return that gives nothing up does not ask.
- An object that holds only scalars and strings is settled by one look at its
  properties, whoever else owns it.
- For several values, the first question is whether one of them has all its
  owners among them. If not, nothing goes, and nothing is looked into.
- The walk stops after 256 values, or 32 that have other owners, and counts as
  "runs code". The interpreter then releases the value. For a large list,
  leaving Tier 2 costs less than looking at every value twice. A hash table of
  owners was a third of the time of `bench-object-sort.php`.

When a destructor runs does not change: a release that might run one is still
the interpreter's alone.

- Rejected: releasing first and leaving after the op when a destructor waits.
  The ops of a function that was put into its caller all have the bytecode
  position of the call, so the call would run again. And a return releases
  several values, between which the destructors have to run.
