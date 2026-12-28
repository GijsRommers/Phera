# A call lends its arguments

- Date: 2026-12-28
- Area: speed
- Decided by: Design

A call in Tier 2 gave the callee a handle of its own on every string, array
and object it passed: a copy, a heap slot, and a search through the callee's
registers at the return. Most functions only read their parameters. The caller
waits for the whole call, so its register keeps the value alive anyway.

- Lowering finds the parameters, of the first eight, that no op of the function
  writes, empties or changes in place (`fast_tier/borrowed.rs`). The list of ops
  there has no default: a new op has to say what it does.
- A frame has eight bits for it, so an argument after the eighth is never lent.
- The call puts the number of the caller's heap slot in the callee's register
  and marks it in the frame's `Entered`. The slot of `$this` was shared in this
  way already.
- A return empties the marked registers and releases nothing. If it returns one
  of them, the caller gets a handle of its own.
- Whoever leaves Tier 2 first gives every frame its own handles, so the
  interpreter, backtraces and exceptions see ordinary frames.
- An argument that the call takes from the caller, such as a temporary, is moved
  as before. So is one that is a PHP reference, or not of the declared type.

- Rejected: a tag of its own for borrowed values. Every op would have to know it.
- Rejected: doing it in the loop that copies the scalars. It saved another 50
  instructions for each such call, but calls that pass only numbers took up to
  1.5 % more instructions, as the loop had to keep more values across a call.
