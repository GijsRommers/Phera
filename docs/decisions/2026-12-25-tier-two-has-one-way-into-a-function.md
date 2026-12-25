# Tier 2 has one way into a function

- Date: 2026-12-25
- Area: speed and method
- Decided by: Design

A call between two PHP functions took three to six times the instructions of
PHP, also inside Tier 2. Functions, methods, constructors, getters and static
methods each had their own code there to test the arguments, clear the
registers, save the caller and start the callee, and static calls with
arguments left Tier 2 altogether.

There is now one. An op that calls works out only what to enter, from where the
arguments come and where the result goes. The same code then does the rest for
all of them:

- What a call needs to know of a function is worked out once, when it is
  lowered: how many arguments it takes, and for each parameter and the result a
  bit per tag that it takes as it is. A call tests one bit per argument. Values
  that need more, such as an object for a class, are looked at out of line.
- A waiting frame is 20 bytes. What the bytecode says of it is looked up when
  Tier 2 is left, not saved at every call.
- The registers of the running frame and of the one it calls are one window of
  512, so that neither needs a bounds check.
- An argument that the caller no longer uses moves, and the result goes
  straight to the variable it is assigned to.

A static call is one op, from its `InitStaticCall` to its `Call`. Who it reaches
is kept per call, with the class of `$this` where that makes a difference.

What Tier 2 does not cover is left to the interpreter with nothing done yet:
arguments that need a conversion or fail their type, a wrong number of them,
parameters by reference and variadic ones, and classes that must still load. So
errors, their lines and their traces come from the interpreter alone.

- Rejected: a faster path next to the ones there were, for functions with one or
  two arguments. Each path is code in the loop that all others pay for.
- Rejected: making the frame of the callee the same as the interpreter's, so
  that leaving Tier 2 needs no conversion. A call is made far more often than
  Tier 2 is left with frames in it.
