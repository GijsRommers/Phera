# Native calls build small futures, and PCRE reads its settings by slot

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A synchronous native function that the interpreter loop could not run
  in the batch builds no future.** `finish_native_window_at` takes the
  call apart in a plain function (`start_native_window`): the arguments
  bind and the body runs before anything is awaited. An asynchronous body
  is awaited in the future its handler boxed already
  (`start_async_body`, `end_async_body`), with no second box around it.
  Everything rarer (a call that has to wait for an autoloader or a
  deprecation notice, a class miss, a property view, a native method, an
  intrinsic) goes on in a boxed future of its own.
- **Rare work in the interpreter's futures is boxed on its own.** The
  error handling of `execution_path` (class miss, debugger, error
  handlers, generator releases, unwinding) is one boxed `recover`; the
  `NativeView`, `NativeMethodHook`, `Destructors` and generator-release
  arms of `interpret_frames` are boxed; `interpret_frames` borrows the
  pending exit instead of holding a second copy. Inside native methods
  and intrinsics (`finish_other_native_window`, boxed for every call of
  an asynchronous native method), the snapshot intrinsic, the extra-named
  path, an enum method's class lookup, autoloading of callable parameters,
  string conversions and reflected hook continuations are boxed.
- **Callbacks.** A native function called as a callback (`array_map('trim',
  ...)`, `Closure::fromCallable('strtoupper')`) is no longer boxed: it
  runs through the same synchronous start. `autoload_callable` boxes its
  class lookup, which only a callable that names a class reaches, and a
  callback's queued error handlers are drained in a boxed future.
- **Size limits are tests.** `interpreter::future_sizes` and
  `calls::tests::native_method_future_stays_small` fail when one of these
  futures grows past its limit; a new `.await` that makes one larger
  belongs in a `Box::pin`.
- **`pcre::settings::read` fills its slot.** Without an `ini_set` of a
  `pcre.*` setting the slot stayed empty, and every `preg_*` call fell
  back to a search by `TypeId` through all of the request's state. It now
  uses `slot_or_default`, so the first call fills the slot and a fork of a
  snapshot copies it. `RequestState::slot`'s own fallback searches only
  the unslotted state, where a value made by `get_or_default` is.

## Why

The Laravel 13 profile (Hades `2441-pgo`) had 15% of all `memmove` in
boxing the interpreter's future at every re-entry from native code, and 7%
of `memmove` plus 10% of all `mimalloc` in a 1,760-byte future boxed for
native calls. Sizes in bytes, before and after:

| Future | Before | After | Boxed when |
| --- | --- | --- | --- |
| `execution_path` (was the block in `continue_execution_path`) | 2,400 | 496 | every re-entry from native code that leaves the batch |
| `interpret_frames` | 2,200 | 344 | inside the above |
| `finish_native_window_at` | 624 | 184 | inline; a synchronous body awaits nothing |
| `finish_other_native_window` | 1,752 | 728 | every asynchronous native method or intrinsic |
| `finish_callback` | 600 | 480 | every callback through `Context::call` |
| native function as a callback | about 640 | none | was boxed for every such callback |

The largest piece was `complete_native_view_result` (1,952 bytes, the
`json_encode` property-view continuation), inline in `interpret_frames`.

Retired instructions against `244162488`, release builds (fat LTO, no
PGO), the two binaries run in turn and the lowest of seven taken (this
machine varies by up to 0.5% between runs of the same binary):

| Case | Before | After | Change |
| --- | --- | --- | --- |
| `bench-reflection` | 4,117M | 4,065M | -1.26% |
| `artisan route:list --json` (Laravel app) | 3,902M | 3,871M | -0.81% |
| `bench-spl` | 9,728M | 9,689M | -0.40% |
| natives micro-benchmark (`preg_match`, `format`, callbacks) | 9,390M | 9,364M | -0.28% |
| `bench-natives` | 1,123M | 1,120M | -0.26% |
| `bench-closures` | 3,399M | 3,396M | -0.08% |
| `bench-framework-patterns` | 5,559M | 5,558M | -0.01% |
| `bench-calls` | 4,121M | 4,122M | +0.01% |
| `bench-methods` | 3,798M | 3,798M | +0.01% |
| Eloquent `row` loop (lowest of five) | 5,250M | 5,251M | +0.02% |
| `Zend/bench.php` (lowest of five) | 1,639M | 1,640M | +0.06% |
| `bench-function-array` | 856M | 857M | +0.13% |

Per case, 200,000 iterations (100,000 for reflection), lowest of three:
`ReflectionAttribute::newInstance` -3.8%, `array_walk` with a closure
-4.5%, `ReflectionMethod::invoke` -2.9%, `iterator_to_array` of a
generator -1.6%, `str_repeat` of a `Stringable` -1.5%, `preg_match` -1.3%,
`newInstanceArgs` -1.2%, `json_encode` of a `JsonSerializable` -0.7%.
`phera serve` on `/plaintext`, `/json` and `/users/7` stays within its
run-to-run noise (about 5% for the whole server process). Every
`bench-*.php` prints what PHP 8.5 prints.

## Turned down

- **Boxing the rest of every asynchronous native function call.** The
  first version boxed it (728 bytes) and cost `json_encode($object)`
  2.3%; awaiting the handler's own boxed future costs nothing extra and
  keeps the interpreter's future at 344 bytes.
- **Running PHP callbacks eagerly inside `Context::call`** (returning a
  ready future when the callback returns within one batch). It would save
  the 480-byte box per callback, but a native could build such a future
  and drop it without awaiting; most callbacks of framework code run on
  the frame stack already (`calls::native_loops`).
- **Changing `Vm::call_native_direct` and `call_sync_native_method`.**
  Both already run the handler on a stack array of arguments with no
  `Vec`, `Rc` clone or future; their cost in the profile includes the
  handlers. What is left is leaving `Machine::run`, which a synchronous
  handler needs because it takes the whole VM as its `Context`; running
  them inside the loop needs the loop to lend out a `Context`, a larger
  redesign.
- **Remembering the default timezone.** `zone::current` without
  `date_default_timezone_set` still reads `date.timezone` and builds the
  zone; Laravel sets the zone at boot, so its requests take the slot.
