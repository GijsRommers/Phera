# A foreach in Tier 2 is two registers

- Date: 2026-12-26
- Area: speed and method
- Decided by: Design

Tier 2 left at every `foreach`, so a function with one ran in the interpreter,
and a call to such a function from a hot loop took the caller out as well.

Tier 2 now runs a `foreach` by value over an array. Its state is two registers
above those of the bytecode: the loop's own handle of the array, and the
position of the next round. The handle is a heap value like any other. A write
to the array inside the loop copies it, a return releases it, and a recursive
call has its own, all without code for loops in those places. On entry the loops
of the frame move from the interpreter's table to these registers, and those
that still run move back when Tier 2 leaves.

Loops over objects, by reference and over what cannot be iterated stay in the
interpreter, and so does `$sum[$key] += $value` as a whole body, which it
already runs in bulk.

Most `foreach` loops are short. A function with no other loop for Tier 2 is
therefore taken over only after 1,024 rounds, from inside a loop, and never at
its start. Compiled code keeps such a function too.
When its loops turn out to be shorter than 64 rounds, it rests as a function
does that Tier 2 had to leave (see the decision about resting).

- Rejected: a table of running loops next to Tier 2's frames. Every call and
  every return would have had to look at it.
- Rejected: the interpreter's own table. Tier 2's frames are not in the
  interpreter's stack, so each call would have had to make an entry there.
- Rejected: a round written out in `run_fast`, or one arm there for all four
  ops. Each line in that function changes which registers its other ops get;
  one arm for each op with a single call changed them least. The call takes six
  arguments, all in registers: passing them through memory stalled for longer
  than the rest of a round took.
