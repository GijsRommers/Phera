--TEST--
func_get_args() of a variadic function that changes its parameter
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function f($x,...$a){$x=7;$a=null;print_r(func_get_args());echo func_num_args(),"\n";}
f(1,2,3);
f(1);
--EXPECT--
Array
(
    [0] => 7
    [1] => 2
    [2] => 3
)
3
Array
(
    [0] => 7
)
1
