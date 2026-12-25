# A running loop asks for Tier 2 again

- Date: 2026-12-24
- Area: speed and method
- Decided by: Design

Tier 2 runs some functions only in part and returns to the interpreter for what
it lacks, such as most built-ins. The interpreter entered Tier 2 for such a
function only when it started a batch. A built-in that had to be awaited ended
the batch, so the loop after it got Tier 2 by accident. When `range()` became
cheap enough to be answered inside the loop, the batch no longer ended, and the
`sieve` of `Zend/bench.php` ran its hot loops in the interpreter: 4.8 times the
instructions.

The interpreter now asks for itself. After 64 backward jumps it offers the
running loop to Tier 2. When Tier 2 does nothing with it, the distance doubles,
up to 4096, so a loop that Tier 2 cannot run is hardly asked about. When Tier 2
did run, the distance is 64 again.

The backward jump still compares one counter with one limit. The limit was the
fixed 65,536 of the hand-over to the VM, and is now the nearest of the two.

- Rejected: ending the batch after such a built-in, as before. That is the cost
  the change to the built-ins removes.
- Rejected: asking at every backward jump. A loop with a built-in in it would
  try, and fail, in every round.
