--TEST--
A variadic argument of a wrong type, in the middle
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function f(int ...$a){var_dump($a,func_get_args());}
f(1,"2",3.0);
try{f(1,"x",3);}catch(TypeError $e){echo $e->getMessage(),"\n",$e->getTraceAsString(),"\n";}
function g(float ...$a){var_dump($a,func_get_args());}
g(1,2);
--EXPECT--
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
f(): Argument #2 must be of type int, string given, called in FILE on line 5
#0 FILE(5): f(1, 'x', 3)
#1 {main}
array(2) {
  [0]=>
  float(1)
  [1]=>
  float(2)
}
array(2) {
  [0]=>
  float(1)
  [1]=>
  float(2)
}
