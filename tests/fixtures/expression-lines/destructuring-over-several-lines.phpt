--TEST--
Nested skipped positions, and the line of each missing element
--FILE--
<?php
set_error_handler(function (int $level, string $message, string $file, int $line) { echo "[$message @$line]\n"; return true; });

[[, $b], $c] = [[1, 2], 3];
var_dump($b, $c);
[[$x, , $y]] = [[1, 2, 3]];
var_dump($x, $y);
foreach ([[[1, 2], 5]] as [[, $q], $r]) var_dump($q, $r);
[, [, [, $deep]]] = [0, [0, [0, 'deep']]];
var_dump($deep);
['row' => [, $second]] = ['row' => ['a', 'b']];
var_dump($second);
$row = [[1, 2]];
[[, &$cell]] = $row;
$cell = 'changed';
var_dump($row[0][1]);
list(, list(, $last)) = [1, [2, 3]];
var_dump($last);

// A missing element is reported where the target before it is.
[
    $a,
    $b,
    $c,
] = [1];
[
    'a' => $a,
    'b' => $b,
    'c' => [
        'd' => $d,
        $k ?? 'e' => $e,
    ],
] = ['c' => []];
foreach ([[1], [2, [3]]] as [
    $a,
    [
        $b,
        $c,
    ],
]) {
    echo json_encode([$a, $b, $c]), "\n";
}
$object = new stdClass;
[
    $object->first,
    $list[
        'key'
    ],
    $object->third,
    $last,
] = [];
var_dump($object, $list, $last);
?>
--EXPECT--
int(2)
int(3)
int(1)
int(3)
int(2)
int(5)
string(4) "deep"
string(1) "b"
string(7) "changed"
int(3)
[Undefined array key 1 @22]
[Undefined array key 2 @23]
[Undefined array key "a" @27]
[Undefined array key "b" @28]
[Undefined array key "d" @30]
[Undefined array key "e" @31]
[Undefined array key 1 @35]
[1,null,null]
[Undefined array key 1 @37]
[2,3,null]
[Undefined array key 0 @51]
[Undefined array key 1 @51]
[Undefined array key 2 @51]
[Undefined array key 3 @51]
object(stdClass)#2 (2) {
  ["first"]=>
  NULL
  ["third"]=>
  NULL
}
array(1) {
  ["key"]=>
  NULL
}
NULL
