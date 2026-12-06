# Direct forms restart at the first instruction they cannot lower, and cover built-ins, reads, constants and `foreach`

- Date: 2026-12-06
- Area: Speed and method
- Decided by: Design

## Decision

- **An unsupported instruction is a restart point, not a reason to have
  no direct form.** A7 gave a function a direct form only when *every*
  instruction it could run was one the form lowers. A8 lowers any other
  instruction to `return None`: the form has changed nothing anybody can
  see when it gets there (it only ever writes its own Rust locals), so
  stopping there is as exact as stopping before a warning. A function
  keeps its direct form while some path from its start reaches a
  `return` without a restart point; `DirectSet::build` still decides this
  as a fixpoint, and a call of a function without a direct form is a
  restart point too. `$cache ??= new Cache()` restarts the one time it
  creates the cache and runs directly ever after; code after a `throw`,
  an `echo` or a `new` is never generated (only reachable instructions
  are emitted, and a `GuardBuiltin`'s jump to the general call is not
  followed).
- **Jumps become nested Rust scopes.** A forward jump leaves a labeled
  block `'bN: { .. }` that closes just before its target; a `foreach` is a
  `'lN: loop { .. }` from its `IterNext` to the last jump back to it.
  Blocks that would cross another scope open earlier (at the start of the
  enclosing loop when they leave it); a jump into the middle of a loop,
  two loops that cross, any other backward jump (`for`/`while` loops) and
  more than 64 scopes keep the function out.
- **New lowered instructions**:
  - `GuardBuiltin` (`ctx.direct_builtin`: the site found the global
    built-in when it first ran, else restart: a shadowing `App\strlen`
    restarts), `BuiltinUnary` / `NamespacedBuiltin` (`strlen`, `count`,
    `is_*`, `gettype`, `get_class`, `spl_object_id`, `strtolower`, not
    `defined`), `ArrayKeyExists`, `InLiteralArray`, and the pure natives of
    `CallNativeDirect` (`str_contains`, `str_starts_with`, `substr`,
    `strpos`, `trim`, `in_array`, `implode`, `explode`, `strtoupper`...,
    through the request's existing pure-native link table).
  - `InstanceOf`, `InstanceOfBranch(If)` (no autoload, as in PHP).
  - `FetchConstant` (a constant the site read before, while no constant
    was defined since; an undefined constant restarts and the canonical
    read throws), `FetchClassName`, `FetchNamedClassConstant` and
    `FetchClassConstant` (`static::NAME`) of a ready, visible, not
    deprecated constant of a declared class (an undeclared class restarts:
    the canonical read autoloads it).
  - Named static properties with up to four keys
    (`self::$cache[$k] ?? null`, `isset(static::$map[$k])`), `$this`
    passed on, `$this->prop[..]` and `$local[..]` in read, quiet and isset
    modes. A missing key in read mode, `__get`, `__isset`, a hook, an
    uninitialized property restart.
  - `foreach` by value over arrays (`IterStart`, `IterNext(Keyed)`,
    `IterEnd`): the form holds the array, as PHP iterates a copy; an
    element that is a reference is read through it; an object restarts.
- **The called class is an argument.** Direct forms take `called:
  DirectClass` after `this`. `DirectClass::NONE` means the class of
  `$this`, else the class scope, as `WindowContext::called_index` decides
  it for a frame. A canonical body passes its frame's (`direct_called`);
  a static call passes the record's called class (`Foo::`), the caller's
  (`self::`/`parent::` forwarding, instance calls), and a `static::` call
  (`direct_late_static`) uses the site's late record only when it was
  made for the caller's called class. `static::`, `self::class` and
  `static::NAME` inside direct forms therefore mean what they mean in the
  frame the canonical call would make.
- **Booleans that only a branch reads stay Rust `bool`s.** A type check,
  `instanceof`, `array_key_exists`, `in_array` over a literal, a
  comparison or `!` whose register only the `JumpIf`/`JumpIfNot` right
  after it reads (checked with the compiler's own operand visitor,
  `phera_compiler::register_operands`) becomes `if direct::type_check(..)?
  { .. }`, with no `Value::Bool` stored and dropped.

  - Read-only direct native methods (`MethodEntry::with_reading_direct`,
    starting with `DateTime::format` for `Carbon\Traits\Converter::rawFormat`'s
    `parent::format()`): called directly from direct forms when the method
    is declared `direct_reads_only` and argument types match via
    `accepts_direct`; any mismatch restarts cleanly.

## Why

A7's direct forms covered 39 of the 501 functions of the Laravel
training profile, 10.26% of their calls. Its rejections were dominated by
instructions the forms could not lower anywhere in the function
(`GuardBuiltin` 84, `foreach` 51, unsupported reads 22, `InitMethodCall`
36, constants and class names) and by callees rejected for the same
reasons. Most of those instructions sit on a cold path (an exception, a
cache fill, a debug branch) or are reads that are exact in the common
case.

## Measurements (Hades x86_64, `perf stat`, byte-identical vs PHP 8.5)

- **Laravel 13 direct-form coverage** (501 hot compiled functions, 1,317,734 weighted calls):
  - **A7**: 39 / 501 functions (135,149 calls = **10.26%** of compiled calls)
  - **A8**: **217 / 501 functions (716,126 calls = 54.35% of compiled calls — 5.30× coverage)**, including `Carbon\Traits\Converter::rawFormat` (80,652 calls), `Carbon\Unit::toName` (55,836), `PreventsCircularRecursion::getRecursionCache` (27,918), `HasAttributes::getCasts` (26,060), `Illuminate\Support\enum_value` (20,006), and `Carbon\FactoryImmutable::getDefaultInstance` (18,688).
- **CLI microbenchmarks (`phera build --native --lto fat` vs same-commit interpreter)**:
  - `bench-framework-patterns.php`: **5,931.7M → 3,809.9M instructions (−35.77%)**
  - `bench-calls.php`: **4,388.4M → 3,645.6M instructions (−16.93%)**
  - `zend-bench.php`: **1,535.0M → 1,525.0M instructions (−0.65%; 0.43× PHP 8.5's 3,547.4M)**
  - `bench-methods` / `bench-objects` / `bench-fib`: parity (+0.09% to +0.35%).

## Not in this change

- Unboxed `i64`/`f64` locals: only booleans that a branch consumes are
  unboxed. Integer and float locals stay `Option<Value>`.
- `for`/`while` loops (`IncLocalJump`, backward jumps other than to a
  `foreach` head): a loop bounded only by its data could make the form
  run long before a restart repeats it all.
- Partial/hot-region direct forms for large functions with static locals
  or exception handlers (`Carbon\Traits\Date::get`, `Model::resolveClassAttribute`).
