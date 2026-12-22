<?php
foreach ([
    [PHP_INT_MAX, 0, -2, PHP_INT_MIN, PHP_INT_MAX, 0],
    [5 => 4, -2 => 1, 0 => 4, 9 => 7],
    ['a' => 3, 'b' => 1, 'c' => 3, 'd' => -5],
    [1, 2, '1', '02', false, true],
    ['1', 'a', '1', '01'],
    [1, 2, 1, 4, 3, 1, 0],
] as $input) {
    $unique = array_unique($input);
    $unique[] = 'tail';
    var_dump($unique);
    foreach (['sort', 'rsort', 'asort', 'arsort', 'ksort', 'krsort'] as $name) {
        $copy = $input;
        next($copy);
        $alias =& $copy;
        $name($copy, SORT_REGULAR);
        var_dump($alias, key($copy), current($copy), $input);
        unset($alias);
    }
}
$ref = 2;
$array = [4, &$ref, 3, 1];
sort($array);
$ref = 9;
var_dump($array);
$keys = [4 => 'a', -1 => 'b', 0 => 'c'];
ksort($keys);
var_dump($keys);
foreach (['ksort', 'krsort', 'asort', 'arsort'] as $name) {
    $a = [2, 1, 1, 4];
    unset($a[3]);
    next($a);
    $name($a);
    $a[] = 9;
    var_dump($a, key($a));
    $a = [1, 2, 3];
    $name($a);
    next($a);
    $b = array_values($a);
    var_dump(key($a), key($b));
}
foreach (['sort', 'rsort', 'asort', 'arsort'] as $name) {
    $values = [10, '10', '1e1', '2', '02', 'x', 'abc', '1.0', '01', -1, '01a', '0', 0];
    $copy = $values;
    $name($copy);
    var_dump($copy, $values);
}
