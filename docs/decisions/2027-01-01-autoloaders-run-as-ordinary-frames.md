# Autoloaders run as ordinary frames

- Date: 2027-01-01
- Area: Speed and method
- Decided by: Claude (design), approved by the plan's orchestrator

## Decision

An instruction that finds no class still ends with an error that names the
class. The interpreter's loop now takes that error and starts a native loop,
as `array_map` and the sorts have one. Its callbacks are the registered
autoloaders, in frames above the code that needs the class. When one has
declared it, the instruction runs again.

Before, each load left the loop, and each autoloader was an async call with an
interpreter of its own. An application loads a hundred classes in a request.

A load is unlike the other native loops in one way: PHP shows no built-in
function between the autoloader and the code that needs the class. So it adds
no line to a trace.

## What stays on the async path

A class that waits for the types of its signatures, Phera's bundled classes, a
load with an error handler or a destructor pending, a load under the debugger,
and a first autoloader that is no plain PHP code. These are rare, and each
needs something that the loop does not have.

## Turned down

- **Remembering which file an autoloader loaded, and loading it without the
  call**: the autoloader is PHP code and may do something else the next time.
- **A check in the interpreter's loops**: the loops are left as they are. Only
  the code after an instruction that failed is new.
