# Native calls with a by-reference variable, sends to intrinsics and more built-ins stay in the loop

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A direct native call may pass a variable by reference.** The compiler's
  `direct_calls` pass lowers `preg_match($pattern, $subject, $matches)`,
  `preg_match_all(...)` and `str_replace(..., $count)` to `CallNativeDirect`
  when the by-reference argument is a plain variable: its `SendLocal`
  becomes `MakeReference` into the argument area, at the point where the
  send made the reference. The native inventory says which leading
  parameters a direct call can take (`NativeFunction::Direct { positional,
  by_reference }`); a by-reference parameter counts when it takes any type
  (`Mixed` or untyped) and is within the four a direct call checks. A
  property, an element or a computed value there keeps the general
  `InitCall`/`Send`/`Call`. `NativeLink` accepts a reference at such a
  position (and only there), with the binder's check that the variable is
  not being modified. The loop makes the reference itself for a function's
  own local (`Machine::make_local_reference`); top-level code, frames with
  `foreach` state and code that reaches variables by name go to the VM's
  `MakeReference`, as before.
- **Sends to intrinsics stay in the loop.** `class_exists`, `is_a`,
  `method_exists`, `is_callable`, `class_implements`, `array_map`,
  `call_user_func` and the other intrinsics have untyped parameters and
  convert their arguments themselves, so the loop's by-value send stores
  what the VM's send would. Only `extract($array)`'s first argument, which
  the VM sends as a reference when it is a variable, still leaves the loop.
- **By-reference sends to lean native calls stay in the loop.** A local sent
  to a by-reference parameter of a native function prepared by `InitCall`
  (`preg_match_all($p, $s, $m)` in a namespace) becomes a reference as for
  a PHP function (`send_reference`), and so does a declared, untyped,
  initialized property sent to such a parameter or to an untyped
  by-reference parameter of a PHP function (`array_pop($this->buildStack)`,
  `send_property_reference`). Typed properties, magic, hooks, `readonly`
  and anything else take the VM's path.
- **Variadic built-ins take positional arguments in the loop.** A send to the
  variadic parameter of a function without by-reference parameters
  (`array_merge($a, $b)` in a namespace) stays in the loop, and the batch
  loop runs the function at once when each argument has the variadic
  parameter's type (`accepts_with_references`), as `CallNativeDirect`
  already did.
- **More built-ins are answered in the loop** on exactly typed arguments:
  `is_null`, `is_bool`, `is_int`/`is_integer`/`is_long`,
  `is_float`/`is_double`, `is_string`, `is_array`, `is_iterable` (not for
  objects), `strtolower`, `ucfirst`, `lcfirst`, `strrev`, `str_repeat` (up
  to 64 KiB of result), `strcasecmp`, `array_first`, `array_last`,
  `array_key_first`, `array_key_last`, and `explode` with a limit of 0 or
  more. `call_prepared_native` finds them by the same `PureNative::for_name`
  as `CallNativeDirect` (one list instead of two). `str_repeat`'s own body
  copies by doubling.

## Why

Instrumenting the slow exits of Laravel `/api/hello` on `2df6a57e0` (loadtest
app, ten warm requests) found 381 send exits per request: 128 `SendLocal`
(103 of them to intrinsics), 139 `SendPath` (56 `array_pop($this->...)`), 51
`SendValue`, 44 `SendConst`, 20 `SendTake`. After this change 94 remain (the
rest are typed PHP parameters that need a conversion, `foreach` frames and
paths the fast reads leave to the VM), and slow exits overall went from 1,206
to 841 per request.

Measured on this Mac (instructions retired against `2df6a57e0`, lowest of
three): `str_repeat('ab', 8)` loop 1,596 to 1,094 per iteration (PHP 8.5:
545); `preg_match($literal, $s, $m)` in a function 5,371 to 3,569 (PHP:
1,570), in a namespace 5,387 to 3,759; `explode('@', $s, 2)` 2,402 to 2,054;
`benchmarks/bench-natives.php` -3.9%, `bench-closures.php` -5.4%,
`bench-reflection.php` -0.7%; Laravel `/api/hello` 13.3M to 12.7M
instructions per request (-4.5%), cycles about -4%. `Zend/bench.php`,
`bench-fib`, `bench-generators`, `bench-methods`, `bench-objects`,
`bench-array` and `gap.py shapes`/`thrash` are unchanged (within 0.06%);
`bench-calls` +0.12% and `bench-framework-patterns` +0.19%.

## Turned down

- **Running every synchronous native from inside `Machine::run`.** A native
  handler takes the whole VM (`&mut dyn Context`) while the loop holds
  borrows of its parts; giving the loop the VM would mean rewriting every
  loop helper. The pure list grows instead, and the exit stays for
  functions that need the VM.
- **Moving `send_reference` out of the loop.** Measured: `bench-calls`
  +1.75% and `bench-framework-patterns` +2% from the loop's changed layout
  although `Machine::run` shrank by 1 KB. It stays inlined; only the native
  parameter lookup is out of line.
- **A new bytecode instruction for the by-reference argument.** The existing
  `MakeReference` with a plain-local path says the same thing, and every pass
  and the Tier-2 lowering already know it.
