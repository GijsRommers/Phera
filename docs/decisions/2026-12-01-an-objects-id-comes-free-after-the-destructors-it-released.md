# An object's id comes free after the destructors it released

- Date: 2026-12-01
- Area: Scope and compatibility
- Decided by: Design

## Decision

When an object is freed while an object it held waits in the queue for its
destructor, the freed object's id does not go back to the pool at once: it
joins the destructor queue behind what is already there (`Doomed::Id` in
`crates/value/src/destruction.rs`) and comes free when the interpreter
reaches it, after those destructors have run. The interpreter's destructor
loop treats such an entry as "give the id back now"; dropping the queue (at
the end of a request) gives it back as well.

```php
class Lock { function __destruct() {} }
class Holder { public $lock; }
function work() { $h = new Holder; $h->lock = new Lock; }  // #1 holds #2
work();               // ~Lock runs, then #2 and #1 come free, in that order
var_dump(new stdClass);   // #1, as in PHP
```

## Why

PHP frees what an object holds before the object itself, and an object it
holds that has a destructor runs that destructor right there, so the
holder's id is the last to come free and the next `new` takes it. Phera
runs a destructor at the next instruction boundary instead (see the
decision on destructors handing the object over in `Drop`), so the holder's
id used to come free first and the next objects got their ids in the other
order: `spl_object_id` and `var_dump` differed from PHP after a loop that
freed objects of two classes in mixed order (review of PR #256, case
`recycled-mixed-classes`).

The check costs one flag test when an object is freed, and nothing more
while no destructor is waiting.

## Turned down

- **Running the destructor inside `Drop`**: a `Drop` has no interpreter and
  cannot suspend; that is why destructors are queued at all.
- **Reordering the pool's free list afterwards**: it would have to know,
  for every id, which destructors it waited for; the queue already holds
  that order.
