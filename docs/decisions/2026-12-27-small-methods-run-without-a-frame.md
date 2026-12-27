# Small methods run without a frame

- Date: 2026-12-27
- Area: speed
- Decided by: Design

Many methods do one thing: `return $this->total + $by;`, `$this->hits++;`,
`$this->name = $name; return $this;`. Making the frame for such a call and
leaving it cost several times what the body does. Both tiers now run them at
the call, on operands that borrow from the caller.

- Such a method is seven bytes in the call site (`calls::method_steps`): two
  operands, an operator, a property slot and what it answers.
- When every declared type takes an integer, the site knows that once, and a
  call with integers asks for no type at all.
- Nothing there warns, throws, converts or calls PHP code. A call that needs
  one of these gets its frame and starts from the beginning. So the answer is
  known before the property is written.
- The shapes `Properties`, `IntegerProperty` and `Write` of a call site are gone:
  a step does what they did.
- `return $this->count + 1;` keeps an arm of its own in Tier 2 (`PropertyStep`),
  with the same seven bytes. Through the general step, the two calls in each
  round of `bench-objects` cost 81 instructions more.
- `run_fast` and `Machine::run` have the same source as before.

- Rejected: one more shape for each kind of method. There were three already,
  each for one body and one type of value.
- Rejected: running any short body (branches, default values, several
  operators) straight from its bytecode at the call. It was built and measured.
  In Tier 2 it was slower than a frame except for bodies with a branch, and a
  warm request of two applications had one such call.
- Rejected: copying the body into the caller's Tier 2 code, as with small
  functions. The class of the object is only known at run time, so it needs an
  op that tests the class. That is a further step.
