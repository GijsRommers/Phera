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

// Key-preserving filters on both sides of the small-map boundary.
foreach ([0, 1, 7, 8, 9, 17, 64] as $n) {
    $source = [];
    for ($i = 0; $i < $n; ++$i) {
        $key = $i % 3 ? $i - 10 : "field\0$i";
        $source[$key] = $i % 4 ? $i : '0';
    }
    $source[1000] = true;
    unset($source[1000], $source[-8]);
    next($source);
    foreach ([array_filter($source), array_filter($source, null)] as $selected) {
        var_dump($selected, key($selected), array_is_list($selected));
        $selected[] = 'tail';
        var_dump(array_key_last($selected), key($source), $source);
    }
}
foreach ([7, 8, 9] as $n) {
    $values = array_fill_keys(range('a', chr(96 + $n)), 'v');
    $values['remove'] = false;
    var_dump(array_filter($values));
}

foreach ([[1, 2, 0, false], [0, 1, 2, 0], [-4 => 'a', -3 => 'b', -2 => false], [0, '0', false, null]] as $input) {
    $selected = array_filter($input);
    $selected[] = 'tail';
    var_dump($selected, array_is_list($selected));
}

$dense = [1, 2, 3];
next($dense);
unset($dense[2]);
$copy = array_filter($dense);
$copy[] = 9;
var_dump(key($copy), key($dense), $copy, $dense);

set_error_handler(function ($level, $message) {
    echo "$level $message\n";
    return true;
});
var_dump(array_filter([1, 0, NAN, false, new stdClass()]));
restore_error_handler();

$shared = 'old';
$input = ['alias' => &$shared, 'copy' => ['x'], 'skip' => false];
$filtered = array_filter($input);
$filtered['alias'] = 'updated';
$filtered['copy'][] = 'only in result';
var_dump($shared, $input, $filtered);
