# A constant expression has its value in every request

- Date: 2026-12-26
- Area: speed and method
- Decided by: Design

`const MAP = [Types::JSON => JsonType::class]` and `public $limit = 20 * 1024;`
were evaluated again by every request that used them, although the requests of a
worker share the class. Most such expressions mean the same everywhere.

The first request that evaluates one now keeps the value with the class, and
what the expression read with it: the other classes whose constants it used, and
the namespaced names that did not exist, so that `E_ALL` meant PHP's constant. A
request uses the value only if all of that is the same there. If not, it
evaluates the expression as before, with the autoloading and the reports that go
with it.

PHP keeps the value of a class constant from its first use until the request ends,
also when the script defines `App\E_ALL` after that. So a value that depends on a
missing name is copied to the request's own state at its first read, and later reads
take it from there. Other kept values cannot change during a request, because a
declared class stays declared, and need no copy.

A value stays with its request if the expression used an enum case, a closure, a
constant defined by a script, a deprecated constant or an alias, or if it read
more than four other classes.

- Rejected: evaluating when the class is linked. It costs work for constants that
  nobody reads, and an error belongs to the first read.
- Rejected: comparing class numbers only. A number is given out again when the
  request that used it ends, so the class itself is remembered.
- Rejected: keeping the arrays the request made. They would hold on to its memory
  budget, so the kept value is a copy that no request pays for.
