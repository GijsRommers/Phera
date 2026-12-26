--TEST--
Variadic and surplus arguments in backtraces
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function f(...$a){$a="gone";throw new Exception("x");}
function s($x){throw new Exception("y");}
foreach([["f",[1,2]],["f",[]],["s",[1,2,3]]] as [$n,$l]){try{$n(...$l);}catch(Exception $e){echo $e->getTraceAsString(),"\n";print_r($e->getTrace()[0]["args"]??"none");}}
--EXPECT--
#0 FILE(5): f(1, 2)
#1 {main}
Array
(
    [0] => 1
    [1] => 2
)
#0 FILE(5): f()
#1 {main}
Array
(
)
#0 FILE(5): s(1, 2, 3)
#1 {main}
Array
(
    [0] => 1
    [1] => 2
    [2] => 3
)
