# Included files that only declare something do without a frame

- Date: 2026-12-30
- Area: Engine, classes and code
- Decided by: Claude (design), approved by the plan's orchestrator

## Decision

When a file is loaded, `TopLevel` (`crates/vm/src/code_table.rs`) records what
its top-level code does: nothing, declare one class, declare several, or
anything else. An `include` then takes the shortest of these ways:

- **No frame.** The top-level code does nothing (a file of functions, which PHP
  declares with the file), or declares one class that an earlier request of
  the worker linked and that is the same class here (`reusable_entry`).
  Declaring such a class gives no diagnostic and calls no autoloader.
- **A frame without the caller's variables.** The file only declares classes
  and the include is inside a function. An autoloader or error handler can
  run, and must see the file in its backtrace, but no code of the file can
  read or write a variable.
- **As before** for any other file, for an include in the global scope, with
  a debugger, and when declaring the functions reported something.

An include in the global scope that needs a frame keeps moving the variables:
the innermost file's frame is where an autoloader's `global $x` finds them.

## Why

An autoloader includes one class file per class. Such an include made every
variable of the including function a reference and copied each back, for three
instructions of code that use none. An empty include cost about 50,000
instructions in Slim, three quarters of it for this.

## What proves it

`crates/runtime/tests/class_files.rs` runs four requests in one worker and
compares each with PHP 8.5: return values, variables, `include_once`,
backtraces in the autoloader, a deprecation in every request, the lists of
included files and declared classes, and the error for a second declaration.
