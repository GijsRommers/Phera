# Lean native functions run inside the interpreter loop

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A native function that only computes a value says so: `NativeFn::Lean`.**
  It takes a `NativeEnv` instead of a `Context`: the request's extension
  state, the INI settings, the calling file's `strict_types`, the frame for a
  thrown error (`native_call_error`), and a place for warnings, notices and
  deprecations. `NativeEnv` is a supertrait of `Context`, so the VM passes
  itself and every existing caller keeps working. Every method is required:
  no default that would be quietly wrong in one of the two environments.
  Selectors may pick a lean body too (`Registry::register_lean_selector`).
- **The loop runs a lean function on its arguments where they are**
  (`calls::lean_natives`), for `CallNativeDirect` and for a prepared `Call`
  of a native function. It builds a `LoopEnv` on the stack of the call only,
  in an out-of-line function (`Machine::run_lean`). A quiet call (a result,
  nothing raised) stores the result and stays in the loop. A call that
  raised something or failed has still run once. The loop hands what it raised
  to the VM (`HandedBack::Lean`), which publishes it through the same
  `invoke_sync_function` path as a VM call: the same order, native frame,
  `set_error_handler`, `@` and `error_get_last()`. A lean call never runs
  twice.
- **Ported:** pcre (`preg_match`, `preg_match_all`, `preg_split`,
  `preg_quote`, `preg_last_error(_msg)`, the string shapes of `preg_replace`
  and `preg_filter`), mbstring (all of `text`, `casing`, `encoding`), the
  `htmlspecialchars` family, `sprintf`/`vsprintf`, `array_flip`,
  `array_combine` and `array_fill_keys` on plain keys, and 171 more handlers
  in standard, core, hash, date, random, bcmath, spl and tokenizer that never
  used their context. `DateTime(Immutable)::getTimestamp`, `getOffset` and
  `getMicrosecond` became direct methods (`with_direct`), the existing
  mechanism for native methods. No separate "lean method" type was needed.
- **`NativeLink` shrank from 72 to 20 bytes.** The handler and the name are
  read from the registry by `NativeId` when the call runs. A test keeps
  `Option<NativeLink>` within 24 bytes.
- **Class queries on an object are answered by the loop:** `get_class`
  (also as the `BuiltinUnary` instruction), `get_parent_class`,
  `method_exists`, `is_a`, `is_subclass_of`, `class_parents`,
  `class_implements` and `class_uses`. A class name, a named argument or a
  value needing conversion still goes to the VM.
- **The loop pays nothing on paths that do not use lean calls.** A `Machine`
  is built for every generator step, so it carries only the extension
  state, the INI overrides and one flag. The `IniView` is built inside the
  lean call. The replay after a noisy call runs out of line
  (`Vm::after_lean`). A class query is recognised by a `CallFlags` bit set
  when the call is prepared (`CallFlags` is now `u16`; `PreparedCall` stays
  32 bytes), tested in `finish_direct_method`.

## Why

Retired instructions per iteration, release build with fat LTO, against
main `244162488` (`micro.php` in the work directory, lowest of four pairs).
PHP is `php -n` 8.5:

| Shape | Before | After | PHP |
|---|---|---|---|
| `$d->getTimestamp()` | 2,102 | 539 | 377 |
| `class_uses($m)` | 6,186 | 2,909 | 617 |
| `get_class($m)` | 1,734 | 1,266 | 508 |
| `method_exists($m, 'x')` | 2,315 | 1,948 | 613 |
| `mb_substr` | 2,592 | 2,445 | 1,304 |
| `sprintf('%s-%05d', ...)` | 3,661 | 3,531 | 1,238 |
| `number_format` | 4,827 | 4,687 | 2,486 |
| `preg_replace` | 5,133 | 5,000 | 1,783 |
| `htmlspecialchars` | 4,675 | 4,615 | 2,145 |
| `preg_match` | 3,837 | 3,795 | 1,721 |
| `$d->format(...)` | 3,113 | 3,129 | 3,426 |

Leaving the loop was a small part of a native call's cost. The rest is
inside the functions: building `$matches`, the regex itself, formatting.
`preg_match` gained only 1%.

The 20 repo scripts and `Zend/bench.php`, lowest of three, total +0.23%.
`bench-natives` −0.25%, `bench-reflection` +0.95%, `bench-generators`
+0.86%, `bench-closures` +0.43%, `bench-array` +0.27%,
`bench-framework-patterns` +0.26%, the rest within ±0.06%. All outputs
match.

The first version of the class-query test sat in `enter_prepared`. It cost
every native method call about 70 instructions: `Generator::send` went from
2,479 to 2,583 per call. Every general call is prepared as
`CallKind::Function` (the receiver lives in the call's details), so a kind
test filtered nothing. The flag brought `send` back to 2,509. Turning the two
lean hooks off as an experiment gave 2,501, so the hooks cost about 8. The rest
is LTO inlining moving between `run_in_place`, `Machine::run` and
`read_operand`. Profiles do not point to one function.

## Turned down

- **A separate `LeanMethod` type for native methods.** `DirectMethod`
  already runs a method on its receiver inside the loop. The date getters
  use it.
- **Running a noisy call again in the VM.** The call has already changed
  state and by-reference arguments. The loop hands over what it raised
  instead.
- **Carrying an `IniView` (three words) and the argument origin in every
  `Machine`.** That cost about 6 instructions per generator step.
- **Testing for class queries in `enter_prepared`,** or by `CallKind`: see
  above.
- **`property_exists` in the loop.** It depends on the calling scope's
  visibility (`Vm::property_key`). It stays in the VM.
