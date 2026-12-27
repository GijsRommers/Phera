# Closures remember their static calls

- Date: 2026-12-27
- Area: speed
- Decided by: Design

`self::f()`, `static::f()` or `A::f()` in a closure looked the method up again
on every call, because the record of a call site was only made in functions
and methods. A closure makes and uses the same record now.

- The class scope of a closure is that of the object that runs, not of the
  function. The record holds that scope and, for `static::`, the called class,
  so a closure that is bound to another class finds its own method.
- Its record is marked (`StaticSite::IN_CLOSURE`). Compiled code goes by the
  class of the function and must not take such a record for its own.
- A call that takes `$this` along (`self::method()`) makes no record in a
  closure: its object may be of a class that has nothing to do with the scope.

The closure's way is out of line, so that a static call in a function or method
costs what it did.

The loop that runs a call's sends also reads a class constant (`$o->f(Foo::BAR)`)
itself now.

- Rejected: recording a call at once when its first argument has to be computed
  (`$o->f($i + 1)`). It made those calls 100 instructions cheaper and every other
  call with sends 25 dearer.
- Rejected: a short way for the last argument alone. It was built and measured,
  and gained nothing.
