# Tier 2 runs object code, with borrowed `$this` and a bounded shell pool

- Date: 2026-12-01
- Area: Speed and method
- Decided by: Design

## Decision

The fast tier (`crates/vm/src/fast_tier`) runs object code itself instead of
handing every property access, method call and `new` back to the interpreter
loop (PR #256). Four choices shape it.

**Object ops in Tier 2.** A hot function's property reads and writes
(`FetchProp`, `AssignProp`, `IncDecProp`, `PropAddAssign`, `PropArrPush`,
`ArrPropGet`), `$this`, method calls (`CallMethod`), argument-less static
calls (`CallStatic0`) and `new` (`NewObj0`, or `BeginNew`/`SendNew`/`FinishNew`
with arguments) are Tier-2 ops. Each reads the same per-unit site tables as
Tier 1 (`PropSite`, method site records, resolved `new` classes), so a site
that Tier 1 has seen is warm in Tier 2 and the other way round. A method or
constructor that is not compiled yet is compiled on the spot and Tier 2
resumes (`compile_callee`); anything a plain op cannot answer exactly (magic
methods, hooks, lazy objects, references in the destination, a type the fast
check does not prove) leaves Tier 2 at that op with every frame rebuilt on
the VM stack, as any other deoptimization does.

**Borrowed `$this`.** A method entered from a Tier-2 call site uses the
caller's heap slot of the receiver as its `$this` instead of a new handle,
unless the site gives the receiver away (`receiver_taken`), in which case the
callee owns the slot. A borrowed `$this` costs no reference count change on
entry or return; only a deoptimization clones it, before the caller's slot
is moved to the VM. Each Tier-2 frame records its `$this` slot, whether it
is borrowed, its call kind and whether it runs a constructor; a call saves
the caller's in its `FastFrame` and a return restores them.

**A bounded pool of object shells.** When Tier 2 frees an object that only
it held, with no destructor, weak reference, `WeakMap` entry or native
state, the `Rc<Object>` allocation is cleared and parked in a pool of at most
four shells on `ClassTable`, and the next `new` of the same class in Tier 2
takes it back. The pool is LIFO and every entry remembers the object-id
pool's free epoch, so a shell is reused only when no other id was freed in
between; on a mismatch, at every Tier-2 exit, and before any other
allocation, the shells are freed with their ids put back in exactly the
order PHP would have freed them. `spl_object_id`, `WeakReference`,
`WeakMap`, destructor order and `var_dump`'s `#n` stay PHP's.

**Eligibility levels.** `FunctionFacts::fast_candidate` is a level computed
once when a unit loads, not a flag: `None` (never enters Tier 2), `Mixed`
(has a clean loop but reaches an unsupported op from its entry; entered only
at a batch start or after a yield, at positions proven not to reach one),
`EntryLoop` (its entry reaches a clean loop first; also entered on a call at
`ip == 0`) and `All` (no unsupported op; entered on any call or return).
`fast_disabled` turns a function off for good after two runtime type
deoptimizations.

## Why

Before PR #256 the fast tier ran no object code at all: on the ten object
and call scripts in `benchmarks/` it had none of the samples, and a function
holding one clean loop next to a method-call loop left and re-entered Tier 2
on every call (2,194 instructions per call instead of 828). With the change,
per iteration (`gap.py`, Apple M4): a method call costs 189 instructions
(PHP 317, before 2,928), a function call 161 (PHP 251, before 528), a property
read 133 (PHP 105, before 584), and the 20 scripts went from 3.39 to 2.15
times PHP's time (geometric mean).

Borrowing `$this` removes two reference-count writes and a heap slot from
every method call, which is most of what is left of a call in Tier 2.

The pool is a pool, and not a new object layout, because the layout is
fixed elsewhere: values stay on `Rc` and a request has no arena of its own
(decided by the owner on 2026-11-20), and an object's id must come back in
PHP's order whenever it is freed. Inside those bounds the one cost left in a
loop such as `$p = new Point($i, $i)` is the allocator's `malloc` and `free`
of the same size, once per iteration; four parked shells take that away
while every other path (Tier 1, destructors, weak references, the end of
the request) sees an ordinary freed object. A shell is never parked past
the Tier-2 run that freed it, so nothing outside Tier 2 has to know the
pool exists.

The eligibility levels stop the thrash: a function that cannot stay in
Tier 2 is no longer tried again on every call and return, and one that can
is entered wherever it is safe.

## Turned down

- **An object arena indexed by id** (objects as slots of a request-wide
  table, freed by index): it would replace `Rc<Object>` everywhere values
  hold objects, which the owner ruled out, and a fork or snapshot would have
  to copy the table.
- **An unbounded free list per class**: it would keep freed objects' memory
  for the rest of the request and make id order depend on how many shells a
  class has parked; the bounded LIFO pool needs only an epoch check.
- **A reference-counted `$this` in every Tier-2 frame**: correct but two
  writes per call to a count every other frame also touches, for nothing
  that a deoptimization cannot do on its own.
- **One `fast_candidate` flag with a per-call probe**: the probe (and the
  deoptimization it often led to) was the thrash.
