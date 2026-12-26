# A built-in reads its arguments where they are

- Date: 2026-12-25
- Area: speed and method
- Decided by: Design

A call of a built-in function that does next to nothing, such as `abs($i)`,
cost the interpreter about 300 instructions with the function itself.

Most built-ins read their arguments and keep nothing. They now get the places
of the arguments instead of copies in a frame: in the interpreter loop, a call
written with positional arguments runs on the registers of the caller. It
needs no prepared call and no record.

The loop runs the function that the VM would run, after the same check of the
arguments' types. A call that needs a conversion, a callback or the VM has
changed nothing, and the general path makes it. When a function that ran has a
warning or an exception, the loop ends after the call, and the VM publishes it
with the location and the trace of an ordinary call.

A function can only run this way if it is registered as `lean`: it gets a
`NativeEnv`, not the whole `Context`. A function that uses nothing else should
be registered so. `NativeEnv` therefore also says where output started, which
`header()` and `headers_sent()` ask.

- Rejected: an operation for calls of built-ins in Tier 2. Its loop has more
  values than the processor has registers. With the new operation the number of
  the current one moved from a register to memory, which every operation pays
  for. Even with the built-ins run after the inner loop instead of inside it,
  arithmetic took 4% more instructions and 11% more cycles. Most of those calls
  cost no less in Tier 2 than in the interpreter loop.
- Rejected: a Tier 2 loop that keeps a pointer to the current operation instead
  of its number, to free a register for that. In both forms that were tried
  arithmetic took more instructions, 12% and 17%.
- Rejected: copies of small built-ins inside the loops. Each would be a second
  place that has to match PHP.
