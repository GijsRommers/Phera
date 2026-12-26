# A function that leaves Tier 2 rests, and is not shut out

- Date: 2026-12-26
- Area: speed and method
- Decided by: Design

Tier 2 gave up on a function for good after it had left it twice at a value of a
type it does not take. The count ran over the whole life of the process, so two
odd values in a million rounds were enough.

Now only leaving within 64 rounds or calls counts, because going in and out
costs about as much as some rounds save. The very first time is free. After
that the function rests, and so does the function whose loop Tier 2 had
entered. A resting function is taken over only from inside a loop, after 64
rounds in the interpreter. Each rest is twice as long as the one before, up to
4,096 rounds. When Tier 2 then runs for 64 rounds, or to the end of the
function, the rest is over.

So a loop that leaves every round pays for going in and out once in 4,096
rounds, and a loop whose values settle down gets Tier 2 back.

- Rejected: a higher limit before the function is shut out. It only moves the
  point at which a long-running server loses the function.
- Rejected: never giving up at all. A loop that leaves every round would pay
  for going in and out each time.
- Rejected: counting the rounds inside `run_fast`. Its registers are so scarce
  that a line on its way out made unrelated loops up to 3% longer. The caller
  sees the rounds in the work that was done.
