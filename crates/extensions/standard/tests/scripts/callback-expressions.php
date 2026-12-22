<?php
foreach ([[], [1, 2, 3], ['x' => -5, 9 => 4, 'p' => -5], [PHP_INT_MIN, PHP_INT_MAX],
          ['12', 3, 5], [3, 0, '5']] as $input) {
    $offset = 3;
    var_dump(array_map(fn($v) => $v + 3, $input),
        array_map(fn($v) => $v * $offset, $input),
        array_filter($input, fn($v) => $v % 2),
        array_filter($input, fn($v) => $v < $offset),
        array_reduce($input, fn($x, $y) => $x + $y, 0));
    $a = $b = $input;
    usort($a, fn($x, $y) => $x <=> $y);
    uasort($b, fn($x, $y) => $y <=> $x);
    var_dump($a, $b, key($b), $input);
}
$n = 7;
$values = [1, &$n, 3];
$odd = array_filter($values, fn($v) => $v % 2);
$n = 11;
var_dump($odd);
$a = [8 => 'c', -1 => 'b', 0 => 'a'];
uksort($a, fn($x, $y) => $y <=> $x);
var_dump($a);
foreach (['array_map', 'array_filter', 'array_reduce'] as $kind) {
    try {
        $args = [1, 2, 'bad'];
        $f = fn(int $x) => $x + 1;
        if ($kind === 'array_map') array_map($f, $args);
        if ($kind === 'array_filter') array_filter($args, $f);
        if ($kind === 'array_reduce') array_reduce($args, fn(int $x, int $y) => $x + $y, 0);
    } catch (Throwable $e) {
        echo $kind, ' ', $e::class, "\n";
    }
}
$count = 0;
$input = [1, 2, 3];
var_dump(array_map(function ($x) use (&$count, &$input) {
    $input[] = ++$count;
    return array_reduce([$x, 1], fn($a, $b) => $a + $b, 0);
}, $input), $count, $input);
class CallbackParent {
    public static function identify($value) { return [static::class, $value]; }
    public static function add(int $a, int $b) { return $a + $b; }
    public static function compare(int $a, int $b) { return $a <=> $b; }
}
class CallbackChild extends CallbackParent {}
$values = [3, 1, 2];
var_dump(array_map(['\\CallBackChild', 'Identify'], $values),
    array_reduce($values, [CallbackChild::class, 'add'], 0));
usort($values, [CallbackChild::class, 'compare']);
var_dump($values);
$copy = $values;
array_walk($values, function (&$v, $k, $inc) use (&$values) {
    $v += $k + $inc;
    if ($k === 0) unset($values[1]);
}, 3);
var_dump($values, $copy);
try {
    array_map(function ($x) {
        if ($x === 2) throw new Exception('stop');
        echo $x, "\n";
    }, [1, 2, 3]);
} catch (Exception $e) {
    echo $e->getMessage(), ' ', $e->getTrace()[1]['function'], "\n";
}
