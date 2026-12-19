--TEST--
array_values preserves live aliases, separates ordinary elements and reindexes sparse arrays
--FILE--
<?php
namespace Values;
function valuesOf($a) { return array_values($a); }
function exercise($a) {
    $b = valuesOf($a);
    echo key($a), '/', key($b), ' ';
    $b[] = 9;
    echo json_encode($b), "\n";
}
for ($i = 0; $i < 2; ++$i) {
    $a = [1, 2, 3];
    next($a);
    exercise($a);
    unset($a[2]);
    exercise($a);
    $a = ['tmp' => 3, 10, 20];
    unset($a['tmp']);
    next($a);
    exercise($a);
    $a = [5, 6];
    $a[500] = 7;
    unset($a[500]);
    exercise($a);
}
$x = 1;
foreach ([[&$x, 's'], ['a' => &$x, 'b' => 's']] as $a) {
    $x = 1;
    $b = valuesOf($a);
    $b[0] = 7;
    $b[1] = 'changed';
    echo json_encode([$x, $a, $b]), "\n";
}
foreach ([[1], ['a' => 1], [3 => 1]] as $a) {
    $alias =& $a[array_key_first($a)];
    unset($alias);
    $b = valuesOf($a);
    ++$b[0];
    echo json_encode([$a, $b]), "\n";
}
--EXPECT--
1/1 [1,2,3,9]
1/0 [1,2,9]
1/0 [10,20,9]
0/0 [5,6,9]
1/1 [1,2,3,9]
1/0 [1,2,9]
1/0 [10,20,9]
0/0 [5,6,9]
[7,[7,"s"],[7,"changed"]]
[7,{"a":7,"b":"s"},[7,"changed"]]
[[1],[2]]
[{"a":1},[2]]
[{"3":1},[2]]
