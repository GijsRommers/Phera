# A method call finds its site with one number

- Date: 2026-12-27
- Area: speed
- Decided by: Design

A call `$o->m()` reads what is known about its place in the code: the call
site, the site's arguments, and the record of the method it found last. Tier 1
kept these three for the function that called last. On two real pages 59% and
76% of the calls came from another function, so most calls looked up all three
again: a method that is called and calls a method itself always misses.

- The sites of a file and their arguments are now two flat arrays, in the order
  of the records. `FunctionFacts` has the number of the function's first site.
  Site and record are found with that number, so the cache of the last function
  is gone.
- The number takes the place of two halves of bit masks: there is a bit for the
  first 32 parameters instead of 64. A function with more goes the general way,
  as one with more than 64 did.
- `call_method` only finds the record. Entering a method, reading a property,
  one expression, a native getter and another native method are each a function
  of their own, so none pays for the registers and the stack frame that another
  needs.
- A closure's class scope is not the one of its function, so a call in a closure
  has a function of its own, chosen once at the start. Compiled code has the
  look-up inside its own call as well, so a native method that needs no frame
  is answered there.

In Tier 1 a chain of six method calls takes 6% fewer cycles, in two link
orders, and a call of a native method 12% fewer instructions. Calls that stay
within one function and getters cost what they did. The first load of a page
without a snapshot, where every site is looked up once, became up to 2% dearer.

- Rejected: one lean function for plain calls and everything else looked up
  again after it. It was the fastest for plain calls and made getters and quiet
  native methods 75 to 100 instructions dearer.
- Rejected: more entries in the cache. It would only hide the lookup.
