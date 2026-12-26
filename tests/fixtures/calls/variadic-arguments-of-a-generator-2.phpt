--TEST--
A generator keeps its variadic and surplus arguments
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function g(...$a){try{yield 1;}catch(Exception $e){echo $e->getMessage(),count(func_get_args());debug_print_backtrace();yield func_get_args();}}
$g=g(1,2);
$g->current();
var_dump($g->throw(new Exception("in")));
function s($x){try{yield 1;}finally{print_r(func_get_args());}}
$g=s(1,2,3);
$g->current();
$g=null;
--EXPECT--
in2#0 [internal function]: g(1, 2)
#1 FILE(6): Generator->throw(Object(Exception))
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
Array
(
    [0] => 1
    [1] => 2
    [2] => 3
)
