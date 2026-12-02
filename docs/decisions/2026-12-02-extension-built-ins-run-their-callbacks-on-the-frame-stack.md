# Extension built-ins run their callbacks on the frame stack

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

An extension can write a built-in that calls PHP back once per item as a
state the VM steps, a `CallbackLoop` (`phera_extension_api::callback_loop`),
registered next to its async handler with
`Registry::function_with_callback_loop`. The state never calls PHP: each step
says what it needs next (`LoopStep`): call callback number `n` with this
argument, convert this object to a string (its `__toString()`), or done with
this result. The VM keeps the state on its native loop stack, next to
`array_map` and the user sorts (`crates/vm/src/calls/native_extension_loops.rs`),
enters each callback as an ordinary frame marked as returning to the built-in,
and hands what it returns to the next step. A callback that throws unwinds its
frame, and the state's `abandon` does what PHP still does on the way out
before the exception goes on. `phera-vm` does not depend on any extension.

`preg_replace_callback` and `preg_replace_callback_array` are the first: both
are one state, `Replacement` (`crates/extensions/pcre/src/callbacks.rs`),
which keeps where its scan is (`scan::Cursor`) between matches. Their async
handlers step the same state, awaiting each call, so the two paths cannot
drift apart.

The VM takes the loop when the call is plain (no named arguments, no error
handler waiting to run, the arguments of the types the binder passes on
unchanged) and every callback resolves without the autoloader to PHP code
that runs as an ordinary frame (a closure, a function or a method, by-value
parameters, not a generator). Everything else runs the async handler.

## Why

Carbon's `isoFormat()`, on every date Laravel serialises, runs
`preg_replace_callback` with a bound closure once per token of the format. On
Hades, `finish_native_window_at` was 79% of `isoFormat()`: each match paid a
prepared call, a callback window, a fresh interpreter loop and two boxed
futures (`context.call` and `context.stringify`) before the closure ran.

The state also fixes what the old async code got wrong against PHP 8.5: a
callback's exception and a warning inside a callback now show the built-in
in their trace, and a `__toString()` that throws (or an object without one)
no longer stops the remaining subjects of an array from being counted.

## Turned down

- **A PCRE-specific path in the VM**: it would couple `phera-vm` to
  `phera-ext-pcre`, and the next extension callback (`mb_ereg_replace_callback`,
  `iterator_apply`) would need another one.
- **Keeping the async code and a second, frame-stack copy of the matching**:
  two copies of the `$count`, `preg_last_error()` and exception rules to keep
  equal.
- **Continuing the loop inside `Machine::run`** as `array_map` does: a step
  needs the `Context` (the PCRE error state, warnings), which the loop does not
  hold. A step leaves the loop with the callback's value and comes back.
