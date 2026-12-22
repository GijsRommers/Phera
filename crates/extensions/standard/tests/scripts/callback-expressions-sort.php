<?php
function sortedResult($name, $a) {
    $cmp = fn($x, $y) => $x <=> $y;
    if ($name === 'usort') usort($a, $cmp);
    if ($name === 'uasort') uasort($a, $cmp);
    if ($name === 'uksort') uksort($a, $cmp);
    $a[] = 'next';
    return $a;
}
foreach (['usort', 'uasort', 'uksort'] as $name) {
    echo $name, "\n";
    foreach ([[4 => -3, -9 => -3, 0 => 2, 7 => -19], [-9 => -2, -4 => -1],
              ['b' => 3, 'a' => 3, 'c' => -5], [2, -3.25, 4, 2.0, -3],
              [PHP_INT_MAX, 0, PHP_INT_MIN, PHP_INT_MAX]] as $input) {
        var_dump(sortedResult($name, $input));
    }
    $n = -2;
    $array = [8 => &$n, -5 => 3, 2 => -2];
    $out = sortedResult($name, $array);
    $n = 8;
    var_dump($array, $out);
}
var_dump(array_filter([NAN, 1.0, 0.0], fn($v) => $v * 2));
var_dump(array_filter([1, 2, 3], fn($v) => $v * NAN));
var_dump(array_reduce([PHP_INT_MAX, 1, 2], fn($a, $b) => $a + $b, 0));
