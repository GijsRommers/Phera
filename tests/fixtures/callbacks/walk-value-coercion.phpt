--TEST--
By-value callback coercion leaves array_walk_recursive elements and explicit aliases alone
--FILE--
<?php
$original = 4;
$values = [&$original, [2, null]];
$copy = $values;
array_walk_recursive($values, function (?string $x) {
    var_dump($x);
    $x = "local";
});
echo json_encode([$original, $values, $copy]), "\n";
array_walk_recursive($values, function (?string &$x) { $x .= '0'; });
echo json_encode([$original, $values, $copy]), "\n";
$number = 5;
$callback = function (string $x) { var_dump($x); };
call_user_func_array($callback, [&$number]);
call_user_func_array($callback, ['x' => &$number]);
var_dump($number);
--EXPECT--
string(1) "4"
string(1) "2"
NULL
[4,[4,[2,null]],[4,[2,null]]]
["40",["40",["20","0"]],["40",[2,null]]]
string(1) "5"
string(1) "5"
int(5)
