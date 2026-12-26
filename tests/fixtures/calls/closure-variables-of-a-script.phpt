--TEST--
A script loop calls a variable that the callee can change
--FILE--
<?php
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo "~{$this->n} "; } }
class K { public $v = 5; function m($i) { return $i + $this->v; } static function s($i) { return static::class . $i; } function __invoke($i) { global $f; if ($i == 90) { $f = null; echo 'gone '; } return $i * 2; }
  function drop($i) { if ($i == 90) { $GLOBALS['f'] = null; echo 'dropped '; } return $this->v + $i; } }
function named($i) { global $f; if ($i == 90) { $f = null; $x = new stdClass; echo spl_object_id($x), ' '; } return $i + 1; }
function id($i) { return $i; }
function trace($i) { if ($i % 80 == 0) { debug_print_backtrace(); } return $i; }
// Each callable kind, called from a loop outside any function, that changes the variable while it runs.
$f = function ($i) { global $f; if ($i == 90) { $f = null; $x = new stdClass; echo spl_object_id($x), ' '; } return $i; };
for ($i = 0, $t = 0; $i < 91; $i++) { $t += $f($i); } var_dump($t, $f);
$f = named(...); for ($i = 0, $t = 0; $i < 91; $i++) { $t += $f($i); } var_dump($t, $f);
$f = new K; for ($i = 0, $t = 0; $i < 91; $i++) { $t += $f($i); } var_dump($t, $f);
$f = (new K)->drop(...); for ($i = 0, $t = 0; $i < 91; $i++) { $t += $f($i); } var_dump($t, $f);
$f = (new K)->m(...); for ($i = 0, $t = 0; $i < 200; $i++) { $t += $f($i); } var_dump($t);
$f = K::s(...); for ($i = 0; $i < 100; $i++) { $s = $f($i); } var_dump($s);
$f = strlen(...); for ($i = 0, $t = 0; $i < 200; $i++) { $t += $f("a$i"); } var_dump($t);
$f = 'id'; for ($i = 0, $t = 0; $i < 200; $i++) { $t += $f($i); } var_dump($t);
// Traces and errors from inside.
$f = trace(...); for ($i = 1, $t = 0; $i < 170; $i++) { $t += $f($i); }
$f = function ($i) { return trace($i); }; for ($i = 1, $t = 0; $i < 170; $i++) { $t += $f($i); }
$f = fn($i) => $i % 100 ? $i : throw new Exception("at $i"); for ($i = 1, $t = 0; $i < 300; $i++) { try { $t += $f($i); } catch (Exception $e) { echo $e->getMessage(), ' ', $e->getLine(), ' ', count($e->getTrace()), "\n"; } } var_dump($t);
function outer($n) { $f = fn($i) => $i % 100 ? $i : throw new Exception("in $i"); $t = 0; for ($i = 1; $i < $n; $i++) { $t += $f($i); } return $t; }
try { outer(99); echo "ok\n"; outer(150); } catch (Exception $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
// References to the variable, and a new value in between.
$f = fn($i) => $i; $r = &$f; for ($i = 0, $t = 0; $i < 300; $i++) { $t += $f($i); if ($i == 100) $r = fn($i) => 1; if ($i == 200) $r = named(...); } var_dump($t);
$g = function ($i) use (&$g) { if ($i == 90) { $g = null; echo 'null '; } return $i; }; for ($i = 0, $t = 0; $i < 91; $i++) { $t += $g($i); } var_dump($t, $g);
$h = named(...); $hh = &$h; for ($i = 0, $t = 0; $i < 89; $i++) { $t += $h($i); } var_dump($t); unset($hh);
// Undefined, null, and arguments that read the variable.
for ($i = 0; $i < 3; $i++) { try { $u($i); } catch (Error $e) { echo $e->getMessage(), "\n"; } }
$f = fn($x, $i) => $x instanceof Closure ? $i : -1; for ($i = 0, $t = 0; $i < 200; $i++) { $t += $f($f, $i); } var_dump($t);
$f = fn($a, $b = 5) => $a . '-' . $b; for ($i = 0; $i < 100; $i++) { $s = $f($i * 2, $i . 'x'); $s2 = $f($i); } var_dump($s, $s2);
for ($i = 0; $i < 100; $i++) { $f($i); if ($i == 98) { $f = fn() => print("last\n"); } }
// Destructors: the closure is the last owner.
$d = new D('cap'); $f = function ($i) use ($d) { global $f; if ($i == 80) { $f = fn($i) => 0; echo 'swapped '; } return $i; }; $d = null;
for ($i = 0, $t = 0; $i < 100; $i++) { $t += $f($i); if ($i == 80) echo "after\n"; } var_dump($t);
$f = (new class { public $d; function __construct() { $this->d = new D('this'); } function get() { return function ($i) { if ($i == 70) { $GLOBALS['f'] = fn($i) => 1; echo 'swapped '; } return $i; }; } })->get();
for ($i = 0, $t = 0; $i < 100; $i++) { $t += $f($i); if ($i == 70) echo "after\n"; } var_dump($t);
function gen($n) { global $f; for ($i = 0; $i < $n; $i++) { yield $f($i); } } $f = fn($i) => $i * 3; foreach (gen(100) as $v) { $t += $v; } var_dump($t);
// Nested calls of values, and recursion through a global.
$fib = function ($n) { global $fib; return $n < 2 ? $n : $fib($n - 1) + $fib($n - 2); }; for ($i = 0, $t = 0; $i < 14; $i++) { $t += $fib($i); } var_dump($t);
$a = fn($x) => $x + 1; $b = fn($x) => $x * 2; for ($i = 0, $t = 0; $i < 200; $i++) { $t += $a($b($a($i))); } var_dump($t);
--EXPECTF--
2 int(4095)
NULL
2 int(4186)
NULL
gone int(8190)
NULL
dropped int(4550)
NULL
int(20900)
string(3) "K99"
int(690)
int(19900)
#0 %s(19): trace(80)
#0 %s(19): trace(160)
#0 %s(20): trace(80)
#1 %s(20): {closure:%s:20}(80)
#0 %s(20): trace(160)
#1 %s(20): {closure:%s:20}(160)
at 100 21 1
at 200 21 1
int(44550)
ok
in 100
#0 %s(22): {closure:outer():22}(100)
#1 %s(23): outer(150)
#2 {main}
int(29999)
null int(4095)
NULL
int(4005)

Warning: Undefined variable $u in %s on line 29
Value of type null is not callable

Warning: Undefined variable $u in %s on line 29
Value of type null is not callable

Warning: Undefined variable $u in %s on line 29
Value of type null is not callable
int(19900)
string(7) "198-99x"
string(4) "99-5"
last
swapped ~cap after
int(3240)
swapped after
int(2514)
~this int(17364)
int(609)
int(40400)
