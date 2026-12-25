--TEST--
getStaticVariables has the first values, the current ones and the captures
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
const K = 4;
function f() { static $a = 1, $b = 'x', $c, $d = [1, 'k' => 2], $e = 1.5, $g = false, $h = null, $i = -3, $j = 5000000000; return $a++; }
class M { function m() { static $q = 9; return ++$q; } static function s() { static $w = 'w'; } }
function show($r) { var_dump($r->getStaticVariables()); }
show(new ReflectionFunction('f')); f(); show(new ReflectionFunction('f'));
show(new ReflectionMethod('M', 'm')); (new M)->m(); show(new ReflectionMethod('M', 'm')); show(new ReflectionMethod('M::s'));
$x = 1; $y = 2; $f = function () use ($x, &$y) { static $n = 7; return $n++; }; show(new ReflectionFunction($f)); $f(); $y = 3; show(new ReflectionFunction($f));
$h = fn() => $x + $y; show(new ReflectionFunction($h));
$l = function () { if (false) { static $never = 'never'; } static $two = 2; }; show(new ReflectionFunction($l));
--EXPECT--
array(9) {
  ["a"]=>
  int(1)
  ["b"]=>
  string(1) "x"
  ["c"]=>
  NULL
  ["d"]=>
  array(2) {
    [0]=>
    int(1)
    ["k"]=>
    int(2)
  }
  ["e"]=>
  float(1.5)
  ["g"]=>
  bool(false)
  ["h"]=>
  NULL
  ["i"]=>
  int(-3)
  ["j"]=>
  int(5000000000)
}
array(9) {
  ["a"]=>
  int(2)
  ["b"]=>
  string(1) "x"
  ["c"]=>
  NULL
  ["d"]=>
  array(2) {
    [0]=>
    int(1)
    ["k"]=>
    int(2)
  }
  ["e"]=>
  float(1.5)
  ["g"]=>
  bool(false)
  ["h"]=>
  NULL
  ["i"]=>
  int(-3)
  ["j"]=>
  int(5000000000)
}
array(1) {
  ["q"]=>
  int(9)
}
array(1) {
  ["q"]=>
  int(10)
}

Deprecated: Calling ReflectionMethod::__construct() with 1 argument is deprecated, use ReflectionMethod::createFromMethodName() instead in FILE on line 8
array(1) {
  ["w"]=>
  string(1) "w"
}
array(3) {
  ["x"]=>
  int(1)
  ["y"]=>
  &int(2)
  ["n"]=>
  int(7)
}
array(3) {
  ["x"]=>
  int(1)
  ["y"]=>
  &int(3)
  ["n"]=>
  int(8)
}
array(2) {
  ["x"]=>
  int(1)
  ["y"]=>
  int(3)
}
array(2) {
  ["never"]=>
  string(5) "never"
  ["two"]=>
  int(2)
}
