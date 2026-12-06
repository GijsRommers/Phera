# Property keys are searched by hash, undeclared names stay interned

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A class's declared property keys have a column of 32-bit hashes beside
  them.** `phera_value::KeyHashes` holds the hash of each key in the list's
  order. `PropertyLayout::slot` and the new `Class::default_keyed` /
  `Class::defaults_keyed` (which replace every
  `class.defaults.iter().find(|p| p.key == key && …)`) compare numbers down
  the column and compare keys only where the numbers match. A list of eight
  keys or fewer is still compared key by key, as a small `PhpArray` is. The
  hashes of `class.defaults` are kept in the same `PropertyNames` slice as the
  name hashes, so `Class` does not grow.
- **A property name that is not declared resolves to the interned string if
  one exists.** `ArrayKey::property_name` looks the bytes up with
  `InternedStr::find`, which never interns, so request data does not grow the
  table. A method or property name in bytecode is interned at load, and the
  unit's name table (`UnitName`) keeps that key next to the text. The magic
  `__get`/`__set`/`__isset`/`__unset` fast path passes the key, so `$name` in
  the method is the interned string, and `$this->attributes[$name]` is
  searched with its stored hash instead of hashing the bytes again.
- **A frame's open `foreach` iterators are tracked by a bitset.**
  `Iterators::is_empty` and `clear` used to walk every 96-byte slot that a
  call depth ever held on each return from a frame with extras; they now test
  and visit the set bits of a `u64`. Iterators from position 63 on share the
  top bit and are cleared by a walk over that tail.

## Why

On the Hades Laravel 13 profile `ArrayKey::eq` was 1.21% of the instructions,
called from `Properties::get_at`, `plan_property_read`,
`typed_property_uninitialized` and `validate_getter_value`: linear key scans
of 30 to 60 declared properties for names that are mostly not declared
(Eloquent attributes go through `__get`). `leave_plain_general` was 2.39%;
about a fifth of it was the iterator walk.

Measured against main 244162488, in instructions retired: scripts are the
lowest of five runs, and Laravel 13 (sqlite) is per request after 200 warm-up
requests, the lowest of two runs of 200 requests.

| Case | Main | This change | Change |
| --- | --- | --- | --- |
| Laravel `/api/hello` | 12.94M | 12.80M | −1.1% |
| Laravel `/api/posts?page=1` | 29.97M | 29.61M | −1.2% |
| Laravel `/api/posts?page=2` | 21.03M | 20.85M | −0.9% |
| Eloquent-like `__get` attributes | 9,156M | 8,249M | −9.9% |
| `bench-properties.php` | 879M | 879M | 0.0% |
| `bench-methods.php` | 3,801M | 3,791M | −0.3% |
| `bench-calls.php` | 4,126M | 4,123M | −0.1% |
| `bench-framework-patterns.php` | 5,561M | 5,556M | −0.1% |
| `bench-objects.php` | 1,332M | 1,332M | 0.0% |
| `Zend/bench.php` | 1,638M | 1,638M | 0.0% |
| `bench-reflection.php` | 4,116M | 4,152M | +0.9% |
| `bench-generators.php` | 4,912M | 4,936M | +0.5% |

`bench-reflection.php` and `bench-generators.php` run none of the changed
searches. A build with only the `phera-value` part of this change already
shows +0.3% and +0.4% on them, and the functions whose size changed are
ones that fat LTO inlined differently (`Machine::run` +320 bytes,
`property_layout` +480), so this is placement of the loop's code rather than
added work. It is left as it is; the request cost goes down.

`(array)$object` gives the key `"7"` where PHP gives `7` for a numeric
dynamic property name; main does the same, so this change neither causes nor
fixes it.

## Turned down

- **A hash table per class.** A `HashMap` from key to slot adds a pointer
  chase and its own memory per class; the dense column is one cache line for
  sixteen properties and needs no probing.
- **Remembering the last miss per site.** That is a cache over a slow
  search; the search itself is now cheap.
- **Interning every property name at run time.** Names built from request
  data would grow the shared table without bound; looking up an existing
  entry gives the benefit for the names the code itself spells out.

## Not done here, for a later change

- `leave_plain_general`: the register `truncate` loop is about 35% of it on
  Laravel. `leave_in_order` is only needed when the caller discards a
  temporary result or the prefix `$this` holds the last reference; the plain
  path could skip more of it.
- `prepare_static` and `prepare_named_call` stall on cache misses into the
  96-byte `FunctionFacts`. Splitting it into a hot part (parameter count,
  register count, flags) and a cold part would put a call's facts in one
  line.
