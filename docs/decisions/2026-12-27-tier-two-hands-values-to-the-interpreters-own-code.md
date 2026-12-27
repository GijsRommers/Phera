# Tier 2 hands values to the interpreter's own code

- Date: 2026-12-27
- Area: speed and method
- Decided by: Design

Tier 2 worked on numbers and on arrays with integer keys. A string `===`, an
element with a string key, `??`, `isset`, a concatenation or a call to `count`
made it leave, so a function with one of these ran in the interpreter.

Tier 2 now runs these where its registers are. The number cases stay written
out in `run_fast`. Everything else goes through one place, `values.rs`, which
reads the operands in the registers and calls the operators, casts and array
lookups that the interpreter uses. There is one rule for what those cannot do
quietly: a helper answers "not done" before it has changed anything, Tier 2
leaves, and the interpreter runs the same instruction from the start. Warnings,
exceptions, `ArrayAccess`, `__toString`, and the release of a value whose
destructor runs PHP code are therefore only ever done by the interpreter.

A built-in runs in Tier 2 only when it looks at its arguments and at nothing
else. Which function an unqualified name in a namespace means is looked up for
each request, because another file can define that name later.

- Rejected: an op of Tier 2 for each operation. Each arm in `run_fast` changes
  which registers its other ops get, also for programs that never use it. The
  new operations share one arm, and what differs is read from the bytecode
  instruction that Tier 2 would otherwise leave for.
- Rejected: separate versions of the operators for Tier 2. Two versions of
  PHP's comparison and key rules would have to be kept the same by hand.
