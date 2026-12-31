--TEST--
Booleans that are counted: they add up as 0 and 1, and still compare as booleans
--FILE--
<?php
// Each part runs often enough to reach the quick ways of the interpreter.
final class Tally {
    public int $hits = 0;
    public ?bool $flag = true;
    public float $share = 0.5;
}
function counted(array $keys): array {
    $sum = 0;
    $product = 5;
    $flags = false;
    $element = ['n' => 1];
    $tally = new Tally;
    $alias = &$element['alias'];
    $alias = 0;
    for ($i = 0; $i < 60; $i++) {
        $sum += in_array($i, $keys, true);
        $sum += is_string($i) + is_int($i);
        $sum -= $i === 3;
        $product *= $i < 60;
        $flags += $i > 57;
        $element['n'] += isset($keys[$i]);
        $alias += true;
        $tally->hits += $i % 2 === 0;
        $tally->share += true;
    }
    return [$sum, $product, $flags, $element, $tally, true + true, true - true, true * 3, false * -1, 2 - true];
}
var_dump(counted([1, 5, 59, 60]));
function edge(int $value, bool $flag): array {
    $up = $value;
    $up += $flag;
    $down = -$value - 1;
    $down -= $flag;
    return [$up, $down, $value * $flag, $flag <=> $value, $flag == $value, $flag < $value, $flag === $value, $flag % 2, $flag | 2, $flag / 2];
}
for ($i = 0; $i < 60; $i++) {
    $edge = edge(PHP_INT_MAX, true);
}
var_dump($edge);
$tally = new Tally;
$tally->hits = PHP_INT_MAX;
try {
    $tally->hits += true;
} catch (TypeError $error) {
    echo $error->getMessage(), "\n";
}
$tally->flag += true;
var_dump($tally->flag);
$text = 'abc';
try {
    $text += true;
} catch (TypeError $error) {
    echo $error->getMessage(), "\n";
}
--EXPECT--
array(10) {
  [0]=>
  int(62)
  [1]=>
  int(5)
  [2]=>
  int(2)
  [3]=>
  array(2) {
    ["n"]=>
    int(5)
    ["alias"]=>
    int(60)
  }
  [4]=>
  object(Tally)#1 (3) {
    ["hits"]=>
    int(30)
    ["flag"]=>
    bool(true)
    ["share"]=>
    float(60.5)
  }
  [5]=>
  int(2)
  [6]=>
  int(0)
  [7]=>
  int(3)
  [8]=>
  int(0)
  [9]=>
  int(1)
}
array(10) {
  [0]=>
  float(9.223372036854776E+18)
  [1]=>
  float(-9.223372036854776E+18)
  [2]=>
  int(9223372036854775807)
  [3]=>
  int(0)
  [4]=>
  bool(true)
  [5]=>
  bool(false)
  [6]=>
  bool(false)
  [7]=>
  int(1)
  [8]=>
  int(3)
  [9]=>
  float(0.5)
}
Cannot assign float to property Tally::$hits of type int
bool(true)
Unsupported operand types: string + bool
