# Known files are included in the loop

- Date: 2027-01-02
- Area: Speed and method
- Decided by: Claude (design), approved by the plan's orchestrator

## Decision

`include` of an absolute path enters the file's frame from the interpreter's
loop when the worker has the file and need not look at it again. Before, each
one left the loop for an async call, which then had nothing to wait for. Only
where the work happens has changed: the same lookup decides whether a file is
still fresh, and the same code runs it.

The list of included files holds the compiled files, which have their paths
already, in place of a copy of each path.

## What stays on the async path

A relative path, a path that is no string, a stream wrapper, a pending error
handler, and a file that is missing, new, or due for another look at its time
of change. So every warning of `include` still comes from one place.

## Turned down

- **Keeping what a built-in call in a namespace means for the rest of a
  request**: measured, no gain. The cost is in the first run of each place.
- **Remembering the file of a class**: see
  [autoloaders run as ordinary frames](2027-01-01-autoloaders-run-as-ordinary-frames.md).
