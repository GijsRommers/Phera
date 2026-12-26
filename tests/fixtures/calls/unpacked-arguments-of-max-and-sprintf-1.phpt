--TEST--
Arrays unpacked into max(), sprintf() and other built-in functions
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
$l=[[1,2],[3],["k"=>4]];
print_r(array_merge(...$l));
print_r(array_merge(...[]));
print_r(array_intersect(...[[1,2,3],[2,3],[3]]));
echo sprintf(...["%s-%05.1f|%d","a",2,"3"]),implode(...[",",[1,2]]),"\n";
try{sprintf(...["%d %d",1]);}catch(Throwable $e){echo get_class($e),$e->getMessage(),"\n";}
try{echo sprintf(...["%s",[1]]),"\n";}catch(Throwable $e){echo $e->getMessage();}
printf(...["%s %s\n",1,2]);
var_dump(...[1,"two"]);
--EXPECT--
Array
(
    [0] => 1
    [1] => 2
    [2] => 3
    [k] => 4
)
Array
(
)
Array
(
    [2] => 3
)
a-002.0|31,2
ArgumentCountError3 arguments are required, 2 given

Warning: Array to string conversion in FILE on line 9
Array
1 2
int(1)
string(3) "two"
