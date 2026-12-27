# Tier 2 hands values to the interpreter's own code

- Date: 2026-12-27
- Area: speed and method
- Decided by: Design

Tier 2 worked on numbers and on arrays with integer keys. A string `===`, an
element with a string key, `??`, `isset`, a concatenation or a call to `count`
made it leave, so a function with one of these ran in the interpreter.

Tier 2 now runs these where its registers are, but not in its loop. An op that
the loop cannot answer from numbers ends it, as before. What is new comes after
that: `go_on` in `values.rs` runs the op, and those after it for as long as they
are ops for there, with the operators, casts and array lookups of the
interpreter. Then the loop goes on.

There is one rule for what those cannot do quietly: they answer "not done"
before they have changed anything, Tier 2 leaves, and the interpreter runs the
same instruction from the start. Warnings, exceptions, `ArrayAccess`,
`__toString`, and the release of a value whose destructor runs PHP code are
therefore only ever done by the interpreter.

A built-in runs in Tier 2 only when it looks at its arguments and at nothing
else. Which function an unqualified name in a namespace means is looked up for
each request, because another file can define that name later.

- Rejected: asking for help from inside the loop, in the arms of comparisons,
  conditions and elements. Each value that an arm of `run_fast` needs changes
  which registers its other ops get, also for programs that never use it.
- Rejected: separate versions of the operators for Tier 2. Two versions of
  PHP's comparison and key rules would have to be kept the same by hand.
