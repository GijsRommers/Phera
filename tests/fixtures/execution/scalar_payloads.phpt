--TEST--
Booleans and floats keep their exact value in registers, properties, arrays, references and calls
--FILE--
<?php
class Slot {
    public $any;
    public bool $flag = false;
    public float $number = -0.0;
    public function swap(float $a, bool $b): array { return [$b, $a]; }
    public function flip(bool $value): bool { return !$value; }
    public function same(float $value): float { return $value; }
}
function bits(float $value): string { return bin2hex(pack('E', $value)); }

$slot = new Slot;
foreach ([-0.0, 0.0, NAN, INF, -INF, 1.5, PHP_FLOAT_MIN, PHP_FLOAT_EPSILON, 5e-324, 1e308] as $number) {
    $slot->any = $number;
    $slot->number = $number;
    $list = ['k' => $number];
    $alias = &$list['k'];
    $copy = $list;
    $alias = 2.0;
    echo bits($slot->any), ' ', bits($slot->number), ' ', bits($slot->same($number)), ' ', bits($copy['k']),
        ' ', var_export($slot->any == $number, true), ' ', var_export($slot->any === $number, true), "\n";
    unset($alias);
}

foreach ([true, false] as $flag) {
    $slot->flag = $flag;
    $slot->any = $flag;
    var_dump($slot->flag, $slot->flip($flag), $slot->any === $flag, $slot->any === !$flag, $slot->any == 1);
    echo json_encode($slot->swap(0.5, $flag)), "\n";
}
$slot->flag = 7;
$slot->number = 3;
var_dump($slot->flag, $slot->number);

// The kinds stay apart under strict comparison, and as array keys they convert.
var_dump(true === 1, false === null, 0.0 === 0, 1.0 === 1, true == 1.0, false == -0.0);
$keys = [];
$keys[true] = 'a';
$keys[false] = 'b';
$keys['1'] .= 'c';
var_dump($keys);
var_dump(match (true) { 1 => 'int', '1' => 'string', true => 'bool' });

// Arithmetic replaces a float in place, also through a reference and a static.
function total(float $by): float { static $sum = 0.0; $sum += $by; return $sum; }
$x = 0.1;
$y = &$x;
for ($i = 0; $i < 3; $i++) { $y += 0.2; $x *= 2; total($x); }
var_dump($x, $y, total(0.0), $x <=> $y);
$z = 1.5;
$z++;
--$z;
$z .= '';
var_dump($z, (int) 1e3, (bool) -0.0, (string) -0.0, [1.0, true, false] <=> [1, 1, 0]);
var_dump(array_sum([1, 2.5, true]), max(1.5, true, 1), array_unique([1.0, true, 1]));
--EXPECT--
8000000000000000 8000000000000000 8000000000000000 4000000000000000 true true
0000000000000000 0000000000000000 0000000000000000 4000000000000000 true true
7ff8000000000000 7ff8000000000000 7ff8000000000000 4000000000000000 false false
7ff0000000000000 7ff0000000000000 7ff0000000000000 4000000000000000 true true
fff0000000000000 fff0000000000000 fff0000000000000 4000000000000000 true true
3ff8000000000000 3ff8000000000000 3ff8000000000000 4000000000000000 true true
0010000000000000 0010000000000000 0010000000000000 4000000000000000 true true
3cb0000000000000 3cb0000000000000 3cb0000000000000 4000000000000000 true true
0000000000000001 0000000000000001 0000000000000001 4000000000000000 true true
7fe1ccf385ebc8a0 7fe1ccf385ebc8a0 7fe1ccf385ebc8a0 4000000000000000 true true
bool(true)
bool(false)
bool(true)
bool(false)
bool(true)
[true,0.5]
bool(false)
bool(true)
bool(true)
bool(false)
bool(false)
[false,0.5]
bool(true)
float(3)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(true)
array(2) {
  [1]=>
  string(2) "ac"
  [0]=>
  string(1) "b"
}
string(4) "bool"
float(3.6)
float(3.6)
float(5.800000000000001)
int(0)
string(3) "1.5"
int(1000)
bool(false)
string(2) "-0"
int(0)
float(4.5)
float(1.5)
array(1) {
  [0]=>
  float(1)
}
