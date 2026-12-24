# Tier 2 runs while a destructor is due, and asks before it releases

- Date: 2026-12-23
- Area: speed and method
- Decided by: Design

While one live object had its destructor due, one generator waited inside a
`try` with a `finally`, or one stream was open, Tier 2 did not run at all: it
cannot run PHP code in the middle of an op. A program needs only one such
object for its whole life to lose it, and `Zend/bench.php` then took eight
times the instructions.

Tier 2 now runs then too. Before an op gives up a value, it asks whether that
release would run PHP code (`phera_value::releases_run_code`). If so the op is
left to the interpreter with nothing done yet, as for any other case an op does
not cover. The interpreter releases the value and runs the destructor where it
always did, so PHP's order stays the interpreter's alone.

The question follows the release: a value goes with its last owner, and only
then what it holds, and an owner that is given up together with others counts.
What cannot be looked into (a built-in class's hidden state, a value borrowed
elsewhere, nesting deeper than 64) counts as running code.

Tier 2 makes no object with a destructor, so whether one is due does not change
while it runs. It has a copy for each case (`run_fast::<DUE>`), as the
interpreter's loop has with `GUARDED`: the copy for nothing due asks nothing.

- Rejected: letting Tier 2 queue the object and leave after the op. A `clear`
  or a return releases several values, and the destructors have to run between
  them.
- Rejected: a flag tested at run time. It cost 1 to 5% of the instructions of
  the benchmarks that call many methods, with nothing due.
- Rejected: marking the values that can reach such an object. Every write
  would have to keep the mark.
- The bodies of AOT 2.0 still do not run while a destructor is due.
