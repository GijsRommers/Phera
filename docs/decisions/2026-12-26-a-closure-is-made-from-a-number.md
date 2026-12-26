# A closure is made from a number

- Date: 2026-12-26
- Area: speed
- Decided by: Design

`$this->run(...)` cost 2,200 instructions where PHP needs 550, and `clone`,
`bindTo()`, `call()` and `__invoke()` of a closure cost 3,500 to 6,600. Making
the closure looked up the method by its name and built a description of it
(name, parameters, target, class context) that nothing read. The methods that
`Closure` declares left the interpreter loop every time.

- A closure of PHP code keeps the number of its function in its
  `ClosureEntry`, and its `$this` and classes. It is described only when
  something asks: a dump, reflection, an error. Only closures of built-ins and
  of `__call` keep a description.
- `InitMethodCall` makes the closure itself when the next instruction is
  `MakeCallable`. No call is prepared to be taken apart. `InitStaticCall` does
  not look: every static call would pay 20 instructions for the few `T::f(...)`.
- `$f->__invoke()`, `$f->bindTo()` and `$f->call()` are outcomes of a method
  call site. PHP shows `__invoke` and `call` in traces as built-in methods, so
  the closure's frame keeps in its side table what a trace shows of them. There
  is no other frame, and no native callback.
- The copy that `call()` runs has no object id. PHP takes none for it either,
  and scripts can see that in the ids of the next objects. A generator keeps its
  closure, so that one is a real object.

- Rejected: a cache of closures per site. `$this->run(...)` makes a new object
  each time, and scripts can tell.
