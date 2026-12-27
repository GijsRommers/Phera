# Late static properties keep their slot

- Date: 2026-12-27
- Area: Interpreter
- Decided by: Design

## Decision

`static::$name` in a method remembers the storage slot of the property of
the method's own class. A class that extends it shares that slot, unless it
declares the property again. Linking such a class sets a bit for the slot
it hides, and a read whose slot has the bit looks in the table of the
called class instead.

A closure can be bound to any class. Its reads always look in the table of
the called class, without finding out each time that this is needed.

A closure can also have an object of one class and the scope of another
that has nothing to do with it. `self::method()` or a file it includes hands the object's
class on, and `static::$name` there names a property of that
class. Binding such a closure marks the request, and from then on every
`static::$name` of the request looks in the table of the called class.

## Why

Few static properties are declared again, but each `static::$name` paid for
the possibility: finding the class, its table and the property's visibility
on every read. The bit is set before a request can use the new class, so no
site has to be cleared, in this request or another of the worker.

## Turned down

Remembering the called class in the site. A method that several classes
share would replace it on every call, and look the property up each time.
