# Call and class sites are flat cells

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **Named calls read one flat cell per symbol.** `InitCall` read the file's
  `RefCell<Vec<LinkedFunction>>` and, for an unqualified name in a namespace
  (most calls in Laravel; `is_string`, `count` and the other built-ins the
  compiler guards take their own way), a second `RefCell` of
  per-instruction sites. Each
  file now has a `NamedCalls` table: a 16-byte `Copy` cell per function
  symbol (a PHP function, a native function and its register count, or
  "read the full record") and one bit per instruction. A qualified name's
  cell holds at every site. An unqualified name in a namespace is bound per
  site, as PHP binds it: the VM sets a site's bit when the site binds, and
  keeps the cell equal to what every bound site bound. Once two sites bind
  different functions (`App\strlen` declared after `\strlen` was bound) the
  cell is marked diverged for good, and those sites read their own records.
- **Static calls read one flat cell per site.** `InitStaticCall` read a
  `RefCell` of per-instruction sites and never cached `static::`. Each file
  now has a direct-mapped table with at least twice as many 20-byte cells as
  it has static calls, tagged with the site's position, guarded by the
  caller's class scope and, for `static::`, by the called class. A cell per
  method name was tried first: `self::val()` and `static::val()` in one loop
  took it in turn and the benchmark got 4% worse.
- **Forks read the snapshot's tables** until they first change a cell, and
  then copy them, as they do for property sites.
- **`self`, `static` and `parent` are name keys 0, 1 and 2.** Telling a
  relative class name from a class's name is one comparison, so `instanceof`
  and static property reads no longer ask the class table (which ends in a
  linear scan of the aliases) for `self` and `static`.
- **`instanceof` in the VM copies no class name.** `Vm::class_symbol`
  cloned a `String` and the class was looked up by name. Now the class comes
  from the symbol's key, or from the frame for a relative name, and is
  compared by its number. A value that is not an object is not an instance,
  and the name is not even resolved: `'x' instanceof self` in an unbound
  closure is `false`, as in PHP, where Phera raised an error.
- **Native arguments of exactly the right type are not prepared.**
  `argument_is_ready` (extension API) says when preparing an argument would
  change nothing and raise nothing. The parser skips such arguments and asks
  the calling file for `strict_types` once per call, only when an argument
  needs converting. With an error handler installed (Laravel always has
  one), that skips the per-argument conversion check and the virtual
  `Context::strict_types` call. The parameter list is read in one pass.
- **Property names are found by hash.** `instance_property_named` kept a
  sorted index for classes with more than 8 properties, so a lookup was a
  binary search of `memcmp`s, or a linear scan of names for small classes.
  Each class now keeps a 32-bit hash per declaration, next to the
  declarations: a lookup hashes the name once and compares names only where
  the hashes match.
- **`::` calls never take the caller's private method.** In PHP only
  `$object->method()` prefers the calling class's private method. For
  `static::secret()` in `Base`, called on a class `Other` with a private
  `secret` of its own, PHP raises "Call to private method Other::secret()
  from scope Base". Phera called `Base::secret`.

## Why

Hades `perf` of unmodified Laravel 13 `/api/v1/chirps` put
`prepare_named_call` (1.06%), `static_value` (0.84%), `resolve_static_call`
(0.68%), `prepare_call_recording` with `Context::strict_types` (1.26%),
`Vm::class_symbol` (6% of all `malloc`s) and `instance_property_named` with
`find_method_lowercase` (26% of all `memcmp`) among the hottest functions.

Measured on this Mac against the parent commit (retired instructions, lowest
of five): static calls with `static::` and `self::` -13.3%, static property
reads -8.3%, `instanceof` with `self`, `static` and an interface -6.1%,
namespaced `sprintf`/`str_repeat`/`substr` under an error handler -3.3%, a
Laravel-style namespaced script -2.5%, `bench-framework-patterns.php` -0.9%,
Laravel `/api/hello` -2.1% per request (13.6M to 13.3M). Every other
`benchmarks/bench-*.php` and `Zend/bench.php` is within 0.25%, with the same
output.

## Turned down

- **A flat table indexed by instruction for every site kind.** Eight or
  more bytes per instruction of every loaded file, copied into every fork.
  Named calls use a bit per instruction, static calls a table sized by their
  count.
- **A cell per function name valid until the next function declaration.**
  A site that bound `\strlen` must keep it after `App\strlen` is declared,
  and a cell cannot tell such a site from one that never ran.
- **A declaring-class number on every `Method`.** It would remove the name
  comparisons of `declaring_class`, but every method constructor (ten places)
  would change for a small share of `memcmp`. Only the `is_a(&scope.name)`
  test in the method lookup became a comparison of class numbers.
- **Precomputed parameter flags on `FunctionEntry`.** An extension
  constructs entries with a struct literal, so a new field changes extension
  code; one pass over a short parameter list costs as little.
