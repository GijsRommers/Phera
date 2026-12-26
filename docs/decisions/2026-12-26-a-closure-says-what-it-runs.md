# A closure says what it runs

- Date: 2026-12-26
- Area: speed
- Decided by: Design

A call of a closure, `$next($request)`, cost 900 to 1,300 instructions where a
call of a function costs about 400. It worked out from the closure's origin,
target and context what to run, copied the variable before the call, and kept
every function with such a call out of Tier 2.

- A closure has a small record of what a call of it runs (`ClosureEntry`): a
  body written in PHP, the function or method of `format(...)`, a built-in, or
  something else. It is made with the closure and never looked up. The closure
  of a function is then called as that function is.
- The compiler leaves out the copy of the variable when nothing can write it
  before the call returns: no reference to it, no argument that assigns it, and
  not a variable of a script outside its functions. PHP reads the callee before
  the arguments and keeps it until the call ends, so every other call keeps the
  copy.
- Tier 2 runs calls of a value. It reads the closure on every round, because the
  variable may hold another one by then. It makes no copy either, also where the
  compiler has to: nothing can write a caller's register while its callee runs in
  Tier 2, except through a PHP reference, and then the closure is kept beside the
  frames. The interpreter's frames get the copy when they are made.

One body can belong to closures of several classes (`Closure::bind`). Tier 2 keeps
one class scope per body and changes it when no frame of that body is there. A call
that needs a second scope at the same time goes to the interpreter.

- Rejected: a cache of the closure at the call. The variable changes too often in
  the code that calls closures most, such as a chain of middleware.
- Rejected: reading the variable in place for every call. `$f($f = null)` would
  free the closure of a function while that function runs, which
  `spl_object_id()` shows.
