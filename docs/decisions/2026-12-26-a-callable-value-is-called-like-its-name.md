# A callable value is called like its name

- Date: 2026-12-26
- Area: speed
- Decided by: Design

`new $class($a, 2, 3)` cost 3,530 instructions where `new P0($a, 2, 3)` cost
920 (PHP: 930 and 860), `$f($x)` 1,050 where `f($x)` cost 330, and
`call_user_func([$this, 'm'], $x)` 2,710.

- `new $class(...)` finds the class by the text in the variable and goes on as
  `new` with a written name does. It used to leave the interpreter loop.
- The names of functions are in the same kind of table as the names of classes
  (`phera_value::names`): hashed and compared without a lowercase copy. A name
  in a variable is hashed once and looked up in the functions of the program
  and then in the built-in ones. There is no list any more of the built-in
  functions that were called by name before.
- `f(...$list)`, `call_user_func_array($f, $list)` and `new $class(...$list)`
  copy a list straight into the parameters when it is the last argument and
  every element fits as it is. Names, references, conversions, and too many or
  too few elements go the general way, which starts with nothing changed.
- `[$object, 'method']` that is written where it is called is never made: the
  method is called on the object. PHP makes the array and drops it before the
  first argument is read, so nothing can see the difference.
- Tier 2 runs calls of a function's name and of `[$object, 'method']` as it ran
  calls of closures, and `call_user_func($f, $x)` as `$f($x)`. What the
  variable calls is still looked up in every round.
- The names of a request's functions are a field of its code table
  (`CodeTable::names`), so what has the code can look a name up. They already
  changed hands together, in a fork and in a fiber.

- Rejected: a call record kept per variable or per call site. The variable can
  hold another name in every round, and the lookup is now cheap enough.
- Rejected: one more argument of `run_fast` for the names, in four forms. Its
  registers were given out differently each time, which made the benchmarks up
  to 6% slower in ops that call nothing.
