# A constructor that only stores its parameters has no frame

- Date: 2026-12-26
- Area: speed
- Decided by: Design

Most constructors only put their parameters into properties, promoted or
assigned one by one. Tier 2 had a short way for up to four required parameters
of simple types. The interpreter, and Tier 2 for everything else, called such a
constructor as a function: 4,700 instructions for three properties, where PHP
needs about 850.

- What a constructor stores is a fact of its class (`PromotedCtor`): which
  parameter goes into which property, what both take, and the literal of a
  parameter that a call may leave out. It now also covers defaults, `readonly`,
  asymmetric visibility, class types, bodies that assign one by one, and up to
  16 parameters.
- The interpreter reads the arguments of such a `new` and makes the object with
  its properties in place. Nothing can see the difference, because no PHP code
  runs in that constructor. When an argument has to be computed, converted or
  refused, or when a value would be released in between, nothing has changed yet
  and the general sequence starts at the `New`.
- A write to a property with a class type, and the first write to a readonly
  one, use what the site of the write knows in the interpreter. Tier 2 still
  leaves a readonly property to it: one more way out of its assignment made
  every method call of a compiled program 1% slower, through registers alone.
- A default value is one jump in Tier 2, the one that tests for null, with
  another tag to test for. So a function with defaults no longer stays out of
  it.

A parameter that no property gets keeps its type check: such a constructor is
called as before if that parameter has a type. Tier 2 used to leave that check
out.

- Rejected: a constructor with a property stored twice. The first value would
  be released at the wrong moment.
- Rejected: a cache of the arguments' positions at the `new`. Named arguments
  are matched against at most 16 names, which costs less than the call did.
