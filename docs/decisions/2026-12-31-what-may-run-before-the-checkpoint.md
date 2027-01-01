# What may run before the automatic checkpoint

- Date: 2026-12-31
- Area: Server and requests
- Decided by: Claude (design), approved by the plan's orchestrator

## Decision

A step of a script can be part of the checkpoint when all three are true:

1. **Its input is the same in every request**: its arguments, what earlier
   steps of the checkpoint made, the worker's settings, or a file that is
   checked again before the checkpoint is used.
2. **Its effect is in the copy**: it changes only what a fork copies.
3. **Nothing leaves the VM**: no output, header, file write or diagnostic.

What this adds to the steps that were allowed before:

- **Instructions** that only change the VM: references, static variables,
  `clone`, `unset`, unpacking of arrays, first-class callables, casts.
- **`$_ENV`, and the keys of `$_SERVER` that no request can fill.** These are
  the worker's environment. `is_request_key` stands next to the code that
  writes the keys, and a test compares the two. All other reads of `$_SERVER`
  end the checkpoint.
- **Error, exception and shutdown handlers, and `ini_set`** for settings that
  only the VM keeps. A setting that an extension copies into its own state, or
  that acts on a timer, the memory limit or the output, ends the checkpoint.
- **Built-in functions and methods that say so** at their registration, and
  built-in objects whose class has a fork hook.
- **Callbacks of built-in functions.** The instructions of PHP code are judged
  one by one. A built-in callback (`array_map('trim', $list)`) is judged by its
  own declaration just before it runs. The shortcuts that run such a callback
  over a whole array without a call are off while the checkpoint is made.

The clock, random numbers, `uniqid()`, `spl_object_id()` and everything of the
request still end the checkpoint.

## An end inside a call

A copy cannot hold the frame of a built-in that is calling back, of an
autoloader or of an instruction that throws. When the observation ends there,
the step before that call is over, and only an earlier copy, or none, is left.
The request then remembers that instruction and how often it was reached (a
number of steps differs once the worker knows a file), and the next request is
observed once more and takes its copy there. This happens once for each version
of a script. A wrong place is harmless: every step before a copy was observed
in the request that makes it.

## Why a new value `DependsOn::Success`

`preg_match()` also sets what `preg_last_error()` reports. The checkpoint takes
the extension state of a fresh request, so a failure would be lost. After such
a call the answer is checked, and null or false ends the checkpoint.

## Turned down

- **Reading the clock again in each fork**: CakePHP and WordPress read it to
  store it, and would get only a few files further.
- **Copying the extension state of the observed request**: it holds the
  request's input.
- **A copy before every call that can call back**: each copy walks all objects
  and classes, and most of these calls do not end the checkpoint.
