--TEST--
Variables made by name in functions with variadic and surplus arguments
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function f($x){extract(["p"=>1,"q"=>2]);$z="r";$$z=3;echo $p,$q,$r,"\n";print_r(func_get_args());foreach([1,2] as $v){$$z=$v;}print_r(func_get_args());}
f(4,5,6);
f(1);
--EXPECT--
123
Array
(
    [0] => 4
    [1] => 5
    [2] => 6
)
Array
(
    [0] => 4
    [1] => 5
    [2] => 6
)
123
Array
(
    [0] => 1
)
Array
(
    [0] => 1
)
