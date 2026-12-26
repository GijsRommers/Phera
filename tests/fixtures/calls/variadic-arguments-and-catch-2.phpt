--TEST--
Variadic and surplus arguments after a caught exception
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function t($m){throw new Exception($m);}
function f($x){for($i=0;$i<3;$i++){try{t("n$i");}catch(Exception $e){echo $e->getMessage()," ",func_num_args(),implode(",",func_get_args()),"\n";}finally{echo "f",count(func_get_args()),"\n";}}}
f(1,2,3);
f("a");
--EXPECT--
n0 31,2,3
f3
n1 31,2,3
f3
n2 31,2,3
f3
n0 1a
f1
n1 1a
f1
n2 1a
f1
