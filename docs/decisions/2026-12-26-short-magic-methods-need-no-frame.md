# Short magic methods need no frame

- Date: 2026-12-26
- Area: speed
- Decided by: Design

`public function __get($name) { return $this->data[$name]; }` cost 1,770
instructions per read (PHP: 660): the class's method was found, a frame made,
the recursion guard set, one element read, and all of it taken down again.

- `__get`, `__isset`, `__set`, `__unset` and the four `ArrayAccess` methods run
  in the step that calls them when all they do is reach into an array the
  object itself holds. What a function does is found once, when it is bound
  (`FunctionLeaf`); the property is found with the method's own site.
- Only the plain cases go this way. The method gets its frame, with nothing
  done yet, when PHP code could tell the difference: a missing element (its
  warning has the frame in its backtrace), an element that is a reference, a
  value that has to be converted, a replaced value that may run a destructor, a
  lazy object, a recursion guard, a debugger.
- A name that may be a number (`"7"`, `"-1"`) goes to the frame too, because PHP
  makes it an integer key.
- A path reads a variable that is a key when it takes that step, also when the
  variable may be a reference. The compiler used to copy such keys first. PHP
  does not: when `offsetGet` changes `$k` by reference, the second step of
  `$object[$k][$k]` sees the new value.

- Rejected: a cache of answers per object and name. It would need to know of
  every write to the array, and the array is already a hash table.
