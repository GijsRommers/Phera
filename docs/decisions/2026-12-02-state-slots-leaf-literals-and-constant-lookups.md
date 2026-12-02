# Request state by slot, literal leaf methods and cheaper constant lookups

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **Extension state that is read on every call has a slot number.**
  `RequestState` keeps two vectors: `slotted`, indexed by a number each
  type gets the first time it asks (`state_slot!(Settings)` gives it
  `StateSlot::slot()`, a `OnceLock` filled from one process-wide counter),
  and `others`, searched by `TypeId` as before. `slot_or_default::<T>()` is
  one bounds check and one downcast. The mbstring and iconv settings, PCRE's
  last error and settings, date's zone and last errors, JSON's last error
  and the cycle-reference list use it; other state keeps the `TypeId`
  search, and either lookup finds a value the other stored. A fork copies
  both vectors.
- **A method whose body returns one literal is answered without a frame.**
  `FunctionLeaf` gains `ReturnBool`, `ReturnExplicitNull` and `ReturnConst`
  (a string or float of the method's own file). A call site to such a method
  records `SiteOutcome::LeafLiteral`, a 4-byte `LeafLiteral` that holds the
  constant number or one of three reserved values for null, false and true.
  It is recorded only when the return type takes the value as it is, so no
  coercion or `TypeError` can be skipped; an implicit fall-off records it
  only for an untyped or `void` method. The Tier-2 loop writes the value
  into the destination register; Tier 1 handles it in `call_method_slow`,
  not in `call_method` (see below).
- **`self::`, `static::` and a class's own name find the class by pointer.**
  A constant read whose class is an interned name first compares it with the
  called class and the scope class before the class-table lookup; interned
  names are unique per text.
- **A named constant read uses the class's flat constant table.**
  `ready_named_class_constant` indexes `constant_table()` by the file's
  `PropKey` for the name instead of hashing the name into the class's
  `HashMap<String, _>`.
- **Private constants are not inherited**, and a visibility error names the
  class the code wrote (`Cannot access protected constant Child::X`), as in
  PHP. Both were wrong before; the new tests found them.
- **The lexer works out line numbers only when it has something to say.**
  It kept a `LineTable` for every scan to put lines on nesting errors and
  warnings; it now stores byte offsets and builds the table when a message
  is made. `LineTable::fragment` was 0.55% of a Laravel request's profile,
  paid by every `eval`, `token_get_all` and compiled file.

## Why

Retired instructions against `15f01c401` (lowest of three), with `php -n`
8.5 beside the PHP-shaped scripts:

| Case | Before | After | Change | PHP |
| --- | --- | --- | --- | --- |
| getter loop (`return 'id'`/`true`/`null`/`$this->p`) | 11,237M | 9,529M | -15.2% | 4,692M |
| class constants loop | 6,694M | 6,452M | -3.6% | 3,493M |
| Carbon date loop | 104,250M | 104,090M | -0.15% | 19,185M |
| Eloquent model loop | 34,971M | 34,789M | -0.52% | 9,710M |
| `bench-function-loop` | 1,194M | 1,152M | -3.5% | |
| `bench-fib` | 1,054M | 1,027M | -2.6% | |
| `bench-arithmetic` | 824M | 804M | -2.4% | |
| `bench-properties` | 903M | 883M | -2.2% | |
| `bench-object-sort` | 3,663M | 3,603M | -1.6% | |
| `bench-methods` | 3,860M | 3,805M | -1.4% | |
| `bench-objects` | 1,358M | 1,339M | -1.4% | |
| `bench-typed-objects` | 1,683M | 1,663M | -1.2% | |
| `bench-calls` | 4,165M | 4,167M | +0.05% | |
| `bench-natives` | 1,160M | 1,161M | +0.09% | |
| `Zend/bench.php` | 1,650M | 1,646M | -0.24% | |

The other `bench-*.php` scripts are unchanged or lower (up to -1.1%).

Laravel `/api/hello` stays at 12.84M instructions per request (lowest of
five, `hot-cost.py`), cycles 4.16M to 4.15M. Every output is the same as
before.

**Why `LeafLiteral` has no arm in `call_method`.** The first version handled
it next to `LeafInt` there. Under fat LTO the extra arm grew `call_method`
by 67 instructions and made it save two more float registers (`d8`, `d9`)
on entry, which cost every entered method call about 10 instructions
(`bench-calls` +0.5%). Bisecting ruled out the enum's order, its niche, the
constants change and the value's inlining. In `call_method_slow`, now generic
over `GUARDED` so the guarded and unguarded paths each stay one function,
`call_method`'s code is the same size as before, and a literal leaf still
skips the frame.

## Turned down

- **A two-entry cache of dynamic patterns in PCRE.** PCRE already keeps
  compiled patterns by text; a cache in front of it would be a second cache
  of the same thing. The lookup was 0.27% of the Carbon profile.
- **Changing `call_sync_native_method`.** It was 3.1% of the Carbon profile
  including the handlers, about 0.5% of its own. It clones no `Rc` and
  allocates no `Vec` on the common path; what remains is the date handlers
  and leaving the loop, which this change does not touch.
- **A per-site cache of constant values.** The lookups above make the read
  cheap without keeping a copy that would need invalidating.

## Known gaps found on the way, not fixed here

- `function f(): ?int {}` returns null instead of throwing "None returned"
  (compiler).
- `#[\NoDiscard]` on native methods such as `DateTimeImmutable::modify()`
  gives no warning.
- `phera-ext-date --test core` fails on this machine at `15f01c401` as well:
  PHP has tzdata 2026.6, Phera 2026e.
