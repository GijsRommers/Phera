--TEST--
mb_convert_encoding() with arrays that contain themselves, and with their keys
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message]\n"; return true; });
function show($name, $value) { echo "$name: ", json_encode($value, JSON_UNESCAPED_UNICODE), "\n"; }
$a = ['x']; $a[1] = &$a; $a[2] = "\xE9";
show('itself', mb_convert_encoding($a, 'UTF-8', 'ISO-8859-1'));
$b = [1]; foreach ($b as &$v) $v = $b;
show('in a loop', mb_convert_encoding($b, 'UTF-8', 'ISO-8859-1')); unset($v);
$c = ["\xE9"]; $d = ['c' => &$c, 'd']; $c['d'] = &$d;
show('each other', mb_convert_encoding($c, 'UTF-8', 'ISO-8859-1'));
show('one inside', mb_convert_encoding(['c' => $c, 'last' => "\xE8"], 'UTF-8', 'ISO-8859-1'));
$e = ["\xE9"];
show('same twice', mb_convert_encoding([&$e, &$e, $e, [$e, [$e]]], 'UTF-8', 'ISO-8859-1'));
show('keys', mb_convert_encoding(["\xE9" => "\xE9", 7 => 1.5, "\x37" => null, 'n' => ["\xE8" => true]], 'UTF-8', 'ISO-8859-1'));
var_dump(mb_convert_encoding(["a\xE9" => 1, 'a?' => 2, "a\xE8" => 3], 'ASCII', 'ISO-8859-1'));
var_dump(mb_convert_encoding(['ab' => "\0b"], 'UTF-8', 'UTF-16BE'));
show('object', mb_convert_encoding(['a', new stdClass, 'k' => new stdClass, 'b'], 'UTF-8', 'ISO-8859-1'));
var_dump(mb_check_encoding($a, 'UTF-8'));
$b = [1, 2]; foreach ($b as &$v) {} unset($v);
$converted = mb_convert_encoding($b, 'UTF-8', 'ISO-8859-1'); $b[0] = 9; show('no reference kept', $converted);
--EXPECT--
[mb_convert_encoding(): Cannot convert recursively referenced values]
itself: ["x",[],"é"]
[mb_convert_encoding(): Cannot convert recursively referenced values]
in a loop: [[]]
[mb_convert_encoding(): Cannot convert recursively referenced values]
each other: {"0":"é","d":{"c":[],"0":"d"}}
[mb_convert_encoding(): Cannot convert recursively referenced values]
one inside: {"c":{"0":"é","d":{"c":[],"0":"d"}},"last":"è"}
same twice: [["é"],["é"],["é"],[["é"],[["é"]]]]
keys: {"é":"é","7":null,"n":{"è":true}}
array(1) {
  ["a?"]=>
  int(1)
}
array(1) {
  ["慢"]=>
  string(1) "b"
}
[mb_convert_encoding(): Object is not supported]
[mb_convert_encoding(): Object is not supported]
object: {"0":"a","2":"b"}
[mb_check_encoding(): Cannot not handle circular references]
bool(false)
no reference kept: [1,2]
