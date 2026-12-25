--TEST--
A callback's trace has the built-in and its arguments, however it is called
--FILE--
<?php
// The frames and arguments a callback sees in a trace, however the built-in
// is called.
function trace(): void
{
    foreach (debug_backtrace() as $frame) {
        echo preg_replace('/:.*/', '', $frame['function']), '(', json_encode($frame['args'] ?? null), ')', $frame['line'] ?? '', ' ';
    }
    echo "\n";
}

function all(int $add): int
{
    $r = array_map(function ($x) use ($add) { $sum = $x + $add; trace(); return $sum; }, [1, 2]);
    $r = array_filter($r, function ($x) { $keep = $x > 1; trace(); return $keep; });
    $r[] = 9;
    usort($r, function ($x, $y) { $order = $x - $y; trace(); return $order; });
    array_walk($r, function (&$x, $key, $extra) { $x = $x - $key; trace(); }, 'extra');
    return array_reduce($r, function ($carry, $x) { $left = $carry - $x; trace(); return $left; }, 100);
}

echo all(0), "\n", all(1), "\n";
$callback = function ($x) { $same = $x; trace(); return $same; };
$name = 'array_map';
$map = array_map(...);
echo json_encode([
    $name($callback, [1]),
    $map($callback, [1]),
    call_user_func('array_map', $callback, [1]),
    call_user_func_array('array_filter', [[1, 0], $callback]),
    array_map(callback: $callback, array: [1]),
    array_filter(...[[1, 2], $callback]),
]), "\n";
--EXPECT--
trace([])14 {closure([1]) array_map([{},[1,2]])14 all([0])22 
trace([])14 {closure([2]) array_map([{},[1,2]])14 all([0])22 
trace([])15 {closure([1]) array_filter([[1,2],{}])15 all([0])22 
trace([])15 {closure([2]) array_filter([[1,2],{}])15 all([0])22 
trace([])17 {closure([2,9]) usort([{"1":2,"2":9},{}])17 all([0])22 
trace([])18 {closure([2,0,"extra"]) array_walk([[2,9],{},"extra"])18 all([0])22 
trace([])18 {closure([8,1,"extra"]) array_walk([[2,8],{},"extra"])18 all([0])22 
trace([])19 {closure([100,2]) array_reduce([[2,8],{},100])19 all([0])22 
trace([])19 {closure([98,8]) array_reduce([[2,8],{},100])19 all([0])22 
90
trace([])14 {closure([1]) array_map([{},[1,2]])14 all([1])22 
trace([])14 {closure([2]) array_map([{},[1,2]])14 all([1])22 
trace([])15 {closure([2]) array_filter([[2,3],{}])15 all([1])22 
trace([])15 {closure([3]) array_filter([[2,3],{}])15 all([1])22 
trace([])17 {closure([2,3]) usort([[2,3,9],{}])17 all([1])22 
trace([])17 {closure([3,9]) usort([[2,3,9],{}])17 all([1])22 
trace([])18 {closure([2,0,"extra"]) array_walk([[2,3,9],{},"extra"])18 all([1])22 
trace([])18 {closure([2,1,"extra"]) array_walk([[2,2,9],{},"extra"])18 all([1])22 
trace([])18 {closure([7,2,"extra"]) array_walk([[2,2,7],{},"extra"])18 all([1])22 
trace([])19 {closure([100,2]) array_reduce([[2,2,7],{},100])19 all([1])22 
trace([])19 {closure([98,2]) array_reduce([[2,2,7],{},100])19 all([1])22 
trace([])19 {closure([96,7]) array_reduce([[2,2,7],{},100])19 all([1])22 
89
trace([])23 {closure([1]) array_map([{},[1]])27 
trace([])23 {closure([1]) array_map([{},[1]])28 
trace([])23 {closure([1]) array_map([{},[1]])29 
trace([])23 {closure([1]) array_filter([[1,0],{}])30 
trace([])23 {closure([0]) array_filter([[1,0],{}])30 
trace([])23 {closure([1]) array_map([{},[1]])31 
trace([])23 {closure([1]) array_filter([[1,2],{}])32 
trace([])23 {closure([2]) array_filter([[1,2],{}])32 
[[1],[1],[1],[1],[1],[1,2]]
