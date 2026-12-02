# The interpreter loop enters `__get` and `clone` itself

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A property read that ends in `__get` pushes the `__get` frame from the
  loop.** The read's `PropSite` remembers "this class, seen from this scope,
  calls this plain `__get`" in a flag bit of `scope_flags` (`PROP_MAGIC_GET`);
  the function index lives in the `slot` and `type_mask` halves, so the site
  stays 16 bytes. On a hit the loop checks for a dynamic property and the
  recursion guard, pushes the `PropertyGuard`, and enters `__get($name)` like
  any other method call. The frame's extras say it holds a guard
  (`magic_guard`); every way out of the frame pops it, as before.
- **`clone` copies a plain object in the loop.** Without `__clone` the copy is
  written straight to its register; with a plain PHP `__clone` the loop
  pushes that frame, and the frame's extras (`returns_this`) make the return
  produce the copy instead of `__clone`'s result.
- **Only the plain cases are taken.** `__get` must be public, by value, not a
  generator, with one parameter that accepts a string; the class must have no
  native property access. `clone` leaves to the VM for lazy objects, enums,
  throwables, closures, classes with a destructor, objects with an unset typed
  property or a reference among their properties, native state the class
  cannot copy, `clone` with properties, and a `__clone` that is not public or
  meets readonly properties. Those keep the VM's path, unchanged.
- **`clone` without properties allocates no array.** `copy_clone` takes an
  `Option<Rc<PhpArray>>`; it used to build an empty array on every clone.

## Why

On Laravel's `/api/v1/chirps`, `__get` reached through `Vm::dispatch` was 15%
of the request's CPU, and `clone` (Carbon copies its dates) was the next
largest exit from the loop. Measured on this Mac against the parent commit,
per iteration of an Eloquent/Carbon-shaped script: a `__get` read -22%
instructions, a Carbon-like clone with `__clone` -41%, a `stdClass` clone
-73%, a model row (three attribute reads, a date clone, two more reads) -47%.
`bench-*.php` and `Zend/bench.php` stay within 0.4% instructions.

## Turned down

- **Reusing the constructor call kind for `__clone`.** It returns `$this`, but
  it also marks the object as failed construction when `__clone` throws, which
  would skip the destructor PHP runs for a failed clone.
- **`__isset`, `??` and call-argument reads.** They keep the VM's path for
  now; the profile showed plain reads.
