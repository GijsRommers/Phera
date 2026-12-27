# A closure moves out what it frees

- Date: 2026-12-27
- Area: speed and PHP behaviour
- Decided by: Design

The last handle on `fn () => $this->name` can be the last one on `$this` too. The
closure then freed that object with a walk of its own, which copied the properties
into an array, cloned the values and did the same for every array in them. It also
ran destructors in another order than PHP: declared properties before dynamic ones,
and an `ArrayObject`'s elements before its properties.

A closure now hands what it holds to the routine that frees the values of arrays and
objects. That one moves the values, and knows PHP's order and when to wait for a
destructor. It does not see into a closure, so a closure in a closure is freed by its
own drop, on the stack. PHP frees everything that way. From 32 closures deep the old
walk takes over, which uses no stack.

- Rejected: a list of closures that wait until the outer one is done. It needs no
  second routine, but frees the inner closures too late, which destructors show.
- Rejected: only the stack. A chain of 100,000 closures would end the process, as it
  does in PHP.
