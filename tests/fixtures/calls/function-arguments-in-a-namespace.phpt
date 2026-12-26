--TEST--
func_get_args() and func_num_args() called from a namespace
--FILE--
<?php
namespace App\Args;
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { for ($i = 0; $i < 300; $i++) { try { $t = json_encode($f()); } catch (\Throwable $e) { $t = get_class($e) . ': ' . $e->getMessage(); } $first ??= $t; if ($t !== $first) { echo "round $i: $t\n"; } } echo $first, "\n"; }
class D {
function __construct(public $n) {} function __destruct() { echo "~$this->n "; } }
class M {
function __call($n, $a) { return [$n, $a, func_get_args(), func_num_args()]; } static function s(...$a) { return [func_num_args(), func_get_args()]; } function m($a = 1, $b = 2) { return [func_get_args(), func_num_args()]; } }
function all() { return func_get_args(); }
function counted($a, $b = 2) { $a = 9; unset($b); return [func_num_args(), func_get_args(), isset($b)]; }
function rest($a, ...$r) { $r[] = 5; return [func_get_args(), func_num_args()]; }
function changed(&$a) { $a++; return func_get_args(); }
function one($n) { return func_get_arg($n); }
function gen($a) { yield func_num_args(); yield func_get_args(); }
function used() { func_get_args(); $x = count(func_get_args()); return $x + func_num_args(); }
function named() { return func_get_args(position: 1); }
function too() { return func_num_args(1); }
show(fn() => [all(), all(1), all(1, 'b', [3])]);
show(fn() => [counted(1), counted(1, 3), counted(1, 3, 4), counted(b: 1, a: 2)]);
show(fn() => [rest(1), rest(1, 2, 3), rest(...[1, 2]), rest(1, ...[])]);
show(function () { $x = 1; return [changed($x), $x]; });
show(fn() => [one(0, 5), one(1, 6)]);
show(fn() => one(4));
show(fn() => iterator_to_array(gen(1, 2)));
show(fn() => [used(), used(1, 2)]);
show(fn() => [M::s(1, 2), (new M)->m(), (new M)->m(3), (new M)->m(b: 3), (new M)->x(1, 2)]);
show(fn() => [(function ($a) { return func_get_args(); })(1, 2), (function () { return func_num_args(); })->call(new M, 1, 2)]);
show(fn() => named());
show(fn() => too(1));
show(fn() => count(all(new M, new M)));
echo count(all(new D(1), new D(2))), "\n";
function top() { $f = 'func_get_args'; return $f(); }
show(fn() => top(1));
try { var_dump(func_get_args()); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
try { var_dump(func_num_args()); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
[[],[1],[1,"b",[3]]]
[[1,[9],false],[2,[9,null],false],[3,[9,null,4],false],[2,[9,null],false]]
[[[1],1],[[1,2,3],3],[[1,2],2],[[1],1]]
[[2],2]
[0,6]
ValueError: func_get_arg(): Argument #1 ($position) must be less than the number of the arguments passed to the currently executed function
[2,[1,2]]
[0,4]
[[2,[1,2]],[[],0],[[3],1],[[1,3],2],["x",[1,2],["x",[1,2]],2]]
[[1,2],2]
Error: Unknown named parameter $position
ArgumentCountError: func_num_args() expects exactly 0 arguments, 1 given
2
~1 ~2 2
Error: Cannot call func_get_args() dynamically
func_get_args() cannot be called from the global scope
func_num_args() must be called from a function context
