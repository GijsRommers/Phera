--TEST--
Variadic and surplus arguments after a caught exception
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function t($m){throw new Exception($m);}
function f(...$a){try{t("one");}catch(Exception $e){echo $e->getMessage()," ",func_num_args(),"\n";$a=1;print_r(func_get_args());}try{t("two");}catch(Exception $e){print_r(func_get_args());echo $e->getTraceAsString(),"\n";}}
f(1,2,3);
f("a");
f();
--EXPECT--
one 3
Array
(
    [0] => 1
    [1] => 2
    [2] => 3
)
Array
(
    [0] => 1
    [1] => 2
    [2] => 3
)
#0 FILE(4): t('two')
#1 FILE(5): f(1, 2, 3)
#2 {main}
one 1
Array
(
    [0] => a
)
Array
(
    [0] => a
)
#0 FILE(4): t('two')
#1 FILE(6): f('a')
#2 {main}
one 0
Array
(
)
Array
(
)
#0 FILE(4): t('two')
#1 FILE(7): f()
#2 {main}
