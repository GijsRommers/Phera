--TEST--
Arguments that change the variable of the closure they are for
--FILE--
<?php
class D { public function __construct(public $n) {} public function __destruct() { echo "~{$this->n} "; } }
function mk($n) { $d = new D($n); return function (...$a) use ($d, $n) { echo "[$n]"; return count($a); }; }
function a1($f) { $f($f = null); echo "after\n"; }
function a2($f, $x) { echo $f($x, $x && ($f = mk('new'))), "\n"; $f(1); echo "\n"; }
function a3(&$f) { return $f(1); }
function a4($f) { $g = &$f; $h = function () use (&$f) { $f = null; echo 'cleared '; }; $f($h()); echo "\n"; }
function a5($f) { try { $f(1, throw new Exception('x')); } catch (Exception $e) { echo $e->getMessage(), "\n"; } $f(); }
function a6() { try { $u(1); } catch (Error $e) { echo $e->getMessage(), ' ', $e->getLine(), "\n"; } }
function a7($f) { unset($f); try { $f(print('arg ')); } catch (Error $e) { echo $e->getMessage(), "\n"; } }
function a8($f) { foreach ([1, 2, 3] as $i) { if ($f($i)) { $f = mk("l$i"); } } echo "\n"; }
function a9($f) { $f = $f($f); var_dump($f); }
function b1($f) { yield $f(yield 1, $f = null); yield 3; }
function b2($f) { return $f(...)(1, 2); }
function b3($f, $x) { return ($x ?: $f)($x); }
function b4($f) { $r = fn() => $f($f = null); return $r(); }
function b5($next) { return function ($r) use ($next) { $x = $next($r) + $next($r); $next = null; return $x; }; }
function b6($f) { $f(); unset($f); echo "gone\n"; }
function b7($f, $n) { return $n ? $f($f, $n - 1) : 'end'; }
function b8($f) { $x = [$f(1), $f(2, 3), $f = 5]; print_r($x); }
function b9($f) { for ($i = 0; $i < 200; $i++) { $x = $f($i, $i % 50 ? 1 : ($f = mk("n$i"))); } echo $x, "\n"; }
foreach ([1, 2] as $round) {
 a1(mk('a1')); a2(mk('a2'), 1); $q = mk('a3'); echo a3($q), "\n"; a4(mk('a4')); a5(mk('a5')); a6(); a7(mk('a7')); a8(mk('a8')); a9(mk('a9'));
 $g = b1(mk('b1')); foreach ($g as $v) { echo $v; } unset($g, $v); echo "\n"; echo b2(mk('b2')), "\n", b3(mk('b3'), 0), "\n", b4(mk('b4')), "\n", b5(mk('b5'))(1), "\n"; b6(mk('b6'));
 echo b7(fn($s, $n) => b7($s, $n), 5), "\n"; b8(mk('b8')); b9(mk('b9'));
 $f = mk('top'); $f($f = null); echo "\n"; $f = 'strrev'; echo $f('abc'), "\n"; $f = [new ArrayObject([1, 2]), 'count']; echo $f(), "\n";
}
--EXPECTF--
[a1]~a1 after
[a2]~a2 2
[new]
~new [a3]1
cleared [a4]~a4 
x
[a5]~a5 
Warning: Undefined variable $u in %s on line 9
Value of type null is not callable 9
~a7 
Warning: Undefined variable $f in %s on line 10
Value of type null is not callable
[a8]~a8 [l1]~l1 [l2]~l2 
~l3 [a9]~a9 int(1)
1[b1]~b1 23
[b2]~b2 2
[b3]~b3 1
[b4]~b4 1
[b5][b5]~b5 2
[b6]~b6 gone
end
[b8][b8]~b8 Array
(
    [0] => 1
    [1] => 2
    [2] => 5
)
[b9]~b9 [n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0]~n0 [n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50]~n50 [n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100]~n100 [n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150]2
~n150 [top]~top 
cba
2
[a1]~a1 after
[a2]~a2 2
[new]
~new ~a3 [a3]1
cleared [a4]~a4 
x
[a5]~a5 
Warning: Undefined variable $u in %s on line 9
Value of type null is not callable 9
~a7 
Warning: Undefined variable $f in %s on line 10
Value of type null is not callable
[a8]~a8 [l1]~l1 [l2]~l2 
~l3 [a9]~a9 int(1)
1[b1]~b1 23
[b2]~b2 2
[b3]~b3 1
[b4]~b4 1
[b5][b5]~b5 2
[b6]~b6 gone
end
[b8][b8]~b8 Array
(
    [0] => 1
    [1] => 2
    [2] => 5
)
[b9]~b9 [n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0][n0]~n0 [n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50][n50]~n50 [n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100][n100]~n100 [n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150][n150]2
~n150 [top]~top 
cba
2
~a3
