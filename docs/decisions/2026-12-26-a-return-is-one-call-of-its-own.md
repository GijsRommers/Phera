# A return is one call of its own

- Date: 2026-12-26
- Area: speed and method
- Decided by: Design

A return from a PHP function was part of the interpreter's loop. It took about
230 instructions, 90 of them to empty the registers: it shared the processor's
registers with the rest of the loop and so saved and reloaded most of what it
used, and it held the result while it called out to empty the frame.

It is now one function that the loop calls:

- The result goes to the caller's register first. Nothing is then held while the
  frame is emptied, so nothing has to be saved.
- One borrow of the frame's registers, checked once, covers finding the result,
  its type and emptying the frame. That holds for the loop with a destructor due
  as well, which looks at the queue only after a value that frees something.
- The type is one bit test of the value's kind. What needs more, such as an
  object for a class or the `false` of `string|false`, is looked at out of line.

The loop itself is a tenth smaller, on every page.

- Rejected: the same code out of line with the result held as before. It saved
  as much as it had in the loop, and cost a call on top.
- Rejected: looking at four registers at a time to pass over the empty ones. The
  frames of small functions have too few of them, and requests with a destructor
  due got slower.
