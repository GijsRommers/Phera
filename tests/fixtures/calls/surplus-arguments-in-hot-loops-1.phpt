--TEST--
A function with surplus or variadic arguments that runs a long loop
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function f(...$a){$s=0;for($i=0;$i<200000;$i++){$s+=$i%7;}return $s+count($a)+count(func_get_args());}
echo f(1,2,3),"\n",f(),"\n",f(4),"\n";
function s($x){$s=0;for($i=0;$i<200000;$i++){$s+=$i%$x;}return $s+func_num_args()*1000+count(func_get_args());}
echo s(7,2,3),"\n",s(5),"\n";
--EXPECT--
600000
599994
599996
602997
401001
