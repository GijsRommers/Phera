# Value operators take one dispatch, and calls with surplus arguments stay in the loop

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **The value operators go from `Machine::step` straight to their own
  out-of-line step.** `Binary` on strings, `Unary`, `Cast`, `JumpIfNull`,
  `NewArray` and the rest of `crate::fast_values` used to pass three
  dispatches: `step`, then `further_step`, then `value_step`. `step` now
  calls `Machine::value_step`, into which the operator code is inlined.
  `further_step` keeps everything else and stays `#[cold]`.
- **A binary operator dispatches once on the operator, then on the
  operands** (`plain_binary`): a string comparison by bytes for `===`,
  `!==`, `==` and `!=`; a concatenation of strings and integers straight
  through `phera_value::concat`; then the integer and float operators; then
  the general operator with a silent sink. The old chain of three
  `Option::or_else` closures was compiled into separate functions.
- **`(bool)`, `(int)` and `(string)` of plain values run in the loop** when
  the conversion raises nothing: `(bool)` of anything but an object, a
  resource or a NaN; `(int)` of null, booleans, strings and arrays; `(string)`
  of booleans and null.
- **A return releases surplus arguments as it releases `foreach` arrays.**
  When no live object has a destructor (the unguarded loop), a frame whose
  only side state is the record of arguments beyond its parameters returns in
  the loop: the surplus arguments sit above the window, so releasing the
  window releases them, and nothing can run PHP code. A variadic copy
  (`saved`) still goes to the VM.
- **Native loops enter callbacks that declare fewer parameters directly.**
  `array_filter(..., ARRAY_FILTER_USE_BOTH)`, `array_map` over two arrays and
  `array_reduce` pass a callback more arguments than it declares (Laravel's
  `Collection::filter` does it for every element). The direct entry put the
  surplus arguments where a prepared call puts them (`ArgumentSlots::slot`,
  above the window) and records the same `ArgumentFacts`, so
  `func_get_args()` and traces see them. A variadic function still takes the
  prepared call.

## Why

On the Laravel posts route (Eloquent with `withCount` and `paginate`), 541
`Return`s per request left the loop for the VM, and 448 of them were one
closure that `Collection::filter` calls with a key it does not declare. Each
element also entered the closure through a prepared call in the VM. Together
the two changes take about 2% off the route's instructions; its cycles stay
within noise. The operator changes take 0.6% to 2.6% off the instructions and
1.3% to 3.6% off the cycles of the object-heavy scripts (an Eloquent-style
mix, `bench-calls.php`, `bench-closures.php`, `bench-framework-patterns.php`)
and leave the tight loops (`shapes`, `thrash`, `Zend/bench.php`,
`bench-fib.php`) where they were. `bench-generators.php` runs 0.2% fewer
instructions and 0.3% to 0.5% more cycles, inside the swing that unrelated
code moves give it. The numbers are in the pull request.

## Turned down

- **Removing `#[cold]` from `further_step`.** Measured alone it raised the
  instructions of the framework scripts by 1% to 3%: with the attribute gone,
  more of its helpers are inlined into it and every entry pays for a larger
  frame. It stays cold; the value operators no longer go through it.
- **Keeping the code slice and the register shape live across steps that
  stay in one frame** (an inner loop that only a frame switch leaves). It
  added 1% to 2% of instructions to the Eloquent-style mix and to
  generators: the extra loop level changed how the loop's registers were
  allocated more than the saved loads were worth.
- **A second entry in the method site record (a two-way inline cache).** The
  counts on the Laravel route are about 72 class misses against 3,200 hits
  per request, so a second entry would save under 0.1%. `call_method_slow`
  is reached mostly by the first call of a site in each request and by
  native methods without a direct handler.
