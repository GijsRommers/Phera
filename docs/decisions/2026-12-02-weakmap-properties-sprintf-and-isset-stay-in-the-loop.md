# WeakMap properties, `sprintf` and `__isset` stay in the interpreter loop

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A property that holds a `WeakMap` is read and written through its
  native dimensions from the loop.** Laravel's `Once` keeps one in
  `$this->values`; `$this->values[$object]`, `isset()`, `??`, `empty()`,
  `unset()` and `$this->values[$object][$key] = $value` no longer leave the
  loop. The plain array-property read is not changed: the WeakMap read is
  tried only once it has declined (`fetch_path` before `further_step`), in a
  cold function. `DirectDimensions` gains an optional `update` handler that
  changes an element in place, so a nested write does not copy the element
  array; WeakMap fills it.
- **Replacing a WeakMap entry writes over the attachment on the key.** It
  used to search the map's key list and squeeze it once that list was full,
  an O(n) pass on every replacing write.
- **`sprintf` renders in one buffer.** Literal runs are copied whole, `%s` of
  an integer and `%d` write digits without a temporary string, and `%f`/`%e`/
  `%g` take Rust's exact decimal formatting (round half to even on the exact
  value, as zend_dtoa does) instead of a digit loop over a big-number
  expansion. A test compares both on special values and 400 random doubles.
  A literal format with only `%s`/`%d` was already compiled to string
  building; it now appends into one register (`Concat` with destination ==
  left appends in place when the string is not shared) instead of making a
  new string per piece.
- **`isset()`, `empty()` and `??` of a property enter `__isset` from the
  loop.** The frame's side-table entry says what its result becomes
  (`IssetEntry`): a bool for `isset()`, or for `empty()` and `??` a truthy
  result enters `__get` next. `empty()` keeps the `__isset` guard set while
  that `__get` runs, as PHP does; `??` drops it first. Without `__isset`,
  `isset()` is false, `empty()` true and `??` calls `__get` directly.
  `FrameExtras::magic_guard` became a count (`magic_guards`) for the two
  guards of `empty()`.
- **A closure passed to a `callable` parameter is accepted without resolving
  it.** It is callable by construction; the check used to format a name and
  resolve the callable on every call.

## Why

Measured against the parent commit, in instructions per operation (lowest of
three) or in µs per operation at a load average near 2, with `php -n` 8.5.13
beside it:

| Case | Before | After | PHP |
| --- | --- | --- | --- |
| `Once::value()` hit (instructions) | 33,667 | 10,986 | 1,735 |
| `$this->values[$object]` read (instructions) | 9,714 | 3,911 | 490 |
| `$this->values[$object] = $v` (instructions) | 14,677 | 5,275 | 884 |
| `isset($this->values[$object])` (instructions) | 9,813 | 4,240 | 420 |
| `sprintf('%.2f')` (µs) | 1.491 | 0.143 | 0.105 |
| `sprintf('%s:%s:%s')` (µs) | 0.172 | 0.080 | 0.026 |
| `hash('xxh128', sprintf(..))` (µs) | 0.227 | 0.158 | 0.077 |
| `isset($m->prop)` with `__isset` (µs) | 0.500 | 0.119 | 0.032 |
| `empty($m->prop)` (µs) | 0.701 | 0.230 | 0.056 |
| `$m->prop ?? $d` (µs) | 0.690 | 0.222 | 0.063 |

`bench-*.php` and `Zend/bench.php` stay within 0.13% instructions, apart
from `bench-natives` -1.9%, `bench-calls` -1.4% and
`bench-framework-patterns` -0.35%. A plain `$this->items[$key]` read costs
what it did.

The VM's own `empty()` on a property called `__isset` a second time inside
the `__get` it ran; PHP does not. That is fixed on both paths.

## Turned down

- **Checking for an object inside the element walk.** It was the first
  version: one branch per index step, but it changed the code generated for
  `fetch_path` and cost every array-property element read 27 instructions
  (+0.55% on `bench-framework-patterns`). A check after the walk, inside the
  property borrow, still cost 9. The read is now tried after the walk has
  declined, outside it.
- **`__get` in the middle of a chain** (`$chirp->user->name`, where `user`
  comes from `__get`). The loop would have to resume the rest of the path
  after `__get` returns, and a return cannot continue the VM's general read.
  Splitting read chains into one `FetchProp` per step in the compiler would
  make it fall out of the `__get` entry that exists; that is a separate
  change.
