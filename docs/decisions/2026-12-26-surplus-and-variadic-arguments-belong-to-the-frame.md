# Surplus and variadic arguments belong to the frame

- Date: 2026-12-26
- Area: speed
- Decided by: Design

A call of `function f(...$xs)` with three arguments cost 2,280 instructions
(PHP: 620), and `max(...$list)` 4,110 (PHP: 470). Each such call was put on the
stack of prepared calls, and its frame got a record on the side for what
`func_get_args()` and backtraces need.

- Arguments for a variadic parameter go straight from the caller into the array
  that the parameter gets. An unpacked list that is all of it becomes that array.
- PHP code can change or unset the variadic parameter, but `func_get_args()`
  and backtraces still show what was passed. A variadic function therefore has
  one register more than its instructions use, the last one, which holds the
  same array. It is counted in the function's `registers`, so the frame is
  cleared, copied into a generator and unwound like any other, and the array is
  released after the other variables, as in PHP. Variables created by name go
  before it.
- The number of arguments fits in the byte of the frame that already said how
  many of the parameters were passed: values below 64 are that number, the
  others are the count of surplus arguments, up to 62. Only calls with more, or
  with arguments that a name or a default separates from the count, get a record
  on the side.
- A built-in function whose arguments are all in one unpacked list takes them
  from its registers like any other call.

- Rejected: reading the arguments back from the variadic parameter. The function
  may have changed it, and PHP shows the original ones.
- Rejected: a separate field of the frame for the list. Every call would pay for
  it, and it would need its own rules for unwinding, generators and destructors.
