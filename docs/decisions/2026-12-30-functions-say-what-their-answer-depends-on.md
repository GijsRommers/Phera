# A function's registration says what its answer depends on

- Date: 2026-12-30
- Area: Server and requests
- Decided by: Claude (design), approved by the plan's orchestrator

## Decision

A worker keeps the state of an application's first steps for its next requests
(the automatic checkpoint). Which steps can be kept is a fact of each step, so
it is stated where the step is defined:

- **A built-in function** says in its registration what decides its answer
  (`DependsOn`): its arguments, what the worker checks (the working
  directory), or `Unknown`. `Unknown` is the default and ends the checkpoint.
- **A VM instruction** is listed in `Vm::prefix_instruction`, in one `match`
  without a rest arm. A new instruction does not compile until someone decides.

Debug builds count how often a function asks for extension state while a
checkpoint is being looked for. A function that says it depends on its
arguments and asks for state fails an assertion. A direct call of the system,
such as reading the clock, is not caught: that is for review.

This replaced a list of 21 function names in `snapshot/prefix.rs`. Where
checkpoints end did not change. Calls that are allowed only for some arguments
(`str_replace` without a count, `ini_get`, `getenv`, a successful `assert`, the
file checks) are still judged at the call.

## Turned down

- **Taking every synchronous "lean" function**: `time` and `getmypid` are lean.
- **More values** (clock, random, request, files): they would all end the
  checkpoint, as `Unknown` does.
