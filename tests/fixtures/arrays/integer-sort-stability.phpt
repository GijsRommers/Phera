--TEST--
Integer sorts preserve numeric ties, references and the sorted copy across callback reentry
--FILE--
<?php
$source = ['a' => PHP_INT_MAX, 6 => 4, 'b' => PHP_INT_MIN, 7 => 4, 9 => -1];
foreach ([SORT_REGULAR, SORT_NUMERIC, SORT_STRING, SORT_NATURAL] as $flags) {
    $a = $source;
    next($a);
    sort($a, $flags);
    echo key($a), ' ', json_encode($a), "\n";
    rsort($a, $flags);
    $a[] = 0;
    echo json_encode($a), "\n";
}
echo json_encode($source), "\n";
// Distinct integers can compare equal after conversion to double.
$a = [9007199254740993, 9007199254740992, 1, -9007199254740992, -9007199254740993];
sort($a, SORT_NUMERIC);
echo json_encode($a), "\n";
rsort($a, SORT_NUMERIC);
echo json_encode($a), "\n";
$a = [4, 2, 2, 1];
unset($a[1]);
sort($a);
$a[] = 8;
echo json_encode($a), "\n";
$a = ['IMG12', 'img2', 'IMG2', 'img12'];
asort($a, SORT_NATURAL | SORT_FLAG_CASE);
echo json_encode($a), "\n";
$ref = 3;
$a = ['z' => &$ref, 'x' => 1, 'y' => 1];
$copy = $a;
uasort($a, function ($x, $y) use (&$a) {
    $a['changed'] = 7;
    return $x <=> $y;
});
$ref = 6;
echo json_encode([$a, $copy]), "\n";
foreach (['uksort', 'usort'] as $name) {
    $a = [3 => 4, 2 => 1, 1 => 2];
    $count = 0;
    try {
        $name($a, function ($x, $y) use (&$count, &$a) {
            if (++$count === 2) throw new Exception("stop");
            sort($a);
            return $x <=> $y;
        });
    } catch (Exception $e) {
        echo $name, ' ', $count, ' ', json_encode($a), "\n";
    }
}
$a = [3, 5, 1, 5, 0];
next($a);
$copy = $a;
sort($a);
echo key($a), ' ', key($copy), ' ', json_encode([$a, $copy]), "\n";
next($a);
rsort($a, SORT_NUMERIC);
echo key($a), ' ', json_encode($a), "\n";
--EXPECT--
0 [-9223372036854775808,-1,4,4,9223372036854775807]
[9223372036854775807,4,4,-1,-9223372036854775808,0]
0 [-9223372036854775808,-1,4,4,9223372036854775807]
[9223372036854775807,4,4,-1,-9223372036854775808,0]
0 [-1,-9223372036854775808,4,4,9223372036854775807]
[9223372036854775807,4,4,-9223372036854775808,-1,0]
0 [-1,-9223372036854775808,4,4,9223372036854775807]
[9223372036854775807,4,4,-9223372036854775808,-1,0]
{"a":9223372036854775807,"6":4,"b":-9223372036854775808,"7":4,"9":-1}
[-9007199254740992,-9007199254740993,1,9007199254740993,9007199254740992]
[9007199254740993,9007199254740992,1,-9007199254740992,-9007199254740993]
[1,2,4,8]
{"1":"img2","2":"IMG2","0":"IMG12","3":"img12"}
[{"x":1,"y":1,"z":6},{"z":6,"x":1,"y":1}]
uksort 2 {"2":1,"3":4,"1":2}
usort 2 [1,4,2]
0 1 [[0,1,3,5,5],[3,5,1,5,0]]
0 [5,5,3,1,0]
