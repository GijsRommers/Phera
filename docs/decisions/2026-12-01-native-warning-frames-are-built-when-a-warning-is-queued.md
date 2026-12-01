# Native warning frames are built when a warning is queued

- Date: 2026-12-01
- Area: Speed and method
- Decided by: Design

## Decision

With a PHP error handler installed (every Laravel request has one), a native
call no longer copies its arguments into a trace before it runs. The frame a
warning shows to the handler, to `debug_backtrace()` inside it and to an
exception it throws is built only when a warning is queued:

- A synchronous body runs no PHP, so after it returns the warnings queued
  since it started are its own and get its frame, built from the arguments
  it still has.
- The argument parser checks after each argument. A warning about argument
  `n` shows the arguments before `n` converted and `n` as it was passed
  (`str_repeat('ab', 2.5)` shows `2.5`); the value before conversion is kept
  only for an argument the parser may convert.
- An asynchronous body can run PHP, which hands queued warnings to the
  handler before the body returns. It publishes the copies of its arguments
  it already keeps for an exception's frame, and a warning queued during it
  builds the frame from them.

The general call path's description of a native function (`Callee`) comes
from a per-worker table indexed by the function's registry number instead of
being rebuilt, with a `String` per parameter, on every call that leaves the
lean path (a by-reference argument, a conversion, a named argument).

A frame built after the body shows a string argument converted in place, as
PHP does (`hex2bin(123)` warns with `hex2bin('123')`), and a native method's
`#[\SensitiveParameter]` arguments are now redacted in warning frames too.

## Why

Laravel profiles on Hades showed the eager trace (`native_parameter_trace`,
`NativeTrace::snapshot_arguments`, a boxed future) on every native call,
about 1.6% of the request, although nearly every call succeeds. Measured in
instructions per call with a handler installed: `array_keys` 6270 to 4205,
`str_pad($s, '20')` 7684 to 4352, `preg_match($p, $s, $m)` 14876 to 7995
(9648 to 8059 without a handler, from the description table).

## Turned down

- **Copying the arguments into a stack buffer instead of a PHP array.** Still
  a copy per call for a frame that is almost never shown.
- **Re-running the parser on a warning** to recover the values before
  conversion: a diagnostic the handler does not take would be reported twice.
