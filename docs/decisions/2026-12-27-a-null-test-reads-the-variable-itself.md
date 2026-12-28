# `??`, `isset()` and `empty()` test a variable where it is

- Date: 2026-12-27
- Area: Compiler, bytecode, all tiers
- Decided by: Measurement

## Decision

`$x ?? $default`, `$x ??= $value`, `isset($x)` and `empty($x)` of a plain
variable compile to a null test of the variable's own register. They were a
`Fetch` of a path without steps into a temporary, and a test of that.

| PHP | was | is |
|---|---|---|
| `$x ?? $d` | `Fetch Quiet`, `JumpIfNotNull`, the right side | `JumpIfNull { $x, quiet }`, `Move`, `Jump`, the right side |
| `if (isset($x))` | `Fetch Isset`, `JumpIfNull`, `Clear` on both ways | `JumpIfNull { $x, quiet }` |
| `if (empty($x))` | `Fetch Empty`, `JumpIf`, `Clear` on both ways | `JumpIfNull { $x, quiet }`, `JumpIfNot { $x }` |
| `$x ??= $v` | `Fetch Quiet`, `JumpIfNull`, `Jump`, the right side | as `??` |

- `JumpIfNull` and `JumpIfNotNull` have a field `quiet`. A variable without a
  value is null to both kinds; a test that is not quiet (`$x === null`) also
  warns.
- The field costs the hot arm of the interpreter nothing: that arm does not
  look at it, and leaves a register without a value to `fast_values`, as it did
  before. Only there does a quiet test take such a register for null.
- The `Move`, `JumpIf` or `Unary Not` after the test reads the variable only
  when it has a value, so it does not warn.
- `$$name`, `$this` and superglobals keep their quiet read.

## Why

A `Fetch` never runs in the interpreter's loop. It is a general read of a path,
and most of its work is to find out that there is no path. Tier 2 does not
compile a function that has one.

## Consequences

- AOT 2 treats a variable that tested null in a quiet test as null or without a
  value, so that a later read of it still warns.
- The bytecode revision goes up: the instructions after such a test have other
  offsets.
