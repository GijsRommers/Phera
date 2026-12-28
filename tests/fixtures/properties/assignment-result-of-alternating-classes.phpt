--TEST--
The result of an assignment to a float property, where objects of several classes take turns
--FILE--
<?php
class A { public float $p = 0.0; public ?float $n = null; public int|float $u = 0; public $any; public float $unset; function __construct() { unset($this->unset); } }
class B { public float $first = 1.0; public float $p = 0.0; public ?float $n = null; public int $u = 0; public string $any = ''; public float $unset; }
class D extends A {}
#[AllowDynamicProperties] class E { }

function same($a, $b) { for ($i = 0; $i < 1000; $i++) { $o = $i & 1 ? $a : $b; $x = $o->p = 7; } return $x; }
function variable($a, $b) { $seven = 7; for ($i = 0; $i < 1000; $i++) { $o = $i & 1 ? $a : $b; $x = $o->p = $seven; } return [$x, $seven]; }
function each_one($a, $b) { $sum = []; for ($i = 0; $i < 300; $i++) { $o = $i & 1 ? $a : $b; $x = $o->p = $i; $t = gettype($x); $sum[$t] = ($sum[$t] ?? 0) + 1; } return $sum; }
function nullable($a, $b) { for ($i = 0; $i < 1000; $i++) { $o = $i & 1 ? $a : $b; $x = $o->n = $i & 2 ? 3 : null; $y = $o->n = 4; } return [$x, $y]; }
function unions($a, $b) { for ($i = 0; $i < 1000; $i++) { $o = $i & 1 ? $a : $b; $x = $o->u = 5; } return $x; }
function chain($a, $b) { for ($i = 0; $i < 1000; $i++) { $o = $i & 1 ? $a : $b; $q = $i & 1 ? $b : $a; $x = $o->p = $q->n = $z = 6; } return [$x, $z, $a->p, $b->n]; }
function calculated($a, $b) { for ($i = 0; $i < 1000; $i++) { $o = $i & 1 ? $a : $b; $x = ($o->p = $i + 1) / 2; $y = intdiv(($o->p = 9) == 9.0 ? 8 : 1, 2); } return [$x, $y]; }
function dynamic($a, $b, $e) { for ($i = 0; $i < 999; $i++) { $o = match ($i % 3) { 0 => $a, 1 => $e, 2 => $b }; $x = $o->p = 2; $l[$i % 3] = $x; } return $l; }
function floats($a, $b) { for ($i = 0; $i < 1000; $i++) { $o = $i & 1 ? $a : $b; $x = $o->p = 1.5; } return $x; }
function last_round($a, $b) { for ($i = 0; $i < 1001; $i++) { $o = $i < 1000 ? $a : $b; $x = $o->p = 7; } return $x; }
function first_write($make) { for ($i = 0; $i < 400; $i++) { $o = $make[$i & 1]; unset($o->unset); $x = $o->unset = 8; } return $x; }
class T { public float $v = 0.0; public ?T $other = null; function go() { for ($i = 0; $i < 1000; $i++) { $x = $this->v = 3; $to = $this->other ?? $this; $y = $to->v = 4; } return [$x, $y, $this->v]; } }
class U extends T { public float $w = 0.0; function own() { for ($i = 0; $i < 1000; $i++) { $x = $this->w = $this->v = 3; } return $x; } }

var_dump(same(new A, new B), variable(new A, new B), each_one(new A, new B), nullable(new A, new B), unions(new A, new B));
var_dump(chain(new A, new B), calculated(new A, new D), dynamic(new A, new B, new E), floats(new D, new B), last_round(new A, new B));
var_dump(first_write([new A, new B]));
$t = new T; $t->other = new U; $u = new U; $u->other = new T;
var_dump($t->go(), $u->go(), $t->go(), $u->own());
--EXPECT--
float(7)
array(2) {
  [0]=>
  float(7)
  [1]=>
  int(7)
}
array(1) {
  ["double"]=>
  int(300)
}
array(2) {
  [0]=>
  float(3)
  [1]=>
  float(4)
}
int(5)
array(4) {
  [0]=>
  float(6)
  [1]=>
  int(6)
  [2]=>
  float(6)
  [3]=>
  float(6)
}
array(2) {
  [0]=>
  float(500)
  [1]=>
  int(4)
}
array(3) {
  [0]=>
  float(2)
  [1]=>
  int(2)
  [2]=>
  float(2)
}
float(1.5)
float(7)
float(8)
array(3) {
  [0]=>
  float(3)
  [1]=>
  float(4)
  [2]=>
  float(3)
}
array(3) {
  [0]=>
  float(3)
  [1]=>
  float(4)
  [2]=>
  float(3)
}
array(3) {
  [0]=>
  float(3)
  [1]=>
  float(4)
  [2]=>
  float(3)
}
float(3)
