--TEST--
The result of an assignment is the value as the property has it
--FILE--
<?php
// The result of an assignment is the value as the property has it.
class T {
    public float $f = 0.5; public int $n = 0; public string $s = ''; public ?float $nf = null; public bool $b = false;
    public static float $sf = 0.5; public static string $ss = '';
    public array $list = [];
    function a($v) { return $this->f = $v * 2; }
    function b($v) { $x = $this->f = $v * 2; return $x; }
    function c() { return $this->f = 3; }
    function d($o) { $x = $y = $o->f = 4; return [$x, $y]; }
    function e($v) { return $this->s = $v . ''; }
    function g($v) { return $this->s = $v + 1; }
    function h($v) { return self::$sf = $v + 1; }
    function i($v) { return self::$ss = $v + 1; }
    function j($v) { return $this->f += $v; }
    function k($v) { $this->f = 2; $this->f = $v; $v++; return $v; }
    function l($v) { return [$this->f = $v + 1, $this->nf = $v, $this->b = $v + 1]; }
    function m($v) { return self::$sf += $v; }
    function n($v) { return $this->s += $v; }
    function o($v) { return ++$this->s; }
    function p($v) { $r = &$this->f; $x = $r = $v + 1; $y = $r += 1; return [$x, $y, $r]; }
    function q($v) { $this->list = [&$this->f]; $x = $this->list[0] = $v + 1; $y = $this->list[0] += 1; $z = ++$this->list[0]; return [$x, $y, $z]; }
    function r($v) { $o = $this; $x = $o->f = $v + 1; $p = 'f'; $y = $o->$p = $v + 2; return [$x, $y]; }
    function s($v) { return ($this->f = $v + 1) === $this->f; }
    function t($v) { $t = 0; for ($i = 0; $i < 4; $i++) { $t = $this->f = $i + $v; } return $t; }
    function u($v) { return $this->n = $this->f = $v + 1; }
    function w(int $v): float { return $this->f = $v; }
    function x(int $v): int|float { return $this->f = $v; }
    static function y($o, $v) { return $o->f = $v; }
}
class M { private array $d = []; function __set($n, $v) { $this->d[$n] = (string) $v; } function __get($n) { return $this->d[$n] ?? null; } }
class H { public string $h { set(int|string $v) { $this->h = $v . '!'; } } public float $g { set => $value * 2; } }
$t = new T;
for ($k = 0; $k < 3; $k++) {
    foreach (range('a', 'y') as $m) {
        if (!method_exists($t, $m)) { continue; }
        echo $m, ' ';
        try {
            var_dump(match ($m) { 'c' => $t->c(), 'd' => $t->d($t), 'y' => T::y($t, 5), default => $t->$m(5) });
        } catch (Error $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    }
    $m = new M; var_dump($m->z = 5, $m->z += 1, ++$m->z, $m->z);
    $h = new H; var_dump($h->h = 5, $h->g = 5, $h->g += 1, $h->g);
}
function hot(T $t) { $sum = 0; for ($i = 0; $i < 5000; $i++) { $x = $t->f = $i; $sum += is_float($x) ? 1 : 0; $sum += is_float($t->f = 7) ? 1 : 0; $t->s = 'a'; $sum += is_string($t->s = $i + 1) ? 1 : 0; } return $sum; }
var_dump(hot($t));
--EXPECT--
a float(10)
b float(10)
c float(3)
d array(2) {
  [0]=>
  float(4)
  [1]=>
  float(4)
}
e string(1) "5"
g string(1) "6"
h float(6)
i string(1) "6"
j float(9)
k int(6)
l array(3) {
  [0]=>
  float(6)
  [1]=>
  float(5)
  [2]=>
  bool(true)
}
m float(11)
n string(2) "11"
o string(2) "12"
p array(3) {
  [0]=>
  float(6)
  [1]=>
  float(7)
  [2]=>
  float(7)
}
q array(3) {
  [0]=>
  float(6)
  [1]=>
  float(7)
  [2]=>
  float(8)
}
r array(2) {
  [0]=>
  float(6)
  [1]=>
  float(7)
}
s bool(true)
t float(8)
u int(6)
w float(5)
x float(5)
y float(5)
int(5)
int(6)
int(7)
string(1) "7"
int(5)
int(5)
float(11)
float(22)
a float(10)
b float(10)
c float(3)
d array(2) {
  [0]=>
  float(4)
  [1]=>
  float(4)
}
e string(1) "5"
g string(1) "6"
h float(6)
i string(1) "6"
j float(9)
k int(6)
l array(3) {
  [0]=>
  float(6)
  [1]=>
  float(5)
  [2]=>
  bool(true)
}
m float(11)
n string(2) "11"
o string(2) "12"
p array(3) {
  [0]=>
  float(6)
  [1]=>
  float(7)
  [2]=>
  float(7)
}
q array(3) {
  [0]=>
  float(6)
  [1]=>
  float(7)
  [2]=>
  float(8)
}
r array(2) {
  [0]=>
  float(6)
  [1]=>
  float(7)
}
s bool(true)
t float(8)
u int(6)
w float(5)
x float(5)
y float(5)
int(5)
int(6)
int(7)
string(1) "7"
int(5)
int(5)
float(11)
float(22)
a float(10)
b float(10)
c float(3)
d array(2) {
  [0]=>
  float(4)
  [1]=>
  float(4)
}
e string(1) "5"
g string(1) "6"
h float(6)
i string(1) "6"
j float(9)
k int(6)
l array(3) {
  [0]=>
  float(6)
  [1]=>
  float(5)
  [2]=>
  bool(true)
}
m float(11)
n string(2) "11"
o string(2) "12"
p array(3) {
  [0]=>
  float(6)
  [1]=>
  float(7)
  [2]=>
  float(7)
}
q array(3) {
  [0]=>
  float(6)
  [1]=>
  float(7)
  [2]=>
  float(8)
}
r array(2) {
  [0]=>
  float(6)
  [1]=>
  float(7)
}
s bool(true)
t float(8)
u int(6)
w float(5)
x float(5)
y float(5)
int(5)
int(6)
int(7)
string(1) "7"
int(5)
int(5)
float(11)
float(22)
int(15000)
