# By-reference and selected natives run in the loop; literal patterns are found by address

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A variable sent to a by-reference parameter no longer leaves the batch
  loop.** `preg_match($pattern, $subject, $matches)` arrives at `Call` with
  `$matches` already a reference (the send made it one, an undefined
  variable included). When the parameter takes any type (`Mixed` or
  untyped) the binder would convert nothing inside the reference, so
  `call_native` and `call_lean_native` run the synchronous body as the
  arguments are (`accepts_with_references`). Every other argument still has
  to be of a type its parameter takes as it is.
- **`call_native` asks an asynchronous function's sync selector too.**
  Selectors were consulted only by `CallNativeDirect`; a call that takes the
  general `InitCall`/`Send`/`Call` route (an arrow function or a method call
  among the arguments) went to the async path even for `implode(',',
  $strings)`. The registry keeps the selectors in a flat vector by function
  number (`Registry::sync_selector_at`), next to `functions`, so a call does
  not hash the name.
- **New selectors:** `array_unique` (no object, no reference, and no array
  under `SORT_REGULAR`, which compares arrays element by element), whose
  synchronous body polls the general body once (it never waits without
  objects, as `zend_sort::order` already relies on); `preg_replace` and
  `preg_filter` when pattern, replacement and subject are strings or arrays
  of strings.
- **The future every native call awaits is small.** `finish_native_window_at`
  takes a native function's arguments out of the window synchronously and
  runs `native_entry_origin`, whose synchronous part (`native_entry_sync`)
  binds and runs a synchronous body without building a future. A
  deprecation notice, an autoloader for a callable, a string conversion that
  may run `__toString`, native methods, intrinsics and extra named arguments
  run in boxed futures of their own (`native_entry_waiting`,
  `finish_other_native_window`).
- **A literal pattern is found by the address of its interned string.**
  Eight direct-mapped slots in front of the PCRE table hold
  `(&'static InternedStr, Settings, Rc<Compiled>)`; a hit compares one
  address and the settings, with no hashing and no byte comparison. Interned
  strings are immortal and unique per byte string, so the address is the
  identity. A miss falls back to the table and takes the slot.

## Why

Hades' profile of Laravel `/api/v1/chirps` on `d38d1789d` had
`finish_native_window_at` as the largest function of the VM (55 KB, twice)
and by-reference `preg_match` and `implode`/`in_array`/`array_search`/
`array_unique` going through the async path. Measured on this Mac
(instructions retired, lowest of five, against `d38d1789d`):
`preg_match($literal, $s, $m)` loop -17% (cycles -25%), `preg_replace(...,
$count)` -29% (cycles -37%), the four array functions through the general
call path -35% (cycles -44%). The hot `finish_native_window_at` poll is
12.8 KB (was 41.9 + 40.8 + 11.4 KB here); the cold boxed part is about
31 KB. `Zend/bench.php`, `bench-natives.php` and
`bench-framework-patterns.php` are within 0.5% instructions. Laravel
`/api/hello` (loadtest app, sequential) is +0.25 to +0.37% instructions with
cycles level: a call-boundary cost spread over the native path, not in the
new selectors or the PCRE cache (which went from 22k to 10k instructions per
request).

## Turned down

- **Keying the PCRE table itself by address for literals.** The same bytes
  built at run time would then compile a second time; the slots in front
  share the compiled pattern with the table.
- **A sync rewrite of `array_unique`.** It would duplicate the general body;
  polling the general body once keeps one implementation.
- **Boxing `run_async_native_function`.** It would add an allocation to every
  asynchronous native call; its own awaits are on boxed futures already.
- **Lowering by-reference native calls to `CallNativeDirect`.** The rest of
  `preg_match(..., $m)`'s cost is the general call protocol (describing the
  call, cloning the `Callee`, making the reference); that is compiler and
  send-path work for a later change.
