--TEST--
Typed calls preserve binary strings, default arguments, references and wide abs results
--FILE--
<?php
function passThrough(string $bytes, float $n, int $step = 1): array {
    return [bin2hex($bytes), is_float($n), abs($n) + $step];
}
function forward(string $bytes, int $n): array {
    return passThrough($bytes, $n, 2);
}
function mutate(string &$bytes, string $suffix): string {
    $old = $bytes;
    $bytes .= $suffix;
    return $old;
}
$bytes = "\0\xffabc";
$alias =& $bytes;
var_dump(forward($bytes, -7), passThrough($alias, "8"));
echo bin2hex(mutate($alias, "!")), " ", bin2hex($bytes), "\n";
foreach ([-140737488355328, PHP_INT_MIN, PHP_INT_MAX] as $n) {
    var_dump(is_int($n), abs($n));
}
try {
    passThrough($bytes, []);
} catch (TypeError $e) {
    echo get_class($e), "\n";
}
--EXPECT--
array(3) {
  [0]=>
  string(10) "00ff616263"
  [1]=>
  bool(true)
  [2]=>
  float(9)
}
array(3) {
  [0]=>
  string(10) "00ff616263"
  [1]=>
  bool(true)
  [2]=>
  float(9)
}
00ff616263 00ff61626321
bool(true)
int(140737488355328)
bool(true)
float(9.223372036854776E+18)
bool(true)
int(9223372036854775807)
TypeError
