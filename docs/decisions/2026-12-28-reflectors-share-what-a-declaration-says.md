# Reflectors share what a declaration says

- Date: 2026-12-28
- Area: speed
- Decided by: Design

An application asks for the same reflection again and again: Eloquent reads
the return type of every method of a model to find its accessors, and
`once()` reflects the closure it was given. Each time gives new objects, as
PHP does. What they show is now worked out once.

- A declared type (`DeclaredType`) keeps what its `ReflectionNamedType`,
  `ReflectionUnionType` or `ReflectionIntersectionType` shows: the text, the
  class of the reflector and the name.
- `getMethods()` makes its list from the methods that the class's reflection
  already keeps. When one of them was not reflected before, it takes the path
  it always took, and has made no object yet.
- `FunctionInfo` holds what differs between two closures of one declaration:
  the closure, its object, its scope and its called class. What the declaration
  says is a `FunctionDeclaration` that they share.
- A file keeps that declaration for the class scope of the first closure
  reflected. In another scope (`Closure::bind()`) the defaults of parameters
  and the arguments of attributes can mean something else, so the declaration
  is made anew.

- Rejected: keeping reflectors themselves. PHP gives a new object with a new
  id each time, and a program can see that.
- Rejected: a declaration for every scope a closure was bound to. Closures of
  one declaration nearly always have one scope, and the table could grow
  without end.
