# Small functions go into their callers

- Date: 2026-12-27
- Area: speed
- Decided by: Design

A call in Tier 2 costs about 300 instructions, and the body of a function like
`return $a + $b;` about 30. When Tier 2 compiles a function, it now replaces
the calls of functions that only calculate by the ops of those functions
(`fast_tier::inline`). `$r = f($i, 3)` went from 486 instructions a round to 86
(PHP: 268).

- Only ops that Tier 2 already had are used, so the loop that runs them
  (`run_fast`) is the same.
- A body may read its arguments and write its own registers, and nothing else:
  no calls, no loops, no properties, no output. Until the result is stored,
  nothing has happened that anyone can see. An op that meets a value it does
  not take leaves Tier 2 as always, and the interpreter makes the whole call,
  with its warnings, its conversions and its place in a backtrace.
- Declared parameter and return types of one or two of null, bool, int and
  float are tested by tag. Another value goes to the ordinary call, which is
  still there after the body.
- An argument that may have to be destroyed when the function returns stays
  with the ordinary call.
- The registers of the body are above the caller's frame and are not emptied
  for each call. So a body in which a variable can be read before it is
  written stays a call.
- A function takes in at most 24 ops per call, three functions deep.

- Rejected: more shapes for `LeafBody`, which answers a few one-line bodies at
  the call. It still pays for the call's arguments and looks at the shape in
  every round.
- Rejected: doing this in the compiler, for the bytecode. The interpreter needs
  the call for warnings and backtraces, and functions of other files are only
  known at run time.
