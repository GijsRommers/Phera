# Argument names are resolved by the compiler where it knows the function

- Date: 2026-12-26
- Area: speed
- Decided by: Design

`in_array($id, $ids, strict: true)` cost 6,500 instructions, the same call
without the name 500. A name made every call of a built-in function general,
and every call of a function of the same file go through its name at run time.

- The compiler knows the parameters of a built-in function and of a function
  that the file declares at its top level. It puts each argument into the
  register of the parameter it names, in the order PHP evaluates them, and the
  call is the direct one from then on. In a namespace that is the branch where
  the built-in function was found.
- PHP gives a built-in function the default value of a parameter that a name
  skips. The compiler loads that value from the same table that reflection
  uses. A function written in PHP can see which arguments are missing, so a
  call that skips one of its parameters keeps the general sequence.
- So does every call that PHP reports: a parameter that is unknown, passed
  twice or missing. The messages stay in one place.
- At run time (methods, constructors, closures, functions of other files) a
  name is compared by the number that all files share, not by its text.
- A call with a name, an unpacked array or more arguments than parameters is
  not put on the stack of prepared calls when nothing interrupts its
  arguments, and a function that needs no frame gets none here either.

- Rejected: filling the skipped parameters of built-in functions at run time.
  It needed a second copy of the sends and served only calls that the compiler
  can do for free.
