--TEST--
Only a plain call of min() and max() uses the two-argument form
--FILE--
<?php
// Only a plain call of min() and max() with two arguments is an operator.
namespace {
    function show(...$values) { foreach ($values as $value) echo var_export($value, true), ' '; echo "\n"; }
    set_error_handler(function ($level, $message) { echo "[$message] in ", implode(" < ", array_column(array_slice(debug_backtrace(), 1), "function")), "\n"; return true; });
    class Box { public $value = 1; }
    function traces() { min(new Box, 1); $larger = \max(1.5, new Box); $three = min(new Box, 1, 2); min(value: 1); }
    try { traces(); } catch (\Throwable $e) { echo get_class($e), ' ', $e->getMessage(), ' ', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
    show(call_user_func('min', 1, 1.0), call_user_func_array('min', [1, 1.0]), (function () { $f = 'min'; return $f(1, 1.0); })(),
        min(...)(1, 1.0), array_map('min', [1], [1.0]), array_reduce([1, 1.0], 'min', 1), min(...[1, 1.0]), max(...[1, 1.0]));
    show(min(1, 1.0), \min(1, 1.0), Min(1, 1.0), min((1), 0 + 1.0), max(1, 1.0), max(NAN, 1), max(1, NAN), min(NAN, 1));
    $i = 5; show(min($i, $i = 3), min($i++, $i));
    $alias = &$i; $alias = 4; show(min($alias, 4.0), max($alias, 4.0));
    show(min($undefined, null), max($undefined, false));
    $name = "min\0two"; try { $name(1, 2); } catch (\Error $e) { echo get_class($e), "\n"; }
    show(function_exists("min\0two"), is_callable("min\0two"), (new ReflectionFunction('min'))->getName());
}
namespace Report {
    function one() { return 1; }
    \show(min(1, 1.0), \min(1, 1.0), max(NAN, 1), min(one(), 1.0));
    function rows() { $rows = []; for ($i = 0; $i < 3; $i++) { $rows[] = min($i, 1.0); $rows[] = max($i, 1.0); } return $rows; }
    \show(...rows());
}
namespace Own {
    function min($a, $b) { return "own min"; }
    \show(min(1, 1.0));
}
?>
--EXPECTF--
[Object of class Box could not be converted to int] in min < traces
[Object of class Box could not be converted to float] in max < traces
[Object of class Box could not be converted to int] in min < traces
[Object of class Box could not be converted to int] in min < traces
TypeError min(): Argument #1 ($value) must be of type array, int given 7
#0 %s(7): min(1)
#1 %s(8): traces()
#2 {main}
1 1 1 1 array (
  0 => 1,
) 1 1 1 
1.0 1.0 1.0 1.0 1 1 NAN 1 
3 3 
4.0 4 
[Undefined variable $undefined] in 
[Undefined variable $undefined] in 
NULL NULL 
Error
false false 'min' 
1.0 1.0 1 1.0 
0 1.0 1.0 1 1.0 2 
'own min'
