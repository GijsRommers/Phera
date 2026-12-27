# Tier 2 calls the functions of other files

- Date: 2026-12-27
- Area: speed
- Decided by: Design

The compiler knows the functions of one file and calls those by number. The
name of any other function is looked up when the program runs (`InitCall`).
Tier 2 did not run that instruction, so a loop that called a function of
another file never ran there, whatever else it did.

A declared function stays declared. When Tier 2 compiles a loop, it now looks
the name up in the functions of the program and makes the call the one it
already has for functions of the same file (`fast_tier::named_calls`). There is
no new op, no check at the call, and no change to `run_fast`.

- Named arguments go to the place of their parameter when the loop is
  compiled. A parameter that the call skips gets its default if that is a
  literal the caller can load; with any other default the call stays with the
  interpreter.
- `f($a[$i])` and `f($this->x)` read a value, as the function is known to take
  no references.
- Such a loop is taken over after it has run for a while, like one with only
  `foreach` in it. Its calls have found their functions by then, and a loop
  that turns out to call built-in functions costs one look.
- In a namespace, `f()` is `App\f`, or the global `f` if there is no `App\f` at
  the first call from that place. Tier 2 binds the global one only at a place
  that is bound already.
- A worker keeps compiled loops for its next request. Those that call by name
  are dropped when the request declared functions, and always when they bound a
  global function from a namespace (`CodeTable::forget_fast_names`).

- Rejected: a check at each call that the name still means the same. It cannot
  change while the request runs.
- Rejected: running the start of a function in Tier 2 because it calls another
  file by name. The names of its calls are often not bound yet, and most such
  calls are to built-in functions.
