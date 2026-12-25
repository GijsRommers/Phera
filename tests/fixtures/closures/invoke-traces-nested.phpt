--TEST--
Closure::__invoke has its own trace entry in callbacks, generators, fibers and at shutdown
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function tr() { foreach (debug_backtrace() as $t) echo '  ', $t['function'], ' ', $t['class'] ?? '-', ' ', $t['line'] ?? 'internal', ' ', json_encode($t['args'] ?? null), "\n"; echo "\n"; debug_print_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 2); debug_print_backtrace(0, 1); debug_print_backtrace(0, 3); }
$f = function (...$x) { tr(); return $x; };
$g = function () use ($f) { return $f->__invoke(...func_get_args()); };
$g->__invoke(1, 2);
$f->__invoke(a: 1, b: 2);
array_map($f->__invoke(...), [1]);
$l = [2, 1]; usort($l, fn($a, $b) => $f->__invoke($a) <=> 1);
class M { public $h; function __get($n) { return $this->h->__invoke($n); } function __destruct() { ($this->h)->__invoke('bye'); } }
$m = new M; $m->h = $f; $m->zip; unset($m);
function gen($f) { yield $f->__invoke('g'); yield from [$f->__invoke('h')]; }
foreach (gen($f) as $_);
$fib = new Fiber(function () use ($f) { $f->__invoke('fib'); Fiber::suspend(1); $f->__invoke('fib2'); }); $fib->start(); $fib->resume();
$t = function () { throw new LogicException('t'); };
try { array_map(fn($x) => $t->__invoke($x), [1]); } catch (LogicException $e) { echo $e->getTraceAsString(), "\n"; print_r(array_map(fn($t) => [$t['function'], $t['line'] ?? 0, $t['type'] ?? ''], $e->getTrace())); }
register_shutdown_function([$f, '__invoke'], 'end'); register_shutdown_function(fn() => $f->__invoke('end2'));
--EXPECT--
  tr - 4 []
  {closure:FILE:4} - 5 [1,2]
  __invoke Closure 5 [1,2]
  {closure:FILE:5} - 6 [1,2]
  __invoke Closure 6 [1,2]

#0 FILE(4): tr()
#1 FILE(5): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(5): {closure:FILE:4}(1, 2)
#2 FILE(5): Closure->__invoke(1, 2)
  tr - 4 []
  {closure:FILE:4} - 7 {"a":1,"b":2}
  __invoke Closure 7 {"a":1,"b":2}

#0 FILE(4): tr()
#1 FILE(7): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(7): {closure:FILE:4}(a: 1, b: 2)
#2 FILE(7): Closure->__invoke(a: 1, b: 2)
  tr - 4 []
  {closure:FILE:4} - internal [1]
  array_map - 8 [{},[1]]

#0 FILE(4): tr()
#1 [internal function]: {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 [internal function]: {closure:FILE:4}(1)
#2 FILE(8): array_map(Object(Closure), Array)
  tr - 4 []
  {closure:FILE:4} - 9 [2]
  __invoke Closure 9 [2]
  {closure:FILE:9} - internal [2,1]
  usort - 9 [[2,1],{}]

#0 FILE(4): tr()
#1 FILE(9): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(9): {closure:FILE:4}(2)
#2 FILE(9): Closure->__invoke(2)
  tr - 4 []
  {closure:FILE:4} - 10 ["zip"]
  __invoke Closure 10 ["zip"]
  __get M 11 ["zip"]

#0 FILE(4): tr()
#1 FILE(10): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(10): {closure:FILE:4}('zip')
#2 FILE(10): Closure->__invoke('zip')
  tr - 4 []
  {closure:FILE:4} - 10 ["bye"]
  __invoke Closure 10 ["bye"]
  __destruct M 11 []

#0 FILE(4): tr()
#1 FILE(10): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(10): {closure:FILE:4}('bye')
#2 FILE(10): Closure->__invoke('bye')
  tr - 4 []
  {closure:FILE:4} - 12 ["g"]
  __invoke Closure 12 ["g"]
  gen - 13 [{}]

#0 FILE(4): tr()
#1 FILE(12): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(12): {closure:FILE:4}('g')
#2 FILE(12): Closure->__invoke('g')
  tr - 4 []
  {closure:FILE:4} - 12 ["h"]
  __invoke Closure 12 ["h"]
  gen - 13 [{}]

#0 FILE(4): tr()
#1 FILE(12): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(12): {closure:FILE:4}('h')
#2 FILE(12): Closure->__invoke('h')
  tr - 4 []
  {closure:FILE:4} - 14 ["fib"]
  __invoke Closure 14 ["fib"]
  {closure:FILE:14} - internal []
  start Fiber 14 []

#0 FILE(4): tr()
#1 FILE(14): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(14): {closure:FILE:4}('fib')
#2 FILE(14): Closure->__invoke('fib')
  tr - 4 []
  {closure:FILE:4} - 14 ["fib2"]
  __invoke Closure 14 ["fib2"]
  {closure:FILE:14} - internal []
  resume Fiber 14 []

#0 FILE(4): tr()
#1 FILE(14): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(14): {closure:FILE:4}('fib2')
#2 FILE(14): Closure->__invoke('fib2')
#0 FILE(16): {closure:FILE:15}(1)
#1 FILE(16): Closure->__invoke(1)
#2 [internal function]: {closure:FILE:16}(1)
#3 FILE(16): array_map(Object(Closure), Array)
#4 {main}
Array
(
    [0] => Array
        (
            [0] => {closure:FILE:15}
            [1] => 16
            [2] => 
        )

    [1] => Array
        (
            [0] => __invoke
            [1] => 16
            [2] => ->
        )

    [2] => Array
        (
            [0] => {closure:FILE:16}
            [1] => 0
            [2] => 
        )

    [3] => Array
        (
            [0] => array_map
            [1] => 16
            [2] => 
        )

)
  tr - 4 []
  {closure:FILE:4} - internal ["end"]
  __invoke Closure internal ["end"]

#0 FILE(4): tr()
#1 [internal function]: {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 [internal function]: {closure:FILE:4}('end')
#2 [internal function]: Closure->__invoke('end')
  tr - 4 []
  {closure:FILE:4} - 17 ["end2"]
  __invoke Closure 17 ["end2"]
  {closure:FILE:17} - internal []

#0 FILE(4): tr()
#1 FILE(17): {closure:FILE:4}()
#0 FILE(4): tr()
#0 FILE(4): tr()
#1 FILE(17): {closure:FILE:4}('end2')
#2 FILE(17): Closure->__invoke('end2')
