--TEST--
Unsetting a key that is not there separates a shared array
--FILE--
<?php
// PHP separates a shared array also when there is nothing to unset. After that no write to $a reaches $o.
function a() { $a = [3, 1, 2]; foreach ($a as &$v) {} unset($v); $o = $a; unset($a['x']); $r = array_map(null, $a, $a); $a[0] = 9; echo 'const ', json_encode($o), "\n"; }
function b($k) { $a = [3, 1, 2]; foreach ($a as &$v) {} unset($v); $o = $a; unset($a[$k]); $r = array_map(null, $a, $a); $a[0] = 9; echo 'var ', json_encode($o), "\n"; }
function c(int $k) { $a = [3, 1, 2]; foreach ($a as &$v) {} unset($v); $o = $a; unset($a[$k]); $r = array_map(null, $a, $a); $a[0] = 9; echo 'int ', json_encode($o), "\n"; }
function d() { $a = [3, 1, 2]; foreach ($a as &$v) {} unset($v); $o = $a; unset($a[7]); $r = array_map(null, $a, $a); $a[0] = 9; echo 'seven ', json_encode($o), "\n"; }
function e() { $a = [[3, 1, 2]]; foreach ($a[0] as &$v) {} unset($v); $o = $a; unset($a[0]['x']); $r = array_map(null, $a[0], $a[0]); $a[0][0] = 9; echo 'nested ', json_encode($o), "\n"; }
class P { public $a = [3, 1, 2]; function f($k) { foreach ($this->a as &$v) {} unset($v); $o = $this->a; unset($this->a[$k]); $r = array_map(null, $this->a, $this->a); $this->a[0] = 9; echo 'prop ', json_encode($o), "\n"; } private $d = [3, 1, 2]; function __unset($n) { unset($this->d[$n]); } function g() { foreach ($this->d as &$v) {} unset($v); $o = $this->d; unset($this->zz); $r = array_map(null, $this->d, $this->d); $this->d[0] = 9; echo 'magic ', json_encode($o), "\n"; } function __call($n, $x) {} }
for ($i = 0; $i < 3; $i++) { a(); b('x'); b(8); c(8); d(); e(); (new P)->f('x'); (new P)->f(9); (new P)->g(); }
function many() { for ($i = 0; $i < 300; $i++) { $a = [3, 1, 2]; foreach ($a as &$v) {} unset($v); $o = $a; unset($a[7]); $r = array_map(null, $a, $a); $a[0] = 9; } echo 'loop ', json_encode($o), "\n"; } many();
$a = [3, 1, 2]; foreach ($a as &$v) {} unset($v); $o = $a; unset($a['x']); $r = array_map(null, $a, $a); $a[0] = 9; echo 'global ', json_encode($o), "\n";
$a = [1, 2]; foreach ($a as &$v) { $b = $a; unset($a['x']); } unset($v); $a[0] = 9; $a[1] = 9; echo 'in the loop ', json_encode($b), "\n";
$a = range(0, 999); foreach ($a as &$v) {} unset($v); $o = $a; for ($i = 1000; $i < 1005; $i++) unset($a[$i]); $r = array_map(null, $a, $a); $a[0] = 9; echo 'large ', $o[0], "\n";
--EXPECT--
const [3,1,2]
var [3,1,2]
var [3,1,2]
int [3,1,2]
seven [3,1,2]
nested [[3,1,2]]
prop [3,1,2]
prop [3,1,2]
magic [3,1,2]
const [3,1,2]
var [3,1,2]
var [3,1,2]
int [3,1,2]
seven [3,1,2]
nested [[3,1,2]]
prop [3,1,2]
prop [3,1,2]
magic [3,1,2]
const [3,1,2]
var [3,1,2]
var [3,1,2]
int [3,1,2]
seven [3,1,2]
nested [[3,1,2]]
prop [3,1,2]
prop [3,1,2]
magic [3,1,2]
loop [3,1,2]
global [3,1,2]
in the loop [1,9]
large 0
